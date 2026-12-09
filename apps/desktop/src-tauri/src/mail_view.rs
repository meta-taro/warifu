//! **受信箱を画面で読む**（0.1.45・DESIGN §1 の「受信箱」・読むだけ）。
//!
//! - **読むだけ。**受信箱は `EXAMINE` で開き、ヘッダも本文も `BODY.PEEK` で取る（既読にしない）
//! - 一覧は**ヘッダだけ**。札は `warifu-read` の仕分け（AI を呼ばない）
//! - 1 通を開くと**文字だけ**を返す。HTML の外の画像は読み込まず、数だけ
//! - **記録には中身を書かない。**数と、落ちた理由だけ
//! - 送る口は無い（D49）
//! - **送信済みも読むだけで見る**（0.1.66）。送った通は前はエージェントの口からしか見られなかった

use serde::Serialize;
use warifu_vault::{MailAccount, Vault};

use crate::{Answer, Failure};

/// 1 つの受信箱から取る通の数。
const 一覧の数: usize = 50;

/// 画面へ返す 1 通（本文は入らない）。
#[derive(Debug, Serialize)]
pub(crate) struct メールの行 {
    user: String,
    uid: u32,
    差出人: String,
    名: Option<String>,
    件名: String,
    届いた: Option<i64>,
    既読: bool,
    札: &'static str,
    理由: Vec<String>,
    /// **サーバのどこにあるか**（0.1.69・`inbox:30` / `box:7:30:Work` / `gm:…`）。開くときにそのまま返してもらう。
    /// 箱をまたぐと UID がぶつかるので、画面で 1 通を見分けるのもこれで行う。
    所: String,
    /// **どの箱から読んだか**（0.1.69）。Gmail はラベル、ほかはフォルダの名。受信箱だけの口では空。
    在りか: Vec<String>,
    /// **エージェントの判定**（0.1.64・`mail_judge`）。機械の札と理由（上の 2 つ）は消さずに並べる。
    判定: Option<判定の行>,
}

/// 画面へ返す、エージェントの判定（本文を読んだ席が書いた札と理由）。
#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct 判定の行 {
    札: String,
    理由: String,
    誰: String,
    時: u64,
}

/// 一覧の 1 通（`Message-ID`）に、エージェントの判定を結ぶ（純粋）。印の無い通には結ばない。
fn 判定を結ぶ(
    印: Option<&str>,
    判定たち: &[warifu_vault::MailJudgment],
) -> Option<判定の行> {
    let 印 = 印?;
    判定たち.iter().find(|j| j.id == 印).map(|j| 判定の行 {
        札: j.label.clone(),
        理由: j.reason.clone(),
        誰: j.who.clone(),
        時: j.at,
    })
}

/// 一覧の答え。**落ちた受信箱は黙って外さず、理由を返す。**
#[derive(Debug, Serialize)]
pub(crate) struct 受信箱 {
    行たち: Vec<メールの行>,
    落ちた: Vec<String>,
    /// 控えたアドレスが 1 つも無い。
    控え無し: bool,
}

/// 開いた 1 通（文字だけ）。
#[derive(Debug, Serialize)]
pub(crate) struct 開いた {
    本文: String,
    外の画像: usize,
    添付: Vec<String>,
}

fn 失敗(message: String) -> Failure {
    Failure {
        message,
        code: None,
    }
}

async fn 開く(c: &MailAccount) -> Result<warifu_imap::Mailbox<warifu_imap::Stream>, String> {
    // 置けない OS で「もう一度入れてください」と言うと、人が行き止まりになる（0.1.46）
    if !warifu_imap::keychain::使えるか() {
        return Err(warifu_imap::keychain::置けない訳.to_owned());
    }
    let パスワード = warifu_imap::keychain::読む(&c.user)
        .map_err(|_| warifu_imap::keychain::無いとき().to_owned())?;
    let 繋ぎ先 = warifu_imap::Account::new(&c.host, c.port, &c.user, &パスワード)
        .map_err(|e| e.to_string())?;
    drop(パスワード);
    let 流れ = warifu_imap::connect(&繋ぎ先)
        .await
        .map_err(|e| e.to_string())?;
    warifu_imap::Mailbox::open(流れ, &繋ぎ先)
        .await
        .map_err(|e| e.to_string())
}

async fn 一つの一覧(
    c: &MailAccount,
    判定たち: &[warifu_vault::MailJudgment],
) -> Result<Vec<メールの行>, String> {
    let mut 箱 = 開く(c).await?;
    let 見出し = 箱
        .選んで一覧(&読む箱にする(&c.folders), 一覧の数)
        .await
        .map_err(|e| e.to_string())?;
    let _ = 箱.logout().await;
    let 受け手 = warifu_imap::受け手を推す(&c.host);
    Ok(見出し
        .into_iter()
        .map(|h| {
            let 分 = warifu_read::仕分ける(&h.手がかり, 受け手);
            let 判定 = 判定を結ぶ(h.印.as_deref(), 判定たち);
            メールの行 {
                user: c.user.clone(),
                uid: h.uid,
                差出人: h.差出人,
                名: h.名,
                件名: h.件名,
                届いた: h.届いた,
                既読: h.既読,
                札: 分.札.名(),
                理由: 分.理由,
                所: h.所.字にする(),
                在りか: h.在りか,
                判定,
            }
        })
        .collect())
}

/// **控えた全部の受信箱から、新しいほうをヘッダだけ取って仕分ける。**
#[tauri::command]
pub(crate) async fn mail_list() -> Answer<受信箱> {
    let 控え = Vault::default_location()
        .and_then(|v| v.inboxes())
        .map_err(|e| 失敗(format!("メールの控えを読めません: {e}")))?;
    // **エージェントの判定**（0.1.64）。読めなくても一覧は出す（機械の仕分けだけになる）
    let 判定たち = Vault::default_location()
        .and_then(|v| v.mail_judgments())
        .unwrap_or_else(|e| {
            記録!("受信箱の画面: エージェントの判定を読めませんでした（{e}）");
            Vec::new()
        });
    let mut 行たち = Vec::new();
    let mut 落ちた = Vec::new();
    for c in &控え {
        match 一つの一覧(c, &判定たち).await {
            Ok(mut 分) => 行たち.append(&mut 分),
            Err(e) => {
                記録!("受信箱の画面: {} を読めませんでした（{e}）", c.user);
                落ちた.push(format!("{}: {e}", c.user));
            }
        }
    }
    記録!("受信箱の画面: {} 通を仕分けました", 行たち.len());
    Ok(受信箱 {
        行たち,
        落ちた,
        控え無し: 控え.is_empty(),
    })
}

/// **控えの「読む箱」を、IMAP の層の選びにする**（0.1.69）。控え（vault）と IMAP の層は互いを知らない。
pub(crate) fn 読む箱にする(f: &warifu_vault::MailFolders) -> warifu_imap::読む箱 {
    match f {
        warifu_vault::MailFolders::Inbox => warifu_imap::読む箱::受信箱,
        warifu_vault::MailFolders::All => warifu_imap::読む箱::全部,
        warifu_vault::MailFolders::Named(名) => warifu_imap::読む箱::名指し(名.clone()),
    }
}

/// 開く通の所。`place`（一覧の `所`）があればそれ、無ければ受信箱の UID（0.1.68 までの画面）。
fn 開く所(uid: u32, place: Option<&str>) -> Result<warifu_imap::通の所, Failure> {
    match place {
        None => Ok(warifu_imap::通の所::受信箱 { uid }),
        Some(字) => warifu_imap::通の所::字から(字)
            .ok_or_else(|| 失敗("開く通の所を読めません（一覧を取り直してください）".to_owned())),
    }
}

/// **1 通を開く**（文字だけ・既読にしない）。`place` は一覧の `所`（0.1.69・受信箱のほかの箱の通）。
#[tauri::command]
pub(crate) async fn mail_open(user: String, uid: u32, place: Option<String>) -> Answer<開いた> {
    let 所 = 開く所(uid, place.as_deref())?;
    let 控え = Vault::default_location()
        .and_then(|v| v.inboxes())
        .map_err(|e| 失敗(format!("メールの控えを読めません: {e}")))?;
    let c = 控え
        .iter()
        .find(|c| c.user.eq_ignore_ascii_case(&user))
        .ok_or_else(|| 失敗("その受信箱は控えていません".to_owned()))?;
    let mut 箱 = 開く(c).await.map_err(失敗)?;
    let 通 = 箱.所で開く(&所).await.map_err(|e| 失敗(e.to_string()));
    let _ = 箱.logout().await;
    let 通 = 通?;
    Ok(開いた {
        本文: 通.本文,
        外の画像: 通.外の画像,
        添付: 通.添付,
    })
}

/// 画面へ返す送信済みの 1 通（0.1.66・本文は入らない）。
#[derive(Debug, Serialize)]
pub(crate) struct 送った行 {
    user: String,
    uid: u32,
    宛先: Vec<String>,
    件名: String,
    送った: Option<i64>,
    印: Option<String>,
}

/// 送信済みの答え。**読めなかった口は黙って外さず、口と訳を返す**（受信箱と同じ）。
#[derive(Debug, Serialize)]
pub(crate) struct 送信済み {
    行たち: Vec<送った行>,
    落ちた: Vec<String>,
    /// 控えたアドレスが 1 つも無い。
    控え無し: bool,
}

/// 口ごとに汲んだ送信済みを、口をまたいで新しい順に並べる（純粋）。時刻の分からない通は最後。
fn 送信済みをまとめる(
    分たち: Vec<(String, Result<Vec<warifu_imap::送った見出し>, String>)>,
    控え無し: bool,
) -> 送信済み {
    let mut 行たち = Vec::new();
    let mut 落ちた = Vec::new();
    for (user, 分) in 分たち {
        match 分 {
            Ok(見出し) => 行たち.extend(見出し.into_iter().map(|h| 送った行 {
                user: user.clone(),
                uid: h.uid,
                宛先: h.宛先,
                件名: h.件名,
                送った: h.送った,
                印: h.印,
            })),
            Err(e) => 落ちた.push(format!("{user}: {e}")),
        }
    }
    // None は Some より小さいので、逆順に並べると最後へ行く
    行たち.sort_by_key(|r| std::cmp::Reverse(r.送った));
    送信済み {
        行たち,
        落ちた,
        控え無し,
    }
}

/// **控えた全部の口の送信済みを、ヘッダだけ取って並べる**（0.1.66・読むだけ）。
///
/// 汲み方は `warifu-imap` の [`warifu_imap::Mailbox::送信済みの一覧`]（エージェントの `sent_list` と同じ）。
#[tauri::command]
pub(crate) async fn mail_sent_list() -> Answer<送信済み> {
    let 控え = Vault::default_location()
        .and_then(|v| v.inboxes())
        .map_err(|e| 失敗(format!("メールの控えを読めません: {e}")))?;
    let mut 分たち = Vec::new();
    for c in &控え {
        let 分 = async {
            let mut 箱 = 開く(c).await?;
            let 見出し = 箱.送信済みの一覧(一覧の数).await.map_err(|e| e.to_string());
            let _ = 箱.logout().await;
            見出し
        }
        .await;
        if let Err(e) = &分 {
            記録!("送信済みの画面: {} を読めませんでした（{e}）", c.user);
        }
        分たち.push((c.user.clone(), 分));
    }
    let 答え = 送信済みをまとめる(分たち, 控え.is_empty());
    記録!("送信済みの画面: {} 通を並べました", 答え.行たち.len());
    Ok(答え)
}

/// **送信済みの 1 通を開く**（0.1.66・文字だけ・読むだけ）。
#[tauri::command]
pub(crate) async fn mail_sent_open(user: String, uid: u32) -> Answer<開いた> {
    let 控え = Vault::default_location()
        .and_then(|v| v.inboxes())
        .map_err(|e| 失敗(format!("メールの控えを読めません: {e}")))?;
    let c = 控え
        .iter()
        .find(|c| c.user.eq_ignore_ascii_case(&user))
        .ok_or_else(|| 失敗("その口は控えていません".to_owned()))?;
    let mut 箱 = 開く(c).await.map_err(失敗)?;
    let 通 = 箱
        .送信済みを開く(uid)
        .await
        .map_err(|e| 失敗(e.to_string()));
    let _ = 箱.logout().await;
    let 通 = 通?;
    Ok(開いた {
        本文: 通.本文,
        外の画像: 通.外の画像,
        添付: 通.添付,
    })
}

/// 控えたメールの口 1 つ（画面の一覧・秘密は入らない）。
#[derive(Debug, Serialize)]
pub(crate) struct 控えた口 {
    user: String,
    kind: &'static str,
    繋ぎ先: String,
    読む: bool,
    送る: bool,
    秘密がある: bool,
    /// **送れる差出人**（0.1.63）。人が足した別名。口のアドレスは含まない。
    送れる差出人: Vec<String>,
    /// **どの箱を読むか**（0.1.69・`inbox` / `all` / 名前を「・」でつないだもの）。送るだけの口は空。
    読む箱: String,
}

/// 控えた口を、画面に出す形にする。秘密は入っているかだけ。
fn 画面の口(c: warifu_vault::MailAccount) -> 控えた口 {
    控えた口 {
        秘密がある: warifu_imap::keychain::入っているか(c.kind.secret_service(), &c.user),
        // 読めなければ空で出す（送るときは机がもう一度読み、読めなければ送らずに言う）
        送れる差出人: Vault::default_location()
            .and_then(|v| v.mail_senders(&c.user))
            .unwrap_or_default(),
        kind: c.kind.name(),
        繋ぎ先: format!("{}:{}", c.host, c.port),
        読む: c.kind.reads(),
        送る: c.kind.sends(),
        読む箱: if c.kind.reads() {
            c.folders.describe()
        } else {
            String::new()
        },
        user: c.user,
    }
}

/// **控えたメールの口を並べる**（0.1.45）。秘密は入っているかだけ。
#[tauri::command]
pub(crate) fn mail_accounts() -> Answer<Vec<控えた口>> {
    let 控え = Vault::default_location()
        .and_then(|v| v.mail_accounts())
        .map_err(|e| 失敗(format!("メールの控えを読めません: {e}")))?;
    Ok(控え.into_iter().map(画面の口).collect())
}

/// **人が画面で打った秘密を、キーチェーンに置く**（0.1.45）。
///
/// 字は `security` の標準入力だけを通る（引数・記録・返りに載せない）。エージェントの口からは呼べない
/// （画面の command で、机の線には無い）。
#[tauri::command]
pub(crate) fn mail_secret_set(user: String, secret: String) -> Answer<()> {
    let 控え = Vault::default_location()
        .and_then(|v| v.mail_accounts())
        .map_err(|e| 失敗(format!("メールの控えを読めません: {e}")))?;
    let c = 控え
        .iter()
        .find(|c| c.user.eq_ignore_ascii_case(&user))
        .ok_or_else(|| 失敗("その口は控えていません".to_owned()))?;
    秘密を置く(c, secret)
}

/// 秘密をキーチェーンに置く。**字は記録にも返りにも載せない。**
fn 秘密を置く(c: &warifu_vault::MailAccount, secret: String) -> Answer<()> {
    let 名札 = match c.kind {
        warifu_vault::MailKind::Resend => "warifu 送る口（Resend）",
        _ => "warifu メール（IMAP）",
    };
    let 置けた =
        warifu_imap::keychain::字から置く(c.kind.secret_service(), &c.user, 名札, &secret);
    drop(secret);
    置けた.map_err(|e| 失敗(e.to_string()))?;
    記録!(
        "メールの口: {} の秘密をキーチェーンに置きました（字は記録しない）",
        c.kind.name()
    );
    Ok(())
}

/// **人が画面から口を足す**（12-03）。決め方はエージェントの `mail_account_add` と同じ
/// （`warifu_vault::plan_mail_account`）。秘密を打っていれば、続けてキーチェーンに置く。
///
/// 画面の command で、机の線には無い（エージェントからは呼べない）。秘密の字は記録・返りに載せない。
#[tauri::command]
pub(crate) fn mail_account_add(
    kind: String,
    user: String,
    host: Option<String>,
    port: Option<u16>,
    notify: Option<String>,
    mailboxes: Option<Vec<String>>,
    secret: Option<String>,
) -> Answer<控えた口> {
    if !warifu_imap::keychain::使えるか() {
        return Err(失敗(warifu_imap::keychain::置けない訳.to_owned()));
    }
    let 形 =
        warifu_vault::plan_mail_account(&kind, &user, host.as_deref(), port, notify.as_deref())
            .and_then(|形| 形.with_folders(mailboxes.as_deref().unwrap_or_default()))
            .map_err(失敗)?;
    let 控えた = Vault::default_location()
        .and_then(|v| v.add_mail_account(&形))
        .map_err(|e| 失敗(format!("メールの口を控えられません: {e}")))?;
    記録!("メールの口: 画面から {} の口を控えました", 控えた.kind.name());
    if let Some(secret) = secret.filter(|s| !s.trim().is_empty()) {
        秘密を置く(&控えた, secret)?;
    }
    Ok(画面の口(控えた))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 判(印: &str) -> warifu_vault::MailJudgment {
        warifu_vault::MailJudgment {
            id: 印.to_owned(),
            label: "問い合わせ".to_owned(),
            reason: "本文に見積もりの依頼".to_owned(),
            who: "受付".to_owned(),
            at: 7,
        }
    }

    fn 見(uid: u32, 送った: Option<i64>) -> warifu_imap::送った見出し {
        warifu_imap::送った見出し {
            uid,
            宛先: vec![format!("to{uid}@example.com")],
            件名: format!("件名 {uid}"),
            送った,
            印: None,
        }
    }

    /// 送信済みは口をまたいで新しい順に並べ、時刻の分からない通は最後。読めなかった口は名指しで残す（0.1.66）。
    #[test]
    fn 送信済みは新しい順に並べ_読めなかった口を名指しで残す() {
        let 答え = 送信済みをまとめる(
            vec![
                (
                    "a@example.com".to_owned(),
                    Ok(vec![見(1, Some(100)), 見(2, None)]),
                ),
                (
                    "b@example.com".to_owned(),
                    Err("送信済みの箱が見つかりません".to_owned()),
                ),
                ("c@example.com".to_owned(), Ok(vec![見(3, Some(300))])),
            ],
            false,
        );
        let 並び: Vec<(String, u32)> = 答え
            .行たち
            .iter()
            .map(|r| (r.user.clone(), r.uid))
            .collect();
        assert_eq!(
            並び,
            vec![
                ("c@example.com".to_owned(), 3),
                ("a@example.com".to_owned(), 1),
                ("a@example.com".to_owned(), 2),
            ]
        );
        assert_eq!(
            答え.落ちた,
            vec!["b@example.com: 送信済みの箱が見つかりません".to_owned()]
        );
        assert!(!答え.控え無し);
    }

    /// エージェントの判定は Message-ID で結ぶ。印の無い通・判定の無い通には結ばない（0.1.64）。
    #[test]
    fn 判定は印で結び_印の無い通には結ばない() {
        let 全部 = vec![判("<a@example.com>"), 判("<b@example.com>")];
        let 結んだ = 判定を結ぶ(Some("<b@example.com>"), &全部).expect("結ぶ");
        assert_eq!(結んだ.札, "問い合わせ");
        assert_eq!(結んだ.誰, "受付");
        assert_eq!(判定を結ぶ(Some("<c@example.com>"), &全部), None);
        assert_eq!(判定を結ぶ(None, &全部), None);
    }
}
