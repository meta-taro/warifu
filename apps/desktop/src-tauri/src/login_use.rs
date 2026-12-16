//! **エージェントがパスワード帳のログインを使う**（0.1.69・`login_list` / `login_use`）。
//!
//! - 一覧は名前・ID・URL だけ。**パスワードは出さない**
//! - 使うたびに、この PC の人の画面に「○○（エージェント）が『…』を使いたいと言っています」の窓を出し、
//!   人が［渡す］を押したときだけ、頼んだエージェントの口にその 1 回だけ返す
//! - 人がそのログインとエージェントの組に「毎回聞かずに渡す」を入れていれば、押さずに返す
//! - どれも記録に残す（誰が・いつ・誰が押したか）。値も名前も記録に書かない（id は乱数）

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter as _};
use warifu_desk::{ログインの行, ログインの返り};
use warifu_logins::帳;
use warifu_vault::LoginMark;

use crate::login_book::{置き場, 記録する};
use crate::{Answer, Failure};

/// 画面へ「使いたいと言っています」の並びを渡す。
pub const EVENT_ASK: &str = "warifu://login-use-ask";

/// 人の答えを待っている 1 件。**パスワードは持たない。**
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct 頼み {
    /// 答えるときに指す番号。
    pub 番号: u64,
    /// 頼んだエージェント（名札）。
    pub エージェント: String,
    /// ログインの id。
    pub id: String,
    /// 名前。
    pub title: String,
    /// ID。
    pub username: String,
    /// なぜ要るか（エージェントが書いた）。
    pub 訳: String,
    /// いつ頼んだか（`MM-DD HH:MM`）。
    pub 頼んだ時刻: String,
}

/// **頼みと答えの帳**。答えは頼んだエージェントだけが、1 回だけ取れる。
#[derive(Default)]
pub(crate) struct 帳面 {
    棚: Vec<頼み>,
    答え: BTreeMap<u64, (String, ログインの返り)>,
}

impl 帳面 {
    const fn new() -> Self {
        Self {
            棚: Vec::new(),
            答え: BTreeMap::new(),
        }
    }
    fn 積む(&mut self, 頼: 頼み) {
        self.棚.push(頼);
    }
    fn 引く(&self, 番号: u64) -> Option<頼み> {
        self.棚.iter().find(|頼| 頼.番号 == 番号).cloned()
    }
    /// 人が答えた。棚から下ろし、頼んだエージェントへの答えを置く。
    fn 答える(&mut self, 番号: u64, 答え: ログインの返り) -> Option<頼み> {
        let i = self.棚.iter().position(|頼| 頼.番号 == 番号)?;
        let 頼 = self.棚.remove(i);
        self.答え.insert(番号, (頼.エージェント.clone(), 答え));
        Some(頼)
    }
    /// 頼んだエージェントが答えを取る。**取ったら消える。**ほかのエージェントには渡さない。
    fn 取る(&mut self, 番号: u64, 名札: &str) -> Option<ログインの返り> {
        if self.答え.get(&番号).is_some_and(|(席, _)| 席 == 名札) {
            return self.答え.remove(&番号).map(|(_, 答え)| 答え);
        }
        None
    }
    /// そのエージェントの頼みか（まだ答えていない・答えたがまだ取っていない）。
    fn そのエージェントのものか(&self, 番号: u64, 名札: &str) -> bool {
        self.棚
            .iter()
            .any(|頼| 頼.番号 == 番号 && 頼.エージェント == 名札)
            || self.答え.get(&番号).is_some_and(|(席, _)| 席 == 名札)
    }
    /// 消したログインへの頼みを、見当たらないで閉じる。
    fn 閉じる(&mut self, id: &str) {
        let 番号たち: Vec<u64> = self
            .棚
            .iter()
            .filter(|頼| 頼.id == id)
            .map(|頼| 頼.番号)
            .collect();
        for 番号 in 番号たち {
            self.答える(番号, ログインの返り::見当たらない);
        }
    }
}

static 帳面の箱: Mutex<帳面> = Mutex::new(帳面::new());
static 次の番号: AtomicU64 = AtomicU64::new(1);
static 答えの知らせ: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();

fn 開く() -> std::sync::MutexGuard<'static, 帳面> {
    帳面の箱.lock().expect("毒されていない")
}

fn 知らせ口() -> &'static tokio::sync::Notify {
    答えの知らせ.get_or_init(tokio::sync::Notify::new)
}

fn 名札を整える(名札: Option<&str>) -> Option<String> {
    名札
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// **エージェントに見せる一覧**（名前の順）。パスワードは持たない。
pub fn 一覧(名札: Option<&str>) -> Result<Vec<ログインの行>, String> {
    let mut 並び = 帳::new(置き場()).並べる().map_err(|e| e.to_string())?;
    並び.sort_by_key(|a| a.title.to_lowercase());
    let 印 = crate::login_book::控え()
        .ok()
        .and_then(|v| v.login_agent_marks().ok())
        .unwrap_or_default();
    let 名札 = 名札を整える(名札).unwrap_or_default();
    Ok(並び
        .into_iter()
        .map(|l| {
            let 印あり = |種: LoginMark| {
                !名札.is_empty()
                    && 印
                        .iter()
                        .any(|m| m.id == l.id && m.agent == 名札 && m.mark == 種)
            };
            ログインの行 {
                あなた宛て: 印あり(LoginMark::For),
                聞かずに渡す: 印あり(LoginMark::NoAsk),
                id: l.id,
                名前: l.title,
                ユーザー: l.username,
                url: l.url,
            }
        })
        .collect())
}

/// **人がそのログインとエージェントの組に「毎回聞かずに渡す」を入れたか。**ほかのエージェント・ほかのログイン・
/// 「宛て」の印では通さない。
fn 聞かずに渡すか(印: &[warifu_vault::LoginAgentMark], id: &str, 名札: &str) -> bool {
    印.iter()
        .any(|m| m.id == id && m.agent == 名札 && m.mark == LoginMark::NoAsk)
}

fn この_pc_の印() -> Vec<warifu_vault::LoginAgentMark> {
    crate::login_book::控え()
        .ok()
        .and_then(|v| v.login_agent_marks().ok())
        .unwrap_or_default()
}

/// **帳（OS のキーチェーン）を読む間、働き手を手放す**（0.1.74）。
///
/// キーチェーンの読みは同期で、OS が「許可しますか」の窓を出すと、人が押すまで返らない。
/// 机の線の中でそのまま待つと、その働き手が抱えていたほかの仕事（席の受け付け・ほかの頼み）まで止まり、
/// 試験の机で、どの頼みも「この機械が返事をしません」になった（12-16・建て直した debug の机）。
/// 働き手が複数ある実行環境では `block_in_place` で包み、ほかの仕事を別の働き手へ移す。
pub(crate) fn 帳の待ちを外へ<T>(読む: impl FnOnce() -> T) -> T {
    match tokio::runtime::Handle::try_current() {
        Ok(h) if h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
            tokio::task::block_in_place(読む)
        }
        _ => 読む(),
    }
}

fn 渡す答え(id: &str, 押した人: &str) -> ログインの返り {
    let b = 帳::new(置き場());
    match (b.引く(id), b.パスワード(id)) {
        (Ok(l), Ok(パスワード)) => ログインの返り::渡した {
            名前: l.title,
            ユーザー: l.username,
            url: l.url,
            パスワード,
            押した人: 押した人.to_owned(),
        },
        _ => ログインの返り::見当たらない,
    }
}

/// **エージェントがログインを使いたい**。`番号` があれば、その頼みの答えを待つだけ。
pub async fn 頼む(
    app: &AppHandle,
    名札: Option<&str>,
    指す: &str,
    訳: &str,
    秒: u64,
    番号: Option<u64>,
) -> ログインの返り {
    let Some(名札) = 名札を整える(名札) else {
        return ログインの返り::渡せない {
            訳: "名乗っていないエージェントには渡せません（先に profile_set で名乗ってください）"
                .into(),
        };
    };
    if let Some(番号) = 番号 {
        if !開く().そのエージェントのものか(番号, &名札) {
            return ログインの返り::渡せない {
                訳: format!(
                    "番号 {番号} の頼みは、このエージェントには見当たりません（渡し終えたか、番号が違います）"
                ),
            };
        }
        return 答えを待つ(番号, &名札, 秒).await;
    }
    let l = match 帳の待ちを外へ(|| 帳::new(置き場()).名か_idで引く(指す)) {
        Ok(l) => l,
        Err(warifu_logins::帳の訳::見当たらない) => {
            return ログインの返り::見当たらない;
        }
        Err(e) => return ログインの返り::渡せない { 訳: e.to_string() },
    };
    if 聞かずに渡すか(&この_pc_の印(), &l.id, &名札) {
        記録する(&l.id, "聞かずに渡した", &名札, "");
        記録!("パスワード帳: {名札} へ聞かずに渡しました");
        crate::login_book::変わった(app);
        return 帳の待ちを外へ(|| 渡す答え(&l.id, ""));
    }
    let 番号 = 次の番号.fetch_add(1, Ordering::Relaxed);
    開く().積む(頼み {
        番号,
        エージェント: 名札.clone(),
        id: l.id,
        title: l.title,
        username: l.username,
        訳: 訳.trim().to_owned(),
        頼んだ時刻: chrono::Local::now().format("%m-%d %H:%M").to_string(),
    });
    let _ = app.emit(EVENT_ASK, 並べる());
    crate::notify::承認を頼む(app, "エージェントがパスワードを使いたいと言っています");
    記録!("パスワード帳: {名札} が使いたいと言っています（番号 {番号}）");
    答えを待つ(番号, &名札, 秒).await
}

async fn 答えを待つ(番号: u64, 名札: &str, 秒: u64) -> ログインの返り {
    let 終わり = tokio::time::Instant::now() + std::time::Duration::from_secs(秒);
    loop {
        let 起きた = 知らせ口().notified();
        tokio::pin!(起きた);
        起きた.as_mut().enable();
        if let Some(答え) = 開く().取る(番号, 名札) {
            return 答え;
        }
        if tokio::time::timeout_at(終わり, 起きた).await.is_err() {
            return 開く()
                .取る(番号, 名札)
                .unwrap_or(ログインの返り::まだ { 番号 });
        }
    }
}

/// 人の答えを待っている頼み（画面が読む）。
#[must_use]
pub fn 並べる() -> Vec<頼み> {
    開く().棚.clone()
}

/// **消したログインへの頼みを閉じる。**
pub(crate) fn 閉じる(app: &AppHandle, id: &str) {
    開く().閉じる(id);
    知らせ口().notify_waiters();
    let _ = app.emit(EVENT_ASK, 並べる());
}

/// 画面が窓を出すための並び（立ち上げ直したときに取りに来る）。
#[tauri::command]
pub fn login_use_asks() -> Vec<頼み> {
    並べる()
}

/// **人が答えた**（窓の［渡す］／［渡さない］）。**ここがエージェントへパスワードを渡す唯一の所である。**
#[tauri::command]
pub fn login_use_answer(app: AppHandle, 番号: u64, 渡す: bool) -> Answer<()> {
    let Some(頼) = 開く().引く(番号) else {
        return Err(Failure::from("その頼みには、もう答えています"));
    };
    let 押した人 = crate::login_book::人の名();
    let 答え = if 渡す {
        渡す答え(&頼.id, &押した人)
    } else {
        ログインの返り::断った
    };
    let 何 = match &答え {
        ログインの返り::渡した { .. } => "渡した",
        ログインの返り::断った => "断った",
        _ => "見当たらなかった",
    };
    記録する(&頼.id, 何, &頼.エージェント, &押した人);
    記録!("パスワード帳: 番号 {番号} を{何}（押したのは {押した人}）");
    開く().答える(番号, 答え);
    知らせ口().notify_waiters();
    let _ = app.emit(EVENT_ASK, 並べる());
    crate::login_book::変わった(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **帳を読んで待つ間も、ほかの仕事が進む**（0.1.74）。働き手 1 本で、読む側が別の仕事の合図を待つ。
    /// 包まないと、合図を出す仕事が同じ働き手の上で回れず、ここで止まる
    #[test]
    fn 帳を読んで待つ間も_同じ働き手のほかの仕事が進む() {
        let (済んだ_tx, 済んだ_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async {
                let (合図_tx, 合図_rx) = std::sync::mpsc::channel::<()>();
                let 読む = tokio::spawn(async move {
                    帳の待ちを外へ(|| 合図_rx.recv_timeout(std::time::Duration::from_secs(10)).is_ok())
                });
                tokio::task::yield_now().await;
                let 出す = tokio::spawn(async move {
                    let _ = 合図_tx.send(());
                });
                let _ = 出す.await;
                let _ = 済んだ_tx.send(読む.await.unwrap());
            });
        });
        let 合図が届いた = 済んだ_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("帳の待ちで、ほかの仕事が止まった");
        assert!(合図が届いた);
    }

    fn 頼(番号: u64, 席: &str, id: &str) -> 頼み {
        頼み {
            番号,
            エージェント: 席.into(),
            id: id.into(),
            title: "見本ショップ".into(),
            username: "u".into(),
            訳: "確かめるため".into(),
            頼んだ時刻: String::new(),
        }
    }

    fn 渡した() -> ログインの返り {
        ログインの返り::渡した {
            名前: "見本ショップ".into(),
            ユーザー: "u".into(),
            url: String::new(),
            パスワード: "pa55".into(),
            押した人: "人".into(),
        }
    }

    #[test]
    fn 人が押すまで答えは無く_押したら頼んだエージェントだけが_1_回だけ取れる() {
        let mut 帳 = 帳面::new();
        帳.積む(頼(1, "A", "x"));
        assert_eq!(帳.取る(1, "A"), None, "押す前は取れない");
        assert!(帳.そのエージェントのものか(1, "A"));
        assert!(!帳.そのエージェントのものか(1, "B"));
        帳.答える(1, 渡した());
        assert_eq!(帳.取る(1, "B"), None, "ほかのエージェントには渡さない");
        assert_eq!(帳.取る(1, "A"), Some(渡した()));
        assert_eq!(帳.取る(1, "A"), None, "2 回目は無い");
        assert!(帳.棚.is_empty());
    }

    #[test]
    fn 消したログインへの頼みは_見当たらないで閉じる() {
        let mut 帳 = 帳面::new();
        帳.積む(頼(1, "A", "x"));
        帳.積む(頼(2, "A", "y"));
        帳.閉じる("x");
        assert_eq!(帳.取る(1, "A"), Some(ログインの返り::見当たらない));
        assert_eq!(帳.棚.len(), 1);
    }

    #[tokio::test]
    async fn 押されないまま時間が来たら_まだと番号を返す() {
        開く().積む(頼(900, "待つ", "z"));
        let 返り = 答えを待つ(900, "待つ", 0).await;
        assert_eq!(返り, ログインの返り::まだ { 番号: 900 });
        開く().答える(900, ログインの返り::断った);
        assert_eq!(答えを待つ(900, "待つ", 0).await, ログインの返り::断った);
    }

    #[test]
    fn 聞かずに渡すのは_そのログインとそのエージェントの組に入れたときだけ() {
        let 印 = |id: &str, agent: &str, mark| warifu_vault::LoginAgentMark {
            id: id.into(),
            agent: agent.into(),
            mark,
        };
        let 全部 = vec![印("x", "A", LoginMark::NoAsk), 印("y", "B", LoginMark::For)];
        assert!(聞かずに渡すか(&全部, "x", "A"));
        assert!(!聞かずに渡すか(&全部, "x", "B"), "ほかのエージェントは聞く");
        assert!(!聞かずに渡すか(&全部, "z", "A"), "ほかのログインは聞く");
        assert!(!聞かずに渡すか(&全部, "y", "B"), "宛ての印だけでは聞く");
    }

    #[test]
    fn 頼みの並びに_パスワードの欄は無い() {
        let 字 = serde_json::to_string(&頼(1, "A", "x")).expect("字");
        assert!(!字.contains("password") && !字.contains("パスワード"));
    }
}
