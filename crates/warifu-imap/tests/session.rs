//! 受信箱とのやり取り。**繋がらない環境でも走る**（baseline §4）。
//!
//! `issues/007` の完了条件「既存の IMAP アカウント 1 つだけで動く」の、
//! **サーバとのやり取りの側**をここで固定する。
//!
//! 実サーバへは繋がない。台本を読ませる流れを渡して、
//! **こちらが何を送るか**と**返ってきたものをどう読むか**を確かめる。

use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use warifu_imap::{Account, Error, Mailbox, 読む箱, 通の所};

/// 台本どおりに返す流れ。**こちらが書いたものは全部取っておく。**
#[derive(Debug)]
struct 台本 {
    読ませる: Vec<u8>,
    位置: usize,
    書かれた: Arc<Mutex<Vec<u8>>>,
}

impl 台本 {
    fn new(読ませる: Vec<u8>) -> (Self, Arc<Mutex<Vec<u8>>>) {
        let 書かれた = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                読ませる,
                位置: 0,
                書かれた: Arc::clone(&書かれた),
            },
            書かれた,
        )
    }
}

impl AsyncRead for 台本 {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let 残り = &self.読ませる[self.位置..];
        let n = 残り.len().min(buf.remaining());
        buf.put_slice(&残り[..n]);
        self.位置 += n;
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for 台本 {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        self.書かれた.lock().unwrap().extend_from_slice(buf);
        Poll::Ready(Ok(buf.len()))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

const 一通: &str = "From: billing@example.com\r\n\
Subject: invoice\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
goukei 12000\r\n";

/// 未読が 1 通ある受信箱の台本。
fn 未読が一通ある() -> Vec<u8> {
    format!(
        "* OK IMAP4rev1 ready\r\n\
         A0001 OK LOGIN completed\r\n\
         * 1 EXISTS\r\n\
         A0002 OK [READ-ONLY] EXAMINE completed\r\n\
         * SEARCH 1\r\n\
         A0003 OK SEARCH completed\r\n\
         * 1 FETCH (BODY[] {{{}}}\r\n{})\r\n\
         A0004 OK FETCH completed\r\n\
         A0005 OK LOGOUT completed\r\n",
        一通.len(),
        一通
    )
    .into_bytes()
}

#[tokio::test]
async fn 未読を取り込んで読み取り層に渡せる() {
    let (流れ, _) = 台本::new(未読が一通ある());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();

    let 届いた = 受信箱.fetch_unseen(50, 1_756_000_000).await.unwrap();

    assert_eq!(届いた.len(), 1);
    assert_eq!(届いた[0].sender().as_str(), "billing@example.com");
    assert_eq!(届いた[0].received_at(), 1_756_000_000, "こちらの時計が入る");
}

#[tokio::test]
async fn 読んだ印を付けない() {
    // BODY[] にするとサーバ側で既読になる。**人がまだ見ていないものを既読にしない。**
    let (流れ, 書かれた) = 台本::new(未読が一通ある());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    受信箱.fetch_unseen(50, 100).await.unwrap();

    let 送ったもの = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();

    assert!(
        送ったもの.contains("BODY.PEEK[]"),
        "送った命令: {送ったもの}"
    );
    assert!(
        !送ったもの.contains("FETCH 1 BODY[]"),
        "既読になる形で取りに行っています: {送ったもの}"
    );
}

#[tokio::test]
async fn 受信箱は読むだけで開き_書ける形で開かない() {
    // SELECT は書ける形で開き、「最近届いた」印を落とす。割符は読むだけ（0.1.44）
    let (流れ, 書かれた) = 台本::new(未読が一通ある());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    受信箱.fetch_unseen(50, 100).await.unwrap();
    let 送ったもの = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(
        送ったもの.contains("EXAMINE \"INBOX\""),
        "送った命令: {送ったもの}"
    );
    assert!(
        !送ったもの.contains("SELECT"),
        "書ける形で開いています: {送ったもの}"
    );
}

#[tokio::test]
async fn 数を聞くと_通の数と未読の数だけを返し_中身は取らない() {
    let 台 = "* OK ready\r\n\
              A0001 OK LOGIN completed\r\n\
              * 12 EXISTS\r\n\
              A0002 OK [READ-ONLY] EXAMINE completed\r\n\
              * SEARCH 3 7 12\r\n\
              A0003 OK SEARCH completed\r\n";
    let (流れ, 書かれた) = 台本::new(台.as_bytes().to_vec());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 数 = 受信箱.count().await.unwrap();
    assert_eq!(
        数,
        warifu_imap::数 {
            全部: 12, 未読: 3
        }
    );
    assert!(!String::from_utf8_lossy(&書かれた.lock().unwrap()).contains("FETCH"));
}

#[tokio::test]
async fn 未読が無ければ空で返る() {
    let 台 = "* OK ready\r\n\
              A0001 OK LOGIN completed\r\n\
              * 0 EXISTS\r\n\
              A0002 OK [READ-ONLY] EXAMINE completed\r\n\
              * SEARCH\r\n\
              A0003 OK SEARCH completed\r\n";
    let (流れ, 書かれた) = 台本::new(台.as_bytes().to_vec());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();

    assert!(受信箱.fetch_unseen(50, 100).await.unwrap().is_empty());
    // 取るものが無いのに FETCH を投げない
    assert!(!String::from_utf8_lossy(&書かれた.lock().unwrap()).contains("FETCH"));
}

#[tokio::test]
async fn ログインに失敗したら理由に利用者名を載せない() {
    // 失敗の理由は残すが、**誰の資格情報かはログに残さない**（baseline §14）。
    let 台 = "* OK ready\r\nA0001 NO [AUTHENTICATIONFAILED] Authentication failed for watashi\r\n";
    let (流れ, _) = 台本::new(台.as_bytes().to_vec());

    let 結果 = Mailbox::login(流れ, "watashi", "himitsu").await;

    match 結果 {
        Err(Error::Imap(理由)) => {
            assert!(
                !理由.contains("watashi"),
                "利用者名が理由に残っています: {理由}"
            );
            assert!(
                !理由.contains("himitsu"),
                "パスワードが理由に残っています: {理由}"
            );
        }
        Err(e) => panic!("別の理由で落ちました: {e:?}"),
        Ok(_) => panic!("ログインが失敗しませんでした"),
    }
}

#[test]
fn パスワードが表示に出ない() {
    let 繋ぎ先 = Account::new("imap.example.com", 993, "watashi@例", "HIMITSU-9f3a").unwrap();

    let 出力 = format!("{繋ぎ先:?}");
    assert!(
        !出力.contains("HIMITSU-9f3a"),
        "パスワードが出ています: {出力}"
    );
    assert!(
        出力.contains("imap.example.com"),
        "繋ぎ先は見えてよい: {出力}"
    );
}

#[test]
fn 資格情報が欠けていれば受け取らない() {
    assert_eq!(
        Account::new("", 993, "u", "p").unwrap_err(),
        Error::NoCredentials
    );
    assert_eq!(
        Account::new("h", 993, "", "p").unwrap_err(),
        Error::NoCredentials
    );
    assert_eq!(
        Account::new("h", 993, "u", "").unwrap_err(),
        Error::NoCredentials
    );
}

/// 3 通ある受信箱で、新しい 2 通の見出しを返す台本（0.1.44）。
fn 見出しの台本() -> Vec<u8> {
    let h2 = "From: Yamada <a@example.com>\r\nSubject: one\r\n\r\n";
    let h3 = "From: b@example.com\r\nSubject: two\r\n\r\n";
    format!(
        "* OK ready\r\n\
         A0001 OK LOGIN completed\r\n\
         * 3 EXISTS\r\n\
         A0002 OK [READ-ONLY] EXAMINE completed\r\n\
         * 2 FETCH (UID 20 FLAGS (\\Seen) INTERNALDATE \"05-Nov-2026 11:42:00 +0900\" BODY[HEADER] {{{}}}\r\n{})\r\n\
         * 3 FETCH (UID 30 FLAGS () INTERNALDATE \"05-Nov-2026 12:00:00 +0900\" BODY[HEADER] {{{}}}\r\n{})\r\n\
         A0003 OK FETCH completed\r\n",
        h2.len(),
        h2,
        h3.len(),
        h3
    )
    .into_bytes()
}

#[tokio::test]
async fn 一覧は新しい順に見出しだけを返し_本文を取らず既読にもしない() {
    let (流れ, 書かれた) = 台本::new(見出しの台本());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 行 = 受信箱.一覧(2).await.unwrap();

    assert_eq!(行.len(), 2);
    assert_eq!(
        (行[0].uid, 行[0].件名.as_str(), 行[0].既読),
        (30, "two", false)
    );
    assert_eq!(
        (行[1].uid, 行[1].名.as_deref(), 行[1].既読),
        (20, Some("Yamada"), true)
    );
    // サーバが受け取った時刻（2026-11-05 03:00:00Z）
    assert_eq!(行[0].届いた, Some(1_793_847_600));

    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(
        送った.contains("FETCH 2:3 (UID FLAGS INTERNALDATE BODY.PEEK[HEADER])"),
        "{送った}"
    );
    assert!(
        !送った.contains("BODY[]"),
        "本文を取りに行っています: {送った}"
    );
}

#[tokio::test]
async fn 受信箱が空なら一覧は何も取りに行かない() {
    let 台 = "* OK ready\r\nA0001 OK LOGIN completed\r\n* 0 EXISTS\r\nA0002 OK [READ-ONLY] EXAMINE completed\r\n";
    let (流れ, 書かれた) = 台本::new(台.as_bytes().to_vec());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    assert!(受信箱.一覧(50).await.unwrap().is_empty());
    assert!(!String::from_utf8_lossy(&書かれた.lock().unwrap()).contains("FETCH"));
}

#[tokio::test]
async fn 一通を開いても既読にせず_外の画像は数えるだけ() {
    let 生 = "From: a@example.com\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>mitsumori</p><img src=\"https://t.example.com/o.gif\">\r\n";
    let 台 = format!(
        "* OK ready\r\nA0001 OK LOGIN completed\r\n* 3 EXISTS\r\nA0002 OK [READ-ONLY] EXAMINE completed\r\n\
         * 3 FETCH (UID 30 BODY[] {{{}}}\r\n{})\r\nA0003 OK FETCH completed\r\n",
        生.len(),
        生
    );
    let (流れ, 書かれた) = 台本::new(台.into_bytes());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 開いた = 受信箱.開く(30).await.unwrap();

    assert_eq!(開いた.外の画像, 1);
    assert!(
        開いた.本文.contains("mitsumori") && !開いた.本文.contains("<img"),
        "{}",
        開いた.本文
    );
    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(送った.contains("UID FETCH 30 BODY.PEEK[]"), "{送った}");
}

#[tokio::test]
async fn 新しい順に取ると_本文ごと取っても既読にせず_時刻はサーバの受け取り() {
    let a = "From: a@example.com\r\nSubject: one\r\n\r\nhon-1\r\n";
    let b = "From: b@example.com\r\nSubject: two\r\n\r\nhon-2\r\n";
    let 台 = format!(
        "* OK ready\r\nA0001 OK LOGIN completed\r\n* 3 EXISTS\r\nA0002 OK [READ-ONLY] EXAMINE completed\r\n\
         * 2 FETCH (INTERNALDATE \"05-Nov-2026 11:42:00 +0900\" BODY[] {{{}}}\r\n{})\r\n\
         * 3 FETCH (INTERNALDATE \"05-Nov-2026 12:00:00 +0900\" BODY[] {{{}}}\r\n{})\r\n\
         A0003 OK FETCH completed\r\n",
        a.len(),
        a,
        b.len(),
        b
    );
    let (流れ, 書かれた) = 台本::new(台.into_bytes());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 通 = 受信箱.新しい順に取る(2, 1, None).await.unwrap();

    assert_eq!(通.len(), 2);
    assert_eq!(通[0].sender().as_str(), "b@example.com", "新しい順");
    assert_eq!(通[0].received_at(), 1_793_847_600);
    assert_eq!(
        通[0].仕分け().map(|s| s.札),
        Some(warifu_read::札::未分類),
        "ヘッダの仕分けを添える"
    );
    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(
        送った.contains("FETCH 2:3 (INTERNALDATE BODY.PEEK[])"),
        "{送った}"
    );
}

/// Gmail（`X-GM-EXT-1`）で「全部」を選んだときの台本（0.1.69）。
/// LIST に「すべてのメール」（\All）・ごみ箱・迷惑があり、すべてのメールに 3 通。うち 1 通はごみ箱のラベル。
fn gmail_の全部の台本() -> Vec<u8> {
    let h1 = "From: a@example.com\r\nSubject: inbox\r\n\r\n";
    let h2 = "From: b@example.com\r\nSubject: labelled\r\n\r\n";
    let h3 = "From: c@example.com\r\nSubject: trashed\r\n\r\n";
    format!(
        "* OK Gimap ready\r\n\
         A0001 OK LOGIN completed\r\n\
         * CAPABILITY IMAP4rev1 UNSELECT IDLE NAMESPACE QUOTA ID XLIST CHILDREN X-GM-EXT-1 UIDPLUS\r\n\
         A0002 OK Thats all she wrote!\r\n\
         * LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n\
         * LIST (\\HasNoChildren) \"/\" \"&istsQmb4-\"\r\n\
         * LIST (\\HasChildren \\Noselect) \"/\" \"[Gmail]\"\r\n\
         * LIST (\\All \\HasNoChildren) \"/\" \"[Gmail]/&MFkweTBmMG4w4TD8MOs-\"\r\n\
         * LIST (\\HasNoChildren \\Trash) \"/\" \"[Gmail]/&MLQw33ux-\"\r\n\
         * LIST (\\HasNoChildren \\Junk) \"/\" \"[Gmail]/&j,dg0TDhMPww6w-\"\r\n\
         A0003 OK Success\r\n\
         * 3 EXISTS\r\n\
         * OK [UIDVALIDITY 11] UIDs valid.\r\n\
         A0004 OK [READ-ONLY] [Gmail]/All Mail selected.\r\n\
         * 1 FETCH (UID 5 FLAGS (\\Seen) INTERNALDATE \"05-Nov-2026 11:00:00 +0900\" X-GM-MSGID 1278455344230334865 X-GM-LABELS (\\Inbox \"\\\\Important\") BODY[HEADER] {{{}}}\r\n{})\r\n\
         * 2 FETCH (UID 6 FLAGS () INTERNALDATE \"05-Nov-2026 12:00:00 +0900\" X-GM-MSGID 1278455344230334866 X-GM-LABELS (&istsQmb4- \"Say \\\"hi\\\"\") BODY[HEADER] {{{}}}\r\n{})\r\n\
         * 3 FETCH (UID 7 FLAGS () INTERNALDATE \"05-Nov-2026 13:00:00 +0900\" X-GM-MSGID 1278455344230334867 X-GM-LABELS (\\Trash) BODY[HEADER] {{{}}}\r\n{})\r\n\
         A0005 OK Success\r\n",
        h1.len(),
        h1,
        h2.len(),
        h2,
        h3.len(),
        h3
    )
    .into_bytes()
}

#[tokio::test]
async fn gmail_の全部は_すべてのメールを_all_の印で開き_ラベルを添え_ごみ箱の通を除く() {
    let (流れ, 書かれた) = 台本::new(gmail_の全部の台本());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 行 = 受信箱.選んで一覧(&読む箱::全部, 50).await.unwrap();

    assert_eq!(行.len(), 2, "ごみ箱のラベルの通は除く: {行:?}");
    assert_eq!(行[0].件名, "labelled", "新しい順");
    assert_eq!(行[0].在りか, ["請求書", "Say \"hi\""]);
    assert_eq!(
        行[0].所,
        通の所::Gmail {
            msgid: 1_278_455_344_230_334_866
        }
    );
    assert_eq!(行[1].在りか, ["INBOX", "Important"]);
    assert!(行[1].既読);

    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(
        送った.contains("EXAMINE \"[Gmail]/&MFkweTBmMG4w4TD8MOs-\""),
        "名前ではなく \\All の印で開く: {送った}"
    );
    assert!(!送った.contains("EXAMINE \"INBOX\""), "{送った}");
    assert!(
        送った.contains("X-GM-MSGID X-GM-LABELS BODY.PEEK[HEADER]"),
        "{送った}"
    );
    assert!(
        !送った.contains("BODY[]"),
        "本文を取りに行っています: {送った}"
    );
}

#[tokio::test]
async fn 受信箱だけ_既定_を選ぶと_今までと同じ命令しか送らない() {
    let (流れ, 書かれた) = 台本::new(見出しの台本());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 行 = 受信箱.選んで一覧(&読む箱::default(), 2).await.unwrap();
    assert_eq!(行.len(), 2);
    assert_eq!(行[0].所, 通の所::受信箱 { uid: 30 });
    assert!(行[0].在りか.is_empty(), "受信箱だけの口は在りかを付けない");
    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(!送った.contains("CAPABILITY"), "{送った}");
    assert!(!送った.contains("LIST"), "{送った}");
    assert!(送った.contains("EXAMINE \"INBOX\""), "{送った}");
}

#[tokio::test]
async fn gmail_で_2_つのラベルを名指しすると_同じ通は_1_回だけ並ぶ() {
    let h = "From: a@example.com\r\nSubject: both\r\n\r\n";
    let h2 = "From: b@example.com\r\nSubject: only-b\r\n\r\n";
    let 台 = format!(
        "* OK ready\r\nA0001 OK LOGIN completed\r\n\
         * CAPABILITY IMAP4rev1 X-GM-EXT-1\r\nA0002 OK done\r\n\
         * LIST (\\HasNoChildren) \"/\" \"Clients\"\r\n\
         * LIST (\\HasNoChildren) \"/\" \"Billing\"\r\n\
         A0003 OK done\r\n\
         * 1 EXISTS\r\n* OK [UIDVALIDITY 3] ok\r\nA0004 OK [READ-ONLY] done\r\n\
         * 1 FETCH (UID 40 FLAGS () INTERNALDATE \"05-Nov-2026 11:00:00 +0900\" X-GM-MSGID 900 X-GM-LABELS (Clients Billing) BODY[HEADER] {{{}}}\r\n{})\r\n\
         A0005 OK done\r\n\
         * 2 EXISTS\r\n* OK [UIDVALIDITY 4] ok\r\nA0006 OK [READ-ONLY] done\r\n\
         * 1 FETCH (UID 8 FLAGS () INTERNALDATE \"05-Nov-2026 11:00:00 +0900\" X-GM-MSGID 900 X-GM-LABELS (Clients Billing) BODY[HEADER] {{{}}}\r\n{})\r\n\
         * 2 FETCH (UID 9 FLAGS () INTERNALDATE \"05-Nov-2026 12:00:00 +0900\" X-GM-MSGID 901 X-GM-LABELS (Billing) BODY[HEADER] {{{}}}\r\n{})\r\n\
         A0007 OK done\r\n",
        h.len(),
        h,
        h.len(),
        h,
        h2.len(),
        h2
    );
    let (流れ, _) = 台本::new(台.into_bytes());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 選び = 読む箱::名指し(vec!["Clients".into(), "Billing".into()]);
    let 行 = 受信箱.選んで一覧(&選び, 50).await.unwrap();
    let 件名: Vec<&str> = 行.iter().map(|h| h.件名.as_str()).collect();
    assert_eq!(件名, ["only-b", "both"], "X-GM-MSGID が同じ通は 1 回");
    assert_eq!(行[1].在りか, ["Clients", "Billing"]);
}

#[tokio::test]
async fn ほかのサーバの全部は_ごみ箱などを除く箱を読み_箱の名と_uidvalidity_で所を持つ() {
    let h = "From: a@example.com\r\nSubject: work\r\n\r\n";
    let 台 = format!(
        "* OK ready\r\nA0001 OK LOGIN completed\r\n\
         * CAPABILITY IMAP4rev1 IDLE\r\nA0002 OK done\r\n\
         * LIST (\\HasNoChildren) \".\" \"INBOX\"\r\n\
         * LIST (\\HasNoChildren) \".\" \"Work\"\r\n\
         * LIST (\\HasNoChildren \\Trash) \".\" \"Trash\"\r\n\
         * LIST (\\HasNoChildren \\Sent) \".\" \"Sent\"\r\n\
         A0003 OK done\r\n\
         * 0 EXISTS\r\n* OK [UIDVALIDITY 1] ok\r\nA0004 OK [READ-ONLY] done\r\n\
         * 1 EXISTS\r\n* OK [UIDVALIDITY 77] ok\r\nA0005 OK [READ-ONLY] done\r\n\
         * 1 FETCH (UID 3 FLAGS () INTERNALDATE \"05-Nov-2026 11:00:00 +0900\" BODY[HEADER] {{{}}}\r\n{})\r\n\
         A0006 OK done\r\n",
        h.len(),
        h
    );
    let (流れ, 書かれた) = 台本::new(台.into_bytes());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 行 = 受信箱.選んで一覧(&読む箱::全部, 50).await.unwrap();
    assert_eq!(行.len(), 1);
    assert_eq!(行[0].在りか, ["Work"]);
    assert_eq!(
        行[0].所,
        通の所::箱 {
            箱: "Work".into(),
            uidvalidity: Some(77),
            uid: 3
        }
    );
    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(
        !送った.contains("EXAMINE \"Trash\"") && !送った.contains("EXAMINE \"Sent\""),
        "{送った}"
    );
    assert!(
        !送った.contains("X-GM"),
        "Gmail でなければ Gmail の欄を聞かない: {送った}"
    );
}

#[tokio::test]
async fn 選んだ箱から本文を取ると_新しい順の件数分だけ本文を取り_在りかを添える() {
    let a = "From: a@example.com\r\nSubject: old\r\n\r\nhon-a\r\n";
    let b = "From: b@example.com\r\nSubject: new\r\n\r\nhon-b\r\n";
    let 台 = format!(
        "* OK ready\r\nA0001 OK LOGIN completed\r\n\
         * CAPABILITY IMAP4rev1 X-GM-EXT-1\r\nA0002 OK done\r\n\
         * LIST (\\All \\HasNoChildren) \"/\" \"[Gmail]/All Mail\"\r\nA0003 OK done\r\n\
         * 3 EXISTS\r\n* OK [UIDVALIDITY 11] ok\r\nA0004 OK [READ-ONLY] done\r\n\
         * 1 FETCH (UID 1 INTERNALDATE \"05-Nov-2026 10:00:00 +0900\" X-GM-MSGID 1 X-GM-LABELS ())\r\n\
         * 2 FETCH (UID 2 INTERNALDATE \"05-Nov-2026 11:00:00 +0900\" X-GM-MSGID 2 X-GM-LABELS (\\Inbox))\r\n\
         * 3 FETCH (UID 3 INTERNALDATE \"05-Nov-2026 12:00:00 +0900\" X-GM-MSGID 3 X-GM-LABELS (Work))\r\n\
         A0005 OK done\r\n\
         * 3 EXISTS\r\nA0006 OK [READ-ONLY] done\r\n\
         * 2 FETCH (UID 2 BODY[] {{{}}}\r\n{})\r\n\
         * 3 FETCH (UID 3 BODY[] {{{}}}\r\n{})\r\n\
         A0007 OK done\r\n",
        a.len(),
        a,
        b.len(),
        b
    );
    let (流れ, 書かれた) = 台本::new(台.into_bytes());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 通 = 受信箱
        .選んで新しい順に取る(&読む箱::全部, 2, 1, None)
        .await
        .unwrap();
    assert_eq!(通.len(), 2);
    assert_eq!(通[0].在りか(), ["Work"]);
    assert_eq!(通[1].在りか(), ["INBOX"]);
    assert_eq!(通[0].received_at(), 1_793_847_600);
    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(送った.contains("UID FETCH 2,3 BODY.PEEK[]"), "{送った}");
}

#[tokio::test]
async fn gmail_の通は_すべてのメールで_x_gm_msgid_を探して開く() {
    let 生 = "From: a@example.com\r\nContent-Type: text/plain\r\n\r\nhonbun\r\n";
    let 台 = format!(
        "* OK ready\r\nA0001 OK LOGIN completed\r\n\
         * LIST (\\All \\HasNoChildren) \"/\" \"[Gmail]/All Mail\"\r\nA0002 OK done\r\n\
         * 9 EXISTS\r\nA0003 OK [READ-ONLY] done\r\n\
         * SEARCH 42\r\nA0004 OK done\r\n\
         * 9 FETCH (UID 42 BODY[] {{{}}}\r\n{})\r\nA0005 OK done\r\n",
        生.len(),
        生
    );
    let (流れ, 書かれた) = 台本::new(台.into_bytes());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 開いた = 受信箱
        .所で開く(&通の所::Gmail {
            msgid: 1_278_455_344_230_334_865,
        })
        .await
        .unwrap();
    assert!(開いた.本文.contains("honbun"));
    let 送った = String::from_utf8_lossy(&書かれた.lock().unwrap()).into_owned();
    assert!(
        送った.contains("UID SEARCH X-GM-MSGID 1278455344230334865"),
        "{送った}"
    );
    assert!(送った.contains("UID FETCH 42 BODY.PEEK[]"), "{送った}");
}

#[tokio::test]
async fn 箱が作り直されていたら_別の通を開かずに言う() {
    let 台 = "* OK ready\r\nA0001 OK LOGIN completed\r\n\
              * 9 EXISTS\r\n* OK [UIDVALIDITY 78] ok\r\nA0002 OK [READ-ONLY] done\r\n";
    let (流れ, 書かれた) = 台本::new(台.as_bytes().to_vec());
    let mut 受信箱 = Mailbox::login(流れ, "watashi@例", "himitsu").await.unwrap();
    let 結果 = 受信箱
        .所で開く(&通の所::箱 {
            箱: "Work".into(),
            uidvalidity: Some(77),
            uid: 3,
        })
        .await;
    assert!(
        matches!(結果, Err(Error::Imap(ref m)) if m.contains("作り直されて")),
        "{結果:?}"
    );
    assert!(!String::from_utf8_lossy(&書かれた.lock().unwrap()).contains("FETCH"));
}
