//! **パスワード帳を、人が画面で扱う**（0.1.69）。しまう・直す・消す・写す・記録を見る・
//! 「このエージェントには毎回聞かずに渡す」を入れる。
//!
//! 帳そのもの（置き方と順）は `warifu-logins`。ここは画面から呼べる形に直すだけ。
//! パスワードは画面の［写す］にだけ返し、記録（warifu.log）・会話・エージェントの一覧に出さない。

use tauri::{AppHandle, Emitter as _};
use warifu_logins::{OSの置き場, 帳, 書くもの, 置き場};
use warifu_vault::{LoginAgentMark, LoginLog, LoginMark, Vault};

use crate::{Answer, Failure};

/// 画面へ「パスワード帳が変わった」を知らせる（一覧を読み直す）。
pub const EVENT_CHANGED: &str = "warifu://logins";

/// この機械の置き場（OS の秘密の置き場）。
pub(crate) fn 置き場() -> &'static dyn 置き場 {
    static 場: OSの置き場 = OSの置き場;
    &場
}

pub(crate) fn 控え() -> Result<Vault, Failure> {
    Vault::default_location().map_err(Failure::from)
}

pub(crate) fn 今() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub(crate) fn 時刻(秒: u64) -> String {
    i64::try_from(秒)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

/// この PC の人の名（名乗り。無ければ「この PC の人」）。
pub(crate) fn 人の名() -> String {
    crate::自分の名乗り()
        .ok()
        .map(|(名, _)| 名.trim().to_owned())
        .filter(|名| !名.is_empty())
        .unwrap_or_else(|| "この PC の人".to_owned())
}

/// 画面へ「変わった」を知らせる。
pub(crate) fn 変わった(app: &AppHandle) {
    let _ = app.emit(EVENT_CHANGED, ());
}

/// **使った記録に 1 行**（ここが記録の唯一の入口）。値も名前も書かない（id は乱数）。
pub(crate) fn 記録する(id: &str, 何: &str, 誰: &str, 押した: &str) {
    let Ok(v) = Vault::default_location() else {
        return;
    };
    if let Err(e) = v.append_login_log(&LoginLog {
        id: id.to_owned(),
        what: 何.to_owned(),
        who: 誰.to_owned(),
        pressed: 押した.to_owned(),
        at: 今(),
    }) {
        記録!("パスワード帳: 記録を書けませんでした: {e}");
    }
}

/// 画面に出す 1 件。**パスワードは持たない。**
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct 帳の行 {
    id: String,
    title: String,
    username: String,
    url: String,
    /// このエージェント宛てに渡されたもの（受け取ったときに付く）。
    宛て: Vec<String>,
    /// 毎回聞かずに渡すエージェント。
    聞かない: Vec<String>,
}

/// 帳の行に、エージェントの印を添える。
pub(crate) fn 行にする(
    並び: Vec<warifu_logins::ログイン>,
    印: &[LoginAgentMark],
) -> Vec<帳の行> {
    並び
        .into_iter()
        .map(|l| {
            let 引く = |種: LoginMark| -> Vec<String> {
                印.iter()
                    .filter(|m| m.id == l.id && m.mark == 種)
                    .map(|m| m.agent.clone())
                    .collect()
            };
            帳の行 {
                宛て: 引く(LoginMark::For),
                聞かない: 引く(LoginMark::NoAsk),
                id: l.id,
                title: l.title,
                username: l.username,
                url: l.url,
            }
        })
        .collect()
}

/// **パスワード帳**（名前の順）。パスワードは返さない。
#[tauri::command]
pub fn login_list() -> Answer<Vec<帳の行>> {
    let mut 並び = 帳::new(置き場()).並べる()?;
    並び.sort_by_key(|a| a.title.to_lowercase());
    let 印 = 控え()?.login_agent_marks().unwrap_or_default();
    Ok(行にする(並び, &印))
}

/// **しまう**（人だけ）。
#[tauri::command]
pub fn login_add(
    app: AppHandle,
    title: String,
    username: String,
    password: String,
    url: String,
) -> Answer<()> {
    let l = 帳::new(置き場()).しまう(&書くもの {
        title,
        username,
        password,
        url,
        note: String::new(),
    })?;
    記録する(&l.id, "しまった", &人の名(), "");
    記録!("パスワード帳: 1 件しまいました");
    変わった(&app);
    Ok(())
}

/// **直す**（人だけ）。パスワードが空なら今のまま。
#[tauri::command]
pub fn login_edit(
    app: AppHandle,
    id: String,
    title: String,
    username: String,
    password: String,
    url: String,
) -> Answer<()> {
    let b = 帳::new(置き場());
    let 前 = b.引く(&id)?;
    b.直す(
        &id,
        &書くもの {
            title,
            username,
            password,
            url,
            note: 前.note,
        },
    )?;
    記録する(&id, "直した", &人の名(), "");
    変わった(&app);
    Ok(())
}

/// **消す**（人だけ）。印と記録も消す。
#[tauri::command]
pub fn login_remove(app: AppHandle, id: String) -> Answer<()> {
    帳::new(置き場()).消す(&id)?;
    if let Err(e) = 控え()?.forget_login(&id) {
        記録!("パスワード帳: 印と記録を消せませんでした: {e}");
    }
    crate::login_use::閉じる(&app, &id);
    記録!("パスワード帳: 1 件消しました");
    変わった(&app);
    Ok(())
}

/// **［写す］のパスワード**（人だけ）。写したことを記録に残す。
#[tauri::command]
pub fn login_password(id: String) -> Answer<String> {
    let 字 = 帳::new(置き場()).パスワード(&id)?;
    記録する(&id, "写した", &人の名(), "");
    Ok(字)
}

/// 記録の 1 行（画面に出す形）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 記録の行 {
    何: String,
    誰: String,
    押した: String,
    いつ: String,
}

/// **そのログインの記録**（新しい順）。
#[tauri::command]
pub fn login_log(id: String) -> Answer<Vec<記録の行>> {
    let mut 行: Vec<記録の行> = 控え()?
        .login_log()?
        .into_iter()
        .filter(|l| l.id == id)
        .map(|l| 記録の行 {
            何: l.what,
            誰: l.who,
            押した: l.pressed,
            いつ: 時刻(l.at),
        })
        .collect();
    行.reverse();
    Ok(行)
}

/// **この PC のエージェント**（「毎回聞かずに渡す」を選ぶ候補）。
#[tauri::command]
pub fn login_agents() -> Vec<String> {
    crate::desk::席の名札たち()
}

/// **「このエージェントには毎回聞かずに渡す」を入れる・外す**（人だけ）。
#[tauri::command]
pub fn login_no_ask(app: AppHandle, id: String, agent: String, on: bool) -> Answer<()> {
    帳::new(置き場()).引く(&id)?;
    控え()?.set_login_agent_mark(
        &LoginAgentMark {
            id: id.clone(),
            agent: agent.clone(),
            mark: LoginMark::NoAsk,
        },
        on,
    )?;
    記録する(
        &id,
        if on {
            "聞かずに渡すにした"
        } else {
            "聞かずに渡すをやめた"
        },
        &agent,
        &人の名(),
    );
    変わった(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 行には_パスワードが無く_印はエージェントごとに分かれる() {
        let l = warifu_logins::ログイン {
            id: "a".into(),
            title: "見本ショップ".into(),
            username: "user@example.com".into(),
            url: String::new(),
            note: String::new(),
        };
        let 印 = vec![
            LoginAgentMark {
                id: "a".into(),
                agent: "見本エージェント".into(),
                mark: LoginMark::For,
            },
            LoginAgentMark {
                id: "a".into(),
                agent: "別のエージェント".into(),
                mark: LoginMark::NoAsk,
            },
            LoginAgentMark {
                id: "b".into(),
                agent: "見本エージェント".into(),
                mark: LoginMark::NoAsk,
            },
        ];
        let 行 = 行にする(vec![l], &印);
        assert_eq!(行[0].宛て, vec!["見本エージェント".to_owned()]);
        assert_eq!(行[0].聞かない, vec!["別のエージェント".to_owned()]);
        let 字 = serde_json::to_string(&行).expect("字");
        assert!(!字.contains("password"));
    }
}
