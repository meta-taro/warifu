//! **OS の秘密の置き場**。macOS はキーチェーン、Windows は資格情報マネージャー。
//!
//! サービスは [`crate::サービス`]（`shared-logins`）。項目の名前（`index`・`entry.<id>` など）を「アカウント」に置く。
//! sshboard も同じ置き方なので、どちらのアプリでしまったものも両方から見える。
//!
//! **試験の身元は、環境の `WARIFU_LOGINS_SERVICE` で別のサービスに分ける。**同じ PC に試験の窓を立てると、
//! 分けなければ人と sshboard が本当に使っている帳へ書いてしまう。

use crate::book::{サービス, 帳の訳, 置き場};

/// この機械の OS の置き場。
#[derive(Debug, Default, Clone, Copy)]
pub struct OSの置き場;

/// 試験の身元で帳を分けるときの、環境の名前。
pub const 分ける環境: &str = "WARIFU_LOGINS_SERVICE";

/// 使うサービスの名前。環境に `WARIFU_LOGINS_SERVICE` があればそれ、無ければ [`サービス`]。
#[must_use]
pub fn サービスの名() -> String {
    サービスを選ぶ(std::env::var(分ける環境).ok())
}

fn サービスを選ぶ(環境: Option<String>) -> String {
    環境
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| サービス.to_owned())
}

/// この OS で使えるか（macOS と Windows）。
#[must_use]
pub const fn 使えるか() -> bool {
    cfg!(any(target_os = "macos", windows))
}

#[cfg(any(target_os = "macos", windows))]
mod 口 {
    use super::{サービスの名, 帳の訳};

    fn 項目(名: &str) -> Result<keyring::Entry, 帳の訳> {
        keyring::Entry::new(&サービスの名(), 名).map_err(|e| 帳の訳::置き場(e.to_string()))
    }

    pub(super) fn 読む(名: &str) -> Result<Option<String>, 帳の訳> {
        match 項目(名)?.get_password() {
            Ok(字) => Ok(Some(字)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(帳の訳::置き場(e.to_string())),
        }
    }

    pub(super) fn 置く(名: &str, 字: &str) -> Result<(), 帳の訳> {
        項目(名)?
            .set_password(字)
            .map_err(|e| 帳の訳::置き場(e.to_string()))
    }

    pub(super) fn 消す(名: &str) -> Result<(), 帳の訳> {
        match 項目(名)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(帳の訳::置き場(e.to_string())),
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod 口 {
    use super::帳の訳;

    fn 無い() -> 帳の訳 {
        帳の訳::置き場("この OS ではまだ使えません（macOS と Windows だけ）".into())
    }
    pub(super) fn 読む(_: &str) -> Result<Option<String>, 帳の訳> {
        Err(無い())
    }
    pub(super) fn 置く(_: &str, _: &str) -> Result<(), 帳の訳> {
        Err(無い())
    }
    pub(super) fn 消す(_: &str) -> Result<(), 帳の訳> {
        Err(無い())
    }
}

impl 置き場 for OSの置き場 {
    fn 読む(&self, 名: &str) -> Result<Option<String>, 帳の訳> {
        口::読む(名)
    }
    fn 置く(&self, 名: &str, 字: &str) -> Result<(), 帳の訳> {
        口::置く(名, 字)
    }
    fn 消す(&self, 名: &str) -> Result<(), 帳の訳> {
        口::消す(名)
    }
}

#[cfg(test)]
mod tests {
    use super::サービスを選ぶ;

    #[test]
    fn 環境が無ければ_sshboard_と同じ帳_あればその名の帳() {
        assert_eq!(サービスを選ぶ(None), "shared-logins");
        assert_eq!(サービスを選ぶ(Some("  ".into())), "shared-logins");
        assert_eq!(
            サービスを選ぶ(Some("shared-logins-test".into())),
            "shared-logins-test"
        );
    }
}
