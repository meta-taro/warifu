//! MCP の口。**すべての呼び出しが関所を通る。**
//!
//! `issues/008` の続き。roadmap Phase 3 の「MCP Adapter」と
//! PRD §12-2 の「**モデルから直接 tool を呼ばせない / policy engine 経由**」。
//!
//! AI が受信箱を人のように扱えることが、この口の目的である。
//! **だが、何をしてよいかを AI が決めてよいわけではない。**

use warifu_calendar::{Calendar, Event, Span};
use warifu_capability::{Action, Gate, Grant};
use warifu_mcp::{OpenArgs, SlotsArgs, Warifu, subject};
use warifu_read::{
    Body, Extract, Kind, Priority, Received, RuleDraft, RuleStore, SenderId, Source,
};

const 目印: &str = "SHIRUSHI-本文-mcp-3e7a";

fn 受信箱() -> Vec<Received> {
    vec![Received::new(
        Source::Imap,
        SenderId::new("billing@例").unwrap(),
        1_756_000_000,
        Body::new(format!("請求書 {目印}\n合計 12,000 円\n").into_bytes()),
    )]
}

fn 規則() -> RuleStore {
    let mut 棚 = RuleStore::new();
    棚.approve(
        RuleDraft::new(
            SenderId::new("billing@例").unwrap(),
            Kind::new("invoice").unwrap(),
        )
        .marker("請求書")
        .priority(Priority::High)
        .action_required(true)
        .extract(Extract::new("金額", "合計 ")),
    )
    .unwrap();
    棚
}

/// 指定した動作だけを許した関所。
fn 札を出す(動作: &[&str]) -> Gate {
    let mut 関所 = Gate::new();
    for a in 動作 {
        関所.issue(Grant::new(
            subject(),
            Action::new(a).unwrap(),
            1_798_761_600,
        ));
    }
    関所
}

fn 用意(動作: &[&str]) -> Warifu {
    Warifu::new(受信箱(), 規則(), 札を出す(動作), 1_756_000_000)
}

/// **その OS で使える机の口**を作る（`gh issue 15`）。
///
/// Windows の名前付きパイプは「場所」ではなく**名前**なので、
/// `C:\…\Temp\warifu-mcp-x.sock` は**名前として不正**である
/// （`受け口::開く` が `code: 123 / InvalidFilename` で落ちる）。
/// **2026-09-14 に Windows の人が実測して `cargo test` が 7 件落ちた。**
fn 試験の机(名: &str) -> std::path::PathBuf {
    // **走るたびに別の口にする**（2026-09-16 に踏んだ）。
    //
    // 名前だけで決めていたので、**試験実行が 2 つ重なると口を取り合って落ちた** ——
    // `AddrInUse`（「この機械はもう開いています」）。
    // 手元で `cargo test` を回している最中に commit のゲートが走っただけで起きる。
    // **落ちた理由がコードに見えないので、いちばん時間を食う形**である。
    let 走り = std::process::id();
    #[cfg(windows)]
    {
        std::path::PathBuf::from(format!(r"\\.\pipe\warifu-mcp-{名}-{走り}"))
    }
    #[cfg(not(windows))]
    {
        std::env::temp_dir().join(format!("warifu-mcp-{名}-{走り}.sock"))
    }
}

/// **控えの置き場所**（`heard/<名乗り>` の親）。**口の親フォルダを使わない。**
fn 試験の控え(名: &str) -> std::path::PathBuf {
    // **口と同じ理由で、走るたびに別にする**（重なった実行の控えを読まない）
    std::env::temp_dir().join(format!("warifu-mcp-控え-{名}-{}", std::process::id()))
}

#[tokio::test]
async fn 札が無ければ一覧すら出せない() {
    // **既定は拒否。**MCP の口だからといって素通りしない
    let 口 = 用意(&[]);

    let 結果 = 口.inbox_list().await;

    assert!(結果.is_err(), "札が無いのに一覧が出ました");
    assert!(format!("{結果:?}").contains("が無いので断りました"));
}

#[tokio::test]
async fn 札があれば一覧が出る() {
    let 口 = 用意(&["inbox.list"]);

    let 一覧 = 口.inbox_list().await.unwrap();

    assert!(一覧.contains("billing@例"));
    assert!(一覧.contains("invoice"), "規則が当たっていません: {一覧}");
    assert!(一覧.contains("要"), "要判断が出ていません: {一覧}");
}

#[tokio::test]
async fn 一覧に_ヘッダの仕分けの札が出る() {
    // 規則（種別）とは別に、**画面の受信箱と同じ札**を並べる。
    // 規則が空の機械では種別が全部 unknown になり、エージェントが何も選べなかった
    let 通 = 受信箱()
        .into_iter()
        .map(|r| {
            r.with_仕分け(warifu_read::仕分け {
                札: warifu_read::札::請求,
                理由: vec!["件名に「請求」（差出人の申告）".into()],
            })
        })
        .collect();
    let 口 = Warifu::new(
        通,
        RuleStore::new(),
        札を出す(&["inbox.list"]),
        1_756_000_000,
    );

    let 一覧 = 口.inbox_list().await.unwrap();

    let 見出し = 一覧.lines().next().unwrap();
    assert!(見出し.ends_with("\t仕分け"), "{一覧}");
    assert!(一覧.lines().nth(1).unwrap().ends_with("\t請求"), "{一覧}");
}

/// **どの箱から読んだか**（0.1.69）。受信箱のほかの箱も読む口の通があると、送信元の次に「在りか」が出る。
/// 受信箱だけの通しか無ければ列を出さない（今までと同じ表）。inbox_open の頭にも付く。
#[tokio::test]
async fn 受信箱のほかの箱から読んだ通は_一覧と開いた頭に在りかが出る() {
    let 受信箱だけ = 用意(&["inbox.list"]).inbox_list().await.unwrap();
    assert!(!受信箱だけ.contains("在りか"), "{受信箱だけ}");

    let mut 通 = 受信箱();
    通.push(
        Received::new(
            Source::Imap,
            SenderId::new("client@example.com").unwrap(),
            1_756_000_100,
            Body::new(b"hello".to_vec()),
        )
        .with_在りか(vec!["請求書".into(), "Important".into()]),
    );
    let 口 = Warifu::new(
        通,
        RuleStore::new(),
        札を出す(&["inbox.list", "inbox.open.raw"]),
        1_756_000_000,
    );
    let 一覧 = 口.inbox_list().await.unwrap();
    let mut 行 = 一覧.lines();
    assert!(
        行.next()
            .unwrap()
            .starts_with("番号\t送信元\t在りか\t件名\t種別"),
        "{一覧}"
    );
    assert!(
        行.next().unwrap().starts_with("0\tbilling@例\tINBOX\t"),
        "{一覧}"
    );
    assert!(
        行.next()
            .unwrap()
            .starts_with("1\tclient@example.com\t請求書・Important\t"),
        "{一覧}"
    );

    let 開いた = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 1,
            level: "raw".into(),
        }))
        .await
        .unwrap();
    assert!(
        開いた.starts_with("在りか\t請求書・Important\nhello"),
        "{開いた}"
    );
    let 受信箱の通 = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 0,
            level: "raw".into(),
        }))
        .await
        .unwrap();
    assert!(!受信箱の通.contains("在りか"), "{受信箱の通}");
}

/// **件名は、原文を読める席にだけ出す**（0.1.58）。依頼のメールを探すのに 1 通ずつ開くしかなかった
#[tokio::test]
async fn 件名は_原文を読む札があるときだけ一覧に出て_無ければ札の名を言う() {
    let 通 = || {
        受信箱()
            .into_iter()
            .map(|r| {
                r.with_claims(warifu_read::Claims::new().with("Subject", "ページ削除のお願い"))
            })
            .collect::<Vec<_>>()
    };
    let 読めない = Warifu::new(
        通(),
        RuleStore::new(),
        札を出す(&["inbox.list"]),
        1_756_000_000,
    );
    let 一覧 = 読めない.inbox_list().await.unwrap();
    assert!(!一覧.contains("ページ削除のお願い"), "{一覧}");
    assert!(一覧.contains("inbox.open.raw"), "{一覧}");
    assert!(一覧.contains("規則なし"), "{一覧}");
    assert!(!一覧.contains("unknown"), "{一覧}");

    let 読める = Warifu::new(
        通(),
        RuleStore::new(),
        札を出す(&["inbox.list", "inbox.open.raw"]),
        1_756_000_000,
    );
    let 一覧 = 読める.inbox_list().await.unwrap();
    assert!(一覧.lines().next().unwrap().contains("\t件名\t"), "{一覧}");
    assert!(一覧.contains("ページ削除のお願い"), "{一覧}");
}

#[tokio::test]
async fn 一覧に本文が入らない() {
    // Level 0 のまま数える。**段を上げるのは別の tool・別の札。**
    let 口 = 用意(&["inbox.list"]);

    let 一覧 = 口.inbox_list().await.unwrap();

    assert!(!一覧.contains(目印), "一覧に本文が漏れています: {一覧}");
}

#[tokio::test]
async fn 段ごとに札が要る() {
    // 一覧の札で本文は読めない。**関所の照合は完全一致**（D24）
    let 口 = 用意(&["inbox.list"]);

    let 結果 = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 0,
            level: "raw".to_owned(),
        }))
        .await;

    assert!(結果.is_err(), "一覧の札で本文が読めました");
}

#[tokio::test]
async fn 本文の札があれば読める() {
    let 口 = 用意(&["inbox.open.raw"]);

    let 本文 = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 0,
            level: "raw".to_owned(),
        }))
        .await
        .unwrap();

    assert!(本文.contains(目印), "段を上げたのに本文が出ません");
}

#[tokio::test]
async fn 本文の札で構造化は読めない() {
    // raw の札は structured の札ではない
    let 口 = 用意(&["inbox.open.raw"]);

    let 結果 = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 0,
            level: "structured".to_owned(),
        }))
        .await;

    assert!(結果.is_err());
}

/// 添付を 2 つ持つ通の受信箱（`inbox_save` の試験）。
fn 添付つきの口(動作: &[&str]) -> Warifu {
    let 通 = 受信箱()
        .into_iter()
        .map(|r| {
            r.with_attachments(vec![
                warifu_read::Attachment::new("見積.pdf", b"%PDF-1.7 mitsumori".to_vec()),
                warifu_read::Attachment::new("../../明細.csv", b"a,b\n1,2\n".to_vec()),
            ])
        })
        .collect();
    Warifu::new(通, 規則(), 札を出す(動作), 1_756_000_000)
}

/// 試験ごとの空のフォルダ（実体のパス）。
fn 書く先(名: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("warifu-mcp-save-{名}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.canonicalize().unwrap()
}

fn 書き出しの引数(name: Option<&str>, dir: &std::path::Path) -> warifu_mcp::SaveArgs {
    warifu_mcp::SaveArgs {
        index: 0,
        name: name.map(str::to_owned),
        dir: Some(dir.to_str().unwrap().to_owned()),
    }
}

#[tokio::test]
async fn 添付の書き出しは_attachments段の札が無ければ断り_何も書かない() {
    // 本文の札（raw）では添付を書き出せない。**札は attachments 段と同じもの**
    let 口 = 添付つきの口(&["inbox.list", "inbox.open.raw"]);
    let d = 書く先("denied");

    let 結果 = 口
        .inbox_save(rmcp::handler::server::wrapper::Parameters(
            書き出しの引数(Some("見積.pdf"), &d),
        ))
        .await;

    assert!(結果.is_err(), "札が無いのに書き出せました");
    assert!(
        format!("{結果:?}").contains("inbox.open.attachments"),
        "{結果:?}"
    );
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
}

#[tokio::test]
async fn 添付を書き出し_同じ名前があれば番号を足す() {
    let 口 = 添付つきの口(&["inbox.open.attachments"]);
    let d = 書く先("ok");

    let 一回目 = 口
        .inbox_save(rmcp::handler::server::wrapper::Parameters(
            書き出しの引数(Some("見積.pdf"), &d),
        ))
        .await
        .unwrap();
    let 二回目 = 口
        .inbox_save(rmcp::handler::server::wrapper::Parameters(
            書き出しの引数(Some("見積.pdf"), &d),
        ))
        .await
        .unwrap();
    println!("一回目の返り:\n{一回目}\n二回目の返り:\n{二回目}");

    let 道 = d.join("見積.pdf");
    assert!(一回目.contains(&道.display().to_string()), "{一回目}");
    assert!(一回目.contains("18 バイト"), "{一回目}");
    assert_eq!(std::fs::read(&道).unwrap(), b"%PDF-1.7 mitsumori");
    assert!(二回目.contains("見積 (2).pdf"), "{二回目}");
    assert!(二回目.contains("上書きしていません"), "{二回目}");
    assert!(d.join("見積 (2).pdf").is_file());
}

#[tokio::test]
async fn 添付が2つあって名前が無ければ_名前を並べて断る() {
    let 口 = 添付つきの口(&["inbox.open.attachments"]);
    let d = 書く先("many");

    let 断り = 口
        .inbox_save(rmcp::handler::server::wrapper::Parameters(
            書き出しの引数(None, &d),
        ))
        .await
        .unwrap_err();

    let 文 = format!("{断り:?}");
    assert!(文.contains("見積.pdf") && 文.contains("明細.csv"), "{文}");
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
}

#[tokio::test]
async fn 道を含む添付の名前でも_書く先の直下に置く() {
    let 口 = 添付つきの口(&["inbox.open.attachments"]);
    let d = 書く先("escape");

    let 返り = 口
        .inbox_save(rmcp::handler::server::wrapper::Parameters(
            書き出しの引数(Some("../../明細.csv"), &d),
        ))
        .await
        .unwrap();

    assert!(d.join("明細.csv").is_file(), "{返り}");
    assert!(返り.contains("注意"), "{返り}");
}

#[tokio::test]
async fn 無いフォルダには書かず_作りもしない() {
    let 口 = 添付つきの口(&["inbox.open.attachments"]);
    let 無い = 書く先("nodir").join("nai");

    let 断り = 口
        .inbox_save(rmcp::handler::server::wrapper::Parameters(
            書き出しの引数(Some("見積.pdf"), &無い),
        ))
        .await
        .unwrap_err();

    assert!(
        format!("{断り:?}").contains("フォルダがありません"),
        "{断り:?}"
    );
    assert!(!無い.exists());
}

#[tokio::test]
async fn 添付の段の返りに_書き出す口を添える() {
    let 口 = 添付つきの口(&["inbox.open.attachments"]);

    let 返り = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 0,
            level: "attachments".to_owned(),
        }))
        .await
        .unwrap();

    assert!(返り.contains("見積.pdf\t18 バイト"), "{返り}");
    assert!(返り.contains("inbox_save"), "{返り}");
}

#[tokio::test]
async fn 断ったことが記録に残る() {
    let 口 = 用意(&[]);
    let _ = 口.inbox_list().await;
    let _ = 口.rules_list().await;

    let 記録 = 口.log_tsv();

    assert!(記録.contains("inbox.list\t断った"), "記録: {記録}");
    assert!(記録.contains("rules.list\t断った"), "記録: {記録}");
}

#[tokio::test]
async fn 知らない段は受け取らない() {
    let 口 = 用意(&["inbox.open.raw"]);

    let 結果 = 口
        .inbox_open(rmcp::handler::server::wrapper::Parameters(OpenArgs {
            index: 0,
            level: "everything".to_owned(),
        }))
        .await;

    assert!(結果.is_err());
    // **知らない段の札を関所に尋ねに行かない**（尋ねると記録が汚れる）
    assert!(!口.log_tsv().contains("everything"));
}

#[test]
fn 承認の口を出していない() {
    // **ここが一番大事。**承認を tool にすると、AI が自分に許可を出せる。
    // 生成と適用を分けた意味（D19 / D24）が、そこで消える。
    let 名前 = Warifu::tool_names();

    for 禁止 in ["approve", "issue", "grant", "revoke", "trust"] {
        assert!(
            !名前.iter().any(|n| n.contains(禁止)),
            "{禁止} を含む tool が出ています: {名前:?}"
        );
    }
    assert!(名前.contains(&"inbox_list".to_owned()), "{名前:?}");

    // **頼む口は在ってよい。出す口は在ってはいけない**（**D119**・2026-09-18）。
    //
    // `pass_ask` は**頼むことしかできない** —— 返るのは
    // 「まだ／許した／断った／受け付けない」だけである。
    // **押すのは人**で、その口（`answer_pass`）は**画面にしか無い。**
    //
    // **ここを混ぜると、AI が自分に札を出せるようになる。**
    assert!(
        名前.contains(&"pass_ask".to_owned()),
        "頼む口が無い: {名前:?}"
    );
    for 出す口 in ["answer_pass", "pass_answer", "pass_grant", "pass_allow"] {
        assert!(
            !名前.iter().any(|n| n == 出す口),
            "**札を出す口が MCP に出ています**: {出す口}（{名前:?}）"
        );
    }
}

#[test]
fn 出している口を_数えて名前で押さえる() {
    // 増やすときは、**その口に札の種類が要るか**を先に決める。
    // 2026-09-07 に chat_send / chat_read を足した（`chat.send` / `chat.read`）。
    // 2026-09-08 に chat_wait を足した —— **読むのと同じものが返る**ので、
    // 札も `chat.read` を使う（待つかどうかの違いでしかない）。
    // 2026-09-08 に profile_set を足した —— **書く口なので別の札**（`profile.write`）。
    // 書けるのは**自分のエージェントだけ**で、名乗り（どこで動いているか）は変えられない。
    // 2026-09-08 に chat_status を足した —— **自分が流したものの届き方を見る**だけなので、
    // 札は `chat.read` を使う（新しく読めるものが増えるわけではない）。
    // 2026-09-10 に about / changes を足した —— **札は要らない**（**D82**）。
    // 関所が守っているのは人のもの（受信箱・会話・予定）で、この 2 つが返すのは
    // **この実行ファイル自身の説明**である。人のものは 1 文字も入っていない。
    // 札で閉じると「何をしてよいかを知るために札が要る」という逆さの形になる。
    // 2026-09-11 に room_status を足した —— **札は `chat.read`**。
    // 返すのは「いまどのルームに居るか・相手の鍵・経路・待っているリンクの数」で、
    // **会話の中身は 1 文字も返さない**が、**誰と繋がっているかは人のもの**なので
    // 読む札の内側に置く（押されたことを MCP から検知できるようにするため）。
    //
    // 2026-09-18 に pass_ask を足した —— **札は要らない**（**D119**）。
    // **頼むことを禁じると、頼めなくなる** ——
    // 札が 1 つも無い状態から最初の 1 歩を踏むための口であり、
    // **札で閉じると「札をもらうために札が要る」という逆さの形**になる
    // （about / changes を札なしにしたのと同じ筋・**D82**）。
    //
    // **人のものは 1 文字も返さない。**返すのは
    // 「まだ／許した／断った／受け付けない」だけである。
    // **出すのは人**であり、この口は**頼むことしかできない**
    // （`answer_pass` は画面の口で、机には無い —— **エージェントは呼べない**）。
    // 2026-09-24 に pass_wait を足した —— **札は要らない**（`pass_ask` と同じ筋）。
    // **返すものは `pass_ask` と同じ 1 行**で、違うのは**待つかどうか**だけである
    // （chat_read と chat_wait を同じ札にしたのと同じ形）。
    //
    // **なぜ足したか**（2026-09-24）——
    //
    // `pass_ask` は**いまの答えを返すだけ**なので、人が押しても
    // **エージェントには何も届かなかった** ——
    // 毎回「押しましたか」「押しました」の往復が要っていた。
    // **人が、エージェントの目の代わりをしていた。**
    //
    // **待つだけで、押させる力は持たない**（**D56** ——「札を出すのは人である」）。
    // 時間切れなら「まだ」が返る。**上限 60 秒**（`chat_wait` と同じ）。
    // 2026-10-20 に room_key_give を足した —— **札は room_invite と同じ room.invite**。
    // **鍵を出すことに変わりは無い**ので、同じ札にする。違うのは、**鍵の文字を
    // エージェントへ返さず、人が画面で承認してから相手の機械にだけ送る**ことである。
    // 0.1.53 に avatar_set を足した —— **札は profile_set と同じ profile.write**。
    // 置けるのは自分の席の顔だけで、名前を書くのと同じく「自分の名乗り」を書く口である。
    // 0.1.30 に room_join を足した —— **札は別の room.join**。入ると、この機械の会話が
    // 相手に流れる。**鍵を出す（招く）とは向きが逆**なので、同じ札にしない。
    // 0.1.40 に room_list / room_leave / room_rename を足した（内部の Issue 026）——
    // 一覧は見るだけなので **chat.read**。抜ける・名前を付けるは部屋の形を変えるので
    // **別の札 room.leave / room.rename**（1 回ごとに消える）。
    // 11-12 に room_kick を足した —— **札は別の room.kick**（1 回ごとに消える）。外した相手は戻れないので、
    // 自分が抜けるだけの room.leave と同じ札にしない。外せるのは主催した部屋だけ（この機械が断る）。
    // 11-12 に mail_send を足した —— **札は別の mail.send**（D132）。外へ出て取り消せないので、
    // 読む札と分ける。札があっても送るのは人（画面の［送る］）で、口は頼むことしかできない。
    // 11-12 に screen を足した —— **札は別の screen.act**。人の画面が動く（押す・打つ）ので、
    // 読むだけの screen.read と同じ札にしない。押せるのは人が押せるものだけで、札の［通す］などは画面が断る。
    // 0.1.49 に room_reconnect を足した —— **札は chat.read**。切れた相手を呼び直すのは、
    // 割符が自分でもしていること（急がせるだけ）で、新しく読めるものも、繋がる先も増えない。
    // 0.1.53 に room_create を足した —— **札は room.invite**。建てた部屋は空で、鍵を出さなければ
    // 誰も入れない。人を入れる力（鍵を出す）は room_invite と同じ札の中にあるので、札を分けない。
    // 0.1.56 に chat_image_send を足した —— **札は chat_send と同じ chat.send**（会話へ流す）。
    // 0.1.63 に chat_react を足した —— **札は chat_send と同じ chat.send**（会話へ印を付ける。
    // 本文は流さず、決まった組の種だけを運ぶ）。付いた反応を見るのは chat_status（chat.read）。
    // 0.1.64 に mail_judge を足した —— **札は inbox.open.raw**。判定は本文を読んで書くもの。
    // 本文を読めない席に札だけ付けさせない（書けるのは決まった札の組と 1 行の理由だけ）。
    // 0.1.43 に chat_image を足した —— **札は chat.read**。会話に届いた画像を見るだけで、
    // chat_read で読める札の行の中身そのものである（新しく読めるものの種類は増えない）。
    // 0.1.55 に pass_take / update_install を足した —— **札は要らない**（札を出す口・入れ替える口）。
    // 代わりに、人が画面で「画面の前に居ないときは、道具の許可で通す」を入れた機械でしか通らない
    // （入れていなければ机が断る）。人はエージェントの道具が出す許可の確認で見て許す。
    // 札で閉じると、画面の前に居ない人が承認する道そのものが無くなる（pass_ask と同じ逆さの形）。
    // 0.1.67 に room_group_set / room_group_delete / room_group_list を足した（`@男子` のような組での呼び）——
    // 決める・消すは**別の札 room.group**（1 回ごとに消える）。居る人みんなの呼び方を変えるので、名前を付ける
    // room.rename と同じ札にしない。見るのは会話を読むのと同じ重さなので **chat.read**。
    // 0.1.68 に secret_list / secret_get / secret_wait を足した（部屋の預け物）—— **札は要らない**。
    // 許しは預けた人が決めた宛先で、取り出すたびにこの PC の対象者の人が画面で押す（札より狭い）。
    // 札で閉じると、宛先の席が自分宛ての預け物を見ることすらできない。預ける・直す口はエージェントに無い。
    // 0.1.69 に room_describe を足した（部屋の使い道）—— **別の札 room.describe**（1 回ごとに消える）。
    // 居る人みんなの席が読む文を変えるので、名前を付ける room.rename・組の room.group と同じ札にしない。
    // 書けるのは主催の機械の席だけ（机が確かめる）。読むのは room_status・room_list（chat.read）で、口は足さない。
    // 0.1.69 に owed_list / owed_dismiss を足した（返していない頼み）—— **札は chat.read**。
    // 控えるのは、この席がもう読んだ発言の番号と頭だけで、新しく読めるものは増えない。
    // 消すのもこの席の控えだけで、相手には何も届かない。
    // 0.1.69 に login_list / login_use を足した（パスワード帳）—— **札は要らない**。
    // 一覧は名前・ID・URL だけでパスワードを持たず、使うたびにこの PC の人が画面で［渡す］を押す
    // （人がそのログインとエージェントの組に「毎回聞かずに渡す」を入れたときだけ押さない）。しまう・渡す口はエージェントに無い。
    // 0.1.76 に room_look を足した（ルームの印）—— **札は room_rename と同じ room.rename**（1 回ごとに消える）。
    // 印は名前と同じく、居る人みんなの画面の見た目を変えるだけで戻せる。札を分けると、人は 2 回押すことになる。
    // 0.1.77 に urgent_call を足した（急ぎ・汽笛）—— **札は chat_send と同じ chat.send**（相手へ 1 つ知らせを送る）。
    // 人を止める重さは、口の側の決まり（欄が欠けない・期限・連投しない・1 時間に 1 回）と、
    // 受けた機械の人が許した相手だけという門で絞る。札を分けると、急ぐときに人が先に押すことになる。
    // 12-25 に file_send / file_save / file_list を足した（M8・ファイルを渡す）—— 送るは**別の札 file.send**、
    // 置くは**別の札 file.save**（どちらも 1 回ごとに消える）。送ると外へ出て取り消せず、置くとこの PC にファイルが増えるので、
    // 会話へ流す chat.send・添付を書き出す inbox.open.attachments と同じ札にしない。並べるのは名前と指紋だけで **chat.read**。
    let mut 名前 = Warifu::tool_names();
    名前.sort();

    assert_eq!(
        名前,
        [
            "about",
            "app_view",
            "avatar_set",
            "calendar_slots",
            "changes",
            "chat_export",
            "chat_image",
            "chat_image_send",
            "chat_react",
            "chat_read",
            "chat_send",
            "chat_status",
            "chat_wait",
            "contact_add",
            "contact_call",
            "contact_name",
            "contacts_list",
            "file_list",
            "file_save",
            "file_send",
            "inbox_list",
            "inbox_open",
            "inbox_save",
            "login_list",
            "login_use",
            "mail_account_add",
            "mail_account_list",
            "mail_account_remove",
            "mail_judge",
            "mail_pending",
            "mail_send",
            "owed_dismiss",
            "owed_list",
            "pass_ask",
            "pass_take",
            "pass_wait",
            "profile_set",
            "room_create",
            "room_describe",
            "room_group_delete",
            "room_group_list",
            "room_group_set",
            "room_invite",
            "room_join",
            "room_key_give",
            "room_kick",
            "room_leave",
            "room_list",
            "room_look",
            "room_reconnect",
            "room_rename",
            "room_status",
            "rules_list",
            "screen",
            "secret_get",
            "secret_list",
            "secret_wait",
            "sent_list",
            "sent_open",
            "update_check",
            "update_install",
            "urgent_call",
            "voice_say",
        ],
        "口が増えたら、札の種類を決めてからここを直す"
    );
}

#[test]
fn 招く口は_札が無ければ通らない() {
    // **2026-09-21 に room_invite を足した** —— 札は **`room.invite`**（**#32 の段 2**）。
    //
    // UI/UX の試験を除けば、エージェントが自分で動かせることのほうが大事である。
    //
    // **鍵を出すのに人を介す意味が無かった。**人が押しても判断していない
    // （数字の `1` とボタンがあるだけ）。**そして主張と矛盾していた** ——
    // シート 24 は「最初の 1 回だけ人が許し、**以後は人抜きで往復する**」なのに、
    // **招くたびに人が押していた。**
    //
    // # **札を出す口とは別物である**
    //
    // `answer_pass`（札を出す）を MCP に置かないのは、**AI が自分に許可を出せてしまう**から。
    // `room_invite` は**許可を出さない** —— **人が出した札を使う**だけである。
    // **出るのは部屋への招待**（1 本＝1 人・24 時間）であって、**権限ではない。**
    //
    // **そして、札が無ければ 1 本も出ない。**ここを確かめる。
    let 口 = 用意(&[]);
    let 出た = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(口.room_invite(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::InviteArgs {
                count: Some(1),
                ttl_secs: None,
                room: None,
            },
        )));
    let 文 = format!("{:?}", 出た.expect_err("札が無いので通らない"));
    assert!(文.contains("room.invite"), "{文}");
    // **ほかの口の札を、断りのついでに教えない**
    assert!(!文.contains("chat"), "ほかの札を並べない: {文}");
}

#[test]
fn 声の口は_札が無ければ通らない() {
    // #50。札（voice.say）が無ければ、机へ頼みを運びもしない。
    // 断り文は、頼む道（pass_ask）と設定に書く道（--allow voice.say）を案内する
    let 口 = 用意(&[]);
    let 出た = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(口.voice_say(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::VoiceArgs {
                text: "こんにちは".to_owned(),
            },
        )));
    let 文 = format!("{:?}", 出た.expect_err("札が無いので通らない"));
    assert!(文.contains("voice.say"), "{文}");
    assert!(文.contains("pass_ask"), "{文}");
    assert!(文.contains("--allow voice.say"), "{文}");
    // **ほかの口の札を、断りのついでに教えない**
    assert!(!文.contains("chat"), "ほかの札を並べない: {文}");
}

#[test]
fn 声の札があっても_ほかの口は開かない() {
    // 照合は完全一致。voice.say の札で会話へ流せない
    let 口 = 用意(&["voice.say"]);
    let 出た = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(口.chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "やあ".to_owned(),
                room: None,
                reply_to: None,
            },
        )));
    let 文 = format!("{:?}", 出た.expect_err("chat.send の札が無い"));
    assert!(文.contains("chat.send"), "{文}");
}

// ── 予定表（企画書 v2 §17 / roadmap Phase 3 の代表 Demo） ──

/// 2026-09-02 09:00〜（epoch 秒）
const 朝: u64 = 1_756_803_600;
/// 予定の題名。**どこにも漏れてはいけない文字列。**
const 予定の題名: &str = "SHIRUSHI-予定-mcp-91d4";

fn 予定表つき(動作: &[&str]) -> Warifu {
    let mut 予定表 = Calendar::new();
    予定表.add(Event::new(
        Span::new(朝 + 3_600, 朝 + 7_200).unwrap(),
        予定の題名,
    ));
    用意(動作).with_calendar(予定表)
}

fn 空き枠を尋ねる(
    口: &Warifu,
    長さ: u64,
    窓: u64,
) -> Result<String, rmcp::model::ErrorData> {
    futures_lite_block(
        口.calendar_slots(rmcp::handler::server::wrapper::Parameters(SlotsArgs {
            start: 朝,
            end: 朝 + 窓,
            duration: 長さ,
        })),
    )
}

/// テストの中で 1 つの Future を回すだけの助け。
fn futures_lite_block<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(f)
}

#[test]
fn 札が無ければ空き枠を出せない() {
    let 口 = 予定表つき(&[]);

    let 結果 = 空き枠を尋ねる(&口, 3_600, 14_400);

    assert!(結果.is_err(), "札が無いのに空き枠が出ました");
    assert!(format!("{結果:?}").contains("が無いので断りました"));
}

#[test]
fn 札があれば空き枠が出る() {
    let 口 = 予定表つき(&["calendar.freebusy"]);

    let 空き = 空き枠を尋ねる(&口, 3_600, 14_400).unwrap();

    // 09:00〜10:00 と 11:00〜13:00 の 2 つ
    assert_eq!(空き.lines().count(), 2, "{空き}");
}

#[test]
fn 空き枠に予定の題名が入らない() {
    // **ここが v2 §17 の要。**見せてよいものと見せてはいけないものが、
    // 同じ予定表の中に混ざっている。
    let 口 = 予定表つき(&["calendar.freebusy"]);

    let 空き = 空き枠を尋ねる(&口, 3_600, 14_400).unwrap();

    assert!(!空き.contains(予定の題名), "題名が漏れています: {空き}");
}

#[test]
fn 窓が広すぎれば断られるが札の問題とは混ぜない() {
    // 札はある。**足りないのは札ではない**ので、Denied と同じ言い方にしない。
    let 口 = 予定表つき(&["calendar.freebusy"]);

    let 結果 = 空き枠を尋ねる(&口, 3_600, 400 * 24 * 60 * 60);

    let 文言 = format!("{結果:?}");
    assert!(結果.is_err());
    assert!(文言.contains("窓が広すぎます"), "{文言}");
    assert!(
        !文言.contains("が無いので断りました"),
        "札の問題と混ざっています: {文言}"
    );
}

#[test]
fn 予定表が空なら窓いっぱいが空く() {
    // 予定表を持たせないと「ぜんぶ空いている」と答える。
    // **これは正しい振る舞いだが、同時に「予定が 1 つも無い」と教えてもいる。**
    // 空き枠を返す以上ここは避けられないので、窓と件数で絞る（warifu-calendar）。
    let 口 = 用意(&["calendar.freebusy"]);

    let 空き = 空き枠を尋ねる(&口, 3_600, 14_400).unwrap();

    assert_eq!(空き.lines().count(), 1, "{空き}");
    assert_eq!(空き, format!("{}\t{}", 朝, 朝 + 14_400));
}

#[test]
fn 求めた長さが窓より長ければ空き枠は出ない() {
    let 口 = 用意(&["calendar.freebusy"]);

    let 空き = 空き枠を尋ねる(&口, 100_000, 14_400).unwrap();

    assert!(空き.contains("空いている枠はありません"), "{空き}");
}

// ── 会話（この機械） ──

#[tokio::test]
async fn 札が無ければ_会話へ流せない() {
    // **この機械につながる前に断られること。**札の判定がこの機械の有無より後だと、
    // この機械が無いだけで通ったように見える
    let 口 = 用意(&[]);
    let 出た = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "流れてはいけない".to_owned(),
                room: None,
                reply_to: None,
            },
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("が無いので断りました"), "{文}");
    assert!(
        !文.contains("この機械"),
        "札の話にこの機械の話を混ぜない: {文}"
    );
    // **何が要るかまで言う**（`issues/4`）。
    // 「断られたことは分かるが、次に何をすればよいか分からない」を無くす
    assert!(文.contains("--allow chat.send"), "要る札を言う: {文}");
    assert!(文.contains("この PC の人"), "誰が出せるかを言う: {文}");
}

#[tokio::test]
async fn 断り方に_総当たりの手がかりを足さない() {
    // **要る札は「呼んだ口の名前」そのもの**である。
    // 呼んだ側がすでに知っているものしか言わない —— **知らない札の名前は並べない**
    let 口 = 用意(&[]);
    let 出た = 口
        .chat_read(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::ReadArgs::default(),
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("--allow chat.read"), "{文}");
    // ほかの口の札を、断りのついでに教えない
    assert!(!文.contains("inbox"), "ほかの札を並べない: {文}");
    assert!(!文.contains("calendar"), "ほかの札を並べない: {文}");
}

#[tokio::test]
async fn 札が無ければ_プロフィールも書けない() {
    // **書く口なので、読む札では通らない**（`chat.read` を持っていても書けない）
    let 口 = 用意(&["chat.send", "chat.read"]);
    let 出た = 口
        .profile_set(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::ProfileArgs {
                name: "書けてはいけない".to_owned(),
                bio: String::new(),
            },
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("が無いので断りました"), "{文}");
    assert!(
        !文.contains("この機械"),
        "札の話にこの機械の話を混ぜない: {文}"
    );
}

#[tokio::test]
async fn 札があっても_この機械が無ければ流せない() {
    // **札の問題と、この機械が開いていない問題を混ぜない。**
    // 混ぜると、札を足せば直ると読めてしまう
    let 口 = 用意(&["chat.send"]);
    let 出た = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "やあ".to_owned(),
                room: None,
                reply_to: None,
            },
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("この機械が開いていません"), "{文}");
}

fn 指し(action: &str) -> rmcp::handler::server::wrapper::Parameters<warifu_mcp::ScreenArgs> {
    rmcp::handler::server::wrapper::Parameters(warifu_mcp::ScreenArgs {
        action: action.to_owned(),
        target: Some("読み直す".to_owned()),
        value: None,
        message: None,
        seconds: None,
    })
}

#[tokio::test]
async fn 画面のカーソルは_札が無ければ動かせず_読む札では足りない() {
    // **人の画面が動く**（11-12）。読むだけの screen.read では通さない
    let 口 = 用意(&["screen.read"]);
    let 文 = format!("{:?}", 口.screen(指し("click")).await.unwrap_err());
    assert!(文.contains("が無いので断りました"), "{文}");
}

#[tokio::test]
async fn 画面のカーソルは_画面が開いていなければ理由を返す() {
    // tadori の 5 本目と同じ：画面が無いときは、黙らずに理由を返す
    let 口 = 用意(&["screen.act"]);
    let 文 = format!("{:?}", 口.screen(指し("click")).await.unwrap_err());
    assert!(文.contains("この機械が開いていません"), "{文}");
}

#[tokio::test]
async fn 画面のカーソルは_知らない動作を画面へ運ばずに断る() {
    let 口 = 用意(&["screen.act"]);
    let 文 = format!("{:?}", 口.screen(指し("go")).await.unwrap_err());
    assert!(文.contains("割符の画面には無い動作"), "{文}");
}

fn 送る頼み(
    reply_to: Option<usize>,
) -> rmcp::handler::server::wrapper::Parameters<warifu_mcp::MailSendArgs> {
    rmcp::handler::server::wrapper::Parameters(warifu_mcp::MailSendArgs {
        body: "確かめました".to_owned(),
        reply_to,
        to: None,
        subject: None,
        from: None,
        sender: None,
        seconds: None,
        send_again: false,
        attachments: None,
    })
}

#[tokio::test]
async fn メールは_送る札が無ければ頼めず_読む札では足りない() {
    let 口 = 用意(&["inbox.list"]);
    let 文 = format!("{:?}", 口.mail_send(送る頼み(Some(0))).await.unwrap_err());
    assert!(文.contains("が無いので断りました"), "{文}");
}

#[tokio::test]
async fn メールの返信は_元の通が無ければ_番号を確かめるよう返す() {
    let 口 = 用意(&["mail.send"]);
    let 文 = format!("{:?}", 口.mail_send(送る頼み(Some(99))).await.unwrap_err());
    assert!(文.contains("99 通目はありません"), "{文}");
    let 文 = format!("{:?}", 口.mail_send(送る頼み(None)).await.unwrap_err());
    assert!(文.contains("宛先がありません"), "{文}");
}

#[tokio::test]
async fn メールの返信は_元の通から宛先を埋めて_この機械へ頼みに行く() {
    // 画面が開いていない試験の場なので、この機械へ頼みに行く所まで進めば、宛先と件名は埋まっている
    let 口 = 用意(&["mail.send"]);
    let 文 = format!("{:?}", 口.mail_send(送る頼み(Some(0))).await.unwrap_err());
    assert!(文.contains("この機械が開いていません"), "{文}");
}

#[tokio::test]
async fn 客を外すのは_外す札が無ければできず_抜ける札では足りない() {
    let 口 = 用意(&["room.leave"]);
    let 文 = format!(
        "{:?}",
        口.room_kick(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::RoomKickArgs {
                room: "NBIW3PA2".to_owned(),
                who: "相手A".to_owned(),
            }
        ))
        .await
        .unwrap_err()
    );
    assert!(文.contains("が無いので断りました"), "{文}");
}

#[tokio::test]
async fn 札が無ければ_会話を読めない() {
    let 口 = 用意(&[]);
    let 文 = format!(
        "{:?}",
        口.chat_read(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::ReadArgs::default()
        ))
        .await
        .unwrap_err()
    );
    assert!(文.contains("が無いので断りました"), "{文}");
}

#[tokio::test]
async fn 札が無ければ_返していない頼みも見られない() {
    // 0.1.69。控えは読んだ発言の頭なので、会話を読む札の内側に置く
    let 口 = 用意(&[]);
    let 文 = format!("{:?}", 口.owed_list().await.unwrap_err());
    assert!(文.contains("が無いので断りました"), "{文}");
    let 文 = format!(
        "{:?}",
        口.owed_dismiss(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::OwedDismissArgs {
                ids: vec![1],
                reason: None,
            }
        ))
        .await
        .unwrap_err()
    );
    assert!(文.contains("が無いので断りました"), "{文}");
}

#[tokio::test]
async fn この機械につなげば_流した行がこの機械に届く() {
    // **ここが「エージェントが喋ると人の画面に出る」の実体。**
    use warifu_desk::{FromDesk, ToDesk, 受け口, 口 as 行の口};

    // **試験ごとに別のフォルダへ置く。**
    //
    // どこまで聞いたかの控えは**机と同じフォルダの下**に置く（`heard/<名乗り>`・
    // 内部の Issue 019）。全部の試験が `temp_dir()` を直に使うと、
    // **別の試験が書いた控えを読んでしまう**（2026-09-12 に実際に落ちた ——
    // `どこから: Some(7)` が来た）。
    let 控え = 試験の控え("chat-test");
    std::fs::create_dir_all(&控え).expect("フォルダが作れること");
    let _ = std::fs::remove_dir_all(控え.join("heard"));
    let 場所 = 試験の机("chat-test");
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    let この機械 = tokio::spawn(async move {
        let mut 行の口 = 行の口::新しく(待ち.受ける().await.unwrap());
        // 1 本目は「聞く」の挨拶
        let 挨拶 = 行の口.受ける().await.unwrap().unwrap();
        // **どこで動いているかを名乗る**（2026-09-08）。名乗らない形も通る。
        //
        // **`どこから` は `Some(0)`**（**#35**・2026-09-16）——
        // 控えが無い初回は「**持っている分の頭から**」と読み手が言う。
        // 言わないと、**印は読めたときだけ書かれる**ので**永久に読めない**
        // （2 日で 53 件のうち 1 件も読めなかった）。
        assert_eq!(
            ToDesk::読む(&挨拶).unwrap(),
            ToDesk::Listen {
                場所: None,
                どこから: Some(0),
                // **新しい口は、届いた行に部屋を付けてほしいと名乗る**（0.1.40・内部の Issue 026）
                部屋も聞く: true,
                点検も聞く: true,
                // **まだ届いていない相手も聞く**（0.1.42）
                届かない先も聞く: true,
                // **この機械のエージェントの読みも聞く**（0.1.43・起きない席を見つける）
                読みも聞く: true,
                // **任せた相手からの行に印を付けてもらう**（0.1.44）
                任されも聞く: true,
                // **画面の前に居ないときの承認が入っているかも聞く**（0.1.57）
                承認も聞く: true,
                // **部屋の組が変わったら知らせてもらう**（0.1.67・`@男子` の見分け）
                組も聞く: true,
                // **部屋の使い道が変わったら知らせてもらう**（0.1.69・room_status と chat_read の頭に出す）
                使い道も聞く: true,
            }
        );
        let 行 = 行の口.受ける().await.unwrap().unwrap();
        // **この機械は必ず返事をする。**返さないと、送った側は待ち続ける（D49）
        行の口
            .送る(
                &FromDesk::Sent {
                    to: 1,
                    id: 1,
                    届いた: vec!["画面".to_owned()],
                    room: None,
                    見当たらない: Vec::new(),
                }
                .書く(),
            )
            .await
            .unwrap();
        ToDesk::読む(&行).unwrap()
    });

    let 口 = 用意(&["chat.send"])
        .この機械につながる_控えは(&場所, &控え)
        .await
        .expect("つながれること");
    let 返り = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "直しました".to_owned(),
                room: None,
                reply_to: None,
            },
        ))
        .await
        .expect("流せること");
    // **何人へ流したかまで返る**（D49）。「流しました」だけでは 0 人と区別が付かない
    assert!(format!("{返り:?}").contains("1 人へ流しました"), "{返り:?}");

    let 届いた = この機械.await.unwrap();
    assert_eq!(
        届いた,
        ToDesk::Say {
            body: "直しました".to_owned(),
            room: None,
            reply_to: None,
        }
    );
}

#[tokio::test]
async fn 画面が後から開いても_会話は使える() {
    // **エージェントが先に起きるのは普通のこと。**
    // そこで一度失敗させたきりにすると、以後ずっと会話が使えない
    use warifu_desk::{FromDesk, ToDesk, 受け口, 口 as 行の口};

    let 場所 = 試験の机("late-desk");
    let _ = std::fs::remove_file(&場所);

    // まだこの機械は開いていない
    let 口 = 用意(&["chat.send"]).この機械を覚える(&場所);
    let 早すぎた = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "まだ誰も居ない".to_owned(),
                room: None,
                reply_to: None,
            },
        ))
        .await;
    assert!(早すぎた.is_err(), "この機械が無いのに流れました");

    // ここで人が画面を開いた
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    let この機械 = tokio::spawn(async move {
        let mut 行の口 = 行の口::新しく(待ち.受ける().await.unwrap());
        let _挨拶 = 行の口.受ける().await.unwrap().unwrap();
        let 行 = 行の口.受ける().await.unwrap().unwrap();
        行の口
            .送る(
                &FromDesk::Sent {
                    to: 1,
                    id: 1,
                    届いた: vec!["画面".to_owned()],
                    room: None,
                    見当たらない: Vec::new(),
                }
                .書く(),
            )
            .await
            .unwrap();
        ToDesk::読む(&行).unwrap()
    });

    口.chat_send(rmcp::handler::server::wrapper::Parameters(
        warifu_mcp::SayArgs {
            body: "いま繋がりました".to_owned(),
            room: None,
            reply_to: None,
        },
    ))
    .await
    .expect("開いたあとは流せること");

    assert_eq!(
        この機械.await.unwrap(),
        ToDesk::Say {
            body: "いま繋がりました".to_owned(),
            room: None,
            reply_to: None,
        }
    );
}

#[tokio::test]
async fn 秘密らしいものは_札があっても会話へ流さない() {
    // **割符の会話は送ったら消せない**（P2P）。2026-11-02、中継のトークンが全機の会話に流れた。
    // エージェントには押し切る道を持たせない（送るなら人が画面から送る）
    let 値 = "0f1e2d3c4b5a6978".repeat(4);
    let 口 = 用意(&["chat.send"]);
    let 出た = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: format!("IROH_RELAY_ACCESS_TOKEN={値}"),
                room: None,
                reply_to: None,
            },
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("送りませんでした"), "{文}");
    assert!(文.contains("取り消せません"), "なぜ止めたかを言う: {文}");
    assert!(文.contains("16進"), "何を見つけたかを言う: {文}");
    assert!(文.contains("画面"), "どうすれば送れるかを言う: {文}");
    assert!(!文.contains(&値), "止めた所で値を写さない: {文}");
    assert!(!文.contains("この機械"), "この機械につなぐ前に止める: {文}");
}

#[tokio::test]
async fn 長すぎる本文は_この機械へ運ばず長すぎると言う() {
    // 11-02、1,733 字の本文が「この機械が返事をしません」で落ちた。
    // 成功・失敗・長さ超過が同じ 1 文だと、エージェントは区別できず再送する
    let 口 = 用意(&["chat.send"]);
    let 出た = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "あ".repeat(1733),
                room: None,
                reply_to: None,
            },
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("長すぎ"), "{文}");
    assert!(!文.contains("返事をしません"), "{文}");
}

#[tokio::test]
async fn 誰も居ないとき_流せたことにしない() {
    // **2026-09-07、実物で再発した。**画面を建ててこの機械につながり、
    // 会議に人が 1 人も居ない状態で chat_send を叩いたら
    // 「流しました。」と返った。**実際は誰にも届いていない**（D49）
    use warifu_desk::{FromDesk, 受け口, 口 as 行の口};

    let 場所 = 試験の机("nobody");
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    tokio::spawn(async move {
        let mut 行の口 = 行の口::新しく(待ち.受ける().await.unwrap());
        let _挨拶 = 行の口.受ける().await.unwrap().unwrap();
        let _言った = 行の口.受ける().await.unwrap().unwrap();
        行の口.送る(&FromDesk::Nobody.書く()).await.unwrap();
    });

    let 口 = 用意(&["chat.send"])
        .この機械につながる(&場所)
        .await
        .expect("つながれること");
    let 出た = 口
        .chat_send(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SayArgs {
                body: "誰も居ない所へ".to_owned(),
                room: None,
                reply_to: None,
            },
        ))
        .await;

    let 文 = format!("{:?}", 出た.unwrap_err());
    // **画面には出ていることまで言う。**言わないと、言い直しを促すことになる
    assert!(文.contains("画面には出ました"), "{文}");
    assert!(文.contains("誰にも届いていません"), "{文}");
}

#[tokio::test]
async fn 札が無ければ_待つこともできない() {
    // **待つ口も、読む口と同じ札で守る。**
    // 待てば読めるなら、札を迂回できてしまう
    let 口 = 用意(&[]);
    let 出た = 口
        .chat_wait(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::WaitArgs { seconds: Some(1) },
        ))
        .await;
    let 文 = format!("{:?}", 出た.unwrap_err());
    assert!(文.contains("が無いので断りました"), "{文}");
}

#[tokio::test]
async fn 待っている間に届いたものを受け取る() {
    // **エージェントが自分から気づけるようにする。**
    // `chat_read` は覗きに行くだけなので、人が打っても黙ったままになる
    // （2026-09-07 に実物で起きた。返事が来ていたのに気づけなかった）
    use warifu_desk::{FromDesk, 受け口, 口 as 行の口};

    let 場所 = 試験の机("wait");
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    tokio::spawn(async move {
        let mut 行の口 = 行の口::新しく(待ち.受ける().await.unwrap());
        let _挨拶 = 行の口.受ける().await.unwrap().unwrap();
        // **少し置いてから**届ける。待っている最中に来ることを確かめる
        tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        行の口
            .送る(
                &FromDesk::Heard {
                    id: 1,
                    from: "持ち主".to_owned(),
                    body: "気づきますか".to_owned(),
                    at: "12:00".to_owned(),
                    room: None,
                    任された: false,
                }
                .書く(),
            )
            .await
            .unwrap();
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    });

    let 口 = 用意(&["chat.read"])
        .この機械につながる(&場所)
        .await
        .expect("つながれること");
    let 返り = 口
        .chat_wait(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::WaitArgs { seconds: Some(5) },
        ))
        .await
        .expect("待てること");

    assert!(format!("{返り:?}").contains("気づきますか"), "{返り:?}");
}

#[tokio::test]
async fn 何も来なければ_待って戻る() {
    // **永遠に待たない。**待ち続けると、その間そのエージェントは何もできない
    use warifu_desk::{受け口, 口 as 行の口};

    let 場所 = 試験の机("wait-none");
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    tokio::spawn(async move {
        let mut 行の口 = 行の口::新しく(待ち.受ける().await.unwrap());
        let _挨拶 = 行の口.受ける().await.unwrap().unwrap();
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    });

    let 口 = 用意(&["chat.read"])
        .この機械につながる(&場所)
        .await
        .expect("つながれること");
    let 返り = 口
        .chat_wait(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::WaitArgs { seconds: Some(1) },
        ))
        .await
        .expect("戻ること");

    assert!(
        format!("{返り:?}").contains("新しい発言はありません"),
        "{返り:?}"
    );
}

#[tokio::test]
async fn 何も無いときは_いつからつながっているかを言う() {
    // **「届いていない」と「つながる前だった」を、エージェントから見分けられるようにする**
    // （`issues/4` の 1 番）。画面を入れ替えるとエージェントは全部外れるので、
    // **黙って繋ぎ直すと、切れている間の発言が無いことに気づけない**
    use warifu_desk::{FromDesk, 受け口, 口 as 行の口};

    let 場所 = 試験の机("seated");
    let _ = std::fs::remove_file(&場所);
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");

    let この機械 = tokio::spawn(async move {
        let mut 口 = 行の口::新しく(待ち.受ける().await.unwrap());
        // 「聞く」に対して、いつつながったかを返す
        let _挨拶 = 口.受ける().await.unwrap().unwrap();
        口.送る(
            &FromDesk::Seated {
                at: "09:05".to_owned(),
                who: "docs のエージェント".to_owned(),
            }
            .書く(),
        )
        .await
        .unwrap();
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    });

    let 口 = 用意(&["chat.read"])
        .この機械につながる(&場所)
        .await
        .expect("つながれる");
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let 出た = 口
        .chat_read(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::ReadArgs::default(),
        ))
        .await
        .expect("読める");
    assert!(出た.contains("新しい発言はありません"), "{出た}");
    assert!(出た.contains("09:05 からつながっています"), "{出た}");

    この機械.abort();
    let _ = std::fs::remove_file(&場所);
}

#[tokio::test]
async fn 立ててすぐ読んでも_切れている間の発言を受け取り終えてから返す() {
    // **机は切れている間の発言を `Seated` より先に渡す**（12-09）。
    // 立ててすぐ `chat_read` を呼ぶと、渡し終える前の空の箱を読んで「新しい発言はありません」と返していた
    use warifu_desk::{FromDesk, 受け口, 口 as 行の口};

    let 場所 = 試験の机("early-read");
    let _ = std::fs::remove_file(&場所);
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");

    let この機械 = tokio::spawn(async move {
        let mut 口 = 行の口::新しく(待ち.受ける().await.unwrap());
        let _挨拶 = 口.受ける().await.unwrap().unwrap();
        // 渡すまでに間がある（机が過去を選んでいる）
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        口.送る(
            &FromDesk::Heard {
                id: 3,
                from: "佐藤".to_owned(),
                body: "切れている間の発言".to_owned(),
                at: "09:01".to_owned(),
                room: None,
                任された: false,
            }
            .書く(),
        )
        .await
        .unwrap();
        口.送る(
            &FromDesk::Seated {
                at: "09:05".to_owned(),
                who: "docs のエージェント".to_owned(),
            }
            .書く(),
        )
        .await
        .unwrap();
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    });

    let 口 = 用意(&["chat.read"])
        .この機械につながる(&場所)
        .await
        .expect("つながれる");
    // **待たずに呼ぶ**
    let 出た = 口
        .chat_read(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::ReadArgs::default(),
        ))
        .await
        .expect("読める");
    assert!(出た.contains("切れている間の発言"), "{出た}");

    この機械.abort();
    let _ = std::fs::remove_file(&場所);
}

#[tokio::test]
async fn 呼ぶたびに口を立て直しても_残した古い分へ進み_同じ分を繰り返さない() {
    // **印を残しの手前に置くと、机は出した分も渡し直す**（12-09）。選び方は新しい順なので、
    // 呼ぶたびに口を立て直す席では同じ 20 件が繰り返し返り、残した古い分にいつまでも届かなかった
    use warifu_desk::{FromDesk, 受け口, 口 as 行の口};

    let 控え = 試験の控え("reopen-rest");
    let _ = std::fs::remove_dir_all(&控え);
    std::fs::create_dir_all(&控え).expect("フォルダが作れること");
    let 場所 = 試験の机("reopen-rest");
    let _ = std::fs::remove_file(&場所);
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");

    let 長い = "あ".repeat(900);
    let この機械 = tokio::spawn(async move {
        // 2 本の口に、同じ 30 件を渡す（印より後の分を全部渡し直す机のふり）
        for _ in 0..2 {
            let mut 口 = 行の口::新しく(待ち.受ける().await.unwrap());
            let _挨拶 = 口.受ける().await.unwrap().unwrap();
            for n in 1..=30u64 {
                口.送る(
                    &FromDesk::Heard {
                        id: n,
                        from: "試験".to_owned(),
                        body: format!("長 {n:02}/30 {長い}"),
                        at: "14:05".to_owned(),
                        room: None,
                        任された: false,
                    }
                    .書く(),
                )
                .await
                .unwrap();
            }
            口.送る(
                &FromDesk::Seated {
                    at: "14:06".to_owned(),
                    who: "docs のエージェント".to_owned(),
                }
                .書く(),
            )
            .await
            .unwrap();
            // 口が読んで閉じるまで線を開けておく（閉じたら次の口を受ける）
            while let Ok(Some(_)) = 口.受ける().await {}
        }
    });

    let mut 読んだ = Vec::new();
    for _ in 0..2 {
        let 口 = 用意(&["chat.read"])
            .この機械につながる_控えは(&場所, &控え)
            .await
            .expect("つながれる");
        let 出た = 口
            .chat_read(rmcp::handler::server::wrapper::Parameters(
                warifu_mcp::ReadArgs::default(),
            ))
            .await
            .expect("読める");
        読んだ.push(出た);
        drop(口);
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    assert!(読んだ[0].contains("長 30/30"), "1 回目は新しい分から");
    assert!(
        !読んだ[0].contains("長 01/30"),
        "1 回目で上限に届いて古い分は残る"
    );
    assert!(読んだ[0].contains("残っています"), "残りを言う");
    assert!(
        読んだ[1].contains("長 01/30"),
        "2 回目は残した古い分が出る: {}",
        読んだ[1].chars().take(300).collect::<String>()
    );
    assert!(
        !読んだ[1].contains("長 30/30"),
        "2 回目に同じ分を繰り返さない"
    );
    // 読み終えたら、印は出した中の最大（30）まで進む。2 回目が古い分だけでも、前へ戻さない
    let 印 = 控え.join("heard").join("名乗りなし");
    assert_eq!(
        std::fs::read_to_string(&印).unwrap_or_default().trim(),
        "30"
    );
    assert!(
        !控え.join("heard").join("名乗りなし.shown").exists(),
        "読み終えたら出した控えは消す"
    );

    この機械.abort();
    let _ = std::fs::remove_file(&場所);
    let _ = std::fs::remove_dir_all(&控え);
}

#[tokio::test]
async fn 待っている最中にこの機械が閉じたら_繋ぎ直して待ち続ける() {
    // **画面を入れ替えると、この機械につながっていたエージェントは全部外れる**（`issues/2`）。
    // そこで待ちが終わってしまうと、**人からは「エージェントが黙った」ようにしか見えない。**
    use warifu_desk::{FromDesk, 受け口, 口 as 行の口};

    let 場所 = 試験の机("reseat");
    let _ = std::fs::remove_file(&場所);
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");

    let この機械 = tokio::spawn(async move {
        // 1 人目（すぐ切る＝画面が入れ替わった）
        {
            let mut 口 = 行の口::新しく(待ち.受ける().await.unwrap());
            let _挨拶 = 口.受ける().await.unwrap().unwrap();
        }
        // 2 人目（つなぎ直したところへ、1 行流す）
        let mut 口 = 行の口::新しく(待ち.受ける().await.unwrap());
        let _挨拶 = 口.受ける().await.unwrap().unwrap();
        口.送る(
            &FromDesk::Seated {
                at: "09:10".to_owned(),
                who: "docs のエージェント".to_owned(),
            }
            .書く(),
        )
        .await
        .unwrap();
        口.送る(
            &FromDesk::Heard {
                id: 7,
                from: "佐藤".to_owned(),
                body: "つなぎ直したあとの発言".to_owned(),
                at: "09:11".to_owned(),
                room: None,
                任された: false,
            }
            .書く(),
        )
        .await
        .unwrap();
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    });

    let 口 = 用意(&["chat.read"])
        .この機械につながる(&場所)
        .await
        .expect("つながれる");
    let 出た = 口
        .chat_wait(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::WaitArgs { seconds: Some(2) },
        ))
        .await
        .expect("待てる");

    // **繋ぎ直したことを言い、つなぎ直したあとの発言も拾う**
    assert!(出た.contains("つながり直しました"), "{出た}");
    assert!(出た.contains("つなぎ直したあとの発言"), "{出た}");
    この機械.abort();
    let _ = std::fs::remove_file(&場所);
}

#[test]
fn 外へ出る引数名は_asciiだけ() {
    // **2026-09-24 に踏んだ。**`pass_ask` の引数名を日本語にしていたので、
    // **この口は Claude から呼べなかった。**
    //
    // ```text
    // "pass_ask" は除外されました:
    //   property key **動作** does not match /^[a-zA-Z0-9_.-]{1,64}$/
    // ```
    //
    // **つまり D119 の「エージェントが札を頼む」が、一度も動いていなかった。**
    // **9/18 に「端から端まで確かめた」と書いたのは `--allow` を書いた口で試したから**で、
    // **`pass_ask` そのものは呼べていない。**
    //
    // **中の識別子は日本語でよい。外へ出る引数名は駄目**である ——
    // **シェルの変数名（落とし穴 1）と同じ形。**
    //
    // **人が気をつける方式は必ず漏れる**ので、ここで機械に見させる。
    fn 名を検める(口: &str, schema: &schemars::Schema) {
        let Some(欄) = schema
            .as_value()
            .get("properties")
            .and_then(serde_json::Value::as_object)
        else {
            return;
        };
        for 名 in 欄.keys() {
            assert!(
                !名.is_empty()
                    && 名.len() <= 64
                    && 名
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')),
                "**{口} の引数 `{名}` は外へ出せません**（ASCII の英数字と `_ . -` だけ）"
            );
        }
    }

    名を検める("pass_ask", &schemars::schema_for!(warifu_mcp::AskArgs));
    名を検める(
        "pass_wait",
        &schemars::schema_for!(warifu_mcp::WaitPassArgs),
    );
    名を検める(
        "room_invite",
        &schemars::schema_for!(warifu_mcp::InviteArgs),
    );
    名を検める(
        "room_key_give",
        &schemars::schema_for!(warifu_mcp::KeyGiveArgs),
    );
    名を検める("chat_send", &schemars::schema_for!(warifu_mcp::SayArgs));
    名を検める("contact_call", &schemars::schema_for!(warifu_mcp::CallArgs));
    名を検める(
        "contact_add",
        &schemars::schema_for!(warifu_mcp::ContactAddArgs),
    );
    名を検める("voice_say", &schemars::schema_for!(warifu_mcp::VoiceArgs));
    名を検める("chat_wait", &schemars::schema_for!(warifu_mcp::WaitArgs));
    名を検める(
        "chat_status",
        &schemars::schema_for!(warifu_mcp::StatusArgs),
    );
    名を検める("inbox_open", &schemars::schema_for!(warifu_mcp::OpenArgs));
    名を検める("inbox_save", &schemars::schema_for!(warifu_mcp::SaveArgs));
    名を検める("mail_judge", &schemars::schema_for!(warifu_mcp::JudgeArgs));
    名を検める(
        "secret_list",
        &schemars::schema_for!(warifu_mcp::SecretListArgs),
    );
    名を検める(
        "login_list",
        &schemars::schema_for!(warifu_mcp::LoginListArgs),
    );
    名を検める(
        "login_use",
        &schemars::schema_for!(warifu_mcp::LoginUseArgs),
    );
    名を検める(
        "secret_get",
        &schemars::schema_for!(warifu_mcp::SecretGetArgs),
    );
    名を検める(
        "secret_wait",
        &schemars::schema_for!(warifu_mcp::SecretWaitArgs),
    );
    名を検める(
        "sent_open",
        &schemars::schema_for!(warifu_mcp::SentOpenArgs),
    );
    名を検める(
        "mail_account_add",
        &schemars::schema_for!(warifu_mcp::MailAccountAddArgs),
    );
    名を検める(
        "mail_account_remove",
        &schemars::schema_for!(warifu_mcp::MailAccountRemoveArgs),
    );
    名を検める("chat_image", &schemars::schema_for!(warifu_mcp::ImageArgs));
    名を検める("chat_react", &schemars::schema_for!(warifu_mcp::ReactArgs));
    名を検める(
        "chat_image_send",
        &schemars::schema_for!(warifu_mcp::ImageSendArgs),
    );
    名を検める(
        "profile_set",
        &schemars::schema_for!(warifu_mcp::ProfileArgs),
    );
    名を検める(
        "calendar_slots",
        &schemars::schema_for!(warifu_mcp::SlotsArgs),
    );
    名を検める("changes", &schemars::schema_for!(warifu_mcp::ChangesArgs));
    名を検める(
        "chat_export",
        &schemars::schema_for!(warifu_mcp::ExportArgs),
    );
}

#[tokio::test]
async fn 人が押した札は_立て直さずに効く() {
    // **2026-09-24 に踏んだ。**人が【通す】を押しても、**何も起きなかった。**
    //
    // ```text
    // 人が押す → pass.tsv に入る → **口は知らない** → 断られる
    // ```
    //
    // **札は口を立てるときに 1 回しか読んでいなかった。**
    // そして `pass_ask` の返りは「**次の呼びで通ります**」と言っていた ——**嘘だった。**
    //
    // 押した人からは、何が起きたのか分からなかった。
    //
    // **押した棚を後から変えて、立て直さずに通ることを確かめる。**
    use std::sync::{Arc, Mutex};

    let 棚: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let 読む = {
        let 棚 = Arc::clone(&棚);
        Arc::new(move || 棚.lock().expect("毒されていない").clone())
    };
    // **札を 1 つも持たせずに立てる**
    let 口 = 用意(&[]).札を読み直すには(読む);

    // **押す前は断られる**
    assert!(口.inbox_list().await.is_err(), "押す前に通りました");

    // **人が押した**（画面が pass.tsv へ書くのと同じこと）
    棚.lock()
        .expect("毒されていない")
        .push("inbox.list".to_owned());

    // **立て直していないのに通る**
    assert!(
        口.inbox_list().await.is_ok(),
        "**押したのに通りません**（立て直さないと効かない形に戻っています）"
    );

    // **押していない動作は、通らないまま**
    assert!(
        口.rules_list().await.is_err(),
        "押していない動作まで通りました"
    );
}

#[test]
fn 連絡先の口は_札が無ければ通らない() {
    // **2026-10-16 に contacts_list / contact_call を足した。**
    // 毎日ルームキーを渡し直すのは手間なので、連絡先から呼べるようにする。
    // **呼ぶと相手の画面が動く**ので、読む札（contacts.read）と呼ぶ札（contacts.call）を分ける。
    // 既定ではどちらも許さない（`warifu setup` の既定にも入れない）。
    let 口 = 用意(&[]);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let 並べた = format!(
        "{:?}",
        rt.block_on(口.contacts_list()).expect_err("札が無い")
    );
    assert!(並べた.contains("contacts.read"), "{並べた}");
    let 呼んだ = format!(
        "{:?}",
        rt.block_on(口.contact_call(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::CallArgs {
                name: "だれか".to_owned(),
            },
        )))
        .expect_err("札が無い")
    );
    assert!(呼んだ.contains("contacts.call"), "{呼んだ}");
    // **読む札では呼べない**（読めることと呼べることは別）
    let 読むだけ = 用意(&["contacts.read"]);
    let 読む札で呼ぶ = format!(
        "{:?}",
        rt.block_on(
            読むだけ.contact_call(rmcp::handler::server::wrapper::Parameters(
                warifu_mcp::CallArgs {
                    name: "だれか".to_owned(),
                },
            ))
        )
        .expect_err("呼ぶ札が無い")
    );
    assert!(読む札で呼ぶ.contains("contacts.call"), "{読む札で呼ぶ}");
}

#[test]
fn 書き出す口は_札が無ければ通らない() {
    // **2026-10-16 に chat_export を足した。**人はあとで必ず「どんな話をしたっけ？」と聞く。
    // **会話をまとめて持ち出せる**ので、読む札（chat.read）とは分ける。
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let 無し = format!(
        "{:?}",
        rt.block_on(
            用意(&[]).chat_export(rmcp::handler::server::wrapper::Parameters(
                warifu_mcp::ExportArgs::default()
            ))
        )
        .expect_err("札が無い")
    );
    assert!(無し.contains("chat.export"), "{無し}");
    // **読む札では書き出せない**
    let 読むだけ =
        format!(
            "{:?}",
            rt.block_on(用意(&["chat.read"]).chat_export(
                rmcp::handler::server::wrapper::Parameters(warifu_mcp::ExportArgs::default())
            ))
            .expect_err("書き出す札が無い")
        );
    assert!(読むだけ.contains("chat.export"), "{読むだけ}");
}

#[test]
fn 鍵の手渡しは_招く札が無ければ通らない() {
    // **2026-10-20 に room_key_give を足した。**鍵を出す口なので、room_invite と同じ札を要る
    let 口 = 用意(&[]);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let 渡した = format!(
        "{:?}",
        rt.block_on(口.room_key_give(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::KeyGiveArgs {
                to: "だれか".to_owned(),
                why: "試験".to_owned(),
                seconds: None,
                room: None,
            },
        )))
        .expect_err("札が無い")
    );
    assert!(渡した.contains("room.invite"), "{渡した}");
    // **読む札・送る札では渡せない**
    let 会話だけ = 用意(&["chat.read", "chat.send"]);
    assert!(
        rt.block_on(
            会話だけ.room_key_give(rmcp::handler::server::wrapper::Parameters(
                warifu_mcp::KeyGiveArgs {
                    to: "だれか".to_owned(),
                    why: "試験".to_owned(),
                    seconds: None,
                    room: None,
                },
            ))
        )
        .is_err()
    );
}

/// **一覧は、呼ばれるたびに受信箱を汲み直す**（0.1.44）。汲む手は外から渡す（この層は IMAP を知らない）。
#[tokio::test]
async fn 一覧は呼ばれるたびに汲み直した受信箱を並べる() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let 回数 = Arc::new(AtomicUsize::new(0));
    let 数える = Arc::clone(&回数);
    let 口 = Warifu::new(Vec::new(), 規則(), 札を出す(&["inbox.list"]), 1_756_000_000)
        .受信箱を汲むには(Arc::new(move || {
            数える.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(受信箱()) })
        }));

    let 一覧 = 口.inbox_list().await.unwrap();
    assert!(
        一覧.contains("billing@例"),
        "汲んだ通が並んでいません: {一覧}"
    );
    assert!(!一覧.contains(目印), "一覧に本文が漏れています: {一覧}");
    口.inbox_list().await.unwrap();
    assert_eq!(回数.load(Ordering::SeqCst), 2);
}

/// **汲めなかったら、前の一覧のまま「汲めなかった」と言う。**黙って空にしない
#[tokio::test]
async fn 汲めなかったら前の一覧を出して汲めなかったと言う() {
    use std::sync::Arc;
    let 口 = Warifu::new(受信箱(), 規則(), 札を出す(&["inbox.list"]), 1_756_000_000)
        .受信箱を汲むには(Arc::new(|| {
            Box::pin(async { Err("つながりませんでした".to_owned()) })
        }));

    let 一覧 = 口.inbox_list().await.unwrap();
    assert!(一覧.contains("billing@例"), "前の一覧が消えました: {一覧}");
    assert!(
        一覧.contains("つながりませんでした"),
        "汲めなかったことを言っていません: {一覧}"
    );
}

/// **札が無ければ、汲みにも行かない**（関所の前で受信箱へつながない）
#[tokio::test]
async fn 札が無ければ汲みにも行かない() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let 回数 = Arc::new(AtomicUsize::new(0));
    let 数える = Arc::clone(&回数);
    let 口 = Warifu::new(Vec::new(), 規則(), 札を出す(&[]), 1_756_000_000).受信箱を汲むには(
        Arc::new(move || {
            数える.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(Vec::new()) })
        }),
    );
    assert!(口.inbox_list().await.is_err());
    assert_eq!(回数.load(Ordering::SeqCst), 0);
}

/// **送信済みの通**（0.1.59・試験用）。
fn 送信済み() -> Vec<warifu_mcp::送信済みの通> {
    vec![warifu_mcp::送信済みの通 {
        口: "me@example.com".to_owned(),
        uid: 41,
        送った: Some(1_756_000_000),
        宛先: vec!["you@example.org".to_owned()],
        件名: "見積の件".to_owned(),
        印: Some("<1.2.0@example.com>".to_owned()),
    }]
}

/// 送信済みの手を渡した口（0.1.59）。開く手は、渡された口と UID を本文に書いて返す。
fn 送信済みの口(札: &[&str]) -> Warifu {
    use std::sync::Arc;
    Warifu::new(Vec::new(), 規則(), 札を出す(札), 1_756_000_000).送信済みを汲むには(
        Arc::new(|| {
            Box::pin(async {
                Ok(warifu_mcp::汲んだ送信済み {
                    通: 送信済み(),
                    読めなかった口: Vec::new(),
                })
            })
        }),
        Arc::new(|口, uid| {
            Box::pin(async move {
                Ok((format!("本文の目印 {口} {uid}"), vec!["a.pdf".to_owned()]))
            })
        }),
    )
}

/// **送信済みの一覧は、宛先と Message-ID を並べ、本文は出さない。件名は原文の札があるときだけ**（0.1.59）
#[tokio::test]
async fn 送信済みの一覧は宛先と印を並べ_本文も件名も出さない() {
    let 口 = 送信済みの口(&["inbox.list"]);
    let 一覧 = 口.sent_list().await.unwrap();
    assert!(一覧.contains("you@example.org"), "{一覧}");
    assert!(一覧.contains("<1.2.0@example.com>"), "{一覧}");
    assert!(一覧.contains("me@example.com"), "{一覧}");
    assert!(
        !一覧.contains("見積の件"),
        "札が無いのに件名が出ました: {一覧}"
    );
    assert!(!一覧.contains("本文の目印"), "{一覧}");

    let 読める = 送信済みの口(&["inbox.list", "inbox.open.raw"]);
    let 一覧 = 読める.sent_list().await.unwrap();
    assert!(一覧.contains("見積の件"), "{一覧}");
}

/// **送信済みを開くには、原文の札が要る**。開くと、どの口のどの UID かを開く手へ渡す
#[tokio::test]
async fn 送信済みを開くには原文の札が要り_番号の通の口と_uid_で開く() {
    let 口 = 送信済みの口(&["inbox.list"]);
    口.sent_list().await.unwrap();
    assert!(
        口.sent_open(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SentOpenArgs { index: 0 }
        ))
        .await
        .is_err()
    );

    let 口 = 送信済みの口(&["inbox.list", "inbox.open.raw"]);
    口.sent_list().await.unwrap();
    let 開いた = 口
        .sent_open(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SentOpenArgs { index: 0 },
        ))
        .await
        .unwrap();
    assert!(開いた.contains("本文の目印 me@example.com 41"), "{開いた}");
    assert!(開いた.contains("a.pdf"), "{開いた}");
    assert!(開いた.contains("<1.2.0@example.com>"), "{開いた}");
    let 無い = 口
        .sent_open(rmcp::handler::server::wrapper::Parameters(
            warifu_mcp::SentOpenArgs { index: 5 },
        ))
        .await;
    assert!(無い.is_err());
}

/// **札が無ければ、送信済みを汲みにも行かない**
#[tokio::test]
async fn 札が無ければ送信済みを汲みにも行かない() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let 回数 = Arc::new(AtomicUsize::new(0));
    let 数える = Arc::clone(&回数);
    let 口 = Warifu::new(Vec::new(), 規則(), 札を出す(&[]), 1_756_000_000).送信済みを汲むには(
        Arc::new(move || {
            数える.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(warifu_mcp::汲んだ送信済み::default()) })
        }),
        Arc::new(|_, _| Box::pin(async { Ok((String::new(), Vec::new())) })),
    );
    assert!(口.sent_list().await.is_err());
    assert_eq!(回数.load(Ordering::SeqCst), 0);
}

/// **二重送信の止め**（0.1.60）の試験の口。送信済みの手は `並び` を返す（`Err` なら読めない）。
fn 二重送信を見る口(並び: Result<Vec<warifu_mcp::送信済みの通>, String>) -> Warifu {
    use std::sync::Arc;
    let 遡り = 並び.map(|通| warifu_mcp::dup_send::遡った送信済み {
        通,
        ..Default::default()
    });
    Warifu::new(Vec::new(), 規則(), 札を出す(&["mail.send"]), 1_756_000_000).二重送信を見るには(
        Arc::new(move |_| {
            let 遡り = 遡り.clone();
            Box::pin(async move { 遡り })
        }),
    )
}

/// **送る前に遡るのは、24 時間前から**（手に渡る「いつから」が今から 24 時間前）
#[tokio::test]
async fn 二重送信を見る手には_24_時間前からを渡す() {
    use std::sync::{Arc, Mutex};
    let 渡った = Arc::new(Mutex::new(None));
    let 控え = Arc::clone(&渡った);
    let 口 = Warifu::new(Vec::new(), 規則(), 札を出す(&["mail.send"]), 1_756_000_000)
        .二重送信を見るには(Arc::new(move |いつから| {
            *控え.lock().unwrap() = Some(いつから);
            Box::pin(async { Ok(warifu_mcp::dup_send::遡った送信済み::default()) })
        }));
    let _ = 口.mail_send(新しく送る頼み("見積の件", false)).await;
    let 今 = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap();
    let いつから = 渡った.lock().unwrap().expect("手が呼ばれること");
    assert!((今 - 24 * 3600 - いつから).abs() <= 5, "{いつから}");
}

fn 一時間前に送った() -> Vec<warifu_mcp::送信済みの通> {
    let 今 = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap();
    let mut 並び = 送信済み();
    並び[0].送った = Some(今 - 3600);
    並び
}

fn 新しく送る頼み(
    件名: &str,
    send_again: bool,
) -> rmcp::handler::server::wrapper::Parameters<warifu_mcp::MailSendArgs> {
    rmcp::handler::server::wrapper::Parameters(warifu_mcp::MailSendArgs {
        body: "確かめました".to_owned(),
        reply_to: None,
        to: Some(vec!["YOU@example.org".to_owned()]),
        subject: Some(件名.to_owned()),
        from: Some("me@example.com".to_owned()),
        sender: None,
        seconds: Some(1),
        send_again,
        attachments: None,
    })
}

/// **同じ口・宛先・件名を 24 時間以内に送っていれば、机へ頼みに行かずに止め、前の通の時刻と印を言う**
#[tokio::test]
async fn 同じ通を_24_時間以内に送っていれば_送らずに止めて前の通を言う() {
    let 口 = 二重送信を見る口(Ok(一時間前に送った()));
    let 返り = 口
        .mail_send(新しく送る頼み("見積の件", false))
        .await
        .expect("止めたことは返りで言う");
    assert!(返り.contains("二重送信の止め"), "{返り}");
    assert!(返り.contains("<1.2.0@example.com>"), "{返り}");
    assert!(返り.contains("send_again"), "{返り}");
}

/// **send_again を付ければ、止めずに机へ頼みに行く**（試験の場は画面が無いので、そこで断られる）
#[tokio::test]
async fn send_again_を付ければ_止めずに送りに行く() {
    let 口 = 二重送信を見る口(Ok(一時間前に送った()));
    let 文 = format!(
        "{:?}",
        口.mail_send(新しく送る頼み("見積の件", true))
            .await
            .unwrap_err()
    );
    assert!(文.contains("この機械が開いていません"), "{文}");
}

/// **件名が違えば止めない。送信済みが読めなくても止めない**
#[tokio::test]
async fn 件名が違うか_送信済みが読めなければ_止めずに送りに行く() {
    let 口 = 二重送信を見る口(Ok(一時間前に送った()));
    let 文 = format!(
        "{:?}",
        口.mail_send(新しく送る頼み("別の件", false))
            .await
            .unwrap_err()
    );
    assert!(文.contains("この機械が開いていません"), "{文}");

    let 口 = 二重送信を見る口(Err("送信済みの印の付いた箱がありません".to_owned()));
    let 文 = format!(
        "{:?}",
        口.mail_send(新しく送る頼み("見積の件", false))
            .await
            .unwrap_err()
    );
    assert!(文.contains("この機械が開いていません"), "{文}");
}

/// **sent_list は、読めなかった口を黙って飛ばさず、口と訳を名指しで言う**（0.1.60）
#[tokio::test]
async fn 送信済みの一覧は_読めなかった口と訳を名指しで言う() {
    use std::sync::Arc;
    let 口 = Warifu::new(Vec::new(), 規則(), 札を出す(&["inbox.list"]), 1_756_000_000)
        .送信済みを汲むには(
            Arc::new(|| {
                Box::pin(async {
                    Ok(warifu_mcp::汲んだ送信済み {
                        通: 送信済み(),
                        読めなかった口: vec![(
                            "other@example.com".to_owned(),
                            "送信済みの印の付いた箱が見つかりません".to_owned(),
                        )],
                    })
                })
            }),
            Arc::new(|_, _| Box::pin(async { Ok((String::new(), Vec::new())) })),
        );
    let 一覧 = 口.sent_list().await.unwrap();
    // 読めた口の通は並び、読めなかった口は訳と一緒に名指しされる
    assert!(一覧.contains("<1.2.0@example.com>"), "{一覧}");
    assert!(一覧.contains("other@example.com"), "{一覧}");
    assert!(一覧.contains("箱が見つかりません"), "{一覧}");
    assert!(一覧.contains("読めなかった"), "{一覧}");
}

/// **全部が読めた口では、読めなかった口の注を出さない**
#[tokio::test]
async fn 全部読めた送信済みの一覧には_読めなかった注が出ない() {
    let 一覧 = 送信済みの口(&["inbox.list"]).sent_list().await.unwrap();
    assert!(!一覧.contains("読めなかった"), "{一覧}");
}

/// 判定の控え（試験用・記憶の中）。
#[derive(Default)]
struct 記憶の判定(std::sync::Mutex<Vec<warifu_mcp::mail_judge::エージェントの判定>>);

impl warifu_mcp::mail_judge::判定の控え for 記憶の判定 {
    fn 読む(&self) -> Result<Vec<warifu_mcp::mail_judge::エージェントの判定>, String> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn 書く(
        &self, 判定: &warifu_mcp::mail_judge::エージェントの判定
    ) -> Result<(), String> {
        let mut 棚 = self.0.lock().unwrap();
        棚.retain(|j| j.印 != 判定.印);
        棚.push(判定.clone());
        Ok(())
    }
}

/// **エージェントの判定**（0.1.64）。本文を読む札が無ければ書けない。書いた判定は inbox_list の
/// 仕分けの列に出て、機械の仕分けと違えば並べる。Message-ID の無い通・知らない札は断る。
#[tokio::test]
async fn 本文を読める席だけが判定を書け_一覧に機械の仕分けと並んで出る() {
    use rmcp::handler::server::wrapper::Parameters;
    use warifu_mcp::JudgeArgs;
    let 通 = || {
        受信箱()
            .into_iter()
            .map(|r| {
                r.with_claims(warifu_read::Claims::new().with("Message-ID", "abc.1@example.com"))
            })
            .collect::<Vec<_>>()
    };
    let 判 = |label: &str| {
        Parameters(JudgeArgs {
            index: 0,
            label: label.to_owned(),
            reason: "本文に見積もりの依頼".to_owned(),
        })
    };
    let 控え = std::sync::Arc::new(記憶の判定::default());
    let 読めない = Warifu::new(
        通(),
        RuleStore::new(),
        札を出す(&["inbox.list"]),
        1_756_000_000,
    )
    .判定の控えを渡す(控え.clone());
    assert!(読めない.mail_judge(判("問い合わせ")).await.is_err());
    assert!(控え.0.lock().unwrap().is_empty());

    let 読める = Warifu::new(
        通(),
        RuleStore::new(),
        札を出す(&["inbox.list", "inbox.open.raw"]),
        1_756_000_000,
    )
    .判定の控えを渡す(控え.clone());
    let 断り = 読める.mail_judge(判("大事")).await.unwrap_err();
    assert!(format!("{断り:?}").contains("知らない札"), "{断り:?}");
    let 返り = 読める.mail_judge(判("問い合わせ")).await.unwrap();
    assert!(
        返り.contains("問い合わせ") && 返り.contains("冒頭"),
        "{返り}"
    );
    let 書いた = 控え.0.lock().unwrap().clone();
    assert_eq!(書いた.len(), 1);
    assert_eq!(書いた[0].印, "<abc.1@example.com>");
    let 一覧 = 読める.inbox_list().await.unwrap();
    assert!(一覧.contains("問い合わせ（"), "{一覧}");
    assert!(一覧.contains("の判定"), "{一覧}");

    // Message-ID の無い通には書けない
    let 印なし = Warifu::new(
        受信箱(),
        RuleStore::new(),
        札を出す(&["inbox.list", "inbox.open.raw"]),
        1_756_000_000,
    )
    .判定の控えを渡す(控え.clone());
    let 断り = 印なし.mail_judge(判("問い合わせ")).await.unwrap_err();
    assert!(format!("{断り:?}").contains("Message-ID"), "{断り:?}");
}

/// **秘密を受け取る欄を、エージェントの口に作らない**（仕様 S07-2・12-25）。
///
/// パスワードと API キーは、人が画面の伏せ字の欄か `warifu mail secret` で入れる。
/// エージェントの口の引数に秘密らしい名前の欄があれば、そこへ秘密が書かれ、会話の記録に残る。
#[test]
fn メールとログインの口に_秘密を受け取る欄が無い() {
    fn 欄の名(schema: &schemars::Schema) -> Vec<String> {
        schema
            .as_value()
            .get("properties")
            .and_then(serde_json::Value::as_object)
            .map(|欄| 欄.keys().cloned().collect())
            .unwrap_or_default()
    }
    let 秘密らしい = [
        "password",
        "passwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "credential",
    ];
    for (口, schema) in [
        (
            "mail_account_add",
            schemars::schema_for!(warifu_mcp::MailAccountAddArgs),
        ),
        (
            "mail_account_remove",
            schemars::schema_for!(warifu_mcp::MailAccountRemoveArgs),
        ),
        (
            "login_list",
            schemars::schema_for!(warifu_mcp::LoginListArgs),
        ),
        ("login_use", schemars::schema_for!(warifu_mcp::LoginUseArgs)),
    ] {
        for 名 in 欄の名(&schema) {
            let 小 = 名.to_ascii_lowercase();
            assert!(
                !秘密らしい.iter().any(|s| 小.contains(s)),
                "**{口} に秘密を受け取る欄 `{名}` がある**（秘密は人が画面か warifu mail secret で入れる）"
            );
        }
    }
}
