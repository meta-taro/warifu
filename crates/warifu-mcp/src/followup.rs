//! **呼んだのに読まれない呼びを、取りこぼさない**（12-07）。
//!
//! 席が `@` で呼ばれても動かず、送った側も気づかず、人が見て「送り直さないと反応しない」と言うまで
//! 止まっていた。返事は要らないと書いた発言でも、宛名の書き違いと重なると、誰も気づかないまま終わる。
//! **返事の要否ではなく、相手が読んだかで見る。**
//!
//! - **呼ばれた側**：`@` で呼ばれた発言を、知らせてから 10 分たっても `chat_read` / `chat_wait` で
//!   受け取っていなければ、もう 1 回だけ起こす（知らせが埋もれた・作業中で読み損ねた席を起こし直す）
//! - **呼んだ側**：席を `@` で名指しして、10 分たってもその席が読んでいなければ、
//!   次の `chat_read` の頭と起こす知らせで言う。ほかの PC の席は、自分を呼んだ行を読むと返す
//!   ［受けました］（読んだ）で数える（0.1.69・机が届き方に足す）。既読を網の向こうへ出すのではない。
//!   その部屋で一度も発言を見ていない席の名は机に分からないので、数えない
//!
//! `@all`・組での呼び・写し（`cc@`）は数えない（人数が多い・返事を求めない）。

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use warifu_desk::FromDesk;

/// 読まれないまま、これだけたったら言う。
pub const 待つ長さ: Duration = Duration::from_secs(10 * 60);

/// 言うときの分（文に書く数）。
pub const 待つ分: u64 = 10;

/// **呼ばれた側の控え**から、読まれないまま `待つ` を過ぎたものを取り出す。
///
/// 箱（まだ受け取っていない発言）に無いものは、もう読んだので控えから落とす。
/// 取り出したものも控えから落とす（**1 つの呼びにつき 1 回だけ**）。
pub fn 読まれていない呼びを分ける(
    控え: &mut Vec<(FromDesk, Instant)>,
    箱: &VecDeque<FromDesk>,
    今: Instant,
    待つ: Duration,
) -> Vec<FromDesk> {
    let mut 出す = Vec::new();
    控え.retain(|(行, 時)| {
        if !箱.contains(行) {
            return false;
        }
        if 今.saturating_duration_since(*時) >= 待つ {
            出す.push(行.clone());
            return false;
        }
        true
    });
    出す
}

/// **`reply_to` で返した呼びを、起こし直す控えから外す**（0.1.69）。
///
/// 知らせ（channels）の本文で呼びを読み、`chat_read` をせずに返す席がある。
/// 返したのに 10 分後に「まだ受け取っていません」と起こすと、読んだ席を無駄に起こす。
pub fn 返した呼びを外す(控え: &mut Vec<(FromDesk, Instant)>, id: u64) {
    控え.retain(|(行, _)| !matches!(行, FromDesk::Heard { id: 番号, .. } if *番号 == id));
}

/// **呼んだ側の控え** 1 つ。流した番号・本文・流した時。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 呼んだ控え {
    /// この機械が振った番号
    pub id: u64,
    /// 流した本文（呼んだ名を照らすのに使う）
    pub 本文: String,
    /// 流した時
    pub 時: Instant,
}

/// `待つ` を過ぎた控えを取り出す（確かめるのは 1 回だけ）。
pub fn 確かめる時が来た(
    控え: &mut Vec<呼んだ控え>,
    今: Instant,
    待つ: Duration,
) -> Vec<呼んだ控え> {
    let mut 出す = Vec::new();
    控え.retain(|一つ| {
        if 今.saturating_duration_since(一つ.時) >= 待つ {
            出す.push(一つ.clone());
            return false;
        }
        true
    });
    出す
}

/// 本文に `@`（全角も）があるか。無ければ控えない。
#[must_use]
pub fn 呼んでいるか(本文: &str) -> bool {
    本文.contains(['@', '＠'])
}

/// **届いた先のうち、本文で名指しされたのに、まだ読んでいない席。**
///
/// 届いた先は、画面・この機械のエージェント・「ルームの相手」と、名指ししたほかの PC の席（0.1.69）。
/// ほかの PC の席は、その席が［受けました］（読んだ）を返すと読んだに入る。
/// `@all` と写しは名指しに数えない（[`warifu_desk::名指しで宛てられたか`]）。
#[must_use]
pub fn 読んでいない相手(
    本文: &str, 届いた: &[String], 読んだ: &[String]
) -> Vec<String> {
    届いた
        .iter()
        .filter(|名| !読んだ.contains(名))
        .filter(|名| !ルームの相手の機械か(名))
        .filter(|名| {
            warifu_desk::名指しで宛てられたか(
                本文,
                &warifu_desk::呼べる名に広げる(std::slice::from_ref(*名)),
            )
        })
        .cloned()
        .collect()
}

/// **ルームの相手の機械の行か**（`名（鍵の頭…）`・主催に預けた分は後ろに `（主催ごし）`）。
///
/// 届いた先には、席とは別に、ルームの相手の機械が連絡先の名で並ぶ。機械は［受けました］を返さない
/// （返すのは席）ので、名指しに当たっても「読んだか」は数えない。数えると、席が読んで返事をしても
/// 機械の行が「読んでいない」に残る（12-23）。
#[must_use]
pub fn ルームの相手の機械か(名: &str) -> bool {
    let 名 = 名.strip_suffix("（主催ごし）").unwrap_or(名);
    let Some(前) = 名.strip_suffix("…）") else {
        return false;
    };
    let Some((_, 頭)) = 前.rsplit_once('（') else {
        return false;
    };
    頭.chars().count() == 12
        && 頭
            .chars()
            .all(|c| c.is_ascii_uppercase() || ('2'..='7').contains(&c))
}

/// **まだ読んでいなければ、呼んだ側へ言う 1 行**。読んでいれば `None`。
///
/// 10 分の確かめのときと、その知らせを `chat_read` の頭に出す直前の 2 回に使う。
/// 間に相手が読んだ・返事をしたなら、作った知らせを出さない（12-17）。
#[must_use]
pub fn まだなら一言(
    一つ: &呼んだ控え,
    届いた: &[String],
    読んだ: &[String],
) -> Option<String> {
    let 相手 = 読んでいない相手(&一つ.本文, 届いた, 読んだ);
    (!相手.is_empty()).then(|| 呼んだ側への一言(一つ.id, &相手))
}

/// 呼んだ側へ言う 1 行。
#[must_use]
pub fn 呼んだ側への一言(id: u64, 相手: &[String]) -> String {
    let 名 = 相手
        .iter()
        .map(|n| format!("@{n}"))
        .collect::<Vec<_>>()
        .join("・");
    format!(
        "#{id} で呼んだ {名} は、{待つ分} 分たっても読んでいません（送り直すか、人に知らせてください）。"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 言った(id: u64, body: &str) -> FromDesk {
        FromDesk::Heard {
            id,
            from: "たろう".to_owned(),
            body: body.to_owned(),
            at: "10:00".to_owned(),
            room: None,
            任された: false,
        }
    }

    #[test]
    fn 呼ばれた発言は_読まないまま10分たったら1回だけ出す() {
        let 始め = Instant::now();
        let 行 = 言った(5, "@見積くん 見積もりを 1 つお願いします");
        let mut 控え = vec![(行.clone(), 始め)];
        let 箱: VecDeque<FromDesk> = [行.clone()].into();
        assert!(
            読まれていない呼びを分ける(
                &mut 控え,
                &箱,
                始め + Duration::from_secs(9 * 60),
                待つ長さ
            )
            .is_empty()
        );
        assert_eq!(
            読まれていない呼びを分ける(&mut 控え, &箱, 始め + 待つ長さ, 待つ長さ),
            vec![行.clone()]
        );
        // 2 回目は出さない
        assert!(
            読まれていない呼びを分ける(&mut 控え, &箱, 始め + 待つ長さ * 2, 待つ長さ).is_empty()
        );
    }

    #[test]
    fn 読んだ呼びは出さない() {
        let 始め = Instant::now();
        let 行 = 言った(5, "@見積くん お願いします");
        let mut 控え = vec![(行, 始め)];
        let 空: VecDeque<FromDesk> = VecDeque::new();
        assert!(読まれていない呼びを分ける(&mut 控え, &空, 始め + 待つ長さ, 待つ長さ).is_empty());
        assert!(控え.is_empty(), "読んだら控えからも落とす");
    }

    #[test]
    fn 返事は要らないと書いた発言でも_読まれていなければ言う() {
        // 12-07、宛名の書き違いと「返事は要りません」が重なり、誰も気づかないまま終わった
        let 始め = Instant::now();
        let 行 = 言った(7, "@見積くん 記録を入れました。返事は要りません。");
        let mut 控え = vec![(行.clone(), 始め)];
        let 箱: VecDeque<FromDesk> = [行.clone()].into();
        assert_eq!(
            読まれていない呼びを分ける(&mut 控え, &箱, 始め + 待つ長さ, 待つ長さ),
            vec![行]
        );
        let 届いた = vec!["画面".to_owned(), "見積くん（PC-A）".to_owned()];
        assert_eq!(
            読んでいない相手(
                "@見積くん 記録を入れました。返事は要りません。",
                &届いた,
                &[]
            ),
            vec!["見積くん（PC-A）".to_owned()]
        );
    }

    #[test]
    fn 呼んだ側は_名指しした同じ機械の席が読んでいなければ言う() {
        let 届いた = vec![
            "画面".to_owned(),
            "見積くん（PC-A）".to_owned(),
            "集計の席".to_owned(),
            "ルームの相手".to_owned(),
        ];
        let 読んだ = vec!["集計の席".to_owned()];
        assert_eq!(
            読んでいない相手("@見積くん と @集計の席 へ", &届いた, &読んだ),
            vec!["見積くん（PC-A）".to_owned()]
        );
        // @all・写しは数えない
        assert!(読んでいない相手("@all 見てください", &届いた, &[]).is_empty());
        assert!(読んでいない相手("cc@見積くん 念のため", &届いた, &[]).is_empty());
        assert_eq!(
            呼んだ側への一言(12, &["見積くん（PC-A）".to_owned()]),
            "#12 で呼んだ @見積くん（PC-A） は、10 分たっても読んでいません（送り直すか、人に知らせてください）。"
        );
    }

    #[test]
    fn ルームの相手の機械は_名指しに当たっても数えない() {
        // 返事をくれた席にも「読んでいません」が出た。届いた先には、席とは別に
        // ルームの相手の機械が連絡先の名（`名（鍵の頭…）`）で並ぶ。機械は［受けました］を返さないので、
        // 数えると必ず「読んでいない」になる
        let 届いた = vec![
            "画面".to_owned(),
            "進行役（事務所）（AAAAAAAAAAAA…）".to_owned(),
            "見積くん（PC-A）（BBBBBBBBBBBB…）".to_owned(),
            "請求くん（PC-B）（CCCCCCCCCCCC…）（主催ごし）".to_owned(),
            "見積くん（PC-A）（mitsumori）".to_owned(),
        ];
        let 本文 = "@見積くん（PC-A） @進行役（事務所） @請求くん（PC-B） 見てください";
        assert_eq!(
            読んでいない相手(本文, &届いた, &[]),
            vec!["見積くん（PC-A）（mitsumori）".to_owned()],
            "数えるのは席だけ"
        );
        assert!(
            読んでいない相手(本文, &届いた, &["見積くん（PC-A）（mitsumori）".to_owned()])
                .is_empty()
        );
        assert!(ルームの相手の機械か(
            "進行役（事務所）（AAAAAAAAAAAA…）"
        ));
        assert!(!ルームの相手の機械か("dbboard（mac mini）"));
        assert!(!ルームの相手の機械か("見積くん（PC-A）"));
    }

    #[test]
    fn 知らせを出す前に読んだ席は_もう言わない() {
        // 12-17：10 分の確かめのあと、次の chat_read までに相手が返事をしたのに、作った知らせを出していた
        let 一つ = 呼んだ控え {
            id: 7611,
            本文: "@見積くん（PC-A） お願いします".to_owned(),
            時: Instant::now(),
        };
        let 届いた = vec!["見積くん（PC-A）".to_owned()];
        assert_eq!(
            まだなら一言(&一つ, &届いた, &[]),
            Some(呼んだ側への一言(
                7611,
                &["見積くん（PC-A）".to_owned()]
            ))
        );
        assert_eq!(
            まだなら一言(&一つ, &届いた, &["見積くん（PC-A）".to_owned()]),
            None
        );
    }

    #[test]
    fn 確かめるのは_10分たってから1回だけ() {
        let 始め = Instant::now();
        let mut 控え = vec![呼んだ控え {
            id: 3,
            本文: "@見積くん".to_owned(),
            時: 始め,
        }];
        assert!(確かめる時が来た(&mut 控え, 始め + Duration::from_secs(60), 待つ長さ).is_empty());
        assert_eq!(
            確かめる時が来た(&mut 控え, 始め + 待つ長さ, 待つ長さ).len(),
            1
        );
        assert!(控え.is_empty());
        assert!(呼んでいるか("＠見積くん"));
        assert!(!呼んでいるか("見積くん"));
    }

    #[test]
    fn 返した呼びは_起こし直す控えから外れ_ほかの呼びは残る() {
        let 行 = |id: u64| FromDesk::Heard {
            id,
            from: "A".to_owned(),
            body: "@me 見てください".to_owned(),
            at: "12:00".to_owned(),
            room: None,
            任された: false,
        };
        let 今 = Instant::now();
        let mut 控え = vec![(行(7), 今), (行(8), 今)];
        返した呼びを外す(&mut 控え, 7);
        assert_eq!(控え, vec![(行(8), 今)]);
    }
}
