//! **口ごとに、どの箱を読むか**（0.1.69）。受信箱だけ（既定）・名指しの箱（ラベル）・全部。
//!
//! 控え（`mail.tsv`）の 6 つ目の欄に置く。**受信箱だけの口は欄を書かない**ので、今までの控えは
//! 1 字も変わらず、前の版の割符にもそのまま読める（前の版は 6 つ目の欄を読まない）。
//!
//! ```text
//! a@example.com  imap.gmail.com  993  gmail  important                 ← 受信箱だけ（欄なし）
//! b@example.com  imap.gmail.com  993  gmail  important  all            ← 全部
//! c@example.com  imap.example.com 993 imap   important  box:Work,Clients%2C%20old
//! ```

use crate::{Error, Vault};

/// 名指しできる箱の数の上限。
pub const MAIL_FOLDERS_MAX: usize = 20;
/// 1 つの箱の名前の長さの上限（字数）。
const 名の長さ: usize = 200;

/// **どの箱を読むか**。既定は受信箱だけ（今までと同じ）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MailFolders {
    /// 受信箱（`INBOX`）だけ。
    #[default]
    Inbox,
    /// 名指しの箱（Gmail ならラベル、ほかはフォルダ）。
    Named(Vec<String>),
    /// 全部（Gmail は「すべてのメール」・ほかはごみ箱・迷惑・送信済み・下書きを除く箱）。
    All,
}

impl MailFolders {
    /// **人とエージェントが書いた言葉から決める**。`["inbox"]` / `["all"]` / 箱の名前の並び。
    ///
    /// `inbox` と `all` は、それ 1 つだけのときに言葉として読む（大小を問わない）。
    /// 空の名前は落とす。全部が空なら `None`（今の設定のまま）。
    ///
    /// # Errors
    /// `all` をほかの名前と混ぜた・名前が多すぎる・長すぎる・改行やタブを含むとき。人とエージェントが読む訳。
    pub fn from_words(言葉: &[String]) -> Result<Option<Self>, String> {
        let 名たち: Vec<String> = 言葉
            .iter()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        match 名たち.as_slice() {
            [] => return Ok(None),
            [一つ] if 一つ.eq_ignore_ascii_case("inbox") => return Ok(Some(Self::Inbox)),
            [一つ] if 一つ.eq_ignore_ascii_case("all") => return Ok(Some(Self::All)),
            _ => {}
        }
        if 名たち.iter().any(|n| n.eq_ignore_ascii_case("all")) {
            return Err(
                "all は 1 つだけで書いてください（全部を読むなら mailboxes: [\"all\"]）".to_owned(),
            );
        }
        if 名たち.len() > MAIL_FOLDERS_MAX {
            return Err(format!(
                "名指しできる箱は {MAIL_FOLDERS_MAX} 個までです（{} 個ありました）",
                名たち.len()
            ));
        }
        if let Some(悪い) = 名たち
            .iter()
            .find(|n| n.chars().count() > 名の長さ || n.chars().any(char::is_control))
        {
            return Err(format!(
                "箱の名前に使えない字が入っているか、長すぎます（{名の長さ} 字まで）: {悪い}"
            ));
        }
        let mut 重ねない = Vec::new();
        for n in 名たち {
            if !重ねない.contains(&n) {
                重ねない.push(n);
            }
        }
        Ok(Some(Self::Named(重ねない)))
    }

    /// 人とエージェントに見せる言い方。`inbox` / `all` / `Work・Clients`。
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::Inbox => "inbox".to_owned(),
            Self::All => "all".to_owned(),
            Self::Named(名たち) => 名たち.join("・"),
        }
    }

    /// 控えの欄に書く字。受信箱だけなら `None`（欄を書かない）。
    pub(crate) fn to_field(&self) -> Option<String> {
        match self {
            Self::Inbox => None,
            Self::All => Some("all".to_owned()),
            Self::Named(名たち) => Some(format!(
                "box:{}",
                名たち.iter().map(|n| 包む(n)).collect::<Vec<_>>().join(",")
            )),
        }
    }

    /// 控えの欄から読む。知らない形は `None`。
    pub(crate) fn from_field(欄: &str) -> Option<Self> {
        let 欄 = 欄.trim();
        match 欄 {
            "" | "inbox" => Some(Self::Inbox),
            "all" => Some(Self::All),
            _ => {
                let 中 = 欄.strip_prefix("box:")?;
                let 名たち: Option<Vec<String>> = 中.split(',').map(解く).collect();
                let 名たち = 名たち?;
                (!名たち.is_empty() && 名たち.iter().all(|n| !n.is_empty()))
                    .then_some(Self::Named(名たち))
            }
        }
    }
}

/// 欄の区切り（`,` `%` タブ・改行など）と空白を `%XX` にする。
fn 包む(名: &str) -> String {
    let mut 出 = String::new();
    for c in 名.chars() {
        if c == '%' || c == ',' || c.is_whitespace() || c.is_control() {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                出.push_str(&format!("%{b:02X}"));
            }
        } else {
            出.push(c);
        }
    }
    出
}

/// [`包む`] を戻す。壊れていれば `None`。
fn 解く(字: &str) -> Option<String> {
    let mut バイト = Vec::new();
    let mut 残り = 字.bytes();
    while let Some(b) = 残り.next() {
        if b == b'%' {
            let 上 = char::from(残り.next()?).to_digit(16)?;
            let 下 = char::from(残り.next()?).to_digit(16)?;
            バイト.push(u8::try_from(上 * 16 + 下).ok()?);
        } else {
            バイト.push(b);
        }
    }
    String::from_utf8(バイト).ok()
}

impl Vault {
    /// **どの箱を読むかを変える**（0.1.69）。返りは、その口が在ったか。
    ///
    /// # Errors
    /// 読めない・書けないとき [`Error::Io`] / [`Error::Malformed`]。
    pub fn set_mail_folders(&self, user: &str, folders: MailFolders) -> Result<bool, Error> {
        let mut 控え = self.mail_accounts()?;
        let Some(c) = 控え
            .iter_mut()
            .find(|c| c.user.eq_ignore_ascii_case(user.trim()))
        else {
            return Ok(false);
        };
        c.folders = folders;
        self.write_mail(&控え).map(|()| true)
    }
}

#[cfg(test)]
mod 試験 {
    use super::*;

    fn 言(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| (*x).to_owned()).collect()
    }

    #[test]
    fn 言葉から決め_inbox_と_all_は_1_つのときだけ言葉として読む() {
        assert_eq!(MailFolders::from_words(&[]), Ok(None));
        assert_eq!(MailFolders::from_words(&言(&[" ", ""])), Ok(None));
        assert_eq!(
            MailFolders::from_words(&言(&["Inbox"])),
            Ok(Some(MailFolders::Inbox))
        );
        assert_eq!(
            MailFolders::from_words(&言(&["ALL"])),
            Ok(Some(MailFolders::All))
        );
        assert_eq!(
            MailFolders::from_words(&言(&["INBOX", " 請求書 ", "請求書"])),
            Ok(Some(MailFolders::Named(言(&["INBOX", "請求書"]))))
        );
        assert!(MailFolders::from_words(&言(&["all", "Work"])).is_err());
        assert!(MailFolders::from_words(&言(&["a\tb"])).is_err());
        let 多すぎ: Vec<String> = (0..=MAIL_FOLDERS_MAX).map(|i| format!("L{i}")).collect();
        assert!(MailFolders::from_words(&多すぎ).is_err());
    }

    #[test]
    fn 欄に書いて戻せ_区切りや空白や日本語を含む名前も壊れない() {
        for f in [
            MailFolders::All,
            MailFolders::Named(言(&["Work", "Clients, old", "100% 本気", "a/b"])),
        ] {
            let 欄 = f.to_field().expect("受信箱以外は欄を書く");
            assert!(!欄.contains('\t') && !欄.contains(' '), "{欄}");
            assert_eq!(MailFolders::from_field(&欄), Some(f));
        }
        assert_eq!(MailFolders::Inbox.to_field(), None);
        assert_eq!(MailFolders::from_field(""), Some(MailFolders::Inbox));
        assert_eq!(MailFolders::from_field("inbox"), Some(MailFolders::Inbox));
        assert_eq!(MailFolders::from_field("labels:x"), None);
        assert_eq!(MailFolders::from_field("box:"), None);
        assert_eq!(MailFolders::from_field("box:%G1"), None);
    }

    #[test]
    fn 見せる言い方() {
        assert_eq!(MailFolders::Inbox.describe(), "inbox");
        assert_eq!(MailFolders::All.describe(), "all");
        assert_eq!(
            MailFolders::Named(言(&["Work", "請求書"])).describe(),
            "Work・請求書"
        );
    }
}
