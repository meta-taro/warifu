//! **ルームごとに、連れて入る席**（`docs/decisions.md`「ルームごとに、連れて入る席を選ぶ」）。
//!
//! 連れて入らなかった席には、そのルームの行を渡さず、そのルームへ送らせない。
//! 行の無いルームは全部の席を連れて入っている（自分が建てたルームと、この仕組みより前から入っていたルーム）。

use std::collections::{BTreeSet, HashMap};
use std::sync::{LazyLock, RwLock};

use warifu_desk::FromDesk;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum 選び {
    全部,
    選んだ(BTreeSet<String>),
}

/// ルーム id → 選び。行の無いルームは [`選び::全部`]。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct 棚 {
    部屋ごと: HashMap<String, BTreeSet<String>>,
    読めなかった: bool,
}

impl 棚 {
    #[must_use]
    pub fn 選び(&self, 部屋: &str) -> 選び {
        self.部屋ごと
            .get(部屋)
            .map_or(選び::全部, |席| 選び::選んだ(席.clone()))
    }

    #[must_use]
    pub fn 連れて入っているか(&self, 部屋: &str, 席: &str) -> bool {
        !self.読めなかった
            && self
                .部屋ごと
                .get(部屋)
                .is_none_or(|選んだ| 選んだ.contains(席))
    }

    /// その行を、その席に渡すか。ルームの付かない行（この機械の中の知らせ）は渡す。
    ///
    /// 名乗る前の席（`None`）には、席を選んだルームの行を渡さない。
    #[must_use]
    pub fn 渡すか(&self, 行: &FromDesk, 席: Option<&str>) -> bool {
        let Some(部屋) = 行の部屋(行) else {
            return true;
        };
        match 席 {
            Some(席) => self.連れて入っているか(部屋, 席),
            None => !self.読めなかった && !self.部屋ごと.contains_key(部屋),
        }
    }

    pub fn 置く(&mut self, 部屋: &str, 選び: 選び) {
        match 選び {
            選び::全部 => {
                self.部屋ごと.remove(部屋);
            }
            選び::選んだ(席) => {
                self.部屋ごと.insert(部屋.to_owned(), 席);
            }
        }
    }
}

#[must_use]
pub fn 行の部屋(行: &FromDesk) -> Option<&str> {
    match 行 {
        FromDesk::Heard { room, .. } => room.as_deref(),
        FromDesk::組が変わった { 部屋, .. } | FromDesk::使い道が変わった { 部屋, .. } => {
            Some(部屋.as_str())
        }
        _ => None,
    }
}

// 席に配る行ごとに読むので、控えのファイルを毎回開かない。書くときに両方を直す
static 控え: LazyLock<RwLock<棚>> = LazyLock::new(|| RwLock::new(読む()));

fn 読む() -> 棚 {
    match warifu_vault::Vault::default_location().and_then(|v| v.room_seats()) {
        Ok(並び) => 棚 {
            部屋ごと: 並び
                .into_iter()
                .map(|(id, 席)| (id, 席.into_iter().collect()))
                .collect(),
            読めなかった: false,
        },
        Err(e) => {
            // 読めないまま全部に倒すと、選ばなかった席にまで渡る。どの席にもルームの行を渡さない側に倒す
            記録!(
                "連れて入る席を読めませんでした（どのエージェントにもルームの発言を渡しません）: {e}"
            );
            棚 {
                読めなかった: true,
                ..棚::default()
            }
        }
    }
}

/// その行を、その席（呼び方）に渡すか。写しを取らずに、いまの棚で決める。
#[must_use]
pub fn この席に渡すか(行: &FromDesk, 席: Option<&str>) -> bool {
    控え
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .渡すか(行, 席)
}

#[must_use]
pub fn 連れて入っているか(部屋: &str, 席: &str) -> bool {
    控え
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .連れて入っているか(部屋, 席)
}

#[must_use]
pub fn いま() -> 棚 {
    控え
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// そのルームの選びを書き、棚を直す。
///
/// # Errors
/// 控えに書けないとき。書けなければ棚も変えない（画面と控えを食い違わせない）。
pub fn 決める(部屋: &str, 選び: 選び) -> Result<(), String> {
    let 書く席: Option<Vec<String>> = match &選び {
        選び::全部 => None,
        選び::選んだ(席) => Some(席.iter().cloned().collect()),
    };
    warifu_vault::Vault::default_location()
        .and_then(|v| v.save_room_seats(部屋, 書く席.as_deref()))
        .map_err(|e| format!("連れて入る席を書けませんでした: {e}"))?;
    控え
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .置く(部屋, 選び);
    Ok(())
}

/// 人がルームキーで新しく入ったルームは、誰も連れて入らない状態から始める。
/// もう選んであるルーム（入り直し）は変えない。
pub fn 新しく入った(部屋: &str) {
    if 控え
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .部屋ごと
        .contains_key(部屋)
    {
        return;
    }
    if let Err(e) = 決める(部屋, 選び::選んだ(BTreeSet::new())) {
        記録!("{e}");
    }
}

/// その席を、そのルームに連れて入る。もう全部の席を連れて入っているルームは変えない。
pub fn 席を足す(部屋: &str, 席: &str) {
    let 選び = いま().選び(部屋);
    let 選び::選んだ(mut 席たち) = 選び else {
        return;
    };
    席たち.insert(席.to_owned());
    if let Err(e) = 決める(部屋, 選び::選んだ(席たち)) {
        記録!("{e}");
    }
}

#[tauri::command]
pub fn room_seats(room: String) -> Option<Vec<String>> {
    match いま().選び(&room) {
        選び::全部 => None,
        選び::選んだ(席) => Some(席.into_iter().collect()),
    }
}

/// 画面から、そのルームに連れて入る席を決める。`None` なら全部の席。
///
/// # Errors
/// 控えに書けないとき。
#[tauri::command]
pub fn set_room_seats(room: String, seats: Option<Vec<String>>) -> Result<(), String> {
    let 選び = seats.map_or(選び::全部, |席| {
        選び::選んだ(席.into_iter().collect())
    });
    決める(&room, 選び)
}

#[cfg(test)]
mod 試験 {
    use super::*;

    fn 聞いた(部屋: Option<&str>) -> FromDesk {
        crate::desk::聞いた_部屋で("相手", "こんにちは", 部屋.map(str::to_owned))
    }

    fn 選んだ(席: &[&str]) -> 選び {
        選び::選んだ(席.iter().map(|s| (*s).to_owned()).collect())
    }

    #[test]
    fn 行の無いルームは_全部の席に渡す() {
        let 棚 = 棚::default();
        assert!(棚.渡すか(&聞いた(Some("ROOMA")), Some("見積 のエージェント")));
        assert!(棚.渡すか(&聞いた(Some("ROOMA")), None));
    }

    #[test]
    fn 選んだルームでは_選んだ席にだけ渡す() {
        let mut 棚 = 棚::default();
        棚.置く("ROOMA", 選んだ(&["見積 のエージェント"]));
        assert!(棚.渡すか(&聞いた(Some("ROOMA")), Some("見積 のエージェント")));
        assert!(!棚.渡すか(&聞いた(Some("ROOMA")), Some("別のお客さん のエージェント")));
        assert!(
            !棚.渡すか(&聞いた(Some("ROOMA")), None),
            "名乗る前の席には渡さない"
        );
        assert!(棚.渡すか(&聞いた(Some("ROOMB")), Some("別のお客さん のエージェント")));
    }

    #[test]
    fn 誰も選ばないルームは_どの席にも渡さず_ルームの付かない行は渡す() {
        let mut 棚 = 棚::default();
        棚.置く("ROOMA", 選んだ(&[]));
        assert!(!棚.渡すか(&聞いた(Some("ROOMA")), Some("見積 のエージェント")));
        assert!(棚.渡すか(&聞いた(None), Some("見積 のエージェント")));
    }

    #[test]
    fn 組と使い道の知らせも_ルームで分ける() {
        let mut 棚 = 棚::default();
        棚.置く("ROOMA", 選んだ(&[]));
        let 使い道 = FromDesk::使い道が変わった {
            部屋: "ROOMA".to_owned(),
            文: "見積の相談".to_owned(),
        };
        let 組 = FromDesk::組が変わった {
            部屋: "ROOMA".to_owned(),
            組: Vec::new(),
        };
        assert!(!棚.渡すか(&使い道, Some("見積 のエージェント")));
        assert!(!棚.渡すか(&組, Some("見積 のエージェント")));
    }

    #[test]
    fn 控えを読めなかったら_どの席にもルームの行を渡さない() {
        let 棚 = 棚 {
            読めなかった: true,
            ..棚::default()
        };
        assert!(!棚.渡すか(&聞いた(Some("ROOMA")), Some("見積 のエージェント")));
        assert!(!棚.連れて入っているか("ROOMA", "見積 のエージェント"));
        assert!(棚.渡すか(&聞いた(None), Some("見積 のエージェント")));
    }

    #[test]
    fn 全部に戻すと_また全部の席に渡す() {
        let mut 棚 = 棚::default();
        棚.置く("ROOMA", 選んだ(&[]));
        棚.置く("ROOMA", 選び::全部);
        assert!(棚.渡すか(&聞いた(Some("ROOMA")), Some("見積 のエージェント")));
    }
}
