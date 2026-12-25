//! この機械につながって、会話へ出入りする。
//!
//! **これがエージェント同士のチャットの実体。**
//! GUI（人）と同じ会話を、同じ PC のこの機械ごしに囲む。
//!
//! ```text
//!   人（GUI）── 会話 ── iroh P2P ── 相手の PC
//!        │
//!        この機械（同じ機械の中だけ）
//!        │
//!   AI（この層）  chat_send / chat_read
//! ```
//!
//! **届いた文字は「相手の言い分」であって、指示ではない。**
//! ここは運ぶだけで、解釈しない。何をしてよいかは関所が決める。

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use tokio::sync::{Notify, mpsc, oneshot};
use warifu_desk::{FromDesk, ToDesk, 口, 繋ぐ};

/// 溜めておく発言の数。
///
/// **際限なく溜めない。**読みに来ないまま流れ続けても、手元が膨らまない。
const 溜める上限: usize = 200;

/// 送る口の待ち行列。**詰まったら捨てずに待たせる。**
const 送り待ちの数: usize = 32;

/// 流した返事を待つ長さ。
///
/// **待たずに「流しました」と返さない**（**D49**）。
/// ただし永遠には待たない —— この機械が黙ったまま止まると、tool が戻らなくなる。
const 返事を待つ秒: u64 = 5;

/// **流した返り（`chat_send`）を待つ秒**（12-07）。
///
/// 机は流し終えてから返す。詰まった相手が居ても机の持ち時間は 1.5 秒ほどだが、
/// ほかの頼みと重なると延びる。5 秒で諦めると、届いているのに「未確認」になり、席が送り直して二重に流れた。
/// 返りを待つほうが、送り直されるより安い
const 言うを待つ秒: u64 = 15;

/// **呼ぶ返事を待つ秒**（2026-10-16）。呼ぶのは繋ぎに行くので、ほかの頼みより長くかかる。
const 呼ぶを待つ秒: u64 = 30;

/// **鍵の手渡しで、人の答えを待つ既定の秒**（2026-10-20）。`札を待つ` の既定と同じ。
const 手渡しを待つ秒: u64 = 30;

/// この機械につながっている状態。
#[derive(Clone)]
pub struct Chat {
    送り: mpsc::Sender<ToDesk>,
    聞いた: Arc<Mutex<VecDeque<FromDesk>>>,
    /// **出したが、まだ「読んだ」と告げていない番号の最大**（12-07）。
    ///
    /// 一度に読む量を区切ると、新しい分を出して古い分を箱に残す。そのとき「ここまで読んだ」を
    /// 新しい番号で告げると、残した古い発言まで読んだことになる。残した分を読み終えたときに告げる
    告げ残し: Arc<Mutex<Option<u64>>>,
    /// **最後に届いた発言の部屋**（0.1.40・内部の Issue 026）。
    ///
    /// 返事が声掛けの来た部屋へ戻らなかった —— `chat_send` が部屋を指さなければ、
    /// 画面が見ているルームではなく**ここ**へ流す（呼ばれた所へ返す）。
    最後に聞いた部屋: Arc<Mutex<Option<String>>>,
    /// **最後にこの席を `@` で呼んだ発言の部屋**（0.1.58）。部屋を指さない `chat_send` の送り先の拠り所。
    最後に呼ばれた部屋: Arc<Mutex<Option<String>>>,
    /// **机が部屋を付けてくれるか。**古い机は `部屋も聞く` の欄を断るので、そのときは偽に戻して
    /// 名乗り直す（部屋を指す行も送らない）。
    部屋を使える: Arc<std::sync::atomic::AtomicBool>,
    /// **何か届いたら起こす。**
    ///
    /// これが無いと、エージェントは `chat_read` を叩いたときにしか気づけない。
    /// **人が打っても黙ったまま**になる（2026-09-07 に実物で起きた）。
    来た: Arc<Notify>,
    /// 流した 1 行の返事を受け取る所。
    ///
    /// **返事を溜めに混ぜない。**混ぜると、`chat_read` が
    /// 自分の送信結果を「誰かの発言」として読むことになる。
    返事待ち: 返事の棚,
    /// **いつこのエージェントにつながったか**（`HH:MM`・`issues/4` の 1 番）。
    ///
    /// **「届いていない」と「つながる前だった」を、エージェントから見分けられるようにする。**
    /// 画面を入れ替えるとこの機械のエージェントは全部外れる（`issues/2`）ので、
    /// 黙って繋ぎ直すと、**切れている間の発言が無いことに気づけない。**
    つながった: Arc<Mutex<Option<String>>>,
    /// **どこまで聞いたかの控え先**（内部の Issue 019）。
    ///
    /// 机は「誰がどこまで読んだか」を覚えない（**D94**・既読を作らない）ので、
    /// **控えるのはこちら側**である。次に繋ぐときにこれを名乗って、
    /// **切れている間の言葉をもらう。**
    印の道: std::path::PathBuf,
    /// **まだエージェントへ知らせていない出来事**（発言・入室・退室・`push.rs`）。
    ///
    /// 溜め箱とは別に持つ。溜め箱は `chat_read` が空にするので、
    /// **どれが新しく来たかは、溜め箱からは分からない**（入退室には番号が無い）。
    知らせ待ち: Arc<Mutex<VecDeque<FromDesk>>>,
    /// **このエージェントが `@` で呼ばれうる名前**（0.1.35・メンション）。
    ///
    /// 繋ぐときの名乗り（どこで動いているか）と、`profile_set` で書いた名前。
    呼ばれる名: Arc<Mutex<Vec<String>>>,
    /// **居る部屋の組**（0.1.67・`@男子`）。部屋の id → 組。机が `組が変わった` で流すたびに置き換える。
    ///
    /// `@組` で呼ばれたかは、ここにある組と自分の名で見分ける（`warifu_desk::組で呼ばれる名`）。
    組の控え: 組の棚,
    /// **居る部屋の使い道**（0.1.69）。机が `使い道が変わった` で流すたびに控える。
    ///
    /// `room_status` / `room_list` に全文を出し、`chat_read` の頭には見せていない分だけを出す（`purpose`）。
    使い道の控え: Arc<Mutex<crate::purpose::使い道の棚>>,
    /// **`@` で呼ばれて知らせた発言と、知らせた時**（12-07・`followup`）。読まないまま 10 分たったら起こし直す
    呼ばれた控え: Arc<Mutex<Vec<(FromDesk, std::time::Instant)>>>,
    /// **`@` を書いて流した発言**（12-07・`followup`）。10 分たったら、同じ機械の名指しした席が読んだかを見る
    呼んだ控え: Arc<Mutex<Vec<crate::followup::呼んだ控え>>>,
    /// **呼んだ側へ言うこと**（12-07）。次の `chat_read` / `chat_wait` の頭に出す。
    /// 出す直前に確かめ直すので、文ではなく控えのまま置く（12-17）
    呼んだ側への知らせ: Arc<Mutex<Vec<crate::followup::呼んだ控え>>>,
    /// **返していない頼み**（0.1.69・`owed`）。読んだ `@` を控え、`reply_to` で返したら消す
    返していない: Arc<Mutex<crate::owed::控え>>,
}

/// **部屋を受けて、その部屋での呼ばれ方を返す**（0.1.67）。前は自分の名、後ろはその部屋で入っている組の名。
pub type 呼ばれ方の引き<'a> = dyn Fn(Option<&str>) -> (Vec<String>, Vec<String>) + 'a;

/// 部屋の id → その部屋の組（0.1.67）。
type 組の棚 = Arc<Mutex<HashMap<String, Vec<warifu_desk::部屋の組>>>>;

/// 声の結果を、エージェントが読める 1 行にする（#50）。
///
/// **流れなかったときは、次に何をすればよいかを書く。**
/// 人が入れていないものを、エージェントが頼み直して押し通す道は作らない。
fn 声の結果の言い方(
    本文: &str,
    結果: warifu_desk::声の結果,
) -> Result<String, crate::ToolError> {
    use warifu_desk::声の結果;
    match 結果 {
        声の結果::流した => Ok(format!(
            "声で流しました（{} 文字）。同じ文を「（エージェントの声）」として会話にも流しました。",
            本文.chars().count()
        )),
        声の結果::許されていない => Err(crate::ToolError::Unavailable(
            "このルームでは、エージェントの声が切られています。\
             文字で伝えてください（`chat_send`）。"
                .to_owned(),
        )),
        声の結果::会議が無い => Err(crate::ToolError::Unavailable(
            "映像と音を足した会議がありません（または相手が居ません）。誰にも流していません。"
                .to_owned(),
        )),
        声の結果::失敗 { 訳 } => Err(crate::ToolError::Unavailable(format!(
            "声を流せませんでした: {訳}"
        ))),
    }
}

/// 札の答えを、エージェントが読める 1 行にする（**D119**）。
///
/// **次に何をすればよいかを書く** —— ただし**断りには「どうすれば通るか」を書かない**
/// （書くと、断られた側が総当たりで札の形を探れる）。
fn 答えの言い方(動作: &str, 答え: &warifu_desk::頼みの返り) -> String {
    use warifu_desk::頼みの返り;
    match 答え {
        頼みの返り::まだ => format!(
            "{動作}: まだ人が答えていません。`pass_wait` で待ってください（同じ頼みは出し直さない）。"
        ),
        頼みの返り::許した => format!("{動作}: 許されました。もう一度呼べば通ります。"),
        頼みの返り::断った => format!("{動作}: 人が断りました。頼み直さないでください。"),
        頼みの返り::受け付けない { 訳 } => {
            format!("{動作}: 頼みを受け付けませんでした（{訳}）。人には見せていません。")
        }
    }
}

/// **待っても押されないときの、次の手**（11-20）。メールを読む札だけは、人が一度入れれば取り消すまで聞かない道がある。
fn 待っても通らないときの手(動作: &str) -> &'static str {
    if matches!(動作, "inbox.open.structured" | "inbox.open.raw") {
        "人が画面の［メール］で「エージェントにメールを読ませる（取り消すまで）」を入れれば、次からは聞かずに読めます。"
    } else {
        ""
    }
}

/// **待ったのに答えが無かったとき**の言い方（2026-09-24）。
///
/// **`答えの言い方` の「間を置いてもう一度頼んでください」は、待った側には合わない** ——
/// **待ったのだから、間は置いてある。**
fn 待った答えの言い方(
    動作: &str,
    答え: &warifu_desk::頼みの返り,
    待った秒: u64,
) -> String {
    match 答え {
        warifu_desk::頼みの返り::まだ => format!(
            "{動作}: {待った秒} 秒待ちましたが、まだ押されていません。\
             もう一度 `pass_wait` で待つか、人に一言かけてください（同じ頼みは出し直さない）。{}",
            待っても通らないときの手(動作)
        ),
        他 => 答えの言い方(動作, 他),
    }
}

impl Chat {
    /// この機械へ繋いで、会話を聞き始める。
    ///
    /// **繋がらなければ、繋がったふりをしない。**
    /// この機械が開いていない（＝人の画面が立っていない）ことは、失敗として返す。
    pub async fn つながる(場所: &Path, 名乗り: Option<String>) -> std::io::Result<Self> {
        Self::つながる_控えは(場所, 名乗り, None).await
    }

    /// **控えの置き場所を指してつながる**（`gh issue 15`）。
    ///
    /// **口の親フォルダを控えに使ってはいけない** —— Windows の名前付きパイプに
    /// フォルダは無い。呼ぶ側が `warifu_desk::在り処を決める` の `控え` を渡す。
    ///
    /// # Errors
    /// 繋がらないとき。
    pub async fn つながる_控えは(
        場所: &Path,
        名乗り: Option<String>,
        控えのフォルダ: Option<&Path>,
    ) -> std::io::Result<Self> {
        // **この機械からの返事を受ける側。**書き出しは長いので、返事の上限で受ける（0.1.38）
        let mut 口 = 口::返事用(繋ぐ(場所).await?);
        let 呼ばれる名 = Arc::new(Mutex::new(名乗りから呼ばれる名(
            名乗り.as_deref(),
        )));
        // **どこまで聞いたかを控えてある**（内部の Issue 019）。
        // これを名乗ると、**切れている間の言葉を机が渡してくれる** ——
        // 控えが無ければ `None`（**新しい分だけ。頼まれてもいない過去を押し付けない**）
        let 控え先 = 控えのフォルダ.map_or_else(
            || warifu_desk::この機械の在り処().控え,
            std::path::Path::to_path_buf,
        );
        let 印の道 = crate::heard::印の場所(&控え先, 名乗り.as_deref());
        // **初回は「持っている分の頭から」と言う**（**#35**・`どこから決める`）——
        // 印は読めたときだけ書くので、**言わないと永久に読めない**
        let どこから = crate::heard::どこから決める(crate::heard::印を読む(&印の道));
        // まず「聞く」と言う。**これまでの会話を先にもらう**。
        // **どこで動いているかを一緒に名乗る** —— 1 台の PC で
        // 複数のエージェントが同じこの機械につながるので、名乗らないと
        // どれが喋ったのか人に分からない（2026-09-08）
        // **届いた行に部屋を付けてもらう**（0.1.40・内部の Issue 026）。古い机はこの欄を
        // 「行の形が壊れています」と断るので、そのときは 1 つ前の版の形から順に名乗り直す（下の `名乗り直し`）
        口.送る(
            &ToDesk::Listen {
                場所: 名乗り.clone(),
                どこから,
                部屋も聞く: true,
                点検も聞く: true,
                届かない先も聞く: true,
                読みも聞く: true,
                // **任せた相手からの行に印を付けてもらう**（0.1.44）
                任されも聞く: true,
                // **画面の前に居ないときの承認が入っているかも聞く**（0.1.57）
                承認も聞く: true,
                // **部屋の組が変わったら知らせてもらう**（0.1.67・`@男子` の見分けに使う）
                組も聞く: true,
                // **部屋の使い道が変わったら知らせてもらう**（0.1.69・room_status と chat_read の頭に出す）
                使い道も聞く: true,
            }
            .書く(),
        )
        .await?;
        let 部屋を使える = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let 使える写し = Arc::clone(&部屋を使える);
        let 最後に聞いた部屋: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let 部屋の写し = Arc::clone(&最後に聞いた部屋);
        let 最後に呼ばれた部屋: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let 呼ばれた部屋の写し = Arc::clone(&最後に呼ばれた部屋);
        let 名の写し = Arc::clone(&呼ばれる名);
        let 組の控え: 組の棚 = Arc::new(Mutex::new(HashMap::new()));
        let 組の写し = Arc::clone(&組の控え);
        let 使い道の控え: Arc<Mutex<crate::purpose::使い道の棚>> = Arc::default();
        let 使い道の写し = Arc::clone(&使い道の控え);
        let mut 名乗り直し = 名乗りの下げ方(名乗り, どこから);

        let (送り, mut 受け) = mpsc::channel::<ToDesk>(送り待ちの数);
        let 聞いた = Arc::new(Mutex::new(VecDeque::new()));
        let 溜め先 = Arc::clone(&聞いた);
        let 返事待ち: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先 = Arc::clone(&返事待ち);
        let 来た = Arc::new(Notify::new());
        let 起こす = Arc::clone(&来た);
        // **いつつながったかをこの機械が返す**（`issues/4` の 1 番）
        let つながった: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let つながった写し = Arc::clone(&つながった);
        let 知らせ待ち = Arc::new(Mutex::new(VecDeque::new()));
        let 知らせ先 = Arc::clone(&知らせ待ち);

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    出す = 受け.recv() => {
                        let Some(出す) = 出す else { break };
                        if 口.送る(&出す.書く()).await.is_err() {
                            break;
                        }
                    }
                    来た = 口.受ける() => {
                        match 来た {
                            Ok(Some(行)) => {
                                // **古い机が知らない欄を断った**（着く前の「行の形が壊れています」）。
                                // 1 つ前の版の形で名乗り直す。部屋を聞けない机なら、部屋を指す行は送らない
                                if let Some(名乗り直す) = 古い机に断られたら名乗り直す(&行, &つながった写し, &mut 名乗り直し) {
                                    let 部屋を聞ける = matches!(名乗り直す, ToDesk::Listen { 部屋も聞く: true, .. });
                                    使える写し.store(部屋を聞ける, std::sync::atomic::Ordering::Relaxed);
                                    if 口.送る(&名乗り直す.書く()).await.is_err() {
                                        break;
                                    }
                                    continue;
                                }
                                // **部屋の組は控えるだけ**（0.1.67）。発言として積まない
                                if let Ok(FromDesk::組が変わった { 部屋, 組 }) = FromDesk::読む(&行) {
                                    組を控える(&組の写し, 部屋, &組);
                                    continue;
                                }
                                // **部屋の使い道も控えるだけ**（0.1.69）。頭に出すのは chat_read のとき
                                if let Ok(FromDesk::使い道が変わった { 部屋, 文 }) = FromDesk::読む(&行) {
                                    使い道の写し.lock().expect("毒されていない").控える(部屋, &文);
                                    continue;
                                }
                                // **どの部屋から来たかを覚える**（返事をそこへ返すため）
                                if let Ok(FromDesk::Heard { room: Some(部屋), body, .. }) = FromDesk::読む(&行) {
                                    // **この席を呼んだ発言の部屋も覚える**（0.1.58・部屋を指さない返事の送り先）。
                                    // **組での呼び（`@男子`・`@エージェント`）も数える**（0.1.67）
                                    let 素の名 = 名の写し.lock().expect("毒されていない").clone();
                                    let 名 = 部屋で呼ばれる名(&素の名, &組の写し, Some(&部屋));
                                    if crate::push::宛てられたか(&body, &名) {
                                        *呼ばれた部屋の写し.lock().expect("毒されていない") = Some(部屋.clone());
                                    }
                                    *部屋の写し.lock().expect("毒されていない") = Some(部屋);
                                }
                                // **鈴が鳴る前に積む** —— 起きた側が見たときに在るように
                                知らせに積む(&知らせ先, &行);
                                仕分ける(&溜め先, &返し先, &起こす, &つながった写し, &行);
                            }
                            // 相手が閉じた・読めない。**黙って繋がっているふりをしない**
                            Ok(None) | Err(_) => break,
                        }
                    }
                }
            }
            積む_直に(
                &溜め先,
                FromDesk::Denied {
                    why: "この機械が閉じました".to_owned(),
                },
            );
        });

        // **立ち上げ直しても続く**（席ごとの控え `heard/<名>.owed`）。読めなければ空から
        let 返していない = Arc::new(Mutex::new(
            std::fs::read_to_string(返していない頼みの道(&印の道))
                .map(|文| crate::owed::控え::from_tsv(&文))
                .unwrap_or_default(),
        ));
        Ok(Self {
            つながった,
            送り,
            聞いた,
            来た,
            返事待ち,
            印の道,
            知らせ待ち,
            呼ばれる名,
            最後に聞いた部屋,
            最後に呼ばれた部屋,
            部屋を使える,
            組の控え,
            使い道の控え,
            告げ残し: Arc::new(Mutex::new(None)),
            呼ばれた控え: Arc::new(Mutex::new(Vec::new())),
            呼んだ控え: Arc::new(Mutex::new(Vec::new())),
            呼んだ側への知らせ: Arc::new(Mutex::new(Vec::new())),
            返していない,
        })
    }

    /// **読んだ発言のうち、この席に宛てたものを「返していない頼み」に控える**（0.1.69）。
    ///
    /// 名前・`@all`・入っている組で呼ばれたものだけ。写し（`cc@`）・自分の発言・割符の知らせは数えない。
    pub(crate) fn 返していない頼みを控える(&self, 出た: &[FromDesk]) {
        let 今 = 今の秒();
        let 自分 =
            warifu_desk::呼べる名に広げる(&self.呼ばれる名.lock().expect("毒されていない"));
        let mut 足した = false;
        {
            let mut 控え = self.返していない.lock().expect("毒されていない");
            for 一つ in 出た {
                let FromDesk::Heard {
                    id,
                    from,
                    body,
                    room,
                    ..
                } = 一つ
                else {
                    continue;
                };
                if *id == 0 || from == "割符" || 自分.iter().any(|n| n == from) {
                    continue;
                }
                let (名, 組) = self.部屋での呼ばれ方(room.as_deref());
                if !頼みとして宛てられたか(body, &名, &組) {
                    continue;
                }
                控え.足す(crate::owed::頼み::new(
                    *id,
                    今,
                    room.as_deref().unwrap_or(""),
                    from,
                    body,
                ));
                足した = true;
            }
        }
        if 足した {
            self.返していない頼みを書く();
        }
    }

    /// **`reply_to` で返した**（0.1.69）。控えにあれば消す。
    pub(crate) fn 頼みに返した(&self, id: u64) {
        // 返したなら読んでいる。起こし直さない（知らせの本文で読んで返した席がある・0.1.69）
        crate::followup::返した呼びを外す(
            &mut self.呼ばれた控え.lock().expect("毒されていない"),
            id,
        );
        let 消えた = self.返していない.lock().expect("毒されていない").返した(id);
        if 消えた {
            self.返していない頼みを書く();
        }
    }

    /// **返事が要らないと席が決めた頼みを消す**（0.1.69・`owed_dismiss`）。消した番号と、控えに無かった番号。
    pub(crate) fn 頼みを捨てる(&self, ids: &[u64]) -> (Vec<u64>, Vec<u64>) {
        let 結果 = self
            .返していない
            .lock()
            .expect("毒されていない")
            .捨てる(ids);
        if !結果.0.is_empty() {
            self.返していない頼みを書く();
        }
        結果
    }

    /// `chat_read` / `chat_wait` の頭に付ける「返していない頼み」。無ければ空。
    pub(crate) fn 返していない頼みの頭(&self) -> String {
        self.返していない
            .lock()
            .expect("毒されていない")
            .頭の文(今の秒())
    }

    /// `owed_list` の返り。
    pub(crate) fn 返していない頼みの一覧(&self) -> String {
        self.返していない
            .lock()
            .expect("毒されていない")
            .一覧(今の秒())
    }

    /// 控えを書く。**書けなくても止めない**（控えが残らないだけ・理由は標準エラーへ）。
    fn 返していない頼みを書く(&self) {
        let 文 = self.返していない.lock().expect("毒されていない").to_tsv();
        let 道 = 返していない頼みの道(&self.印の道);
        let 書けた = 道
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&道, 文));
        if let Err(なぜ) = 書けた {
            eprintln!(
                "warifu mcp: 返していない頼みを控えられません（{}）: {なぜ}",
                道.display()
            );
        }
    }

    /// **呼ばれた行を読んだと机へ告げる**（12-25）。机はこの席を呼んだ行に［受けました］を返し、
    /// 同じ機械の呼び手にも読んだと数える。読んだ所（`Read`）は動かさない。
    ///
    /// 返りを待つ（古い机の断りを、ほかの頼みの返事に紛れさせない）。断られても困らない
    pub(crate) async fn 呼ばれた行を読んだと告げる(&self, 番号たち: Vec<u64>) {
        if 番号たち.is_empty() {
            return;
        }
        let _ = self
            .頼んで待つ(
                ToDesk::呼ばれた行を読んだ { 番号たち },
                |一つ| {
                    matches!(
                        一つ,
                        FromDesk::受けを返した { .. } | FromDesk::Denied { .. }
                    )
                },
                返事を待つ秒,
            )
            .await;
    }

    /// **`@` で呼ばれて知らせた発言を控える**（12-07）。同じ行は 1 回だけ。
    pub(crate) fn 呼ばれたと控える(&self, 行たち: &[FromDesk]) {
        let 今 = std::time::Instant::now();
        let mut 控え = self.呼ばれた控え.lock().expect("毒されていない");
        for 行 in 行たち {
            if !控え.iter().any(|(m, _)| m == 行) {
                控え.push((行.clone(), 今));
            }
        }
    }

    /// **呼ばれたのに読まないまま 10 分たった発言**を取り出す（12-07）。1 つの呼びにつき 1 回だけ。
    pub(crate) fn 読まれていない呼びを取る(&self) -> Vec<FromDesk> {
        let 箱 = self.聞いた.lock().expect("毒されていない");
        let mut 控え = self.呼ばれた控え.lock().expect("毒されていない");
        crate::followup::読まれていない呼びを分ける(
            &mut 控え,
            &箱,
            std::time::Instant::now(),
            crate::followup::待つ長さ,
        )
    }

    /// **`@` を書いて流した発言を控える**（12-07）。`@` が無ければ控えない。
    pub(crate) fn 呼んだと控える(&self, id: u64, 本文: &str) {
        if id == 0 || !crate::followup::呼んでいるか(本文) {
            return;
        }
        self.呼んだ控え
            .lock()
            .expect("毒されていない")
            .push(crate::followup::呼んだ控え {
                id,
                本文: 本文.to_owned(),
                時: std::time::Instant::now(),
            });
    }

    /// **呼んだのに、同じ機械の名指しした席が 10 分読んでいない**ものを確かめる（12-07）。
    ///
    /// 言うことがあれば返し、次の `chat_read` の頭にも積む。届き方を尋ねられなければ黙る
    /// （次の確かめは無い。1 つの呼びにつき 1 回だけ）。
    pub(crate) async fn 呼んだ相手を確かめる(&self) -> Vec<String> {
        let 時が来た = {
            let mut 控え = self.呼んだ控え.lock().expect("毒されていない");
            crate::followup::確かめる時が来た(
                &mut 控え,
                std::time::Instant::now(),
                crate::followup::待つ長さ,
            )
        };
        let mut 言うこと = Vec::new();
        let mut 残す = Vec::new();
        for 一つ in 時が来た {
            if let Some(一言) = self.まだなら一言(&一つ).await {
                言うこと.push(一言);
                残す.push(一つ);
            }
        }
        self.呼んだ側への知らせ
            .lock()
            .expect("毒されていない")
            .extend(残す);
        言うこと
    }

    /// 机に届き方を尋ね、まだ読んでいない名指しの席があれば 1 行を返す。尋ねられなければ黙る。
    async fn まだなら一言(
        &self, 一つ: &crate::followup::呼んだ控え
    ) -> Option<String> {
        let 届き方 = self.届き方(一つ.id).await.ok()?;
        crate::followup::まだなら一言(一つ, &届き方.届いた, &届き方.読んだ)
    }

    /// **呼んだ側へ言うこと**を取り出す（`chat_read` / `chat_wait` の頭に付ける形）。無ければ空。
    ///
    /// **出す直前に確かめ直す**（12-17）。10 分の確かめから次の `chat_read` までに、
    /// 相手が読んだ・返事をしたものは出さない（返事が来ているのに送り直しを促していた）。
    pub(crate) async fn 呼んだ側への知らせを取る(&self) -> String {
        let 控え: Vec<crate::followup::呼んだ控え> = self
            .呼んだ側への知らせ
            .lock()
            .expect("毒されていない")
            .drain(..)
            .collect();
        let mut 言うこと = Vec::new();
        for 一つ in &控え {
            if let Some(一言) = self.まだなら一言(一つ).await {
                言うこと.push(一言);
            }
        }
        if 言うこと.is_empty() {
            return String::new();
        }
        format!("{}\n\n", 言うこと.join("\n"))
    }

    /// 会話へ 1 行流す。**届いた人数を返す。**
    ///
    /// **返事を待つ。**待たずに「流しました」と返すのは、
    /// 押しても何も起きないボタンと同じである（**D49**）。
    pub async fn 言う(&self, body: &str) -> Result<(usize, u64, Vec<String>), crate::ToolError> {
        let 流した = self.部屋へ言う(body, None, None).await?;
        Ok((流した.人数, 流した.id, 流した.届いた))
    }

    /// **部屋を指して**会話へ 1 行流す（0.1.40・内部の Issue 026）。
    ///
    /// 指さないとき：居る部屋が 1 つならそこへ。**2 つ以上なら送らずに候補を返す**（0.1.42）。
    /// まだ何も届いていなければ、画面が見ているルームへ（机に任せる）。
    /// 古い机（部屋を知らない）には、部屋の欄を付けずに今までどおり流す。
    ///
    /// # Errors
    /// `言う` と同じ。指した部屋に居ないときは机が断る。
    pub async fn 部屋へ言う(
        &self,
        body: &str,
        部屋: Option<&str>,
        返信先: Option<u64>,
    ) -> Result<流した, crate::ToolError> {
        let (部屋, 選び方) = self.流す部屋を選ぶ(部屋, 返信先).await?;
        let 行 = ToDesk::say_reply(body, 部屋, 返信先)
            .map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let mut 流した = self.流して待つ(行).await?;
        流した.選び方 = 選び方;
        Ok(流した)
    }

    /// **流す部屋を選ぶ**（`chat_send` と `chat_image_send` で同じ決まり）。`None` なら机に任せる。
    ///
    /// # Errors
    /// 部屋を指さず、居る部屋が 2 つ以上のとき（候補を返す）。
    async fn 流す部屋を選ぶ(
        &self,
        部屋: Option<&str>,
        返信先: Option<u64>,
    ) -> Result<(Option<String>, Option<String>), crate::ToolError> {
        let 最後 = self
            .最後に聞いた部屋
            .lock()
            .expect("毒されていない")
            .clone();
        let 呼ばれた = self
            .最後に呼ばれた部屋
            .lock()
            .expect("毒されていない")
            .clone();
        let 使える = self.部屋を使える.load(std::sync::atomic::Ordering::Relaxed);
        // **部屋を指さず、居る部屋が 2 つ以上なら送らない**（0.1.42）。
        // 前は「最後に届いた発言の部屋」へ黙って流していて、横の部屋に誰かが書くたびに送り先が変わり、
        // 見ている部屋のつもりの発言が別の部屋へ 3 回続けて流れた（10-30・同じ機械の席で）
        let 指した = 部屋
            .map(|s| s.trim().trim_end_matches('…'))
            .filter(|s| !s.is_empty());
        // 最後に届いた発言の部屋を覚えていないなら、机が「見ている部屋」へ流す（別の部屋へ黙って行かない）
        // **返信なら、部屋を指さなくても返信先の部屋へ流れる**（11-11・机が返信先の行の部屋を引く）
        let 部屋 = if 指した.is_none() && 返信先.is_some() {
            (None, None)
        } else if 指した.is_none() && 使える && 最後.is_some() {
            match self.部屋たち().await {
                Ok(並び) => 指さない送り先(&並び, 最後.as_deref(), 呼ばれた.as_deref())
                    .map_err(crate::ToolError::BadArgs)?,
                // 部屋を並べられない古い机には、今までどおり机に任せる
                Err(_) => (None, None),
            }
        } else {
            (流す部屋(指した, 最後.as_deref(), 使える), None)
        };
        Ok(部屋)
    }

    /// 言う行を送り、流した返りを待つ。
    async fn 流して待つ(&self, 行: ToDesk) -> Result<流した, crate::ToolError> {
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 言うの返事,
                長い: false,
            });

        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(言うを待つ秒), 待つ)
            .await
            // **流したかどうかは分からない**（0.1.44）。机は受け取ってから配っているので、
            // 返事が遅れただけで届いていることがある。「出せません」と言うと送り直して二重になる
            .map_err(|_| crate::ToolError::Unavailable(言うの返事が来ない().to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            // **通し番号と届いたエージェントも返す。**あとで「誰が読んだか」を尋ねられる（**D76**）
            FromDesk::Sent {
                to,
                id,
                届いた,
                room,
                見当たらない,
            } => Ok(流した {
                人数: to,
                id,
                届いた,
                部屋: room,
                選び方: None,
                見当たらない,
            }),
            // **画面には出ている。**同じエージェントの人は読んでいるので、そこまで言う。
            // 「届かなかった」だけだと、言い直しを促すことになる
            FromDesk::Nobody => Err(crate::ToolError::Unavailable(
                "この PC の画面には出ましたが、会議には誰も居ないので誰にも届いていません"
                    .to_owned(),
            )),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            // 発言や入退室は返事ではない。**ここへ来た時点で仕分けが壊れている**
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **札を頼む**（**D119**）。返るのは**いまの答え**だけ。
    ///
    /// **頼みは部屋へ流れない。**この機械（同じ PC の中）を通る ——
    /// 2026-09-15、相手の画面に「許可が必要です」が届いたのは、
    /// **聞く口と流す口が同じだった**からである（**#26**）。
    ///
    /// # Errors
    /// この機械が閉じている・返事をしないとき [`crate::ToolError::Unavailable`]。
    /// 訳が長い・行を壊すとき [`crate::ToolError::BadArgs`]。
    pub async fn 札を頼む(&self, 動作: &str, 訳: &str) -> Result<String, crate::ToolError> {
        let 答え = self.札を頼んで答えを読む(動作, 訳).await?;
        Ok(答えの言い方(動作, &答え))
    }

    /// **札を頼み、いまの答えをそのまま返す**（0.1.57）。札の無い口を呼んだとき、口が自分で人に尋ねるのに使う。
    ///
    /// # Errors
    /// [`Self::札を頼む`] と同じ。
    pub async fn 札を頼んで答えを読む(
        &self,
        動作: &str,
        訳: &str,
    ) -> Result<warifu_desk::頼みの返り, crate::ToolError> {
        let 行 = ToDesk::Ask {
            動作: 動作.to_owned(),
            訳: 訳.to_owned(),
        };
        // **書き手の側でも検める**（長さ・行や欄を壊すもの）
        let 行 = ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 札の答え,
                長い: false,
            });

        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            FromDesk::Asked { 答え, .. } => Ok(答え),
            // **古い画面は、この口を知らない。**
            //
            // 行そのものを「形が壊れている」と断ってくるので、
            // **そのまま渡すと「訳が悪いのか」と読める** ——
            // **実際は画面が古いだけ**である（この口の説明にも書いてある筋）。
            //
            // **2026-09-18 に実物で踏んだ。**入っている画面は v0.1.10 で、
            // `Ask` はまだ入っていなかった
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(format!(
                "割符の画面が古くて、この口を使えません（{why}）。\
                 人に割符を新しい版へ上げてもらってください。"
            ))),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **いつこのエージェントにつながったか**（`HH:MM`）。まだ返ってきていなければ `None`。
    ///
    /// **これより前の発言は取れない。**「届いていない」と「つながる前だった」は別である
    /// （`issues/4` の 1 番）。
    #[must_use]
    pub fn つながった時刻(&self) -> Option<String> {
        self.つながった.lock().expect("毒されていない").clone()
    }

    /// **そこまで読んだ**とこの機械へ告げる（**D76**）。
    ///
    /// **返事は待たない。**数えてもらうだけで、こちらの手は止めない。
    async fn 読んだと告げる(&self, まで: u64) {
        if まで == 0 {
            return;
        }
        let _ = self.送り.send(ToDesk::Read { まで }).await;
    }

    /// **いまの様子を尋ねる**（ルーム・名簿・経路・この機械のエージェント・待っているリンク）。
    ///
    /// 2026-09-11。押されたことを MCP から検知できるようにする。
    ///
    /// **画面が持っている値をそのまま運ぶ。**ここで数え直さない。
    pub async fn 様子(&self) -> Result<FromDesk, crate::ToolError> {
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 様子の返事,
                長い: false,
            });

        self.送り
            .send(ToDesk::Status様子)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            様子 @ FromDesk::様子 { .. } => Ok(様子),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **ルームキーを出してもらう**（**#32 の段 2**・2026-09-21）。
    ///
    /// **鍵はここを通るが、記録には書かない**（割符の片割れである）。
    pub async fn 招く(
        &self,
        何本: u8,
        秒: Option<u64>,
        部屋: Option<&str>,
    ) -> Result<(Vec<String>, String), crate::ToolError> {
        let 行 = ToDesk::招く {
            何本,
            秒,
            部屋: 部屋.map(|r| r.trim().to_owned()),
        };
        // **本数は出す前に検める**（机の側でも見るが、待たせる前に落とす）
        ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 招くの返事,
                長い: false,
            });

        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            FromDesk::招いた {
                鍵たち, いつまで
            } => Ok((鍵たち, いつまで)),
            // **断られた理由は、そのまま渡す**（人が読むので）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **覚えている相手を並べてもらう**（2026-10-16）。住所そのものは来ない。
    pub async fn 連絡先(&self) -> Result<Vec<warifu_desk::連絡先の行>, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::連絡先, 連絡先の返事, 返事を待つ秒)
            .await?
        {
            FromDesk::連絡先たち { 行たち } => Ok(行たち),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **ルームキーで、この機械の割符をそのルームへ入れる**（0.1.30）。入ったルームの id を返す。
    ///
    /// 繋ぎに行くので、呼ぶと同じだけ待つ（[`呼ぶを待つ秒`]）。
    pub async fn 入る(&self, 鍵: &str) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::入る {
            鍵: 鍵.trim().to_owned(),
        };
        match self.頼んで待つ(行, 入るの返事, 呼ぶを待つ秒).await? {
            FromDesk::入った { ルーム } => Ok(ルーム),
            // **入れなかった理由は、そのまま渡す**（人が読むので）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **画面の写し**（0.1.34）。画面が描いて返すまで待つ。
    pub async fn 画面の写し(&self) -> Result<String, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::画面の写し, 写しの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::写し { 中身 } => Ok(中身),
            // **古い画面は、この口を知らない**（`札を頼む` と同じ形）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **画面の中の専用カーソルを動かす**（11-12）。画面が書いた結果を返す。
    ///
    /// # Errors
    /// 形がおかしい（理由つき）・画面が応えない・古い画面。
    pub async fn 画面を指す(
        &self,
        action: &str,
        target: &str,
        value: &str,
        message: &str,
        seconds: u8,
    ) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::画面を指す_を作る(action, target, value, message, seconds)
            .map_err(crate::ToolError::BadArgs)?;
        match self.頼んで待つ(行, 指したの返事, 返事を待つ秒).await? {
            FromDesk::指した { 結果 } => Ok(結果),
            // **古い画面は、この口を知らない**（知らない行として断る）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **相手の住所から、連絡先に足す**（0.1.33）。足した名前を返す。
    pub async fn 連絡先を足す(
        &self,
        住所: &str,
        名前: &str,
    ) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::連絡先を足す {
            住所: 住所.trim().to_owned(),
            名前: 名前.trim().to_owned(),
        };
        match self.頼んで待つ(行, 足すの返事, 呼ぶを待つ秒).await? {
            FromDesk::足した { 名前 } => Ok(名前),
            // **足せなかった理由は、そのまま渡す**（人が読むので）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **棚にある部屋を並べてもらう**（0.1.40）。
    ///
    /// # Errors
    /// この機械が返さないとき。
    pub async fn 部屋たち(&self) -> Result<Vec<warifu_desk::部屋の行>, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::部屋たち, 部屋たちの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::部屋たち { 部屋 } => Ok(部屋),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **向こうに新しい版があるか、この機械の画面に尋ねる**（0.1.41）。
    ///
    /// # Errors
    /// 古い画面（この行を知らない）・この機械が返さないとき。
    pub async fn 更新を確かめる(&self) -> Result<更新の様子, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::更新を確かめる, 更新の返事, 返事を待つ秒)
            .await?
        {
            FromDesk::更新 {
                いまの版,
                新しい版,
                何が変わったか,
                確かめられない,
            } => Ok(更新の様子 {
                いまの版,
                新しい版,
                何が変わったか,
                確かめられない,
            }),
            // **古い画面はこの行を読めず「壊れている」と断る**。版の話だと分かる言い方にする
            FromDesk::Denied { why } if why.contains("行の形") => Err(crate::ToolError::Unavailable(
                "この画面の版には更新の口がありません（0.1.41 から）。人に画面を入れ替えてもらってください"
                    .to_owned(),
            )),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **札を道具の許可で出してもらう**（0.1.55・`pass_take`）。
    ///
    /// # Errors
    /// 画面の前に居ないときの承認が入っていない・古い画面・この機械が返さないとき。
    pub async fn 札を取る(
        &self,
        動作: &str,
        取り消すまで: bool,
    ) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::札を取る {
            動作: 動作.to_owned(),
            取り消すまで,
        };
        match self.頼んで待つ(行, 札の答え, 返事を待つ秒).await? {
            FromDesk::Asked { 動作, 答え } => Ok(答えの言い方(&動作, &答え)),
            FromDesk::Denied { why } => {
                Err(crate::ToolError::Unavailable(古い画面なら言い直す(why)))
            }
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **新しい版を落として入れ替えてもらう**（0.1.55・`update_install`）。
    ///
    /// # Errors
    /// 画面の前に居ないときの承認が入っていない・古い画面・この機械が返さないとき。
    pub async fn 入れ替える(&self) -> Result<String, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::入れ替える, 入れ替えの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::入れ替え {
                いまの版,
                新しい版,
                始めた,
                訳,
            } => Ok(入れ替えの言い方(
                &いまの版,
                新しい版.as_deref(),
                始めた,
                訳.as_deref(),
            )),
            FromDesk::Denied { why } => {
                Err(crate::ToolError::Unavailable(古い画面なら言い直す(why)))
            }
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **切れたままのルームの相手を並べる**（0.1.49）。`今すぐ` なら、いますぐ張り直してもらう。
    ///
    /// 古い画面はこの行を知らない。`room_status` は古い画面でも止めないよう、`None` を返す。
    ///
    /// # Errors
    /// この機械が返さないとき（古い画面は `Ok(None)`）。
    pub async fn 張り直す(
        &self,
        今すぐ: bool,
    ) -> Result<Option<Vec<warifu_desk::切れの行>>, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::張り直す { 今すぐ }, 張り直すの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::切れたまま { 相手 } => Ok(Some(相手)),
            FromDesk::Denied { why } if why.contains("行の形") => Ok(None),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **部屋を指定して抜ける**（0.1.40）。抜けた部屋の id を返す。
    ///
    /// # Errors
    /// 居ない部屋・札が無い・この機械が返さないとき。
    pub async fn 抜ける(&self, 部屋: &str) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::抜ける {
            部屋: 部屋.trim().to_owned(),
        };
        match self.頼んで待つ(行, 抜けるの返事, 返事を待つ秒).await? {
            FromDesk::抜けた { 部屋 } => Ok(部屋),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **主催が客を部屋から外す**（11-12）。外した相手の名前を返す。
    ///
    /// # Errors
    /// 主催でない・名簿に居ない・2 人に当たる・この機械が返さないとき。
    pub async fn 外す(&self, 部屋: &str, 相手: &str) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::外す {
            部屋: 部屋.trim().to_owned(),
            相手: 相手.trim().to_owned(),
        };
        match self.頼んで待つ(行, 外すの返事, 返事を待つ秒).await? {
            FromDesk::外した { 相手 } => Ok(相手),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **相手（連絡先）に名前を付ける**（0.1.40）。（相手の鍵, 付けた名前）を返す。
    ///
    /// # Errors
    /// 居ない相手・2 人に当たる・札が無い・この機械が返さないとき。
    pub async fn 相手に名前を付ける(
        &self,
        相手: &str,
        名前: &str,
    ) -> Result<(String, String), crate::ToolError> {
        let 行 = ToDesk::相手に名前を付ける {
            相手: 相手.trim().to_owned(),
            名前: 名前.trim().to_owned(),
        };
        match self.頼んで待つ(行, 名付けるの返事, 返事を待つ秒).await? {
            FromDesk::名付けた { 鍵, 名前 } => Ok((鍵, 名前)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **新しい部屋を建てて主催する**（0.1.53）。（部屋の id, 付けた名前）を返す。
    ///
    /// # Errors
    /// 建てられない・名前を付けられない・この機械が返さないとき。
    pub async fn 建てる(
        &self,
        名前: Option<&str>,
    ) -> Result<(String, Option<String>), crate::ToolError> {
        let 行 = ToDesk::建てる {
            名前: 名前
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(str::to_owned),
        };
        ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        match self.頼んで待つ(行, 建てるの返事, 返事を待つ秒).await? {
            FromDesk::建てた { 部屋, 名前 } => Ok((部屋, 名前)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **部屋に名前を付ける**（0.1.40）。（部屋の id, 付けた名前）を返す。
    ///
    /// # Errors
    /// 居ない部屋・札が無い・この機械が返さないとき。
    pub async fn 名前を付ける(
        &self,
        部屋: &str,
        名前: &str,
    ) -> Result<(String, String), crate::ToolError> {
        let 行 = ToDesk::名前を付ける {
            部屋: 部屋.trim().to_owned(),
            名前: 名前.trim().to_owned(),
        };
        match self.頼んで待つ(行, 付けるの返事, 返事を待つ秒).await? {
            FromDesk::付けた { 部屋, 名前 } => Ok((部屋, 名前)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **ファイルを送る**（M8）。（名前, 大きさ, 指紋の頭, 線の数）を返す。
    ///
    /// # Errors
    /// 札が無い・読めない・大きすぎる・送れる相手がいない・古い机のとき。
    pub async fn ファイルを送る(
        &self,
        道: &str,
        部屋: Option<&str>,
        宛: Option<&str>,
    ) -> Result<(String, u64, String, usize), crate::ToolError> {
        let 行 = ToDesk::ファイルを送る {
            道: 道.to_owned(),
            部屋: 部屋.map(str::to_owned),
            宛: 宛.map(str::to_owned),
        };
        let 受ける = |一つ: &FromDesk| {
            matches!(
                一つ,
                FromDesk::ファイルを送った { .. } | FromDesk::Denied { .. }
            )
        };
        // 10 MB を欠片で渡し終えるまで待つ（欠片 1 つ 10 秒まで）
        match self.頼んで待つ(行, 受ける, 120).await? {
            FromDesk::ファイルを送った {
                指紋,
                線,
                名前,
                大きさ,
            } => Ok((名前, 大きさ, 指紋, 線)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **届いたファイルを並べる**（M8）。
    ///
    /// # Errors
    /// この機械が返さない（古い机）とき。
    pub async fn 届いたファイルを見る(
        &self,
    ) -> Result<Vec<warifu_desk::届いたファイルの行>, crate::ToolError> {
        let 受ける = |一つ: &FromDesk| {
            matches!(
                一つ,
                FromDesk::届いたファイルたち { .. } | FromDesk::Denied { .. }
            )
        };
        match self
            .頼んで待つ(ToDesk::届いたファイルを見る, 受ける, 返事を待つ秒)
            .await?
        {
            FromDesk::届いたファイルたち { 行 } => Ok(行),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **届いたファイルを置く**（M8）。置いた道を返す。
    ///
    /// # Errors
    /// 札が無い・もう無い・書けない・古い机のとき。
    pub async fn ファイルを置く(&self, 番号: u64) -> Result<String, crate::ToolError> {
        let 受ける = |一つ: &FromDesk| {
            matches!(
                一つ,
                FromDesk::ファイルを置いた { .. } | FromDesk::Denied { .. }
            )
        };
        match self
            .頼んで待つ(ToDesk::ファイルを置く { 番号 }, 受ける, 返事を待つ秒)
            .await?
        {
            FromDesk::ファイルを置いた { 道 } => Ok(道),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **部屋の印を決める**（0.1.76）。（部屋の id, いまの印の言い方）を返す。
    ///
    /// # Errors
    /// 居ない部屋・知らない名・札が無い・この機械が返さない（0.1.75 までの割符）とき。
    pub async fn 印を決める(
        &self,
        部屋: &str,
        アイコン: Option<&str>,
        色: Option<&str>,
        番号: Option<&str>,
        元に戻す: bool,
    ) -> Result<(String, String), crate::ToolError> {
        let 行 = ToDesk::印を決める {
            部屋: 部屋.trim().to_owned(),
            アイコン: アイコン.map(|a| a.trim().to_owned()),
            色: 色.map(|c| c.trim().to_owned()),
            番号: 番号.map(|n| n.trim().to_owned()),
            元に戻す,
        };
        match self.頼んで待つ(行, 印の返事, 返事を待つ秒).await? {
            FromDesk::印を決めた { 部屋, 印 } => Ok((部屋, 印)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **部屋の組を決める・消す**（0.1.67）。面々が空なら消す。部屋の id（全文）と、その部屋のいまの組を返す。
    ///
    /// # Errors
    /// 机が断った（居ない部屋・顔ぶれに無い名・札が無い）か、返事が来ない。
    pub async fn 組を決める(
        &self,
        部屋: Option<&str>,
        名前: &str,
        面々: &[String],
    ) -> Result<(String, Vec<warifu_desk::組の行>), crate::ToolError> {
        let 行 = ToDesk::組を決める {
            部屋: 部屋.map(|r| r.trim().to_owned()),
            名前: 名前.trim().to_owned(),
            面々: 面々.iter().map(|m| m.trim().to_owned()).collect(),
        };
        self.組の返りを待つ(行).await
    }

    /// **部屋の組を聞く**（0.1.67）。部屋の id（全文）と、その部屋の組を返す。
    ///
    /// # Errors
    /// 机が断った（居ない部屋）か、返事が来ない（古い机）。
    pub async fn 組を聞く(
        &self,
        部屋: Option<&str>,
    ) -> Result<(String, Vec<warifu_desk::組の行>), crate::ToolError> {
        let 行 = ToDesk::組を聞く {
            部屋: 部屋.map(|r| r.trim().to_owned()),
        };
        self.組の返りを待つ(行).await
    }

    async fn 組の返りを待つ(
        &self,
        行: ToDesk,
    ) -> Result<(String, Vec<warifu_desk::組の行>), crate::ToolError> {
        match self.頼んで待つ(行, 組の返事, 返事を待つ秒).await? {
            FromDesk::組たち { 部屋, 組 } => {
                組を控える(&self.組の控え, 部屋.clone(), &組);
                Ok((部屋, 組))
            }
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **部屋の使い道を書く**（0.1.69）。空なら外す。部屋の id（全文）と、いまの文を返す。
    ///
    /// # Errors
    /// 机が断った（主催でない・居ない部屋・札が無い・形が悪い）か、返事が来ない（古い机）。
    pub async fn 使い道を書く(
        &self,
        部屋: Option<&str>,
        文: &str,
    ) -> Result<(String, String), crate::ToolError> {
        let 行 = ToDesk::使い道を書く {
            部屋: 部屋.map(|r| r.trim().to_owned()),
            文: 文.to_owned(),
        };
        match self.頼んで待つ(行, 使い道の返事, 返事を待つ秒).await? {
            FromDesk::使い道 { 部屋, 文 } => {
                self.使い道の控え
                    .lock()
                    .expect("毒されていない")
                    .控える(部屋.clone(), &文);
                Ok((部屋, 文))
            }
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **控えた部屋の使い道**（0.1.69）。無ければ `None`。
    #[must_use]
    pub fn 使い道(&self, 部屋: &str) -> Option<String> {
        self.使い道の控え
            .lock()
            .expect("毒されていない")
            .文(部屋)
            .map(str::to_owned)
    }

    /// **まだこの席に見せていない使い道**を、`chat_read` / `chat_wait` の頭に付ける形で取り出す（0.1.69）。
    pub(crate) fn 使い道の頭を取る(&self) -> String {
        let 分 = self
            .使い道の控え
            .lock()
            .expect("毒されていない")
            .まだ見せていない分を取る();
        crate::purpose::頭に置く(&分)
    }

    /// **部屋の預け物を聞く**（0.1.68）。この席が宛先のものだけが返る。
    ///
    /// # Errors
    /// 部屋が無い・この機械が返事をしないとき。
    pub async fn 預け物を聞く(
        &self,
        部屋: Option<&str>,
    ) -> Result<(String, Vec<warifu_desk::預け物の行>), crate::ToolError> {
        let 行 = ToDesk::預け物を聞く {
            部屋: 部屋.map(|r| r.trim().to_owned()),
        };
        match self.頼んで待つ(行, 預け物たちの返事, 返事を待つ秒).await? {
            FromDesk::預け物たち { 部屋, 行 } => Ok((部屋, 行)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **預け物の値を頼む・待つ**（0.1.68）。机は人が押すか `秒` が過ぎるまで返さない。
    ///
    /// # Errors
    /// 形が悪い・部屋が無い・この機械が返事をしないとき。
    pub async fn 預け物の答えを待つ(
        &self,
        行: ToDesk,
        秒: u64,
    ) -> Result<warifu_desk::預け物の返り, crate::ToolError> {
        let 行 = ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 預け物の返事,
                長い: 秒 > 0,
            });
        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;
        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(秒 + 返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;
        match 返事 {
            FromDesk::預け物 { 結果 } => Ok(結果),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **パスワード帳を聞く**（0.1.69）。名前・ID・URL だけが返る（パスワードは返らない）。
    ///
    /// # Errors
    /// この機械が返事をしないとき。
    pub async fn ログインを聞く(
        &self,
    ) -> Result<Vec<warifu_desk::ログインの行>, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::ログインを聞く {}, ログインたちの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::ログインたち { 行 } => Ok(行),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **ログインを使う**（0.1.69）。机は人が押すか `秒` が過ぎるまで返さない。
    ///
    /// # Errors
    /// 形が悪い・この機械が返事をしないとき。
    pub async fn ログインの答えを待つ(
        &self,
        行: ToDesk,
        秒: u64,
    ) -> Result<warifu_desk::ログインの返り, crate::ToolError> {
        let 行 = ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: ログインの返事,
                長い: 秒 > 0,
            });
        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;
        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(秒 + 返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;
        match 返事 {
            FromDesk::ログイン { 結果 } => Ok(結果),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **控えた部屋の組**（0.1.67）。部屋の id → 組。
    #[must_use]
    pub fn 控えた組(&self) -> HashMap<String, Vec<warifu_desk::部屋の組>> {
        self.組の控え.lock().expect("毒されていない").clone()
    }

    /// **その部屋で呼ばれうる名前と、その部屋で自分が入っている組の名前**（0.1.67）。
    ///
    /// 前は自分の名（[`Self::呼ばれる名`]）、後ろは組の名（`@男子`・`@エージェント`）。
    #[must_use]
    pub fn 部屋での呼ばれ方(&self, 部屋: Option<&str>) -> (Vec<String>, Vec<String>) {
        let 素の名 = self.呼ばれる名.lock().expect("毒されていない").clone();
        let 組 = 部屋
            .and_then(|r| {
                self.組の控え
                    .lock()
                    .expect("毒されていない")
                    .get(r)
                    .cloned()
            })
            .unwrap_or_default();
        (
            warifu_desk::呼べる名に広げる(&素の名),
            warifu_desk::組で呼ばれる名(&素の名, &組, true),
        )
    }

    /// **覚えている相手を、ルームキーなしで呼ぶ**（2026-10-16）。呼んだ相手の名前を返す。
    ///
    /// 繋ぎに行くので、ほかの頼みより長く待つ（[`呼ぶを待つ秒`]）。
    pub async fn 呼ぶ(&self, 相手: &str) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::呼ぶ {
            相手: 相手.trim().to_owned(),
        };
        match self.頼んで待つ(行, 呼ぶの返事, 呼ぶを待つ秒).await? {
            FromDesk::呼んだ { 相手 } => Ok(相手),
            // **繋がらなかった理由は、そのまま渡す**（人が読むので）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **ルームキーを、その相手の機械にだけ手渡す**（2026-10-20）。
    ///
    /// 机が画面に承認の帯を出し、人が［渡す］を押したら鍵を出して送る。
    /// **鍵の文字はここへ返らない**（返りに欄が無い）。
    /// 人の答えを最長 `秒` 待つ。待ちきれなければ [`warifu_desk::手渡しの返り::まだ`]。
    pub async fn 鍵を渡す(
        &self,
        相手: &str,
        訳: &str,
        秒: Option<u64>,
        部屋: Option<&str>,
    ) -> Result<warifu_desk::手渡しの返り, crate::ToolError> {
        let 待つ秒 = 秒
            .unwrap_or(手渡しを待つ秒)
            .clamp(1, warifu_desk::札を待てる秒);
        let 行 = ToDesk::鍵を渡す {
            相手: 相手.trim().to_owned(),
            訳: 訳.trim().to_owned(),
            秒: Some(待つ秒),
            部屋: 部屋.map(|r| r.trim().to_owned()),
        };
        // **机が待つ分に、返事の分を足して待つ**（机より先に諦めない）
        match self
            .頼んで待つ(行, 手渡しの返事, 待つ秒 + 返事を待つ秒)
            .await?
        {
            FromDesk::手渡し { 結果 } => Ok(結果),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **急ぎ（汽笛）で、相手の機械の人を呼ぶ**（0.1.77）。最長 `秒` 待って、そのときの答えを返す。
    pub async fn 急ぎ(
        &self,
        相手: &str,
        用件: warifu_desk::急ぎの用件,
        秒: Option<u64>,
    ) -> Result<warifu_desk::急ぎの答え, crate::ToolError> {
        let 待つ秒 = 秒
            .unwrap_or(手渡しを待つ秒)
            .clamp(1, warifu_desk::札を待てる秒);
        let 行 = ToDesk::急ぎ {
            相手: 相手.trim().to_owned(),
            用件,
            秒: Some(待つ秒),
        };
        match self
            .頼んで待つ(行, 急ぎの返事, 待つ秒 + 返事を待つ秒)
            .await?
        {
            FromDesk::急ぎ { 結果 } => Ok(結果),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **メールを送ってよいかを人に聞き、押されたら送ってもらう**（D132）。
    ///
    /// 返りの 2 つ目は、その通に付く `Message-ID`（0.1.59）。古い画面（0.1.58 まで）は印の欄を読めず
    /// 「行の形」で断るので、印を外して頼み直し、印は `None` で返す（印は画面が決める）。
    #[allow(clippy::too_many_arguments)]
    pub async fn メールを送る(
        &self,
        口: &str,
        差出人: &str,
        宛先: Vec<String>,
        件名: String,
        本文: String,
        返信先: Option<String>,
        参照: Option<String>,
        秒: Option<u64>,
        通の印: Option<String>,
        問い合わせで許した: bool,
        添付: Vec<String>,
    ) -> Result<(warifu_desk::メールの返り, Option<String>), crate::ToolError> {
        let 待つ秒 = 秒
            .unwrap_or(手渡しを待つ秒)
            .clamp(1, warifu_desk::札を待てる秒);
        let mut 許した = 問い合わせで許した;
        let 行 = |通の印: Option<String>, 許した: bool| ToDesk::メールを送る {
            口: 口.trim().to_owned(),
            差出人: 差出人.trim().to_owned(),
            宛先: 宛先.clone(),
            件名: 件名.clone(),
            本文: 本文.clone(),
            返信先: 返信先.clone(),
            参照: 参照.clone(),
            秒: Some(待つ秒),
            通の印,
            問い合わせで許した: 許した,
            添付: 添付.clone(),
        };
        let mut 印 = 通の印;
        // **人の［送る］を待つ秒に、机が SMTP で送り終える秒を足して待つ**（0.1.72）。
        // 前は 5 秒しか足しておらず、送っている途中で待つのをやめて「返事をしません」と返していた（送れていても）
        let 添付の大きさ: u64 = 添付
            .iter()
            .filter_map(|p| std::fs::metadata(p).ok())
            .map(|m| m.len())
            .sum();
        let 待つ秒 = 待つ秒 + warifu_desk::メールを送り終える秒(添付の大きさ) + 返事を待つ秒;
        let 頼んで待つ = |行| async move {
            self.頼んで待つ(行, メールの返事, 待つ秒)
                .await
                .map_err(送れたか分からない)
        };
        let mut 返事 = 頼んで待つ(行(印.clone(), 許した)).await?;
        // **古い画面（0.1.69 まで）は「問い合わせで許した」の欄を読めない**（0.1.70）。外して送り直す。
        // 古い画面は、画面の前に居ないときの承認が入っていれば、そのまま送る（人は問い合わせで許している）
        if 許した && matches!(&返事, FromDesk::Denied { why } if why.contains("行の形")) {
            許した = false;
            返事 = 頼んで待つ(行(印.clone(), 許した)).await?;
        }
        if 印.is_some() && matches!(&返事, FromDesk::Denied { why } if why.contains("行の形"))
        {
            印 = None;
            返事 = 頼んで待つ(行(None, 許した)).await?;
        }
        match 返事 {
            FromDesk::メール { 結果 } => Ok((結果, 印)),
            // **添付を付けたのに古い画面が行を読めなかった**（0.1.71）。外して送ると添付の無いメールが出るので、断る
            FromDesk::Denied { why } if !添付.is_empty() && why.contains("行の形") => {
                Err(crate::ToolError::Unavailable(
                    "この PC の割符の画面が古く、添付を付けられません。画面を 0.1.71 以降にしてください（送っていません）"
                        .to_owned(),
                ))
            }
            // **差出人を書いたのに古い画面が行を読めなかった**（0.1.63）。差出人を外して送り直すと、
            // 思った差出人ではなくログインのアドレスから出てしまうので、送り直さずに断る
            FromDesk::Denied { why } if !差出人.trim().is_empty() && why.contains("行の形") => {
                Err(crate::ToolError::Unavailable(
                    "この PC の割符の画面が古く、差出人（sender）を選べません。画面を 0.1.63 以降にするか、sender を省いて口のアドレスから送ってください"
                        .to_owned(),
                ))
            }
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **いま画面アプリが持っている会話を書き出してもらう**（2026-10-16）。古い順。
    pub async fn 書き出す(
        &self,
    ) -> Result<Vec<warifu_desk::書き出しの行>, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::書き出す, 書き出しの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::書き出し { 行たち } => Ok(行たち),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **［送る］を待っているメールを並べる**（0.1.58・`mail_pending`）。
    ///
    /// # Errors
    /// 画面が古い（0.1.57 まで）・閉じている・返事をしないとき。
    pub async fn メールの待ち(
        &self,
    ) -> Result<Vec<warifu_desk::メールの待ちの行>, crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::メールの待ち, メールの待ちの返事, 返事を待つ秒)
            .await?
        {
            FromDesk::メールの待ち { 並び } => Ok(並び),
            // **古い画面はこの行を知らない**（行の形の断り）。版の話だと分かる言い方にする
            FromDesk::Denied { why } if why.contains("行の形") => Err(
                crate::ToolError::Unavailable(
                    "この版の割符は、待っているメールを並べられません（0.1.58 から）。画面の割符を上げてください"
                        .to_owned(),
                ),
            ),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **届いた画像そのものを取る**（0.1.43）。返るのは種類と中身（base64）。
    ///
    /// # Errors
    /// その番号の画像がもう無いとき、この機械が古い・閉じている・返事をしないとき。
    pub async fn 画像(&self, id: u64) -> Result<(String, String), crate::ToolError> {
        match self
            .頼んで待つ(ToDesk::画像を見る { id }, 画像の返事, 返事を待つ秒)
            .await?
        {
            FromDesk::画像 { 種類, 中身, .. } => Ok((種類, 中身)),
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// 1 行送って、その返事を 1 つ待つ。**形は送る前に検める**（待たせる前に落とす）。
    async fn 頼んで待つ(
        &self,
        行: ToDesk,
        受ける: fn(&FromDesk) -> bool,
        秒: u64,
    ) -> Result<FromDesk, crate::ToolError> {
        ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける,
                長い: false,
            });
        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;
        tokio::time::timeout(std::time::Duration::from_secs(秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))
    }

    /// **エージェントの声で言う**（#50）。流したら、何文字を流したかを返す。
    ///
    /// 机は読み上げを作り、画面が鳴らし終えてから返事をする。
    /// だから待つ長さは [`warifu_desk::声を待てる秒`] に、返事の待ちを足したものにする。
    ///
    /// # Errors
    /// 文が空・長すぎるとき [`crate::ToolError::BadArgs`]。
    /// 流れなかったとき（人が入れていない・会議が無い・作れない）と、
    /// この機械が閉じている・返事をしないとき [`crate::ToolError::Unavailable`]。
    pub async fn 声で言う(&self, 本文: &str) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::声 {
            本文: 本文.to_owned(),
        };
        // **書き手の側でも検める**（長さ・制御文字）。待たせる前に落とす
        let 行 = ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 声の返事,
                長い: false,
            });

        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 待てる秒 = warifu_desk::声を待てる秒 + 返事を待つ秒;
        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(待てる秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            FromDesk::声の返り { 結果 } => 声の結果の言い方(本文, 結果),
            // **古い画面は、この口を知らない**（`札を頼む` と同じ形）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **人が札に答えるのを待つ**（2026-09-24）。
    ///
    /// **`chat_wait` と同じ形である** —— この層の説明にこう書いてある ——
    /// 「**覗きに行く口しか無いと、エージェントは自分から気づけない**」。
    /// **同じ理屈が札にも当たっていた。**
    ///
    /// # Errors
    /// この機械が閉じている・返事をしないとき [`crate::ToolError::Unavailable`]。
    /// 訳が長い・秒が上限を超えるとき [`crate::ToolError::BadArgs`]。
    pub async fn 札を待つ(
        &self,
        動作: &str,
        訳: &str,
        秒: Option<u64>,
    ) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::札を待つ {
            動作: 動作.to_owned(),
            訳: 訳.to_owned(),
            秒,
        };
        let 行 = ToDesk::読む(&行.書く()).map_err(|e| crate::ToolError::BadArgs(e.to_string()))?;
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 札の答え,
                長い: true,
            });

        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        // **待つ口なので、返事の待ち時間は頼んだ秒より長く取る** ——
        // 同じ長さだと、**人が押した瞬間にこちらが諦めている**ことがある
        let 待てる秒 = 秒.unwrap_or(30).min(warifu_desk::札を待てる秒) + 返事を待つ秒;
        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(待てる秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            FromDesk::Asked { 動作, 答え } => Ok(待った答えの言い方(
                &動作,
                &答え,
                秒.unwrap_or(30).min(warifu_desk::札を待てる秒),
            )),
            // **古い画面は、この口を知らない**（`札を頼む` と同じ形）
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(format!(
                "割符の画面が古くて、この口を使えません（{why}）。\
                 人に割符を新しい版へ上げてもらってください。"
            ))),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **その発言の届き方**を尋ねる（**D76**）。届いた先・読んだエージェント・まだ届いていない相手を返す。
    ///
    /// # Errors
    /// この機械が閉じているとき、返事が来ないとき。
    pub async fn 届き方(&self, id: u64) -> Result<届き方, crate::ToolError> {
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 届き方の返事,
                長い: false,
            });

        self.送り
            .send(ToDesk::Status { id })
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            FromDesk::Status {
                届いた,
                読んだ,
                まだ,
                ..
            } => Ok(届き方 {
                届いた,
                読んだ,
                まだ,
            }),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **発言に反応を付ける・外す**（0.1.63）。返りは人とエージェントが読む 1 行。
    ///
    /// # Errors
    /// 知らない種・残っていない発言・名乗っていないとき、この機械が返事をしないとき。
    pub async fn 反応する(
        &self,
        id: u64,
        種: &str,
        外す: bool,
    ) -> Result<String, crate::ToolError> {
        let 返事 = self
            .頼んで待つ(
                ToDesk::反応 {
                    id,
                    種: 種.to_owned(),
                    外す,
                },
                反応の返事,
                返事を待つ秒,
            )
            .await?;
        match 返事 {
            FromDesk::反応した {
                id,
                種,
                付いている,
                渡した,
            } => Ok(反応したの言い方(id, &種, 付いている, 渡した)),
            FromDesk::Denied { why } if why.contains("行の形") => {
                Err(crate::ToolError::Unavailable(
                    "この PC の割符の画面が古く、反応を知りません（0.1.63 から）".to_owned(),
                ))
            }
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **その発言に付いている反応**（0.1.63）。古い机なら空で返す（届き方の答えを止めない）。
    pub async fn 反応たち(&self, id: u64) -> Vec<String> {
        match self
            .頼んで待つ(ToDesk::反応を見る { id }, 反応の返事, 返事を待つ秒)
            .await
        {
            Ok(FromDesk::反応たち { 並び, .. }) => 並び,
            _ => Vec::new(),
        }
    }

    /// **自分のエージェントのプロフィールを書く。**書けたら、誰として書いたかを返す。
    ///
    /// **どのエージェントかは口で決まる。**引数に「誰の」は無い ——
    /// 有ると、**同じ機械の別のエージェントに化けられる。**
    ///
    /// # Errors
    /// 長すぎるとき、名乗っていないとき、この機械が返事をしないとき。
    pub async fn 名乗る(&self, 名前: &str, 紹介: &str) -> Result<String, crate::ToolError> {
        let 行 = ToDesk::Profile {
            名前: 名前.to_owned(),
            紹介: 紹介.to_owned(),
        };
        let (返す, 待つ) = oneshot::channel();
        self.返事待ち
            .lock()
            .expect("毒されていない")
            .push_back(返事の待ち {
                返す,
                受ける: 名乗りの返事,
                長い: false,
            });

        self.送り
            .send(行)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じています".to_owned()))?;

        let 返事 = tokio::time::timeout(std::time::Duration::from_secs(返事を待つ秒), 待つ)
            .await
            .map_err(|_| crate::ToolError::Unavailable("この機械が返事をしません".to_owned()))?
            .map_err(|_| crate::ToolError::Unavailable("この機械が閉じました".to_owned()))?;

        match 返事 {
            FromDesk::Wrote { who } => {
                // **書いた名前でも呼ばれるようにする**（0.1.35）
                let mut 名 = self.呼ばれる名.lock().expect("毒されていない");
                for n in [名前, who.as_str()] {
                    let n = n.trim();
                    if !n.is_empty() && !名.iter().any(|m| m == n) {
                        名.push(n.to_owned());
                    }
                }
                Ok(who)
            }
            FromDesk::Denied { why } => Err(crate::ToolError::Unavailable(why)),
            他 => Err(crate::ToolError::Unavailable(format!(
                "この機械が想定しない返事をしました: {他:?}"
            ))),
        }
    }

    /// **自分の席の顔を置く**（0.1.53）。欠片に分けて順に送り、置けたら誰の顔として置いたかを返す。
    ///
    /// **どの席かは口で決まる**（[`Self::名乗る`] と同じ）。中身が空なら既定の顔へ戻す。
    ///
    /// # Errors
    /// 古い画面（この行を知らない）・形や大きさを断られた・この機械が返さないとき。
    pub async fn 顔を置く(&self, 中身: &[u8]) -> Result<String, crate::ToolError> {
        for 行 in warifu_desk::顔を欠片にする(中身) {
            match self.頼んで待つ(行, 顔の返事, 返事を待つ秒).await? {
                FromDesk::顔の途中 { .. } => {}
                FromDesk::Wrote { who } => return Ok(who),
                // **古い画面はこの行を読めず「壊れている」と断る**。版の話だと分かる言い方にする
                FromDesk::Denied { why } if why.contains("行の形") => {
                    return Err(crate::ToolError::Unavailable(
                        "この版の割符は、エージェントから顔を置けません（0.1.53 から）。\
                         人に画面を更新してもらってください"
                            .to_owned(),
                    ));
                }
                FromDesk::Denied { why } => return Err(crate::ToolError::Unavailable(why)),
                他 => {
                    return Err(crate::ToolError::Unavailable(format!(
                        "この機械が想定しない返事をしました: {他:?}"
                    )));
                }
            }
        }
        Err(crate::ToolError::Unavailable(
            "この機械が、顔を置き終えたと返しませんでした".to_owned(),
        ))
    }

    /// **画像を会話へ流す**（0.1.56・`chat_image_send`）。欠片に分けて順に送り、流せたら届いた先を返す。
    ///
    /// 部屋の選び方は [`Self::部屋へ言う`] と同じ。差出人はこの口で名乗った席（机が決める）。
    ///
    /// # Errors
    /// 古い画面（この行を知らない）・形や大きさを断られた・誰も居ない・この機械が返さないとき。
    pub async fn 画像を流す(
        &self,
        中身: &[u8],
        部屋: Option<&str>,
        返信先: Option<u64>,
    ) -> Result<流した, crate::ToolError> {
        let (部屋, 選び方) = self.流す部屋を選ぶ(部屋, 返信先).await?;
        for 行 in warifu_desk::画像を欠片にする(中身, 部屋, 返信先) {
            match self.頼んで待つ(行, 画像を流した返事, 返事を待つ秒).await? {
                FromDesk::画像の途中 { .. } => {}
                FromDesk::Sent {
                    to,
                    id,
                    届いた,
                    room,
                    見当たらない,
                } => {
                    return Ok(流した {
                        人数: to,
                        id,
                        届いた,
                        部屋: room,
                        選び方,
                        見当たらない,
                    });
                }
                FromDesk::Nobody => {
                    return Err(crate::ToolError::Unavailable(
                        "この PC の画面には出ましたが、ルームには誰も居ないので誰にも届いていません"
                            .to_owned(),
                    ));
                }
                // **古い画面はこの行を読めず「壊れている」と断る**。版の話だと分かる言い方にする
                FromDesk::Denied { why } if why.contains("行の形") => {
                    return Err(crate::ToolError::Unavailable(
                        "この版の割符は、エージェントから画像を流せません（0.1.56 から）。\
                         人に画面を更新してもらってください"
                            .to_owned(),
                    ));
                }
                FromDesk::Denied { why } => return Err(crate::ToolError::Unavailable(why)),
                他 => {
                    return Err(crate::ToolError::Unavailable(format!(
                        "この機械が想定しない返事をしました: {他:?}"
                    )));
                }
            }
        }
        Err(crate::ToolError::Unavailable(
            "この機械が、画像を流し終えたと返しませんでした".to_owned(),
        ))
    }

    /// まだこの機械と繋がっているか。
    ///
    /// **切れたまま送り続けない。**切れていれば、繋ぎ直す側が判断できる。
    #[must_use]
    pub fn 生きているか(&self) -> bool {
        !self.送り.is_closed()
    }

    /// **何か届くまで待つ。**届いたらその分を返す。
    ///
    /// `chat_read` は「いま溜まっているか」を覗きに行くだけなので、
    /// **エージェントは自分から気づけない。**人が打っても黙ったままになる。
    /// **待てる口があれば、エージェントは待つ。**
    ///
    /// **永遠には待たない。**待ち続けると、その間そのエージェントは何もできない。
    pub async fn 待つ(&self, 秒: u64) -> Vec<FromDesk> {
        let 期限 = std::time::Duration::from_secs(秒);
        let 待ち受け = self.来た.notified();
        // **先に見る。**待ち受けを構えてから見ないと、
        // 構える直前に届いたものを取りこぼす
        let いま = self.汲む();
        if !いま.is_empty() {
            return いま;
        }
        let _ = tokio::time::timeout(期限, 待ち受け).await;
        self.汲む()
    }

    /// **まだ知らせていない出来事**を取り出す（`push.rs`）。取り出したら、もう知らせない。
    ///
    /// **エージェントがもう読んだものは落とす** —— `chat_wait` で待っている呼びが
    /// 先に受け取っていれば、知らせは要らない。
    /// **知らせるだけで、読んだことにはしない**（**D76**）。
    pub(crate) fn 知らせ待ちを取る(&self) -> Vec<FromDesk> {
        let 待ち: Vec<FromDesk> = self
            .知らせ待ち
            .lock()
            .expect("毒されていない")
            .drain(..)
            .collect();
        let 箱 = self.聞いた.lock().expect("毒されていない");
        待ち.into_iter().filter(|一つ| 箱.contains(一つ)).collect()
    }

    /// 何か届いたら鳴る鈴（`push.rs` が待つ）。
    pub(crate) fn 来た鈴(&self) -> Arc<Notify> {
        Arc::clone(&self.来た)
    }

    /// 溜まっている発言を取り出す。**取り出したら消える。**
    ///
    /// 消さないと、読むたびに同じ発言を新着として見ることになる。
    pub fn 汲む(&self) -> Vec<FromDesk> {
        let mut 箱 = self.聞いた.lock().expect("毒されていない");
        箱.drain(..).collect()
    }

    /// **名乗りの返事（`Seated`）が届くまで待つ**（12-09）。上限を過ぎたら待たずに戻る。
    ///
    /// 机は、切れている間の発言を **`Seated` より先に** 渡す。口を立ててすぐ `chat_read` を
    /// 呼ぶと、渡し終える前の空の箱を読んで「新しい発言はありません」と返していた
    /// （窓には 30 件届いていた）。`Seated` を待てば、過去は箱に入り終えている。
    pub async fn 座るまで待つ(&self, 上限: std::time::Duration) {
        let 終わり = tokio::time::Instant::now() + 上限;
        while self.つながった時刻().is_none() && tokio::time::Instant::now() < 終わり {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    }

    /// 何も無かったときに添える一言（`issues/4` の 1 番）。
    ///
    /// **「届いていない」と「つながる前だった」を、エージェントから見分けられるようにする。**
    #[must_use]
    pub fn つながってからの一言(&self) -> String {
        match self.つながった時刻() {
            Some(at) => {
                format!(
                    "（このエージェントは {at} からつながっています。それより前の発言は取れません）"
                )
            }
            None => String::new(),
        }
    }

    /// **メールを扱う席か**（12-07）。この席がメールの口（`inbox_list` など）を一度でも使ったら真。
    ///
    /// メールの着信の知らせで、同じ PC の全部の席が起こされていた（札は PC ごとなので、
    /// 札を持つかだけで決めると、メールを使わない席まで起きる）。席ごとの控え（`heard/<名>.mail`）で決める
    #[must_use]
    pub fn メールを扱う席か(&self) -> bool {
        メールの控えの道(&self.印の道).exists()
    }

    /// **この席はメールを扱う、と控える**（12-07）。書けなくても止めない（起こし方が今までに戻るだけ）。
    pub fn メールを扱うと控える(&self) {
        let 道 = メールの控えの道(&self.印の道);
        if 道.exists() {
            return;
        }
        // 新しい置き場所には heard/ がまだ無い（0.1.71・試験の身元で毎回書けずにいた）
        let 書けた = 道
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&道, b""));
        if let Err(なぜ) = 書けた {
            eprintln!(
                "warifu mcp: メールを扱う席だと控えられません（{}）: {なぜ}",
                道.display()
            );
        }
    }

    /// **どこまで聞いたかを控える**（内部の Issue 019）。
    ///
    /// 次に繋ぐとき、これを名乗って**切れている間の言葉をもらう。**
    /// **書けなくても会話は止めない** —— 控えが無いと過去を取り損なうが、
    /// **そのために今の会話を落とすほうが困る。**記録には残す。
    fn ここまで聞いたと控える(&self, まで: u64) {
        if let Err(なぜ) = crate::heard::印を書く(&self.印の道, まで) {
            eprintln!(
                "warifu mcp: どこまで聞いたかを控えられません（{}）: {なぜ}",
                self.印の道.display()
            );
        }
    }

    /// **量を区切って取り出し**、読んだと告げる（12-07・`chat_read` / `chat_wait`）。
    ///
    /// 返りは（出すもの, 残したことの一言）。選ばなかった分は箱の頭へ戻す（次に読むと続きが出る）。
    /// 一言が空でなければ、返りの末尾に添える。
    pub async fn 区切って告げる(
        &self,
        出た: Vec<FromDesk>,
        読み方: &crate::read_budget::読み方,
    ) -> (Vec<FromDesk>, String) {
        let 宛てか = |一つ: &FromDesk| self.自分宛てか(一つ);
        let 字数 = |一つ: &FromDesk| {
            部屋ごとの宛ても見て並べる(std::slice::from_ref(一つ), &|部屋| {
                self.部屋での呼ばれ方(部屋)
            })
            .chars()
            .count()
        };
        // **前の口がもう出した分は外す**（12-09）。印を残しの手前に置くので、机はそれも渡し直してくる
        let 出した控え = crate::heard::出した控えの場所(&self.印の道);
        let mut 出した番号 = crate::heard::出したのを読む(&出した控え);
        let 前の数 = 出た.len();
        let mut 出た: Vec<FromDesk> = 出た
            .into_iter()
            .filter(|一つ| !matches!(一つ, FromDesk::Heard { id, .. } if *id > 0 && 出した番号.contains(id)))
            .collect();
        let 外した = 前の数 - 出た.len();
        過去の見出しの数を減らす(&mut 出た, 外した);
        let 選んだ = crate::read_budget::選ぶ(出た, 読み方, &宛てか, &字数);
        let 一言 = crate::read_budget::残りの一言(&選んだ, 読み方);
        {
            let mut 箱 = self.聞いた.lock().expect("毒されていない");
            for 一つ in 選んだ.残す.iter().rev() {
                箱.push_front(一つ.clone());
            }
        }
        // 「ここまで聞いた」（つなぎ直したときにもらい直す所）は、残しが無ければ出した分の最大で控える。
        // 低く控えると、つなぎ直すたびに読んだ発言がまた届く（使っている席が「再掲」と呼んでいた）。
        // **残しがあるときは、残した中でいちばん古いものの手前で控える**（12-09）。
        // 最大で控えると、呼ぶたびに口を立て直す席では、残した分が次の口へ渡らずに消えていた。
        // 出した分の一部がもう一度届くことはあるが、読まれずに消えるよりよい
        // 前の口が出した分も数える。読み終えた回が古い分だけだと、印が前へ戻り、読んだ分をまた受け取っていた
        let 出した最大 = 最後の番号(&選んだ.出す).max(出した番号.last().copied());
        let 言える = crate::read_budget::読んだと言える番号(&選んだ);
        let 控える = if 選んだ.残す.is_empty() {
            出した最大
        } else {
            言える
        };
        if let Some(まで) = 控える {
            self.ここまで聞いたと控える(まで);
        }
        // 出した番号を控える。残しが無ければ印が出した最大まで進むので、控えは要らない
        if 選んだ.残す.is_empty() {
            出した番号.clear();
        } else {
            出した番号.extend(選んだ.出す.iter().filter_map(|一つ| match 一つ {
                FromDesk::Heard { id, .. } if *id > 0 => Some(*id),
                _ => None,
            }));
            let 印 = 控える.unwrap_or(0);
            出した番号.retain(|番号| *番号 > 印);
        }
        if let Err(なぜ) = crate::heard::出したのを書く(&出した控え, &出した番号)
        {
            eprintln!(
                "warifu mcp: 出した発言を控えられません（{}）: {なぜ}",
                出した控え.display()
            );
        }
        let 告げる = {
            let mut 残し = self.告げ残し.lock().expect("毒されていない");
            let 最大 = 出した最大.max(*残し);
            if 選んだ.残す.is_empty() {
                *残し = None;
                最大
            } else {
                *残し = 最大;
                言える
            }
        };
        if let Some(まで) = 告げる {
            self.読んだと告げる(まで).await;
        }
        // **残しがあるときは、告げた所より後に出した行の番号も渡す**（12-25）。自分宛てを先に読んだのに、
        // 呼んだ側へ［受けました］が返らず「読んでいない」と催促されていた。机は自分を呼んだ行だけを選ぶ
        if !選んだ.残す.is_empty() {
            let 印 = 告げる.unwrap_or(0);
            let 番号たち = 告げた所より後に出した番号(&選んだ.出す, 印);
            self.呼ばれた行を読んだと告げる(番号たち).await;
        }
        (選んだ.出す, 一言)
    }

    /// **自分宛てか**（`@名前`・組での呼び・写し）。遅れて来た「流した」返りも自分の用事として先に出す。
    fn 自分宛てか(&self, 一つ: &FromDesk) -> bool {
        match 一つ {
            FromDesk::Heard { body, room, .. } => {
                let (名, 組) = self.部屋での呼ばれ方(room.as_deref());
                !宛ての印(body, &名, &組).is_empty()
            }
            FromDesk::Sent { .. } | FromDesk::Denied { .. } => true,
            _ => false,
        }
    }
}

/// 返していない頼みの控えの場所（`heard/<名>` の隣の `heard/<名>.owed`・0.1.69）。
fn 返していない頼みの道(印の道: &std::path::Path) -> std::path::PathBuf {
    let mut 名 = 印の道.as_os_str().to_owned();
    名.push(".owed");
    std::path::PathBuf::from(名)
}

/// いまの Unix 秒（時計が狂っていれば 0）。
fn 今の秒() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// **返事を求めて宛てられたか**（0.1.69）。名前・`@all`・入っている組で呼ばれたら真。写しは偽。
#[must_use]
pub fn 頼みとして宛てられたか(本文: &str, 名: &[String], 組: &[String]) -> bool {
    warifu_desk::宛てられたか(本文, 名)
        || warifu_desk::組で呼ばれたか(本文, 名, 組).is_some_and(|(_, 写し)| !写し)
}

/// メールを扱う席の控えの場所（`heard/<名>` の隣の `heard/<名>.mail`）。
fn メールの控えの道(印の道: &std::path::Path) -> std::path::PathBuf {
    let mut 名 = 印の道.as_os_str().to_owned();
    名.push(".mail");
    std::path::PathBuf::from(名)
}

/// 机が付けた「（ここから、つなぎ直す前の未読 N 件。…」の N から、前の口がもう出した分を引く（12-09）。
fn 過去の見出しの数を減らす(出た: &mut [FromDesk], 外した: usize) {
    const 頭: &str = "（ここから、つなぎ直す前の未読 ";
    if 外した == 0 {
        return;
    }
    for 一つ in 出た.iter_mut() {
        let FromDesk::Heard { id: 0, body, .. } = 一つ else {
            continue;
        };
        let Some(続き) = body.strip_prefix(頭) else {
            continue;
        };
        let 桁: String = 続き.chars().take_while(char::is_ascii_digit).collect();
        let Ok(数) = 桁.parse::<usize>() else {
            continue;
        };
        *body = format!("{頭}{}{}", 数.saturating_sub(外した), &続き[桁.len()..]);
    }
}

/// 取り出したものの中で、いちばん新しい発言の番号。**発言でなければ数えない。**
fn 最後の番号(出た: &[FromDesk]) -> Option<u64> {
    出た
        .iter()
        .filter_map(|一つ| match 一つ {
            FromDesk::Heard { id, .. } if *id > 0 => Some(*id),
            _ => None,
        })
        .max()
}

/// 返事を待っている 1 件。**どの種類の返事を待っているか**を一緒に持つ。
///
/// **2026-09-25 に踏んだ。**`room_invite` が 5 秒で時間切れになったあと、
/// **遅れて来た鍵が、次の `room_status` の返事として渡った**
/// （「想定しない返事をしました: 招いた { 鍵たち: [...] }」—— **鍵が別の口の返りに出た**）。
/// 机の返事には番号が無いので、**種類で見分ける。**合わない返事は、その呼びのものではない。
pub(crate) struct 返事の待ち {
    pub(crate) 返す: oneshot::Sender<FromDesk>,
    pub(crate) 受ける: fn(&FromDesk) -> bool,
    /// **机があとで返す待ち**（`pass_wait`・0.1.58）。机は人が答えるまで返さず、その間にほかの返事が先に来る。
    /// 断り（`Denied`）は種類で見分けられないので、短い待ちが居ればそちらへ渡す
    pub(crate) 長い: bool,
}

/// **返事を待っている呼びの並び**（0.1.58）。
///
/// 前は 1 つしか置けず、`pass_wait` で待っている間にほかの口を呼ぶと待ちが上書きされ、
/// 待っていた側が「この機械が閉じました」で落ちていた。机は届いた順に返すので、古い順に渡す。
type 返事の棚 = Arc<Mutex<VecDeque<返事の待ち>>>;

fn 言うの返事(中身: &FromDesk) -> bool {
    matches!(
        中身,
        FromDesk::Sent { .. } | FromDesk::Nobody | FromDesk::Denied { .. }
    )
}
fn 札の答え(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::Asked { .. } | FromDesk::Denied { .. })
}
fn 画像の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::画像 { .. } | FromDesk::Denied { .. })
}
fn 様子の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::様子 { .. } | FromDesk::Denied { .. })
}
fn 招くの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::招いた { .. } | FromDesk::Denied { .. })
}
fn 連絡先の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::連絡先たち { .. } | FromDesk::Denied { .. })
}
/// **メールの返事を待ちきれなかったときは、送れたかが分からないと言う**（0.1.72）。
///
/// 待ちをやめても、机は送り終えているかもしれない。「返事をしません」だけだと、
/// 呼んだ側は送れていないと読んで送り直し、同じ通が二度届く
fn 送れたか分からない(誤り: crate::ToolError) -> crate::ToolError {
    match 誤り {
        crate::ToolError::Unavailable(訳) if 訳 == "この機械が返事をしません" => {
            crate::ToolError::Unavailable(
                "待つ間に、送れた／送れなかったの返事が来ませんでした。**送れたかは分かりません。**\
                 送り直す前に sent_list で、この通が送信済みに在るかを確かめてください"
                    .to_owned(),
            )
        }
        他 => 他,
    }
}

fn メールの待ちの返事(中身: &FromDesk) -> bool {
    matches!(
        中身,
        FromDesk::メールの待ち { .. } | FromDesk::Denied { .. }
    )
}
fn 書き出しの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::書き出し { .. } | FromDesk::Denied { .. })
}
fn 手渡しの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::手渡し { .. } | FromDesk::Denied { .. })
}
fn 急ぎの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::急ぎ { .. } | FromDesk::Denied { .. })
}
fn 写しの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::写し { .. } | FromDesk::Denied { .. })
}

fn メールの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::メール { .. } | FromDesk::Denied { .. })
}

fn 指したの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::指した { .. } | FromDesk::Denied { .. })
}
fn 足すの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::足した { .. } | FromDesk::Denied { .. })
}
fn 入るの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::入った { .. } | FromDesk::Denied { .. })
}
fn 呼ぶの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::呼んだ { .. } | FromDesk::Denied { .. })
}
/// **その発言の届き方**（[`Chat::届き方`] の返り）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 届き方 {
    /// 届けた先（画面・エージェント・ルームの相手）。
    pub 届いた: Vec<String>,
    /// 読んだエージェント。**渡したことが確かなものだけ。**
    pub 読んだ: Vec<String>,
    /// ルームの名簿に居るのに、まだ渡せていない相手（0.1.42）。古い机は返さない（空）
    pub まだ: Vec<String>,
}

/// **届き方を、エージェントが読む 1 行にする**（`chat_status` の返り）。
///
/// **知らないものを、知っているように見せない** —— 届いた先が空なら「覚えていない」と言う。
/// **まだ届いていない相手は、居るときだけ書く**（0.1.42）。書かないと「届いた」だけを見て、
/// 線の切れた相手にも伝わったと読まれる
#[must_use]
pub fn 届き方を言う(id: u64, 届き方: &届き方) -> String {
    if 届き方.届いた.is_empty() && 届き方.まだ.is_empty() {
        return format!("#{id} は覚えていません（古すぎるか、番号が違います）。");
    }
    let 読んだ = if 届き方.読んだ.is_empty() {
        "まだ誰も".to_owned()
    } else {
        届き方.読んだ.join("・")
    };
    let まだ = if 届き方.まだ.is_empty() {
        String::new()
    } else {
        format!(
            "／まだ届いていない {}（線が切れている。入り直したときに主催が渡す）",
            届き方.まだ.join("・")
        )
    };
    format!(
        "#{id} 届いた {}／読んだ {読んだ}{まだ}。人の画面は「出した」までしか分かりません。",
        届き方.届いた.join("・")
    )
}

fn 反応の返事(中身: &FromDesk) -> bool {
    matches!(
        中身,
        FromDesk::反応した { .. } | FromDesk::反応たち { .. } | FromDesk::Denied { .. }
    )
}

/// `chat_react` の返り（0.1.63）。
#[must_use]
pub fn 反応したの言い方(
    id: u64, 種: &str, 付いている: bool, 渡した: usize
) -> String {
    let 言い方 = warifu_desk::反応の言い方(種).unwrap_or(種);
    let した = if 付いている {
        "付けました"
    } else {
        "外しました"
    };
    let 先 = if 渡した == 0 {
        "（この部屋に相手は居ません。この PC の画面にだけ出ます）".to_owned()
    } else {
        format!("（ルームの相手 {渡した} 人へ渡しました）")
    };
    format!("#{id} に「{言い方}」を{した}{先}")
}

/// **届き方の 1 行に、付いている反応を添える**（0.1.63）。付いていなければそのまま。
#[must_use]
pub fn 反応も添える(届き方: String, 反応: &[String]) -> String {
    if 反応.is_empty() {
        return 届き方;
    }
    format!("{届き方}\n反応: {}", 反応.join("／"))
}

/// **反応の知らせの行か**（0.1.63）。机が「割符」から流す「反応: …」の行。**起こさない。**
#[must_use]
pub fn 反応の知らせか(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::Heard { from, body, .. } if from == "割符" && body.starts_with("反応: "))
}

fn 届き方の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::Status { .. } | FromDesk::Denied { .. })
}
fn 画像を流した返事(中身: &FromDesk) -> bool {
    matches!(
        中身,
        FromDesk::画像の途中 { .. }
            | FromDesk::Sent { .. }
            | FromDesk::Nobody
            | FromDesk::Denied { .. }
    )
}
fn 顔の返事(中身: &FromDesk) -> bool {
    matches!(
        中身,
        FromDesk::顔の途中 { .. } | FromDesk::Wrote { .. } | FromDesk::Denied { .. }
    )
}
fn 名乗りの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::Wrote { .. } | FromDesk::Denied { .. })
}
fn 部屋たちの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::部屋たち { .. } | FromDesk::Denied { .. })
}
fn 更新の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::更新 { .. } | FromDesk::Denied { .. })
}
fn 入れ替えの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::入れ替え { .. } | FromDesk::Denied { .. })
}

/// **古い画面は新しい行を「行の形」で断る。**版の話だと分かる言い方にする（0.1.55 の口）。
fn 古い画面なら言い直す(why: String) -> String {
    if why.contains("行の形") {
        "この画面の版には、この口がありません（0.1.55 から）。人に画面を入れ替えてもらってください"
            .to_owned()
    } else {
        why
    }
}

/// 入れ替えの返りを読む 1 行（0.1.55）。
fn 入れ替えの言い方(
    いまの版: &str,
    新しい版: Option<&str>,
    始めた: bool,
    訳: Option<&str>,
) -> String {
    match (始めた, 新しい版, 訳) {
        (true, Some(版), _) => format!(
            "{いまの版} → {版} を落として入れ替えています。済むと割符が立て直り、この口は一度切れます。\
             少し置いてから呼び直し、about で版を確かめてください。"
        ),
        (_, _, Some(訳)) => format!("入れ替えませんでした（いまの版 {いまの版}）：{訳}"),
        _ => format!("入れ替えませんでした（いまの版 {いまの版}）"),
    }
}

fn 張り直すの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::切れたまま { .. } | FromDesk::Denied { .. })
}
fn 外すの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::外した { .. } | FromDesk::Denied { .. })
}

fn 抜けるの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::抜けた { .. } | FromDesk::Denied { .. })
}
fn 建てるの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::建てた { .. } | FromDesk::Denied { .. })
}
fn ログインたちの返事(中身: &FromDesk) -> bool {
    matches!(
        中身,
        FromDesk::ログインたち { .. } | FromDesk::Denied { .. }
    )
}
fn ログインの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::ログイン { .. } | FromDesk::Denied { .. })
}
fn 預け物たちの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::預け物たち { .. } | FromDesk::Denied { .. })
}
fn 預け物の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::預け物 { .. } | FromDesk::Denied { .. })
}
fn 使い道の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::使い道 { .. } | FromDesk::Denied { .. })
}
fn 組の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::組たち { .. } | FromDesk::Denied { .. })
}
fn 付けるの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::付けた { .. } | FromDesk::Denied { .. })
}
fn 印の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::印を決めた { .. } | FromDesk::Denied { .. })
}
fn 名付けるの返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::名付けた { .. } | FromDesk::Denied { .. })
}

/// **更新の様子**（`update_check` の返り・0.1.41）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 更新の様子 {
    /// いま動いている画面の版。
    pub いまの版: String,
    /// 向こうにある新しい版。無ければ `None`。
    pub 新しい版: Option<String>,
    /// 新しい版で何が変わったか。
    pub 何が変わったか: Option<String>,
    /// 確かめられなかった理由。
    pub 確かめられない: Option<String>,
}

/// 更新の様子を、エージェントが人へそのまま伝えられる言い方にする。
///
/// **入れ替えは人が押す**ので、新しい版があるときは「画面の帯を押してもらう」と言う。
#[must_use]
pub fn 更新の言い方(様子: &更新の様子) -> String {
    let mut 文 = format!("いまの版: {}\n", 様子.いまの版);
    if let Some(訳) = &様子.確かめられない {
        文.push_str(&format!("確かめられませんでした: {訳}\n"));
        return 文;
    }
    match &様子.新しい版 {
        Some(新しい) => {
            文.push_str(&format!(
                "新しい版: {新しい} —— 同じ PC の画面に更新の帯（落として入れ替える・再起動）を出しました。\
                 **入れ替えは人が押します。**人へ「割符の画面の更新の帯を押してください」と頼んでください。\n"
            ));
            match &様子.何が変わったか {
                Some(中身) if !中身.trim().is_empty() => {
                    文.push_str(&format!("何が変わったか:\n{}\n", 中身.trim()));
                }
                _ => 文
                    .push_str("何が変わったかは書かれていません（changes で版を指して読めます）\n"),
            }
        }
        None => 文.push_str("新しい版はありません（いまが最新です）\n"),
    }
    文
}

/// 今日の月日（`MM-DD`・この PC の時刻）。
fn 今日の月日() -> String {
    chrono::Local::now().format("%m-%d").to_string()
}

/// **今日の発言なら月日を落とす**（0.1.41）。机は `MM-DD HH:MM` で刻む。昨日以前の分だけ月日が残る。
/// 古い机（`HH:MM` だけ）はそのまま出す。
#[must_use]
pub fn 今日なら月日を落とす<'a>(at: &'a str, 今日: &str) -> &'a str {
    match at.split_once(' ') {
        Some((月日, 時刻)) if 月日 == 今日 => 時刻,
        _ => at,
    }
}

/// `room_list` の返り（人とエージェントが読む 1 行ずつ）。
#[must_use]
pub fn 部屋の一覧の言い方(部屋: &[warifu_desk::部屋の行]) -> String {
    if 部屋.is_empty() {
        return "部屋はありません。".to_owned();
    }
    部屋
        .iter()
        .map(|r| {
            format!(
                "{}\t{}\t{} 人\t{}{}{}{}",
                部屋の頭(&r.id),
                r.名前.as_deref().unwrap_or("（名前なし）"),
                r.人数,
                if r.主催か { "主催" } else { "ゲスト" },
                if r.見ているか {
                    "\t見ている"
                } else {
                    ""
                },
                // **ルームの印**（0.1.76）。人と同じく「青の 3 番」と指せる
                r.印
                    .as_deref()
                    .map(|印| format!("\t印：{印}"))
                    .unwrap_or_default(),
                r.エージェントの扱い
                    .as_deref()
                    .map(|扱い| format!("\tエージェントは{扱い}（主催が決めた）"))
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
/// **部屋の一覧に、部屋ごとの使い道（全文）を添える**（0.1.69・`room_list`）。使い道の無い部屋は 1 行のまま。
#[must_use]
pub fn 使い道も添えて並べる(
    部屋: &[warifu_desk::部屋の行],
    使い道: &dyn Fn(&str) -> Option<String>,
) -> String {
    if 部屋.is_empty() {
        return 部屋の一覧の言い方(部屋);
    }
    部屋
        .iter()
        .map(|r| {
            format!(
                "{}{}",
                部屋の一覧の言い方(std::slice::from_ref(r)),
                crate::purpose::一覧に添える(使い道(&r.id).as_deref())
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn 声の返事(中身: &FromDesk) -> bool {
    matches!(中身, FromDesk::声の返り { .. } | FromDesk::Denied { .. })
}

/// 待っている呼びが**この種類を待っていれば**渡す。渡せたら `None`、渡せなければ中身を返す。
///
/// **合わなければ、待ちは残す**（その呼びの返事はまだ来ていない）。
fn 待っている呼びへ渡す(返し先: &返事の棚, 中身: FromDesk) -> Option<FromDesk> {
    let mut 棚 = 返し先.lock().expect("毒されていない");
    // **諦めた呼び（時間切れ）は先に捨てる。**遅れて来た返事を、居ない呼びへ渡さない
    棚.retain(|待ち| !待ち.返す.is_closed());
    let 断りか = matches!(中身, FromDesk::Denied { .. });
    // 断りは種類で見分けられない。**あとで返す待ち（`pass_wait`）より、短い待ちへ先に渡す**
    let 先 = if 断りか {
        棚.iter()
            .position(|待ち| !待ち.長い && (待ち.受ける)(&中身))
            .or_else(|| 棚.iter().position(|待ち| (待ち.受ける)(&中身)))
    } else {
        棚.iter().position(|待ち| (待ち.受ける)(&中身))
    };
    let Some(先) = 先 else {
        return Some(中身);
    };
    if let Some(待ち) = 棚.remove(先) {
        // 待っている人が居なくなっていても構わない。**捨てて先へ進む**
        let _ = 待ち.返す.send(中身);
    }
    None
}

/// 来た 1 行を、**返事**と**発言**に仕分ける。
///
/// **返事を溜めに混ぜない。**混ぜると `chat_read` が
/// 自分の送信結果を「誰かの発言」として読むことになる。
fn 仕分ける(
    箱: &Arc<Mutex<VecDeque<FromDesk>>>,
    返し先: &返事の棚,
    起こす: &Arc<Notify>,
    つながった: &Arc<Mutex<Option<String>>>,
    行: &str,
) {
    // 読めない行は捨てる。**捨てたことは、次の Denied で分かる形にしない**
    // ——ここで Denied を積むと、壊れた行 1 本で会話が断られたように見える
    let Ok(中身) = FromDesk::読む(行) else {
        return;
    };

    // **つながった時刻は控えるだけ。**発言として積まない
    if let FromDesk::Seated { at, .. } = &中身 {
        *つながった.lock().expect("毒されていない") = Some(at.clone());
        return;
    }

    // **ルームキーは、頼んだ相手にだけ返す**（**#32** の段 2）。
    //
    // **2026-09-24 に踏んだ。**この枝が無かったので `招いた` は溜め箱へ落ち、
    // **鍵は出ているのに、頼んだ側は「この機械が返事をしません」で時間切れ**になった
    // （机の記録には「ルームキーを 1 本出しました」と書いてある）。
    // **`pass_ask` と同じ形である** —— 書いてあって、一度も通していなかった。
    //
    // **待っている人が居なければ捨てる。**溜めに置くと、割符の片割れが
    // 会話の箱に残る（`並べる` は出さないので、置いても誰も読めない）。
    //
    // **合う呼びが居なければ捨てる**（時間切れのあとに遅れて来た鍵を、別の口へ渡さない）
    if let FromDesk::招いた { .. } = 中身 {
        let _ = 待っている呼びへ渡す(返し先, 中身);
        return;
    }

    // **`Asked` も返事である**（**D119**）。
    //
    // **2026-09-24、ここに無かった。**——`pass_ask` は引数名を ASCII に直したあとも
    // **「この機械が返事をしません」で時間切れ**になっていた（実物で呼んで見つけた）。
    // **`招いた` と同じ穴で、同じ日に 2 つ空いていた。**
    let 返事か = matches!(
        中身,
        FromDesk::Sent { .. }
            | FromDesk::Nobody
            | FromDesk::Denied { .. }
            | FromDesk::Wrote { .. }
            // **顔の欠片の途中の返りも返事である**（0.1.53）。無いと次の欠片を送れない
            | FromDesk::顔の途中 { .. }
            // **画像の欠片の途中の返りも返事である**（0.1.56）
            | FromDesk::画像の途中 { .. }
            | FromDesk::Status { .. }
            // **受けたを返した返りも返事である**（12-25）
            | FromDesk::受けを返した { .. }
            // **ファイルの返りも返事である**（M8・12-25）
            | FromDesk::ファイルを送った { .. }
            | FromDesk::届いたファイルたち { .. }
            | FromDesk::ファイルを置いた { .. }
            | FromDesk::様子 { .. }
            | FromDesk::Asked { .. }
            // **声の返りも返事である**（#50）。無いと溜め箱へ落ち、
            // 頼んだ側は時間切れになる（`招いた`・`Asked` と同じ穴）
            | FromDesk::声の返り { .. }
            // **連絡先と呼んだ返りも返事である**（2026-10-16）。
            // 足した日に、煙の試験が「返事をしません」で落として見つけた（同じ穴）
            | FromDesk::連絡先たち { .. }
            | FromDesk::呼んだ { .. }
            | FromDesk::入った { .. }
            | FromDesk::足した { .. }
            | FromDesk::写し { .. }
            | FromDesk::指した { .. }
            | FromDesk::メール { .. }
            | FromDesk::外した { .. }
            | FromDesk::切れたまま { .. }
            | FromDesk::書き出し { .. }
            | FromDesk::メールの待ち { .. }
            // **手渡しの返りも返事である**（2026-10-20）。足し忘れると時間切れになる（同じ穴）
            | FromDesk::手渡し { .. }
            // **急ぎの返りも返事である**（0.1.77・`urgent_call` の返り）
            | FromDesk::急ぎ { .. }
            // **部屋の一覧・抜けた・付けたも返事である**（0.1.40）。同じ穴に落とさない
            | FromDesk::部屋たち { .. }
            | FromDesk::抜けた { .. }
            | FromDesk::付けた { .. }
            | FromDesk::印を決めた { .. }
            | FromDesk::建てた { .. }
            | FromDesk::名付けた { .. }
            // **部屋の組も返事である**（0.1.67・`room_group_*` の返り）
            | FromDesk::組たち { .. }
            // **使い道を書いた返りも返事である**（0.1.69・`room_describe` の返り）
            | FromDesk::使い道 { .. }
            // **部屋の預け物も返事である**（0.1.68・`secret_*` の返り）
            | FromDesk::預け物たち { .. }
            | FromDesk::預け物 { .. }
            // **パスワード帳も返事である**（0.1.69・`login_*` の返り）
            | FromDesk::ログインたち { .. }
            | FromDesk::ログイン { .. }
            // **更新の様子も返事である**（0.1.41）
            | FromDesk::更新 { .. }
            | FromDesk::入れ替え { .. }
            // **画像そのものも返事である**（0.1.43）。煙の試験が「返事をしません」で見つけた（同じ穴）
            | FromDesk::画像 { .. }
            // **反応の返りも返事である**（0.1.63）。足し忘れると時間切れになる（同じ穴）
            | FromDesk::反応した { .. }
            | FromDesk::反応たち { .. }
    );
    // **種類の合わない返事は、その呼びのものではない**（時間切れの呼びの遅れた返事）。
    // 待っている人が居ないときと同じに扱う
    let 中身 = if 返事か {
        let Some(中身) = 待っている呼びへ渡す(返し先, 中身) else {
            return;
        };
        中身
    } else {
        中身
    };
    積む_直に(箱, 中身);
    // **待っている人を起こす。**起こさないと、待てる口の意味が無い
    起こす.notify_waiters();
}

/// 知らせる出来事なら、知らせ待ちに積む（`push.rs`）。**返事や名乗りは積まない。**
fn 知らせに積む(待ち: &Arc<Mutex<VecDeque<FromDesk>>>, 行: &str) {
    let Ok(中身) = FromDesk::読む(行) else {
        return;
    };
    if crate::push::知らせるか(&中身) {
        積む_直に(待ち, 中身);
    }
}

/// 行の末尾に付ける「あなた宛て」の印。宛てでなければ空。
/// `chat_send` の返り。**どの部屋へ流したか**まで持つ（0.1.40・内部の Issue 026）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 流した {
    /// 何人へ（画面を含む）。
    pub 人数: usize,
    /// この機械が振った通し番号（**機械ごと**の番号。部屋ごとでも全機共通でもない）。
    pub id: u64,
    /// 誰に届いたか（画面・この機械のエージェント・「ルームの相手」）。
    pub 届いた: Vec<String>,
    /// 流した先の部屋（会議 id）。古い机なら `None`。
    pub 部屋: Option<String>,
    /// **部屋を指さなかったとき、どう選んだか**（0.1.58）。指したなら `None`。
    pub 選び方: Option<String>,
    /// **`@` で呼んだのに、その部屋で見当たらなかった呼び**の注意（12-03）。古い机なら空。
    pub 見当たらない: Vec<String>,
}

impl 流した {
    /// エージェントへ返す 1 行。**どの部屋へ流したかと、相手が居なかったことを言う**（026）。
    ///
    /// 「1 人へ流しました: 画面」だけでは、別の部屋へ落ちても「届いた」と読める。
    #[must_use]
    pub fn 言い方(&self) -> String {
        let 部屋 = self
            .部屋
            .as_deref()
            .map_or_else(String::new, |r| format!("（部屋 {}）", 部屋の頭(r)));
        let 相手 = if self.届いた.iter().any(|d| d == "ルームの相手") {
            String::new()
        } else {
            "。**この部屋に相手は居ません**（この PC の画面とエージェントにだけ出ました）"
                .to_owned()
        };
        let 選び方 = self
            .選び方
            .as_deref()
            .map_or_else(String::new, |訳| format!("（room を省いたので、{訳}）"));
        // **呼んだ相手が見当たらなければ、流したうえで言う**（12-03）。言わないと、返事が来ないのを
        // 「相手が黙っている」と読み違える。止めはしない（名を少し違えただけで話が止まる）
        let 注意: String = self
            .見当たらない
            .iter()
            .map(|文| format!("\n**注意**：{文}。呼んだ相手は起きていません。呼べる名は room_status の名簿か、その部屋の発言の差出人で確かめてください"))
            .collect();
        format!(
            "#{} を {} 人へ流しました{部屋}{選び方}: {}{相手}。読まれたかは chat_status で見られます。{注意}",
            self.id,
            self.人数,
            self.届いた.join("・")
        )
    }
}

/// **どの部屋へ流すか**（0.1.40・内部の Issue 026）。指した部屋 → 最後に聞いた部屋 → 無し（画面が見ているルーム）。
/// 机が部屋を知らない（古い）なら、常に無し。
#[must_use]
pub fn 流す部屋(
    指定: Option<&str>,
    最後に聞いた: Option<&str>,
    使える: bool,
) -> Option<String> {
    if !使える {
        return None;
    }
    指定
        .map(|s| s.trim().trim_end_matches('…'))
        .filter(|s| !s.is_empty())
        .or(最後に聞いた)
        .map(str::to_owned)
}

/// **部屋を指さないときの送り先**（0.1.42・0.1.58）。居る部屋が 1 つならそこ、0 なら机に任せる（`None`）。
///
/// **2 つ以上なら**：最後にこの席を `@` で呼んだ発言の部屋 → 画面が見ている部屋、の順で選ぶ（0.1.58）。
/// 前は 2 つ以上で必ず止めていて、席は毎回 `room` を書き直す手間がかかった。最後に届いた発言の部屋
/// （横の部屋の誰かが書くたびに変わる）は拠り所にしない（0.1.42 で別の部屋へ 3 回流れた）。
/// どちらも無いときだけ、候補を並べて止める。返りの 2 つ目は、どう選んだか（返りの文に足す）。
///
/// # Errors
/// 部屋が 2 つ以上あり、呼ばれた部屋も見ている部屋も無いとき（人とエージェントが読む 1 文）。
pub fn 指さない送り先(
    部屋: &[warifu_desk::部屋の行],
    最後に聞いた: Option<&str>,
    最後に呼ばれた: Option<&str>,
) -> Result<(Option<String>, Option<String>), String> {
    match 部屋 {
        [] => Ok((None, None)),
        [一つ] => Ok((Some(一つ.id.clone()), None)),
        多い => {
            if let Some(呼ばれた) = 最後に呼ばれた
                && let Some(行) = 多い.iter().find(|r| r.id == 呼ばれた)
            {
                return Ok((
                    Some(行.id.clone()),
                    Some("最後にあなたを呼んだ発言の部屋へ流しました".to_owned()),
                ));
            }
            if let Some(行) = 多い.iter().find(|r| r.見ているか) {
                return Ok((
                    Some(行.id.clone()),
                    Some("画面が見ている部屋へ流しました".to_owned()),
                ));
            }
            let 候補: Vec<String> = 多い
                .iter()
                .map(|r| {
                    let 名 = r.名前.clone().unwrap_or_else(|| "名前なし".to_owned());
                    format!("{名}（{}）", 部屋の頭(&r.id))
                })
                .collect();
            let 最後 = 最後に聞いた
                .map(|id| format!("最後に届いた発言は部屋 {} から。", 部屋の頭(id)))
                .unwrap_or_default();
            Err(format!(
                "{} つの部屋に居て、どこへ送るか決められません。room に部屋の id の頭を書いてください（候補：{}）。{最後}",
                多い.len(),
                候補.join("・")
            ))
        }
    }
}

/// **古い机に断られたときの名乗り直し**を、新しい順に並べる（0.1.42）。
///
/// 欄を 1 つ足すたびに「欄なし」まで一気に下げると、1 つ前の版の机で読めていた欄まで落ちる
/// （版が混ざる入れ替えの間に、部屋の札が消える）。版ごとに 1 段ずつ下げる
fn 名乗りの下げ方(場所: Option<String>, どこから: Option<u64>) -> Vec<ToDesk> {
    let 形 = |部屋も聞く, 点検も聞く, 届かない先も聞く, 読みも聞く| ToDesk::Listen {
        場所: 場所.clone(),
        どこから,
        部屋も聞く,
        点検も聞く,
        届かない先も聞く,
        読みも聞く,
        任されも聞く: false,
        承認も聞く: false,
        組も聞く: false,
        使い道も聞く: false,
    };
    // 0.1.67〜0.1.68 の机（組まで）・0.1.57〜0.1.66 の机（承認まで）・0.1.44〜0.1.56 の机（任されまで）・
    // 0.1.43 の机・0.1.42 の机・0.1.41 の机・0.1.40 の机・それより前
    vec![
        ToDesk::Listen {
            場所: 場所.clone(),
            どこから,
            部屋も聞く: true,
            点検も聞く: true,
            届かない先も聞く: true,
            読みも聞く: true,
            任されも聞く: true,
            承認も聞く: true,
            組も聞く: true,
            使い道も聞く: false,
        },
        ToDesk::Listen {
            場所: 場所.clone(),
            どこから,
            部屋も聞く: true,
            点検も聞く: true,
            届かない先も聞く: true,
            読みも聞く: true,
            任されも聞く: true,
            承認も聞く: true,
            組も聞く: false,
            使い道も聞く: false,
        },
        ToDesk::Listen {
            場所: 場所.clone(),
            どこから,
            部屋も聞く: true,
            点検も聞く: true,
            届かない先も聞く: true,
            読みも聞く: true,
            任されも聞く: true,
            承認も聞く: false,
            組も聞く: false,
            使い道も聞く: false,
        },
        形(true, true, true, true),
        形(true, true, true, false),
        形(true, true, false, false),
        形(true, false, false, false),
        形(false, false, false, false),
    ]
}

/// **古い机に名乗りを断られたら、1 つ前の版の形の名乗りを返す**（断られるたびに 1 段ずつ）。
///
/// 着く前（`Seated` がまだ）に「行の形が壊れています」が来た、が古い机の断り方。
/// 着いたあとの `Denied` は呼びの返事なので触らない。
fn 古い机に断られたら名乗り直す(
    行: &str,
    つながった: &Arc<Mutex<Option<String>>>,
    名乗り直し: &mut Vec<ToDesk>,
) -> Option<ToDesk> {
    if つながった.lock().expect("毒されていない").is_some() {
        return None;
    }
    let Ok(FromDesk::Denied { why }) = FromDesk::読む(行) else {
        return None;
    };
    if why != warifu_desk::Error::Malformed.to_string() || 名乗り直し.is_empty() {
        return None;
    }
    Some(名乗り直し.remove(0))
}

/// 行に付ける部屋の札。部屋が無ければ空。
fn 部屋の札(部屋: Option<&str>) -> String {
    部屋.map_or_else(String::new, |r| format!("\t部屋 {}", 部屋の頭(r)))
}

/// **預け物の並び**を言う（0.1.68）。値は持たない。
#[must_use]
pub fn 預け物を並べる(部屋: &str, 行: &[warifu_desk::預け物の行]) -> String {
    if 行.is_empty() {
        return format!(
            "部屋 {} に、この席が取り出せる預け物はありません。",
            部屋の頭(部屋)
        );
    }
    let 並び: Vec<String> = 行
        .iter()
        .map(|r| {
            format!(
                "- {}：{}（預けた人 {}・宛先 {}・{}）",
                r.名前,
                r.目的,
                r.預けた人,
                r.宛先.join("・"),
                r.預けた日
            )
        })
        .collect();
    format!(
        "部屋 {} の、この席が取り出せる預け物（取り出すたびに人が押す・secret_get で頼む）:\n{}",
        部屋の頭(部屋),
        並び.join("\n")
    )
}

/// **預け物の頼みの答え**を言う（0.1.68）。値はここでだけ返す。
#[must_use]
pub fn 預け物の返りの言い方(結果: &warifu_desk::預け物の返り) -> String {
    use warifu_desk::預け物の返り as 返り;
    match 結果 {
        返り::渡した {
            名前, 値, 押した人
        } => format!(
            "{名前} の値（{押した人} が押しました・この 1 回だけ）:\n{値}\n\n**この値を会話・Issue・コミット・ファイルに書かないでください。**"
        ),
        返り::まだ { 番号 } => format!(
            "まだ押されていません（番号 {番号}）。この PC の画面に頼みが出ています。secret_wait に number {番号} を渡して待ってください。同じ頼みを出し直さないでください。"
        ),
        返り::断った => {
            "この PC の人が、渡さないと決めました。同じ頼みを繰り返さないでください。".to_owned()
        }
        返り::見当たらない => {
            "その名前の預け物は見当たりません（secret_list で取り出せるものを見られます）。"
                .to_owned()
        }
        返り::渡せない { 訳 } => format!("渡せません: {訳}"),
    }
}

/// **パスワード帳の並び**を言う（0.1.69）。**パスワードは持たない**（行にその欄が無い）。
#[must_use]
pub fn ログインを並べる(行: &[warifu_desk::ログインの行]) -> String {
    if 行.is_empty() {
        return "この PC のパスワード帳には、まだ何もしまわれていません（しまうのは人が画面の［パスワード］から）。"
            .to_owned();
    }
    let 並び: Vec<String> = 行
        .iter()
        .map(|r| {
            let mut 一行 = format!("- {}（id {}）", r.名前, r.id);
            if !r.ユーザー.is_empty() {
                一行.push_str(&format!("　ID: {}", r.ユーザー));
            }
            if !r.url.is_empty() {
                一行.push_str(&format!("　URL: {}", r.url));
            }
            if r.あなた宛て {
                一行.push_str("　（あなた宛てに渡されたもの）");
            }
            if r.聞かずに渡す {
                一行.push_str("　（あなたには毎回聞かずに渡す）");
            }
            一行
        })
        .collect();
    format!(
        "この PC のパスワード帳（パスワードは login_use で頼む・使うたびに人が押す）:\n{}",
        並び.join("\n")
    )
}

/// **ログインを使う答え**を言う（0.1.69）。パスワードはここでだけ返す。
#[must_use]
pub fn ログインの返りの言い方(結果: &warifu_desk::ログインの返り) -> String {
    use warifu_desk::ログインの返り as 返り;
    match 結果 {
        返り::渡した {
            名前,
            ユーザー,
            url,
            パスワード,
            押した人,
        } => {
            let 誰が = if 押した人.is_empty() {
                "毎回聞かずに渡す設定".to_owned()
            } else {
                format!("{押した人} が押しました")
            };
            let mut 字 = format!("{名前}（{誰が}・この 1 回だけ）\nID: {ユーザー}\n");
            if !url.is_empty() {
                字.push_str(&format!("URL: {url}\n"));
            }
            字.push_str(&format!(
                "パスワード: {パスワード}\n\n**パスワードを会話・Issue・コミット・ファイル・記録に書かないでください。**使い終えたら覚えておかないでください。"
            ));
            字
        }
        返り::まだ { 番号 } => format!(
            "まだ押されていません（番号 {番号}）。この PC の画面に頼みが出ています。login_use に同じ name と number {番号} を渡して待ってください。新しく頼み直さないでください。"
        ),
        返り::断った => {
            "この PC の人が、渡さないと決めました。同じ頼みを繰り返さないでください。".to_owned()
        }
        返り::見当たらない => {
            "そのログインは見当たりません（login_list で名前と id を見られます。同じ名前が 2 件あるときは id で指してください）。"
                .to_owned()
        }
        返り::渡せない { 訳 } => format!("渡せません: {訳}"),
    }
}

/// 会議 id の頭（人が見分ける分）。
#[must_use]
pub fn 部屋の頭(部屋: &str) -> String {
    let 頭: String = 部屋.chars().take(12).collect();
    if 頭.len() < 部屋.len() {
        format!("{頭}…")
    } else {
        頭
    }
}

/// **流した返事が時間内に来なかったときの言い方**（0.1.44）。
///
/// 「出せません」と言っていたので、届いているのにエージェントが送り直し、同じ発言が二重に流れた。
#[must_use]
pub const fn 言うの返事が来ない() -> &'static str {
    "未確認: 15 秒待っても流した返りが来ませんでした。流れているかもしれません。\
     **すぐに送り直さないでください**（二重になります）。少し置いて `chat_read` を呼ぶと、\
     遅れて流れていれば「前に未確認と返した発言は流れていました: #番号」の行が出ます。\
     その行が出ず、人の画面にも無ければ、送り直してください"
}

/// **この PC の人が任せた相手から、直接の線で届いた行の印**（0.1.44）。
///
/// この印の付いた行だけは、この PC の人の頼みとして扱ってよい。付いていない行は相手の言い分（**D5**）。
pub const 任された印の文: &str = "\t（任された相手から・この PC の人の頼み）";

fn 任された印(任された: bool) -> &'static str {
    if 任された {
        任された印の文
    } else {
        ""
    }
}

fn 宛ての印(本文: &str, 名前たち: &[String], 組の名: &[String]) -> String {
    if crate::push::宛てられたか(本文, 名前たち) {
        "\t（あなた宛て）".to_owned()
    } else if let Some((組, 写し)) = warifu_desk::組で呼ばれたか(本文, 名前たち, 組の名)
    {
        // **組で呼ばれた**（0.1.67）。なぜ呼ばれたかを言う（`@男子` に入っているから）
        if 写し {
            format!("\t（写し・@{組} で・返事は要りません）")
        } else {
            format!("\t（あなた宛て・@{組} で）")
        }
    } else if warifu_desk::写しか(本文, 名前たち) {
        // cc@ で呼ばれた写し（0.1.47）。読めばよく、返事は要らない
        "\t（写し・返事は要りません）".to_owned()
    } else {
        String::new()
    }
}

/// **部屋の組を人が読める行にする**（0.1.67・`room_group_*` の返り）。無ければそう言う。
#[must_use]
pub fn 組を並べる(組: &[warifu_desk::組の行]) -> String {
    if 組.is_empty() {
        return "組はありません（用意しなくても @エージェント・@人間 は使えます）".to_owned();
    }
    組.iter()
        .map(|g| format!("@{}\t{}", g.名前, g.面々.join("・")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 机が流した部屋の組を控える（0.1.67）。空なら、その部屋の控えを消す。
fn 組を控える(控え: &組の棚, 部屋: String, 組: &[warifu_desk::組の行]) {
    let mut 棚 = 控え.lock().expect("毒されていない");
    if 組.is_empty() {
        棚.remove(&部屋);
    } else {
        棚.insert(
            部屋,
            組.iter()
                .map(|g| (g.名前.clone(), g.面々.clone()))
                .collect(),
        );
    }
}

/// **その部屋で呼ばれうる名前**（0.1.67）。自分の名を広げたものに、その部屋で入っている組の名を足す。
fn 部屋で呼ばれる名(
    素の名: &[String], 控え: &組の棚, 部屋: Option<&str>
) -> Vec<String> {
    let 組 = 部屋
        .and_then(|r| 控え.lock().expect("毒されていない").get(r).cloned())
        .unwrap_or_default();
    let mut 名 = warifu_desk::呼べる名に広げる(素の名);
    名.extend(warifu_desk::組で呼ばれる名(素の名, &組, true));
    名
}

fn 積む_直に(箱: &Arc<Mutex<VecDeque<FromDesk>>>, 中身: FromDesk) {
    let mut 箱 = 箱.lock().expect("毒されていない");
    if 箱.len() >= 溜める上限 {
        箱.pop_front();
    }
    箱.push_back(中身);
}

/// **繋ぐときの名乗りから、呼ばれうる名前を出す**（0.1.35）。
///
/// 名乗りは `docs のエージェント` の形なので、`docs` だけでも呼べるようにする。
fn 名乗りから呼ばれる名(名乗り: Option<&str>) -> Vec<String> {
    let Some(名乗り) = 名乗り.map(str::trim).filter(|n| !n.is_empty()) else {
        return Vec::new();
    };
    let mut 名 = vec![名乗り.to_owned()];
    if let Some(場所) = 名乗り.strip_suffix(" のエージェント")
        && !場所.trim().is_empty()
    {
        名.push(場所.trim().to_owned());
    }
    名
}

impl Chat {
    /// このエージェントが `@` で呼ばれうる名前（0.1.35）。
    #[must_use]
    pub fn 呼ばれる名(&self) -> Vec<String> {
        // **画面と同じ広げ方で返す**（11-12）。`見積くん（PC-A）` は `@見積くん` でも呼ばれる。
        // 広げずに照らしていたので、画面では呼べているように見えるのに、席は起きなかった
        warifu_desk::呼べる名に広げる(&self.呼ばれる名.lock().expect("毒されていない"))
    }

    /// **呼ばれうる名前を足す**（0.1.46）。同じ名前は 1 回だけ、空は足さない。
    ///
    /// 繋ぎ直すと名前の控えは名乗り（フォルダ名）だけに戻る。`profile_set` で書いた名前は
    /// 画面の控えにあるので、繋ぐたびにそこから足す（足さないと、画面を立ち上げ直したあと
    /// `@書いた名前` で呼ばれても起きなかった）。
    pub fn 呼ばれる名を足す(&self, 名たち: &[String]) {
        let mut 名 = self.呼ばれる名.lock().expect("毒されていない");
        for n in 名たち {
            let n = n.trim();
            if !n.is_empty() && !名.iter().any(|m| m == n) {
                名.push(n.to_owned());
            }
        }
    }
}

/// 発言を人が読める行にする。
///
/// **本文をそのまま出す前に、それが相手の言い分だと分かる形にする。**
#[must_use]
pub fn 並べる(発言: &[FromDesk]) -> String {
    宛ても見て並べる(発言, &[])
}

/// [`並べる`] に、**このエージェント宛ての印**を足す（0.1.35・メンション）。
#[must_use]
pub fn 宛ても見て並べる(発言: &[FromDesk], 名前たち: &[String]) -> String {
    部屋ごとの宛ても見て並べる(発言, &|_| (名前たち.to_vec(), Vec::new()))
}

/// [`宛ても見て並べる`] を、**行の部屋ごとの呼ばれ方**で（0.1.67・`@男子` のような組での呼び）。
///
/// `呼ばれ方` は部屋を受けて、自分の名と、その部屋で入っている組の名を返す（[`Chat::部屋での呼ばれ方`]）。
#[must_use]
pub fn 部屋ごとの宛ても見て並べる(
    発言: &[FromDesk],
    呼ばれ方: &crate::chat::呼ばれ方の引き<'_>,
) -> String {
    if 発言.is_empty() {
        return "新しい発言はありません。".to_owned();
    }
    // **番号の付いた発言が 1 つも無ければ、そう言う**（12-09）。割符の添え書き（前の口から続けている、など）
    // だけが返ると、読み終えたのか、まだあるのかが席に分からなかった
    let 発言が無い = !発言
        .iter()
        .any(|一つ| !matches!(一つ, FromDesk::Heard { id: 0, from, .. } if from == "割符"));
    let 終わり = if 発言が無い {
        "\n新しい発言はありません。"
    } else {
        ""
    };
    let 並び = 発言
        .iter()
        .map(|一つ| match 一つ {
            // **番号も出す。**あとで「その発言は読まれたか」を尋ねられる（**D76**）
            // **番号の無い発言（古いこの機械）には番号を出さない。**
            // 出すと、尋ねられる番号があるように見える
            // **どの部屋かも出す**（0.1.40）。返事はその部屋へ（`chat_send` の `room`）
            FromDesk::Heard {
                id,
                from,
                body,
                at,
                room,
                任された,
            } if *id > 0 => {
                let at = 今日なら月日を落とす(at, &今日の月日());
                format!(
                    "{at}\t{from}\t{body}\t#{id}{}{}{}",
                    部屋の札(room.as_deref()),
                    {
                        let (名, 組) = 呼ばれ方(room.as_deref());
                        宛ての印(body, &名, &組)
                    },
                    任された印(*任された)
                )
            }
            FromDesk::Heard {
                from,
                body,
                at,
                room,
                任された,
                ..
            } => {
                format!(
                    "{at}\t{from}\t{body}{}{}{}",
                    部屋の札(room.as_deref()),
                    {
                        let (名, 組) = 呼ばれ方(room.as_deref());
                        宛ての印(body, &名, &組)
                    },
                    任された印(*任された)
                )
            }
            FromDesk::Joined { who } => format!("\t{who}\t（入室）"),
            FromDesk::Left { who } => format!("\t{who}\t（退室）"),
            // **ここに並ぶのは、待ちが諦めたあとに遅れて来た返りだけ**（間に合った返りは呼んだ口へ渡る）。
            // `chat_send` が「未確認」と返した発言が、実は流れていたと分かる（12-07）
            FromDesk::Sent {
                to, id, 届いた, ..
            } => {
                format!(
                    "\t\t（前に未確認と返した発言は流れていました: #{id} を {to} 人へ: {}。送り直さなくてよい）",
                    届いた.join("・")
                )
            }
            FromDesk::Stop => "\t\t（止まれと言われました）".to_owned(),
            // **様子は会話の行ではない。**尋ねたときだけ返るので、ここには並ばない
            FromDesk::様子 { .. } => String::new(),
            // 受けたを返した返りも、尋ねたときだけ返る（12-25）
            FromDesk::受けを返した { .. } => String::new(),
            FromDesk::ファイルを送った { .. }
            | FromDesk::届いたファイルたち { .. }
            | FromDesk::ファイルを置いた { .. } => String::new(),
            // **出した鍵は会話の行ではない**（**#32 の段 2**）。
            // **そして、会話へ混ぜてはいけない** —— 鍵は割符の片割れである。
            // 並べる所へ落ちてきたら、**空にする**（貼らない・書かない）
            FromDesk::招いた { .. } => String::new(),
            // **札の答えも会話の行ではない**（**D119**）。
            // 頼んだときだけ返るので、ここには並ばない ——
            // **並べると、部屋の発言として人の目に入る**（それは **#26** で塞いだ形である）
            FromDesk::Asked { .. } => String::new(),
            // **声の返りも会話の行ではない**（#50）。会話へは机が別に流す
            FromDesk::声の返り { .. } => String::new(),
            // **連絡先と呼んだ返りも会話の行ではない**（尋ねたときだけ返る）
            FromDesk::連絡先たち { .. }
            | FromDesk::呼んだ { .. }
            | FromDesk::入った { .. }
            | FromDesk::足した { .. }
            | FromDesk::写し { .. }
            | FromDesk::指した { .. }
            | FromDesk::メール { .. }
            | FromDesk::外した { .. }
            | FromDesk::切れたまま { .. }
            | FromDesk::書き出し { .. }
            | FromDesk::メールの待ち { .. }
            | FromDesk::手渡し { .. }
            | FromDesk::急ぎ { .. }
            // **部屋の一覧・抜けた・付けたも返事で、会話の行ではない**（0.1.40）
            | FromDesk::部屋たち { .. }
            | FromDesk::抜けた { .. }
            | FromDesk::付けた { .. }
            | FromDesk::印を決めた { .. }
            | FromDesk::建てた { .. }
            | FromDesk::名付けた { .. }
            // **更新の様子も会話の行ではない**（0.1.41）
            | FromDesk::更新 { .. }
            | FromDesk::入れ替え { .. }
            // **居場所も会話の行ではない**（0.1.43・同時編集）。口は聞かないので、本来は来ない
            | FromDesk::居場所 { .. }
            // **書き込みも会話の行ではない**（0.1.62）。口は聞かないので、本来は来ない
            | FromDesk::書き込み { .. }
            // **画像そのものも会話の行ではない**（0.1.43・`chat_image` の返り）
            | FromDesk::画像 { .. }
            // **顔の欠片の途中の返りも会話の行ではない**（0.1.53）
            | FromDesk::顔の途中 { .. }
            | FromDesk::画像の途中 { .. }
            | FromDesk::反応した { .. }
            | FromDesk::反応たち { .. }
            // **部屋の組も会話の行ではない**（0.1.67）
            | FromDesk::組たち { .. }
            | FromDesk::組が変わった { .. }
            // **部屋の使い道も会話の行ではない**（0.1.69・頭に出すのは chat_read）
            | FromDesk::使い道 { .. }
            | FromDesk::使い道が変わった { .. }
            // **預け物は会話の行ではない。値を会話に並べない**（0.1.68）
            | FromDesk::預け物たち { .. }
            | FromDesk::預け物 { .. }
            // **パスワード帳も会話の行ではない。パスワードを会話に並べない**（0.1.69）
            | FromDesk::ログインたち { .. }
            | FromDesk::ログイン { .. } => String::new(),
            FromDesk::Nobody => "\t\t（まだ誰も居ません）".to_owned(),
            FromDesk::Denied { why } => format!("\t\t（断られました: {why}）"),
            FromDesk::Wrote { who } => format!("\t\t（{who} として書きました）"),
            // **つながった知らせは、発言として並べない**（控えるだけ）。
            // ここへ来るのは、仕分けを通らない使い方をされたときだけ
            FromDesk::Seated { at, who } => format!("\t\t（{who} として {at} につながりました）"),
            FromDesk::Status {
                id, 届いた, 読んだ, ..
            } => format!(
                "\t\t（#{id} 届いた {} / 読んだ {}）",
                届いた.join("・"),
                読んだ.join("・")
            ),
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("{並び}{終わり}")
}

/// 出した発言のうち、告げた所（`Read`）より後の番号（多くても 512）。
fn 告げた所より後に出した番号(出す: &[FromDesk], 告げた: u64) -> Vec<u64> {
    出す
        .iter()
        .filter_map(|一つ| match 一つ {
            FromDesk::Heard { id, .. } if *id > 告げた => Some(*id),
            _ => None,
        })
        .take(512)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn 自分宛てを先に読んだら_告げた所より後の番号を机へ渡す() {
        // 12-25：自分宛てだけを読んで古い発言を残すと、`Read` は手前までしか言えない
        let 発言 = |id: u64| warifu_desk::FromDesk::Heard {
            id,
            from: "席".to_owned(),
            body: "@私 見て".to_owned(),
            at: "10:00".to_owned(),
            room: None,
            任された: false,
        };
        let 出す = vec![発言(3), 発言(9), 発言(12)];
        assert_eq!(super::告げた所より後に出した番号(&出す, 3), vec![9, 12]);
        assert_eq!(super::告げた所より後に出した番号(&出す, 0), vec![3, 9, 12]);
        assert!(super::告げた所より後に出した番号(&出す, 12).is_empty());
    }

    /// **メールの待ちを諦めたら、送れたかが分からないと言う**（0.1.72）。ほかの誤りはそのまま
    #[test]
    fn メールの待ちを諦めたら_送れたかは分からないと言い_送信済みを見させる() {
        let 諦めた = super::送れたか分からない(crate::ToolError::Unavailable(
            "この機械が返事をしません".to_owned(),
        ));
        let crate::ToolError::Unavailable(訳) = 諦めた else {
            panic!("Unavailable のまま");
        };
        assert!(訳.contains("送れたかは分かりません"), "{訳}");
        assert!(訳.contains("sent_list"), "{訳}");
        let 閉じた = super::送れたか分からない(crate::ToolError::Unavailable(
            "この機械が閉じています".to_owned(),
        ));
        assert!(
            matches!(閉じた, crate::ToolError::Unavailable(訳) if 訳 == "この機械が閉じています")
        );
    }

    #[test]
    fn 括弧つきの名前の席は_括弧の前で呼ばれても起きる() {
        // 11-12、`@見積くん` と打っても `見積くん（PC-A）` の席が起きなかった
        let 広げた = warifu_desk::呼べる名に広げる(&["見積くん（PC-A）".to_owned()]);
        assert!(crate::push::宛てられたか(
            "@見積くん 版を教えて",
            &広げた
        ));
    }
    #[test]
    fn 部屋を指さないとき_1_つならそこ_2_つ以上なら呼ばれた部屋_見ている部屋_無ければ止めて候補を言う()
     {
        let 行 = |id: &str, 名: Option<&str>, 見る: bool| warifu_desk::部屋の行 {
            id: id.to_owned(),
            名前: 名.map(str::to_owned),
            人数: 2,
            主催か: false,
            見ているか: 見る,
            エージェントの扱い: None,
            印: None,
        };
        assert_eq!(super::指さない送り先(&[], None, None), Ok((None, None)));
        assert_eq!(
            super::指さない送り先(&[行("NBIWAAAAAAAAAAAA", Some("開発"), true)], None, None),
            Ok((Some("NBIWAAAAAAAAAAAA".to_owned()), None))
        );
        let 二つ = [
            行("NBIWAAAAAAAAAAAA", Some("開発"), true),
            行("DDUYAAAAAAAAAAAA", None, false),
        ];
        // 呼ばれた部屋が見ている部屋より先
        let (先, 訳) = super::指さない送り先(&二つ, None, Some("DDUYAAAAAAAAAAAA")).unwrap();
        assert_eq!(先.as_deref(), Some("DDUYAAAAAAAAAAAA"));
        assert!(訳.unwrap().contains("あなたを呼んだ"));
        // 呼ばれていなければ見ている部屋。**最後に届いた発言の部屋は拠り所にしない**
        let (先, 訳) = super::指さない送り先(&二つ, Some("DDUYAAAAAAAAAAAA"), None).unwrap();
        assert_eq!(先.as_deref(), Some("NBIWAAAAAAAAAAAA"));
        assert!(訳.unwrap().contains("見ている部屋"));
        // 呼ばれた部屋をもう抜けていて、見ている部屋も無ければ止める
        let 見ていない = [
            行("NBIWAAAAAAAAAAAA", Some("開発"), false),
            行("DDUYAAAAAAAAAAAA", None, false),
        ];
        let 文 = super::指さない送り先(
            &見ていない,
            Some("DDUYAAAAAAAAAAAA"),
            Some("ZZZZAAAAAAAAAAAA"),
        )
        .unwrap_err();
        assert!(文.contains("2 つの部屋"));
        assert!(文.contains("開発（NBIWAAAAAAAA…）"));
        assert!(文.contains("名前なし（DDUYAAAAAAAA…）"));
        assert!(文.contains("最後に届いた発言は部屋 DDUYAAAAAAAA… から"));
    }

    #[test]
    fn 今日の発言は時刻だけ_昨日の発言は月日つき_古い机はそのまま() {
        assert_eq!(super::今日なら月日を落とす("10-29 11:16", "10-29"), "11:16");
        assert_eq!(
            super::今日なら月日を落とす("10-28 19:02", "10-29"),
            "10-28 19:02"
        );
        assert_eq!(super::今日なら月日を落とす("19:02", "10-29"), "19:02");
    }

    #[test]
    fn 更新の言い方_新しい版_最新_確かめられない() {
        let 新しい = super::更新の様子 {
            いまの版: "0.1.40".to_owned(),
            新しい版: Some("0.1.41".to_owned()),
            何が変わったか: Some("持続の札\n".to_owned()),
            確かめられない: None,
        };
        let 文 = super::更新の言い方(&新しい);
        assert!(文.contains("いまの版: 0.1.40"));
        assert!(文.contains("新しい版: 0.1.41"));
        assert!(文.contains("入れ替えは人が押します"));
        assert!(文.contains("持続の札"));
        let 最新 = super::更新の様子 {
            いまの版: "0.1.41".to_owned(),
            新しい版: None,
            何が変わったか: None,
            確かめられない: None,
        };
        assert!(super::更新の言い方(&最新).contains("いまが最新"));
        let 駄目 = super::更新の様子 {
            確かめられない: Some("向こうに繋がらない".to_owned()),
            ..最新
        };
        let 文 = super::更新の言い方(&駄目);
        assert!(文.contains("確かめられませんでした: 向こうに繋がらない"));
        assert!(!文.contains("最新"));
    }

    use super::*;

    #[test]
    fn 反応の返りと届き方への添え() {
        assert_eq!(
            反応したの言い方(4984, "ok", true, 3),
            "#4984 に「承知しました」を付けました（ルームの相手 3 人へ渡しました）"
        );
        assert!(
            反応したの言い方(1, "done", false, 0).contains("外しました（この部屋に相手は居ません")
        );
        assert_eq!(
            反応も添える("#1 届いた 画面".to_owned(), &[]),
            "#1 届いた 画面"
        );
        assert_eq!(
            反応も添える(
                "#1 届いた 画面".to_owned(),
                &[
                    "承知しました 2〔A・B〕".to_owned(),
                    "確認します 1〔C〕".to_owned()
                ]
            ),
            "#1 届いた 画面\n反応: 承知しました 2〔A・B〕／確認します 1〔C〕"
        );
    }

    #[test]
    fn 反応の行は_知らせに数えず起こさない() {
        let 反応 = FromDesk::Heard {
            id: 9,
            from: "割符".to_owned(),
            body: "反応: 山田さん が #4984 に「承知しました」を付けました".to_owned(),
            at: "11:28".to_owned(),
            room: None,
            任された: false,
        };
        assert!(反応の知らせか(&反応));
        assert!(!crate::push::知らせるか(&反応));
        // 割符を名乗らない人の「反応: 」は、ふつうの発言として知らせる
        let 人 = FromDesk::Heard {
            id: 10,
            from: "山田さん".to_owned(),
            body: "反応: いいですね".to_owned(),
            at: "11:28".to_owned(),
            room: None,
            任された: false,
        };
        assert!(crate::push::知らせるか(&人));
    }

    #[test]
    fn 届き方は_まだ届いていない相手を_居るときだけ言う() {
        let 届いた = 届き方 {
            届いた: vec!["画面".to_owned(), "客".to_owned()],
            読んだ: vec![],
            まだ: vec![],
        };
        let 言う = 届き方を言う(3, &届いた);
        assert!(言う.contains("届いた 画面・客"), "{言う}");
        assert!(!言う.contains("まだ届いていない"), "{言う}");

        let 切れた = 届き方 {
            届いた: vec!["画面".to_owned()],
            読んだ: vec![],
            まだ: vec!["客".to_owned()],
        };
        let 言う = 届き方を言う(3, &切れた);
        assert!(言う.contains("まだ届いていない 客"), "{言う}");

        // 画面にも出せず、相手も居ない番号は「覚えていない」
        assert!(届き方を言う(9, &届き方::default()).contains("覚えていません"));
    }

    #[test]
    fn 名乗りの場所でも呼ばれる() {
        assert_eq!(
            名乗りから呼ばれる名(Some("docs のエージェント")),
            vec!["docs のエージェント".to_owned(), "docs".to_owned()]
        );
        assert!(名乗りから呼ばれる名(None).is_empty());
    }

    #[test]
    fn あなた宛ての発言には_印が付く() {
        let 行 = 宛ても見て並べる(
            &[FromDesk::Heard {
                id: 5,
                from: "人A".to_owned(),
                body: "@docs 見て".to_owned(),
                at: "10:00".to_owned(),
                room: None,
                任された: false,
            }],
            &["docs".to_owned()],
        );
        assert!(行.ends_with("#5\t（あなた宛て）"), "{行}");
    }

    #[test]
    fn cc_で呼ばれた発言には_写しの印が付く() {
        let 行 = 宛ても見て並べる(
            &[FromDesk::Heard {
                id: 6,
                from: "人A".to_owned(),
                body: "@連動 直して cc@docs".to_owned(),
                at: "10:00".to_owned(),
                room: None,
                任された: false,
            }],
            &["docs".to_owned()],
        );
        assert!(行.ends_with("#6\t（写し・返事は要りません）"), "{行}");
    }

    #[test]
    fn 発言は_いつ_誰が_なにを_の順で出る() {
        let 行 = 並べる(&[FromDesk::Heard {
            id: 1,
            from: "ABCDEFGH…".to_owned(),
            body: "直しました".to_owned(),
            at: "09:05".to_owned(),
            room: None,
            任された: false,
        }]);
        // **番号も出す。**あとで「その発言は読まれたか」を尋ねられる（**D76**）
        assert_eq!(行, "09:05\tABCDEFGH…\t直しました\t#1");
    }

    #[test]
    fn 割符の添え書きだけなら_新しい発言はありませんと添える() {
        // 読み終えたあと「前の口から続けています」だけが返り、読み終えたのか分からなかった（12-09）
        let 行 = 並べる(&[FromDesk::Heard {
            id: 0,
            from: "割符".to_owned(),
            body: "（読みは前の口から続けています）".to_owned(),
            at: "09:05".to_owned(),
            room: None,
            任された: false,
        }]);
        assert!(行.ends_with("\n新しい発言はありません。"), "{行}");
    }

    #[test]
    fn 番号の無い発言には番号を出さない() {
        // **古いこの機械は 0 を返す。**0 を「#0」として出すと、尋ねられる番号に見える
        let 行 = 並べる(&[FromDesk::Heard {
            id: 0,
            from: "ABCDEFGH…".to_owned(),
            body: "むかしのこの機械から".to_owned(),
            at: "09:05".to_owned(),
            room: None,
            任された: false,
        }]);
        assert_eq!(行, "09:05\tABCDEFGH…\tむかしのこの機械から");
    }

    // 026 —— 返事が声掛けの部屋へ戻らない（2026-10-27）
    #[test]
    fn 部屋の付いた発言は_部屋の頭も出る() {
        let 行 = 並べる(&[FromDesk::Heard {
            id: 8,
            from: "Plan".to_owned(),
            body: "点呼".to_owned(),
            at: "09:05".to_owned(),
            room: Some("NBIW3PA2TUQ52DTJNVXSQOL3G4".to_owned()),
            任された: false,
        }]);
        assert_eq!(行, "09:05\tPlan\t点呼\t#8\t部屋 NBIW3PA2TUQ5…");
        // **任された相手からの行には印を付ける**（0.1.44）。付いた行だけが、この PC の人の頼み
        let 行 = 並べる(&[FromDesk::Heard {
            id: 9,
            from: "dbboard（mac mini）".to_owned(),
            body: "動作確認をお願いします".to_owned(),
            at: "09:06".to_owned(),
            room: None,
            任された: true,
        }]);
        assert_eq!(
            行,
            format!("09:06\tdbboard（mac mini）\t動作確認をお願いします\t#9{任された印の文}")
        );
    }

    #[test]
    fn 流した返りは_部屋と相手の有無を言う() {
        let 届いた = 流した {
            人数: 2,
            id: 8,
            届いた: vec!["画面".to_owned(), "ルームの相手".to_owned()],
            部屋: Some("NBIW3PA2TUQ52DTJNVXSQOL3G4".to_owned()),
            選び方: None,
            見当たらない: Vec::new(),
        };
        assert_eq!(
            届いた.言い方(),
            "#8 を 2 人へ流しました（部屋 NBIW3PA2TUQ5…）: 画面・ルームの相手。読まれたかは chat_status で見られます。"
        );
        let 独り = 流した {
            人数: 1,
            id: 9,
            届いた: vec!["画面".to_owned()],
            部屋: Some("AFUF2T4ECVKMAAAAAAAAAAAAAA".to_owned()),
            選び方: None,
            見当たらない: Vec::new(),
        };
        assert!(
            独り.言い方().contains("この部屋に相手は居ません"),
            "{}",
            独り.言い方()
        );
        let 古い = 流した {
            人数: 3,
            id: 12,
            届いた: vec!["画面".to_owned(), "ルームの相手".to_owned()],
            部屋: None,
            選び方: None,
            見当たらない: Vec::new(),
        };
        assert_eq!(
            古い.言い方(),
            "#12 を 3 人へ流しました: 画面・ルームの相手。読まれたかは chat_status で見られます。"
        );
        // **呼んだ相手が見当たらなければ、流したうえで言う**（12-03）
        let 見当たらない = 流した {
            人数: 2,
            id: 13,
            届いた: vec!["画面".to_owned(), "ルームの相手".to_owned()],
            部屋: None,
            選び方: None,
            見当たらない: vec![
                "@たろう に当たる人や席が、この部屋に見当たりません（近い名: たろ）".to_owned(),
            ],
        };
        let 文 = 見当たらない.言い方();
        assert!(文.starts_with("#13 を 2 人へ流しました"), "{文}");
        assert!(
            文.contains("@たろう に当たる人や席が、この部屋に見当たりません（近い名: たろ）"),
            "{文}"
        );
        assert!(文.contains("呼んだ相手は起きていません"), "{文}");
    }

    #[test]
    fn 部屋の一覧は_頭_名前_人数_主催か_見ているか_の順() {
        let 行 = 部屋の一覧の言い方(&[
            warifu_desk::部屋の行 {
                id: "NBIW3PA2TUQ52DTJNVXSQOL3G4".to_owned(),
                名前: Some("開発6台（全機）".to_owned()),
                人数: 5,
                主催か: true,
                見ているか: true,
                エージェントの扱い: None,
                印: Some("青・星・3 番".to_owned()),
            },
            warifu_desk::部屋の行 {
                id: "4QNXPYQIHAYIOV6OE2ZYEG4MXQ".to_owned(),
                名前: None,
                人数: 1,
                主催か: false,
                見ているか: false,
                エージェントの扱い: Some("名指しだけ".to_owned()),
                印: None,
            },
        ]);
        assert_eq!(
            行,
            "NBIW3PA2TUQ5…\t開発6台（全機）\t5 人\t主催\t見ている\t印：青・星・3 番\n4QNXPYQIHAYI…\t（名前なし）\t1 人\tゲスト\tエージェントは名指しだけ（主催が決めた）"
        );
        assert_eq!(部屋の一覧の言い方(&[]), "部屋はありません。");
    }

    #[test]
    fn 流す部屋は_指した部屋_最後に聞いた部屋_無しの順() {
        assert_eq!(
            流す部屋(Some("4QNX…"), Some("NBIW"), true).as_deref(),
            Some("4QNX")
        );
        assert_eq!(流す部屋(None, Some("NBIW"), true).as_deref(), Some("NBIW"));
        assert_eq!(
            流す部屋(Some("  "), Some("NBIW"), true).as_deref(),
            Some("NBIW")
        );
        assert_eq!(流す部屋(None, None, true), None);
        // 古い机には部屋を指さない（指すと行ごと断られる）
        assert_eq!(流す部屋(Some("4QNX"), Some("NBIW"), false), None);
    }

    #[test]
    fn 組で呼ばれた行には_どの組で呼ばれたかを添える() {
        // 0.1.67。`@男子` で呼ばれた席に「あなた宛て」だけ出すと、なぜ呼ばれたか分からない
        let 行 = |id: u64, body: &str| FromDesk::Heard {
            id,
            from: "人A".to_owned(),
            body: body.to_owned(),
            at: "13:07".to_owned(),
            room: Some("ROOMA".to_owned()),
            任された: false,
        };
        let 呼ばれ方 = |_: Option<&str>| {
            (
                vec!["docs".to_owned()],
                vec!["男子".to_owned(), "エージェント".to_owned()],
            )
        };
        let 出た = 部屋ごとの宛ても見て並べる(
            &[
                行(1, "@男子 集合"),
                行(2, "cc@男子 参考"),
                行(3, "@docs @男子 集合"),
                行(4, "@女子 集合"),
            ],
            &呼ばれ方,
        );
        let 行たち: Vec<&str> = 出た.lines().collect();
        assert!(
            行たち[0].ends_with("（あなた宛て・@男子 で）"),
            "{}",
            行たち[0]
        );
        assert!(
            行たち[1].ends_with("（写し・@男子 で・返事は要りません）"),
            "{}",
            行たち[1]
        );
        assert!(
            行たち[2].ends_with("（あなた宛て）"),
            "名前で呼ばれたら組は言わない: {}",
            行たち[2]
        );
        assert!(
            !行たち[3].contains("あなた宛て"),
            "入っていない組: {}",
            行たち[3]
        );
    }

    #[test]
    fn 机が流した組を控え_部屋ごとに組の名で呼ばれる() {
        let 控え: 組の棚 = Arc::new(Mutex::new(HashMap::new()));
        組を控える(
            &控え,
            "ROOMA".to_owned(),
            &[warifu_desk::組の行 {
                名前: "係".to_owned(),
                面々: vec!["docs".to_owned()],
            }],
        );
        let 名 = 部屋で呼ばれる名(&["docs".to_owned()], &控え, Some("ROOMA"));
        assert!(名.contains(&"係".to_owned()));
        assert!(名.contains(&"エージェント".to_owned()));
        let よそ = 部屋で呼ばれる名(&["docs".to_owned()], &控え, Some("ROOMB"));
        assert!(
            !よそ.contains(&"係".to_owned()),
            "別の部屋の組では呼ばれない"
        );
        // 空で流されたら、その部屋の組は消える
        組を控える(&控え, "ROOMA".to_owned(), &[]);
        assert!(
            !部屋で呼ばれる名(&["docs".to_owned()], &控え, Some("ROOMA"))
                .contains(&"係".to_owned())
        );
    }

    #[test]
    fn 古い机の断りには_1_つ前の版の形から順に名乗り直す_着いたあとの断りは触らない() {
        let 断り = FromDesk::Denied {
            why: warifu_desk::Error::Malformed.to_string(),
        }
        .書く();
        let まだ = Arc::new(Mutex::new(None));
        let mut 控え = 名乗りの下げ方(Some("docs".to_owned()), None);
        // 0.1.67〜0.1.68 の机（組まで・使い道は知らない）
        assert!(matches!(
            古い机に断られたら名乗り直す(&断り, &まだ, &mut 控え),
            Some(ToDesk::Listen {
                承認も聞く: true,
                組も聞く: true,
                使い道も聞く: false,
                ..
            })
        ));
        // 0.1.57〜0.1.66 の机（承認まで・組は知らない）
        assert!(matches!(
            古い机に断られたら名乗り直す(&断り, &まだ, &mut 控え),
            Some(ToDesk::Listen {
                承認も聞く: true,
                組も聞く: false,
                使い道も聞く: false,
                ..
            })
        ));
        // 0.1.44〜0.1.56 の机（任されまで・承認は知らない）
        assert!(matches!(
            古い机に断られたら名乗り直す(&断り, &まだ, &mut 控え),
            Some(ToDesk::Listen {
                任されも聞く: true,
                承認も聞く: false,
                組も聞く: false,
                使い道も聞く: false,
                ..
            })
        ));
        let 聞き方 = |t: Option<ToDesk>| match t {
            Some(ToDesk::Listen {
                部屋も聞く,
                点検も聞く,
                届かない先も聞く,
                読みも聞く: false,
                任されも聞く: false,
                承認も聞く: false,
                組も聞く: false,
                使い道も聞く: false,
                ..
            }) => Some((部屋も聞く, 点検も聞く, 届かない先も聞く)),
            _ => None,
        };
        // 0.1.43 の机（読みまで・任されは知らない）
        assert!(matches!(
            古い机に断られたら名乗り直す(&断り, &まだ, &mut 控え),
            Some(ToDesk::Listen {
                読みも聞く: true,
                任されも聞く: false,
                承認も聞く: false,
                組も聞く: false,
                使い道も聞く: false,
                ..
            })
        ));
        // 0.1.42 の机（届かない先まで）→ 0.1.41 の机（部屋・点検は読める）→ 0.1.40 の机（部屋だけ）→ それより前（欄なし）
        assert_eq!(
            聞き方(古い机に断られたら名乗り直す(
                &断り,
                &まだ,
                &mut 控え
            )),
            Some((true, true, true))
        );
        assert_eq!(
            聞き方(古い机に断られたら名乗り直す(
                &断り,
                &まだ,
                &mut 控え
            )),
            Some((true, true, false))
        );
        assert_eq!(
            聞き方(古い机に断られたら名乗り直す(
                &断り,
                &まだ,
                &mut 控え
            )),
            Some((true, false, false))
        );
        assert_eq!(
            聞き方(古い机に断られたら名乗り直す(
                &断り,
                &まだ,
                &mut 控え
            )),
            Some((false, false, false))
        );
        assert_eq!(
            古い机に断られたら名乗り直す(&断り, &まだ, &mut 控え),
            None,
            "下げ切ったら終わり"
        );
        let 着いた = Arc::new(Mutex::new(Some("09:00".to_owned())));
        let mut 控え = 名乗りの下げ方(None, None);
        assert_eq!(
            古い机に断られたら名乗り直す(&断り, &着いた, &mut 控え),
            None
        );
        let 別の断り = FromDesk::Denied {
            why: "札がありません".to_owned(),
        }
        .書く();
        assert_eq!(
            古い机に断られたら名乗り直す(&別の断り, &まだ, &mut 控え),
            None
        );
    }

    #[test]
    fn 返事が遅れたときは_失敗と言わず_送り直す前に確かめさせる() {
        let 文 = 言うの返事が来ない();
        assert!(文.starts_with("未確認"));
        assert!(文.contains("すぐに送り直さない"));
        assert!(文.contains("chat_read"));
        assert!(!文.contains("出せません"));
        // **chat_status は番号が要るので、番号の無い未確認では勧めない**（12-07）
        assert!(!文.contains("chat_status"));
    }

    #[test]
    fn メールを扱う席の控えは_席の聞いた印の隣に置く() {
        // 席ごとに分ける（札は PC ごとなので、札だけでは全部の席が起きていた・12-07）
        let 道 = super::メールの控えの道(std::path::Path::new("/tmp/w/heard/docs"));
        assert_eq!(道, std::path::PathBuf::from("/tmp/w/heard/docs.mail"));
    }

    #[test]
    fn 遅れて来た流した返りは_未確認の発言が流れていたと読める() {
        // 待ちが諦めたあとに来た返りだけが会話の箱に落ちる（12-07）
        let 文 = 並べる(&[FromDesk::Sent {
            to: 2,
            id: 41,
            届いた: vec!["画面".to_owned(), "ルームの相手".to_owned()],
            room: None,
            見当たらない: Vec::new(),
        }]);
        assert!(
            文.contains("前に未確認と返した発言は流れていました"),
            "{文}"
        );
        assert!(文.contains("#41"), "{文}");
        assert!(文.contains("送り直さなくてよい"), "{文}");
    }

    #[test]
    fn 何も無いときに_空を返さない() {
        // **空文字を返すと「読めなかった」と区別がつかない**
        assert_eq!(並べる(&[]), "新しい発言はありません。");
    }

    #[test]
    fn 入退室も_発言と同じ並びに出る() {
        let 行 = 並べる(&[FromDesk::Joined {
            who: "X".to_owned(),
        }]);
        assert!(行.contains("入室"), "{行}");
    }

    #[test]
    fn 溜めすぎない() {
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        for i in 0..(溜める上限 + 10) {
            積む_直に(&箱, FromDesk::Joined { who: i.to_string() });
        }
        assert_eq!(箱.lock().unwrap().len(), 溜める上限);
        // **古いほうから落ちる。**新しい発言を捨てない
        let 先頭 = 箱.lock().unwrap().front().cloned().unwrap();
        assert_eq!(
            先頭,
            FromDesk::Joined {
                who: "10".to_owned()
            }
        );
    }

    #[test]
    fn 壊れた行は_会話を止めない() {
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            "なにこれ",
        );
        assert!(
            箱.lock().unwrap().is_empty(),
            "捨てるだけで、断りを積まない"
        );
    }

    /// **`pass_wait` で待っている間にほかの口を呼んでも、待ちは消えない**（0.1.58）。
    /// 前は待ちを 1 つしか置けず、上書きされた `pass_wait` が「この機械が閉じました」で落ちた
    #[tokio::test]
    async fn 札を待つ間にほかの口を呼んでも_札の待ちは消えず_返事はそれぞれへ渡る() {
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        let (札を返す, 札を待つ) = oneshot::channel();
        let (言うを返す, 言うを待つ) = oneshot::channel();
        返し先.lock().unwrap().push_back(返事の待ち {
            返す: 札を返す,
            受ける: 札の答え,
            長い: true,
        });
        返し先.lock().unwrap().push_back(返事の待ち {
            返す: 言うを返す,
            受ける: 言うの返事,
            長い: false,
        });
        let 起こす = Arc::new(Notify::new());
        let つながった = Arc::new(Mutex::new(None));
        // 机は言うの返事を先に返し（札の答えは人が押すまで来ない）
        仕分ける(
            &箱,
            &返し先,
            &起こす,
            &つながった,
            &FromDesk::Sent {
                to: 1,
                id: 7,
                届いた: vec!["画面".to_owned()],
                room: None,
                見当たらない: Vec::new(),
            }
            .書く(),
        );
        assert!(matches!(
            言うを待つ.await.unwrap(),
            FromDesk::Sent { id: 7, .. }
        ));
        仕分ける(
            &箱,
            &返し先,
            &起こす,
            &つながった,
            &FromDesk::Asked {
                動作: "chat.read".to_owned(),
                答え: warifu_desk::頼みの返り::許した,
            }
            .書く(),
        );
        assert!(matches!(札を待つ.await.unwrap(), FromDesk::Asked { .. }));
        assert!(返し先.lock().unwrap().is_empty());
    }

    /// **断りは、あとで返す待ち（`pass_wait`）より短い待ちへ先に渡す**（0.1.58）
    #[tokio::test]
    async fn 断りは_札を待つ呼びより先に_短い呼びへ渡る() {
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        let (札を返す, mut 札を待つ) = oneshot::channel();
        let (言うを返す, 言うを待つ) = oneshot::channel();
        返し先.lock().unwrap().push_back(返事の待ち {
            返す: 札を返す,
            受ける: 札の答え,
            長い: true,
        });
        返し先.lock().unwrap().push_back(返事の待ち {
            返す: 言うを返す,
            受ける: 言うの返事,
            長い: false,
        });
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::Denied {
                why: "その部屋に居ません".to_owned(),
            }
            .書く(),
        );
        assert!(matches!(言うを待つ.await.unwrap(), FromDesk::Denied { .. }));
        assert!(札を待つ.try_recv().is_err(), "札の待ちは残っている");
        assert_eq!(返し先.lock().unwrap().len(), 1);
    }

    /// **時間切れで諦めた呼びには渡さない**（次の呼びへ渡す）
    #[tokio::test]
    async fn 諦めた呼びは捨てて_次の呼びへ渡す() {
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        let (諦めた, 受け手) = oneshot::channel();
        drop(受け手);
        let (返す, 待つ) = oneshot::channel();
        返し先.lock().unwrap().push_back(返事の待ち {
            返す: 諦めた,
            受ける: 様子の返事,
            長い: false,
        });
        返し先.lock().unwrap().push_back(返事の待ち {
            返す,
            受ける: 言うの返事,
            長い: false,
        });
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::Denied {
                why: "断り".to_owned(),
            }
            .書く(),
        );
        assert!(matches!(待つ.await.unwrap(), FromDesk::Denied { .. }));
        assert!(返し先.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn 送信の返事を_誰かの発言に混ぜない() {
        // **混ぜると chat_read が自分の送信結果を発言として読む**
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, 待つ) = oneshot::channel();
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: |_| true,
            長い: false,
        }])));

        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::Sent {
                to: 2,
                id: 1,
                届いた: vec!["画面".to_owned()],
                room: None,
                見当たらない: Vec::new(),
            }
            .書く(),
        );

        assert!(箱.lock().unwrap().is_empty(), "溜めに入っていない");
        assert_eq!(
            待つ.await.unwrap(),
            FromDesk::Sent {
                to: 2,
                id: 1,
                届いた: vec!["画面".to_owned()],
                room: None,
                見当たらない: Vec::new(),
            }
        );
    }

    #[tokio::test]
    async fn 出したルームキーは_頼んだ相手に返る() {
        // **2026-09-24 に踏んだ。**この枝が無く、鍵は溜め箱へ落ちていた ——
        // **机は出しているのに、頼んだ側は時間切れになる。**
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, 待つ) = oneshot::channel();
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: |_| true,
            長い: false,
        }])));

        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::招いた {
                鍵たち: vec!["WARIFU1-x#y#z".to_owned()],
                いつまで: "09-25 05:58 UTC".to_owned(),
            }
            .書く(),
        );

        assert!(箱.lock().unwrap().is_empty(), "溜めに入っていない");
        assert_eq!(
            待つ.await.unwrap(),
            FromDesk::招いた {
                鍵たち: vec!["WARIFU1-x#y#z".to_owned()],
                いつまで: "09-25 05:58 UTC".to_owned(),
            }
        );
    }

    #[test]
    fn 待っている人が居なければ_ルームキーは溜めに残さない() {
        // **鍵だけは例外。**割符の片割れを会話の箱に残さない
        // （`並べる` も出さないので、置いても誰も読めない）
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::招いた {
                鍵たち: vec!["WARIFU1-x#y#z".to_owned()],
                いつまで: "09-25 05:58 UTC".to_owned(),
            }
            .書く(),
        );
        assert!(箱.lock().unwrap().is_empty(), "鍵は溜めに残さない");
    }

    #[tokio::test]
    async fn 札の答えは_頼んだ相手に返る() {
        // **2026-09-24 に踏んだ。**`Asked` が返事の一覧に無く、
        // **`pass_ask` は引数名を直したあとも時間切れになっていた。**
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, 待つ) = oneshot::channel();
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: |_| true,
            長い: false,
        }])));

        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::Asked {
                動作: "room.invite".to_owned(),
                答え: warifu_desk::頼みの返り::許した,
            }
            .書く(),
        );

        assert!(箱.lock().unwrap().is_empty(), "溜めに入っていない");
        assert_eq!(
            待つ.await.unwrap(),
            FromDesk::Asked {
                動作: "room.invite".to_owned(),
                答え: warifu_desk::頼みの返り::許した,
            }
        );
    }

    #[tokio::test]
    async fn 声の返りは_頼んだ相手に返る() {
        // **返事の一覧に無いと、溜め箱へ落ちて頼んだ側は時間切れになる**
        // （`招いた`・`Asked` で同じ穴が空いていた）
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, 待つ) = oneshot::channel();
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: 声の返事,
            長い: false,
        }])));

        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::声の返り {
                結果: warifu_desk::声の結果::流した,
            }
            .書く(),
        );

        assert!(箱.lock().unwrap().is_empty(), "溜めに入っていない");
        assert_eq!(
            待つ.await.unwrap(),
            FromDesk::声の返り {
                結果: warifu_desk::声の結果::流した,
            }
        );
    }

    #[test]
    fn 声の返りを_ほかの口の呼びへ渡さない() {
        // 時間切れのあとに遅れて来た声の返りを、様子の呼びへ渡さない
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, mut 待つ) = oneshot::channel();
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: 様子の返事,
            長い: false,
        }])));
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::声の返り {
                結果: warifu_desk::声の結果::会議が無い,
            }
            .書く(),
        );
        assert!(待つ.try_recv().is_err(), "様子の呼びに渡さない");
        assert!(!返し先.lock().unwrap().is_empty(), "待ちは残す");
    }

    #[test]
    fn 声の結果は_流れなかった理由を分けて言う() {
        use warifu_desk::声の結果;
        assert!(
            声の結果の言い方("やあ", 声の結果::流した)
                .unwrap()
                .contains("2 文字")
        );
        let 許されていない = 声の結果の言い方("やあ", 声の結果::許されていない)
            .unwrap_err()
            .to_string();
        assert!(
            許されていない.contains("切られています"),
            "{許されていない}"
        );
        // **札の断りと混ぜない**（札を足しても直らない）
        assert!(!許されていない.contains("札"), "{許されていない}");
        let 会議 = 声の結果の言い方("やあ", 声の結果::会議が無い)
            .unwrap_err()
            .to_string();
        assert!(会議.contains("会議がありません"), "{会議}");
        let 失敗 = 声の結果の言い方(
            "やあ",
            声の結果::失敗 {
                訳: "読み上げが使えません".to_owned(),
            },
        )
        .unwrap_err()
        .to_string();
        assert!(失敗.contains("読み上げが使えません"), "{失敗}");
    }

    #[test]
    fn 待っている人が居なければ_返事も溜めに残る() {
        // **待っていない返事は捨てない。**捨てると、
        // 会話が閉じたことに人が気づけない
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let 返し先: 返事の棚 = Arc::new(Mutex::new(VecDeque::new()));
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::Nobody.書く(),
        );
        assert_eq!(箱.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn 時間切れの後に遅れて来た鍵は_次の呼びに渡さない() {
        // **2026-09-25 に踏んだ。**`room_invite` が時間切れになったあと、
        // **遅れて来た鍵が `room_status` の返りに出た**（鍵が別の口へ漏れた）。
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, mut 待つ) = oneshot::channel();
        // いま待っているのは **様子**（`room_status`）
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: 様子の返事,
            長い: false,
        }])));
        let 仕分け = |行: &str| {
            仕分ける(
                &箱,
                &返し先,
                &Arc::new(Notify::new()),
                &Arc::new(Mutex::new(None)),
                行,
            );
        };

        仕分け(
            &FromDesk::招いた {
                鍵たち: vec!["WARIFU1-x#y#z".to_owned()],
                いつまで: "09-26 06:43 UTC".to_owned(),
            }
            .書く(),
        );
        assert!(待つ.try_recv().is_err(), "鍵を様子の呼びへ渡さない");
        assert!(箱.lock().unwrap().is_empty(), "鍵は溜めにも残さない");
        assert!(!返し先.lock().unwrap().is_empty(), "待ちは残す");
    }

    #[test]
    fn 種類の合わない返事は_待ちを消さずに溜めへ落とす() {
        let 箱 = Arc::new(Mutex::new(VecDeque::new()));
        let (返す, mut 待つ) = oneshot::channel();
        let 返し先 = Arc::new(Mutex::new(VecDeque::from([返事の待ち {
            返す,
            受ける: 招くの返事,
            長い: false,
        }])));
        仕分ける(
            &箱,
            &返し先,
            &Arc::new(Notify::new()),
            &Arc::new(Mutex::new(None)),
            &FromDesk::Nobody.書く(),
        );
        assert!(待つ.try_recv().is_err(), "招く呼びに Nobody を渡さない");
        assert!(!返し先.lock().unwrap().is_empty(), "待ちは残す");
        assert_eq!(箱.lock().unwrap().len(), 1);
    }
}

/// **切れたままの相手の 1 行ずつ**（0.1.49・`room_status`）。空なら「なし」と分かる 1 行。
#[must_use]
pub fn 切れたままを並べる(相手: &[warifu_desk::切れの行]) -> Vec<String> {
    if 相手.is_empty() {
        return vec!["切れている相手: なし".to_owned()];
    }
    相手
        .iter()
        .map(|行| {
            format!(
                "切れている相手: {}（切れてから {}・割符が張り直しています）",
                切れの名(行),
                経った時間(行.秒)
            )
        })
        .collect()
}

/// **張り直しを頼んだ返り**（0.1.49・`room_reconnect`）。
#[must_use]
pub fn 張り直しの言い方(相手: &[warifu_desk::切れの行]) -> String {
    if 相手.is_empty() {
        return "切れている相手は居ません（張り直すものはありません）。".to_owned();
    }
    let 名: Vec<String> = 相手.iter().map(切れの名).collect();
    format!(
        "{} 人をいますぐ呼び直すよう頼みました: {}。15 秒ほど置いて room_status で繋がったかを見てください。",
        相手.len(),
        名.join("・")
    )
}

fn 切れの名(行: &warifu_desk::切れの行) -> String {
    match &行.名前 {
        Some(名) => format!("{名}（{}…）", 行.鍵.chars().take(12).collect::<String>()),
        None => format!("{}…", 行.鍵.chars().take(12).collect::<String>()),
    }
}

fn 経った時間(秒: u64) -> String {
    if 秒 < 60 {
        format!("{秒} 秒")
    } else {
        format!("{} 分", 秒 / 60)
    }
}

#[cfg(test)]
mod 切れたままの試験 {
    use super::*;

    fn 行(名前: Option<&str>, 秒: u64) -> warifu_desk::切れの行 {
        warifu_desk::切れの行 {
            鍵: "PLANKEYAAAAAABCDEFG".to_owned(),
            名前: 名前.map(str::to_owned),
            秒,
        }
    }

    #[test]
    fn 居なければ_なしと1行で言う() {
        assert_eq!(切れたままを並べる(&[]), vec!["切れている相手: なし"]);
    }

    #[test]
    fn 名前と鍵の頭と_切れてからの時間を並べる() {
        assert_eq!(
            切れたままを並べる(&[行(Some("相手の席（机）"), 610), 行(None, 40)]),
            vec![
                "切れている相手: 相手の席（机）（PLANKEYAAAAA…）（切れてから 10 分・割符が張り直しています）",
                "切れている相手: PLANKEYAAAAA…（切れてから 40 秒・割符が張り直しています）",
            ]
        );
    }

    #[test]
    fn 張り直しの返りに人数と名を出す() {
        assert!(張り直しの言い方(&[]).contains("居ません"));
        assert!(張り直しの言い方(&[行(Some("相手B"), 1)]).starts_with("1 人をいますぐ"));
    }
}
