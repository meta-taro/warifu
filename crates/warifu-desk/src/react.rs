//! **発言への反応の組**（0.1.63）。画面・机・口（MCP）が同じ組を読む。
//!
//! 自由な絵文字にしない —— 人とエージェントが同じものを見て、エージェントが読めるように、
//! 決まった組から選ぶ。網に載るのは id（`ok` など）だけで、言い方は受けた側が付ける。

/// 反応の組（id と、人とエージェントに見せる言い方）。**並びは画面に出す順。**
pub const 反応の組: [(&str, &str); 7] = [
    ("thanks", "ありがとうございます"),
    ("ok", "承知しました"),
    ("okay", "OKです"),
    ("will_check", "確認します"),
    ("on_it", "取り掛かります"),
    ("done", "済みました"),
    ("wait", "少し待ってください"),
];

/// 知っている種か。
#[must_use]
pub fn 知っている反応か(種: &str) -> bool {
    反応の組.iter().any(|(id, _)| *id == 種)
}

/// 種の言い方。知らない種なら `None`。
#[must_use]
pub fn 反応の言い方(種: &str) -> Option<&'static str> {
    反応の組
        .iter()
        .find(|(id, _)| *id == 種)
        .map(|(_, 言い方)| *言い方)
}

/// **言い方からも種を引く**（エージェントが「承知しました」と書いても通す）。前後の空白は落とす。
#[must_use]
pub fn 反応の種を引く(書いた: &str) -> Option<&'static str> {
    let 書いた = 書いた.trim();
    反応の組
        .iter()
        .find(|(id, 言い方)| *id == 書いた || *言い方 == 書いた)
        .map(|(id, _)| *id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 組は6つで_idは網に載る形() {
        assert_eq!(反応の組.len(), 7);
        for (id, 言い方) in 反応の組 {
            assert!(
                id.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
                "{id}"
            );
            assert!(!言い方.is_empty());
        }
    }

    #[test]
    fn idでも言い方でも引け_知らないものは引かない() {
        assert_eq!(反応の種を引く("ok"), Some("ok"));
        assert_eq!(反応の種を引く(" 承知しました "), Some("ok"));
        assert_eq!(反応の種を引く("OKです"), Some("okay"));
        assert_eq!(反応の種を引く("了解"), None);
        assert!(知っている反応か("on_it"));
        assert!(!知っている反応か("brand_new"));
        assert_eq!(反応の言い方("done"), Some("済みました"));
    }
}
