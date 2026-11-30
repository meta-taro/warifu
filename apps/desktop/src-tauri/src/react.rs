//! **発言への反応**（0.1.63）。
//!
//! 「ありがとうございます」「承知しました」などを、決まった組（`warifu_desk::反応の組`）から
//! 発言に付ける・外す。人は画面の押し所から、エージェントは `chat_react` から付ける。
//!
//! - 指すのは行の印（`Notice::文字の印`）だけ。**本文は運ばない**
//! - 付けた人は網の差出人の鍵（と札）で決まる。**外せるのは自分の反応だけ**（ほかの鍵の分を外す形が無い）
//! - 1 人 1 発言 1 種類につき 1 つ。送った側の時計（ミリ秒）で、同じか古い知らせを捨てる
//!   （直接と主催ごしの 2 本の道で届く・付ける → 外すの順が入れ替わっても後のほうが勝つ）
//! - この機械のエージェントへは、`割符` からの 1 行（「反応: …」）で知らせる。**起こさない**
//!   （口の側が「反応:」の行を知らせに数えない）。いまの集まりは `chat_status` で見る

use std::collections::BTreeMap;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_meeting::{MeetingId, Notice};

use crate::Bridge;

/// 画面へ「反応が変わった」を渡す出来事。
pub(crate) const EVENT_REACT: &str = "warifu://react";

/// 覚えておく反応の数。**溜め込む所にしない**（超えたら古い部屋・行から落とす）。
const 覚える数: usize = 4096;

/// 誰の・どの行の・どの種の反応か。`(部屋, 行の印, 差出人の鍵, 札, 種)`。札は人なら空。
type 反応の鍵 = (String, [u8; 32], [u8; 32], String, String);

/// その反応のいま。
#[derive(Debug, Clone, PartialEq, Eq)]
struct 反応のいま {
    付いている: bool,
    ミリ秒: u64,
    /// 見せる名（届いたときの名）。
    名: String,
}

/// **反応の棚。**純粋な部分（試験はここを見る）。
#[derive(Debug, Default)]
pub(crate) struct 棚 {
    並び: BTreeMap<反応の鍵, 反応のいま>,
}

/// 1 つの反応の知らせ（棚に当てる形）。
#[derive(Debug, Clone)]
pub(crate) struct 一つ<'a> {
    pub 部屋: MeetingId,
    pub 行: [u8; 32],
    pub from: PublicKey,
    pub 札: Option<&'a str>,
    pub 種: &'a str,
    pub 付ける: bool,
    pub ミリ秒: u64,
    pub 名: &'a str,
}

impl 棚 {
    /// **当てる。**いまの様子が変わったら `true`。
    ///
    /// 同じか古い時刻の知らせは捨てる（2 本目の道・遅れて着いた古い分）。
    /// まだ無い反応を外す知らせも、時刻だけは控える（後から古い「付ける」が着いても付けない）。
    pub(crate) fn 当てる(&mut self, 知: &一つ<'_>) -> bool {
        let 鍵 = (
            知.部屋.to_string(),
            知.行,
            知.from.to_bytes(),
            知.札.unwrap_or_default().to_owned(),
            知.種.to_owned(),
        );
        let 前 = self.並び.get(&鍵).cloned();
        if let Some(前) = &前
            && 知.ミリ秒 <= 前.ミリ秒
        {
            return false;
        }
        self.並び.insert(
            鍵,
            反応のいま {
                付いている: 知.付ける,
                ミリ秒: 知.ミリ秒,
                名: 知.名.to_owned(),
            },
        );
        while self.並び.len() > 覚える数 {
            let 古い = self.並び.keys().next().cloned().expect("空でない");
            self.並び.remove(&古い);
        }
        前.map_or(知.付ける, |前| 前.付いている != 知.付ける)
    }

    /// その行に、いま付いている反応。**組の順**に、種ごとに付けた人の名を並べる。
    #[must_use]
    pub(crate) fn 並べる(
        &self,
        部屋: MeetingId,
        行: &[u8; 32],
    ) -> Vec<(&'static str, Vec<String>)> {
        let 部屋 = 部屋.to_string();
        warifu_desk::反応の組
            .iter()
            .filter_map(|(種, _)| {
                // **付けた順に並べる**（先に付けた人が先）
                let mut 付けた: Vec<&反応のいま> = self
                    .並び
                    .iter()
                    .filter(|((m, l, _, _, k), いま)| {
                        *m == 部屋 && l == 行 && k == 種 && いま.付いている
                    })
                    .map(|(_, いま)| いま)
                    .collect();
                付けた.sort_by_key(|いま| いま.ミリ秒);
                let 名たち: Vec<String> = 付けた.iter().map(|いま| いま.名.clone()).collect();
                (!名たち.is_empty()).then_some((*種, 名たち))
            })
            .collect()
    }

    /// この機械の鍵・札で、その種が付いているか（画面の押し所で付けるか外すかを決める）。
    #[must_use]
    pub(crate) fn 付いているか(
        &self,
        部屋: MeetingId,
        行: &[u8; 32],
        from: &PublicKey,
        札: Option<&str>,
        種: &str,
    ) -> bool {
        let 鍵 = (
            部屋.to_string(),
            *行,
            from.to_bytes(),
            札.unwrap_or_default().to_owned(),
            種.to_owned(),
        );
        self.並び.get(&鍵).is_some_and(|いま| いま.付いている)
    }
}

/// **エージェントに見せる 1 行**（「承知しました 2〔A・B〕」）。
#[must_use]
pub(crate) fn 並びの言い方(並び: &[(&'static str, Vec<String>)]) -> Vec<String> {
    並び
        .iter()
        .map(|(種, 名たち)| {
            format!(
                "{} {}〔{}〕",
                warifu_desk::反応の言い方(種).unwrap_or(種),
                名たち.len(),
                名たち.join("・")
            )
        })
        .collect()
}

/// **この機械のエージェントへの知らせの 1 行。**番号はこの機械の `chat_read` の番号。
#[must_use]
pub(crate) fn 知らせの文(
    名: &str, 番号: Option<u64>, 種: &str, 付ける: bool
) -> String {
    let どれ = 番号.map_or_else(
        || "この機械に残っていない発言".to_owned(),
        |n| format!("#{n}"),
    );
    let 言い方 = warifu_desk::反応の言い方(種).unwrap_or(種);
    let した = if 付ける {
        "付けました"
    } else {
        "外しました"
    };
    format!("反応: {名} が {どれ} に「{言い方}」を{した}")
}

static 控え: Mutex<棚> = Mutex::new(棚 {
    並び: BTreeMap::new(),
});

fn 棚で<T>(f: impl FnOnce(&mut 棚) -> T) -> T {
    f(&mut 控え.lock().expect("毒されていない"))
}

fn いまのミリ秒() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// 画面へ渡す形。`(部屋, 行の印, 誰, 誰の印, 種, 付けた, この機械の人か)`。
type 画面への形 = (String, String, String, String, String, bool, bool);

/// 画面へ渡し、この機械のエージェントへ 1 行で知らせる。
fn 知らせる(app: &AppHandle, 知: &一つ<'_>, 自分の人か: bool, 席へ: bool) {
    let 誰の印 = format!(
        "{}:{}",
        crate::key_to_string(知.from),
        知.札.unwrap_or_default()
    );
    let 形: 画面への形 = (
        知.部屋.to_string(),
        crate::ack::印を字に(&知.行),
        知.名.to_owned(),
        誰の印,
        知.種.to_owned(),
        知.付ける,
        自分の人か,
    );
    let _ = app.emit(EVENT_REACT, 形);
    if !席へ {
        return;
    }
    let 番号 = crate::reply::棚で(|棚| 棚.印の番号(知.部屋, &知.行));
    let 文 = 知らせの文(知.名, 番号, 知.種, 知.付ける);
    crate::desk::配る(
        &app.state::<Bridge>(),
        crate::desk::聞いた_部屋で("割符", &文, Some(知.部屋.to_string())),
    );
}

/// **この機械から付ける・外す。**棚に当て、画面へ渡し、その部屋の面々へ送る。渡せた人数を返す。
///
/// `話し手` が `None` なら人（画面の押し所）、`Some` ならこの機械のエージェント。
/// 人が付けたときだけ、この機械のエージェントへ知らせる（エージェントは自分で付けたことを知っている）。
pub(crate) async fn 送る(
    app: &AppHandle,
    部屋: MeetingId,
    行: [u8; 32],
    話し手: Option<String>,
    種: &str,
    付ける: bool,
) -> usize {
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    let 名 = crate::presence::見せる名(&自分, 話し手.as_deref());
    let ミリ秒 = いまのミリ秒();
    let 知 = 一つ {
        部屋,
        行,
        from: 自分,
        札: 話し手.as_deref(),
        種,
        付ける,
        ミリ秒,
        名: &名,
    };
    if 棚で(|棚| 棚.当てる(&知)) {
        知らせる(app, &知, 話し手.is_none(), 話し手.is_none());
    }
    let 知らせ = Notice::反応 {
        meeting: 部屋,
        from: 自分,
        話し手: 話し手.clone(),
        行,
        種: 種.to_owned(),
        付ける,
        ミリ秒,
    };
    let 面々 = crate::そのルームの面々(&bridge.conferences, &bridge.outbound, 部屋, 自分).await;
    let mut 渡せた = 0;
    for (_, 線) in &面々 {
        if let Some(tx) = 線
            && tx.try_send(知らせ.clone()).is_ok()
        {
            渡せた += 1;
        }
    }
    記録!(
        "反応: {}（{種}・{}）を {}/{} 人へ（部屋 {}）",
        印の頭(&行),
        if 付ける { "付けた" } else { "外した" },
        渡せた,
        面々.len(),
        crate::短く(&部屋.to_string())
    );
    渡せた
}

/// この機械の人が、その種をいま付けているか（画面の押し所が付けるか外すかを決める）。
pub(crate) fn 人が付けているか(
    app: &AppHandle,
    部屋: MeetingId,
    行: &[u8; 32],
    種: &str,
) -> bool {
    let 自分 = app.state::<Bridge>().device.public_key();
    棚で(|棚| 棚.付いているか(部屋, 行, &自分, None, 種))
}

/// **相手から反応が届いた。**棚に当て、画面とこの機械のエージェントへ渡し、主催ならほかの面々へ配る。
///
/// 差出人の確かめ（主催ごしの分だけ通す）は、呼ぶ側が会話の発言と同じ規則で済ませてある。
/// **知らない種は、画面に出さずに記録へ 1 行**（新しい版の種）。主催なら、それでも配る。
pub(crate) async fn 届いた(
    app: &AppHandle, 線の相手: PublicKey, 知らせ: &Notice, 主催だ: bool
) {
    let Notice::反応 {
        meeting,
        from,
        話し手,
        行,
        種,
        付ける,
        ミリ秒,
    } = 知らせ
    else {
        return;
    };
    let 変わった = if warifu_desk::知っている反応か(種) {
        let 名 = crate::presence::見せる名(from, 話し手.as_deref());
        let 知 = 一つ {
            部屋: *meeting,
            行: *行,
            from: *from,
            札: 話し手.as_deref(),
            種,
            付ける: *付ける,
            ミリ秒: *ミリ秒,
            名: &名,
        };
        let 変わった = 棚で(|棚| 棚.当てる(&知));
        if 変わった {
            記録!("受信: 反応（{}・{種}）", 印の頭(行));
            知らせる(app, &知, false, true);
        }
        変わった
    } else {
        記録!("受信: 知らない反応の種（{種}）。画面には出さない");
        true
    };
    if !主催だ || !変わった {
        return;
    }
    // **主催は、ほかの面々へそのまま配る**（差出人は書き換えない・D48）
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    let 面々 =
        crate::そのルームの面々(&bridge.conferences, &bridge.outbound, *meeting, 自分).await;
    for (鍵, 線) in 面々 {
        if 鍵 == 線の相手 || 鍵 == *from {
            continue;
        }
        if let Some(tx) = 線 {
            let _ = tx.try_send(知らせ.clone());
        }
    }
}

/// **エージェントが付けた・外した**（机の `反応`）。`id` はこの機械の `chat_read` の番号。
pub(crate) async fn 席から(
    app: &AppHandle,
    名札: Option<String>,
    id: u64,
    種: &str,
    外す: bool,
) -> warifu_desk::FromDesk {
    let Some(名札) = 名札 else {
        return warifu_desk::FromDesk::Denied {
            why: "先に名乗ってください（--as か、起動した場所）".to_owned(),
        };
    };
    let Some((部屋, 行)) = crate::reply::棚で(|棚| 棚.番号の行(id)) else {
        return warifu_desk::FromDesk::Denied {
            why: format!(
                "#{id} の発言はこの機械に残っていないので、反応を付けられません（部屋の発言の番号を chat_read で確かめてください）"
            ),
        };
    };
    let 渡した = 送る(app, 部屋, 行, Some(名札), 種, !外す).await;
    warifu_desk::FromDesk::反応した {
        id,
        種: 種.to_owned(),
        付いている: !外す,
        渡した,
    }
}

/// **その発言に付いている反応**（机の `反応を見る`）。
pub(crate) fn 並びを返す(id: u64) -> warifu_desk::FromDesk {
    let 並び = crate::reply::棚で(|棚| 棚.番号の行(id))
        .map(|(部屋, 行)| 棚で(|棚| 並びの言い方(&棚.並べる(部屋, &行))))
        .unwrap_or_default();
    warifu_desk::FromDesk::反応たち { id, 並び }
}

fn 印の頭(印: &[u8; 32]) -> String {
    crate::ack::印を字に(印)[..8].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 鍵(seed: u8) -> PublicKey {
        warifu_core::Seed::from_bytes([seed; 32])
            .profile("Personal")
            .device("PC")
            .public_key()
    }

    fn 知<'a>(
        部屋: MeetingId,
        from: PublicKey,
        札: Option<&'a str>,
        種: &'a str,
        付ける: bool,
        ミリ秒: u64,
        名: &'a str,
    ) -> 一つ<'a> {
        一つ {
            部屋,
            行: [7; 32],
            from,
            札,
            種,
            付ける,
            ミリ秒,
            名,
        }
    }

    #[test]
    fn 付けると並び_外すと消える() {
        let a = MeetingId::generate();
        let mut 棚 = 棚::default();
        assert!(棚.当てる(&知(a, 鍵(1), None, "ok", true, 10, "A")));
        assert!(棚.当てる(&知(a, 鍵(2), Some("席"), "ok", true, 11, "B（席）")));
        assert_eq!(
            棚.並べる(a, &[7; 32]),
            vec![("ok", vec!["A".to_owned(), "B（席）".to_owned()])]
        );
        assert!(棚.当てる(&知(a, 鍵(1), None, "ok", false, 12, "A")));
        assert_eq!(
            棚.並べる(a, &[7; 32]),
            vec![("ok", vec!["B（席）".to_owned()])]
        );
    }

    #[test]
    fn 二本目の道と_古い知らせは捨てる() {
        let a = MeetingId::generate();
        let mut 棚 = 棚::default();
        assert!(棚.当てる(&知(a, 鍵(1), None, "ok", true, 10, "A")));
        // 主催ごしに同じものがもう一度
        assert!(!棚.当てる(&知(a, 鍵(1), None, "ok", true, 10, "A")));
        // 外したあとで、遅れた「付ける」が着いても付けない
        assert!(棚.当てる(&知(a, 鍵(1), None, "ok", false, 20, "A")));
        assert!(!棚.当てる(&知(a, 鍵(1), None, "ok", true, 15, "A")));
        assert!(棚.並べる(a, &[7; 32]).is_empty());
    }

    #[test]
    fn 同じ人でも_種と札と部屋が違えば別の反応() {
        let (a, b) = (MeetingId::generate(), MeetingId::generate());
        let mut 棚 = 棚::default();
        棚.当てる(&知(a, 鍵(1), None, "ok", true, 1, "A"));
        棚.当てる(&知(a, 鍵(1), None, "thanks", true, 1, "A"));
        棚.当てる(&知(a, 鍵(1), Some("席"), "ok", true, 1, "A（席）"));
        棚.当てる(&知(b, 鍵(1), None, "done", true, 1, "A"));
        // 組の順（thanks → ok）に並ぶ。別の部屋の分は混ざらない
        assert_eq!(
            棚.並べる(a, &[7; 32]),
            vec![
                ("thanks", vec!["A".to_owned()]),
                ("ok", vec!["A".to_owned(), "A（席）".to_owned()])
            ]
        );
        assert!(棚.付いているか(a, &[7; 32], &鍵(1), None, "ok"));
        assert!(!棚.付いているか(a, &[7; 32], &鍵(1), None, "done"));
    }

    #[test]
    fn まだ無い反応を外す知らせは_変わったと言わない() {
        let a = MeetingId::generate();
        let mut 棚 = 棚::default();
        assert!(!棚.当てる(&知(a, 鍵(1), None, "ok", false, 5, "A")));
        assert!(
            !棚.当てる(&知(a, 鍵(1), None, "ok", true, 4, "A")),
            "古い付けるは通さない"
        );
    }

    #[test]
    fn エージェントへの言い方() {
        assert_eq!(
            並びの言い方(&[("ok", vec!["A".to_owned(), "B".to_owned()])]),
            vec!["承知しました 2〔A・B〕".to_owned()]
        );
        assert_eq!(
            知らせの文("山田さん", Some(4984), "will_check", true),
            "反応: 山田さん が #4984 に「確認します」を付けました"
        );
        assert!(知らせの文("山田さん", None, "ok", false).contains("この機械に残っていない発言"));
    }
}
