//! **エージェントが書いたメールを、人が画面で押してから送る**（D132・11-12）。
//!
//! 机が頼みを受けると、ここに積んで画面へ帯を出し、人の答えを最長 `秒` 待つ。
//! **送るのは人が［送る］を押したときだけ**（`answer_mail_send`）。エージェントはこの口を呼べない。
//! 送る道は Gmail と imap の口（受信箱と同じパスワードで SMTP・465）。imap の口の送る先は IMAP のホストから
//! 決める（`MailAccount::smtp_target`・0.1.75）。resend の口からは、まだ送れない。
//! 記録には「送った・宛先の数」だけを書く（宛先・件名・本文は書かない）。

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_desk::メールの返り;
use warifu_vault::MailAccount;

use crate::{Answer, Failure};

/// 画面へ「送ってよいか」の頼みの並びを渡す。
pub const EVENT_MAIL_SEND: &str = "warifu://mail-send";

/// 人の答えを待っている 1 通。**まだ送っていない。**
#[derive(Debug, Clone, serde::Serialize)]
pub struct 頼み {
    /// 答えるときに指す番号。
    pub 番号: u64,
    /// どの口から（口のアドレス・ログインに使う）。
    pub 口: String,
    /// **差出人（From）**（0.1.63）。口のアドレスか、人が足した送れる差出人。人の画面の確かめに出す。
    pub 差出人: String,
    /// 宛先。
    pub 宛先: Vec<String>,
    /// 件名。
    pub 件名: String,
    /// 本文（人が全文を読んで決める）。
    pub 本文: String,
    /// 返信か（元の通がある）。
    pub 返信: bool,
    /// どのエージェントが頼んだか。
    pub 頼んだ人: String,
    /// いつ頼んだか（`MM-DD HH:MM`・0.1.58・`mail_pending` が出す）。
    pub 頼んだ時刻: String,
    /// **添えるファイルの名前と大きさ**（0.1.71）。人が何を付けたかを見てから押す。
    pub 添付: Vec<添付の見せ方>,
    /// 添えるファイルの中身（読んで確かめたもの）。画面には送らない。
    #[serde(skip)]
    添付の中身: Vec<warifu_imap::smtp::添付>,
    #[serde(skip)]
    返信先: Option<String>,
    #[serde(skip)]
    参照: Option<String>,
    /// この通に付ける `Message-ID`（0.1.59・頼む側が決める。古い口なら空で、送るときに決める）。
    #[serde(skip)]
    通の印: Option<String>,
    /// **SMTP で送る先**（ホスト・ポート・0.1.75）。口を決めたときに控えから決める。
    #[serde(skip)]
    送り先: (String, u16),
}

/// 人の画面に出す、添えるファイル 1 つ（0.1.71）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 添付の見せ方 {
    /// ファイル名（パスは含まない）。
    pub 名前: String,
    /// 大きさ（バイト）。
    pub 大きさ: usize,
}

/// **添えるファイルを読んで確かめる**（0.1.71）。ふつうのファイルだけ（リンクは辿らない）・PNG・JPEG・PDF だけ・
/// 合わせて [`warifu_imap::smtp::添付の大きさの上限`] まで。読めない・合わないものがあれば、どれかを言って送らない。
fn 添付を読む(パス: &[String]) -> Result<Vec<warifu_imap::smtp::添付>, String> {
    let mut 読んだ = Vec::new();
    let mut 合計 = 0usize;
    for p in パス {
        let 道 = std::path::Path::new(p.trim());
        let 名前 = 道
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("添付のファイル名が読めません: {p}"))?
            .to_owned();
        let 様子 = std::fs::symlink_metadata(道)
            .map_err(|e| format!("添付を読めません（{名前}）: {e}"))?;
        if !様子.is_file() {
            return Err(format!("添付はふつうのファイルだけです（{名前}）"));
        }
        合計 += usize::try_from(様子.len()).unwrap_or(usize::MAX);
        if 合計 > warifu_imap::smtp::添付の大きさの上限 {
            return Err("添付の大きさの合計が 10 MB を超えています".to_owned());
        }
        let 中身 = std::fs::read(道).map_err(|e| format!("添付を読めません（{名前}）: {e}"))?;
        let 種類 = warifu_imap::smtp::中身の種類(&中身)
            .ok_or_else(|| format!("添付は PNG・JPEG・PDF だけです（{名前}）"))?;
        読んだ.push(warifu_imap::smtp::添付 {
            名前, 種類, 中身
        });
    }
    Ok(読んだ)
}

static 頼みの棚: Mutex<Vec<頼み>> = Mutex::new(Vec::new());
static 次の番号: AtomicU64 = AtomicU64::new(1);
static 結果たち: Mutex<Option<HashMap<u64, メールの返り>>> = Mutex::new(None);
static 答えの知らせ: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();

fn 答えの知らせ口() -> &'static tokio::sync::Notify {
    答えの知らせ.get_or_init(tokio::sync::Notify::new)
}

/// 承認を待っている頼み（画面が読む）。
#[must_use]
pub fn 並べる() -> Vec<頼み> {
    頼みの棚.lock().expect("毒されていない").clone()
}

/// **［送る］を待っているメールを、席へ返す形にする**（0.1.58・`mail_pending`）。本文は載せない
pub(crate) fn 待ちの行(並び: &[頼み]) -> Vec<warifu_desk::メールの待ちの行> {
    並び
        .iter()
        .map(|頼| warifu_desk::メールの待ちの行 {
            番号: 頼.番号,
            口: 頼.口.clone(),
            宛先: 頼.宛先.clone(),
            件名: 頼.件名.clone(),
            返信: 頼.返信,
            頼んだ人: 頼.頼んだ人.clone(),
            頼んだ時刻: 頼.頼んだ時刻.clone(),
        })
        .collect()
}

fn 結果を置く(番号: u64, 結果: メールの返り) {
    結果たち
        .lock()
        .expect("毒されていない")
        .get_or_insert_with(HashMap::new)
        .insert(番号, 結果);
    答えの知らせ口().notify_waiters();
}

fn 結果を取る(番号: u64) -> Option<メールの返り> {
    結果たち
        .lock()
        .expect("毒されていない")
        .as_mut()
        .and_then(|棚| 棚.remove(&番号))
}

async fn 答えを待つ(番号: u64, 秒: u64) -> メールの返り {
    let 終わり = tokio::time::Instant::now() + std::time::Duration::from_secs(秒);
    loop {
        let 起きた = 答えの知らせ口().notified();
        tokio::pin!(起きた);
        起きた.as_mut().enable();
        if let Some(結果) = 結果を取る(番号) {
            return 結果;
        }
        if tokio::time::timeout_at(終わり, 起きた).await.is_err() {
            return 結果を取る(番号).unwrap_or(メールの返り::まだ);
        }
    }
}

fn 送れない(訳: impl Into<String>) -> メールの返り {
    メールの返り::送れない { 訳: 訳.into() }
}

/// **どの口から送るか**を決める（純粋・試験で見る）。SMTP で送れる口（Gmail・imap）だけ。
///
/// 指されていればその口、指されていなければ送れる口が 1 つだけのときそれ。
///
/// # Errors
/// 送れる口が無い・指した口が無い・2 つ以上あって決まらない。人が読む訳。
pub fn 口を決める(控え: &[MailAccount], 指定: &str) -> Result<MailAccount, String> {
    let 送れる: Vec<&MailAccount> = 控え.iter().filter(|c| c.smtp_target().is_some()).collect();
    let 指定 = 指定.trim();
    if !指定.is_empty() {
        return 控え
            .iter()
            .find(|c| c.user.eq_ignore_ascii_case(指定))
            .ok_or_else(|| format!("{指定} の口は控えていません（mail_account_list で並びます）"))
            .and_then(|c| {
                if c.smtp_target().is_some() {
                    Ok(c.clone())
                } else {
                    Err(
                        "resend の口からは、まだ送れません（送れるのは Gmail と imap の口です）"
                            .to_owned(),
                    )
                }
            });
    }
    match 送れる.as_slice() {
        [一つ] => Ok((*一つ).clone()),
        [] => Err("送れる口がありません（送れるのは Gmail と imap の口です）".to_owned()),
        _ => Err(format!(
            "送れる口が 2 つ以上あります。どの口から送るかを書いてください（{}）",
            送れる
                .iter()
                .map(|c| c.user.as_str())
                .collect::<Vec<_>>()
                .join("・")
        )),
    }
}

/// **差出人（From）を決める**（0.1.63）。
///
/// 省けば口のアドレス。書いたなら、口のアドレスか、人が［アドレスとコネクタ］で足した
/// 送れる差出人だけ。**それ以外は送らない** —— Gmail は承認していない別名を黙ってログインの
/// アドレスへ書き換えるので、通しても思った差出人では届かない。
pub fn 差出人を決める(
    口: &MailAccount,
    足した: &[String],
    指定: &str,
) -> Result<String, String> {
    let 指定 = 指定.trim();
    if 指定.is_empty() || 指定.eq_ignore_ascii_case(&口.user) {
        return Ok(口.user.clone());
    }
    if let Some(s) = 足した.iter().find(|s| s.eq_ignore_ascii_case(指定)) {
        return Ok(s.clone());
    }
    let 並び = std::iter::once(口.user.as_str())
        .chain(足した.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("・");
    Err(format!(
        "{指定} からは送れません。この口から送れる差出人は {並び} です。\
         別名を足すのは人で、割符の画面の［メール］→［アドレスとコネクタ］から足します\
         （Gmail 側で送信元として承認済みの別名に限ります）"
    ))
}

/// **机から：送ってよいかを人に聞き、答えを待つ**（`ToDesk::メールを送る`）。
#[allow(clippy::too_many_arguments)]
pub async fn 頼む(
    app: &AppHandle,
    口: &str,
    差出人: &str,
    宛先: Vec<String>,
    件名: String,
    本文: String,
    返信先: Option<String>,
    参照: Option<String>,
    通の印: Option<String>,
    頼んだ人: &str,
    待つ秒: u64,
    問い合わせで許した: bool,
    添付のパス: Vec<String>,
) -> メールの返り {
    let 控え = match warifu_vault::Vault::default_location().and_then(|v| v.mail_accounts()) {
        Ok(c) => c,
        Err(e) => return 送れない(format!("メールの口の控えを読めません: {e}")),
    };
    let 口 = match 口を決める(&控え, 口) {
        Ok(c) => c,
        Err(訳) => return 送れない(訳),
    };
    let 足した =
        match warifu_vault::Vault::default_location().and_then(|v| v.mail_senders(&口.user)) {
            Ok(s) => s,
            Err(e) => return 送れない(format!("送れる差出人の控えを読めません: {e}")),
        };
    let 差出人 = match 差出人を決める(&口, &足した, 差出人) {
        Ok(s) => s,
        Err(訳) => return 送れない(訳),
    };
    let 添付の中身 = match 添付を読む(&添付のパス) {
        Ok(a) => a,
        Err(訳) => return 送れない(訳),
    };
    let Some(送り先) = 口.smtp_target() else {
        return 送れない("この口からは送れません");
    };
    let 番号 = 次の番号.fetch_add(1, Ordering::Relaxed);
    let 頼 = 頼み {
        送り先,
        番号,
        口: 口.user.clone(),
        差出人,
        宛先,
        件名,
        本文,
        返信: 返信先.is_some(),
        頼んだ人: 頼んだ人.to_owned(),
        頼んだ時刻: chrono::Local::now().format("%m-%d %H:%M").to_string(),
        返信先,
        参照,
        通の印,
        添付: 添付の中身
            .iter()
            .map(|a| 添付の見せ方 {
                名前: a.名前.clone(),
                大きさ: a.中身.len(),
            })
            .collect(),
        添付の中身,
    };
    // **人が画面でこの口を「端末の許可で送る」にしていれば、［送る］を待たずに送る**（0.1.53）。
    // 人は、エージェントの道具が許可を求めるときに出す全文を見て許している（リモートでも送れるように）
    // **画面の前に居ないときの承認（0.1.55・`away`）だけでは送らない**（0.1.70）。メールは外へ出て取り消せない。
    // 12-14、その承認が入った機械で、席の道具が「いつも許す」だったため、人が一度も見ないまま取引先へ出た。
    // 離れているときは、上の「人への問い合わせ」で人が許したときだけ送る
    // **人が、道具の「人への問い合わせ」で全文を見て［送る］を選んだ**（0.1.70）。画面の前に居ないときの
    // 承認が入った機械でだけ、画面の［送る］を待たずに送る。問い合わせは道具の許可（「いつも許す」にできる）
    // とは別の仕組みで、人にだけ出てエージェントは答えられない。入っていなければこの印は見ない
    let 決め = 送り方を決める(
        問い合わせで許した,
        crate::away::通すか(),
        端末の許可で送るか(&口.user),
    );
    if 決め == 送り方::問い合わせで許した {
        記録!(
            "メールを送る: 人が道具の問い合わせで許しました（離れていても通す・頼んだのは {頼んだ人}）"
        );
        let 結果 = 送り出す(&頼).await;
        crate::desk::配る(
            &app.state::<crate::Bridge>(),
            crate::desk::聞いた(
                "割符",
                &format!(
                    "メールの送信（離れていても通す・人が Claude Code の問い合わせで許した）: {}",
                    結果の言い方(&結果)
                ),
            ),
        );
        return 結果;
    }
    if 決め == 送り方::端末の許可 {
        記録!(
            "メールを送る: 端末の許可で送ります（人の［送る］を待ちません・頼んだのは {頼んだ人}）"
        );
        let 結果 = 送り出す(&頼).await;
        crate::desk::配る(
            &app.state::<crate::Bridge>(),
            crate::desk::聞いた(
                "割符",
                &format!(
                    "メールの送信（端末の許可・人の［送る］を待たずに）: {}",
                    結果の言い方(&結果)
                ),
            ),
        );
        return 結果;
    }
    頼みの棚.lock().expect("毒されていない").push(頼);
    記録!("メールを送る: 人に聞きます（頼んだのは {頼んだ人}）");
    if let Err(e) = app.emit(EVENT_MAIL_SEND, 並べる()) {
        記録!("メールを送る: 画面へ知らせられませんでした: {e}");
    }
    crate::notify::承認を頼む(app, "エージェントがメールを送ってよいか、聞いています");
    答えを待つ(番号, 待つ秒).await
}

/// **どう送るか**（仕様 S07-12）。人が画面で［送る］を押すのを待つのが既定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 送り方 {
    /// 人が道具の問い合わせで全文を見て［送る］を選び、この機械に「離れていても通す」が入っている
    問い合わせで許した,
    /// 人がこの口を「端末の許可で送る」にしている
    端末の許可,
    /// 画面の［送る］を待つ
    人が押すのを待つ,
}

/// **送り方を決める**（純粋な部分・試験する）。離れていても通すが入っているだけでは送らない（0.1.70）。
pub(crate) fn 送り方を決める(
    問い合わせで許した: bool,
    離れていても通す: bool,
    端末の許可: bool,
) -> 送り方 {
    if 問い合わせで許した && 離れていても通す {
        送り方::問い合わせで許した
    } else if 端末の許可 {
        送り方::端末の許可
    } else {
        送り方::人が押すのを待つ
    }
}

/// **人が答えた**（画面の帯の［送る］／［やめる］）。**ここが送る唯一の所である。**
#[tauri::command]
pub async fn answer_mail_send(app: AppHandle, 番号: u64, 送る: bool) -> Answer<String> {
    let 取った = {
        let mut 棚 = 頼みの棚.lock().expect("毒されていない");
        let 位置 = 棚.iter().position(|頼| 頼.番号 == 番号);
        位置.map(|i| 棚.remove(i))
    };
    let Some(頼) = 取った else {
        return Err(Failure {
            message: "その頼みには、もう答えています".into(),
            code: None,
        });
    };
    let _ = app.emit(EVENT_MAIL_SEND, 並べる());
    let 結果 = if 送る {
        送り出す(&頼).await
    } else {
        記録!("メールを送る: 画面で送らないと決めました");
        メールの返り::断った
    };
    let 言い方 = 結果の言い方(&結果);
    // **エージェントにも知らせる**（待ちきれずに「まだ」を受け取った席が、結果を知れるように）
    crate::desk::配る(
        &app.state::<crate::Bridge>(),
        crate::desk::聞いた("割符", &format!("メールの送信: {言い方}")),
    );
    結果を置く(番号, 結果);
    Ok(言い方)
}

/// **任せる相手の人が、外から［送る］を押す**（0.1.55・`delegate::外からの一言を読む`）。
///
/// 番号を指さなければ、待っている頼みが 1 通のときだけ送る。2 通以上なら番号を並べて返す（送らない）。
/// 返りは人とエージェントが読む 1 行。
pub async fn 外から送る(app: &AppHandle, 番号: Option<u64>) -> String {
    let 待っている: Vec<(u64, String)> = 頼みの棚
        .lock()
        .expect("毒されていない")
        .iter()
        .map(|頼| (頼.番号, 頼.件名.clone()))
        .collect();
    let 選んだ = match 選ぶ(&待っている, 番号) {
        Ok(n) => n,
        Err(文) => return 文,
    };
    match answer_mail_send(app.clone(), 選んだ, true).await {
        Ok(言い方) => {
            format!("任せる相手の人の［送る］で、メール {選んだ} を送りました：{言い方}")
        }
        Err(e) => format!("メール {選んだ} を送れませんでした：{}", e.message),
    }
}

/// 待っている頼み（番号・件名）から、送る 1 通を選ぶ。選べなければ人が読む訳。
fn 選ぶ(待っている: &[(u64, String)], 番号: Option<u64>) -> Result<u64, String> {
    match (番号, 待っている) {
        (_, []) => Err("送るのを待っているメールはありません".to_owned()),
        (Some(n), _) if 待っている.iter().any(|(m, _)| *m == n) => Ok(n),
        (Some(n), _) => Err(format!("メール {n} は待っていません")),
        (None, [(n, _)]) => Ok(*n),
        (None, 多い) => Err(format!(
            "送るのを待っているメールが {} 通あります。番号を付けて打ってください：{}",
            多い.len(),
            多い
                .iter()
                .map(|(n, 件名)| format!("「メールを送る {n}」（{件名}）"))
                .collect::<Vec<_>>()
                .join("、")
        )),
    }
}

fn 結果の言い方(結果: &メールの返り) -> String {
    match 結果 {
        メールの返り::送った { 宛先の数 } => format!("{宛先の数} 人へ送りました"),
        メールの返り::断った => "送りませんでした".to_owned(),
        メールの返り::送れない { 訳 } => format!("送れませんでした：{訳}"),
        メールの返り::まだ => String::new(),
    }
}

/// **その口を、端末の許可で送るか**（人が画面で入れた口だけ）。控えを読めなければ送らない側に倒す。
fn 端末の許可で送るか(口: &str) -> bool {
    match warifu_vault::Vault::default_location().and_then(|v| v.mail_terminal_sends()) {
        Ok(並び) => 並び.iter().any(|a| a == 口),
        Err(e) => {
            記録!("端末の許可で送る口を読めませんでした（画面の［送る］を待ちます）: {e}");
            false
        }
    }
}

/// 画面が読む、端末の許可で送る口（アドレス）。
#[tauri::command]
pub fn mail_terminal_sends() -> Vec<String> {
    warifu_vault::Vault::default_location()
        .and_then(|v| v.mail_terminal_sends())
        .unwrap_or_default()
}

/// **人が画面で、その口を端末の許可で送るかを決めた。**エージェントのカーソルは押せない（画面の印）。
#[tauri::command]
pub fn set_mail_terminal_send(address: String, on: bool) -> Answer<()> {
    warifu_vault::Vault::default_location()
        .and_then(|v| v.save_mail_terminal_send(&address, on))
        .map_err(|e| Failure {
            message: format!("書けませんでした: {e}"),
            code: None,
        })?;
    記録!(
        "メールを送る: 口を「端末の許可で送る」に{}しました",
        if on { "" } else { "しないように" }
    );
    Ok(())
}

/// **人が画面で、その口の送れる差出人（別名）を足すか外す**（0.1.63）。
///
/// 足すのは人だけ（エージェントの口・机の線には無い。画面のボタンはエージェントのカーソルで押せない）。
/// 返りは、変わったか（同じものを足した・無いものを外したなら `false`）。
#[tauri::command]
pub fn set_mail_sender(address: String, sender: String, on: bool) -> Answer<bool> {
    let 変わった = warifu_vault::Vault::default_location()
        .and_then(|v| {
            if on {
                v.add_mail_sender(&address, &sender)
            } else {
                v.remove_mail_sender(&address, &sender)
            }
        })
        .map_err(|e| Failure {
            message: format!("書けませんでした: {e}"),
            code: None,
        })?;
    記録!(
        "メールを送る: 送れる差出人を{}（変わった: {変わった}）",
        if on {
            "足しました"
        } else {
            "外しました"
        }
    );
    Ok(変わった)
}

/// 画面が帯を出すための並び（立ち上げ直したときに取りに来る）。
#[tauri::command]
pub fn pending_mail_sends() -> Vec<頼み> {
    並べる()
}

/// **SMTP で送る。**資格は受信箱と同じアプリパスワード（キーチェーン）。
async fn 送り出す(頼: &頼み) -> メールの返り {
    let パスワード = match warifu_imap::keychain::読む(&頼.口) {
        Ok(p) => p,
        Err(_) => return 送れない(warifu_imap::keychain::無いとき()),
    };
    let (ホスト, ポート) = &頼.送り先;
    let 繋ぎ先 = match warifu_imap::Account::new(ホスト, *ポート, &頼.口, &パスワード)
    {
        Ok(a) => a,
        Err(e) => return 送れない(e.to_string()),
    };
    let 通 = warifu_imap::smtp::送る通 {
        差出人: 頼.差出人.clone(),
        宛先: 頼.宛先.clone(),
        件名: 頼.件名.clone(),
        本文: 頼.本文.clone(),
        返信先: 頼.返信先.clone(),
        参照: 頼.参照.clone(),
        添付: 頼.添付の中身.clone(),
    };
    let 日時 = chrono::Local::now().to_rfc2822();
    let id = 頼.通の印.clone().unwrap_or_else(|| {
        format!(
            "<{}.{}@warifu.local>",
            chrono::Utc::now().timestamp_micros(),
            頼.番号
        )
    });
    // **送りに上限を付ける**（0.1.72）。無いと、サーバが返事をしないまま机が待ち続け、
    // 記録に「送れた／送れなかった」の行が残らなかった（4.7 MB の添付で踏んだ）
    let 大きさ: u64 = 頼.添付の中身.iter().map(|a| a.中身.len() as u64).sum();
    let 上限 = warifu_desk::メールを送り終える秒(大きさ);
    let 送り = async {
        let 流れ = warifu_imap::connect(&繋ぎ先).await?;
        warifu_imap::smtp::送る(流れ, &頼.口, &パスワード, &通, &日時, &id).await
    };
    let Ok(送れたか) = tokio::time::timeout(std::time::Duration::from_secs(上限), 送り).await
    else {
        記録!(
            "メールを送る: {上限} 秒で終わりませんでした（宛先 {} 件・送れたかは分かりません）",
            頼.宛先.len()
        );
        return 送れない(format!(
            "{上限} 秒で送り終わりませんでした。送れたかは分かりません。送り直す前に、送信済みにこの通が在るかを確かめてください"
        ));
    };
    match 送れたか {
        Ok(()) => {
            記録!("メールを送る: 送りました（宛先 {} 件）", 頼.宛先.len());
            メールの返り::送った {
                宛先の数: 頼.宛先.len(),
            }
        }
        Err(e) => {
            記録!("メールを送る: 送れませんでした（{e}）");
            送れない(e.to_string())
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn メールを送り出すのは決まった_3_か所だけで_smtp_を呼ぶのは_送り出す_だけ() {
        // 仕様 S07-12。送る所が増えると、人が押さない道ができる。足すときは、この試験と仕様を直す
        let 元 = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/mail_send.rs"))
            .expect("読める");
        let 本体 = &元[..元.find("#[cfg(test)]").expect("試験の印")];
        let 呼ぶ所: Vec<String> = 本体
            .match_indices("送り出す(&頼)")
            .map(|(位置, _)| {
                let 前 = &本体[..位置];
                let 頭 = 前.rfind("fn ").expect("関数の中");
                前[頭 + 3..].split('(').next().unwrap_or("").trim().to_owned()
            })
            .collect();
        assert_eq!(呼ぶ所, vec!["頼む", "頼む", "answer_mail_send"], "送り出す を呼ぶ所が変わった");
        // 頼む の 2 か所は、送り方を決める が決めた分岐の中だけ
        assert_eq!(本体.matches("決め == 送り方::").count(), 2);
        // SMTP で送るのは、この画面の本体では 送り出す の中の 1 か所だけ
        let 道 = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut smtp = 0;
        for 入 in std::fs::read_dir(道).expect("読める").flatten() {
            let 字 = std::fs::read_to_string(入.path()).unwrap_or_default();
            let 本体 = 字.split("#[cfg(test)]").next().unwrap_or("");
            smtp += 本体.matches("smtp::送る(").count();
        }
        assert_eq!(smtp, 1, "SMTP で送る所が 1 か所ではない");
    }

    #[test]
    fn 人が押すか_問い合わせで選ぶか_端末の許可の口でなければ_送らずに待つ() {
        // 仕様 S07-12。離れていても通すが入っているだけ・問い合わせで選んだだけでは送らない
        assert_eq!(送り方を決める(false, false, false), 送り方::人が押すのを待つ);
        assert_eq!(送り方を決める(false, true, false), 送り方::人が押すのを待つ);
        assert_eq!(送り方を決める(true, false, false), 送り方::人が押すのを待つ);
        assert_eq!(送り方を決める(true, true, false), 送り方::問い合わせで許した);
        assert_eq!(送り方を決める(false, false, true), 送り方::端末の許可);
        assert_eq!(送り方を決める(true, true, true), 送り方::問い合わせで許した);
    }

    #[test]
    fn 外から送る1通は_1通なら番号なしで_多ければ番号が要る() {
        let 一通 = vec![(3, "Re: 削除".to_owned())];
        assert_eq!(super::選ぶ(&一通, None), Ok(3));
        assert_eq!(super::選ぶ(&一通, Some(3)), Ok(3));
        assert!(super::選ぶ(&一通, Some(4)).is_err());
        assert!(super::選ぶ(&[], None).is_err());
        let 二通 = vec![(3, "a".to_owned()), (5, "b".to_owned())];
        let 訳 = super::選ぶ(&二通, None).unwrap_err();
        assert!(訳.contains("メールを送る 5"), "{訳}");
        assert_eq!(super::選ぶ(&二通, Some(5)), Ok(5));
    }

    use super::*;
    use warifu_vault::MailKind;

    fn 口(user: &str, kind: MailKind) -> MailAccount {
        MailAccount {
            host: "imap.example.com".to_owned(),
            port: 993,
            user: user.to_owned(),
            kind,
            notify: warifu_vault::MailNotify::default(),
            folders: warifu_vault::MailFolders::default(),
        }
    }

    #[test]
    fn 送る口は_指したものか_送れる口が_1_つならそれ() {
        let 控え = vec![
            口("a@example.com", MailKind::Gmail),
            口("b@example.com", MailKind::Resend),
        ];
        assert_eq!(口を決める(&控え, "").unwrap().user, "a@example.com");
        assert_eq!(
            口を決める(&控え, "A@example.com").unwrap().user,
            "a@example.com"
        );
        assert!(
            口を決める(&控え, "b@example.com")
                .unwrap_err()
                .contains("resend の口からは")
        );
        assert!(
            口を決める(&控え, "c@example.com")
                .unwrap_err()
                .contains("控えていません")
        );
        let 二つ = vec![
            口("a@example.com", MailKind::Gmail),
            口("c@example.com", MailKind::Imap),
        ];
        assert_eq!(
            口を決める(&二つ, "c@example.com").unwrap().user,
            "c@example.com",
            "imap の口からも送れる（0.1.75）"
        );
        assert!(口を決める(&二つ, "").unwrap_err().contains("2 つ以上"));
        assert!(
            口を決める(&[], "")
                .unwrap_err()
                .contains("送れる口がありません")
        );
    }

    /// **差出人は、口のアドレスか、人が足した送れる差出人だけ**（0.1.63）。
    #[test]
    fn 差出人は_口か_人が足した別名だけ_無いものは一覧を添えて断る() {
        let 口 = 口("me@example.com", MailKind::Gmail);
        let 足した = vec!["desk@example.com".to_owned()];
        assert_eq!(
            差出人を決める(&口, &足した, ""),
            Ok("me@example.com".to_owned())
        );
        assert_eq!(
            差出人を決める(&口, &足した, "ME@example.com"),
            Ok("me@example.com".to_owned())
        );
        assert_eq!(
            差出人を決める(&口, &足した, " Desk@Example.com "),
            Ok("desk@example.com".to_owned()),
            "足したときの書き方で送る"
        );
        let 訳 = 差出人を決める(&口, &足した, "boss@example.com").unwrap_err();
        assert!(訳.contains("boss@example.com"), "{訳}");
        assert!(
            訳.contains("me@example.com・desk@example.com"),
            "送れる差出人を並べる: {訳}"
        );
        let 訳 = 差出人を決める(&口, &[], "boss@example.com").unwrap_err();
        assert!(訳.contains("アドレスとコネクタ"), "足し方を言う: {訳}");
    }

    #[tokio::test]
    async fn 人が答えなければ_まだを返し_答えたらその場で返る() {
        assert_eq!(答えを待つ(9_001, 0).await, メールの返り::まだ);
        let 待つ = tokio::spawn(答えを待つ(9_002, 5));
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        結果を置く(9_002, メールの返り::断った);
        assert_eq!(待つ.await.unwrap(), メールの返り::断った);
    }
}
