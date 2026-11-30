//! **エージェントの判定**（0.1.64・`mail_judge`）。
//!
//! 受信箱の仕分けはヘッダだけから機械が付ける。本文を読める席は、本文まで見て札と理由を書き足せる。
//! 機械の判定は消さず、`inbox_list` と人の画面は両方を並べて出す。
//!
//! 通は `Message-ID` で結び付ける（口と画面は別々に汲むので、IMAP の番号は揃わない）。
//! **置き場所はこの層は知らない**ので、読み書きの手は外から渡す（[`判定の控え`]）。

/// 1 通へのエージェントの判定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct エージェントの判定 {
    /// `Message-ID`（`<…>` 込み）。
    pub 印: String,
    /// 札の名。
    pub 札: String,
    /// なぜその札か（1 行）。
    pub 理由: String,
    /// 判定した席の名乗り。
    pub 誰: String,
    /// 書いた時刻（epoch 秒）。
    pub 時: u64,
}

/// 判定の読み書きの手。**この層は置き場所を知らない**ので外から渡す。
pub trait 判定の控え: Send + Sync {
    /// 全部の判定を読む。
    ///
    /// # Errors
    /// 置き場を読めないとき。
    fn 読む(&self) -> Result<Vec<エージェントの判定>, String>;
    /// 判定を書く（同じ印は置き換える）。
    ///
    /// # Errors
    /// 書けない形・書けないとき。
    fn 書く(&self, 判定: &エージェントの判定) -> Result<(), String>;
}

/// 理由の上限（字）。置き場の上限と同じ。
pub const 理由の上限: usize = 140;

/// `Message-ID` を `<…>` の形にそろえる。空なら `None`。
#[must_use]
pub fn 印にそろえる(生: &str) -> Option<String> {
    let 芯 = 生
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    (!芯.is_empty() && !芯.chars().any(char::is_whitespace)).then(|| format!("<{芯}>"))
}

/// 札と理由を検める。返りは、そろえた札の名と理由。
///
/// # Errors
/// 知らない札・空の理由・改行入り・長すぎる理由。断りの文は席がそのまま読めるもの。
pub fn 検める(札: &str, 理由: &str) -> Result<(&'static str, String), String> {
    let Some(札) = warifu_read::札::名から(札) else {
        let 組: Vec<&str> = warifu_read::札::全部.iter().map(|f| f.名()).collect();
        return Err(format!(
            "知らない札です: {}（使えるのは {}）",
            札.trim(),
            組.join("・")
        ));
    };
    let 理由 = 理由.trim();
    if 理由.is_empty() {
        return Err("理由を 1 行で書いてください".to_owned());
    }
    if 理由.chars().any(char::is_control) {
        return Err("理由は 1 行で書いてください（改行・タブは入れられません）".to_owned());
    }
    let 字数 = 理由.chars().count();
    if 字数 > 理由の上限 {
        return Err(format!(
            "理由が長すぎます（{字数} 字・上限 {理由の上限} 字）"
        ));
    }
    Ok((札.名(), 理由.to_owned()))
}

/// `inbox_list` の「仕分け」の列。エージェントの判定があればそれを出し、機械と違えば並べる。
#[must_use]
pub fn 仕分けの列(機械: &str, 判定: Option<&エージェントの判定>) -> String {
    match 判定 {
        None => 機械.to_owned(),
        Some(判) if 判.札 == 機械 => format!("{}（{} の判定・機械も同じ）", 判.札, 判.誰),
        Some(判) if 機械.is_empty() => format!("{}（{} の判定）", 判.札, 判.誰),
        Some(判) => format!("{}（{} の判定・機械は {機械}）", 判.札, 判.誰),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 判(札: &str) -> エージェントの判定 {
        エージェントの判定 {
            印: "<a@example.com>".into(),
            札: 札.into(),
            理由: "本文に見積もりの依頼".into(),
            誰: "受付".into(),
            時: 1,
        }
    }

    #[test]
    fn 印は括弧付きにそろえ_空や空白入りは印にしない() {
        assert_eq!(
            印にそろえる("a@example.com").as_deref(),
            Some("<a@example.com>")
        );
        assert_eq!(
            印にそろえる(" <a@example.com> ").as_deref(),
            Some("<a@example.com>")
        );
        assert_eq!(印にそろえる("<>"), None);
        assert_eq!(印にそろえる("a b@example.com"), None);
    }

    #[test]
    fn 知らない札と_空や長すぎる理由は断り_断りに使える札を並べる() {
        assert_eq!(
            検める(" 受注 ", " 本文に数量 ").unwrap(),
            ("受注", "本文に数量".to_owned())
        );
        let 断り = 検める("大事", "x").unwrap_err();
        assert!(
            断り.contains("なりすまし疑い") && 断り.contains("未分類"),
            "{断り}"
        );
        assert!(検める("受注", " ").is_err());
        assert!(検める("受注", "1 行目\n2 行目").is_err());
        let 長い = "あ".repeat(理由の上限 + 1);
        let 断り = 検める("受注", &長い).unwrap_err();
        assert!(断り.contains("上限 140 字"), "{断り}");
        assert!(検める("受注", &"あ".repeat(理由の上限)).is_ok());
    }

    #[test]
    fn 仕分けの列は_判定があればそれを出し_機械と違えば並べる() {
        assert_eq!(仕分けの列("受注", None), "受注");
        assert_eq!(
            仕分けの列("受注", Some(&判("受注"))),
            "受注（受付 の判定・機械も同じ）"
        );
        assert_eq!(
            仕分けの列("未分類", Some(&判("問い合わせ"))),
            "問い合わせ（受付 の判定・機械は 未分類）"
        );
        assert_eq!(仕分けの列("", Some(&判("迷惑"))), "迷惑（受付 の判定）");
    }
}
