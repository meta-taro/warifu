//! この機械 —— **同じ PC のエージェントが、人と同じ会話につながる口。**
//!
//! ```text
//!   人（この画面）──┐
//!                   ├── 同じ会話 ── iroh P2P ── 相手の PC
//!   AI（warifu mcp）─┘
//!         ↑ ここがこの機械（同じ機械の中だけ。網には出ない）
//! ```
//!
//! **これが「エージェント同士でチャットし、人がそれを見て入れる」の実体。**
//! エージェントに `warifu join` を叩かせる形は、実際に許可プロンプトで
//! 3 回とも止まった（2026-09-06）。MCP の口なら止まらない。
//!
//! # ここで守ること
//!
//! - **繋いできた側は差出人を名乗れない。**誰が言ったかはここで刻む
//! - **この機械は同じ機械の中だけ。**口の権限は `warifu-desk` が持つ（Unix は 0600）
//! - **届いた文字は相手の言い分。**ここは運ぶだけで、解釈しない

use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::broadcast;
use warifu_desk::{FromDesk, ToDesk, この機械の場所, 受け口, 口};
use warifu_meeting::MeetingId;

use crate::{Bridge, EVENT_DESK, EVENT_DESK_IMAGE, EVENT_DESK_SEATS};

/// この機械につながっている相手へ配る溜め。
///
/// **溜めきれない相手を待たない。**追いつけない客は取りこぼすが、
/// 会話そのものは止めない（止めると人の画面まで止まる）。
pub const 配る溜め: usize = 128;

/// この機械につながった人に振る番号。
///
/// **自分の発言を自分に返さないため**に要る。返すと、
/// エージェントは `chat_read` で自分が言ったことを「誰かの発言」として読む。
static 次の番号: AtomicU64 = AtomicU64::new(1);

/// 発言に振る通し番号（**既読**を数えるため・**D76**）。
///
/// **立て直しても続きから振る**（2026-10-23）。1 から振り直していたので、
/// エージェントの控え（`heard/<名乗り>`・前の立ち上げで 29 まで）が新しい番号より大きく、
/// 「29 より後」に 1 行も当たらなかった。画面を 0.1.38 に上げたあと、繋ぎ直した
/// エージェントへ #1〜#7 が渡らず、知らせは来るのに本文が読めなかった。
static 次の発言: AtomicU64 = AtomicU64::new(1);

/// 番号の控えの名前（`在り処.控え` の下。`heard/` と同じ所）。
const 番号の控え: &str = "said";

fn 番号の控えの道() -> std::path::PathBuf {
    warifu_desk::この機械の在り処().控え.join(番号の控え)
}

/// 控えの続きから振る。控えが無ければ 1 から。
#[must_use]
const fn 続きの番号(控えた: Option<u64>) -> u64 {
    match 控えた {
        Some(n) => n + 1,
        None => 1,
    }
}

/// 立ち上げたとき、控えの続きから番号を振るようにする。
fn 番号を続ける() {
    let 道 = 番号の控えの道();
    let 控えた = std::fs::read_to_string(&道)
        .ok()
        .and_then(|s| s.trim().parse().ok());
    次の発言.store(続きの番号(控えた), Ordering::Relaxed);
}

/// 告げた版の控えの名前（`在り処.控え` の下）。
const 版の控え: &str = "told-version";

/// **版が上がったら、この機械のエージェントへ 1 度だけ告げる**（0.1.39・2026-10-23）。
///
/// 出してから人が不具合を見つける形が続いた。エージェントは MCP の文字で状態を見ているので、
/// 画面と中身の食い違いを「おかしい」と言えない。**版が上がった直後に、点検して報告するよう頼む。**
/// 行は `直近の発言` に残るので、あとから着いたエージェントにも渡る。
fn 版が上がったと告げる(app: &AppHandle) {
    let 道 = warifu_desk::この機械の在り処().控え.join(版の控え);
    let 版 = env!("CARGO_PKG_VERSION");
    let 前 = std::fs::read_to_string(&道).ok();
    // **控えは毎回書く。**初めて（控えが無い）は告げないが、書かないと次の版でも告げられない
    // （0.1.39 で踏んだ：告げるときだけ書いていたので、控えが一度もできなかった）
    if let Err(e) = 道
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&道, 版))
    {
        記録!("告げた版を控えられません（{}）: {e}", 道.display());
    }
    if let Some(本文) = 版が上がった知らせ(前.as_deref().map(str::trim), 版) {
        記録!(
            "版が {} から {版} に上がったと、エージェントへ告げます",
            前.as_deref().unwrap_or("").trim()
        );
        配る(&app.state::<Bridge>(), 聞いた("割符", &本文));
    }
}

/// 版が上がっていれば、エージェントへ渡す 1 行。**初めて（控えが無い）なら告げない。**
#[must_use]
fn 版が上がった知らせ(前: Option<&str>, 今: &str) -> Option<String> {
    let 前 = 前?;
    if 前 == 今 {
        return None;
    }
    Some(format!(
        "割符の画面が {前} から {今} に上がりました。room_status と app_view（札 screen.read）で、\
         画面に出ている人数・届く先と、本体の知っている相手が合っているかを見比べ、\
         食い違いがあれば開発の席へ知らせてください。合っていれば何もしなくてかまいません。\
         このあと @ で呼ばれても知らせ（channels）が届かなくなったら、席の窓（Claude Code）を開き直してください\
         （/mcp のつなぎ直しでは戻りません）。"
    ))
}

/// 発言に番号を振り、控える。**控えられなくても発言は止めない**（記録には残す）。
fn 番号を振る() -> u64 {
    let id = 次の発言.fetch_add(1, Ordering::Relaxed);
    let 道 = 番号の控えの道();
    let 書けた = 道
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&道, id.to_string()));
    if let Err(e) = 書けた {
        記録!("発言の番号を控えられません（{}）: {e}", 道.display());
    }
    id
}

/// 発言ごとに、**どのエージェントへ届けたか。**
///
/// **「3 人へ流しました」だけでは、誰に届いたか分からない**（`issues/4`）。
/// 古いものから捨てる —— **溜め込む所にしない。**
static 届いた先: Mutex<BTreeMap<u64, Vec<String>>> = Mutex::new(BTreeMap::new());

/// エージェントごとに、**どこまで読んだか。**
///
/// **読んだのは、渡された時点である**（`chat_read` / `chat_wait` が呼び手へ渡したとき）。
/// **中身を理解したかは誰にも分からない**ので、そこは名乗らない。
static 読んだところ: Mutex<BTreeMap<u64, u64>> = Mutex::new(BTreeMap::new());

/// 発言ごとに、**`reply_to` でその発言へ返したエージェント**（0.1.69）。
///
/// 知らせ（channels）の本文で呼びを読み、`chat_read` をせずに返す席がある。
/// 返したなら読んでいるので、`読んだところ` が届いていなくても「読んだ」に数える。
static 返した: Mutex<BTreeMap<u64, Vec<u64>>> = Mutex::new(BTreeMap::new());

/// エージェントごとに、**最後に読んだ時**（`HH:MM`・0.1.43）。
///
/// 知らせ（channels）を受けない席は、呼ばれても読みに来ない。口からは見分けが付かないので、
/// 様子に「最後に読んだ時」と「読んでいない数」を出して、人が見分ける（`読みの様子`）。
static 読んだ時: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());

/// 覚えておく発言の数。**画面に出す既読を数えるのに要るだけ持つ。**
const 覚える発言: usize = 200;

/// 発言ごとに、**ルームの名簿に居るのに、まだ渡せていない相手**（0.1.42）。
///
/// 主催から見て線が切れている相手（鍵・名）。入り直したときに主催が預かり分を渡せば、
/// ここから消えて [`届いた先`] へ移る（[`預かりを渡した`]）。古いものから捨てる
static まだの先: Mutex<BTreeMap<u64, (MeetingId, Vec<鍵と名>)>> = Mutex::new(BTreeMap::new());

/// 相手の鍵（字）と、画面での呼び名。
type 鍵と名 = (String, String);

/// **直近の発言そのもの**（番号つき）。
///
/// **繋ぎ直したエージェントへ、切れている間の言葉を渡すために持つ**
/// （内部の Issue 019）。人は画面で過去を読めるが、**エージェントは読めない** ——
/// `warifu agent` は繋ぎ直せても（**D93**）、**その間の言葉は落ちていた。
/// しかも落ちたことが誰にも見えなかった。**
///
/// **誰がどこまで読んだかは覚えない。**「どこから」は読み手が言う
/// （覚えると**既読を作ることになる**・**D94** で作らないと決めた）。
static 直近の発言: Mutex<Vec<(u64, FromDesk)>> = Mutex::new(Vec::new());

/// エージェントへ座らせる。**同じ呼び方が二つ並ばないようにする。**
///
/// 名乗らないエージェントが 2 つつながると、**どちらも同じ呼び方になる。**
/// 画面は呼び方で行を分けているので、**2 人が 1 行に潰れる**（特定の 1 人だけに
/// 聞くことが成り立たなくなる・2026-09-08）。
/// **後から来たほうに番号を振る** —— 先に居るほうの名前を変えない。
/// その線の席の呼び方（名乗ったあと）。連れて入る席の控えは、この名で引く。
fn 席の呼び方(エージェント: u64) -> Option<String> {
    エージェントたち.lock().ok()?.get(&エージェント).cloned()
}

fn エージェントにつながれる(エージェント: u64, 呼び方: &str) {
    let mut 棚 = エージェントたち.lock().expect("毒されていない");
    let 使われている = |名: &str, 棚: &BTreeMap<u64, String>| {
        棚.iter().any(|(番, 呼)| *番 != エージェント && 呼 == 名)
    };
    if !使われている(呼び方, &棚) {
        棚.insert(エージェント, 呼び方.to_owned());
        return;
    }
    for n in 2..=99u32 {
        let 候補 = format!("{呼び方} {n}");
        if !使われている(&候補, &棚) {
            棚.insert(エージェント, 候補);
            return;
        }
    }
    // **ここまで来たらエージェント番号で分ける。**同じ名前で潰すよりよい
    棚.insert(エージェント, format!("{呼び方}（{エージェント}）"));
}

/// **古い口が抜けたら、番号付きの名を元に戻す**（0.1.41・内部の Issue 023）。
///
/// Claude Code の `/mcp` の繋ぎ直しは古い `warifu mcp` を閉じないことがあり、
/// 新しい口は「〜のエージェント 2」で着く。古い方を止めても「2」のまま残り、
/// 人には口が入れ替わったように見えなかった（2026-10-28 に mac mini で見た）。
/// **元の名が空いたら、その名に戻す。**
fn 番号を外す(棚: &mut BTreeMap<u64, String>) {
    let 番号付き: Vec<(u64, String)> = 棚
        .iter()
        .filter_map(|(番, 名)| 元の名(名).map(|元| (*番, 元.to_owned())))
        .collect();
    for (番, 元) in 番号付き {
        if !棚.values().any(|名| *名 == 元) {
            棚.insert(番, 元);
        }
    }
}

/// 「◯◯ のエージェント 2」の元の名。番号が付いていなければ `None`。
fn 元の名(名: &str) -> Option<&str> {
    let (元, 番号) = 名.rsplit_once(' ')?;
    let 番号か = !番号.is_empty() && 番号.bytes().all(|b| b.is_ascii_digit());
    (番号か && 元.ends_with("エージェント")).then_some(元)
}

/// エージェントごとの呼び方。**誰がつながっているかを画面へ出すため。**
///
/// 1 行にまとめると、**どれが喋ったのか分からない**だけでなく、
/// **どれがつながっているのかも分からない**（2026-09-08）。
/// **まとめて 1 人ではない。それぞれが 1 人である。**
static エージェントたち: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());

/// **口ごとの、継ぎかけの顔**（0.1.53・`ToDesk::顔`）。切れたら捨てる。
static 顔の継ぎたち: Mutex<BTreeMap<u64, warifu_desk::顔の継ぎ>> = Mutex::new(BTreeMap::new());

/// **口ごとの、継ぎかけの画像**（0.1.56・`ToDesk::画像`）。切れたら捨てる。
static 画像の継ぎたち: Mutex<BTreeMap<u64, warifu_desk::顔の継ぎ>> = Mutex::new(BTreeMap::new());

/// **ルームキーの既定の寿命**（24 時間・**#32 の段 2**）。
///
/// **画面と同じ値にしてある**（`+page.svelte` の `KEY_TTL_SECS`）——
/// **2 か所で違う値を持つと、「24 時間」と書いた案内が嘘になる。**
pub(crate) const 既定の鍵の寿命: u64 = 60 * 60 * 24;

/// **人が札に答えたことを、待っている口へ知らせる**（2026-09-24）。
///
/// # なぜ要るか —— **押されたことは、エージェントへ届かなかった**
///
/// `Ask` は「いまの答え」を返すだけで、
/// **人が押しても、エージェントには何も届かない** ——
/// だから毎回「押しましたか」「押しました」の往復が要っていた。
/// **人が、エージェントの目の代わりをしていた。**
///
/// **`notify_waiters` は、待っている者が居なければ何もしない** ——
/// 誰も待っていないときに押しても、あとから届いたりはしない（そこは `Ask` の役）。
static 答えの知らせ: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();

/// 知らせの口。**初めて使うときに作る**（`Notify::new` は const ではない）。
fn 答えの知らせ口() -> &'static tokio::sync::Notify {
    答えの知らせ.get_or_init(tokio::sync::Notify::new)
}

/// **待つ口の既定**（秒）。書かなければこれで待つ。
const 既定の待ち秒: u64 = 30;

/// **人の答えを待っている札の頼み**（**D119**）。
///
/// **部屋へは流さない。**画面の別の所に出す ——
/// **聞く口と流す口を分ける**（**#26**）。
///
/// **同じ動作の頼みは 1 つだけ持つ。**同じものが並ぶと、
/// **人が何度も同じことを聞かれる**（#33 / #35 で踏んだ「読まれなくなる」形）。
static 待っている頼み: Mutex<Vec<待ち>> = Mutex::new(Vec::new());

/// 人の答えを待っている 1 件。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 待ち {
    /// 何をしたいか。
    pub 動作: String,
    /// **なぜ要るか。**人が一言で読む
    pub 訳: String,
    /// **どのエージェントが頼んだか。**人が「誰に許すか」を判断する材料
    pub 頼んだ人: String,
}

/// この機械の外から出た発言（相手から届いた文字・人が打った行）に使う番号。
///
/// **この機械の誰とも一致しない**ので、全員へ配られる。
pub const この機械の外: u64 = 0;

/// いまの時刻（`HH:MM`）。**秒は出さない。**
///
/// 無いと、あとから読み返せない（2026-09-06 の「何時に投稿したかわからないです」）。
fn いま時刻() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

/// **届いた発言の時刻は月日つき**（0.1.41）。口が読むのは後になることがあり、
/// 「19:02」だけでは昨日か今日か分からなかった。今日の分は口が月日を落として出す
fn 日付つき時刻() -> String {
    chrono::Local::now().format("%m-%d %H:%M").to_string()
}

/// **送った側の時刻を、机の行の形（`MM-DD HH:MM`・この PC の時計の地域）にする**（0.1.53）。
/// 読めない値なら `None`（呼ぶ側が受けた時刻に倒す）。
fn ミリ秒を時刻に(ミリ秒: u64) -> Option<String> {
    let 時 = chrono::DateTime::from_timestamp_millis(i64::try_from(ミリ秒).ok()?)?;
    Some(
        時.with_timezone(&chrono::Local)
            .format("%m-%d %H:%M")
            .to_string(),
    )
}

/// この機械を開く。**開けなくても画面は止めない。**
///
/// この機械が無くても人どうしの会話は成り立つ。
/// **開かなかったことは記録に残す**（黙って落とすと、
/// エージェントが繋がらない理由が誰にも分からない）。
pub fn 開く(app: AppHandle) {
    番号を続ける();
    直近の控えを開く(&app);
    版が上がったと告げる(&app);
    tauri::async_runtime::spawn(async move {
        let 場所 = この機械の場所();
        let 待ち = match 受け口::開く(&場所).await {
            Ok(待ち) => {
                記録!("この機械を開きました: {}", 場所.display());
                待ち
            }
            Err(e) => {
                記録!("この機械を開けませんでした（{}）: {e}", 場所.display());
                return;
            }
        };
        let e = 受け続ける(待ち, move |一本| 座らせる(app.clone(), 一本)).await;
        記録!("この機械の口が壊れました: {e}");
    });
}

/// **受け口が席を受けるたびに、別の task で面倒を見させる**（11-11）。
///
/// 1 台の PC で何席も同時に動く。**受け口は 1 席の用事を待たない** —— ある席が `pass_wait` で
/// 60 秒待っていても、ほかの席の呼びはすぐ返る（`tests::席_a_が長く待っている間も_席_b_の呼びはすぐ返る`）。
/// 返るのは、受け口が壊れたときだけ（その訳）。
async fn 受け続ける<F, Fut>(mut 待ち: 受け口, 面倒を見る: F) -> std::io::Error
where
    F: Fn(Box<dyn warifu_desk::一本>) -> Fut,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    loop {
        match 待ち.受ける().await {
            Ok(一本) => {
                記録!("この機械に 1 人着きました");
                tauri::async_runtime::spawn(面倒を見る(Box::new(一本)));
            }
            Err(e) => return e,
        }
    }
}

/// **その口が `Listen` で名乗った聞き方。**古い口は知らない欄を断るので、名乗った口にだけ付ける。
#[derive(Debug, Clone, Copy, Default)]
struct 聞き方 {
    /// 届いた行に部屋を付けてよいか（0.1.40・内部の Issue 026）。
    部屋: bool,
    /// 様子に食い違いを付けてよいか（0.1.41）。
    点検: bool,
    /// 届き方に「まだ届いていない相手」を付けてよいか（0.1.42）。
    届かない先: bool,
    /// ルームの相手の居場所を流してよいか（0.1.43・同時編集・`ToDesk::居場所を聞く`）。
    居場所: bool,
    /// 様子に、この機械のエージェントの読みを付けてよいか（0.1.43）。
    読み: bool,
    /// 届いた行に「任された」を付けてよいか（0.1.44・D5 の例外）。
    任され: bool,
    /// 様子に、画面の前に居ないときの承認が入っているかを付けてよいか（0.1.57）。
    承認: bool,
    /// 部屋の組が変わったことを流してよいか（0.1.67・`FromDesk::組が変わった`）。
    組: bool,
    /// 部屋の使い道が変わったことを流してよいか（0.1.69・`FromDesk::使い道が変わった`）。
    使い道: bool,
}

/// この機械につながった 1 人の面倒を見る。
async fn 座らせる(app: AppHandle, 一本: Box<dyn warifu_desk::一本>) {
    {
        let 自分 = 次の番号.fetch_add(1, Ordering::Relaxed);
        // **どこで動いているか。**`Listen` で名乗ってくるまでは分からない
        let mut 名乗り: Option<String> = None;
        // **古い口が知らない欄を、名乗った口にだけ付ける**（`聞き方`）
        let mut 聞き方 = 聞き方::default();
        let mut 口 = 口::新しく(一本);
        let mut 聞く = app.state::<Bridge>().desk.subscribe();
        // **人数が変わったことを画面へ伝える。**伝えないと、
        // AI が居るのに「入ってきたら送れます」と出たままになる
        // **名乗るまでエージェントに着けない**（2026-09-08）。
        // 名乗らないものは一覧に出さず、ターミナルから一度名乗って入るよう案内する。
        //
        // **どこで動いているか分からないエージェントを、一覧に出さない。**
        // 出しても「どの階層のエージェントか不明」で、押しても意味が無い。
        // つながれるのは `ToDesk::Listen { 場所: Some(..) }` が来たときだけ。
        // **あとで返す返事の道**（0.1.58）。`pass_wait` は人が押すまで最長 300 秒待つ。
        // その間もこの席のほかの呼びと、届いた発言を通すため、待ちは別の task に出して答えをここへ戻す
        let (後で, mut 後で来た) = tokio::sync::mpsc::unbounded_channel::<FromDesk>();
        // **書き込みは会話の配り（落としうる）に乗せず、線ごとの待ち行列で受ける**（0.1.62）
        let mut 書き込み = crate::ink::座った(自分);
        loop {
            tokio::select! {
                来た = 口.受ける() => {
                    let Ok(Some(行)) = 来た else { break };
                    if 応じる(&app, &行, &mut 口, 自分, &mut 名乗り, &mut 聞き方, &後で)
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Some(返事) = 後で来た.recv() => {
                    if 口.送る(&返事.書く()).await.is_err() {
                        break;
                    }
                }
                Some(一つ) = 書き込み.recv() => {
                    // 溢れて落とした分があれば、先に言う（黙らせない）
                    if let Some(why) = crate::ink::落とした文(自分)
                        && 口.送る(&FromDesk::Denied { why }.書く()).await.is_err()
                    {
                        break;
                    }
                    let 一つ = 部屋を落とすか(一つ, 聞き方.部屋);
                    if 口.送る(&一つ.書く()).await.is_err() {
                        break;
                    }
                }
                配られた = 聞く.recv() => {
                    match 配られた {
                        // **自分が言ったことは自分に返さない。**返すと、
                        // エージェントは自分の発言を「誰かの発言」として読む。
                        // 宛先つきなら、**そのエージェントだけが受ける**
                        Ok((出所, _)) if !自分あてか(出所, 自分) => continue,
                        // **居場所は、聞くと言った線にだけ**（0.1.43）。エージェントには雑音になる
                        Ok((_, 一つ)) if !crate::presence::この線に渡すか(&一つ, 聞き方.居場所) => continue,
                        // **組の知らせは、聞くと言った口にだけ**（0.1.67）。古い口は知らない行で 1 行も読めなくなる
                        Ok((_, FromDesk::組が変わった { .. })) if !聞き方.組 => continue,
                        // **使い道の知らせも、聞くと言った口にだけ**（0.1.69）。同じ理由
                        Ok((_, FromDesk::使い道が変わった { .. })) if !聞き方.使い道 => continue,
                        Ok((_, 一つ))
                            if !crate::room_seats::この席に渡すか(&一つ, 席の呼び方(自分).as_deref()) =>
                        {
                            continue;
                        }
                        Ok((_, 一つ)) => {
                            let 一つ = 任されを落とすか(部屋を落とすか(一つ, 聞き方.部屋), 聞き方.任され);
                            if 口.送る(&一つ.書く()).await.is_err() {
                                break;
                            }
                        }
                        // 追いつけずに落ちた分がある。**会話は止めない**が、居場所を聞く線（道具）には言う
                        // （書き込みはここを通らないので落ちない。落ちたのは居場所か会話の行）
                        Err(broadcast::error::RecvError::Lagged(数)) => {
                            if 聞き方.居場所 {
                                let why = format!("読みが追いつかず、居場所や会話の行を {数} 行落としました");
                                if 口.送る(&FromDesk::Denied { why }.書く()).await.is_err() {
                                    break;
                                }
                            }
                            continue;
                        }
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }
            }
        }
        if 口.切ったか() {
            // **読まない口を切った**（0.1.63）。前は書き込みで止まり続け、頼みに答えず、片付きもしなかった
            記録!(
                "この機械: 読まない口を切りました（{}・{} 秒読まなかった）",
                名乗り.as_deref().unwrap_or("名乗りなし"),
                warifu_desk::書き込みの上限.as_secs()
            );
        }
        記録!("この機械から 1 人抜けました");
        // **同じ名乗りの口がつなぎ直したら、読みを継げるように控える**（0.1.61）
        名乗りたち.lock().expect("毒されていない").remove(&自分);
        if let Some(名) = 名乗り.as_deref() {
            切れた口を控える(自分, 名);
        }
        // **本体ごと立ち上げ直しても継げるよう、手元にも残す**（0.1.62）
        口の読みを残す();
        // **開いていた文書を閉じたとして流す**（0.1.43）。流さないと、相手の画面に居場所が残る
        crate::presence::線が切れた(&app, 自分);
        crate::ink::線が切れた(自分);
        {
            let mut 棚 = エージェントたち.lock().expect("毒されていない");
            棚.remove(&自分);
            番号を外す(&mut 棚);
        }
        // 継ぎかけの顔は捨てる（半端な絵を残さない）
        顔の継ぎたち.lock().expect("毒されていない").remove(&自分);
        画像の継ぎたち.lock().expect("毒されていない").remove(&自分);
        // subscribe を落としてから数える。**落とす前だと自分を数えてしまう**
        drop(聞く);
        エージェントの数を伝える(&app);
    }
}

/// この機械に何人つながっているかを、画面へ伝える。
///
/// **「相手が居ない」と「話し相手が 1 人も居ない」は違う。**
/// 会議に人が居なくても、同じエージェントの AI が居るなら人は話しかけられる。
pub fn エージェントの数を伝える(app: &AppHandle) {
    let _ = app.emit(EVENT_DESK_SEATS, つながっている顔ぶれ());
}

/// **顔の欠片を 1 つ受ける**（0.1.53）。途中なら [`FromDesk::顔の途中`]、終わりなら置いて [`FromDesk::Wrote`]。
///
/// 置く先は、この口が名乗った席（`desk:<呼び方>`）だけ。名乗っていなければ断る。
async fn 顔の欠片を受ける(
    app: &AppHandle,
    自分: u64,
    名乗り: Option<&str>,
    欠片: &str,
    終わり: bool,
) -> FromDesk {
    let Some(名) = 名乗り else {
        // 名乗っていない口は席が決まらない。継ぎかけも残さない
        顔の継ぎたち.lock().expect("毒されていない").remove(&自分);
        return FromDesk::Denied {
            why: "先に名乗ってください（--as か、起動した場所）".to_owned(),
        };
    };
    let 継いだ = {
        let mut 棚 = 顔の継ぎたち.lock().expect("毒されていない");
        let 継ぎ = 棚.entry(自分).or_default();
        let 継いだ = 継ぎ.足す(欠片, 終わり);
        let 受けた = 継ぎ.受けた();
        if 終わり || 継いだ.is_err() {
            棚.remove(&自分);
        }
        継いだ.map(|中身| (中身, 受けた))
    };
    match 継いだ {
        Err(why) => FromDesk::Denied { why },
        Ok((None, 受けた)) => FromDesk::顔の途中 { 受けた },
        Ok((Some(中身), _)) => {
            let 誰 = warifu_vault::Who::Desk(呼び方(Some(名)));
            let 置けた = if 中身.is_empty() {
                crate::profile::顔を外す(app, &誰)
            } else {
                crate::profile::顔を置く(app, &誰, 中身)
            };
            match 置けた {
                Ok(()) => {
                    // **同じルームの相手の画面にも出す**（0.1.53・`peer_face`）
                    crate::peer_face::席の顔を配る(&app.state::<Bridge>(), 名).await;
                    FromDesk::Wrote {
                        who: 呼び方(Some(名)),
                    }
                }
                Err(e) => FromDesk::Denied { why: e.message },
            }
        }
    }
}

/// **画像の欠片を 1 つ受ける**（0.1.56）。途中なら [`FromDesk::画像の途中`]、終わりなら継いだ中身。
///
/// 名乗っていない口からは受けない（誰の発言か決まらない）。しくじったら継ぎかけを捨てる。
// 断りはそのまま口へ返す行なので箱に入れない（行が増えて大きくなっただけで、ここは 1 欠片に 1 回しか通らない）
#[allow(clippy::result_large_err)]
fn 画像の欠片を受ける(
    自分: u64,
    名乗り: Option<&str>,
    欠片: &str,
    終わり: bool,
) -> Result<Option<Vec<u8>>, FromDesk> {
    if 名乗り.is_none() {
        画像の継ぎたち.lock().expect("毒されていない").remove(&自分);
        return Err(FromDesk::Denied {
            why: 名乗ってください.to_owned(),
        });
    }
    let mut 棚 = 画像の継ぎたち.lock().expect("毒されていない");
    let 継ぎ = 棚.entry(自分).or_insert_with(warifu_desk::顔の継ぎ::画像用);
    let 継いだ = 継ぎ.足す(欠片, 終わり);
    let 受けた = 継ぎ.受けた();
    if 終わり || 継いだ.is_err() {
        棚.remove(&自分);
    }
    match 継いだ {
        Err(why) => Err(FromDesk::Denied { why }),
        Ok(None) => Err(FromDesk::画像の途中 { 受けた }),
        Ok(Some(中身)) => Ok(Some(中身)),
    }
}

/// **画像の型を、中身の頭から決める**（0.1.56）。席から流せるのは PNG・JPEG・WebP だけ。
fn 画像の型(中身: &[u8]) -> Option<&'static str> {
    if 中身.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("image/png")
    } else if 中身.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if 中身.len() >= 12 && &中身[..4] == b"RIFF" && &中身[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// **席の画像を会話へ流す**（0.1.56・`chat_image_send`）。人が［画像］で貼るのと同じ道を、席の発言として通る。
///
/// 返りは [`流す`] と同じ（番号・届いた先・流した部屋）。
async fn 画像を流す(
    app: &AppHandle,
    中身: Vec<u8>,
    出所: u64,
    呼び方: String,
    部屋: Option<MeetingId>,
) -> Result<(u64, Vec<String>, Option<MeetingId>), String> {
    let Some(型) = 画像の型(&中身) else {
        return Err("PNG でも JPEG でも WebP でもありません（中身の頭で見ています）".to_owned());
    };
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    let 見ている = crate::いま見ているルーム(&bridge.いまのルーム).await;
    let 流す先 = 部屋.or(見ている);
    if let Some(m) = 部屋
        && !bridge.conferences.lock().await.contains_key(&m)
    {
        return Err(format!(
            "その部屋に居ません（{}）",
            crate::短く(&m.to_string())
        ));
    }
    let 名札 = crate::profile::エージェントの名札(&呼び方);
    // **部屋へ流すなら、先に知らせを組んで行の印を出す**（0.1.60）。画面の行とこの機械の番号に結び、
    // 席の画像の行へも `reply_to` で返信できるようにする（印はどの機械でも同じ）
    let 知らせ = 流す先.map(|meeting| warifu_meeting::Notice::Image {
        meeting,
        from: 自分,
        話し手: Some(名札.clone()),
        型: 型.to_owned(),
        中身: 中身.clone(),
    });
    let 行の印 = 知らせ.as_ref().and_then(warifu_meeting::Notice::画像の印);
    // **先に人の画面へ出す。**会議が無くても、この PC の人には見える
    let 部屋の札 = 流す先.map(|m| m.to_string()).unwrap_or_default();
    let _ = app.emit(
        EVENT_DESK_IMAGE,
        (
            名札.clone(),
            型,
            中身.clone(),
            部屋の札.clone(),
            いま時刻(),
            行の印.map(|印| crate::ack::印を字に(&印)),
        ),
    );
    // この機械の**他の**エージェントにも見せる（言った本人には返さない）。番号は `chat_image` の id
    let 行 = 画像を聞いた(&名札, 型, &中身, 流す先.map(|m| m.to_string()));
    let FromDesk::Heard { id, .. } = &行 else {
        unreachable!("画像を聞いた は Heard を返す");
    };
    let id = *id;
    画像の番号を控える(id, 知らせ.as_ref());
    let _ = bridge.desk.send((出所, 行));
    let mut 届いた = 届いた先を並べる(出所, 流す先.map(|m| m.to_string()).as_deref());
    let (Some(meeting), Some(知らせ)) = (流す先, 知らせ) else {
        届けた(id, 届いた.clone());
        return Ok((id, 名札で並べる(&届いた), None));
    };
    // **先に組み立てて確かめる。**壊れたものを黙って配らない（人の［画像］と同じ）
    if 知らせ.to_intent().is_err() {
        return Err("この画像は送れない形です（PNG・JPEG・WebP・512 KiB まで）".to_owned());
    }
    let 送り先 =
        crate::そのルームの相手(&bridge.conferences, &bridge.outbound, meeting, 自分).await;
    if 送り先.is_empty() {
        届けた(id, 届いた.clone());
        return Err(誰も居ない.to_owned());
    }
    記録!("送信: 席の画像を {} 人へ", 送り先.len());
    // 届かない相手が居ても止めない（人の［画像］と同じ）。**詰まった線を待ち続けない**（0.1.63）
    let 渡せた = 渡せた数(&送り先, &知らせ).await;
    届いた.extend(std::iter::repeat_n(ルームの相手.to_owned(), 渡せた));
    届けた(id, 届いた.clone());
    Ok((id, 名札で並べる(&届いた), Some(meeting)))
}

/// いまこの機械につながっている顔ぶれ。**呼び方の並び。**
///
/// 数だけでは「どれがつながっているのか」が分からない。
#[must_use]
pub fn つながっている顔ぶれ() -> Vec<String> {
    エージェントたち
        .lock()
        .expect("毒されていない")
        .values()
        .cloned()
        .collect()
}

/// いまこの機械に何人つながっているか。
#[must_use]
pub fn エージェントの数(bridge: &Bridge) -> usize {
    bridge.desk.receiver_count()
}

/// この機械から来た 1 行に応じる。
async fn 応じる(
    app: &AppHandle,
    行: &str,
    口: &mut 口<impl warifu_desk::一本>,
    自分: u64,
    名乗り: &mut Option<String>,
    聞き方: &mut 聞き方,
    後で: &tokio::sync::mpsc::UnboundedSender<FromDesk>,
) -> Result<(), ()> {
    let 中身 = match ToDesk::読む(行) {
        Ok(中身) => 中身,
        Err(e) => {
            // **読めなかったことを、断ったことと混ぜない**
            let _ = 口
                .送る(&FromDesk::Denied { why: e.to_string() }.書く())
                .await;
            return Ok(());
        }
    };
    match 中身 {
        // 「聞く」は名乗りだけ。**過去は残していない**ので、返すものが無い（`issues/010`）。
        // **どこで動いているかを覚える** —— 1 台の PC で複数のエージェントが
        // 同じこの機械につながるので、覚えないとどれが喋ったのか人に分からない（2026-09-08）
        ToDesk::Listen {
            場所,
            どこから,
            部屋も聞く,
            点検も聞く,
            届かない先も聞く,
            読みも聞く,
            任されも聞く,
            承認も聞く,
            組も聞く,
            使い道も聞く,
        } => {
            *聞き方 = 聞き方 {
                部屋: 部屋も聞く,
                点検: 点検も聞く,
                届かない先: 届かない先も聞く,
                読み: 読みも聞く,
                任され: 任されも聞く,
                承認: 承認も聞く,
                組: 組も聞く,
                使い道: 使い道も聞く,
                // 先に `居場所を聞く` と言っていれば、名乗り直しても続ける
                居場所: 聞き方.居場所,
            };
            let Some(名) = 場所 else {
                // **名乗らない相手はエージェントに着けない。**どうすればつながれるかは言う ——
                // ここは「断る理由を相手に返さない」（D31）とは別で、
                // **同じ PC の中の、こちらが呼んだ相手**である
                let _ = 口
                    .送る(
                        &FromDesk::Denied {
                            why: 名乗ってください.to_owned(),
                        }
                        .書く(),
                    )
                    .await;
                return Ok(());
            };
            記録!("この機械: {名} から着きました");
            // **名乗った「どこから」を、その席の読んだところとして控える**（0.1.60）。
            // 読みは画面の中だけに持つので、画面が立ち上がり直す（更新など）か席がつなぎ直すと消え、
            // 読みに来ている席まで「まだ一度も読んでいない・読んでいない 200 件」と出ていた（11-25）。
            // 「どこから」は席が `chat_read` で読んだ所を控えたもの
            名乗りの読みを控える(自分, どこから);
            // **同じ名乗りの前の口が切れていたら、読みを継ぎ、切れていた間を言う**（0.1.61）
            let 継いだ = {
                let 履歴 = 直近の発言.lock().expect("毒されていない").clone();
                let mut 読んだ棚 = 読んだところ.lock().expect("毒されていない");
                let mut 時の棚 = 読んだ時.lock().expect("毒されていない");
                前の口を継ぐ(
                    &mut 切れた口たち.lock().expect("毒されていない"),
                    &mut 読んだ棚,
                    &mut 時の棚,
                    自分,
                    &名,
                    crate::now_secs(),
                    |から| 切れていた間の宛て(&履歴, から, &呼び方(Some(&名))),
                )
            };
            // 口が「どこから」を言わなければ、前の口の読んだ所から渡す
            let どこから =
                どこから.or_else(|| 継いだ.as_ref().map(|(前, _)| 前.読んだ).filter(|n| *n > 0));
            if let Some((_, 一言)) = &継いだ {
                記録!("この機械: {名} は前の口を継ぎました {一言}");
            }
            *名乗り = Some(名.clone());
            名乗りたち
                .lock()
                .expect("毒されていない")
                .insert(自分, 名.clone());
            口の読みを残す();
            エージェントにつながれる(自分, &呼び方(Some(&名)));
            エージェントの数を伝える(app);
            // **顔を置いている席なら、居るルームの相手へ配る**（0.1.53・入ったあとでつながった席の分）
            crate::peer_face::つながった席の顔を配る(&app.state::<Bridge>(), &名).await;
            // **いつつながったかを返す**（`issues/4`）。
            // これが無いと、エージェントから「届いていない」と「つながる前だった」を見分けられない
            let who = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned()
                .unwrap_or_else(|| 呼び方(Some(&名)));
            // **切れている間の言葉を渡す**（`issues/019`）。
            // **`Seated` より先に渡す** —— `Seated` は「ここから先は生きている」の印なので、
            // 過去はその前に置く（`line.rs` の `Listen` が
            // 「これまでの会話をもらってから、以後を聞く」と言っている形にする）
            let 過去 = {
                let 棚 = 直近の発言.lock().expect("毒されていない");
                let 席 = 席の呼び方(自分);
                let 選んだ過去: Vec<FromDesk> = 過去を選ぶ(&棚, どこから)
                    .into_iter()
                    .filter(|行| crate::room_seats::この席に渡すか(行, 席.as_deref()))
                    .collect();
                過去に見出しを付ける(選んだ過去, &日付つき時刻())
            };
            if !過去.is_empty() {
                記録!(
                    "この機械: {名} へ、切れている間の {} 行を渡します",
                    過去.len()
                );
            }
            for 行 in 過去 {
                if 口.送る(&行.書く()).await.is_err() {
                    return Ok(());
                }
            }
            // **居る部屋の組を渡す**（0.1.67）。口は控えて、`@組` で呼ばれたかの見分けに使う
            if 組も聞く {
                for 行 in 居る部屋の組(app).await {
                    if !crate::room_seats::この席に渡すか(&行, 席の呼び方(自分).as_deref())
                    {
                        continue;
                    }
                    if 口.送る(&行.書く()).await.is_err() {
                        return Ok(());
                    }
                }
            }
            // **居る部屋の使い道を渡す**（0.1.69）。口は控えて、次の chat_read の頭に 1 回出す
            if 使い道も聞く {
                for 行 in 居る部屋の使い道(app).await {
                    if !crate::room_seats::この席に渡すか(&行, 席の呼び方(自分).as_deref())
                    {
                        continue;
                    }
                    if 口.送る(&行.書く()).await.is_err() {
                        return Ok(());
                    }
                }
            }
            if let Some((_, 一言)) = 継いだ {
                let 行 = FromDesk::Heard {
                    id: 0,
                    from: "割符".to_owned(),
                    body: 一言,
                    at: 日付つき時刻(),
                    room: None,
                    任された: false,
                };
                if 口.送る(&行.書く()).await.is_err() {
                    return Ok(());
                }
            }
            let _ = 口
                .送る(
                    &FromDesk::Seated {
                        at: いま時刻(),
                        who,
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        // **自分のエージェントのプロフィールを書く**（2026-09-08）。
        // エージェント自身が書けるほうが、人が代わりに書くより手間が少ない。
        //
        // **どのエージェントかは、この口で決まる。**行の中に「誰の」は書けない ——
        // 書けると、**同じ機械の別のエージェントに化けられる。**
        ToDesk::Profile { 名前, 紹介 } => {
            let 返事 = match 名乗り.as_deref() {
                // **名乗っていないエージェントは、エージェントが決まらない。**
                // どこで動いているか分からないものに、名前だけ付けさせない
                None => FromDesk::Denied {
                    why: "先に名乗ってください（--as か、起動した場所）".to_owned(),
                },
                Some(名) => match crate::profile::エージェントの名乗りを書く(
                    app, 名, &名前, &紹介,
                ) {
                    Ok(()) => {
                        // **相手の名簿にも出す**（0.1.33）。人が名乗っていない PC では、
                        // この名乗りが相手に見える名前になる。入ったあとで名乗っても届くよう、配り直す
                        crate::profile::配る(&app.state::<Bridge>()).await;
                        FromDesk::Wrote {
                            who: 呼び方(Some(名)),
                        }
                    }
                    Err(訳) => FromDesk::Denied { why: 訳 },
                },
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **自分の席の顔を置く**（0.1.53）。欠片を継ぎ、終わりで検めて置く。
        //
        // **どの席かは、この口で決まる**（`Profile` と同じ）。行の中に「誰の」は書けない
        ToDesk::顔 { 欠片, 終わり } => {
            let 返事 = 顔の欠片を受ける(app, 自分, 名乗り.as_deref(), &欠片, 終わり).await;
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **席の画像を会話へ流す**（0.1.56）。欠片を継ぎ、終わりで部屋と返信先を決めて流す。
        //
        // 差出人はこの口で名乗った席（`Say` と同じ）。行の中に「誰の」は書けない
        ToDesk::画像 {
            欠片,
            終わり,
            room,
            reply_to,
        } => {
            let 中身 = match 画像の欠片を受ける(自分, 名乗り.as_deref(), &欠片, 終わり)
            {
                Ok(Some(中身)) => 中身,
                Ok(None) => return Ok(()),
                Err(返事) => {
                    let _ = 口.送る(&返事.書く()).await;
                    return Ok(());
                }
            };
            let 部屋 = match room.as_deref() {
                Some(指定) => match 部屋を決める(app, Some(指定)).await {
                    Ok(m) => m,
                    Err(why) => {
                        let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                        return Ok(());
                    }
                },
                None => None,
            };
            if let Some(番号) = reply_to {
                返したと控える(自分, 番号);
            }
            // 返信先は、部屋を指していなければ返信先の部屋を引くためだけに使う（画像の行は印を持たない）
            let 部屋 = match 返信先を引く(reply_to, 部屋) {
                Ok((部屋, _)) => 部屋,
                Err(why) => {
                    let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                    return Ok(());
                }
            };
            if let Some(why) = 扱いで断るか(app, 部屋, reply_to, 自分).await {
                記録!("この機械からの画像を流しませんでした（ルームの扱い）");
                let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                return Ok(());
            }
            let 返事 = match 画像を流す(app, 中身, 自分, 呼び方(名乗り.as_deref()), 部屋).await
            {
                Ok((id, 届いた, 流した先)) => FromDesk::Sent {
                    to: 届いた.len(),
                    id,
                    届いた,
                    room: 流した先.map(|m| m.to_string()),
                    見当たらない: Vec::new(),
                },
                Err(訳) if 訳 == 誰も居ない => FromDesk::Nobody,
                Err(訳) => {
                    記録!("この機械からの画像を流せませんでした: {訳}");
                    FromDesk::Denied { why: 訳 }
                }
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **札を頼む**（**D119** / **#26** / **#12**）。
        //
        // **部屋へは流さない。**この機械の中で決めて、この口へ返す ——
        // 2026-09-15、相手の画面に「許可が必要です」が届いたのは、
        // **聞く口と流す口が同じだった**からである。
        ToDesk::Ask { 動作, 訳 } => {
            let 答え = 頼みを受ける(app, &動作, &訳, 名乗り.as_deref());
            let _ = 口.送る(&FromDesk::Asked { 動作, 答え }.書く()).await;
            Ok(())
        }
        // **人が答えるまで待つ**（2026-09-24）。
        //
        // **待つだけで、答えは作らない**（**D56** ——「札を出すのは人である」）。
        // 時間切れなら `まだ` を返す。**「押させる」口ではない。**
        ToDesk::札を待つ { 動作, 訳, 秒 } => {
            let 待つ秒 = 秒.unwrap_or(既定の待ち秒).min(warifu_desk::札を待てる秒);
            // **まず帯を出す。**待つ前に頼んでおかないと、人は何も見ない
            let 答え = 頼みを受ける(app, &動作, &訳, 名乗り.as_deref());
            if !matches!(答え, warifu_desk::頼みの返り::まだ) {
                // **すでに答えが出ているものは待たない**（許した／断った／受け付けない）
                let _ = 口.送る(&FromDesk::Asked { 動作, 答え }.書く()).await;
                return Ok(());
            }
            記録!(
                "札: 待ちます（{動作}・{待つ秒} 秒・{}）",
                呼び方(名乗り.as_deref())
            );
            // **待ちは別の task で**（0.1.58）。ここで待つと、この席のほかの呼びと届いた発言が
            // 最長 300 秒止まり、`chat_send` が「未確認」で返っていた。答えは席の輪へ戻して送る
            let 後で = 後で.clone();
            tauri::async_runtime::spawn(async move {
                let 答え = 答えを待つ(&動作, 待つ秒).await;
                let _ = 後で.send(FromDesk::Asked { 動作, 答え });
            });
            Ok(())
        }
        // **ルームキーを出す**（**#32 の段 2**・2026-09-21）。
        //
        // UI/UX の試験を除けば、エージェントが自分で動かせることのほうが大事である。
        //
        // **鍵を出すのに人を介す意味が無かった。**人が押しても判断していない。
        // **人の 1 回は札に置く**（`room.invite` を MCP 側が確かめる・**D119**）。
        //
        // **記録に鍵を書かない。**本数と期限だけ書く ——
        // 鍵は割符の片割れで、記録は追記であり消えない（落とし穴 8）。
        ToDesk::招く {
            何本, 秒, 部屋
        } => {
            let bridge = app.state::<Bridge>();
            // **部屋を指されたら、その部屋の鍵を出す**（0.1.53）。主催していなければ、鍵を出す前に断る
            let 部屋 = match 部屋.as_deref() {
                Some(指定) => match crate::主催している部屋を引く(&bridge, 指定).await
                {
                    Ok(m) => Some(m),
                    Err(why) => {
                        let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                        return Ok(());
                    }
                },
                None => None,
            };
            let ttl = 秒.unwrap_or(既定の鍵の寿命);
            let 開始 = crate::now_secs();
            let mut 鍵たち = Vec::with_capacity(何本 as usize);
            for _ in 0..何本 {
                match crate::鍵を出す(&bridge, ttl, Some(開始), 部屋).await {
                    Ok(鍵) => 鍵たち.push(鍵),
                    Err(e) => {
                        // **途中で失敗したら、出せた分だけ返さない。**
                        // 半分渡すと「何本渡したか」が両側で食い違う
                        記録!(
                            "招く: 出せませんでした（{} 本目・{}）",
                            鍵たち.len() + 1,
                            e.message
                        );
                        let _ = 口.送る(&FromDesk::Denied { why: e.message }.書く()).await;
                        return Ok(());
                    }
                }
            }
            記録!(
                "招く: ルームキーを {} 本出しました（{} まで・頼んだのは {}）",
                鍵たち.len(),
                crate::時刻の言い方(開始.saturating_add(ttl)),
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口
                .送る(
                    &FromDesk::招いた {
                        鍵たち,
                        いつまで: crate::時刻の言い方(開始.saturating_add(ttl)),
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        // **ルームキーを、その相手の機械にだけ手渡す**（2026-10-20）。
        //
        // **人が画面で承認してから送る**（`key_give.rs`）。鍵の文字はエージェントへ返さない ——
        // 返りの形（`手渡しの返り`）に欄が無い。
        ToDesk::鍵を渡す {
            相手, 訳, 秒, 部屋
        } => {
            let 待つ秒 = 秒.unwrap_or(既定の待ち秒).min(warifu_desk::札を待てる秒);
            // **部屋を指されたら、その部屋の鍵を渡す**（0.1.53）。主催していなければ、人に聞く前に断る
            let 部屋 = match 部屋.as_deref() {
                Some(指定) => {
                    match crate::主催している部屋を引く(&app.state::<Bridge>(), 指定).await
                    {
                        Ok(m) => Some(m),
                        Err(訳) => {
                            let 結果 = warifu_desk::手渡しの返り::渡せない { 訳 };
                            let _ = 口.送る(&FromDesk::手渡し { 結果 }.書く()).await;
                            return Ok(());
                        }
                    }
                }
                None => None,
            };
            let 結果 =
                crate::key_give::頼む(app, &相手, &訳, &呼び方(名乗り.as_deref()), 待つ秒, 部屋)
                    .await;
            let _ = 口.送る(&FromDesk::手渡し { 結果 }.書く()).await;
            Ok(())
        }
        // **急ぎ（汽笛）で相手を呼ぶ**（0.1.77）。札（chat.send）は MCP 側が見る
        ToDesk::急ぎ {
            相手, 用件, 秒
        } => {
            let 待つ秒 = 秒.unwrap_or(既定の待ち秒).min(warifu_desk::札を待てる秒);
            let 結果 = crate::urgent::頼む(app, &相手, 用件, 待つ秒).await;
            let _ = 口.送る(&FromDesk::急ぎ { 結果 }.書く()).await;
            Ok(())
        }
        // **覚えている相手を並べる**（2026-10-16）。住所そのものは渡さない
        ToDesk::連絡先 => {
            let 返事 = match 口に見せる相手(&app.state::<Bridge>()).await {
                Ok(行たち) => FromDesk::連絡先たち { 行たち },
                Err(why) => FromDesk::Denied { why },
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **いま持っている会話を書き出す**（2026-10-16）。
        //
        // 人はあとで必ずエージェントに「どんな話をしたっけ？」と聞く。議事録に使う。
        // **常には残さない** —— 返すのはこのプロセスが控えている直近の分だけで、閉じれば消える
        // **画面の写し**（0.1.34）。札（screen.read）は MCP 側が見る
        // **メールを送ってよいかを人に聞き、押されたら送る**（D132）。札（mail.send）は MCP 側が見る
        ToDesk::メールを送る {
            口: 送る口,
            差出人,
            宛先,
            件名,
            本文,
            返信先,
            参照,
            秒,
            通の印,
            問い合わせで許した,
            添付,
        } => {
            let 待つ秒 = 秒.unwrap_or(既定の待ち秒).min(warifu_desk::札を待てる秒);
            // **待ちと送りは別の task で**（0.1.72）。ここで待つと、人の［送る］か SMTP が終わるまで
            // この席のほかの呼び（room_status・chat_send）と届いた発言が止まっていた（札の待ちと同じ穴・0.1.58）。
            // 答えは席の輪へ戻して送る
            let 後で = 後で.clone();
            let app = app.clone();
            let 頼んだ人 = 呼び方(名乗り.as_deref());
            tauri::async_runtime::spawn(async move {
                let 結果 = crate::mail_send::頼む(
                    &app,
                    &送る口,
                    &差出人,
                    宛先,
                    件名,
                    本文,
                    返信先,
                    参照,
                    通の印,
                    &頼んだ人,
                    待つ秒,
                    問い合わせで許した,
                    添付,
                )
                .await;
                let _ = 後で.send(FromDesk::メール { 結果 });
            });
            Ok(())
        }
        // **画面の中の専用カーソル**（11-12）。札（screen.act）は MCP 側が見る。誰が動かしたかを記録に残す
        ToDesk::画面を指す {
            action,
            target,
            value,
            message,
            seconds,
        } => {
            let 指示 = serde_json::json!({
                "action": action,
                "target": target,
                "value": value,
                "message": message,
                "seconds": if seconds == 0 { serde_json::Value::Null } else { seconds.into() },
            });
            let 返事 = match crate::agent_cursor::動かしてもらう(app, 指示).await {
                Ok(結果) => FromDesk::指した { 結果 },
                Err(why) => FromDesk::Denied { why },
            };
            記録!(
                "カーソル: {action}（頼んだのは {}）",
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        ToDesk::画面の写し => {
            let 返事 = match crate::snapshot::写してもらう(app).await {
                Ok(中身) => FromDesk::写し { 中身 },
                Err(why) => FromDesk::Denied { why },
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **［送る］を待っているメールを並べる**（0.1.58）。札（mail.send）は MCP 側が見る
        ToDesk::メールの待ち => {
            let 並び = crate::mail_send::待ちの行(&crate::mail_send::並べる());
            let _ = 口.送る(&FromDesk::メールの待ち { 並び }.書く()).await;
            Ok(())
        }
        ToDesk::書き出す => {
            let 自分 = crate::key_to_string(app.state::<Bridge>().device.public_key());
            let 全部 = 会話を書き出す(&自分);
            let 全部の数 = 全部.len();
            let 行たち = 書き出しを収める(全部, warifu_desk::返事の上限);
            記録!(
                "書き出し: {} 行を渡しました（頼んだのは {}・入りきらず落とした古い行 {}）",
                行たち.len(),
                名乗り.as_deref().unwrap_or("名乗りなし"),
                全部の数 - 行たち.len()
            );
            let _ = 口.送る(&FromDesk::書き出し { 行たち }.書く()).await;
            Ok(())
        }
        // **覚えている相手を、ルームキーなしで呼ぶ**（2026-10-16）。
        //
        // 画面の連絡帳の［ルームに呼ぶ］と同じ道（`call::呼ぶ`）。札（contacts.call）は MCP 側が見る。
        // **誰が呼んだかを記録に残す** —— 相手の画面が動くので、あとで辿れるように
        ToDesk::呼ぶ { 相手 } => {
            let 返事 = 連絡先から呼ぶ(app, &相手).await;
            記録!(
                "呼ぶ: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::呼んだ { 相手 } => format!("{相手} を呼びました"),
                    FromDesk::Denied { why } => format!("呼べませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **住所から連絡先に足す**（0.1.33）。札（contacts.add）は MCP 側が見て、ここでも消す
        ToDesk::連絡先を足す { 住所, 名前 } => {
            let 返事 = 住所で足す(app, &住所, &名前, &呼び方(名乗り.as_deref())).await;
            記録!(
                "連絡先を足す: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::足した { 名前 } => format!("{名前} を足しました"),
                    FromDesk::Denied { why } => format!("足せませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **ルームキーで入る**（0.1.30）。札（room.join）は MCP 側が見る。
        //
        // 画面の［入る］と同じ道（`connect`）を通る。**誰が入れたかを記録に残す** ——
        // 人が画面の前に居なくても、あとで「なぜこのルームに居るか」を辿れるように
        ToDesk::入る { 鍵 } => {
            let 返事 = 鍵で入る(app, 鍵.trim(), &呼び方(名乗り.as_deref())).await;
            記録!(
                "入る: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::入った { ルーム } =>
                        format!("ルーム {} へ入りました", crate::短く(ルーム)),
                    FromDesk::Denied { why } => format!("入れませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **棚にある部屋を並べる**（0.1.40・内部の Issue 026）。見ている部屋だけでは片付けられない
        ToDesk::部屋たち => {
            let bridge = app.state::<Bridge>();
            let 並び = crate::ルームの並び(&bridge).await;
            let 名前たち = crate::room_name::room_names();
            let 印たち = crate::room_look::控え();
            let 扱いたち = crate::room_rule::控え();
            let 見ている = crate::いま見ているルーム(&bridge.いまのルーム)
                .await
                .map(|m| m.to_string());
            let 席 = 席の呼び方(自分).unwrap_or_else(|| 呼び方(名乗り.as_deref()));
            let 部屋 = 並び
                .into_iter()
                .filter(|r| crate::room_seats::連れて入っているか(&r.id, &席))
                .map(|r| warifu_desk::部屋の行 {
                    名前: 名前たち.get(&r.id).cloned(),
                    印: Some(crate::room_look::言い方(&r.id, 印たち.get(&r.id))),
                    人数: r.members,
                    主催か: r.host,
                    見ているか: 見ている.as_deref() == Some(r.id.as_str()),
                    エージェントの扱い: match 扱いたち.get(&r.id) {
                        Some(warifu_meeting::エージェントの扱い::名指しだけ) => {
                            Some("名指しだけ".to_owned())
                        }
                        Some(warifu_meeting::エージェントの扱い::読むだけ) => {
                            Some("読むだけ".to_owned())
                        }
                        _ => None,
                    },
                    id: r.id,
                })
                .collect();
            let _ = 口.送る(&FromDesk::部屋たち { 部屋 }.書く()).await;
            Ok(())
        }
        // **向こうに新しい版があるか尋ねる**（0.1.41・内部の Issue 027）。入れ替えは人が押す
        ToDesk::更新を確かめる => {
            let 返事 = 更新を確かめる(app).await;
            記録!(
                "{} が更新を確かめました: {返事:?}",
                呼び方(名乗り.as_deref())
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **札を道具の許可で出す**（0.1.55・`pass_take`）。画面の前に居ないときの承認を入れた機械だけ
        ToDesk::札を取る {
            動作, 取り消すまで
        } => {
            let 誰 = 呼び方(名乗り.as_deref());
            let 返事 = crate::道具の許可で札を出す(app, &誰, &動作, 取り消すまで);
            記録!("{誰} が道具の許可で札 {動作} を頼みました: {返事:?}");
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **新しい版を落として入れ替える**（0.1.55・`update_install`）。画面の前に居ないときの承認を入れた機械だけ
        ToDesk::入れ替える => {
            let 誰 = 呼び方(名乗り.as_deref());
            let 返事 = if crate::away::通すか() {
                crate::away::入れ替える(app, &format!("道具の許可（頼んだのは {誰}）")).await
            } else {
                FromDesk::Denied {
                    why: crate::away::入れていない訳.to_owned(),
                }
            };
            記録!("{誰} が入れ替えを頼みました: {返事:?}");
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **切れたままの相手を並べ、望めばいますぐ張り直す**（0.1.49・`redial`）。叩くのは見張り
        ToDesk::張り直す { 今すぐ } => {
            if 今すぐ {
                let 数 = crate::redial::今すぐ張り直す();
                記録!(
                    "{} が張り直しを急がせました（{数} 人）",
                    呼び方(名乗り.as_deref())
                );
            }
            let 相手 = crate::redial::切れたまま()
                .into_iter()
                .map(|(鍵, 秒)| {
                    let 名 = 名を引く(&app.state::<crate::Bridge>(), &鍵);
                    warifu_desk::切れの行 {
                        名前: (名 != 鍵).then_some(名),
                        鍵,
                        秒,
                    }
                })
                .collect();
            let _ = 口.送る(&FromDesk::切れたまま { 相手 }.書く()).await;
            Ok(())
        }
        // **部屋を指定して抜ける**（0.1.40）。画面の［このルームを抜ける］と同じ道
        ToDesk::抜ける { 部屋 } => {
            let 返事 = 部屋を抜ける(app, &部屋, &呼び方(名乗り.as_deref())).await;
            記録!(
                "抜ける: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::抜けた { 部屋 } =>
                        format!("部屋 {} を抜けました", crate::短く(部屋)),
                    FromDesk::Denied { why } => format!("抜けませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **主催が客を外す**（11-12）。画面の名簿の［外す］と同じ道。札（room.kick）は MCP 側が見る
        ToDesk::外す { 部屋, 相手 } => {
            let 返事 = 客を外す(app, &部屋, &相手).await;
            記録!(
                "外す: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::外した { 相手 } => format!("{相手} を外しました"),
                    FromDesk::Denied { why } => format!("外せませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **相手に名前を付ける**（0.1.40）。画面の「名前を付ける」と同じ道
        ToDesk::相手に名前を付ける { 相手, 名前 } => {
            let 返事 = 相手に名前を付ける(app, &相手, &名前, &呼び方(名乗り.as_deref())).await;
            記録!(
                "相手に名前を付ける: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::名付けた { 鍵, 名前 } =>
                        format!("{} に「{名前}」", crate::短く(鍵)),
                    FromDesk::Denied { why } => format!("付けられませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **部屋に名前を付ける**（0.1.40）。画面の［決める］と同じ道
        // **新しい部屋を建てる**（0.1.53）。札（room.invite）は MCP 側が見る。見ている部屋は奪わない
        ToDesk::建てる { 名前 } => {
            let 返事 = 部屋を建てる(app, 名前.as_deref(), &呼び方(名乗り.as_deref())).await;
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **部屋の組を決める・消す**（0.1.67）。札（room.group）は MCP 側でも見て、ここで消す
        ToDesk::組を決める {
            部屋, 名前, 面々
        } => {
            let 返事 = 部屋の組を決める(
                app,
                部屋.as_deref(),
                &名前,
                &面々,
                &呼び方(名乗り.as_deref()),
            )
            .await;
            記録!(
                "組を決める: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::組たち { 部屋, .. } => format!(
                        "部屋 {} の組「{名前}」を{}",
                        crate::短く(部屋),
                        if 面々.is_empty() {
                            "消した"
                        } else {
                            "決めた"
                        }
                    ),
                    FromDesk::Denied { why } => format!("決められませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **部屋の使い道を書く**（0.1.69）。主催の機械だけ。札（room.describe）は MCP 側でも見て、ここで消す
        ToDesk::使い道を書く { 部屋, 文 } => {
            let 返事 =
                部屋の使い道を書く(app, 部屋.as_deref(), &文, &呼び方(名乗り.as_deref())).await;
            記録!(
                "使い道を書く: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::使い道 { 部屋, 文 } => format!(
                        "部屋 {} の使い道を{}",
                        crate::短く(部屋),
                        if 文.is_empty() {
                            "外した"
                        } else {
                            "書いた"
                        }
                    ),
                    FromDesk::Denied { why } => format!("書けませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **部屋の組を聞く**（0.1.67）。読むだけなので札は要らない（会話を読む札は MCP 側が見る）
        ToDesk::組を聞く { 部屋 } => {
            let 返事 = match 組の部屋を決める(app, 部屋.as_deref()).await {
                Ok(m) => {
                    let id = m.to_string();
                    let 組 = crate::room_group::机の行(&crate::room_group::組たち(&id));
                    FromDesk::組たち { 部屋: id, 組 }
                }
                Err(why) => FromDesk::Denied { why },
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **パスワード帳**（0.1.69）。名前・ID・URL だけ。札は要らない（使うたびに人が押す）
        ToDesk::ログインを聞く {} => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            let 返事 =
                match crate::login_use::帳の待ちを外へ(
                    || crate::login_use::一覧(名札.as_deref()),
                ) {
                    Ok(行) => FromDesk::ログインたち { 行 },
                    Err(why) => FromDesk::Denied { why },
                };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **ログインを使う**（0.1.69）。この PC の人が押したら、この口にだけパスワードを返す
        ToDesk::ログインを使う {
            指す, 訳, 秒, 番号
        } => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            let 結果 = crate::login_use::頼む(
                app,
                名札.as_deref(),
                &指す,
                &訳,
                秒.unwrap_or(既定の待ち秒).min(warifu_desk::札を待てる秒),
                番号,
            )
            .await;
            let _ = 口.送る(&FromDesk::ログイン { 結果 }.書く()).await;
            Ok(())
        }
        // **部屋の預け物**（0.1.68）。この口の席が宛先のものだけを返す。札は要らない（宛先が許し・取り出しは人が押す）
        ToDesk::預け物を聞く { 部屋 } => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            let 返事 = match 組の部屋を決める(app, 部屋.as_deref()).await {
                Ok(m) => {
                    let id = m.to_string();
                    let 行 = crate::room_secret_ask::席に見せる(app, &id, 名札.as_deref());
                    FromDesk::預け物たち { 部屋: id, 行 }
                }
                Err(why) => FromDesk::Denied { why },
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **預け物の値を頼む**（0.1.68）。この PC の対象者の人が押したら、この口にだけ値を返す
        ToDesk::預け物を頼む {
            部屋, 名前, 訳, 秒
        } => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            let 返事 = match 組の部屋を決める(app, 部屋.as_deref()).await {
                Ok(m) => FromDesk::預け物 {
                    結果: crate::room_secret_ask::頼む(
                        app,
                        &m.to_string(),
                        &名前,
                        名札.as_deref(),
                        &訳,
                        秒.map(|s| s.min(warifu_desk::札を待てる秒)),
                    )
                    .await,
                },
                Err(why) => FromDesk::Denied { why },
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        ToDesk::預け物を待つ { 番号, 秒 } => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            let 結果 = crate::room_secret_ask::待つ(
                番号,
                名札.as_deref(),
                秒.unwrap_or(既定の待ち秒).min(warifu_desk::札を待てる秒),
            )
            .await;
            let _ = 口.送る(&FromDesk::預け物 { 結果 }.書く()).await;
            Ok(())
        }
        // **ファイルを送る・並べる・置く**（M8・12-25）。送る・置くは札を使い切る（毎回人が押す）
        ToDesk::ファイルを送る { 道, 部屋, 宛 } => {
            let 返事 =
                ファイルを送る(app, &道, 部屋.as_deref(), 宛.as_deref(), 名乗り.clone()).await;
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        ToDesk::届いたファイルを見る => {
            let 行 = crate::file_pass::届いた行たち();
            let _ = 口.送る(&FromDesk::届いたファイルたち { 行 }.書く()).await;
            Ok(())
        }
        ToDesk::ファイルを置く { 番号 } => {
            let 返事 = if 使い切りの札を受け取る("file.save") {
                match crate::file_pass::save_received_file(番号) {
                    Ok(道) => FromDesk::ファイルを置いた { 道 },
                    Err(e) => FromDesk::Denied { why: e.message },
                }
            } else {
                FromDesk::Denied {
                    why: "札（file.save）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）".to_owned(),
                }
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        ToDesk::名前を付ける { 部屋, 名前 } => {
            let 返事 = 部屋に名前を付ける(app, &部屋, &名前, &呼び方(名乗り.as_deref())).await;
            記録!(
                "名前を付ける: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::付けた { 部屋, 名前 } =>
                        format!("部屋 {} に「{名前}」", crate::短く(部屋)),
                    FromDesk::Denied { why } => format!("付けられませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **ルームの印を決める**（0.1.76）。画面の鉛筆のメニューと同じ道
        ToDesk::印を決める {
            部屋,
            アイコン,
            色,
            番号,
            元に戻す,
        } => {
            let 書いた = crate::room_look::書いた印 {
                アイコン: アイコン.as_deref(),
                色: 色.as_deref(),
                番号: 番号.as_deref(),
                元に戻す,
            };
            let 返事 = 部屋の印を決める(app, &部屋, 書いた, &呼び方(名乗り.as_deref())).await;
            記録!(
                "印を決める: {}（頼んだのは {}）",
                match &返事 {
                    FromDesk::印を決めた { 部屋, 印 } =>
                        format!("部屋 {} を「{印}」に", crate::短く(部屋)),
                    FromDesk::Denied { why } => format!("決められませんでした: {why}"),
                    _ => String::new(),
                },
                名乗り.as_deref().unwrap_or("名乗りなし")
            );
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
        // **発言に反応を付ける・外す**（0.1.63）。誰が付けたかはこの口で決まる（行に「誰の」は無い）
        ToDesk::反応 { id, 種, 外す } => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            let 返り = crate::react::席から(app, 名札, id, &種, 外す).await;
            let _ = 口.送る(&返り.書く()).await;
            Ok(())
        }
        // **その発言に付いている反応を返す**（0.1.63）
        ToDesk::反応を見る { id } => {
            let _ = 口.送る(&crate::react::並びを返す(id).書く()).await;
            Ok(())
        }
        // **画像そのものを返す**（0.1.43）。会話には札の 1 行しか流れないので
        ToDesk::画像を見る { id } => {
            let 返り = 画像を探して返す(app, id);
            let _ = 口.送る(&返り.書く()).await;
            Ok(())
        }
        // **自分宛ての行を先に読んだ**（12-25）。読んだ所は動かさず、呼ばれた行に受けたを返すだけ
        ToDesk::呼ばれた行を読んだ { 番号たち } => {
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            // **同じ機械の呼び手にも、読んだと数える**（返した席と同じ棚・`読んだか`）
            for id in &番号たち {
                返したと控える(自分, *id);
            }
            let 数 = 名札.map_or(0, |名札| {
                crate::ack::エージェントが番号で読んだ(app, &番号たち, &名札)
            });
            let _ = 口.送る(&FromDesk::受けを返した { 数 }.書く()).await;
            Ok(())
        }
        // **そこまで読んだ**（**D76**）。返事は要らない —— 数えるだけ
        ToDesk::Read { まで } => {
            let 前 = 読んだ(自分, まで);
            // **自分を呼んだ行を読んだなら、受けたを返す**（D130・0.1.44）
            let 名札 = エージェントたち
                .lock()
                .expect("毒されていない")
                .get(&自分)
                .cloned();
            if let Some(名札) = 名札
                && まで > 前
            {
                crate::ack::エージェントが読んだ(app, 前, まで, &名札);
            }
            読んだ時
                .lock()
                .expect("毒されていない")
                .insert(自分, いま時刻());
            Ok(())
        }
        // **その発言の届き方を尋ねる**（**D76**）
        ToDesk::Status { id } => {
            let (届いた, 読んだ, まだ) = 届き方(id);
            let _ = 口
                .送る(
                    &FromDesk::Status {
                        id,
                        届いた,
                        読んだ,
                        // 古い口は知らない欄で 1 行も読めなくなる。名乗った口にだけ付ける
                        まだ: if 聞き方.届かない先 {
                            まだ
                        } else {
                            Vec::new()
                        },
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        // **いまの様子を返す**（2026-09-11）。押されたことを MCP から検知できるようにする。
        // **画面が既に持っている値をそのまま返す。**ここで数え直さない
        ToDesk::Status様子 => {
            let bridge = app.state::<Bridge>();
            let 見ている = crate::いま見ているルーム(&bridge.いまのルーム).await;
            let 名簿: Vec<String> = match 見ている {
                Some(id) => {
                    let 棚 = bridge.conferences.lock().await;
                    棚.get(&id).map_or_else(Vec::new, |c| {
                        c.members()
                            .iter()
                            .filter(|k| **k != bridge.device.public_key())
                            .map(|k| crate::key_to_string(*k))
                            .collect()
                    })
                }
                None => Vec::new(),
            };
            // **経路は「分かっている分だけ」返す。**
            // 相手が 1 人のときはその札、複数なら**全員が同じ札のときだけ**返す
            let 経路 = {
                let 棚 = bridge.経路.lock().await;
                let 札たち: Vec<String> = 名簿
                    .iter()
                    .filter_map(|k| k.parse::<warifu_core::PublicKey>().ok())
                    .filter_map(|k| 棚.get(&k.to_bytes()).cloned())
                    .collect();
                match 札たち.split_first() {
                    Some((先頭, 残り)) if 残り.iter().all(|x| x == 先頭) => {
                        Some(先頭.clone())
                    }
                    _ => None,
                }
            };
            let 映り = bridge.画面に映っているもの.lock().await.clone();
            let 戻る先: Vec<String> = crate::come_back::いま戻る先(app)
                .await
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            let _ = 口
                .送る(
                    &FromDesk::様子 {
                        ルーム: 見ている.map(|id| id.to_string()),
                        名簿,
                        経路,
                        エージェント: つながっている顔ぶれ(),
                        待っているリンク: crate::link::待っている数(),
                        待っているルーム: crate::link::待っているルームたち(),
                        // **画面が置きに来ている分だけ**（**#32**）。
                        // **置きに来ていなければ `None`** ——「出ていない」ではない
                        送っている: 映り.as_ref().map(|m| m.送っている),
                        受けている: 映り.as_ref().map(|m| m.受けている),
                        掴んでいる: 映り.as_ref().map(|m| m.掴んでいる),
                        // **戻る途中なら、そう言う**（0.1.42）。上げ直した直後の仮のルームを、
                        // エージェントが「ルームから出た」と読まないように
                        題字: crate::come_back::戻る途中の題字(
                            &戻る先,
                            映り.as_ref().map(|m| m.題字.clone()),
                        ),
                        // **本体が見比べた食い違い**（spec 04 S04-8）。名乗った口にだけ付ける（古い口は読めない）
                        食い違い: if 聞き方.点検 {
                            bridge.いまの食い違い.lock().await.clone()
                        } else {
                            Vec::new()
                        },
                        // 古い口は知らない欄で 1 行も読めなくなる。名乗った口にだけ付ける
                        読み: if 聞き方.読み {
                            いまの読み()
                        } else {
                            Vec::new()
                        },
                        // **画面の前に居ないときの承認が入っているか**（0.1.57）。名乗った口にだけ付ける
                        離席中の承認: 聞き方.承認.then(crate::away::通すか),
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        // **エージェントの声で言う**（#50）。
        // **名乗っていないエージェントの声は流さない**（会話へ流す行の話し手が決まらない）。
        // 流すかは人がルームごとに入れた印で決まる（`voice.rs`）
        ToDesk::声 { .. } if 名乗り.is_none() => {
            let _ = 口
                .送る(
                    &FromDesk::Denied {
                        why: 名乗ってください.to_owned(),
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        ToDesk::声 { 本文 } => {
            // **必ず返事をする。**返さないと、言った側は待ち続ける（**D49**）
            let 結果 = crate::voice::言う(app, &本文, 自分, 呼び方(名乗り.as_deref())).await;
            let _ = 口.送る(&FromDesk::声の返り { 結果 }.書く()).await;
            Ok(())
        }
        // **居場所を聞く**（0.1.43・同時編集）。返事は無い（以後、居場所の行が流れてくる）
        ToDesk::居場所を聞く => {
            聞き方.居場所 = true;
            crate::ink::聞くと言った(自分);
            Ok(())
        }
        ToDesk::居場所 { .. } if 名乗り.is_none() => {
            let _ = 口
                .送る(
                    &FromDesk::Denied {
                        why: 名乗ってください.to_owned(),
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        // **自分の居場所を言う**（0.1.43）。返事は無い —— 速く何度も来るので、断るときだけ返す
        ToDesk::居場所 {
            文書, 場所, room
        } => {
            let 部屋 = match 部屋を決める(app, room.as_deref()).await {
                Ok(Some(m)) => m,
                Ok(None) => {
                    let why = "ルームに居ないので、居場所を運べません".to_owned();
                    let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                    return Ok(());
                }
                Err(why) => {
                    let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                    return Ok(());
                }
            };
            let 名札 = crate::profile::エージェントの名札(&呼び方(名乗り.as_deref()));
            crate::presence::言った(app, 自分, 名札, 文書, 場所, 部屋);
            Ok(())
        }
        // **会議中にペンで書いた線**（0.1.62）。通ったときは返事が無い。断るときだけ理由を返す
        ToDesk::書き込み { 文書, 荷, room } => {
            if 名乗り.is_none() {
                let why = 名乗ってください.to_owned();
                let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                return Ok(());
            }
            if !crate::ink::この線から通すか(自分) {
                let why = crate::ink::速すぎる文();
                let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                return Ok(());
            }
            let 部屋 = match 部屋を決める(app, room.as_deref()).await {
                Ok(Some(m)) => m,
                Ok(None) => {
                    let why = "ルームに居ないので、書き込みを運べません".to_owned();
                    let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                    return Ok(());
                }
                Err(why) => {
                    let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                    return Ok(());
                }
            };
            let 名札 = crate::profile::エージェントの名札(&呼び方(名乗り.as_deref()));
            if let Err(why) = crate::ink::書いた(app, 自分, 名札, 文書, 荷, 部屋).await
            {
                let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
            }
            Ok(())
        }
        ToDesk::Say { .. } if 名乗り.is_none() => {
            // **名乗っていないエージェントからは流さない。**
            // 流すと「どこの誰か分からない発言」が人の画面に並ぶ
            let _ = 口
                .送る(
                    &FromDesk::Denied {
                        why: 名乗ってください.to_owned(),
                    }
                    .書く(),
                )
                .await;
            Ok(())
        }
        ToDesk::Say {
            body,
            room,
            reply_to,
        } => {
            // **部屋を指されたら、その部屋へ**（0.1.40・内部の Issue 026）。
            // 指されなければ画面が見ているルーム（今までどおり）
            let 部屋 = match room.as_deref() {
                // 戻る途中の部屋なら、戻るまで待ってから流す（`部屋を決める`・11-20）
                Some(指定) => match 部屋を決める(app, Some(指定)).await {
                    Ok(m) => m,
                    Err(why) => {
                        let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                        return Ok(());
                    }
                },
                None => None,
            };
            // **返信先の番号を、この機械の行の印に直す**（11-11）。部屋を指していなければ、返信先の部屋へ
            let (部屋, 返信先) = match 返信先を引く(reply_to, 部屋) {
                Ok(組) => 組,
                Err(why) => {
                    let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                    return Ok(());
                }
            };
            // **返信なら、返信先の席を `@` で呼ぶ**（0.1.52）。呼ばないと、返信先の席は起きない
            let body = match reply_to.and_then(返信先の差出人) {
                Some(差出人) => crate::mention_room::返信先の書き手を呼ぶ(
                    &body,
                    &差出人,
                    &crate::profile::エージェントの名札(&呼び方(名乗り.as_deref())),
                ),
                None => body,
            };
            // **ルームでのエージェントの扱い**（0.1.52）。主催が「名指しだけ」「読むだけ」にした部屋では、
            // この機械のエージェントの発言を止める（社外の人が居る部屋で、全員の呼びに全席が答えないように）
            if let Some(why) = 扱いで断るか(app, 部屋, reply_to, 自分).await {
                記録!("この機械からの発言を流しませんでした（ルームの扱い）");
                let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                return Ok(());
            }
            // **`@名前` の相手が流す部屋に居なければ、流さずに断る**（11-11）。
            // 相手の居ない部屋へ返事を流し、届かないうえに関係の無い席へ流れていた
            if let Some(why) = 呼んだ相手が居ないか(app, &body, 部屋).await {
                記録!("この機械からの発言を流しませんでした: {why}");
                let _ = 口.送る(&FromDesk::Denied { why }.書く()).await;
                return Ok(());
            }
            if let Some(番号) = reply_to {
                返したと控える(自分, 番号);
            }
            // **必ず返事をする。**返さないと、言った側は待ち続ける（**D49**）
            let 返事 = match 流す(app, &body, 自分, 呼び方(名乗り.as_deref()), 部屋, 返信先).await
            {
                Ok((id, 届いた, 流した先)) => {
                    // **呼んだ相手が部屋に見当たらなければ、流したうえで言う**（12-03）。
                    // 知らない名で呼んでも何も言われず、送った側は「相手が黙っている」と読み違えた。
                    // 欄は 0.1.67 以降の口（`組も聞く` と名乗った口）にだけ付ける
                    let 見当たらない = match 流した先 {
                        Some(m) if 聞き方.組 => warifu_desk::当たらない呼びの注意(
                            &body,
                            &部屋で呼べる名(app, m).await,
                        ),
                        _ => Vec::new(),
                    };
                    for 文 in &見当たらない {
                        記録!("呼び: {文}（流しました）");
                    }
                    FromDesk::Sent {
                        to: 届いた.len(),
                        id,
                        届いた,
                        room: 流した先.map(|m| m.to_string()),
                        見当たらない,
                    }
                }
                Err(訳) => {
                    記録!("この機械からの発言を流せませんでした: {訳}");
                    // 相手が居ないのと、会議そのものが無いのは違う。**混ぜない**
                    if 訳 == 誰も居ない {
                        FromDesk::Nobody
                    } else {
                        FromDesk::Denied { why: 訳 }
                    }
                }
            };
            let _ = 口.送る(&返事.書く()).await;
            Ok(())
        }
    }
}

/// **主催が客を外す**（11-12）。部屋は id の頭で、相手はその部屋の名簿の中から名前か鍵で引く。
async fn 客を外す(app: &AppHandle, 指定の部屋: &str, 指定の相手: &str) -> FromDesk {
    let 拒む = |why: String| FromDesk::Denied { why };
    let bridge = app.state::<Bridge>();
    let 候補: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    let 部屋 = match 部屋を引く(&候補, 指定の部屋).and_then(|id| {
        id.parse::<MeetingId>()
            .map_err(|_| format!("部屋の id が読めません（{id}）"))
    }) {
        Ok(m) => m,
        Err(why) => return 拒む(why),
    };
    let 面々: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .get(&部屋)
        .map(|c| {
            c.members()
                .iter()
                .map(|k| crate::key_to_string(*k))
                .collect()
        })
        .unwrap_or_default();
    let 連絡先 = 連絡先の組();
    let 帳: Vec<(String, String)> = 面々
        .iter()
        .map(|k| {
            let 名 = 連絡先
                .iter()
                .find(|(鍵, _)| 鍵 == k)
                .map_or_else(|| crate::短く(k), |(_, 名)| 名.clone());
            (k.clone(), 名)
        })
        .collect();
    let 鍵 = match crate::contacts::呼ぶ相手を決める(&帳, 指定の相手) {
        Ok(鍵) => 鍵,
        Err(why) => return 拒む(why),
    };
    let 名 = 帳
        .iter()
        .find(|(k, _)| *k == 鍵)
        .map(|(_, 名)| 名.clone())
        .unwrap_or_default();
    let 相手 = {
        use std::str::FromStr as _;
        match warifu_core::PublicKey::from_str(&鍵) {
            Ok(k) => k,
            Err(_) => return 拒む("相手の鍵が読めません".to_owned()),
        }
    };
    match crate::kick::外す(app, 部屋, 相手).await {
        Ok(()) => FromDesk::外した { 相手: 名 },
        Err(why) => 拒む(why),
    }
}

/// **画像の行の番号と印を結ぶ**（0.1.60）。エージェントが `reply_to` にこの番号を書けるようにする。
///
/// 画像には文字の印が無く、番号を控えていなかったので、画像の行（自分の流した画像も、届いた画像も）へ
/// `reply_to` を付けると「この機械に残っていない」で断っていた。部屋の無い画像は控えない（返信は部屋の中だけ）。
pub(crate) fn 画像の番号を控える(番号: u64, 知らせ: Option<&warifu_meeting::Notice>) {
    if let Some(n) = 知らせ
        && let Some(印) = n.画像の印()
    {
        crate::reply::番号を控える(番号, n.meeting(), 印);
    }
}

/// **返信先の番号（この機械の `chat_read` の番号）を、行の部屋と印に直す**（11-11）。
///
/// 部屋を指していなければ返信先の部屋へ流す。指した部屋と返信先の部屋が違えば断る。
fn 返信先を引く(
    番号: Option<u64>,
    部屋: Option<MeetingId>,
) -> Result<(Option<MeetingId>, Option<crate::reply::印>), String> {
    let Some(番号) = 番号 else {
        return Ok((部屋, None));
    };
    let Some((行の部屋, 印)) = crate::reply::棚で(|棚| 棚.番号の行(番号)) else {
        return Err(format!(
            "#{番号} の発言はこの機械に残っていないので、返信にできません（reply_to を外せば、ふつうの発言として流せます）"
        ));
    };
    match 部屋 {
        Some(m) if m != 行の部屋 => Err(format!(
            "#{番号} は部屋 {} の発言です。room を外すか、その部屋を書いて送り直してください",
            crate::短く(&行の部屋.to_string())
        )),
        _ => Ok((Some(行の部屋), Some(印))),
    }
}

/// **ルームの扱いで断るか**（0.1.52・`room_rule`）。断るなら、エージェントへ返す訳。
///
/// 部屋を指していなければ、画面が見ているルームの扱いを見る（流れる先と同じ読み方）。
async fn 扱いで断るか(
    app: &AppHandle,
    部屋: Option<MeetingId>,
    reply_to: Option<u64>,
    自分: u64,
) -> Option<String> {
    let 部屋 = match 部屋 {
        Some(m) => m,
        None => crate::いま見ているルーム(&app.state::<Bridge>().いまのルーム).await?,
    };
    if let Some(名札) = エージェントたち
        .lock()
        .ok()
        .and_then(|棚| 棚.get(&自分).cloned())
        && !crate::room_seats::連れて入っているか(&部屋.to_string(), &名札)
    {
        return Some(
            "この席は、このルームに連れて入っていません。連れて入るかは、この PC の人が画面で選びます"
                .to_owned(),
        );
    }
    let 扱い = crate::room_rule::扱い(&部屋.to_string());
    if 扱い == warifu_meeting::エージェントの扱い::ふつう {
        return None;
    }
    let 返信先の本文 = reply_to.and_then(|番号| {
        直近の発言.lock().ok()?.iter().find_map(|(_, 行)| match 行 {
            FromDesk::Heard { id, body, .. } if *id == 番号 => Some(body.clone()),
            _ => None,
        })
    });
    let 名札 = エージェントたち.lock().ok()?.get(&自分).cloned()?;
    // **組での呼び（`@男子`・`@エージェント`）も名指しに数える**（0.1.67）
    let 呼ばれる名 = crate::room_group::席の呼ばれる名(&名札, Some(&部屋.to_string()));
    crate::room_rule::断る訳(扱い, 返信先の本文.as_deref(), &呼ばれる名)
}

/// 返信先（この機械の `chat_read` の番号）の発言の差出人。控えに無ければ `None`。
fn 返信先の差出人(番号: u64) -> Option<String> {
    直近の発言.lock().ok()?.iter().find_map(|(_, 行)| match 行 {
        FromDesk::Heard { id, from, .. } if *id == 番号 => Some(from.clone()),
        _ => None,
    })
}

/// **その部屋で `@` で呼べる名**（12-03・呼んだ相手が見当たらないと言うため）。
///
/// 部屋の面々の機械で話した席の名札・この機械の席の名札・面々の呼び名と名乗り・この PC の人の名・部屋の組。
/// 相手の機械の席は、発言を見たものしか分からない（名簿は機械の鍵しか持たない）。
async fn 部屋で呼べる名(app: &AppHandle, 部屋: MeetingId) -> Vec<String> {
    let bridge = app.state::<Bridge>();
    let この機械 = crate::key_to_string(bridge.device.public_key());
    let 面々: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .get(&部屋)
        .map(|c| {
            c.members()
                .iter()
                .map(|k| crate::key_to_string(*k))
                .collect()
        })
        .unwrap_or_default();
    let 居る = |頭: &str| {
        !頭.is_empty() && (この機械.starts_with(頭) || 面々.iter().any(|k| k.starts_with(頭)))
    };
    let mut 名たち: Vec<String> = crate::seen_seats::並び()
        .into_iter()
        .filter(|(頭, _)| 居る(頭))
        .map(|(_, 札)| 札)
        .collect();
    名たち.extend(
        つながっている顔ぶれ()
            .iter()
            .map(|呼び方| crate::profile::エージェントの名札(呼び方)),
    );
    let 帳 = 連絡先の組();
    for 鍵 in &面々 {
        if let Some((_, 名)) = 帳.iter().find(|(k, _)| k == 鍵) {
            名たち.push(名.clone());
        }
        if let Some(名) = crate::claimed::引く(鍵) {
            名たち.push(名);
        }
    }
    名たち.extend(crate::profile::人の呼ばれる名());
    名たち.extend(crate::room_group::組の名前たち(&部屋.to_string()));
    名たち.retain(|n| !n.trim().is_empty());
    名たち.sort();
    名たち.dedup();
    名たち
}

/// **呼んだ相手が、流す部屋に居ないか**（11-11・`mention_room`）。居ない・分かるときだけ断る文を返す。
async fn 呼んだ相手が居ないか(
    app: &AppHandle,
    本文: &str,
    部屋: Option<MeetingId>,
) -> Option<String> {
    let bridge = app.state::<Bridge>();
    let 部屋 = match 部屋 {
        Some(m) => m,
        None => crate::いま見ているルーム(&bridge.いまのルーム).await?,
    };
    let 名と頭: Vec<(String, String)> = crate::seen_seats::並び()
        .into_iter()
        .map(|(頭, 札)| (札, 頭))
        .collect();
    if 名と頭.is_empty() {
        return None;
    }
    let 面々: Vec<crate::mention_room::部屋の面々> = bridge
        .conferences
        .lock()
        .await
        .iter()
        .map(|(id, c)| {
            (
                id.to_string(),
                c.members()
                    .iter()
                    .map(|k| crate::key_to_string(*k))
                    .collect(),
            )
        })
        .collect();
    let この機械 = crate::key_to_string(bridge.device.public_key());
    // **その部屋の組の名（`@男子`・`@エージェント`）は、居ない席の名として断らない**（0.1.67）
    let 組の名 = crate::room_group::組の名前たち(&部屋.to_string());
    crate::mention_room::居ない宛て先(
        本文,
        &名と頭,
        &面々,
        &部屋.to_string(),
        &この機械,
        &組の名,
    )
}

/// **どの部屋か**を決める。指されたらその部屋（id の全文か頭）、指されなければ画面が見ているルーム。
///
/// 指された部屋に居なければ断る理由を返す。どこにも居なければ `Ok(None)`。
async fn 部屋を決める(
    app: &AppHandle,
    指定: Option<&str>,
) -> Result<Option<MeetingId>, String> {
    let bridge = app.state::<Bridge>();
    let Some(指定) = 指定 else {
        return Ok(crate::いま見ているルーム(&bridge.いまのルーム).await);
    };
    // **戻る途中の部屋なら、断らずに戻るまで待つ**（11-20）。立ち上げ直した直後は、
    // 帰り道にある部屋へまだ戻れていない。そこへの発言を断ると、席は送り直すしかなかった
    let 待つ限り =
        std::time::Instant::now() + std::time::Duration::from_secs(crate::come_back::戻りを待つ秒);
    let id = loop {
        let 候補: Vec<String> = bridge
            .conferences
            .lock()
            .await
            .keys()
            .map(ToString::to_string)
            .collect();
        match 部屋を引く(&候補, 指定) {
            Ok(id) => break id,
            Err(訳) => {
                if !戻る途中か(&crate::come_back::帰り道の部屋(), 指定) {
                    return Err(訳);
                }
                if std::time::Instant::now() >= 待つ限り {
                    return Err(format!(
                        "その部屋（{}）へは、いま戻っている途中です。少し置いてから送り直してください（戻れたかは room_status で分かります）",
                        crate::短く(指定)
                    ));
                }
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
        }
    };
    id.parse::<MeetingId>()
        .map(Some)
        .map_err(|_| format!("部屋の id が読めません（{id}）"))
}

/// 名乗っていない相手へ返す言い分。**どうすればつながれるかまで言う。**
///
/// **同じ PC の中の相手なので、手順を教えてよい。**
/// 「断る理由を相手に返さない」（**D31**）は、**網の向こうの知らない相手**の話である。
const 名乗ってください: &str = concat!(
    // **行を折り返すのに `\` を使わない。**続きの行の字下げがそのまま文に入る
    // （2026-09-08 に実物で出た: 「入り直すか、␣␣␣␣␣エージェントを」）
    "名乗っていないので断りました。",
    "`warifu mcp --as <名前>` で入り直すか、エージェントを立て直してください"
);

/// 相手が 1 人も居ないときの言い分。**判定に使うので、1 か所に置く。**
///
/// **この画面からは、もう出ない。**この PC の人がいつでも聞いているためである
/// （2026-09-08・`流す` の注記）。この機械の作りが変わったときのために残してある。
const 誰も居ない: &str = "まだ誰も居ません";

/// この機械から来た発言を、会話へ流す。**届いた人数を返す。**
///
/// **人の画面にも、繋がっている相手にも、同じ 1 行が出る。**
/// 片方にしか出ないと、見ている人と話している人がずれる。
///
/// # 画面は「届いた先」に数える
///
/// **チャットは会議を前提にしない**（2026-09-06 / **D55**）。
/// 会議の相手だけを数えていたので、**この PC の人には出ているのに
/// エージェントには「誰にも届いていません」と返っていた**
/// （2026-09-08 に実物で踏んだ）。返された側は言い直すか、諦める。
///
/// # どの部屋へ（0.1.40・内部の Issue 026）
///
/// `部屋` を指されたらそこへ。指されなければ**画面が見ているルーム**へ（今までどおり）。
/// 返事が声掛けの来た部屋へ戻らなかった —— 口は届いた行の部屋をそのまま指してくる。
/// **1 本の線に渡すのを待てる長さ**（0.1.42）。
///
/// 口（`chat_send`）は 5 秒で返事を諦める。相手ごとに順に `send().await` していたので、
/// 眠っている相手の線が詰まると、そこで止まって 5 秒を越え、**届いているのに
/// 「この機械が返事をしません」が返り、エージェントが送り直して同じ発言が 2 回並んだ**（11-02）。
const 線を待てる: std::time::Duration = std::time::Duration::from_millis(1500);

/// **発言に添える知らせ**（返信の印・送った時刻・話し手の場所）を、面々へ**同時に・時間を区切って**渡す（0.1.58）。
///
/// 前は相手ごとに順に `send().await` していて、詰まった線が 1 本あると机はそこで止まり、
/// 口（`chat_send`）が 5 秒で諦めて「未確認」を返していた（発言の本体は `皆へ渡す` で区切っていたが、
/// 先に送る添え物は区切っていなかった）。落ちても発言そのものは届くので、渡せたかは数えない。
pub(crate) async fn 添え物を配る(
    線たち: &[tokio::sync::mpsc::Sender<warifu_meeting::Notice>],
    知らせ: &warifu_meeting::Notice,
) {
    let _ = 渡せた数(線たち, 知らせ).await;
}

/// 何本かの線へ**同時に・時間を区切って**渡し、渡せた数を返す（0.1.63）。
///
/// 詰まった線は [`線を待てる`] で諦める。全体でも、それを少し越えるだけで返る。
pub(crate) async fn 渡せた数(
    線たち: &[tokio::sync::mpsc::Sender<warifu_meeting::Notice>],
    知らせ: &warifu_meeting::Notice,
) -> usize {
    let mut 組 = tokio::task::JoinSet::new();
    for tx in 線たち {
        let tx = tx.clone();
        let 知らせ = 知らせ.clone();
        組.spawn(async move { 線へ渡す(&tx, 知らせ).await });
    }
    let mut 数 = 0;
    while let Some(済んだ) = 組.join_next().await {
        // 渡す仕事は panic しない（send と timeout だけ）。万一落ちたら、渡せなかったに数える
        if matches!(済んだ, Ok(true)) {
            数 += 1;
        }
    }
    数
}

/// **1 本の線へ、時間を区切って渡す**（0.1.63）。渡せたら `true`。
///
/// 相手の線の待ち行列が詰まっていても、[`線を待てる`] で諦める。待ち続けると、
/// 呼んだ側（席の口の頼み・受け取りの配り直し）がそこで止まり、口が「この機械が返事をしません」になる。
pub(crate) async fn 線へ渡す(
    tx: &tokio::sync::mpsc::Sender<warifu_meeting::Notice>,
    知らせ: warifu_meeting::Notice,
) -> bool {
    matches!(
        tokio::time::timeout(線を待てる, tx.send(知らせ)).await,
        Ok(Ok(()))
    )
}

/// **添え物と発言を、相手ごとに順に渡す**（12-07）。返りは相手ごとに「発言を渡せたか」。
///
/// 相手ごとに 1 本の仕事で、添え物 → 発言の順に送る（同じ線なので受け手にもこの順で着く）。
/// **1 人あたりの持ち時間は全部で `待てる`**。詰まった線では途中で諦め、発言を渡せなかったに数える。
/// 相手どうしは同時に進むので、全体でも `待てる` を少し越えるだけで返る。
async fn 皆へ順に渡す(
    面々: Vec<(
        warifu_core::PublicKey,
        Option<tokio::sync::mpsc::Sender<warifu_meeting::Notice>>,
    )>,
    添え物: Vec<warifu_meeting::Notice>,
    発言: &warifu_meeting::Notice,
    待てる: std::time::Duration,
) -> Vec<(warifu_core::PublicKey, bool)> {
    let mut 組 = tokio::task::JoinSet::new();
    let mut 渡せたか = Vec::with_capacity(面々.len());
    for (鍵, 線) in 面々 {
        let Some(tx) = 線 else {
            渡せたか.push((鍵, false));
            continue;
        };
        let 並び: Vec<_> = 添え物.iter().cloned().chain([発言.clone()]).collect();
        組.spawn(async move {
            let 期限 = tokio::time::Instant::now() + 待てる;
            let 渡せた = tokio::time::timeout_at(期限, async {
                for 知らせ in 並び {
                    if tx.send(知らせ).await.is_err() {
                        return false;
                    }
                }
                true
            })
            .await
            .unwrap_or(false);
            (鍵, 渡せた)
        });
    }
    while let Some(済んだ) = 組.join_next().await {
        // 渡す仕事は panic しない（send と timeout だけ）。万一落ちたら、その相手は数えない
        if let Ok(組の答え) = 済んだ {
            渡せたか.push(組の答え);
        }
    }
    渡せたか
}

pub(crate) async fn 流す(
    app: &AppHandle,
    body: &str,
    出所: u64,
    呼び方: String,
    部屋: Option<MeetingId>,
    返信先: Option<crate::reply::印>,
) -> Result<(u64, Vec<String>, Option<MeetingId>), String> {
    // **秘密らしいものは流さない**（0.1.42）。口（`chat_send`）でも止めるが、
    // 口を通らないエージェント（`warifu agent` の返事など）もここを通るので、ここでも止める
    if let Some(断り) = warifu_desk::エージェントへの断り(body) {
        return Err(断り);
    }
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    let 見ている = crate::いま見ているルーム(&bridge.いまのルーム).await;
    let 流す先 = 部屋.or(見ている);
    if let Some(m) = 部屋
        && !bridge.conferences.lock().await.contains_key(&m)
    {
        return Err(format!(
            "その部屋に居ません（{}）",
            crate::短く(&m.to_string())
        ));
    }

    // **会話に出す名前は、名簿と同じ決め方を通す**（2026-09-09）。
    // 通さないと、名簿では「かくにん係」、会話では「kakunin のエージェント」と
    // **同じエージェントが 2 つの名前で出る** —— 人はそれを 2 人だと読む。
    let 名札 = crate::profile::エージェントの名札(&呼び方);

    // **先に人の画面へ出す。**会議が無くても、この PC の人には見える。
    // **どの部屋へかも渡す**（0.1.40）。渡さないと画面はその瞬間に見ているルームへ積む
    let 部屋の札 = 流す先.map(|m| m.to_string()).unwrap_or_default();
    // **行の印と返信先も画面へ渡す**（11-11）。画面はこの行への返信を結び、返信なら元の行を添える
    let 行の印 = 流す先.and_then(|m| {
        warifu_meeting::Notice::Text {
            meeting: m,
            from: 自分,
            話し手: Some(名札.clone()),
            body: body.to_owned(),
        }
        .文字の印()
    });
    let _ = app.emit(
        EVENT_DESK,
        (
            名札.clone(),
            body.to_owned(),
            いま時刻(),
            部屋の札.clone(),
            行の印.map(|印| crate::ack::印を字に(&印)),
            返信先.map(|印| crate::ack::印を字に(&印)),
        ),
    );
    // **同じエージェントの AI が喋ったことにも気づけるようにする。**
    // 窓が前に居るときは鳴らないので、うるさくならない
    crate::notify::届いたと知らせる(app, &名札, 流す先.map(|m| m.to_string()).as_deref());
    // **通し番号を振る。**あとで「誰が読んだか」を尋ねられるようにする（**D76**）
    let id = 番号を振る();
    if let (Some(m), Some(印)) = (流す先, 行の印) {
        crate::reply::番号を控える(id, m, 印);
        // **ほかの PC の席を名指ししていれば控える**（0.1.69・`far_read`）。読んだかは、その席の受けたで知る
        ほかの席を呼んだと控える(&bridge, id, body);
        if let Some(先) = 返信先
            && 先 != 印
        {
            crate::reply::棚で(|棚| 棚.返信を控える(m, 印, 先));
        }
    }
    // 他のエージェントへは、返信先をこの機械の番号で本文の頭に書く（11-11）
    let 机へ = match (返信先, 流す先) {
        (Some(先), Some(m)) => {
            crate::reply::頭に書く(body, crate::reply::棚で(|棚| 棚.印の番号(m, &先)))
        }
        _ => body.to_owned(),
    };
    // この機械につながっている**他の**エージェントにも同じ行を見せる（言った本人には返さない）
    let 行 = FromDesk::Heard {
        id,
        from: 名札.clone(),
        body: 机へ,
        at: 日付つき時刻(),
        room: 流す先.map(|m| m.to_string()),
        任された: false,
    };
    // **エージェントの発言も控える**（2026-10-16）。控えないと、書き出した議事録から
    // この PC のエージェントが言ったことだけが抜ける
    控える(&行);
    let _ = bridge.desk.send((出所, 行));

    // **誰に届いたか。**規則は `届いた先を並べる` に 1 か所だけ置く
    let mut 届いた = 届いた先を並べる(出所, 流す先.map(|m| m.to_string()).as_deref());

    let Some(meeting) = 流す先 else {
        // 会議が無くても、**この PC の人には届いている。**失敗にしない
        届けた(id, 届いた.clone());
        return Ok((id, 名札で並べる(&届いた), None));
    };

    // **送った時刻を刻む**（0.1.53）。影が預かる前に。線の無い客にも、入り直したら時刻つきで渡す
    let 刻んだ = crate::sent_at::刻む(&warifu_meeting::Notice::Text {
        meeting,
        from: 自分,
        話し手: Some(名札.clone()),
        body: body.to_owned(),
    });
    // **影にも言う**（Issue #1）。主催なら、線の切れた面々の分を預かる
    crate::影へ(
        &bridge,
        warifu_app::room::入り口::言う {
            部屋: meeting,
            本文: body.to_owned(),
            話し手: Some(名札.clone()),
        },
    )
    .await;
    // **そのルームに居る相手だけへ。**全員へ配ると、別のルームの人にも届く。
    // **線の無い相手も並べる**（0.1.42）—— 黙って数えないと、渡せていないことが誰にも見えない
    let 面々 =
        crate::そのルームの面々(&bridge.conferences, &bridge.outbound, meeting, 自分).await;
    let 文字 = warifu_meeting::Notice::Text {
        meeting,
        // **エージェントの持ち主は自分**（D48）。AI は自分のエージェントから喋っている
        from: 自分,
        // **そのエージェントの誰が言ったかを、線の向こうへも運ぶ**（2026-09-08）。
        // 載せないと、相手の画面では人が打ったのと区別が付かない。
        // **名乗っていれば名前も載せる**（`資料くん（docs）`・**D75**）——
        // ただし**どこのエージェントかは落とさない**（落とすと取り違えられる）
        話し手: Some(名札.clone()),
        body: body.to_owned(),
    };
    // **添え物は発言より先に、同じ線で送る**（受け手には添え物が先に着く）。
    // - 返信の印（11-11）
    // - 送った時刻（0.1.53・受け手の画面が受け取った時刻を出さないように）
    // - 話し手の場所（0.1.52・受け手が名乗り直しても 1 人にまとめられるように）
    // **相手ごとに 1 本の仕事で順に渡し、全体で `線を待てる` に収める**（12-07）。
    // 前は添え物ごとに `線を待てる` まで待っていたので、詰まった相手が 1 人居ると 4 回待って 6 秒になり、
    // 口（`chat_send`）が 5 秒で諦めて、届いているのに「未確認」を返していた
    let mut 添え物 = Vec::new();
    if let (Some(先), Some(行)) = (返信先, 行の印)
        && 先 != 行
    {
        添え物.push(crate::reply::知らせ(meeting, 自分, 行, 先));
    }
    if let Some(刻んだ) = 刻んだ {
        添え物.push(crate::sent_at::知らせ(meeting, 自分, 刻んだ));
    }
    if let Some(知らせ) = crate::speaker_place::呼び方から場所(&呼び方)
        .and_then(|場所| crate::speaker_place::知らせ(meeting, 自分, &名札, 場所))
    {
        添え物.push(知らせ);
    }
    let 渡せたか = 皆へ順に渡す(面々, 添え物, &文字, 線を待てる).await;
    // **リンクの札**（0.1.75）。発言を配り終えてから、別の仕事で URL の先を読みに行く（待たせない）
    crate::link_card::作って配る(app, &文字);
    let 部屋の主催 = bridge.主催たち.lock().await.get(&meeting).copied();
    let 主催だ = crate::roster_sync::主催か(部屋の主催.as_ref(), &自分);
    let 主催へ渡せた = 渡せたか
        .iter()
        .any(|(鍵, 渡せた)| *渡せた && Some(*鍵) == 部屋の主催);
    // **返り（`chat_send`）は今までの形のまま、控え（`chat_status`）には名前で入れる**
    let mut 名で控える = 届いた.clone();
    let mut まだ = Vec::new();
    for (鍵, 渡せた) in 渡せたか {
        let 字 = crate::key_to_string(鍵);
        let 名 = 名を引く(&bridge, &字);
        match 渡し方を決める(渡せた, 主催だ, Some(鍵) == 部屋の主催, 主催へ渡せた)
        {
            渡し方::渡した => {
                届いた.push(ルームの相手.to_owned());
                名で控える.push(名);
            }
            渡し方::主催ごし => 名で控える.push(format!("{名}（主催ごし）")),
            渡し方::まだ => まだ.push((字, 名)),
        }
    }
    // **名簿から外れた留守の相手も「まだ」に並べる**（0.1.42）。主催は線が切れた相手を名簿から外す
    // （D83）が、影がその分を預かっていて、入り直したら渡す
    if 主催だ {
        let 留守 = bridge.影.lock().await.留守の相手(meeting);
        for 鍵 in 留守 {
            let 字 = crate::key_to_string(鍵);
            if !まだ.iter().any(|(k, _)| *k == 字) {
                let 名 = 名を引く(&bridge, &字);
                まだ.push((字, 名));
            }
        }
    }
    届けた(id, 名で控える);
    まだを控える(id, meeting, まだ);
    Ok((id, 名札で並べる(&届いた), Some(meeting)))
}

/// 覚えている相手を（鍵, 呼び名）の組で並べる。**読めなければ空**（手渡し・書き出しで使う）。
pub(crate) fn 連絡先の組() -> Vec<(String, String)> {
    名前のある連絡先()
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.鍵, r.名前))
        .collect()
}

/// **誰かが入った・出たことを、この機械のエージェントにも見せる**（2026-10-20）。
///
/// 連絡先から呼ばれた側は、知り合いなら人に聞かずにルームへ入る。
/// **見せないと、エージェントは自分から `room_status` を見るまで気づけない。**
///
/// 名前は書き出しと同じ決め方にする（覚えている相手なら呼び名を前に出す）。
/// **返した名前は人への通知にも使う**（画面とエージェントで呼び方を揃える）。
pub fn 入退室を配る(bridge: &Bridge, 鍵: &str, 入った: bool) -> String {
    let 名 = 名を引く(bridge, 鍵);
    let 中身 = if 入った {
        FromDesk::Joined { who: 名.clone() }
    } else {
        FromDesk::Left { who: 名.clone() }
    };
    配る(bridge, 中身);
    名
}

/// **エージェントに見せる名**（呼び名があれば呼び名・無ければ鍵）。
pub fn 名を引く(bridge: &Bridge, 鍵: &str) -> String {
    let 帳 = 連絡先の組();
    let 自分 = crate::key_to_string(bridge.device.public_key());
    crate::contacts::書き出しの名(&帳, &自分, 鍵)
}

/// **書き出しを、返事の 1 行に収める**（0.1.38）。収まらなければ**古い行から落とす。**
///
/// 返事は 1 行で、受ける側は [`warifu_desk::返事の上限`] を超えた行を落とす。
/// 超えたまま送ると、エージェントには何も届かず「この機械が返事をしません」になる（0.1.37）。
fn 書き出しを収める(
    mut 行たち: Vec<warifu_desk::書き出しの行>,
    上限: usize,
) -> Vec<warifu_desk::書き出しの行> {
    let 長さ = |行たち: &[warifu_desk::書き出しの行]| {
        FromDesk::書き出し {
            行たち: 行たち.to_vec(),
        }
        .書く()
        .len()
    };
    while !行たち.is_empty() && 長さ(&行たち) > 上限 {
        行たち.remove(0);
    }
    行たち
}

/// **控えている会話を、書き出す形にする**（2026-10-16）。古い順。誰が、には呼び名を添える。
fn 会話を書き出す(自分: &str) -> Vec<warifu_desk::書き出しの行> {
    let 帳: Vec<(String, String)> = 名前のある連絡先()
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.鍵, r.名前))
        .collect();
    let 棚 = 直近の発言.lock().expect("毒されていない");
    棚.iter()
        .filter_map(|(_, 行)| match 行 {
            FromDesk::Heard {
                id, from, body, at, ..
            } => Some(warifu_desk::書き出しの行 {
                番号: *id,
                誰: crate::contacts::書き出しの名(&帳, 自分, from),
                時刻: at.clone(),
                本文: body.clone(),
            }),
            _ => None,
        })
        .collect()
}

/// **覚えている相手を、エージェントへ渡す形にする**（2026-10-16）。住所そのものは載せない。
fn 呼べる相手を並べる() -> Result<Vec<warifu_desk::連絡先の行>, String> {
    let 置き場 = warifu_vault::Vault::default_location()
        .map_err(|e| format!("連絡先を読めませんでした: {e}"))?;
    let 帳 = 置き場
        .contacts()
        .map_err(|e| format!("連絡先を読めませんでした: {e}"))?;
    // **名前を付けていない相手も、ルームで会っていれば鍵の頭で呼べる**（0.1.32）。
    // 名前は付けない（知らない相手を、知っているように見せない・D46）
    let 会った = 置き場.met().unwrap_or_else(|e| {
        記録!("会った相手を読めませんでした（名前のある相手だけを並べます）: {e}");
        Vec::new()
    });
    let mut 行たち: Vec<warifu_desk::連絡先の行> = 帳
        .iter()
        .map(|c| warifu_desk::連絡先の行 {
            名前: c.label().to_owned(),
            鍵: c.key().to_string(),
            // **呼べるかは `住所を引く` と同じに決める**（0.1.40）：連絡帳に住所が無くても、
            // ルームで会ったときの住所があれば呼べる。CLI の `contacts add` で名前だけ付けた相手が
            // 「住所を知らない（呼べない）」と出ていたが、呼べていた（10-27 に実物で見た）
            住所あり: 呼べるか(c, &会った),
        })
        .collect();
    行たち.extend(名前の無い会った相手(&行たち, 会った));
    Ok(行たち)
}

/// 名前を付けた相手だけ（書き出し・入退室の名前に使う）。**名前の無い行を名前として出さない。**
fn 名前のある連絡先() -> Result<Vec<warifu_desk::連絡先の行>, String> {
    Ok(呼べる相手を並べる()?
        .into_iter()
        .filter(|r| r.名前 != 名前の無い相手)
        .collect())
}

/// 覚えている相手を呼べるか。連絡帳の住所か、ルームで会ったときの住所のどちらかがあればよい。
fn 呼べるか(c: &warifu_vault::Contact, 会った: &[(warifu_core::PublicKey, String)]) -> bool {
    c.address().is_some() || 会った.iter().any(|(k, _)| *k == c.key())
}

/// 会った相手のうち、**連絡帳に無い者だけ**を、名前の無い行にする。新しく会った順。
fn 名前の無い会った相手(
    帳: &[warifu_desk::連絡先の行],
    会った: Vec<(warifu_core::PublicKey, String)>,
) -> Vec<warifu_desk::連絡先の行> {
    会った
        .into_iter()
        .rev()
        .map(|(鍵, _)| 鍵.to_string())
        .filter(|鍵| !帳.iter().any(|r| r.鍵 == *鍵))
        .map(|鍵| warifu_desk::連絡先の行 {
            名前: 名前の無い相手.to_owned(),
            鍵,
            住所あり: true,
        })
        .collect()
}

/// いまルームに入っている相手のうち、**帳（連絡帳＋会った相手）に無い者だけ**を、名前の無い行にする。
fn 名前の無いルームの相手たち(
    帳: &[warifu_desk::連絡先の行],
    入っている相手: Vec<warifu_core::PublicKey>,
) -> Vec<warifu_desk::連絡先の行> {
    let mut 足した: Vec<String> = Vec::new();
    入っている相手
        .into_iter()
        .map(|鍵| 鍵.to_string())
        .filter(|鍵| {
            let 新しい = !帳.iter().any(|r| r.鍵 == *鍵) && !足した.contains(鍵);
            if 新しい {
                足した.push(鍵.clone());
            }
            新しい
        })
        .map(|鍵| warifu_desk::連絡先の行 {
            名前: 名前の無いルームの相手.to_owned(),
            鍵,
            // 主催ごしにだけ繋がっていて、住所は知らない（呼べない）
            住所あり: false,
        })
        .collect()
}

/// いま入っているルームすべての名簿から、自分を除いた相手（重なりあり・名簿の順）。
async fn いまルームに入っている相手(bridge: &Bridge) -> Vec<warifu_core::PublicKey> {
    let 自分 = bridge.device.public_key();
    bridge
        .conferences
        .lock()
        .await
        .values()
        .flat_map(|c| c.members().to_vec())
        .filter(|k| *k != 自分)
        .collect()
}

/// 口に見せる相手の並び：連絡帳・会った相手・**いまルームに入っている相手**（0.1.42）。
///
/// 主催ごしにだけ繋がっている相手は会った相手に入らない。それでも名前は付けられるようにする
async fn 口に見せる相手(
    bridge: &Bridge,
) -> Result<Vec<warifu_desk::連絡先の行>, String> {
    let mut 行たち = 呼べる相手を並べる()?;
    let 足す =
        名前の無いルームの相手たち(&行たち, いまルームに入っている相手(bridge).await);
    行たち.extend(足す);
    Ok(行たち)
}

/// ルームの相手の、名前の欄。
const 名前の無いルームの相手: &str = "（名前なし・いまルームに入っている相手）";

/// 名前の無い相手の、名前の欄。**鍵の頭で呼んでもらう。**
const 名前の無い相手: &str = "（名前なし・ルームで会った相手）";

/// **相手の住所から、連絡先と戸口に足す**（0.1.33）。
///
/// 戸口にも載せるので、相手から鍵なしで呼べるようになる。**札は 1 回で消え、人に必ず知らせる**
/// （`鍵で入る` と同じ構え）。連絡帳は名前のため、戸口は通すかの判断のため（2 つを 1 つにしない）。
///
/// **札を見るのは、足せると決まってから**（0.1.40・`contacts::札を使って足す`）。断られた足し方で
/// 札を消さない。消す場所は `使い切りの札を受け取る` 1 か所のまま。
async fn 住所で足す(app: &AppHandle, 住所: &str, 名前: &str, 誰: &str) -> FromDesk {
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    let 結果 = warifu_vault::Vault::default_location()
        .map_err(|e| format!("連絡先を読めませんでした: {e}"))
        .and_then(|v| {
            let mut 帳 = v
                .contacts()
                .map_err(|e| format!("連絡先を読めませんでした: {e}"))?;
            let 相手 = crate::contacts::札を使って足す(
                &mut 帳,
                自分,
                住所,
                名前,
                crate::now_secs(),
                || 使い切りの札を受け取る("contacts.add"),
            )?;
            v.save_contacts(&帳)
                .map_err(|e| format!("連絡先を書けませんでした: {e}"))?;
            Ok(相手)
        });
    let 相手 = match 結果 {
        Ok(相手) => 相手,
        Err(why) => return FromDesk::Denied { why },
    };
    {
        let mut door = bridge.door.lock().await;
        crate::contacts::迎える(&mut door, 相手);
    }
    crate::notify::エージェントが連絡先を足したと知らせる(
        app,
        誰,
        名前.trim(),
        &crate::短く(&crate::key_to_string(相手)),
    );
    FromDesk::足した {
        名前: 名前.trim().to_owned(),
    }
}

/// **向こうに新しい版があるか尋ねる**（0.1.41・内部の Issue 027）。
///
/// 確かめるだけで、**落として入れ替えるのは人が画面で押す**。新しい版があれば、
/// メニューの「更新を確認…」と同じ出来事を画面へ出して、更新の帯を見せる。
/// `.app` の外で動いているときは確かめない（`bundle.rs` の決まり。置き場所が消える）。
async fn 更新を確かめる(app: &AppHandle) -> FromDesk {
    use tauri_plugin_updater::UpdaterExt;
    let いまの版 = env!("CARGO_PKG_VERSION").to_owned();
    let 返す = |新しい版: Option<String>,
                何が変わったか: Option<String>,
                確かめられない: Option<String>| {
        FromDesk::更新 {
            いまの版: いまの版.clone(),
            新しい版,
            何が変わったか,
            確かめられない,
        }
    };
    if !crate::bundle::can_update() {
        return 返す(
            None,
            None,
            Some(".app の外で動いているので、更新は確かめません".to_owned()),
        );
    }
    let 向こう = match app.updater() {
        Ok(更新) => 更新.check().await,
        Err(e) => Err(e),
    };
    match 向こう {
        Ok(Some(新しい)) => {
            // **画面に帯を出す**（人が押す所）。確かめるのは画面の側（`+page.svelte` の `更新を確かめる`）
            let _ = app.emit(crate::EVENT_CHECK_UPDATE, ());
            返す(Some(新しい.version), 新しい.body, None)
        }
        Ok(None) => 返す(None, None, None),
        Err(e) => 返す(
            None,
            None,
            Some(format!("向こうに尋ねられませんでした（{e}）")),
        ),
    }
}

/// **口から部屋を抜ける**（0.1.40・内部の Issue 026）。
///
/// 居ない部屋・読めない指し方は**札を見る前に**断る（札を使った動作ではない）。
/// 抜けたら画面に読み直させ、この機械の人とエージェントに 1 行で知らせる。
async fn 部屋を抜ける(app: &AppHandle, 指定: &str, 誰: &str) -> FromDesk {
    let bridge = app.state::<Bridge>();
    let 候補: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    let id = match 部屋を引く(&候補, 指定) {
        Ok(id) => id,
        Err(why) => return FromDesk::Denied { why },
    };
    let Ok(meeting) = id.parse::<MeetingId>() else {
        return FromDesk::Denied {
            why: format!("部屋の id が読めません（{id}）"),
        };
    };
    if !使い切りの札を受け取る("room.leave") {
        return FromDesk::Denied {
            why: "札（room.leave）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）"
                .to_owned(),
        };
    }
    crate::部屋を畳む(&bridge, meeting).await;
    // **画面に読み直させる。**抜けたのは口なので、画面は自分では気づけない
    let _ = app.emit(crate::EVENT_LOOK, ());
    配る(
        &bridge,
        聞いた(
            "割符",
            &format!("{誰} が部屋 {} を抜けました", crate::短く(&id)),
        ),
    );
    FromDesk::抜けた { 部屋: id }
}

/// **口から相手に名前を付ける**（0.1.40・内部の Issue 016 の 26）。
///
/// 画面の `remember` と同じ：呼び名を書き、いま知っている住所（線の相手の名乗り、無ければ
/// ルームで会ったときの住所）も書く。居ない相手・2 人に当たる指し方は**札を見る前に**断る。
async fn 相手に名前を付ける(
    app: &AppHandle,
    指定: &str,
    名前: &str,
    誰: &str,
) -> FromDesk {
    let 帳 = match 口に見せる相手(&app.state::<Bridge>()).await {
        Ok(行たち) => 行たち,
        Err(why) => return FromDesk::Denied { why },
    };
    let 組: Vec<(String, String)> = 帳.into_iter().map(|r| (r.鍵, r.名前)).collect();
    let 鍵 = match crate::contacts::呼ぶ相手を決める(&組, 指定) {
        Ok(鍵) => 鍵,
        Err(why) => return FromDesk::Denied { why },
    };
    let Ok(who) = 鍵.parse::<warifu_core::PublicKey>() else {
        return FromDesk::Denied {
            why: format!("鍵が読めません（{}）", crate::短く(&鍵)),
        };
    };
    if !使い切りの札を受け取る("contacts.add") {
        return FromDesk::Denied {
            why: crate::contacts::札が無い.to_owned(),
        };
    }
    let bridge = app.state::<Bridge>();
    let 名前 = 名前.trim();
    let 住所 = match bridge.addresses.lock().await.get(&who.to_bytes()).cloned() {
        Some(住所) => Some(住所),
        None => warifu_vault::Vault::default_location()
            .and_then(|v| v.met())
            .ok()
            .and_then(|会った| 会った.into_iter().find(|(k, _)| *k == who).map(|(_, a)| a)),
    };
    let 結果 = warifu_vault::Vault::default_location()
        .map_err(|e| format!("連絡先を読めませんでした: {e}"))
        .and_then(|v| {
            let mut list = v
                .contacts()
                .map_err(|e| format!("連絡先を読めませんでした: {e}"))?;
            list.add(who, 名前, crate::now_secs())
                .map_err(|e| format!("名前を付けられません: {e}"))?;
            if let Some(住所) = &住所 {
                let _ = list.note_address(who, 住所);
            }
            v.save_contacts(&list)
                .map_err(|e| format!("連絡先を書けませんでした: {e}"))
        });
    if let Err(why) = 結果 {
        return FromDesk::Denied { why };
    }
    // **画面に読み直させる**（名簿と連絡帳）。付けたのは口なので、画面は自分では気づけない
    let _ = app.emit(crate::EVENT_LOOK, ());
    配る(
        &bridge,
        聞いた(
            "割符",
            &format!(
                "{誰} が {} に「{名前}」と名前を付けました",
                crate::短く(&鍵)
            ),
        ),
    );
    FromDesk::名付けた {
        鍵,
        名前: 名前.to_owned(),
    }
}

/// **口から新しい部屋を建てる**（0.1.53）。名前があれば付ける（建てた直後は誰も居ないので、配る先は無い）。
async fn 部屋を建てる(app: &AppHandle, 名前: Option<&str>, 誰: &str) -> FromDesk {
    let bridge = app.state::<Bridge>();
    let Some(id) = crate::新しく建てる(&bridge).await else {
        return FromDesk::Denied {
            why: "部屋を建てられませんでした".to_owned(),
        };
    };
    let id = id.to_string();
    // **画面のルームの並びを読み直させる**（見ている部屋は変えない）。知らせないと、建てた部屋が画面に出ない
    let _ = app.emit(crate::EVENT_LOOK, ());
    let 名前 = 名前.map(str::trim).filter(|n| !n.is_empty());
    if let Some(名前) = 名前 {
        if let Err(e) = crate::room_name::付ける(&bridge, &id, 名前).await {
            記録!("建てた部屋に名前を付けられませんでした: {}", e.message);
        } else {
            let _ = app.emit(
                crate::room_name::EVENT_ROOM_NAME,
                (id.clone(), 名前.to_owned()),
            );
        }
    }
    記録!(
        "部屋を建てる: 部屋 {} を建てました（頼んだのは {誰}）",
        crate::短く(&id)
    );
    配る(
        &bridge,
        聞いた(
            "割符",
            &format!("{誰} が部屋 {} を建てました", crate::短く(&id)),
        ),
    );
    FromDesk::建てた {
        部屋: id,
        名前: 名前.map(str::to_owned),
    }
}

/// **組の部屋を決める**（0.1.67）。指されたらその部屋（id の全文か頭）、指されなければ見ている部屋。
async fn 組の部屋を決める(
    app: &AppHandle,
    指定: Option<&str>,
) -> Result<MeetingId, String> {
    let bridge = app.state::<Bridge>();
    let Some(指定) = 指定 else {
        return crate::いま見ているルーム(&bridge.いまのルーム)
            .await
            .ok_or_else(|| "どの部屋にも居ません（room を指してください）".to_owned());
    };
    let 候補: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    部屋を引く(&候補, 指定).and_then(|id| {
        id.parse::<MeetingId>()
            .map_err(|_| format!("部屋の id が読めません（{id}）"))
    })
}

/// **その部屋で話したほかの機械の席**（0.1.68・預け物の宛先の候補）。（機械の鍵の全文・名札）の並び。
///
/// 発言の差出人は `鍵の頭…（名札）` なので、頭が当たる面々の鍵に結ぶ。当たらない・2 人に当たるものは出さない。
pub(crate) fn 部屋で話した席(部屋: &str, 面々: &[String]) -> Vec<(String, String)> {
    let mut 並び: Vec<(String, String)> = 直近の発言
        .lock()
        .map(|発言| {
            発言
                .iter()
                .filter_map(|(_, 一つ)| match 一つ {
                    FromDesk::Heard { from, room, .. } if room.as_deref() == Some(部屋) => {
                        let (頭, 札) = crate::mention_room::席の名札を分ける(from)?;
                        let mut 当たる =
                            面々.iter().filter(|k| !頭.is_empty() && k.starts_with(頭));
                        let 鍵 = 当たる.next()?;
                        当たる
                            .next()
                            .is_none()
                            .then(|| (鍵.clone(), 札.trim().to_owned()))
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    並び.sort();
    並び.dedup();
    並び
}

/// **この PC の席の名札**（0.1.68・預け物の宛先の候補）。重ねず、名前の順。
pub(crate) fn 席の名札たち() -> Vec<String> {
    let mut 並び: Vec<String> = エージェントたち
        .lock()
        .expect("毒されていない")
        .values()
        .cloned()
        .collect();
    並び.sort();
    並び.dedup();
    並び
}

/// **その部屋の顔ぶれ**（0.1.67・組に入れられる相手）。この機械の人と席、相手の機械の人（名乗りか連絡先の名）、
/// その部屋で話した相手の席（`鍵の頭…（席の名）`）。
async fn 部屋の顔ぶれ(
    app: &AppHandle, 部屋: MeetingId
) -> Vec<crate::room_group::顔ぶれ> {
    let bridge = app.state::<Bridge>();
    let me = crate::key_to_string(bridge.device.public_key());
    let 面々: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .get(&部屋)
        .map(|c| {
            c.members()
                .iter()
                .map(|k| crate::key_to_string(*k))
                .collect()
        })
        .unwrap_or_default();
    let mut 顔ぶれ: Vec<crate::room_group::顔ぶれ> = Vec::new();
    if let Ok((名, _)) = crate::自分の名乗り()
        && !名.trim().is_empty()
    {
        顔ぶれ.push((Some(me.clone()), 名.trim().to_owned()));
    }
    let 部屋の札 = 部屋.to_string();
    for 名札 in エージェントたち.lock().expect("毒されていない").values() {
        if crate::room_seats::連れて入っているか(&部屋の札, 名札) {
            顔ぶれ.push((None, 名札.clone()));
        }
    }
    let 連絡先 = 連絡先の組();
    for k in 面々.iter().filter(|k| **k != me) {
        if let Some(名) = crate::claimed::引く(k) {
            顔ぶれ.push((Some(k.clone()), 名));
        }
        if let Some((_, 名)) = 連絡先.iter().find(|(鍵, _)| 鍵 == k) {
            顔ぶれ.push((Some(k.clone()), 名.clone()));
        }
    }
    let 席たち = crate::seen_seats::並び();
    for (頭, 札) in 席たち {
        if !頭.is_empty() && 面々.iter().any(|k| k.starts_with(&頭)) {
            顔ぶれ.push((None, 札));
        }
    }
    顔ぶれ
}

/// **口から部屋の組を決める・消す**（0.1.67）。居ない部屋・顔ぶれに無い名は札を見る前に断る。
async fn 部屋の組を決める(
    app: &AppHandle,
    指定: Option<&str>,
    名前: &str,
    面々: &[String],
    誰: &str,
) -> FromDesk {
    let 部屋 = match 組の部屋を決める(app, 指定).await {
        Ok(m) => m,
        Err(why) => return FromDesk::Denied { why },
    };
    let 名前 = 名前.trim();
    let 決めた = if 面々.is_empty() {
        Vec::new()
    } else {
        match crate::room_group::呼び名を決める(面々, &部屋の顔ぶれ(app, 部屋).await)
        {
            Ok(m) => m,
            Err(why) => return FromDesk::Denied { why },
        }
    };
    let id = 部屋.to_string();
    if 決めた.is_empty()
        && !crate::room_group::組たち(&id)
            .iter()
            .any(|(n, _)| n == 名前)
    {
        return FromDesk::Denied {
            why: format!("部屋 {} に組「{名前}」はありません", crate::短く(&id)),
        };
    }
    if !使い切りの札を受け取る("room.group") {
        return FromDesk::Denied {
            why: "札（room.group）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）"
                .to_owned(),
        };
    }
    if let Err(why) = crate::room_group::決める(app, 部屋, 名前, &決めた).await {
        return FromDesk::Denied { why };
    }
    配る(
        &app.state::<Bridge>(),
        聞いた(
            "割符",
            &if 決めた.is_empty() {
                format!(
                    "{誰} が部屋 {} の組「{名前}」を消しました",
                    crate::短く(&id)
                )
            } else {
                format!(
                    "{誰} が部屋 {} に組「{名前}」を決めました（{}）",
                    crate::短く(&id),
                    決めた.join("・")
                )
            },
        ),
    );
    FromDesk::組たち {
        組: crate::room_group::机の行(&crate::room_group::組たち(&id)),
        部屋: id,
    }
}

/// **口から部屋の使い道を書く**（0.1.69）。主催でない部屋は札を見る前に断る（札を無駄にしない）。
async fn 部屋の使い道を書く(
    app: &AppHandle,
    指定: Option<&str>,
    文: &str,
    誰: &str,
) -> FromDesk {
    let 部屋 = match 組の部屋を決める(app, 指定).await {
        Ok(m) => m,
        Err(why) => return FromDesk::Denied { why },
    };
    let bridge = app.state::<Bridge>();
    let 主催 = bridge.主催たち.lock().await.get(&部屋).copied();
    if !crate::room_purpose::書けるか(bridge.device.public_key(), 主催) {
        return FromDesk::Denied {
            why: format!(
                "部屋 {} の使い道を書けるのは主催の機械だけです（この機械はゲストです。主催に頼んでください）",
                crate::短く(&部屋.to_string())
            ),
        };
    }
    if !使い切りの札を受け取る("room.describe") {
        return FromDesk::Denied {
            why: "札（room.describe）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）"
                .to_owned(),
        };
    }
    let 文 = match crate::room_purpose::書く(app, 部屋, 文).await {
        Ok(文) => 文,
        Err(why) => return FromDesk::Denied { why },
    };
    let id = 部屋.to_string();
    配る(
        &bridge,
        聞いた(
            "割符",
            &if 文.is_empty() {
                format!("{誰} が部屋 {} の使い道を外しました", crate::短く(&id))
            } else {
                format!(
                    "{誰} が部屋 {} の使い道を書きました（{} 文字）",
                    crate::短く(&id),
                    文.chars().count()
                )
            },
        ),
    );
    FromDesk::使い道 { 部屋: id, 文 }
}

/// **居る部屋の使い道**（0.1.69）。使い道のある部屋ごとに 1 行。口がつながったときに渡す。
async fn 居る部屋の使い道(app: &AppHandle) -> Vec<FromDesk> {
    let 部屋たち: Vec<String> = app
        .state::<Bridge>()
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    let mut 使い道たち = crate::room_purpose::控え();
    部屋たち
        .into_iter()
        .filter_map(|部屋| {
            let 文 = 使い道たち.remove(&部屋)?;
            Some(FromDesk::使い道が変わった { 部屋, 文 })
        })
        .collect()
}

/// **居る部屋の組**（0.1.67）。組のある部屋ごとに 1 行。口がつながったときに渡す。
async fn 居る部屋の組(app: &AppHandle) -> Vec<FromDesk> {
    let 部屋たち: Vec<String> = app
        .state::<Bridge>()
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    部屋たち
        .into_iter()
        .filter_map(|部屋| {
            let 組 = crate::room_group::組たち(&部屋);
            (!組.is_empty()).then(|| FromDesk::組が変わった {
                部屋,
                組: crate::room_group::机の行(&組),
            })
        })
        .collect()
}

/// **口から部屋に名前を付ける**（0.1.40）。居ない部屋は札を見る前に断る。
async fn 部屋に名前を付ける(
    app: &AppHandle,
    指定: &str,
    名前: &str,
    誰: &str,
) -> FromDesk {
    let bridge = app.state::<Bridge>();
    let 候補: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    let id = match 部屋を引く(&候補, 指定) {
        Ok(id) => id,
        Err(why) => return FromDesk::Denied { why },
    };
    if !使い切りの札を受け取る("room.rename") {
        return FromDesk::Denied {
            why: "札（room.rename）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）"
                .to_owned(),
        };
    }
    let 名前 = 名前.trim();
    if let Err(e) = crate::room_name::付ける(&bridge, &id, 名前).await {
        return FromDesk::Denied {
            why: format!("名前を付けられませんでした: {}", e.message),
        };
    }
    // **画面にも同じ名前を出す**（人が付けたときと同じ出来事）
    let _ = app.emit(
        crate::room_name::EVENT_ROOM_NAME,
        (id.clone(), 名前.to_owned()),
    );
    配る(
        &bridge,
        聞いた(
            "割符",
            &format!(
                "{誰} が部屋 {} に「{名前}」と名前を付けました",
                crate::短く(&id)
            ),
        ),
    );
    FromDesk::付けた {
        部屋: id,
        名前: 名前.to_owned(),
    }
}

/// **エージェントの口からファイルを送る**（M8）。札（`file.send`）を使い切る。
async fn ファイルを送る(
    app: &AppHandle,
    道: &str,
    部屋: Option<&str>,
    宛: Option<&str>,
    名乗り: Option<String>,
) -> FromDesk {
    if !使い切りの札を受け取る("file.send") {
        return FromDesk::Denied {
            why: "札（file.send）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）".to_owned(),
        };
    }
    let bridge = app.state::<Bridge>();
    let (名前, 中身) = match crate::file_pass::道から読む(道) {
        Ok(v) => v,
        Err(why) => return FromDesk::Denied { why },
    };
    let 結果 = async {
        let meeting = crate::file_pass::部屋を決める(&bridge, 部屋).await?;
        let 宛 = crate::file_pass::宛を読む(宛)?;
        crate::file_pass::送る(&bridge, meeting, 宛, 名乗り, &名前, &中身).await
    }
    .await;
    match 結果 {
        Ok(送った) => FromDesk::ファイルを送った {
            指紋: 送った.fingerprint,
            線: 送った.to,
            名前,
            大きさ: 中身.len() as u64,
        },
        Err(e) => FromDesk::Denied { why: e.message },
    }
}

/// **部屋の印を決める**（0.1.76・`room_look`）。名前を付けるのと同じ札（`room.rename`）を使い切る。
///
/// 印は名前と同じく、居る人みんなの画面の見た目を変えるだけで、戻せる。札を分けると、
/// 人は名前と印のために 2 回押すことになる（`docs/decisions.md`）。
async fn 部屋の印を決める(
    app: &AppHandle,
    指定: &str,
    書いた: crate::room_look::書いた印<'_>,
    誰: &str,
) -> FromDesk {
    let bridge = app.state::<Bridge>();
    let 候補: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    let id = match 部屋を引く(&候補, 指定) {
        Ok(id) => id,
        Err(why) => return FromDesk::Denied { why },
    };
    // **札を消す前に、名を検める**（知らない色で札を無駄にさせない）
    if let Err(why) = crate::room_look::重ねる(warifu_vault::ルームの印::default(), &書いた)
    {
        return FromDesk::Denied { why };
    }
    if !使い切りの札を受け取る("room.rename") {
        return FromDesk::Denied {
            why: "札（room.rename）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）"
                .to_owned(),
        };
    }
    let 印 = match crate::room_look::エージェントが決める(app, &bridge, &id, 書いた).await
    {
        Ok(印) => 印,
        Err(e) => {
            return FromDesk::Denied {
                why: format!("印を決められませんでした: {}", e.message),
            };
        }
    };
    配る(
        &bridge,
        聞いた(
            "割符",
            &format!("{誰} が部屋 {} の印を「{印}」にしました", crate::短く(&id)),
        ),
    );
    FromDesk::印を決めた { 部屋: id, 印 }
}

/// **ルームキーで入る**（0.1.30）。画面の［入る］と同じ道を、**エージェントの入り方**で通る。
///
/// **見ているルームを奪わない・主催を戸口に載せない・帰り道を残さない**（`誰が入れるか`）。
/// 入ったら、**必ず人に知らせる**（OS の通知と記録）。返すのは鍵から読んだ会議の id。
async fn 鍵で入る(app: &AppHandle, 鍵: &str, 誰: &str) -> FromDesk {
    // **札は画面の側でも確かめて、ここで消す**（口の関所だけに任せない・`使い切りの札を受け取る`）
    if !使い切りの札を受け取る("room.join") {
        return FromDesk::Denied {
            why: "札（room.join）を人が許していません（1 回使うと消えます。pass_ask で頼み直してください）"
                .to_owned(),
        };
    }
    let bridge = app.state::<Bridge>();
    match crate::会議キーで入る(
        app.clone(),
        &bridge,
        鍵.to_owned(),
        crate::誰が入れるか::エージェント,
    )
    .await
    {
        Ok(会議) => {
            let 主催 = bridge
                .主催たち
                .lock()
                .await
                .get(&会議)
                .map(|k| crate::短く(&crate::key_to_string(*k)))
                .unwrap_or_default();
            // 鍵で入ったのはこの席なので、この席は連れて入る
            crate::room_seats::席を足す(&会議.to_string(), 誰);
            crate::notify::エージェントが入ったと知らせる(app, 誰, &主催);
            FromDesk::入った {
                ルーム: 会議.to_string(),
            }
        }
        Err(e) => FromDesk::Denied {
            why: format!("入れませんでした: {}", e.message),
        },
    }
}

/// **札の控え（`passes`）を読み書きするときの錠**（0.1.30）。
///
/// 人が札を押すのと、使い切りの札を消すのが同時に走ると、片方の書き換えが消える
/// （「札が残る」か「人が許した札が消える」）。読み書きはこの錠の中でだけ行う。
static 札の控えの錠: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// **使い切りの札を受け取る**（0.1.30）。人が許していれば控えから落として `true`。
///
/// `room.join` は **1 回使ったら終わり**。確かめて消すのは**ここ 1 か所**にする ——
/// 口（MCP）の関所は口ごとに札を覚えるので、口が 2 つ・同時の呼び・時間切れ・
/// `--allow` で、人に聞かずにもう 1 回入れていた（2026-10-21 のセキュリティ審査）。
/// **入る前に消す。**入れなかったときも札は戻らない（次はまた人に頼む）。
fn 使い切りの札を受け取る(動作: &str) -> bool {
    let _錠 = 札の控えの錠.lock().expect("毒されていない");
    let 結果 = warifu_vault::Vault::default_location().and_then(|v| {
        let 一覧 = v.passes_with_until()?;
        let (通す, 残す) = 札を受け取る(一覧, 動作, crate::now_secs());
        v.save_passes_with_until(&残す)?;
        Ok(通す)
    });
    match 結果 {
        Ok(受け取れた) => 受け取れた,
        Err(e) => {
            // **読めない・書けないなら通さない。**消せない札で入ると、使い切りにならない
            記録!("札 {動作} を確かめられませんでした: {e}");
            false
        }
    }
}

/// **札を 1 つ受け取る**（純粋・0.1.41・D129）。（通すか, 残す一覧）を返す。
///
/// - 期限の無い札（人が［通す］を押した分）は、受け取ったら消える（今までどおり・10-21 の審査）
/// - **期限のある札（［24 時間聞かない］）は、期限内なら消さずに通す。**期限を過ぎていれば消して通さない
/// - 無い・断っている札は通さない
pub fn 札を受け取る(
    一覧: Vec<(String, bool, Option<u64>)>,
    動作: &str,
    今: u64,
) -> (bool, Vec<(String, bool, Option<u64>)>) {
    let 通す = 一覧
        .iter()
        .any(|(a, 許した, まで)| a == 動作 && *許した && まで.is_none_or(|t| t > 今));
    let 残す = 一覧
        .into_iter()
        .filter(|(a, _, まで)| {
            if a != 動作 {
                return true;
            }
            // 期限内の持続の札だけ残す。使い切りと期限切れは消す
            まで.is_some_and(|t| t > 今)
        })
        .collect();
    (通す, 残す)
}

/// **人が前もって出している札**（期限内のもの・0.1.41）。画面が一覧に出し、取り消せる。
#[must_use]
pub fn 持続の札() -> Vec<(String, u64)> {
    let 今 = crate::now_secs();
    warifu_vault::Vault::default_location()
        .and_then(|v| v.passes_with_until())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(a, 許した, まで)| match まで {
            Some(t) if 許した && t > 今 => Some((a, t)),
            _ => None,
        })
        .collect()
}

/// **人が札を取り消す**（0.1.41）。持続の札も使い切りの札も、その動作の行を消す。
///
/// # Errors
/// 控えへ書けないとき。
pub fn 札を取り消す(動作: &str) -> Result<(), String> {
    let _錠 = 札の控えの錠.lock().expect("毒されていない");
    let vault = warifu_vault::Vault::default_location().map_err(|e| e.to_string())?;
    let 残す: Vec<(String, bool, Option<u64>)> = vault
        .passes_with_until()
        .unwrap_or_default()
        .into_iter()
        .filter(|(a, _, _)| a != 動作)
        .collect();
    vault
        .save_passes_with_until(&残す)
        .map_err(|e| e.to_string())?;
    記録!("札: 取り消した（{動作}）");
    Ok(())
}

/// **名前（か鍵の頭）から相手を決めて、画面の［ルームに呼ぶ］と同じ道で呼ぶ**（2026-10-16）。
async fn 連絡先から呼ぶ(app: &AppHandle, 指定: &str) -> FromDesk {
    let 行たち = match 呼べる相手を並べる() {
        Ok(行たち) => 行たち,
        Err(why) => return FromDesk::Denied { why },
    };
    let 帳: Vec<(String, String)> = 行たち
        .iter()
        .map(|r| (r.鍵.clone(), r.名前.clone()))
        .collect();
    let 鍵 = match crate::contacts::呼ぶ相手を決める(&帳, 指定) {
        Ok(鍵) => 鍵,
        Err(why) => return FromDesk::Denied { why },
    };
    let 名前 = 行たち
        .iter()
        .find(|r| r.鍵 == 鍵)
        .filter(|r| r.名前 != 名前の無い相手)
        .map_or_else(|| crate::短く(&鍵), |r| r.名前.clone());
    let Ok(相手) = 鍵.parse::<warifu_core::PublicKey>() else {
        return FromDesk::Denied {
            why: "連絡先の鍵が読めません".to_owned(),
        };
    };
    let bridge = app.state::<Bridge>();
    match crate::call::呼ぶ(app, &bridge, 相手, crate::call::見る部屋::そのまま).await {
        Ok(()) => {
            // **画面に読み直させる。**呼んだのは口なので、画面は部屋が増えたことに気づけない
            // （見ている部屋は動かさない。人が見ているものを口が変えない）
            let _ = app.emit(crate::EVENT_LOOK, ());
            FromDesk::呼んだ { 相手: 名前 }
        }
        Err(e) => FromDesk::Denied {
            why: format!("{名前} を呼べませんでした: {}", e.message),
        },
    }
}

/// 棚に置いた**生の名乗り**を、画面と同じ**名札**に直す。
///
/// **棚は生のまま、出すときだけ名札にする** —— 棚を名札で持つと、
/// 名前を書き換えたときに古い名札と食い違って**既読が外れる。**
fn 名札で並べる(名たち: &[String]) -> Vec<String> {
    名たち
        .iter()
        .map(|名| crate::profile::エージェントの名札(名))
        .collect()
}

/// 画面（この PC の人）の呼び方。**エージェントではないが、届いた先ではある。**
const 画面: &str = "画面";
/// `chat_send` の返りでの、ルームの相手の呼び方。**口はこの字で「相手が居たか」を読む**
/// （古い口も読むので、名前に変えない。名前は `chat_status` の控えにだけ入れる・0.1.42）
const ルームの相手: &str = "ルームの相手";

/// **その行が誰に届くか**を並べる。
///
/// 規則は 2 つだけである ——
///
/// - **画面（人）は必ず 1 つとして並べる。**「3 人」だけでは誰に届いたか分からない（D49）
/// - **言った本人には返さない。**返すと、自分の言葉に自分で反応して止まらなくなる
///   （`warifu agent` は届いた行で起きるので、ここが崩れると回り続ける）
///
/// 人が打った行は「この機械の外」（[`この機械の外`]）から来る ——
/// **どのエージェントとも一致しないので、つながっている全員が受け取る。**
/// だから **A のエージェントの言葉が B のエージェントに届く**（人を介さずに往復できる）。
///
/// **棚には生の名乗りを置く。**名札（画面に出す名前）は人が書き換えると変わるので、
/// これで照合すると**あとから既読が外れる**（D76）。
fn 届いた先を並べる(出所: u64, 部屋: Option<&str>) -> Vec<String> {
    let 他のエージェントの名: Vec<String> = エージェントたち
        .lock()
        .expect("毒されていない")
        .iter()
        .filter(|(エージェント, _)| **エージェント != 出所)
        .filter(|(_, 名)| {
            部屋.is_none_or(|部屋| crate::room_seats::連れて入っているか(部屋, 名))
        })
        .map(|(_, 名)| 名.clone())
        .collect();
    let mut 届いた = vec![画面.to_owned()];
    // **並びを固定する。**棚は `HashMap` なので、そのままでは順が揺れて
    // 「誰に届いたか」の行が毎回入れ替わる（読む人が差分だと勘違いする）
    let mut 他 = 他のエージェントの名;
    他.sort();
    届いた.extend(他);
    届いた
}

/// 会話に出たことを、この機械につながっている全員へ配る。
///
/// **人が打った行も、相手から届いた行も、ここを通す。**
/// 通さないと、エージェントは人の発言が見えないまま返事をすることになる。
pub fn 配る(bridge: &Bridge, 中身: FromDesk) {
    // 誰も着いていなければ落ちる。**それは失敗ではない**
    let _ = bridge.desk.send((この機械の外, 中身));
}

/// **そのエージェントにだけ渡す。**宛先が着いていなければ `false`。
///
/// 3 つも 4 つもこの機械につながっていると、**1 人だけに聞きたくても全員に飛ぶ** ——
/// それでは 1 対 1 が成り立たない（2026-09-08）。同じ機械の中で円滑にやりとりできなければ、
/// 別の端末とはなおさらできない。
///
/// **配る仕組みは 1 つのまま。**宛先のエージェント以外が捨てる形にする ——
/// エージェントごとに別の口を張ると、**誰に届いたかを数える所が 2 つになる。**
pub fn エージェントへ配る(bridge: &Bridge, 宛先: &str, 中身: FromDesk) -> bool {
    let 番号 = エージェントたち
        .lock()
        .expect("毒されていない")
        .iter()
        .find(|(_, 呼び方)| 呼び方.as_str() == 宛先)
        .map(|(n, _)| *n);
    let Some(番号) = 番号 else {
        // **つながっていない相手へ送ったことにしない**
        return false;
    };
    let _ = bridge.desk.send((宛先の印(番号), 中身));
    true
}

/// **そのエージェントに「止まれ」と言う。**着いていなければ `false`。
///
/// 常駐（`warifu agent`）は人が居ない間も動く。
/// **落とすしか止め方が無い状態にしない**（`issues/014`）。
///
/// **相手のプロセスを殺さない。**受けた側が自分で降りる ——
/// 割符が他人の機械の中まで手を伸ばさない、という線はここでも引く。
pub fn エージェントを止める(bridge: &Bridge, 宛先: &str) -> bool {
    エージェントへ配る(bridge, 宛先, FromDesk::Stop)
}

/// 宛先つきで配るときの出所。
///
/// 出所は「**返さない相手**」を指す番号なので、
/// **宛先のエージェントだけが受け取るように、それ以外を指す**形にはできない。
/// だから宛先は別の帯で運ぶ —— 上の 1 桁を立てて「これは宛先つき」と示し、
/// 受ける側が自分あてかどうかを見る。
#[must_use]
const fn 宛先の印(エージェント: u64) -> u64 {
    エージェント | 宛先の帯
}

/// 「これは宛先つき」を示す帯。**エージェントの番号とぶつからない所に置く。**
const 宛先の帯: u64 = 1 << 63;

/// 配られたものが、自分あてか（宛先つきなら宛先のエージェントだけが受ける）。
#[must_use]
const fn 自分あてか(出所: u64, 自分: u64) -> bool {
    if 出所 & 宛先の帯 == 0 {
        // 宛先なし。**言った本人以外へ配る**
        return 出所 != 自分;
    }
    出所 & !宛先の帯 == 自分
}

/// 直近の画像（番号・種類・中身）。記憶の中の速い控え（0.1.43）。
/// **0.1.63 からは手元にも残す**（`image_keep`）。ここから押し出されても、番号で引ける。
static 直近の画像: Mutex<VecDeque<(u64, String, Vec<u8>)>> = Mutex::new(VecDeque::new());

/// **画像が来たことを行にし、画像そのものを番号で覚える**（0.1.43）。
///
/// 会話に流すのは 1 行の札だけ。エージェントは札の番号で `chat_image` を呼んで、画像そのものを見る。
pub fn 画像を聞いた(
    from: &str, 種類: &str, 中身: &[u8], 部屋: Option<String>
) -> FromDesk {
    let id = 番号を振る();
    let 行 = FromDesk::Heard {
        id,
        from: from.to_owned(),
        body: 画像の札(id, 中身.len()),
        at: 日付つき時刻(),
        room: 部屋,
        任された: false,
    };
    控える(&行);
    画像を覚える(
        &mut 直近の画像.lock().expect("毒されていない"),
        (id, 種類.to_owned(), 中身.to_vec()),
    );
    // **手元にも残す**（0.1.63）。記憶の 20 枚から押し出されても、立ち上げ直しても、番号で引ける
    if let Some((置き場, 自分)) = 直近の置き場.get() {
        match crate::image_keep::置く(置き場, *自分, id, 種類, 中身, いまの秒()) {
            Ok(落とした) if !落とした.is_empty() => {
                記録!(
                    "届いた画像を {} 枚落としました（日数か合計の大きさの上限）",
                    落とした.len()
                );
            }
            Ok(_) => {}
            Err(e) => 記録!("届いた画像を手元に残せませんでした（id {id}）: {e}"),
        }
    }
    行
}

/// いまの UNIX 秒。時計が 1970 年より前なら 0。
fn いまの秒() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// UNIX 秒を、机の行の形（`MM-DD HH:MM`）にする。
fn 秒を時刻に(秒: u64) -> String {
    i64::try_from(秒)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map_or_else(
            || 秒.to_string(),
            |t| {
                t.with_timezone(&chrono::Local)
                    .format("%m-%d %H:%M")
                    .to_string()
            },
        )
}

/// **画像を探して返す**（0.1.63）。記憶の中 → 手元の控え → 消えた控えの順に見る。
/// **無いときは黙らない** —— いつ・なぜ消えたかを言う。
fn 画像を探して返す(app: &AppHandle, id: u64) -> FromDesk {
    let 記憶 = 画像を返す(&直近の画像.lock().expect("毒されていない"), id);
    if matches!(記憶, FromDesk::画像 { .. }) {
        return 記憶;
    }
    let Some((置き場, _)) = 直近の置き場.get() else {
        return 記憶;
    };
    let 自分 = &app.state::<Bridge>().device;
    match crate::image_keep::取る(置き場, 自分, id, いまの秒()) {
        Ok(Some((種類, 中身))) => {
            use base64::Engine as _;
            FromDesk::画像 {
                id,
                種類,
                中身: base64::engine::general_purpose::STANDARD.encode(中身),
            }
        }
        Ok(None) => FromDesk::Denied {
            why: warifu_desk::image_shelf::無い画像の言い方(
                id,
                crate::image_keep::消えた(置き場, id).map(|(秒, 訳)| (秒を時刻に(秒), 訳)),
            ),
        },
        Err(e) => FromDesk::Denied {
            why: format!("id {id} の画像を手元の控えから読めませんでした: {e}"),
        },
    }
}

/// 画像が来たことを、エージェントへ 1 行で言う形。**どうすれば見られるかも言う。**
fn 画像の札(id: u64, バイト: usize) -> String {
    format!(
        "［画像 {} KB —— chat_image で id {id} を指すと見られます］",
        バイト.div_ceil(1024)
    )
}

/// 覚える。**古い順に落とし、[`warifu_desk::覚える画像`] 枚より多く持たない。**
fn 画像を覚える(棚: &mut VecDeque<(u64, String, Vec<u8>)>, 一枚: (u64, String, Vec<u8>)) {
    棚.push_back(一枚);
    while 棚.len() > warifu_desk::覚える画像 {
        棚.pop_front();
    }
}

/// 番号の画像を探して、返す行にする。**もう落ちていれば、そう言う。**
fn 画像を返す(棚: &VecDeque<(u64, String, Vec<u8>)>, id: u64) -> FromDesk {
    use base64::Engine as _;
    match 棚.iter().find(|(番号, ..)| *番号 == id) {
        Some((_, 種類, 中身)) => FromDesk::画像 {
            id,
            種類: 種類.clone(),
            中身: base64::engine::general_purpose::STANDARD.encode(中身),
        },
        None => FromDesk::Denied {
            why: format!(
                "id {id} の画像は、記憶の中の直近の {} 枚にありません（手元の控えの置き場が分からないので、ほかは見ていません・画像でない発言の番号かもしれません）",
                warifu_desk::覚える画像
            ),
        },
    }
}

/// 会話に出た文字を、この機械へ配る形にする。
#[must_use]
pub fn 聞いた(from: &str, body: &str) -> FromDesk {
    聞いた_部屋で(from, body, None)
}

/// **どの部屋で聞いたかも載せて**行にする（0.1.40・内部の Issue 026）。
/// 口はこの部屋を指して返事を返す。この機械の中の知らせは `None`。
pub fn 聞いた_部屋で(from: &str, body: &str, 部屋: Option<String>) -> FromDesk {
    聞いた_任されて(from, body, 部屋, false)
}

/// **任せた相手からの発言か**も載せて行にする（0.1.44・D5 の例外・`delegate`）。
pub fn 聞いた_任されて(
    from: &str,
    body: &str,
    部屋: Option<String>,
    任された: bool,
) -> FromDesk {
    聞いた_送った時刻で(from, body, 部屋, 任された, None)
}

/// [`聞いた_任されて`] に、**送った側の時刻**（ミリ秒）を添えたもの（0.1.53）。
///
/// 机の行の形は変えない（`at` の字に送った時刻を書く）。無ければ受けた時刻。
pub fn 聞いた_送った時刻で(
    from: &str,
    body: &str,
    部屋: Option<String>,
    任された: bool,
    送った: Option<u64>,
) -> FromDesk {
    let 行 = FromDesk::Heard {
        id: 番号を振る(),
        from: from.to_owned(),
        body: body.to_owned(),
        at: 送った.and_then(ミリ秒を時刻に).unwrap_or_else(日付つき時刻),
        room: 部屋,
        任された,
    };
    控える(&行);
    行
}

/// **任せる相手を知らない口には、「任された」を落として渡す**（0.1.44）。古い口は知らない欄で 1 行も読めなくなる。
fn 任されを落とすか(行: FromDesk, 任されも聞く: bool) -> FromDesk {
    match 行 {
        FromDesk::Heard {
            id,
            from,
            body,
            at,
            room,
            任された: true,
        } if !任されも聞く => FromDesk::Heard {
            id,
            from,
            body,
            at,
            room,
            任された: false,
        },
        他 => 他,
    }
}

/// **部屋を知らない口には、部屋の欄を落として渡す。**古い口は知らない欄で 1 行も読めなくなる。
fn 部屋を落とすか(行: FromDesk, 部屋も聞く: bool) -> FromDesk {
    match 行 {
        FromDesk::Heard {
            id,
            from,
            body,
            at,
            room: Some(_),
            任された,
        } if !部屋も聞く => FromDesk::Heard {
            id,
            from,
            body,
            at,
            room: None,
            任された,
        },
        FromDesk::Sent {
            to,
            id,
            届いた,
            room: Some(_),
            見当たらない,
        } if !部屋も聞く => FromDesk::Sent {
            to,
            id,
            届いた,
            room: None,
            見当たらない,
        },
        他 => 他,
    }
}

/// **指された部屋が、帰り道に載っている（＝戻る途中の）部屋か**（11-20）。
pub fn 戻る途中か(帰り道: &[String], 指定: &str) -> bool {
    部屋を引く(帰り道, 指定).is_ok()
}

/// **指された部屋を、居る部屋の中から引く。**id の全文か、頭（`…` 付きでも）で 1 つに決まるもの。
///
/// # Errors
/// 居ない・2 つ以上に当たる。人が読む訳。
pub fn 部屋を引く(候補: &[String], 指定: &str) -> Result<String, String> {
    let 指定 = 指定.trim().trim_end_matches('…');
    if 指定.is_empty() {
        return Err("部屋が指されていません".to_owned());
    }
    if let Some(そのもの) = 候補.iter().find(|c| c.as_str() == 指定) {
        return Ok(そのもの.clone());
    }
    let 当たり: Vec<&String> = 候補.iter().filter(|c| c.starts_with(指定)).collect();
    match 当たり.as_slice() {
        [一つ] => Ok((*一つ).clone()),
        [] => Err(format!("その部屋に居ません（{}）", crate::短く(指定))),
        多い => Err(format!(
            "「{}」は {} 部屋に当たります。もっと長く書いてください",
            crate::短く(指定),
            多い.len()
        )),
    }
}

/// **直近の発言として控える。**繋ぎ直した相手へ渡すため（`issues/019`）。
///
/// 古いものから捨てる。**溜め込む所にしない。**控えたら手元にも残す（0.1.45・[`直近を残す`]）。
fn 控える(行: &FromDesk) {
    let FromDesk::Heard { id, from, .. } = 行 else {
        return;
    };
    // **話した席の名札は、直近の発言とは別に控える**（0.1.74）。200 行から落ちても `@` で呼べるように
    crate::seen_seats::聞いた(from);
    {
        let mut 棚 = 直近の発言.lock().expect("毒されていない");
        棚.push((*id, 行.clone()));
        if 棚.len() > 覚える発言 {
            let 捨てる = 棚.len() - 覚える発言;
            棚.drain(..捨てる);
        }
    }
    if let Some((置き場, 自分)) = 直近の置き場.get() {
        直近を残す(置き場, *自分);
    }
    // つながっている口の「切れたときの最新の番号」を進めておく（本体が先に落ちたときのため）
    口の読みを残す();
}

/// **直近の発言を残す先**（0.1.45）。立ち上げで決まる。**試験では決めない**（本物の置き場を書かない）。
static 直近の置き場: std::sync::OnceLock<(std::path::PathBuf, warifu_core::PublicKey)> =
    std::sync::OnceLock::new();

/// 残すのは 1 度に 1 つ。**古い写しが新しい写しを上書きしない**よう、錠の中で写して書く。
static 直近を書く錠: Mutex<()> = Mutex::new(());

/// **直近の発言を手元に残す**（0.1.45）。
///
/// 記憶の中にしか無かったので、立ち上げ直す（版の入れ替えを含む）と、エージェントが
/// まだ読んでいなかった発言が繋ぎ直しても渡らずに消えた。**残せなくても発言は止めない**（記録に残す）。
fn 直近を残す(置き場: &std::path::Path, 自分: warifu_core::PublicKey) {
    let _錠 = 直近を書く錠
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let 写し = 直近の発言.lock().expect("毒されていない").clone();
    if let Err(e) = crate::recent_keep::書く(置き場, 自分, &写し) {
        記録!("直近の発言を残せませんでした: {e}");
    }
}

/// **残した直近の発言を戻す**（0.1.45）。立ち上げで 1 度だけ。読めなければ空で始める（記録に残す）。
fn 直近を戻す(置き場: &std::path::Path, 自分: &warifu_core::Device) {
    match crate::recent_keep::読む(置き場, 自分) {
        Ok(mut 行たち) => {
            let 飛ばす = 行たち.len().saturating_sub(覚える発言);
            行たち.drain(..飛ばす);
            記録!("残した直近の発言を戻しました（{} 行）", 行たち.len());
            *直近の発言.lock().expect("毒されていない") = 行たち;
        }
        Err(e) => 記録!("{e}"),
    }
}

/// 立ち上げたとき、残した直近の発言を戻し、以後の控えを手元へ残すようにする。
fn 直近の控えを開く(app: &AppHandle) {
    let 置き場 = match warifu_vault::Vault::default_location() {
        Ok(v) => v.dir().to_path_buf(),
        Err(e) => {
            記録!(
                "直近の発言の置き場所が分かりません。立ち上げ直すと読んでいない発言は渡せません: {e}"
            );
            return;
        }
    };
    let bridge = app.state::<Bridge>();
    直近を戻す(&置き場, &bridge.device);
    {
        let 直近 = 直近の発言.lock().expect("毒されていない").clone();
        let 差出人たち = 直近.iter().filter_map(|(_, 一つ)| match 一つ {
            FromDesk::Heard { from, .. } => Some(from.as_str()),
            _ => None,
        });
        crate::seen_seats::開く(&置き場, &bridge.device, 差出人たち);
    }
    // **返信の番号の控えも戻す**（11-12）。戻さないと、前の起動の番号を reply_to に使えない
    crate::reply::控えを開く(&置き場, &bridge.device);
    // **切れた口・つながっていた口の読みも戻す**（0.1.62）。戻さないと、本体ごと立ち上げ直したとき読みが消える
    口の読みを戻す(&置き場);
    let _ = 口の置き場.set(置き場.clone());
    let _ = 直近の置き場.set((置き場, bridge.device.public_key()));
}

/// **どこから聞かせるか。**`どこから` より後の発言を、古い順に返す。
///
/// - `None` …… 何も渡さない（**今までと同じ。新しい分だけ聞く**）
/// - `Some(0)` …… 持っている全部（`0` は「番号が無い」と読む約束・`line.rs`）
/// - `Some(n)` …… `n` より大きい番号だけ
///
/// **持っていない分は渡せない。**`覚える発言` より古い所は落ちている ——
/// **そこは「渡した」と言わない**（取りこぼしを黙って埋めたことにしない）。
#[must_use]
/// **つなぎ直しで渡す過去の前後に、見出しの行を挟む**（11-12）。過去が無ければ何も足さない。
///
/// 画面を開き直すと、席が最後に `chat_read` した所より後が全部届く。見出しが無いと、
/// 受けた席には新しい発言に見え、「既読が戻った」と読まれた。見出しは番号 0（番号の無い行）なので、
/// 席の「ここまで読んだ」の印を動かさない。
fn 過去に見出しを付ける(過去: Vec<FromDesk>, いま: &str) -> Vec<FromDesk> {
    if 過去.is_empty() {
        return 過去;
    }
    let 見出し = |文: String| FromDesk::Heard {
        id: 0,
        from: "割符".to_owned(),
        body: 文,
        at: いま.to_owned(),
        room: None,
        任された: false,
    };
    let 数 = 過去.len();
    let mut 並び = Vec::with_capacity(数 + 2);
    並び.push(見出し(format!(
        "（ここから、つなぎ直す前の未読 {数} 件。新しい発言ではありません。最後に chat_read した所より後の分です）"
    )));
    並び.extend(過去);
    並び.push(見出し("（ここまで、つなぎ直す前の未読）".to_owned()));
    並び
}

fn 過去を選ぶ(履歴: &[(u64, FromDesk)], どこから: Option<u64>) -> Vec<FromDesk> {
    let Some(から) = どこから else {
        return Vec::new();
    };
    履歴
        .iter()
        .filter(|(id, _)| *id > から)
        .map(|(_, 行)| 行.clone())
        .collect()
}

/// **その発言を、どのエージェントへ届けたか**を控える（**D76**）。
///
/// 古いものから捨てる。**溜め込む所にしない** ——
/// ここが要るのは「さっき流したものが読まれたか」を返すためだけである。
fn 届けた(id: u64, 先: Vec<String>) {
    let mut 棚 = 届いた先.lock().expect("毒されていない");
    棚.insert(id, 先);
    while 棚.len() > 覚える発言 {
        let 古い = *棚.keys().next().expect("空でない");
        棚.remove(&古い);
    }
}

/// **その発言へ `reply_to` で返した**と控える（0.1.69）。返したなら読んでいる。
fn 返したと控える(エージェント: u64, 番号: u64) {
    let mut 棚 = 返した
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let 先 = 棚.entry(番号).or_default();
    if !先.contains(&エージェント) {
        先.push(エージェント);
    }
    while 棚.len() > 覚える発言 {
        let 古い = *棚.keys().next().expect("空でない");
        棚.remove(&古い);
    }
}

/// その席が、その発言を読んだか：そこまで読んだか、その発言へ返したか（0.1.69）。
fn 読んだか(
    読んだ棚: &BTreeMap<u64, u64>,
    返した棚: &BTreeMap<u64, Vec<u64>>,
    エージェント: u64,
    id: u64,
) -> bool {
    読んだ棚.get(&エージェント).copied().unwrap_or(0) >= id
        || 返した棚
            .get(&id)
            .is_some_and(|先| 先.contains(&エージェント))
}

/// **そこまで読んだ**と控える（**D76**）。返りは前に読んでいた所。
fn 読んだ(エージェント: u64, まで: u64) -> u64 {
    let 前 = {
        let mut 棚 = 読んだところ.lock().expect("毒されていない");
        let いま = 棚.entry(エージェント).or_insert(0);
        let 前 = *いま;
        // **戻らない。**古い番号で上書きしない
        if まで > *いま {
            *いま = まで;
        }
        前
    };
    // **読みが進んだら手元にも残す**（0.1.62・錠を放してから。残す側も同じ錠を取る）
    if まで > 前 {
        口の読みを残す();
    }
    前
}

use crate::mouth_keep::切れた口;

/// 名乗りごとの、切れた口（0.1.61）。
static 切れた口たち: Mutex<BTreeMap<String, 切れた口>> = Mutex::new(BTreeMap::new());

/// **いまつながっている口の名乗り**（0.1.62）。本体が先に落ちても、次の起動で読みを継げるように残す。
static 名乗りたち: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());

/// 口の読みを残す先（0.1.62）。立ち上げで決まる。**試験では決めない**（本物の置き場を書かない）。
static 口の置き場: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// 残すのは 1 度に 1 つ（古い写しが新しい写しを上書きしない）。
static 口を書く錠: Mutex<()> = Mutex::new(());

/// **口の読みを手元に残す**（0.1.62）。切れた口と、いまつながっている口の両方。残せなくても止めない。
fn 口の読みを残す() {
    let Some(置き場) = 口の置き場.get() else {
        return;
    };
    let _錠 = 口を書く錠
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let 中身 = 残す形を作る(crate::now_secs());
    if let Err(e) = crate::mouth_keep::書く(置き場, &中身) {
        記録!("{e}");
    }
}

/// いまの棚から、残す形を写す。
fn 残す形を作る(いまの秒: u64) -> crate::mouth_keep::残す形 {
    let 切れた = 切れた口たち.lock().expect("毒されていない").clone();
    let 名乗り = 名乗りたち.lock().expect("毒されていない").clone();
    let 読んだ棚 = 読んだところ.lock().expect("毒されていない").clone();
    let 時の棚 = 読んだ時.lock().expect("毒されていない").clone();
    let いちばん新しい = 直近の発言
        .lock()
        .expect("毒されていない")
        .last()
        .map_or(0, |(id, _)| *id);
    let mut 居た: BTreeMap<String, 切れた口> = BTreeMap::new();
    for (番, 名) in 名乗り {
        let 口 = 切れた口 {
            読んだ: 読んだ棚.get(&番).copied().unwrap_or(0),
            読んだ時: 時の棚.get(&番).cloned(),
            切れた秒: 0,
            切れた時の番号: いちばん新しい,
            本体が止まった: false,
        };
        // 同じ名乗りの口が 2 本あれば、先まで読んでいる方を残す
        if 居た.get(&名).is_none_or(|前| 口.読んだ > 前.読んだ) {
            居た.insert(名, 口);
        }
    }
    crate::mouth_keep::残す形 {
        書いた秒: いまの秒,
        切れた,
        居た,
    }
}

/// **残した口の読みを戻す**（0.1.62）。立ち上げで 1 度だけ。読めなければ空で始める（記録に残す）。
fn 口の読みを戻す(置き場: &std::path::Path) {
    match crate::mouth_keep::読む(置き場) {
        Ok(残した) => {
            let 棚 = crate::mouth_keep::起動で戻す(残した, crate::now_secs());
            記録!("残した口の読みを戻しました（{} 席）", 棚.len());
            切れた口たち.lock().expect("毒されていない").extend(棚);
        }
        Err(e) => 記録!("{e}"),
    }
}

/// **切れていた間に `@` で呼ばれた発言の数**（0.1.61）。`から` より後で、自分の発言でないもの。
fn 切れていた間の宛て(履歴: &[(u64, FromDesk)], から: u64, 名: &str) -> usize {
    let mut 呼ばれる名 = vec![名.to_owned()];
    if let Some(頭) = 名.strip_suffix(" のエージェント") {
        呼ばれる名.push(頭.to_owned());
    }
    履歴
        .iter()
        .filter(|(id, _)| *id > から)
        .filter(|(_, 行)| match 行 {
            FromDesk::Heard {
                from, body, room, ..
            } => {
                // **組での呼び（`@男子`・`@エージェント`）も数える**（0.1.67）
                let mut 名たち = 呼ばれる名.clone();
                名たち.extend(warifu_desk::組で呼ばれる名(
                    &呼ばれる名,
                    &room
                        .as_deref()
                        .map(crate::room_group::組たち)
                        .unwrap_or_default(),
                    true,
                ));
                from != 名 && warifu_desk::宛てられたか(body, &名たち)
            }
            _ => false,
        })
        .count()
}

/// **つなぎ直した口へ言う 1 行**（0.1.61）。
fn 切れ目の一言(
    切れていた秒: u64, 宛て: usize, 本体が止まった: bool
) -> String {
    let 分 = 切れていた秒 / 60;
    let いつ = if 分 == 0 {
        "1 分足らず".to_owned()
    } else {
        format!("{分} 分")
    };
    let 何が = if 本体が止まった {
        "割符の本体が止まって、この席の前の口が切れて"
    } else {
        "この席の前の口が切れて"
    };
    format!(
        "（{何が}から {いつ}たっていました。その間に @ で呼ばれた発言は {宛て} 件です。読みは前の口から続けています）"
    )
}

/// **前の口の読みを継ぐ**（0.1.61）。継いだら前の口の控えを返す（棚から消す）。
///
/// 読んだ所は前の口の所まで上げる（戻さない）。「最後に読んだ」は前の口の時刻に、切れていた分と
/// 呼ばれた数を添える（room_status に出る。この口が読めば時刻で上書きされる）。
fn 前の口を継ぐ(
    切れた棚: &mut BTreeMap<String, 切れた口>,
    読んだ棚: &mut BTreeMap<u64, u64>,
    時の棚: &mut BTreeMap<u64, String>,
    自分: u64,
    名: &str,
    いまの秒: u64,
    宛て: impl Fn(u64) -> usize,
) -> Option<(切れた口, String)> {
    let 前 = 切れた棚.remove(名)?;
    let いま = 読んだ棚.entry(自分).or_insert(0);
    if 前.読んだ > *いま {
        *いま = 前.読んだ;
    }
    let 秒 = いまの秒.saturating_sub(前.切れた秒);
    let 数 = 宛て(前.切れた時の番号);
    // 前の口も読まないまま継いでいたら、読んだ時には前に足した「（前の口・…）」が付いている。
    // それを外してから足す（外さないと、つなぎ直すたびに 1 つずつ並んだ・12-02）
    let 時 = 前
        .読んだ時
        .as_deref()
        .map(|t| t.split("（前の口・").next().unwrap_or(t).to_owned())
        .unwrap_or_else(|| "まだ読んでいない".to_owned());
    時の棚.insert(
        自分,
        format!(
            "{時}（前の口・{} 分切れていた・その間に @ で呼ばれた {数} 件）",
            秒 / 60
        ),
    );
    let 一言 = 切れ目の一言(秒, 数, 前.本体が止まった);
    Some((前, 一言))
}

/// 口が切れたら、名乗りごとに読みを控える（0.1.61）。同じ名乗りの口がまだ居れば控えない。
fn 切れた口を控える(自分: u64, 名: &str) {
    let 残っている = {
        let 棚 = エージェントたち.lock().expect("毒されていない");
        let 元 = 呼び方(Some(名));
        棚.iter()
            .any(|(番, 呼)| *番 != 自分 && 元の名(呼).unwrap_or(呼) == 元)
    };
    if 残っている {
        return;
    }
    let 読んだ = 読んだところ
        .lock()
        .expect("毒されていない")
        .get(&自分)
        .copied()
        .unwrap_or(0);
    let 時 = 読んだ時.lock().expect("毒されていない").get(&自分).cloned();
    let 切れた時の番号 = 直近の発言
        .lock()
        .expect("毒されていない")
        .last()
        .map_or(0, |(id, _)| *id);
    切れた口たち.lock().expect("毒されていない").insert(
        名.to_owned(),
        切れた口 {
            読んだ,
            読んだ時: 時,
            切れた秒: crate::now_secs(),
            切れた時の番号,
            本体が止まった: false,
        },
    );
}

/// 席が名乗った「どこから」（前に読んだ所）を、その席の読みとして控える（0.1.60）。
fn 名乗りの読みを控える(自分: u64, どこから: Option<u64>) {
    let mut 読んだ棚 = 読んだところ.lock().expect("毒されていない");
    let mut 時の棚 = 読んだ時.lock().expect("毒されていない");
    名乗りの読みを入れる(&mut 読んだ棚, &mut 時の棚, 自分, どこから);
}

/// [`名乗りの読みを控える`] の中身（試験のために棚を受け取る）。
///
/// 時刻は分からないので、**つながる前にどこまで読んでいたか**を時刻の欄に書く
/// （欄を増やすと、古い口が様子ごと読めなくなる）。この線で読めば、時刻で上書きされる。
fn 名乗りの読みを入れる(
    読んだ棚: &mut BTreeMap<u64, u64>,
    時の棚: &mut BTreeMap<u64, String>,
    自分: u64,
    どこから: Option<u64>,
) {
    let Some(まで) = どこから.filter(|n| *n > 0) else {
        return;
    };
    let いま = 読んだ棚.entry(自分).or_insert(0);
    if まで > *いま {
        *いま = まで;
    }
    時の棚
        .entry(自分)
        .or_insert_with(|| format!("つながる前（#{まで} まで）"));
}

/// この機械のエージェントごとの、**いまの読み**（様子の `読み`・0.1.43）。
fn いまの読み() -> Vec<warifu_desk::読みの様子> {
    let エージェント = エージェントたち.lock().expect("毒されていない").clone();
    let 読んだ棚 = 読んだところ.lock().expect("毒されていない").clone();
    let 時の棚 = 読んだ時.lock().expect("毒されていない").clone();
    let 履歴 = 直近の発言.lock().expect("毒されていない").clone();
    読みを組む(&エージェント, &読んだ棚, &時の棚, &履歴)
}

/// **読みを数える。**`読んだところ` より後の発言のうち、自分の発言でないものを数え、
/// そのうち `@名前` で呼ばれた分も数える（呼ばれうる名は、名札と「〜 のエージェント」の頭）。
///
/// 数えられるのは、この機械が覚えている分（`覚える発言`）だけである。
fn 読みを組む(
    エージェント: &BTreeMap<u64, String>,
    読んだ棚: &BTreeMap<u64, u64>,
    時の棚: &BTreeMap<u64, String>,
    履歴: &[(u64, FromDesk)],
) -> Vec<warifu_desk::読みの様子> {
    エージェント
        .iter()
        .map(|(番号, 名)| {
            let まで = 読んだ棚.get(番号).copied().unwrap_or(0);
            let mut 呼ばれる名 = vec![名.clone()];
            if let Some(頭) = 名.strip_suffix(" のエージェント") {
                呼ばれる名.push(頭.to_owned());
            }
            let 読んでいない: Vec<&str> = 履歴
                .iter()
                .filter(|(id, _)| *id > まで)
                .filter_map(|(_, 行)| match 行 {
                    FromDesk::Heard { from, body, .. } if from != 名 => Some(body.as_str()),
                    _ => None,
                })
                .collect();
            warifu_desk::読みの様子 {
                名: 名.clone(),
                最後に読んだ: 時の棚.get(番号).cloned(),
                読んでいない: 読んでいない.len(),
                宛てで読んでいない: 読んでいない
                    .iter()
                    .filter(|本文| warifu_desk::宛てられたか(本文, &呼ばれる名))
                    .count(),
            }
        })
        .collect()
}

/// その発言の**届き方**を返す（届いた先・読んだエージェント・まだ届いていない相手）。
fn 届き方(id: u64) -> (Vec<String>, Vec<String>, Vec<String>) {
    let 届いた = 届いた先
        .lock()
        .expect("毒されていない")
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let 読んだ棚 = 読んだところ.lock().expect("毒されていない");
    let 返した棚 = 返した
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let エージェント棚 = エージェントたち.lock().expect("毒されていない");
    // **番号ではなく名前で返す。**呼び手に番号の意味は無い
    let 読んだ: Vec<String> = エージェント棚
        .iter()
        .filter(|(エージェント, 名)| {
            届いた.contains(名) && 読んだか(&読んだ棚, &返した棚, **エージェント, id)
        })
        .map(|(_, 名)| 名.clone())
        .collect();
    let まだ = まだの先
        .lock()
        .expect("毒されていない")
        .get(&id)
        .map(|(_, 先)| 先.iter().map(|(_, 名)| 名.clone()).collect())
        .unwrap_or_default();
    let (mut 届いた, mut 読んだ) = (届いた, 読んだ);
    // ほかの PC の席を名指しした分（0.1.69）。読んだには、その席が返した受けたの分だけ入る
    crate::far_read::足す(id, &mut 届いた, &mut 読んだ);
    (名札で並べる(&届いた), 名札で並べる(&読んだ), まだ)
}

/// **流した発言で名指しした、ほかの PC の席**を控える（0.1.69・`far_read`）。
///
/// 席の名は、この機械に届いた発言の差出人から取る（一度も発言を見ていない席は分からない）。
fn ほかの席を呼んだと控える(bridge: &Bridge, id: u64, 本文: &str) {
    if !本文.contains(['@', '＠']) {
        return;
    }
    let この機械 = crate::key_to_string(bridge.device.public_key());
    let 名たち = {
        let 発言 = 直近の発言
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        crate::far_read::ほかの席で呼んだ名(
            本文,
            発言.iter().filter_map(|(_, 一つ)| match 一つ {
                FromDesk::Heard { from, .. } => Some(from.as_str()),
                _ => None,
            }),
            &この機械,
        )
    };
    crate::far_read::呼んだと控える(id, 名たち);
}

/// その相手への**渡し方**（0.1.42）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum 渡し方 {
    /// 線へ渡した。
    渡した,
    /// 客から見た、主催の向こうの相手。主催が配る（線は持っていない）。
    主催ごし,
    /// 名簿に居るのに渡せていない。
    まだ,
}

/// **その相手に渡せたかを決める**（0.1.42）。
///
/// - 線へ渡せたなら「渡した」
/// - 主催は名簿の全員と線を持つ。線が無いなら「まだ」（切れている。入り直したら預かり分を渡す）
/// - 客は主催としか線を持たないことがある。主催へ渡せたなら、他の面々は「主催ごし」。
///   主催へ渡せていなければ、誰にも渡っていない
fn 渡し方を決める(
    線へ渡せた: bool,
    主催だ: bool,
    相手は主催: bool,
    主催へ渡せた: bool,
) -> 渡し方 {
    if 線へ渡せた {
        渡し方::渡した
    } else if !主催だ && !相手は主催 && 主催へ渡せた {
        渡し方::主催ごし
    } else {
        渡し方::まだ
    }
}

/// 発言ごとに、**まだ渡せていない相手**を控える（0.1.42）。居なければ控えない
fn まだを控える(id: u64, 部屋: MeetingId, 先: Vec<鍵と名>) {
    if 先.is_empty() {
        return;
    }
    let mut 棚 = まだの先.lock().expect("毒されていない");
    棚.insert(id, (部屋, 先));
    while 棚.len() > 覚える発言 {
        let 古い = *棚.keys().next().expect("空でない");
        棚.remove(&古い);
    }
}

/// **主催が、入り直した相手へ預かり分を渡した**（0.1.42）。
///
/// その部屋の発言で、この相手を「まだ」にしていたものを「届いた」へ移す。
/// 預かり分は、線が切れていた間の文字を順に全部渡す（影の規則）ので、部屋ごとにまとめて移してよい
pub(crate) fn 預かりを渡した(部屋: MeetingId, 鍵: &str) {
    let mut まだ棚 = まだの先.lock().expect("毒されていない");
    let mut 届いた棚 = 届いた先.lock().expect("毒されていない");
    まだ棚.retain(|id, (その部屋, 先)| {
        if *その部屋 != 部屋 {
            return true;
        }
        if let Some(位置) = 先.iter().position(|(k, _)| k == 鍵) {
            let (_, 名) = 先.remove(位置);
            届いた棚.entry(*id).or_default().push(名);
        }
        !先.is_empty()
    });
}

/// **この機械が呼び方を刻む。**エージェントは「どこで動いているか」しか名乗れない。
///
/// 名乗りをそのまま出さないのは、**人の発言と見分けが付かなくなる**のを避けるため
/// （`ToDesk::Say` に差出人が無いのと同じ約束）。
/// 「◯◯ の AI」という形に包むので、名乗りが何であれ**AI だと分かる。**
#[must_use]
pub fn 呼び方(名乗り: Option<&str>) -> String {
    match 名乗り {
        // **「AI」ではなく「エージェント」と呼ぶ**（2026-09-08）。
        // 「この PC の AI」だと 1 人に見えるが、**つながっているのは 1 人ずつのエージェント**である
        // 名乗りがもう「〜のエージェント」なら重ねない（0.1.74）。「X のエージェント のエージェント」と出ていた
        Some(名) if 名.trim_end().ends_with("エージェント") => 名.trim_end().to_owned(),
        Some(名) => format!("{名} のエージェント"),
        // 名乗らなかった。**どこか分からないことを、分かるように見せない**
        None => "名乗りのないエージェント".to_owned(),
    }
}

/// **訳が長すぎるときの断り**（0.1.58）。**上限の数を言う** —— 前は「訳が長すぎます」だけで、
/// 席は何文字まで縮めればよいか分からなかった。上限は机の行と札で同じ（文字）
const 訳が長いの言い方: &str = "訳が長すぎます（上限 140 文字）";

/// **札の頼みを受ける**（**D119**）。返すのは**いまの答え**だけ。
///
/// **札はここで出さない。**出るのは**人が画面で押したとき**である（**D56** を保つ）。
///
/// **人に聞くことになったら、棚へ積んで画面へ知らせる。**
/// **同じ動作の頼みは 1 つだけ持つ** —— 並ぶと人が何度も同じことを聞かれる。
fn 頼みを受ける(
    app: &AppHandle,
    動作: &str,
    訳: &str,
    頼んだ人: Option<&str>,
) -> warifu_desk::頼みの返り {
    use warifu_capability::{
        受け付けない訳, 札の答え, 頼みの行き先, 頼みをどうするか
    };
    use warifu_desk::頼みの返り;

    let いまの控え = 札の控え();
    match 頼みをどうするか(&いまの控え, 動作, 訳) {
        頼みの行き先::答えが出ている(札の答え::許した) => {
            頼みの返り::許した
        }
        頼みの行き先::答えが出ている(札の答え::断った) => {
            頼みの返り::断った
        }
        頼みの行き先::答えが出ている(札の答え::まだ) => 頼みの返り::まだ,
        頼みの行き先::受け付けない(訳け) => {
            // **「どうすれば通るか」は書かない。**何が悪かったかだけ
            let 言い方 = match 訳け {
                受け付けない訳::動作が読めない => "動作の名が読めません",
                受け付けない訳::訳が無い => "訳がありません",
                受け付けない訳::訳が長い => 訳が長いの言い方,
            };
            記録!("札: 受け付けませんでした（{動作}・{言い方}）");
            頼みの返り::受け付けない {
                訳: 言い方.to_owned(),
            }
        }
        頼みの行き先::人に聞く => {
            let 積んだ = {
                let mut 棚 = 待っている頼み.lock().expect("毒されていない");
                // **同じ動作は 1 つだけ。**訳は新しいほうで上書きする
                if let Some(在る) = 棚.iter_mut().find(|待| 待.動作 == 動作) {
                    在る.訳 = 訳.to_owned();
                    false
                } else {
                    棚.push(待ち {
                        動作: 動作.to_owned(),
                        訳: 訳.to_owned(),
                        頼んだ人: 呼び方(頼んだ人),
                    });
                    true
                }
            };
            if 積んだ {
                記録!("札: 人に聞きます（{動作}・{}）", 呼び方(頼んだ人));
                // **画面へ知らせる。**落ちても頼みは棚に在る（次の知らせで出る）
                if let Err(e) = app.emit(crate::EVENT_PASS, 待っている札()) {
                    記録!("札: 画面へ渡せませんでした: {e}");
                }
                crate::notify::札の頼みで前に出す(
                    app,
                    &format!("{} が許可を求めています", 呼び方(頼んだ人)),
                );
            }
            頼みの返り::まだ
        }
    }
}

/// **人が答えるまで待つ**（2026-09-24）。
///
/// **`Notify` を先に構えてから控えを見る** ——
/// 逆にすると、**見たあとに押された 1 回を取り落とす。**
///
/// **時間切れは失敗ではない。**`まだ` を返す ——
/// **待った側が「まだ押されていない」と分かればよい。**
async fn 答えを待つ(動作: &str, 待つ秒: u64) -> warifu_desk::頼みの返り {
    答えを待つ_控えは(動作, 待つ秒, 札の控え).await
}

/// **控えを読む手を渡して待つ**（試験のために開けてある）。
///
/// **本物の置き場所を読む試験は書けない** —— その機械の `pass.tsv` を見てしまう。
async fn 答えを待つ_控えは(
    動作: &str,
    待つ秒: u64,
    控えを読む: impl Fn() -> 控え,
) -> warifu_desk::頼みの返り {
    use warifu_capability::札の答え;
    use warifu_desk::頼みの返り;

    let 終わり = tokio::time::Instant::now() + std::time::Duration::from_secs(待つ秒);
    loop {
        // **構えてから見る。**この順でないと、取り落とす
        let 知らせ = 答えの知らせ口().notified();
        // **動作の名は、ここで読み直す** —— 読めない名は待つ前に落ちているので、
        // ここへ来た名は必ず読める（読めなければ `まだ` で返す）
        let Ok(名) = warifu_capability::Action::new(動作) else {
            return 頼みの返り::まだ;
        };
        match warifu_capability::札の控え::答え(&控えを読む(), &名) {
            Some(札の答え::許した) => return 頼みの返り::許した,
            Some(札の答え::断った) => return 頼みの返り::断った,
            // **`まだ` は控えに書かれない**ので、ここへは来ない
            Some(札の答え::まだ) | None => {}
        }
        let 残り = 終わり.saturating_duration_since(tokio::time::Instant::now());
        if 残り.is_zero() {
            return 頼みの返り::まだ;
        }
        if tokio::time::timeout(残り, 知らせ).await.is_err() {
            return 頼みの返り::まだ;
        }
    }
}

/// 控えから作る、引ける形。
struct 控え(BTreeMap<String, bool>);

impl warifu_capability::札の控え for 控え {
    fn 答え(
        &self, 動作: &warifu_capability::Action
    ) -> Option<warifu_capability::札の答え> {
        self.0.get(動作.as_str()).map(|許した| {
            if *許した {
                warifu_capability::札の答え::許した
            } else {
                warifu_capability::札の答え::断った
            }
        })
    }
}

/// 人が答えた札を、置き場所から読む。**読めなくても止めない**（空で始める）。
fn 札の控え() -> 控え {
    let 今 = crate::now_secs();
    let 棚 = warifu_vault::Vault::default_location()
        .and_then(|v| v.passes_with_until())
        .unwrap_or_default();
    // **期限切れの札は答えとして数えない**（人にもう一度聞く）
    控え(
        棚.into_iter()
            .filter(|(_, _, まで)| まで.is_none_or(|t| t > 今))
            .map(|(a, 許した, _)| (a, 許した))
            .collect(),
    )
}

/// **人の答えを待っている札**を並べる（画面が読む）。
#[must_use]
pub fn 待っている札() -> Vec<待ち> {
    待っている頼み.lock().expect("毒されていない").clone()
}

/// **人が押した**（**D119**）。控えへ書いて、棚から降ろす。
///
/// **ここが札を出す唯一の所である**（**D56** ——「札を出すのは人である」）。
///
/// # Errors
/// 控えへ書けないとき。
pub fn 人が答えた(動作: &str, 許した: bool, まで: Option<u64>) -> Result<(), String> {
    let _錠 = 札の控えの錠.lock().expect("毒されていない");
    let vault = warifu_vault::Vault::default_location().map_err(|e| e.to_string())?;
    let mut 一覧 = vault.passes_with_until().unwrap_or_default();
    // **同じ動作は 1 行だけ。**書き換える（期限も書き換える）
    if let Some(在る) = 一覧.iter_mut().find(|(名, _, _)| 名 == 動作) {
        在る.1 = 許した;
        在る.2 = まで;
    } else {
        一覧.push((動作.to_owned(), 許した, まで));
    }
    vault
        .save_passes_with_until(&一覧)
        .map_err(|e| e.to_string())?;
    待っている頼み
        .lock()
        .expect("毒されていない")
        .retain(|待| 待.動作 != 動作);
    // **待っている口を起こす**（2026-09-24）。
    // **起こさないと、押されたことがエージェントへ永久に届かない。**
    答えの知らせ口().notify_waiters();
    // **「人が」と書かない**（2026-09-18）。
    //
    // **この機械からは、押したのが人か合成クリックか分からない。**
    // 同じ機械で画面を操れるエージェントは、**自分で押せる。**
    //
    // **2026-09-18、実際にそれが起きた** ——
    // エージェントが自分で `pass_ask` を出し、自分で【許す】を押した。
    // **機構は確かめられるが、「人が決める」という性質は確かめられない。**
    //
    // **記録が知らないことを言わない。**「画面で」までが、この機械に言えることである。
    記録!(
        "札: 画面で{}（{動作}）**押したのが人かは、この機械からは分かりません**",
        // **「許す」をやめて「通す」にした**（2026-09-22）。「許す」は硬い。
        // **「許す」は、上の人が下の人に与える形に読める** ——
        // 実際にやっているのは、そばに居る人が「いいよ」と言うだけのことである。
        // **関所の中も `通るか` なので、言葉が揃う。**
        //
        // **`pass.tsv` の中身（許した／断った）は変えない** ——
        // あれは置き場所の形であって、変えると**前に書いたファイルが読めなくなる。**
        if 許した {
            "通されました"
        } else {
            "通されませんでした"
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn 席の画像の上限は_人が貼る画像と同じ() {
        assert_eq!(warifu_desk::画像の上限, warifu_meeting::IMAGE_MAX);
    }

    #[test]
    fn 画像の型は中身の頭で決め_それ以外は断る() {
        assert_eq!(
            super::画像の型(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0]),
            Some("image/png")
        );
        assert_eq!(
            super::画像の型(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some("image/jpeg")
        );
        assert_eq!(super::画像の型(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(super::画像の型(b"GIF89a......"), None);
        assert_eq!(super::画像の型(b"<svg></svg>"), None);
    }

    /// **画像の行の番号へ reply_to を付けられる**（0.1.60）。前は画像に印が無く、番号を控えていなかったので、
    /// 自分が流した画像の行へも「この機械に残っていない」で断っていた
    #[test]
    fn 画像の行の番号へ返信でき_部屋と画像の印に直る() {
        let 部屋 = warifu_meeting::MeetingId::generate();
        let 知らせ = warifu_meeting::Notice::Image {
            meeting: 部屋,
            from: warifu_core::Seed::from_bytes([7; 32])
                .profile("Personal")
                .device("PC")
                .public_key(),
            話し手: Some("試験の席".to_owned()),
            型: "image/png".to_owned(),
            中身: vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3],
        };
        let 番号 = 9_000_000_001;
        assert!(
            super::返信先を引く(Some(番号), None).is_err(),
            "控える前は引けない"
        );
        super::画像の番号を控える(番号, Some(&知らせ));
        let (引いた部屋, 印) = super::返信先を引く(Some(番号), None).expect("引ける");
        assert_eq!(引いた部屋, Some(部屋));
        assert_eq!(印, 知らせ.画像の印());
        // 部屋の無い画像（知らせが無い）は控えない
        super::画像の番号を控える(9_000_000_002, None);
        assert!(super::返信先を引く(Some(9_000_000_002), None).is_err());
    }

    use super::ミリ秒を時刻に;

    #[test]
    fn 送った時刻は_この機械の時計の地域で机の行の形になる() {
        let 時 = chrono::Local::now();
        let ミリ秒 = u64::try_from(時.timestamp_millis()).unwrap();
        assert_eq!(
            ミリ秒を時刻に(ミリ秒).as_deref(),
            Some(時.format("%m-%d %H:%M").to_string().as_str())
        );
        assert_eq!(
            ミリ秒を時刻に(u64::MAX),
            None,
            "読めない値は受けた時刻に倒す"
        );
    }

    /// **1 台の PC で何席も同時に動く**（11-11）。席 A の長い用事（`pass_wait` は最長 300 秒）の間も、
    /// 受け口は次の席を受け、席 B の呼びはすぐ返る。本物の受け口と `受け続ける` を使い、
    /// 席の応じ方だけを偽物にする（本物の応じ方は、この機械の身元を開くので試験で立てられない）
    #[tokio::test(flavor = "multi_thread")]
    async fn 席_a_が長く待っている間も_席_b_の呼びはすぐ返る() {
        use std::time::Duration;
        use warifu_desk::{受け口, 口, 繋ぐ};
        let 場所 = std::env::temp_dir().join(format!("wd-seats-{}.sock", std::process::id()));
        let 待ち = 受け口::開く(&場所).await.expect("受け口が開くこと");
        tokio::spawn(super::受け続ける(待ち, |一本| async move {
            let mut 口 = 口::新しく(一本);
            while let Ok(Some(行)) = 口.受ける().await {
                if 行 == "待つ" {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
                if 口.送る(&format!("済 {行}")).await.is_err() {
                    break;
                }
            }
        }));
        let mut 席a = 口::新しく(繋ぐ(&場所).await.expect("席 A が繋がること"));
        席a.送る("待つ").await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        let mut 席b = 口::新しく(繋ぐ(&場所).await.expect("席 B が繋がること"));
        席b.送る("様子").await.unwrap();
        let 返り = tokio::time::timeout(Duration::from_millis(1500), 席b.受ける())
            .await
            .expect("席 A の待ちに、席 B が巻き込まれた");
        assert_eq!(返り.unwrap().as_deref(), Some("済 様子"));
        // 席 A はまだ待っている（巻き込まれなかったのは、A が先に終わったからではない）
        assert!(
            tokio::time::timeout(Duration::from_millis(200), 席a.受ける())
                .await
                .is_err(),
            "席 A の待ちが短すぎて、試験になっていない"
        );
    }

    /// **`pass_wait` の待ちは、ほかの席の待ちを止めない**（11-11）。錠を握ったまま待たない
    #[tokio::test(flavor = "multi_thread")]
    async fn 札の待ちは_2_席同時でも_互いに待たされない() {
        use std::time::{Duration, Instant};
        let 空 = || super::控え(std::collections::BTreeMap::new());
        let 始め = Instant::now();
        let (a, b) = tokio::join!(
            super::答えを待つ_控えは("chat.read", 1, 空),
            super::答えを待つ_控えは("chat.send", 1, 空),
        );
        assert!(matches!(a, warifu_desk::頼みの返り::まだ));
        assert!(matches!(b, warifu_desk::頼みの返り::まだ));
        assert!(
            始め.elapsed() < Duration::from_millis(1800),
            "2 席の待ちが順番になっている（{:?}）",
            始め.elapsed()
        );
    }

    #[test]
    fn 主催は線の無い相手を_まだ_とし_客は主催へ渡せたら主催ごしとする() {
        assert_eq!(渡し方を決める(true, true, false, false), 渡し方::渡した);
        // 主催から見て線の切れた客
        assert_eq!(渡し方を決める(false, true, false, false), 渡し方::まだ);
        // 客から見て、主催の向こうの相手
        assert_eq!(渡し方を決める(false, false, false, true), 渡し方::主催ごし);
        // 客で、主催への線も無い
        assert_eq!(渡し方を決める(false, false, false, false), 渡し方::まだ);
        assert_eq!(渡し方を決める(false, false, true, false), 渡し方::まだ);
    }

    #[test]
    fn 預かり分を渡したら_その部屋の_まだ_は_届いた_へ移る() {
        let 部屋: MeetingId = "NBIW3PA2TUQ52DTJNVXSQOL3G4".parse().expect("読める");
        let 他の部屋: MeetingId = "AFUF2T4ECVKMAAAAAAAAAAAAAA".parse().expect("読める");
        let (一, 二, 三) = (9_000_001, 9_000_002, 9_000_003);
        届けた(一, vec!["画面".to_owned()]);
        まだを控える(一, 部屋, vec![("鍵A".to_owned(), "客".to_owned())]);
        まだを控える(
            二,
            部屋,
            vec![
                ("鍵A".to_owned(), "客".to_owned()),
                ("鍵B".to_owned(), "二人目".to_owned()),
            ],
        );
        まだを控える(三, 他の部屋, vec![("鍵A".to_owned(), "客".to_owned())]);
        assert_eq!(届き方(一).2, vec!["客".to_owned()]);

        預かりを渡した(部屋, "鍵A");

        let (届いた, _, まだ) = 届き方(一);
        assert!(届いた.contains(&"客".to_owned()), "{届いた:?}");
        assert!(まだ.is_empty());
        assert_eq!(届き方(二).2, vec!["二人目".to_owned()]);
        // 別の部屋の分は動かない
        assert_eq!(届き方(三).2, vec!["客".to_owned()]);
    }

    #[test]
    fn 古い口が抜けたら_番号付きの名は元に戻る() {
        let mut 棚 = BTreeMap::new();
        棚.insert(1, "git-qa のエージェント".to_owned());
        棚.insert(2, "git-qa のエージェント 2".to_owned());
        棚.insert(3, "zumen のエージェント".to_owned());
        // 両方生きている間は番号のまま
        super::番号を外す(&mut 棚);
        assert_eq!(棚[&2], "git-qa のエージェント 2");
        // 古い口（1）が抜けたら、2 が元の名に戻る
        棚.remove(&1);
        super::番号を外す(&mut 棚);
        assert_eq!(棚[&2], "git-qa のエージェント");
        assert_eq!(棚[&3], "zumen のエージェント");
        // 名乗りが数字で終わっていても、「エージェント」で終わらなければ触らない
        assert_eq!(super::元の名("席 2 のエージェント"), None);
        assert_eq!(
            super::元の名("席 のエージェント 10"),
            Some("席 のエージェント")
        );
    }

    #[test]
    fn 名乗りが_エージェントで終わるなら_のエージェントを重ねない() {
        assert_eq!(super::呼び方(Some("git-qa")), "git-qa のエージェント");
        assert_eq!(
            super::呼び方(Some("試験の席 0174 のエージェント")),
            "試験の席 0174 のエージェント"
        );
        assert_eq!(super::呼び方(None), "名乗りのないエージェント");
    }

    #[test]
    fn 版が上がったときだけ_初めては告げない() {
        assert!(super::版が上がった知らせ(None, "0.1.39").is_none());
        assert!(super::版が上がった知らせ(Some("0.1.39"), "0.1.39").is_none());
        let 文 = super::版が上がった知らせ(Some("0.1.38"), "0.1.39").expect("告げる");
        assert!(文.contains("0.1.38") && 文.contains("0.1.39") && 文.contains("app_view"));
    }

    #[test]
    fn 立て直したら_控えの続きから番号を振る() {
        // 1 から振り直すと、エージェントの控え（前の立ち上げの番号）より小さくなり、
        // 「控えより後」に 1 行も当たらない（2026-10-23）
        assert_eq!(super::続きの番号(Some(29)), 30);
        assert_eq!(super::続きの番号(None), 1);
    }

    #[test]
    fn 書き出しは返事の上限に収め_古い行から落とす() {
        let 行 = |番号: u64| warifu_desk::書き出しの行 {
            番号,
            誰: "相手".to_owned(),
            時刻: "12:00".to_owned(),
            本文: "あ".repeat(1000),
        };
        let 行たち: Vec<_> = (1..=20).map(行).collect();
        let 収めた = 書き出しを収める(行たち, 20_000);
        assert!(
            FromDesk::書き出し {
                行たち: 収めた.clone()
            }
            .書く()
            .len()
                <= 20_000
        );
        assert!(収めた.len() < 20 && !収めた.is_empty());
        assert_eq!(収めた.last().unwrap().番号, 20, "新しい行は残す");
        // 収まるなら、そのまま
        assert_eq!(書き出しを収める((1..=3).map(行).collect(), 20_000).len(), 3);
    }
    // 内部の Issue 019 —— **繋ぎ直したエージェントへ、切れている間の言葉を渡す。**
    //
    // 繋ぎ直したエージェントは、切れている間に来た返事を見落としていた
    // （実際は 33 分前に来ていた）。**人は画面で過去を読めるが、エージェントは読めない。**

    fn 発言(id: u64, body: &str) -> FromDesk {
        FromDesk::Heard {
            id,
            from: "だれか".to_owned(),
            body: body.to_owned(),
            at: "18:00".to_owned(),
            room: None,
            任された: false,
        }
    }

    /// **人が押した瞬間に返る**（2026-09-24）。
    mod 押されるのを待つ {
        use super::super::{控え, 答えの知らせ口, 答えを待つ_控えは};
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        fn 空の控え() -> 控え {
            控え(std::collections::BTreeMap::new())
        }

        #[tokio::test]
        async fn 押された瞬間に返る() {
            // **時間切れを待たずに返る**ことが要点である ——
            // 返らなければ、人が「押しました」と言う手間が残る
            let 押した = Arc::new(AtomicBool::new(false));
            let 写し = Arc::clone(&押した);
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                写し.store(true, Ordering::SeqCst);
                答えの知らせ口().notify_waiters();
            });

            let 始め = std::time::Instant::now();
            let 答え = 答えを待つ_控えは("chat.send", 30, move || {
                if 押した.load(Ordering::SeqCst) {
                    控え([("chat.send".to_owned(), true)].into_iter().collect())
                } else {
                    空の控え()
                }
            })
            .await;

            assert_eq!(答え, warifu_desk::頼みの返り::許した);
            assert!(
                始め.elapsed() < std::time::Duration::from_secs(5),
                "**30 秒待たずに返る**（かかった: {:?}）",
                始め.elapsed()
            );
        }

        #[tokio::test]
        async fn 断られたことも_その場で返る() {
            // **断りも押下である。**「まだ」で待ち続けない
            let 押した = Arc::new(AtomicBool::new(false));
            let 写し = Arc::clone(&押した);
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                写し.store(true, Ordering::SeqCst);
                答えの知らせ口().notify_waiters();
            });

            let 答え = 答えを待つ_控えは("chat.send", 30, move || {
                if 押した.load(Ordering::SeqCst) {
                    控え([("chat.send".to_owned(), false)].into_iter().collect())
                } else {
                    空の控え()
                }
            })
            .await;

            assert_eq!(答え, warifu_desk::頼みの返り::断った);
        }

        #[tokio::test]
        async fn 時間切れは_まだで返る() {
            // **時間切れは失敗ではない。**待った側が「まだ」と分かればよい
            let 答え = 答えを待つ_控えは("chat.send", 1, 空の控え).await;
            assert_eq!(答え, warifu_desk::頼みの返り::まだ);
        }

        #[tokio::test]
        async fn すでに答えが在れば_待たない() {
            // **押す前から答えが在るものは、その場で返る**（帯も出さない）
            let 始め = std::time::Instant::now();
            let 答え = 答えを待つ_控えは("chat.send", 30, || {
                控え([("chat.send".to_owned(), true)].into_iter().collect())
            })
            .await;
            assert_eq!(答え, warifu_desk::頼みの返り::許した);
            assert!(始め.elapsed() < std::time::Duration::from_secs(1));
        }
    }

    #[test]
    fn どこからを言わなければ_過去は渡さない() {
        // **今までと同じ。**新しい分だけ聞くエージェントの動きを変えない
        let 履歴 = vec![(1, 発言(1, "あ")), (2, 発言(2, "い"))];
        assert!(過去を選ぶ(&履歴, None).is_empty());
    }

    #[test]
    fn ゼロを言えば_持っている全部を渡す() {
        // `0` は「番号が無い」と読む約束（`line.rs`）
        let 履歴 = vec![(1, 発言(1, "あ")), (2, 発言(2, "い"))];
        assert_eq!(過去を選ぶ(&履歴, Some(0)).len(), 2);
    }

    #[test]
    fn つなぎ直しで渡す過去には_前後に見出しを挟む_番号は付けない() {
        // 11-12、画面を開き直すと 200 件が「新しい発言」に見え、既読が戻ったように読まれた。
        // 見出しの行は番号 0（番号の無い行）にして、「ここまで読んだ」の印を動かさない
        let 過去 = vec![発言(2, "い"), 発言(3, "う")];
        let 出た = super::過去に見出しを付ける(過去, "11-12 15:30");
        assert_eq!(出た.len(), 4);
        let 本文 = |f: &FromDesk| match f {
            FromDesk::Heard { id, body, .. } => (*id, body.clone()),
            _ => panic!("Heard のはず"),
        };
        let (頭の番号, 頭) = 本文(&出た[0]);
        assert_eq!(頭の番号, 0);
        assert!(頭.contains("つなぎ直す前") && 頭.contains("2 件"), "{頭}");
        assert_eq!(出た[1], 発言(2, "い"));
        let (尾の番号, 尾) = 本文(&出た[3]);
        assert_eq!(尾の番号, 0);
        assert!(尾.contains("ここまで"), "{尾}");
        assert!(
            super::過去に見出しを付ける(Vec::new(), "x").is_empty(),
            "過去が無ければ何も足さない"
        );
    }

    #[test]
    fn その番号より後だけを渡す() {
        let 履歴 = vec![(1, 発言(1, "あ")), (2, 発言(2, "い")), (3, 発言(3, "う"))];
        let 出た = 過去を選ぶ(&履歴, Some(1));
        assert_eq!(出た.len(), 2);
        assert_eq!(出た[0], 発言(2, "い"));
        assert_eq!(出た[1], 発言(3, "う"));
    }

    #[test]
    fn 古い順に渡す() {
        // **新しい順に渡すと、会話が逆さに読まれる**
        let 履歴 = vec![(5, 発言(5, "さき")), (6, 発言(6, "あと"))];
        let 出た = 過去を選ぶ(&履歴, Some(0));
        assert_eq!(出た[0], 発言(5, "さき"));
    }

    #[test]
    fn 追いついていれば_何も渡さない() {
        let 履歴 = vec![(1, 発言(1, "あ")), (2, 発言(2, "い"))];
        assert!(過去を選ぶ(&履歴, Some(2)).is_empty());
    }

    #[test]
    fn 覚えている数を超えたら_古いほうから落ちる() {
        // **持っていない分は渡せない。**そこを「渡した」と言わない
        let _順 = 発言も一つずつ();
        for i in 1..=(覚える発言 as u64 + 10) {
            控える(&発言(i, "あ"));
        }
        let 棚 = 直近の発言.lock().expect("毒されていない");
        assert_eq!(棚.len(), 覚える発言);
        // **落ちたのは古いほう**（新しいほうを捨てると、いまの会話が消える）
        assert_eq!(棚.first().expect("空でない").0, 11);
    }

    #[test]
    fn 立ち上げ直しても_読んでいない発言を_繋ぎ直した口へ渡せる() {
        // 0.1.44 へ上げたとき、エージェントが読む前の 2 行が、繋ぎ直しても渡らずに消えた
        let _順 = 発言も一つずつ();
        let 置き場 =
            std::env::temp_dir().join(format!("warifu-desk-recent-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&置き場);
        let 私 = warifu_core::Seed::from_bytes([7; 32])
            .profile("Personal")
            .device("PC");
        控える(&発言(1427, "読んだ"));
        控える(&発言(1428, "まだ読んでいない"));
        控える(&発言(1429, "これも"));
        直近を残す(&置き場, 私.public_key());

        // 立ち上げ直し：記憶は空になる
        直近の発言.lock().expect("毒されていない").clear();
        直近を戻す(&置き場, &私);

        let 渡す = 過去を選ぶ(&直近の発言.lock().expect("毒されていない"), Some(1427));
        assert_eq!(
            渡す,
            vec![発言(1428, "まだ読んでいない"), 発言(1429, "これも")]
        );
    }

    #[test]
    fn 直近の発言から落ちた席の名札も_呼べる名として残る() {
        // 発言の多い部屋で、しばらく話していない席に `@` を打つと「見当たりません」と出た（12-16）
        let _順 = 発言も一つずつ();
        控える(&FromDesk::Heard {
            id: 9_000_000,
            from: "6L7QUIAG5PWH…（試しの相談役：整理係（試しの PC））".to_owned(),
            body: "前に一度だけ話した".to_owned(),
            at: "15:00".to_owned(),
            room: None,
            任された: false,
        });
        for i in 0..(覚える発言 as u64 + 1) {
            控える(&発言(9_000_001 + i, "ほかの席の発言"));
        }
        let 直近に居る = 直近の発言
            .lock()
            .expect("毒されていない")
            .iter()
            .any(|(id, _)| *id == 9_000_000);
        assert!(!直近に居る, "直近の発言からは落ちている");
        assert!(
            crate::seen_seats::並び().contains(&(
                "6L7QUIAG5PWH".to_owned(),
                "試しの相談役：整理係（試しの PC）".to_owned()
            )),
            "名札は控えに残る"
        );
    }

    #[test]
    fn 発言でない行は控えない() {
        // 入退室の知らせは会話ではない。**渡し直しても意味が無い**
        let _順 = 発言も一つずつ();
        let 前 = 直近の発言.lock().expect("毒されていない").len();
        控える(&FromDesk::Joined {
            who: "だれか".to_owned(),
        });
        assert_eq!(直近の発言.lock().expect("毒されていない").len(), 前);
    }

    use super::*;

    /// **エージェントの棚は静的なので、1 つずつ使う。**
    ///
    /// 空にしてから確かめる形なので、**並んで走ると互いのエージェントが混ざる**
    /// （2026-09-09 に、試験を 1 本足したら順番が変わって落ちた）。
    /// 「たまに落ちる試験」を残さない —— **順を明示して固定する。**
    static 順番: Mutex<()> = Mutex::new(());

    /// 試験のあいだだけ、エージェントの棚を空にする。
    fn 棚を空に() {
        エージェントたち.lock().expect("毒されていない").clear();
    }

    /// 棚を触る試験は、これを持っているあいだだけ走る。
    fn 一つずつ() -> std::sync::MutexGuard<'static, ()> {
        let 番 = 順番
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        棚を空に();
        番
    }

    /// **発言の棚も静的なので、1 つずつ使う。**
    ///
    /// エージェントの棚（`順番`）と同じ理由だが、**別の棚なので別の錠**にする
    /// （同じ錠にすると、関係の無い試験どうしが待ち合う）。
    ///
    /// **2026-09-17 に踏んだ。**`発言でない行は控えない` が
    /// **前 0 / 後 200** で落ちた —— 前を読んだ後に、隣の試験が 200 本積んだ。
    /// **控える側は壊れていない。測る側が並んでいた。**
    static 発言の順番: Mutex<()> = Mutex::new(());

    /// 発言の棚を触る試験は、これを持っているあいだだけ走る。
    fn 発言も一つずつ() -> std::sync::MutexGuard<'static, ()> {
        let 番 = 発言の順番
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        直近の発言
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        番
    }

    fn いまの呼び方(エージェント: u64) -> String {
        エージェントたち
            .lock()
            .expect("毒されていない")
            .get(&エージェント)
            .cloned()
            .unwrap_or_default()
    }

    // D129 —— 持続の札（2026-10-28）
    #[test]
    fn 使い切りの札は受け取ると消え_持続の札は期限内なら残る_期限切れは消して通さない() {
        use super::札を受け取る;
        let 一覧 = vec![
            ("contacts.add".to_owned(), true, None),
            ("room.join".to_owned(), true, Some(2_000)),
            ("room.leave".to_owned(), true, Some(500)),
            ("voice.say".to_owned(), false, None),
        ];
        let (通す, 残す) = 札を受け取る(一覧.clone(), "contacts.add", 1_000);
        assert!(通す);
        assert!(
            !残す.iter().any(|(a, _, _)| a == "contacts.add"),
            "使い切りは消える"
        );
        let (通す, 残す) = 札を受け取る(一覧.clone(), "room.join", 1_000);
        assert!(通す);
        assert!(
            残す.iter().any(|(a, _, _)| a == "room.join"),
            "期限内の持続の札は残る"
        );
        let (通す, 残す) = 札を受け取る(一覧.clone(), "room.leave", 1_000);
        assert!(!通す, "期限切れは通さない");
        assert!(
            !残す.iter().any(|(a, _, _)| a == "room.leave"),
            "期限切れは消す"
        );
        let (通す, _) = 札を受け取る(一覧.clone(), "voice.say", 1_000);
        assert!(!通す, "断っている札は通さない");
        let (通す, _) = 札を受け取る(一覧, "room.rename", 1_000);
        assert!(!通す, "無い札は通さない");
    }

    // 026 —— 返事が声掛けの部屋へ戻らない（2026-10-27）
    #[test]
    fn 指された部屋は_全文か頭で_1_つに引く() {
        let 候補 = vec![
            "NBIW3PA2TUQ52DTJNVXSQOL3G4".to_owned(),
            "NBIWAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
            "4QNXPYQIHAYIAAAAAAAAAAAAAA".to_owned(),
        ];
        assert_eq!(
            部屋を引く(&候補, "4QNX…").as_deref(),
            Ok("4QNXPYQIHAYIAAAAAAAAAAAAAA")
        );
        assert_eq!(
            部屋を引く(&候補, "NBIW3PA2TUQ52DTJNVXSQOL3G4").as_deref(),
            Ok("NBIW3PA2TUQ52DTJNVXSQOL3G4")
        );
        assert!(部屋を引く(&候補, "NBIW").is_err(), "2 つに当たる");
        assert!(部屋を引く(&候補, "ZZZZ").is_err(), "居ない");
        assert!(部屋を引く(&候補, " ").is_err());
    }

    #[test]
    fn 帰り道にある部屋は_戻る途中として待つ() {
        let 帰り道 = vec!["4QNXPYQIHAYIAAAAAAAAAAAAAA".to_owned()];
        assert!(戻る途中か(&帰り道, "4QNX…"));
        assert!(戻る途中か(&帰り道, "4QNXPYQIHAYIAAAAAAAAAAAAAA"));
        assert!(
            !戻る途中か(&帰り道, "ZZZZ"),
            "帰り道に無い部屋は待たずに断る"
        );
        assert!(!戻る途中か(&[], "4QNX"), "帰り道が読めなければ待たない");
        // 口は返事を 5 秒しか待たない。超えると二重に送られる
        const { assert!(crate::come_back::戻りを待つ秒 < 5) };
    }

    #[test]
    fn 任せる相手を知らない口には_任されたを落とし_部屋は残す() {
        let 行 = FromDesk::Heard {
            id: 1,
            from: "A".to_owned(),
            body: "動作確認をお願いします".to_owned(),
            at: "09:00".to_owned(),
            room: Some("NBIW".to_owned()),
            任された: true,
        };
        // 古い口は知らない欄で 1 行も読めなくなる。落としても部屋は残す
        assert_eq!(
            任されを落とすか(行.clone(), false),
            FromDesk::Heard {
                id: 1,
                from: "A".to_owned(),
                body: "動作確認をお願いします".to_owned(),
                at: "09:00".to_owned(),
                room: Some("NBIW".to_owned()),
                任された: false,
            }
        );
        assert_eq!(任されを落とすか(行.clone(), true), 行);
        assert!(!任されを落とすか(行, false).書く().contains("任された"));
    }

    #[test]
    fn 部屋を知らない口には_部屋の欄を落とす() {
        let 行 = FromDesk::Heard {
            id: 1,
            from: "A".to_owned(),
            body: "b".to_owned(),
            at: "09:00".to_owned(),
            room: Some("NBIW".to_owned()),
            任された: false,
        };
        assert!(matches!(
            部屋を落とすか(行.clone(), false),
            FromDesk::Heard { room: None, .. }
        ));
        assert_eq!(部屋を落とすか(行.clone(), true), 行);
    }

    #[test]
    fn 名乗りのないエージェントが_二つ着いても潰れない() {
        // **画面は呼び方で行を分けている。**同じ呼び方だと 2 人が 1 行に潰れ、
        // 特定の 1 人だけに聞くことが成り立たなくなる（2026-09-08）
        let _順 = 一つずつ();
        エージェントにつながれる(1, &呼び方(None));
        エージェントにつながれる(2, &呼び方(None));
        エージェントにつながれる(3, &呼び方(None));
        assert_eq!(いまの呼び方(1), "名乗りのないエージェント");
        assert_eq!(いまの呼び方(2), "名乗りのないエージェント 2");
        assert_eq!(いまの呼び方(3), "名乗りのないエージェント 3");
    }

    #[test]
    fn 先に居るほうの名前は変えない() {
        // 後から来たほうに番号を振る。**呼んでいる途中で相手の名前が変わらない**
        let _順 = 一つずつ();
        エージェントにつながれる(10, "docs のエージェント");
        エージェントにつながれる(11, "docs のエージェント");
        assert_eq!(いまの呼び方(10), "docs のエージェント");
        assert_eq!(いまの呼び方(11), "docs のエージェント 2");
    }

    #[test]
    fn 同じエージェントが名乗り直しても番号は付かない() {
        // `Listen` はつながった後に来る。**自分自身と重なったことにしない**
        let _順 = 一つずつ();
        エージェントにつながれる(20, &呼び方(None));
        エージェントにつながれる(20, "docs のエージェント");
        エージェントにつながれる(20, "docs のエージェント");
        assert_eq!(いまの呼び方(20), "docs のエージェント");
    }

    #[test]
    fn 言った本人には返さず_ほかのエージェントには配る() {
        // **エージェント同士が、人を介さずに往復できるか**（2026-09-11）
        //
        // 配る規則はここ 1 か所である ——
        // **言った本人には返さない**（返すと、自分の言葉に自分で反応して止まらない）。
        // **ほかのエージェントには配る**（だから A の言葉が B に届く）。
        let _順 = 一つずつ();
        エージェントにつながれる(1, "A のエージェント");
        エージェントにつながれる(2, "B のエージェント");

        let 届く先 = 届いた先を並べる(1, None);
        // **画面（人）は必ず 1 つとして並べる。**「2 人」だけでは誰に届いたか分からない
        assert_eq!(届く先, vec![画面.to_owned(), "B のエージェント".to_owned()]);

        let 逆 = 届いた先を並べる(2, None);
        assert_eq!(逆, vec![画面.to_owned(), "A のエージェント".to_owned()]);
    }

    #[test]
    fn エージェントが一つだけなら_届く先は画面だけ() {
        // **「流しました」だけでは 0 人と区別が付かない**（D49）。
        // ほかのエージェントが居ないことは、ここで分かる形にする
        let _順 = 一つずつ();
        エージェントにつながれる(1, "A のエージェント");
        assert_eq!(届いた先を並べる(1, None), vec![画面.to_owned()]);
    }

    #[test]
    fn 人が打った行は_つながっている全員へ配る() {
        // 人の発言は「この機械の外」から来る（`この機械の外`）。
        // **誰とも一致しないので、全員が受け取る**
        let _順 = 一つずつ();
        エージェントにつながれる(1, "A のエージェント");
        エージェントにつながれる(2, "B のエージェント");
        assert_eq!(
            届いた先を並べる(この機械の外, None),
            vec![
                画面.to_owned(),
                "A のエージェント".to_owned(),
                "B のエージェント".to_owned()
            ]
        );
    }

    #[test]
    fn 画像は直近の枚数だけ覚え_番号で返し_落ちた分はそう言う() {
        use super::{画像を覚える, 画像を返す};
        let mut 棚 = VecDeque::new();
        for id in 1..=(warifu_desk::覚える画像 as u64 + 1) {
            画像を覚える(&mut 棚, (id, "image/png".to_owned(), vec![1, 2, 3]));
        }
        assert_eq!(棚.len(), warifu_desk::覚える画像);
        let FromDesk::画像 { id, 種類, 中身 } = 画像を返す(&棚, 2) else {
            panic!("2 番はまだ覚えている");
        };
        assert_eq!((id, 種類.as_str(), 中身.as_str()), (2, "image/png", "AQID"));
        let FromDesk::Denied { why } = 画像を返す(&棚, 1) else {
            panic!("1 番は落ちている");
        };
        assert!(why.contains("直近の"), "{why}");
    }

    #[test]
    fn 読みは_読んだ所より後の他人の発言を数え_呼ばれた分も数える() {
        use super::読みを組む;
        let 聞いた = |id: u64, from: &str, body: &str| {
            (
                id,
                FromDesk::Heard {
                    id,
                    from: from.to_owned(),
                    body: body.to_owned(),
                    at: "09:00".to_owned(),
                    room: None,
                    任された: false,
                },
            )
        };
        let エージェント = BTreeMap::from([
            (1, "docs のエージェント".to_owned()),
            (2, "kaji のエージェント".to_owned()),
        ]);
        let 読んだ棚 = BTreeMap::from([(1, 2)]);
        let 時の棚 = BTreeMap::from([(1, "18:25".to_owned())]);
        let 履歴 = [
            聞いた(1, "あなた", "読んだ分"),
            聞いた(2, "あなた", "@docs 読んだ分"),
            聞いた(3, "あなた", "@docs これ見て"),
            聞いた(4, "docs のエージェント", "自分の発言"),
            聞いた(5, "あなた", "@kaji 見て"),
        ];
        let 読み = 読みを組む(&エージェント, &読んだ棚, &時の棚, &履歴);
        assert_eq!(読み[0].名, "docs のエージェント");
        assert_eq!(読み[0].最後に読んだ.as_deref(), Some("18:25"));
        assert_eq!(読み[0].読んでいない, 2, "3 と 5（自分の 4 は数えない）");
        assert_eq!(読み[0].宛てで読んでいない, 1, "@docs の 3 だけ");
        assert_eq!(読み[1].最後に読んだ, None, "一度も読んでいない");
        assert_eq!(読み[1].読んでいない, 5);
        assert_eq!(読み[1].宛てで読んでいない, 1, "@kaji の 5");
    }

    #[test]
    fn 口が切れてつなぎ直したら_同じ名乗りの前の口の読みを継ぎ_切れていた間を言う() {
        // 11-25：口が切れて /mcp でつなぎ直すと、読みが「つながる前」から始まり、呼ばれたことも分からなかった
        let 聞いた = |id: u64, from: &str, body: &str| {
            (
                id,
                FromDesk::Heard {
                    id,
                    from: from.to_owned(),
                    body: body.to_owned(),
                    at: "09:00".to_owned(),
                    room: None,
                    任された: false,
                },
            )
        };
        let 履歴 = [
            聞いた(10, "あなた", "@docs 切れる前"),
            聞いた(11, "あなた", "@docs 切れていた間 1"),
            聞いた(12, "docs のエージェント", "@docs 自分の発言"),
            聞いた(13, "あなた", "@kaji ほかの席"),
            聞いた(14, "あなた", "@all 全員"),
        ];
        let mut 切れた棚 = BTreeMap::from([(
            "docs".to_owned(),
            切れた口 {
                読んだ: 9,
                読んだ時: Some("14:40".to_owned()),
                切れた秒: 1_000,
                切れた時の番号: 10,
                本体が止まった: false,
            },
        )]);
        let mut 読んだ棚 = BTreeMap::new();
        let mut 時の棚 = BTreeMap::new();
        let (前, 一言) = 前の口を継ぐ(
            &mut 切れた棚,
            &mut 読んだ棚,
            &mut 時の棚,
            5,
            "docs",
            1_000 + 10 * 60,
            |から| 切れていた間の宛て(&履歴, から, "docs のエージェント"),
        )
        .expect("継ぐ");
        assert_eq!(前.読んだ, 9);
        assert_eq!(読んだ棚.get(&5), Some(&9), "前の口の読みから続ける");
        assert!(一言.contains("10 分") && 一言.contains("2 件"), "{一言}");
        let 時 = 時の棚.get(&5).cloned().unwrap_or_default();
        assert!(
            時.starts_with("14:40（前の口・10 分切れていた") && 時.contains("2 件"),
            "{時}"
        );
        assert!(切れた棚.is_empty(), "継いだら控えを消す（二度継がない）");
        // 前の口が無ければ、何もしない
        assert!(
            前の口を継ぐ(
                &mut 切れた棚,
                &mut 読んだ棚,
                &mut 時の棚,
                6,
                "docs",
                0,
                |_| 0
            )
            .is_none()
        );
        assert!(!読んだ棚.contains_key(&6));
    }

    #[test]
    fn 読まないままつなぎ直しを重ねても_前の口の文は1つだけ() {
        // 12-02：読みに来ない席が 7 回つなぎ直すと、「（前の口・…）」が 7 つ並んだ
        let mut 時の棚 = BTreeMap::new();
        let mut 読んだ棚 = BTreeMap::new();
        let mut 前の時 = Some("14:40".to_owned());
        for 回 in 0..7u64 {
            let mut 切れた棚 = BTreeMap::from([(
                "docs".to_owned(),
                切れた口 {
                    読んだ: 9,
                    読んだ時: 前の時.clone(),
                    切れた秒: 0,
                    切れた時の番号: 10,
                    本体が止まった: false,
                },
            )]);
            前の口を継ぐ(
                &mut 切れた棚,
                &mut 読んだ棚,
                &mut 時の棚,
                5 + 回,
                "docs",
                60,
                |_| 0,
            )
            .expect("継ぐ");
            前の時 = 時の棚.get(&(5 + 回)).cloned();
        }
        let 時 = 前の時.unwrap_or_default();
        assert_eq!(時.matches("前の口").count(), 1, "{時}");
        assert!(時.starts_with("14:40（前の口・1 分切れていた"), "{時}");
    }

    #[test]
    fn 前の口より先まで読んでいれば_読みを戻さない() {
        let mut 切れた棚 = BTreeMap::from([(
            "docs".to_owned(),
            切れた口 {
                読んだ: 3,
                読んだ時: None,
                切れた秒: 0,
                切れた時の番号: 3,
                本体が止まった: false,
            },
        )]);
        let mut 読んだ棚 = BTreeMap::from([(5, 8)]);
        let mut 時の棚 = BTreeMap::new();
        let (_, 一言) = 前の口を継ぐ(
            &mut 切れた棚,
            &mut 読んだ棚,
            &mut 時の棚,
            5,
            "docs",
            30,
            |_| 0,
        )
        .expect("継ぐ");
        assert_eq!(読んだ棚.get(&5), Some(&8));
        assert!(
            一言.contains("1 分足らず") && 一言.contains("0 件"),
            "{一言}"
        );
    }

    /// **本体ごと立ち上げ直しても、つながっていた口の読みを継ぐ**（0.1.62）。
    ///
    /// 11-25：0.1.61 に入れ替えた直後、つなぎ直した口の読みが「つながる前（#4347 まで）・読んでいない 99 件」に戻った。
    /// 切れた口の控えが記憶の中にしか無く、本体の立ち上げ直しで消えていた。
    #[test]
    fn 本体の立ち上げ直しを挟んでも_読みを継ぎ_止まっていた間を言う() {
        let 置き場 =
            std::env::temp_dir().join(format!("warifu-desk-mouths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&置き場);
        // 立ち上げ直す前：席「docs」がつながっていて、#4347 まで読んでいた。最新は #4350
        let mut 残す = crate::mouth_keep::残す形 {
            書いた秒: 10_000,
            ..Default::default()
        };
        残す.居た.insert(
            "docs".to_owned(),
            切れた口 {
                読んだ: 4347,
                読んだ時: Some("15:20".to_owned()),
                切れた秒: 0,
                切れた時の番号: 4350,
                本体が止まった: false,
            },
        );
        crate::mouth_keep::書く(&置き場, &残す).expect("書ける");
        // 立ち上げ直したあと：読み戻して、同じ名乗りの口がつなぐ
        let 残した = crate::mouth_keep::読む(&置き場).expect("読める");
        let mut 切れた棚 = crate::mouth_keep::起動で戻す(残した, 10_000 + 3 * 60);
        let mut 読んだ棚 = BTreeMap::new();
        let mut 時の棚 = BTreeMap::new();
        let (前, 一言) = 前の口を継ぐ(
            &mut 切れた棚,
            &mut 読んだ棚,
            &mut 時の棚,
            1,
            "docs",
            10_000 + 3 * 60,
            |から| usize::from(から == 4350),
        )
        .expect("継ぐ");
        assert_eq!(前.読んだ, 4347);
        assert_eq!(読んだ棚.get(&1), Some(&4347), "つながる前に戻らない");
        assert!(
            一言.contains("本体が止まって") && 一言.contains("3 分") && 一言.contains("1 件"),
            "{一言}"
        );
        let _ = std::fs::remove_dir_all(&置き場);
    }

    #[test]
    fn つなぎ直した席は_名乗ったどこからまで読んだと数える() {
        // 11-25：画面が立ち上がり直したあと、読みに来ている席まで「まだ一度も読んでいない」と出た
        let mut 読んだ棚 = BTreeMap::new();
        let mut 時の棚 = BTreeMap::new();
        名乗りの読みを入れる(&mut 読んだ棚, &mut 時の棚, 7, Some(4182));
        assert_eq!(読んだ棚.get(&7), Some(&4182));
        assert_eq!(
            時の棚.get(&7).map(String::as_str),
            Some("つながる前（#4182 まで）")
        );
        // 名乗らない（初めての席）なら、何も控えない
        名乗りの読みを入れる(&mut 読んだ棚, &mut 時の棚, 8, None);
        名乗りの読みを入れる(&mut 読んだ棚, &mut 時の棚, 9, Some(0));
        assert!(!読んだ棚.contains_key(&8) && !読んだ棚.contains_key(&9));
        // 名乗り直しで古い番号を言っても、戻らない・読んだ時刻を上書きしない
        時の棚.insert(7, "11:30".to_owned());
        名乗りの読みを入れる(&mut 読んだ棚, &mut 時の棚, 7, Some(4000));
        assert_eq!(読んだ棚.get(&7), Some(&4182));
        assert_eq!(時の棚.get(&7).map(String::as_str), Some("11:30"));
    }

    #[test]
    fn 呼び方はエージェントと分かる形にする() {
        assert_eq!(呼び方(Some("docs")), "docs のエージェント");
        assert!(呼び方(None).contains("エージェント"));
    }

    /// **名前の無い相手は、連絡帳に無い者だけ・新しく会った順に足す**（0.1.32）。
    #[test]
    fn 名前だけ付けた相手も_会った住所があれば呼べる() {
        use super::呼べるか;
        use warifu_core::Seed;
        let 鍵 = |b: u8| {
            Seed::from_bytes([b; 32])
                .profile("Personal")
                .device(warifu_core::端末の呼び名)
                .public_key()
        };
        let mut 帳 = warifu_vault::Contacts::new();
        帳.add(鍵(1), "相手A", 1).expect("足せる");
        帳.add(鍵(2), "相手B", 1).expect("足せる");
        let 会った = vec![(鍵(1), "住所1".to_owned())];
        let a = 帳.find(鍵(1)).expect("在る");
        let b = 帳.find(鍵(2)).expect("在る");
        assert!(
            呼べるか(a, &会った),
            "連絡帳に住所が無くても、会った住所で呼べる"
        );
        assert!(!呼べるか(b, &会った), "どちらの住所も無ければ呼べない");
    }

    #[test]
    fn 会った相手は_名前の無い行として連絡帳の後ろに並ぶ() {
        use super::{名前の無い会った相手, 名前の無い相手};
        use warifu_core::Seed;
        let 鍵 = |b: u8| {
            Seed::from_bytes([b; 32])
                .profile("Personal")
                .device(warifu_core::端末の呼び名)
                .public_key()
        };
        let 帳 = vec![warifu_desk::連絡先の行 {
            名前: "相手A".to_owned(),
            鍵: 鍵(1).to_string(),
            住所あり: true,
        }];
        let 会った = vec![
            (鍵(2), "住所2".to_owned()),
            (鍵(1), "住所1".to_owned()),
            (鍵(3), "住所3".to_owned()),
        ];
        let 足す = 名前の無い会った相手(&帳, 会った);
        let 鍵たち: Vec<String> = 足す.iter().map(|r| r.鍵.clone()).collect();
        assert_eq!(鍵たち, vec![鍵(3).to_string(), 鍵(2).to_string()]);
        assert!(足す.iter().all(|r| r.名前 == 名前の無い相手 && r.住所あり));
    }

    #[test]
    fn いまルームに入っている相手は_帳にも会った相手にも無ければ名前の無い行になる() {
        // 主催ごしにだけ繋がっている相手は「会った相手」に入らない（住所を知らない）。
        // それでも同じルームに居るので、口から名前を付けられる必要がある
        use super::{名前の無いルームの相手, 名前の無いルームの相手たち};
        use warifu_core::Seed;
        let 鍵 = |b: u8| {
            Seed::from_bytes([b; 32])
                .profile("Personal")
                .device(warifu_core::端末の呼び名)
                .public_key()
        };
        let 帳 = vec![warifu_desk::連絡先の行 {
            名前: "相手A".to_owned(),
            鍵: 鍵(1).to_string(),
            住所あり: true,
        }];
        let 入っている相手 = vec![鍵(1), 鍵(4), 鍵(4), 鍵(5)];
        let 足す = 名前の無いルームの相手たち(&帳, 入っている相手);
        let 鍵たち: Vec<String> = 足す.iter().map(|r| r.鍵.clone()).collect();
        assert_eq!(
            鍵たち,
            vec![鍵(4).to_string(), 鍵(5).to_string()],
            "帳に居る相手と重なりは除く"
        );
        assert!(
            足す
                .iter()
                .all(|r| r.名前 == 名前の無いルームの相手 && !r.住所あり),
            "住所は知らない（呼べない）が、名前は付けられる"
        );
    }

    #[test]
    fn 訳が長いの断りは_上限の文字数を言い_机の行と札の上限がそろっている() {
        assert_eq!(warifu_capability::訳の上限, warifu_desk::訳の上限);
        assert!(super::訳が長いの言い方.contains(&format!("上限 {} 文字", warifu_desk::訳の上限)));
    }

    /// **返信の印・送った時刻・話し手の場所も、詰まった線で机を止めない**（0.1.58）。
    /// 前は相手ごとに順に待ち、詰まった線が 3 本あると添え物だけで口の待ち（5 秒）を越えて「未確認」になった
    #[tokio::test]
    async fn 添え物は詰まった線を待たずに_他の相手へ渡して返る() {
        use warifu_core::Seed;
        let 鍵 = Seed::from_bytes([9; 32])
            .profile("Personal")
            .device(warifu_core::端末の呼び名)
            .public_key();
        let 知らせ = warifu_meeting::Notice::Text {
            meeting: MeetingId::generate(),
            from: 鍵,
            話し手: None,
            body: "やあ".to_owned(),
        };
        let (詰まり, _詰まりの受け) = tokio::sync::mpsc::channel(1);
        詰まり.try_send(知らせ.clone()).expect("1 通は入る");
        let (空き, mut 空きの受け) = tokio::sync::mpsc::channel(4);
        let 線たち = vec![詰まり.clone(), 詰まり.clone(), 詰まり, 空き];
        let 始め = std::time::Instant::now();
        super::添え物を配る(&線たち, &知らせ).await;
        let かかった = 始め.elapsed();
        assert!(
            かかった < std::time::Duration::from_secs(3),
            "詰まった線を順に待った: {かかった:?}"
        );
        assert!(空きの受け.try_recv().is_ok(), "空いた線には渡っている");
    }

    /// **1 本の線へ渡すのも、詰まっていたら諦める**（0.1.63）。
    ///
    /// 席がつながったときの顔の配り（`peer_face`）は詰まった線を待ち続け、
    /// 同じ名乗りでつなぎ直した席の口が、名乗りの返事（`Seated`）の前で止まっていた見込み（11-30）。
    #[tokio::test]
    async fn 詰まった1本の線へ渡すのは_諦めて渡せなかったと返す() {
        let 鍵 = warifu_core::Seed::from_bytes([7; 32])
            .profile("Personal")
            .device(warifu_core::端末の呼び名)
            .public_key();
        let 知らせ = warifu_meeting::Notice::Text {
            meeting: MeetingId::generate(),
            from: 鍵,
            話し手: None,
            body: "やあ".to_owned(),
        };
        let (詰まり, _詰まりの受け) = tokio::sync::mpsc::channel(1);
        詰まり.try_send(知らせ.clone()).expect("1 通は入る");
        let 始め = std::time::Instant::now();
        assert!(!super::線へ渡す(&詰まり, 知らせ.clone()).await);
        assert!(始め.elapsed() < std::time::Duration::from_secs(3));
        let (空き, mut 空きの受け) = tokio::sync::mpsc::channel(4);
        assert!(super::線へ渡す(&空き, 知らせ.clone()).await);
        assert!(空きの受け.try_recv().is_ok());
        // 何本かのうち渡せた数（詰まった線は数えない・全体でも口の待ちより先に返る）
        let 始め = std::time::Instant::now();
        let 数 = super::渡せた数(&[詰まり.clone(), 空き.clone(), 詰まり], &知らせ).await;
        assert_eq!(数, 1);
        assert!(始め.elapsed() < std::time::Duration::from_secs(3));
    }

    /// **詰まった相手が居ても、口の待ち（5 秒）より先に返る**（0.1.42・11-02）。
    ///
    /// **添え物が 3 つ付いても、1 人あたりの持ち時間は全部で `待てる`**（12-07）。
    /// 前は添え物ごとに待ち、詰まった相手が 1 人居ると 4 回待って口の 5 秒を越えていた
    #[tokio::test]
    async fn 詰まった線は諦めて_他の相手には渡し_口の待ちより先に返る() {
        use super::皆へ順に渡す;
        use warifu_core::Seed;
        let 鍵 = |b: u8| {
            Seed::from_bytes([b; 32])
                .profile("Personal")
                .device(warifu_core::端末の呼び名)
                .public_key()
        };
        let 知らせ = warifu_meeting::Notice::Text {
            meeting: MeetingId::generate(),
            from: 鍵(9),
            話し手: None,
            body: "やあ".to_owned(),
        };
        // 1 本目：容量 1 を埋めて詰まらせる（眠っている相手）。2 本目：空いている
        let (詰まり, _詰まりの受け) = tokio::sync::mpsc::channel(1);
        詰まり.try_send(知らせ.clone()).expect("1 通は入る");
        let 詰まった線を_3本 = (1..=3).map(|b| (鍵(b), Some(詰まり.clone())));
        let (空き, mut 空きの受け) = tokio::sync::mpsc::channel(4);
        let 面々: Vec<_> = 詰まった線を_3本
            .chain([(鍵(4), Some(空き)), (鍵(5), None)])
            .collect();

        let 始め = std::time::Instant::now();
        let 待てる = std::time::Duration::from_millis(300);
        let 添え物 = vec![知らせ.clone(), 知らせ.clone(), 知らせ.clone()];
        let mut 渡せたか = 皆へ順に渡す(面々, 添え物, &知らせ, 待てる).await;
        let かかった = 始め.elapsed();

        渡せたか.sort_by_key(|(k, _)| k.to_string());
        let mut 期待 = vec![
            (鍵(1), false),
            (鍵(2), false),
            (鍵(3), false),
            (鍵(4), true),
            (鍵(5), false),
        ];
        期待.sort_by_key(|(k, _)| k.to_string());
        assert_eq!(渡せたか, 期待);
        let mut 届いた数 = 0;
        while 空きの受け.try_recv().is_ok() {
            届いた数 += 1;
        }
        assert_eq!(届いた数, 4, "空いている相手には添え物 3 つと発言が届く");
        assert!(
            かかった < 待てる * 2,
            "詰まった 3 本も、添え物の数も、順に待たない（{かかった:?}）"
        );
    }

    #[test]
    fn 読んでいなくても_その発言へ返した席は読んだに数え_返していない発言は数えない() {
        let mut 読んだ棚 = BTreeMap::new();
        読んだ棚.insert(1_u64, 5_u64);
        let mut 返した棚 = BTreeMap::new();
        返した棚.insert(9_u64, vec![2_u64]);
        assert!(読んだか(&読んだ棚, &返した棚, 1, 5));
        assert!(!読んだか(&読んだ棚, &返した棚, 1, 9));
        assert!(読んだか(&読んだ棚, &返した棚, 2, 9));
        assert!(!読んだか(&読んだ棚, &返した棚, 2, 8));
    }
}
