//! **パスワード帳の、割符だけの控え**（0.1.69）。帳そのもの（名前・ID・パスワード）は OS の秘密の置き場にあり、
//! ここには**値も名前も書かない**（ログインの id は乱数）。
//!
//! - **エージェントの印**（`login-agents.tsv`）：どのログインを、どのエージェントに
//!   「渡された（宛て）」か、「毎回聞かずに渡す（聞かない）」か
//! - **使った記録**（`login-log.tsv`）：ログインの id・何をしたか・誰が・誰が押したか・いつ
//! - **まだ届けていない荷**（`login-give-queue.tsv`）：渡す番号・宛の機械の鍵・封（開けられない）・いつ。
//!   相手とつながったら届ける

use crate::{Error, Vault};

const AGENTS_HEADER: &str = "warifu-login-agents-v1";
const LOG_HEADER: &str = "warifu-login-log-v1";
const QUEUE_HEADER: &str = "warifu-login-give-queue-v1";

/// 1 つのログインにつき残す記録の数（古いものから落とす）。
pub const LOGIN_LOG_MAX: usize = 200;
/// まだ届けていない荷の数（古いものから落とす）。
pub const LOGIN_QUEUE_MAX: usize = 64;

/// エージェントの印の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginMark {
    /// そのエージェント宛てに渡されたもの（受け取った人が、そのエージェントに使わせるつもりで入れた）。
    For,
    /// 毎回聞かずに渡す。
    NoAsk,
}

impl LoginMark {
    const fn 字(self) -> &'static str {
        match self {
            Self::For => "宛て",
            Self::NoAsk => "聞かない",
        }
    }
    fn 読む(字: &str) -> Option<Self> {
        match 字 {
            "宛て" => Some(Self::For),
            "聞かない" => Some(Self::NoAsk),
            _ => None,
        }
    }
}

/// エージェントの印の 1 行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginAgentMark {
    /// ログインの id。
    pub id: String,
    /// エージェントの名札。
    pub agent: String,
    /// 印の種類。
    pub mark: LoginMark,
}

/// 使った記録の 1 行。値も名前も持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginLog {
    /// ログインの id。
    pub id: String,
    /// 何をしたか（`渡した`・`断った`・`聞かずに渡した`・`受け取った` など）。
    pub what: String,
    /// 誰が（エージェントの名札・人の名乗り）。
    pub who: String,
    /// 押した人（聞かずに渡したときは空）。
    pub pressed: String,
    /// いつ（UNIX 秒）。
    pub at: u64,
}

/// まだ届けていない荷の 1 行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginParcel {
    /// 渡す番号。
    pub number: String,
    /// 宛の機械の鍵（文字）。
    pub to: String,
    /// 封（base64・開けられない）。
    pub seal: String,
    /// いつ出したか（UNIX 秒）。
    pub at: u64,
}

fn 欄か(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(char::is_control)
}

fn 整える(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

impl Vault {
    /// **エージェントの印**（全部）。
    ///
    /// # Errors
    /// 見出しが違う・読めないとき。
    pub fn login_agent_marks(&self) -> Result<Vec<LoginAgentMark>, Error> {
        let path = self.dir.join("login-agents.tsv");
        Ok(self
            .預け物の行たち(&path, AGENTS_HEADER, "パスワード帳の印を読む")?
            .into_iter()
            .filter_map(|欄| {
                let [id, 名札, 印] = 欄.as_slice() else {
                    return None;
                };
                Some(LoginAgentMark {
                    id: id.clone(),
                    agent: 名札.clone(),
                    mark: LoginMark::読む(印)?,
                })
            })
            .collect())
    }

    /// **エージェントの印を付ける・外す**。
    ///
    /// # Errors
    /// 欄に置けない字がある・読めない・書けないとき。
    pub fn set_login_agent_mark(&self, 印: &LoginAgentMark, on: bool) -> Result<(), Error> {
        let path = self.dir.join("login-agents.tsv");
        let 名札 = 整える(印.agent.trim());
        if !欄か(&印.id) || !欄か(&名札) {
            return Err(Error::malformed(&path, "パスワード帳の印の形が違います"));
        }
        let mut 全部: Vec<LoginAgentMark> = self
            .login_agent_marks()?
            .into_iter()
            .filter(|m| !(m.id == 印.id && m.agent == 名札 && m.mark == 印.mark))
            .collect();
        if on {
            全部.push(LoginAgentMark {
                agent: 名札,
                ..印.clone()
            });
        }
        let 行たち: Vec<Vec<String>> = 全部
            .iter()
            .map(|m| vec![m.id.clone(), m.agent.clone(), m.mark.字().to_owned()])
            .collect();
        self.預け物の行を書く(&path, AGENTS_HEADER, &行たち, "パスワード帳の印を書く")
    }

    /// **使った記録**（全部・古い順）。
    ///
    /// # Errors
    /// 見出しが違う・読めないとき。
    pub fn login_log(&self) -> Result<Vec<LoginLog>, Error> {
        let path = self.dir.join("login-log.tsv");
        Ok(self
            .預け物の行たち(&path, LOG_HEADER, "パスワード帳の記録を読む")?
            .into_iter()
            .filter_map(|欄| {
                let [id, 何, 誰, 押した, いつ] = 欄.as_slice() else {
                    return None;
                };
                Some(LoginLog {
                    id: id.clone(),
                    what: 何.clone(),
                    who: 誰.clone(),
                    pressed: 押した.clone(),
                    at: いつ.parse().ok()?,
                })
            })
            .collect())
    }

    /// 使った記録に 1 行足す。1 つのログインにつき [`LOGIN_LOG_MAX`] 行まで（古いものから落とす）。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn append_login_log(&self, 行: &LoginLog) -> Result<(), Error> {
        let mut 全部 = self.login_log()?;
        全部.push(LoginLog {
            id: 整える(&行.id),
            what: 整える(&行.what),
            who: 整える(&行.who),
            pressed: 整える(&行.pressed),
            at: 行.at,
        });
        let 同じ数 = 全部.iter().filter(|l| l.id == 行.id).count();
        let mut 落とす = 同じ数.saturating_sub(LOGIN_LOG_MAX);
        全部.retain(|l| {
            if 落とす > 0 && l.id == 行.id {
                落とす -= 1;
                return false;
            }
            true
        });
        self.記録を書き直す(&全部)
    }

    fn 記録を書き直す(&self, 全部: &[LoginLog]) -> Result<(), Error> {
        let 行たち: Vec<Vec<String>> = 全部
            .iter()
            .map(|l| {
                vec![
                    l.id.clone(),
                    l.what.clone(),
                    l.who.clone(),
                    l.pressed.clone(),
                    l.at.to_string(),
                ]
            })
            .collect();
        self.預け物の行を書く(
            &self.dir.join("login-log.tsv"),
            LOG_HEADER,
            &行たち,
            "パスワード帳の記録を書く",
        )
    }

    /// **そのログインを消した**。印と記録を消す。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn forget_login(&self, id: &str) -> Result<(), Error> {
        for 印 in self.login_agent_marks()?.into_iter().filter(|m| m.id == id) {
            self.set_login_agent_mark(&印, false)?;
        }
        let mut 全部 = self.login_log()?;
        let 前 = 全部.len();
        全部.retain(|l| l.id != id);
        if 全部.len() != 前 {
            self.記録を書き直す(&全部)?;
        }
        Ok(())
    }

    /// **まだ届けていない荷**（古い順）。
    ///
    /// # Errors
    /// 見出しが違う・読めないとき。
    pub fn login_queue(&self) -> Result<Vec<LoginParcel>, Error> {
        let path = self.dir.join("login-give-queue.tsv");
        Ok(self
            .預け物の行たち(&path, QUEUE_HEADER, "まだ届けていない荷を読む")?
            .into_iter()
            .filter_map(|欄| {
                let [番号, 宛, 封, いつ] = 欄.as_slice() else {
                    return None;
                };
                Some(LoginParcel {
                    number: 番号.clone(),
                    to: 宛.clone(),
                    seal: 封.clone(),
                    at: いつ.parse().ok()?,
                })
            })
            .collect())
    }

    /// まだ届けていない荷を置き換える（[`LOGIN_QUEUE_MAX`] 件まで・古いものから落とす）。
    ///
    /// # Errors
    /// 欄に置けない字がある・書けないとき。
    pub fn save_login_queue(&self, 荷たち: &[LoginParcel]) -> Result<(), Error> {
        let path = self.dir.join("login-give-queue.tsv");
        if 荷たち
            .iter()
            .any(|p| !欄か(&p.number) || !欄か(&p.to) || !欄か(&p.seal))
        {
            return Err(Error::malformed(&path, "まだ届けていない荷の形が違います"));
        }
        let 残す = &荷たち[荷たち.len().saturating_sub(LOGIN_QUEUE_MAX)..];
        let 行たち: Vec<Vec<String>> = 残す
            .iter()
            .map(|p| {
                vec![
                    p.number.clone(),
                    p.to.clone(),
                    p.seal.clone(),
                    p.at.to_string(),
                ]
            })
            .collect();
        self.預け物の行を書く(&path, QUEUE_HEADER, &行たち, "まだ届けていない荷を書く")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn 仮の置き場(名: &str) -> Vault {
        let dir = std::env::temp_dir().join(format!(
            "warifu-vault-login-{名}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("作れる");
        Vault::at(dir)
    }

    #[test]
    fn 印は付けて外せ_同じ印は重ならない() {
        let v = 仮の置き場("印");
        let 印 = LoginAgentMark {
            id: "0123456789abcdef".into(),
            agent: "見本エージェント".into(),
            mark: LoginMark::NoAsk,
        };
        v.set_login_agent_mark(&印, true).expect("付く");
        v.set_login_agent_mark(&印, true).expect("付く");
        v.set_login_agent_mark(
            &LoginAgentMark {
                mark: LoginMark::For,
                ..印.clone()
            },
            true,
        )
        .expect("付く");
        assert_eq!(v.login_agent_marks().expect("読める").len(), 2);
        v.set_login_agent_mark(&印, false).expect("外れる");
        let 残り = v.login_agent_marks().expect("読める");
        assert_eq!(残り.len(), 1);
        assert_eq!(残り[0].mark, LoginMark::For);
    }

    #[test]
    fn 記録は上限まで残し_消したログインの印と記録は消える() {
        let v = 仮の置き場("記録");
        for n in 0..(LOGIN_LOG_MAX + 3) {
            v.append_login_log(&LoginLog {
                id: "a".into(),
                what: "渡した".into(),
                who: format!("見本\n{n}"),
                pressed: "人".into(),
                at: n as u64,
            })
            .expect("書ける");
        }
        let 全部 = v.login_log().expect("読める");
        assert_eq!(全部.len(), LOGIN_LOG_MAX);
        assert_eq!(全部[0].at, 3);
        assert!(全部.iter().all(|l| !l.who.contains('\n')));
        v.set_login_agent_mark(
            &LoginAgentMark {
                id: "a".into(),
                agent: "見本".into(),
                mark: LoginMark::NoAsk,
            },
            true,
        )
        .expect("付く");
        v.forget_login("a").expect("消せる");
        assert!(v.login_log().expect("読める").is_empty());
        assert!(v.login_agent_marks().expect("読める").is_empty());
    }

    #[test]
    fn まだ届けていない荷は_封のまま置き_上限を超えたら古いものから落とす() {
        let v = 仮の置き場("荷");
        let 荷 = |n: usize| LoginParcel {
            number: format!("n{n}"),
            to: "KEY".into(),
            seal: "c2VhbA".into(),
            at: n as u64,
        };
        let 全部: Vec<LoginParcel> = (0..LOGIN_QUEUE_MAX + 2).map(荷).collect();
        v.save_login_queue(&全部).expect("書ける");
        let 読んだ = v.login_queue().expect("読める");
        assert_eq!(読んだ.len(), LOGIN_QUEUE_MAX);
        assert_eq!(読んだ[0].number, "n2");
        v.save_login_queue(&[]).expect("空にできる");
        assert!(v.login_queue().expect("読める").is_empty());
    }
}
