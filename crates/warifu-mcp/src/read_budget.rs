//! **一度に読む量を区切る**（12-07・`chat_read` / `chat_wait`）。
//!
//! 離れているあいだに発言が百件単位でたまり、つなぎ直すと切れていた分も届くので、
//! 読むと一度に十万字を超えて返り、エージェントが読み切れなかった（使っている席が何度も踏んだ）。
//!
//! - **自分宛て**（`@名前`・組での呼び・写し・遅れて来た「流した」返り）を先に選ぶ
//! - 残りは**新しい順に**、件数と字数の上限まで
//! - 選ばなかった分は**捨てずに残す**（次に読むと続きが出る）。捨てるのは頼まれたときだけ
//! - 返すときは届いた順に並べ直す（会話の順を崩さない）
//!
//! ここは判断だけを持つ（箱には触らない）。

use warifu_desk::FromDesk;

/// 件数を指さないときに、自分宛てでない発言を新しい順に何件まで出すか。
pub const 既定の件数: usize = 50;

/// 1 回に返す字数のおおよその上限（自分宛ても含めて）。
///
/// 道具の返りが長すぎると、エージェントの側で切られて読めなくなる（十万字で切られていた）。
pub const 上限の字数: usize = 20_000;

/// 読み方（`chat_read` の引数）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 読み方 {
    /// 自分宛てだけを読む。ほかは残す。
    pub 宛てだけ: bool,
    /// 自分宛てでない発言を、新しい順に何件まで。`None` は [`既定の件数`]。
    pub 件数: Option<usize>,
    /// 選ばなかった分を捨てる（もう読まない）。
    pub 残りを捨てる: bool,
}

/// 選んだ結果。
#[derive(Debug, Default)]
pub struct 選んだ {
    /// 返すもの（届いた順）。
    pub 出す: Vec<FromDesk>,
    /// 残すもの（届いた順）。箱の頭へ戻す。
    pub 残す: Vec<FromDesk>,
    /// 残したうち、自分宛ての数（字数の上限で出せなかった分）。
    pub 残した宛て: usize,
}

/// **選ぶ。**`宛てか` は自分宛てかを、`字数` は 1 件を並べたときの長さを返す。
#[must_use]
pub fn 選ぶ(
    出た: Vec<FromDesk>,
    読み方: &読み方,
    宛てか: &dyn Fn(&FromDesk) -> bool,
    字数: &dyn Fn(&FromDesk) -> usize,
) -> 選んだ {
    let 宛て: Vec<bool> = 出た.iter().map(宛てか).collect();
    let 長さ: Vec<usize> = 出た.iter().map(字数).collect();
    let mut 選ぶか = vec![false; 出た.len()];
    let mut 使った字 = 0usize;

    // 1. 自分宛てを新しい順に。**1 件は必ず出す**（長くても、何も返らないよりよい）
    for i in (0..出た.len()).rev().filter(|&i| 宛て[i]) {
        if 使った字 > 0 && 使った字 + 長さ[i] > 上限の字数 {
            break;
        }
        選ぶか[i] = true;
        使った字 += 長さ[i];
    }
    // 2. 自分宛てでないものを新しい順に、件数と字数の上限まで
    if !読み方.宛てだけ {
        let 件数 = 読み方.件数.unwrap_or(既定の件数);
        for (数, i) in (0..出た.len()).rev().filter(|&i| !宛て[i]).enumerate() {
            if 数 >= 件数 || (使った字 > 0 && 使った字 + 長さ[i] > 上限の字数) {
                break;
            }
            選ぶか[i] = true;
            使った字 += 長さ[i];
        }
    }

    let mut 結果 = 選んだ::default();
    for (i, 一つ) in 出た.into_iter().enumerate() {
        if 選ぶか[i] {
            結果.出す.push(一つ);
        } else if !読み方.残りを捨てる {
            if 宛て[i] {
                結果.残した宛て += 1;
            }
            結果.残す.push(一つ);
        }
    }
    結果
}

/// **読んだと告げてよい番号**（D76・「ここまで読んだ」の形）。
///
/// 出したものの最大の番号。ただし残したものより古い番号は告げない
/// （「まで」で告げると、残した古い発言まで読んだことになる）。
#[must_use]
pub fn 読んだと言える番号(選んだ: &選んだ) -> Option<u64> {
    let 番号 = |一つ: &FromDesk| match 一つ {
        FromDesk::Heard { id, .. } if *id > 0 => Some(*id),
        _ => None,
    };
    let 出した = 選んだ.出す.iter().filter_map(番号).max()?;
    match 選んだ.残す.iter().filter_map(番号).min() {
        Some(残した) if 残した <= 出した => 残した.checked_sub(1).filter(|&n| n > 0),
        _ => Some(出した),
    }
}

/// 残したことを言う一言。何も残していなければ空。
#[must_use]
pub fn 残りの一言(選んだ: &選んだ, 読み方: &読み方) -> String {
    // **番号の無い行（机の見出し「ここまで、つなぎ直す前の未読」など）は数えない**（12-09）。
    // 数えると「残り 4 件」と言って、次に 3 件しか出なかった
    let 数 = 選んだ
        .残す
        .iter()
        .filter(|一つ| !matches!(一つ, FromDesk::Heard { id: 0, from, .. } if from == "割符"))
        .count();
    if 数 == 0 {
        return String::new();
    }
    let 宛てでない = 数 - 選んだ.残した宛て;
    let mut 文 = format!("\n（まだ読んでいない発言が {数} 件残っています");
    if 選んだ.残した宛て > 0 {
        文.push_str(&format!("。うちあなた宛ては {} 件", 選んだ.残した宛て));
    }
    文.push('。');
    if 読み方.宛てだけ && 宛てでない > 0 {
        文.push_str("自分宛てでない分は残してあります。");
    }
    文.push_str(
        "もう一度 chat_read を呼ぶと続きが出ます（古い分は届いた順）。\
         要らなければ chat_read に discard_rest: true を付けると、残りを捨てて読み終えます）",
    );
    文
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 発言(id: u64, body: &str) -> FromDesk {
        FromDesk::Heard {
            id,
            from: "席".to_owned(),
            body: body.to_owned(),
            at: "10:00".to_owned(),
            room: None,
            任された: false,
        }
    }
    fn 宛てか(一つ: &FromDesk) -> bool {
        matches!(一つ, FromDesk::Heard { body, .. } if body.contains("@私"))
    }
    fn 十字(_: &FromDesk) -> usize {
        10
    }
    fn 番号たち(並び: &[FromDesk]) -> Vec<u64> {
        並び
            .iter()
            .filter_map(|一つ| match 一つ {
                FromDesk::Heard { id, .. } => Some(*id),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn 多いときは新しい分を件数まで出し_古い分は残す() {
        let 出た: Vec<_> = (1..=120).map(|n| 発言(n, "雑談")).collect();
        let 選 = 選ぶ(出た, &読み方::default(), &宛てか, &十字);
        assert_eq!(選.出す.len(), 既定の件数);
        assert_eq!(
            番号たち(&選.出す)[0],
            71,
            "新しい 50 件（届いた順に並べ直す）"
        );
        assert_eq!(選.残す.len(), 70);
        assert_eq!(番号たち(&選.残す)[0], 1);
    }

    #[test]
    fn 自分宛ては件数に関わらず先に出す() {
        let mut 出た: Vec<_> = (1..=100).map(|n| 発言(n, "雑談")).collect();
        出た[2] = 発言(3, "@私 古い頼み");
        let 選 = 選ぶ(
            出た,
            &読み方 {
                件数: Some(5),
                ..読み方::default()
            },
            &宛てか,
            &十字,
        );
        assert_eq!(番号たち(&選.出す), vec![3, 96, 97, 98, 99, 100]);
        assert_eq!(選.残した宛て, 0);
    }

    #[test]
    fn 自分宛てだけなら_ほかは残す() {
        let 出た = vec![発言(1, "雑談"), 発言(2, "@私 頼み"), 発言(3, "雑談")];
        let 読み = 読み方 {
            宛てだけ: true,
            ..読み方::default()
        };
        let 選 = 選ぶ(出た, &読み, &宛てか, &十字);
        assert_eq!(番号たち(&選.出す), vec![2]);
        assert_eq!(番号たち(&選.残す), vec![1, 3]);
        assert!(残りの一言(&選, &読み).contains("自分宛てでない分は残してあります"));
    }

    #[test]
    fn 字数の上限で切るが_1件は必ず出す() {
        let 長い = |_: &FromDesk| 上限の字数 * 2;
        let 出た = vec![発言(1, "@私 長い"), 発言(2, "@私 長い")];
        let 選 = 選ぶ(出た, &読み方::default(), &宛てか, &長い);
        assert_eq!(番号たち(&選.出す), vec![2]);
        assert_eq!(選.残した宛て, 1);
        assert!(残りの一言(&選, &読み方::default()).contains("うちあなた宛ては 1 件"));
    }

    #[test]
    fn 残りを捨てると頼めば_残さない() {
        let 出た: Vec<_> = (1..=80).map(|n| 発言(n, "雑談")).collect();
        let 読み = 読み方 {
            残りを捨てる: true,
            ..読み方::default()
        };
        let 選 = 選ぶ(出た, &読み, &宛てか, &十字);
        assert!(選.残す.is_empty());
        assert_eq!(残りの一言(&選, &読み), "");
        assert_eq!(読んだと言える番号(&選), Some(80));
    }

    #[test]
    fn 残した古い発言まで読んだとは告げない() {
        let 出た: Vec<_> = (1..=60).map(|n| 発言(n, "雑談")).collect();
        let 選 = 選ぶ(出た, &読み方::default(), &宛てか, &十字);
        // 11〜60 を出し、1〜10 を残した。「60 まで読んだ」と告げると 1〜10 も読んだことになる
        assert_eq!(読んだと言える番号(&選), None);
        let 出た: Vec<_> = (1..=3).map(|n| 発言(n, "雑談")).collect();
        let 選 = 選ぶ(出た, &読み方::default(), &宛てか, &十字);
        assert_eq!(読んだと言える番号(&選), Some(3));
    }

    #[test]
    fn 残りの数に_割符の見出しの行は入れない() {
        let 見出し = FromDesk::Heard {
            id: 0,
            from: "割符".to_owned(),
            body: "（ここまで、つなぎ直す前の未読）".to_owned(),
            at: "10:00".to_owned(),
            room: None,
            任された: false,
        };
        let 選んだ = 選んだ {
            出す: vec![発言(9, "新しい")],
            残す: vec![発言(1, "a"), 発言(2, "b"), 発言(3, "c"), 見出し],
            残した宛て: 0,
        };
        let 文 = 残りの一言(&選んだ, &読み方::default());
        assert!(文.contains("3 件残っています"), "{文}");
    }

    #[test]
    fn 少なければ全部出して何も言わない() {
        let 出た = vec![発言(1, "雑談"), 発言(2, "@私 頼み")];
        let 選 = 選ぶ(出た, &読み方::default(), &宛てか, &十字);
        assert_eq!(選.出す.len(), 2);
        assert_eq!(残りの一言(&選, &読み方::default()), "");
    }
}
