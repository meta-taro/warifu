//! **メールの口を控える形を決める**（0.1.45・12-03 に画面からも使うため移した）。
//!
//! 口を足す道は、エージェントの `mail_account_add`（`warifu mcp`）と、人の画面の［口を足す］の 2 つある。
//! **検査を 2 か所に書くと、片方だけ直してずれる。**決め方と控え方をここに 1 つだけ置き、両方から呼ぶ。
//! 秘密（パスワード・API キー）はここを通らない（キーチェーンに置くのは呼ぶ側）。

use crate::{Error, MailAccount, MailKind, MailNotify, Vault};

/// IMAPS の既定のポート。
pub const MAIL_IMAP_PORT: u16 = 993;

/// 控える口の形（決めたもの）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailPlan {
    /// 種類。
    pub kind: MailKind,
    /// アドレス（前後の空白を落としたもの）。
    pub user: String,
    /// 繋ぎ先のホスト。
    pub host: String,
    /// 繋ぎ先のポート。
    pub port: u16,
    /// 知らせ方。`None` なら今の設定のまま（新しい口は既定の important）。
    pub notify: Option<MailNotify>,
}

/// **種類・アドレス・ホスト・ポート・知らせ方から、控える形を決める**（純粋）。
///
/// # Errors
/// 知らない種類・アドレスに見えない・imap でホストが無い・知らない知らせ方・送るだけの口に知らせ方を付けたとき。
/// 人とエージェントが読む訳。
pub fn plan_mail_account(
    kind: &str,
    user: &str,
    host: Option<&str>,
    port: Option<u16>,
    notify: Option<&str>,
) -> Result<MailPlan, String> {
    let kind = MailKind::from_name(kind)
        .ok_or_else(|| format!("知らない種類です: {kind}（gmail / imap / resend）"))?;
    let user = user.trim();
    if !user.contains('@') || user.starts_with('-') || user.chars().any(char::is_whitespace) {
        return Err(format!("メールアドレスとして読めません: {user}"));
    }
    let (host, port) = match kind {
        MailKind::Gmail => ("imap.gmail.com".to_owned(), port.unwrap_or(MAIL_IMAP_PORT)),
        MailKind::Resend => ("api.resend.com".to_owned(), 443),
        MailKind::Imap => (
            host.map(str::trim)
                .filter(|h| !h.is_empty())
                .ok_or("imap には host（IMAP のホスト）が要ります")?
                .to_owned(),
            port.unwrap_or(MAIL_IMAP_PORT),
        ),
    };
    let notify = notify
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| {
            MailNotify::from_name(n)
                .ok_or_else(|| format!("知らせ方を読めません: {n}（all / important / none）"))
        })
        .transpose()?;
    if notify.is_some() && !kind.reads() {
        return Err("resend は送るだけの口なので、notify は要りません".into());
    }
    Ok(MailPlan {
        kind,
        user: user.to_owned(),
        host,
        port,
        notify,
    })
}

impl Vault {
    /// **決めた形で口を控える**（同じアドレスは置き換える）。返りは控えたあとの口。
    ///
    /// # Errors
    /// 書けない・読めないとき。
    pub fn add_mail_account(&self, plan: &MailPlan) -> Result<MailAccount, Error> {
        self.save_mail_kind(plan.kind, &plan.host, plan.port, &plan.user)?;
        if let Some(n) = plan.notify {
            self.set_mail_notify(&plan.user, n)?;
        }
        let 控え = self.mail_accounts()?;
        控え
            .into_iter()
            .find(|c| c.user.eq_ignore_ascii_case(&plan.user))
            .ok_or_else(|| Error::malformed(&self.mail_path(), "控えたはずの口が見つかりません"))
    }
}

#[cfg(test)]
mod 試験 {
    use super::*;

    fn 仮の置き場() -> Vault {
        let dir = std::env::temp_dir().join(format!(
            "warifu-vault-mailplan-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("作れる");
        Vault::at(dir)
    }

    #[test]
    fn 種類で繋ぎ先が決まり_imap_はホストが要る() {
        let g = plan_mail_account("gmail", " a@example.com ", None, None, None).expect("通る");
        assert_eq!(
            (g.kind, g.host.as_str(), g.port, g.user.as_str()),
            (MailKind::Gmail, "imap.gmail.com", 993, "a@example.com")
        );
        let r =
            plan_mail_account("resend", "b@example.com", Some("x"), Some(1), None).expect("通る");
        assert_eq!((r.host.as_str(), r.port), ("api.resend.com", 443));
        let i = plan_mail_account(
            "imap",
            "c@example.com",
            Some(" mail.example.com "),
            Some(143),
            Some("all"),
        )
        .expect("通る");
        assert_eq!(
            (i.host.as_str(), i.port, i.notify),
            ("mail.example.com", 143, Some(MailNotify::All))
        );
        assert!(plan_mail_account("imap", "c@example.com", Some("  "), None, None).is_err());
        assert!(plan_mail_account("pop3", "c@example.com", None, None, None).is_err());
        assert!(plan_mail_account("gmail", "not-an-address", None, None, None).is_err());
        assert!(plan_mail_account("gmail", "a b@example.com", None, None, None).is_err());
    }

    #[test]
    fn 知らせ方は読めるものだけで_送るだけの口には付けない() {
        assert!(
            plan_mail_account("gmail", "a@example.com", None, None, Some("sometimes")).is_err()
        );
        assert!(plan_mail_account("resend", "a@example.com", None, None, Some("all")).is_err());
        let 空 = plan_mail_account("resend", "a@example.com", None, None, Some(""))
            .expect("空は省いたのと同じ");
        assert_eq!(空.notify, None);
    }

    #[test]
    fn 控えると一覧に出て_知らせ方も入る() {
        let v = 仮の置き場();
        let plan = plan_mail_account(
            "imap",
            "c@example.com",
            Some("mail.example.com"),
            None,
            Some("none"),
        )
        .expect("通る");
        let 口 = v.add_mail_account(&plan).expect("控えられる");
        assert_eq!(
            (口.kind, 口.host.as_str(), 口.port, 口.notify),
            (MailKind::Imap, "mail.example.com", 993, MailNotify::Off)
        );
        assert_eq!(v.mail_accounts().expect("読める").len(), 1);
    }
}
