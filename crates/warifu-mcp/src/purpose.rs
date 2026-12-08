//! **部屋の使い道**（0.1.69）を、この席が持っておき、読む前に見せる。
//!
//! 部屋ごとに主催が「この部屋で何を話すか・話さないか、誰が何の役か、報告はどこへ出すか」を書く
//! （掲示板のスレッドの 1 番目の書き込みのように）。席が別の部屋へ書く・関係の無い話を流す、を減らすため。
//!
//! - 机が `使い道が変わった` を流すたびに控える（つながったときは、使い道のある部屋の分を全部流してくる）
//! - `room_status` / `room_list` には全文を出す
//! - `chat_read` / `chat_wait` の頭には、**まだこの席に見せていない文だけ**を 1 回出す
//!   （入った直後の 1 回と、書き換わったとき。毎回出すと、読む量が増えるだけになる）
//!
//! 見せたかどうかは、この口（席）が生きている間だけ覚える。席を立ち上げ直したら、もう一度 1 回だけ出す
//! （新しい会話には、前に見せた文が残っていないため）。

use std::collections::HashMap;

/// 部屋の使い道の控え。部屋の id（全文）→ 文。
#[derive(Debug, Default, Clone)]
pub struct 使い道の棚 {
    文: HashMap<String, String>,
    /// この席に見せた文（部屋の id → 見せたときの文）。
    見せた: HashMap<String, String>,
}

/// 頭に出す 1 つ（部屋の id と、いまの文。外されたなら `None`）。
pub type 見せる分 = (String, Option<String>);

impl 使い道の棚 {
    /// 机が流した使い道を控える。空の文なら外す。
    pub fn 控える(&mut self, 部屋: String, 文: &str) {
        if 文.trim().is_empty() {
            self.文.remove(&部屋);
        } else {
            self.文.insert(部屋, 文.to_owned());
        }
    }

    /// その部屋の使い道（無ければ `None`）。
    #[must_use]
    pub fn 文(&self, 部屋: &str) -> Option<&str> {
        self.文.get(部屋).map(String::as_str)
    }

    /// **まだこの席に見せていない分**を取り出し、見せたことにする（部屋の id の順）。
    ///
    /// - 見せたことのない部屋の文・見せたあとで書き換わった文 → `Some(文)`
    /// - 見せたあとで外された → `None`（外されたことを 1 回だけ言う）
    pub fn まだ見せていない分を取る(&mut self) -> Vec<見せる分> {
        let mut 出す: Vec<見せる分> = Vec::new();
        for (部屋, 文) in &self.文 {
            if self.見せた.get(部屋) != Some(文) {
                出す.push((部屋.clone(), Some(文.clone())));
            }
        }
        for 部屋 in self.見せた.keys() {
            if !self.文.contains_key(部屋) {
                出す.push((部屋.clone(), None));
            }
        }
        for (部屋, 文) in &出す {
            match 文 {
                Some(文) => {
                    self.見せた.insert(部屋.clone(), 文.clone());
                }
                None => {
                    self.見せた.remove(部屋);
                }
            }
        }
        出す.sort_by(|a, b| a.0.cmp(&b.0));
        出す
    }
}

/// **`chat_read` の頭に置く形**にする。出すものが無ければ空。
#[must_use]
pub fn 頭に置く(分: &[見せる分]) -> String {
    if 分.is_empty() {
        return String::new();
    }
    let 塊: Vec<String> = 分
        .iter()
        .map(|(部屋, 文)| match 文 {
            Some(文) => format!(
                "## 部屋 {} の使い道（主催が書いたもの・書く前に読んでください）\n{文}",
                crate::chat::部屋の頭(部屋)
            ),
            None => format!(
                "## 部屋 {} の使い道は、主催が外しました",
                crate::chat::部屋の頭(部屋)
            ),
        })
        .collect();
    format!("{}\n\n---\n\n", 塊.join("\n\n"))
}

/// **`room_status` / `room_list` に添える形**（全文・字下げして 1 部屋分）。無ければ空。
#[must_use]
pub fn 一覧に添える(文: Option<&str>) -> String {
    let Some(文) = 文 else {
        return String::new();
    };
    let 字下げ: Vec<String> = 文.lines().map(|l| format!("  {l}")).collect();
    format!("\n使い道（主催が書いたもの）:\n{}", 字下げ.join("\n"))
}

#[cfg(test)]
mod 試験 {
    use super::*;

    #[test]
    fn 入った直後の1回だけ見せ_同じ文は2度見せない() {
        let mut 棚 = 使い道の棚::default();
        棚.控える("ROOMA".to_owned(), "朝の報告はここへ");
        let 一回目 = 棚.まだ見せていない分を取る();
        assert_eq!(
            一回目,
            vec![("ROOMA".to_owned(), Some("朝の報告はここへ".to_owned()))]
        );
        assert!(棚.まだ見せていない分を取る().is_empty());
        // 机がつなぎ直しで同じ文を流し直しても、見せ直さない
        棚.控える("ROOMA".to_owned(), "朝の報告はここへ");
        assert!(棚.まだ見せていない分を取る().is_empty());
    }

    #[test]
    fn 書き換わったら1回見せ_外されたら外したことを1回だけ言う() {
        let mut 棚 = 使い道の棚::default();
        棚.控える("ROOMA".to_owned(), "見積だけ");
        棚.まだ見せていない分を取る();
        棚.控える("ROOMA".to_owned(), "見積と請求");
        assert_eq!(
            棚.まだ見せていない分を取る(),
            vec![("ROOMA".to_owned(), Some("見積と請求".to_owned()))]
        );
        棚.控える("ROOMA".to_owned(), "");
        assert_eq!(棚.文("ROOMA"), None);
        assert_eq!(
            棚.まだ見せていない分を取る(),
            vec![("ROOMA".to_owned(), None)]
        );
        assert!(棚.まだ見せていない分を取る().is_empty());
    }

    #[test]
    fn 見せる前に外されたものは何も言わない() {
        let mut 棚 = 使い道の棚::default();
        棚.控える("ROOMA".to_owned(), "すぐ外す");
        棚.控える("ROOMA".to_owned(), "");
        assert!(棚.まだ見せていない分を取る().is_empty());
    }

    #[test]
    fn 頭は部屋ごとに見出しを付け_本文の後ろに区切りを置く() {
        let 頭 = 頭に置く(&[
            (
                "NBIW3PA2TUQ52DTJNVXSQOL3G4".to_owned(),
                Some("- 朝の報告はここへ\n- お客の名前は書かない".to_owned()),
            ),
            ("ROOMB".to_owned(), None),
        ]);
        assert!(頭.starts_with("## 部屋 NBIW3PA2TUQ5… の使い道"));
        assert!(頭.contains("- 朝の報告はここへ\n- お客の名前は書かない"));
        assert!(頭.contains("## 部屋 ROOMB の使い道は、主催が外しました"));
        assert!(頭.ends_with("\n\n---\n\n"));
        assert_eq!(頭に置く(&[]), "");
    }

    #[test]
    fn 一覧には字下げした全文を添える_無ければ何も足さない() {
        assert_eq!(
            一覧に添える(Some("1 行目\n2 行目")),
            "\n使い道（主催が書いたもの）:\n  1 行目\n  2 行目"
        );
        assert_eq!(一覧に添える(None), "");
    }
}
