//! **送れる差出人（別名）**（0.1.63）。
//!
//! Gmail は、ログインのアドレスのほかに「送信元アドレス（別名）」で送れる。ただし別名は
//! **Gmail 側で人が承認したものだけ**で、承認していない From は Gmail が黙ってログインの
//! アドレスに書き換える。割符はアプリパスワードで SMTP に繋ぐだけで、承認済みの一覧を
//! 読む道（Gmail API の sendAs）は持たない。
//!
//! そこで**人が口ごとに「送れる差出人」を足し、足していない差出人では送らない**。
//! エージェントは差出人を選べるが、足すことはできない（足す口を MCP に出さない）。
//!
//! 口の控え（`mail.tsv`）とは**別の置き場**にする。口を控え直しても消えず、古い版の割符は
//! この置き場を知らないので、口の控えの読み違いも起きない。

use std::fs;
use std::path::PathBuf;

use crate::{Error, Vault};

/// 置き場の見出し。
const HEADER: &str = "warifu-mail-senders-v1";
/// 1 つの口に足せる差出人の数。
pub const MAIL_SENDERS_MAX: usize = 20;

/// アドレスとして控えてよいか。**空白・制御文字・`@` の無いもの・長すぎるもの**は断る。
fn アドレスか(s: &str) -> bool {
    let s = s.trim();
    let Some((前, 後)) = s.split_once('@') else {
        return false;
    };
    !前.is_empty()
        && 後.contains('.')
        && !後.starts_with('.')
        && !後.ends_with('.')
        && s.len() <= 254
        && !s
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '<' || c == '>')
}

impl Vault {
    /// 送れる差出人の置き場所。
    #[must_use]
    pub fn mail_senders_path(&self) -> PathBuf {
        self.dir.join("mail-senders.tsv")
    }

    fn 差出人の控え(&self) -> Result<Vec<(String, String)>, Error> {
        let path = self.mail_senders_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "送れる差出人を読む")(e)),
        };
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|l| {
                let (口, 差出人) = l.split_once('\t')?;
                (!口.trim().is_empty() && アドレスか(差出人))
                    .then(|| (口.trim().to_owned(), 差出人.trim().to_owned()))
            })
            .collect())
    }

    fn 差出人を書く(&self, 控え: &[(String, String)]) -> Result<(), Error> {
        let mut out = format!("{HEADER}\n");
        for (口, 差出人) in 控え {
            out.push_str(&format!("{口}\t{差出人}\n"));
        }
        self.write_private(&self.mail_senders_path(), &out, "送れる差出人を控える")
    }

    /// その口の送れる差出人（足した順）。**ログインのアドレスは含まない**（いつでも送れる）。
    ///
    /// # Errors
    /// 読めないとき [`Error::Io`]、見出しが違うとき [`Error::Malformed`]。
    pub fn mail_senders(&self, user: &str) -> Result<Vec<String>, Error> {
        let user = user.trim();
        Ok(self
            .差出人の控え()?
            .into_iter()
            .filter(|(口, _)| 口.eq_ignore_ascii_case(user))
            .map(|(_, 差出人)| 差出人)
            .collect())
    }

    /// **送れる差出人を足す。**返りは、新しく足したか（同じものが既にあれば `false`）。
    ///
    /// # Errors
    /// 口を控えていない・アドレスに見えない・口ごとの上限（[`MAIL_SENDERS_MAX`]）を超えるとき
    /// [`Error::Malformed`]。読めない・書けないとき [`Error::Io`]。
    pub fn add_mail_sender(&self, user: &str, sender: &str) -> Result<bool, Error> {
        let path = self.mail_senders_path();
        let (user, sender) = (user.trim(), sender.trim());
        let Some(口) = self
            .mail_accounts()?
            .into_iter()
            .find(|c| c.user.eq_ignore_ascii_case(user))
        else {
            return Err(Error::malformed(
                &path,
                format!("{user} の口は控えていません"),
            ));
        };
        if !アドレスか(sender) {
            return Err(Error::malformed(
                &path,
                format!("{sender} はメールアドレスに見えません"),
            ));
        }
        let mut 控え = self.差出人の控え()?;
        let 同じ口 = |c: &&(String, String)| c.0.eq_ignore_ascii_case(&口.user);
        if 控え
            .iter()
            .filter(同じ口)
            .any(|(_, s)| s.eq_ignore_ascii_case(sender))
            || 口.user.eq_ignore_ascii_case(sender)
        {
            return Ok(false);
        }
        if 控え.iter().filter(同じ口).count() >= MAIL_SENDERS_MAX {
            return Err(Error::malformed(
                &path,
                format!("1 つの口に足せる差出人は {MAIL_SENDERS_MAX} までです"),
            ));
        }
        控え.push((口.user, sender.to_owned()));
        self.差出人を書く(&控え).map(|()| true)
    }

    /// **送れる差出人を外す。**返りは、在ったか。
    ///
    /// # Errors
    /// 読めない・書けないとき [`Error::Io`] / [`Error::Malformed`]。
    pub fn remove_mail_sender(&self, user: &str, sender: &str) -> Result<bool, Error> {
        let (user, sender) = (user.trim(), sender.trim());
        let mut 控え = self.差出人の控え()?;
        let 前 = 控え.len();
        控え.retain(|(口, s)| !(口.eq_ignore_ascii_case(user) && s.eq_ignore_ascii_case(sender)));
        if 控え.len() == 前 {
            return Ok(false);
        }
        self.差出人を書く(&控え).map(|()| true)
    }
}

#[cfg(test)]
mod tests {
    use super::アドレスか;

    #[test]
    fn アドレスに見えるものだけ() {
        assert!(アドレスか("desk@example.com"));
        assert!(!アドレスか("desk@example"));
        assert!(!アドレスか("@example.com"));
        assert!(!アドレスか("a b@example.com"));
        assert!(!アドレスか("Desk <desk@example.com>"));
        // 点で始まるドメイン（字を分けて書くのは、例の番地の検査が別の番地と読むため）
        assert!(!アドレスか(&format!("desk@.{}", "example.com")));
    }
}
