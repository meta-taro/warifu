//! **ルームの印を、居る人みんなで持つ**（0.1.76）。アイコン・色・番号。
//!
//! ルームが多いと、左の一覧でどれも同じ形に見え、見分けられなかった。
//! 0.1.69 の印は機械ごとだったので、人どうしで「青のルーム」と言っても通じなかった。
//!
//! ```text
//!   決めた人 ── Notice::ルームの印 ──► 主催 ── 配り直す ──► ほかの人
//!   新しく入った人 ◄── 主催が、いまの印を渡す
//! ```
//!
//! ルームの名前（`room_name`）と同じく、**誰が決めてもよい。いちばん新しいものが勝つ。**
//! 誰も決めていないルームは、id から決まる元の形（[`元の形`]）で出す。どの機械でも同じ形になる
//! （画面の `room-look.ts` の `ひとりでに` と同じ数え方。試験で同じ答えを見る）。

use std::collections::HashMap;

use serde::Serialize;
use tauri::{AppHandle, Emitter as _};
use warifu_core::PublicKey;
// 選べるアイコンと色（画面と同じ並び）。エージェントの口（`room_look`）と同じものを使う
use warifu_desk::{印のアイコン as アイコンたち, 印の色 as 色たち};
use warifu_meeting::{MeetingId, Notice};
use warifu_vault::ルームの印;

use crate::{Answer, Bridge, key_to_string, 短く};

/// 印が届いた・変わったことを画面へ知らせる（ルーム id・印）。
pub const EVENT_ROOM_LOOK: &str = "warifu://room-look";

/// 画面へ渡す印（空は「決めていない」）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LookRow {
    /// アイコンの名。
    pub icon: String,
    /// 色の名（`none` は色なし）。
    pub color: String,
    /// 番号。
    pub number: String,
}

impl From<ルームの印> for LookRow {
    fn from(印: ルームの印) -> Self {
        Self {
            icon: 印.アイコン,
            color: 印.色,
            number: 印.番号,
        }
    }
}

/// id から 32 ビットの数を作る（FNV-1a）。画面と同じ数え方。
fn 数にする(id: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in id.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// **誰も決めていないルームの形**（アイコン・色）。どの機械でも同じになる。
#[must_use]
pub fn 元の形(id: &str) -> (&'static str, &'static str) {
    let h = 数にする(id) as usize;
    (
        アイコンたち[h % アイコンたち.len()].0,
        色たち[(h / アイコンたち.len()) % 色たち.len()].0,
    )
}

/// **エージェントが口で言える印**（`room_list`）。決めていない所は元の形で埋める。
#[must_use]
pub fn 言い方(id: &str, 印: Option<&ルームの印>) -> String {
    let (元のアイコン, 元の色) = 元の形(id);
    let 選んだ = |v: Option<&String>, 元: &'static str| {
        v.filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| 元.to_owned())
    };
    let アイコン = 選んだ(印.map(|i| &i.アイコン), 元のアイコン);
    let 色 = 選んだ(印.map(|i| &i.色), 元の色);
    let 色の言い方 = if 色 == "none" {
        "色なし".to_owned()
    } else {
        色たち
            .iter()
            .find(|(n, _)| *n == 色)
            .map_or(色.clone(), |(_, j)| (*j).to_owned())
    };
    let アイコンの言い方 = アイコンたち
        .iter()
        .find(|(n, _)| *n == アイコン)
        .map_or(アイコン.clone(), |(_, j)| (*j).to_owned());
    let 番号 = 印.map(|i| i.番号.as_str()).unwrap_or_default();
    if 番号.is_empty() {
        format!("{色の言い方}・{アイコンの言い方}")
    } else {
        format!("{色の言い方}・{アイコンの言い方}・{番号} 番")
    }
}

/// **届いた印を受け取るか。**`room_name::受け取るか` と同じ決まり。
#[must_use]
pub fn 受け取るか(
    決めた人: PublicKey,
    経路の相手: PublicKey,
    主催: Option<PublicKey>,
) -> bool {
    決めた人 == 経路の相手 || 主催 == Some(経路の相手)
}

/// 控えてある印（ルーム id → 印）。
#[must_use]
pub fn 控え() -> HashMap<String, ルームの印> {
    match warifu_vault::Vault::default_location().and_then(|v| v.room_looks()) {
        Ok(並び) => 並び.into_iter().collect(),
        Err(e) => {
            記録!("ルームの印を読めませんでした: {e}");
            HashMap::new()
        }
    }
}

fn 控える(id: &str, 印: &ルームの印) {
    if let Err(e) = warifu_vault::Vault::default_location().and_then(|v| v.save_room_look(id, 印))
    {
        // **握り潰さない。**書けなければ、次の起動で印が消える
        記録!("ルームの印を書けませんでした: {e}");
    }
}

/// 画面が起き上がったときに読む、**ルームごとの印**。
#[tauri::command]
pub fn room_looks() -> HashMap<String, LookRow> {
    控え().into_iter().map(|(id, 印)| (id, 印.into())).collect()
}

/// **人が印を決めた。**控えて、そのルームの相手へ渡す。3 つとも空なら外す。
///
/// # Errors
/// 組めない形（知らせの検めで止まる）。
pub async fn 決める(bridge: &Bridge, id: &str, 印: ルームの印) -> Answer<()> {
    let meeting = id
        .parse::<MeetingId>()
        .map_err(|_| "ルームの id が読めません".to_owned())?;
    let me = bridge.device.public_key();
    let notice = Notice::ルームの印 {
        meeting,
        from: me,
        アイコン: 印.アイコン.trim().to_owned(),
        色: 印.色.trim().to_owned(),
        番号: 印.番号.trim().to_owned(),
    };
    // **組めないものは、送る前に断る**（長すぎる・使えない字）
    notice.to_intent()?;
    控える(id, &印);
    let 送り先 =
        crate::そのルームの相手(&bridge.conferences, &bridge.outbound, meeting, me).await;
    記録!(
        "ルームの印: {} 人へ渡します（ルーム {}）",
        送り先.len(),
        短く(id)
    );
    // 届かない相手が居ても止めない（詰まった線は諦める・0.1.63）
    crate::desk::添え物を配る(&送り先, &notice).await;
    Ok(())
}

/// **エージェントが印を決める**（0.1.76・`room_look`）。書いた所だけ今の印に重ね、
/// 人が鉛筆のメニューで決めたときと同じ道で配る。画面にも同じ印を出す。返すのは口での言い方。
///
/// # Errors
/// 知らない名・長すぎる番号・組めない形。
pub async fn エージェントが決める(
    app: &AppHandle,
    bridge: &Bridge,
    id: &str,
    書いた: 書いた印<'_>,
) -> Answer<String> {
    let 今 = 控え().remove(id).unwrap_or_default();
    let 印 = 重ねる(今, &書いた)?;
    決める(bridge, id, 印.clone()).await?;
    let _ = app.emit(EVENT_ROOM_LOOK, (id.to_owned(), LookRow::from(印.clone())));
    let 空 = 印 == ルームの印::default();
    Ok(言い方(id, (!空).then_some(&印)))
}

/// エージェントが書いた印（書かない所は `None`）。
#[derive(Debug, Clone, Copy, Default)]
pub struct 書いた印<'a> {
    /// アイコンの名（英語か口で言う名前）。
    pub アイコン: Option<&'a str>,
    /// 色の名（英語か口で言う名前・`none`）。
    pub 色: Option<&'a str>,
    /// 番号（空なら外す）。
    pub 番号: Option<&'a str>,
    /// 3 つとも外して、元の形に戻す。
    pub 元に戻す: bool,
}

/// **今の印に、書いた所だけ重ねる**（純粋・試験で見る）。名は英語の名にそろえる。
///
/// # Errors
/// 知らない名・長すぎる番号。
pub fn 重ねる(
    今: ルームの印, 書いた: &書いた印<'_>
) -> Result<ルームの印, String> {
    if 書いた.元に戻す {
        return Ok(ルームの印::default());
    }
    let mut 次 = 今;
    if let Some(a) = 書いた.アイコン {
        次.アイコン = warifu_desk::アイコンを引く(a)
            .ok_or_else(|| {
                format!(
                    "知らないアイコンです: {a}（選べるのは {}）",
                    warifu_desk::アイコンの一覧()
                )
            })?
            .to_owned();
    }
    if let Some(c) = 書いた.色 {
        次.色 = warifu_desk::色を引く(c)
            .ok_or_else(|| {
                format!(
                    "知らない色です: {c}（選べるのは {}）",
                    warifu_desk::色の一覧()
                )
            })?
            .to_owned();
    }
    if let Some(n) = 書いた.番号 {
        次.番号 = warifu_desk::番号を検める(n)?;
    }
    Ok(次)
}

/// **印が届いた。**受け取るかを決め、控えて、画面へ出す。
///
/// 受け取ったら `true`（主催なら、呼ぶ側がほかの人へ配り直す）。
pub fn 届いた(
    app: &AppHandle,
    meeting: MeetingId,
    決めた人: PublicKey,
    経路の相手: PublicKey,
    主催: Option<PublicKey>,
    印: ルームの印,
) -> bool {
    if !受け取るか(決めた人, 経路の相手, 主催) {
        記録!(
            "ルームの印を捨てました（決めた人と経路の相手 {} が違い、主催でもない）",
            短く(&key_to_string(経路の相手))
        );
        return false;
    }
    let id = meeting.to_string();
    記録!("ルームの印が届きました（ルーム {}）", 短く(&id));
    控える(&id, &印);
    let _ = app.emit(EVENT_ROOM_LOOK, (id, LookRow::from(印)));
    true
}

/// **新しく入った人へ、いまの印を渡す。**主催が、ルームの名前を渡すのと同じ瞬間に呼ぶ。
pub async fn 新入りへ渡す(bridge: &Bridge, 相手: PublicKey, meeting: MeetingId) {
    let Some(印) = 控え().remove(&meeting.to_string()) else {
        return;
    };
    let tx = bridge.outbound.lock().await.get(&相手.to_bytes()).cloned();
    let Some(tx) = tx else {
        return;
    };
    let _ = tx
        .send(Notice::ルームの印 {
            meeting,
            from: bridge.device.public_key(),
            アイコン: 印.アイコン,
            色: 印.色,
            番号: 印.番号,
        })
        .await;
}

/// **部屋を畳んだ。**その部屋の印を消す（使わない控えを持ち続けない）。
pub fn 畳む(部屋: &str) {
    控える(部屋, &ルームの印::default());
}

#[cfg(test)]
mod 試験 {
    use super::*;

    fn 鍵(n: u8) -> PublicKey {
        warifu_core::Seed::from_bytes([n; 32])
            .profile("Personal")
            .device("PC")
            .public_key()
    }

    #[test]
    fn 元の形は画面と同じ数え方で決まる() {
        // 画面の room-look.test.ts と同じ id・同じ答え（どちらかを変えたら両方が落ちる）
        assert_eq!(元の形("NBIW3PA2TUQ52DTJNVXSQOL3G4"), ("image", "green"));
        assert_eq!(元の形("R1"), ("flag", "brown"));
    }

    #[test]
    fn 言い方は決めた所を先に_決めていない所を元の形で埋める() {
        assert_eq!(言い方("R1", None), "茶・旗");
        let 印 = ルームの印 {
            アイコン: String::new(),
            色: "blue".into(),
            番号: "3".into(),
        };
        assert_eq!(言い方("R1", Some(&印)), "青・旗・3 番");
        let 色なし = ルームの印 {
            色: "none".into(),
            ..ルームの印::default()
        };
        assert_eq!(言い方("R1", Some(&色なし)), "色なし・旗");
    }

    #[test]
    fn 書いた所だけ今の印に重ね_元に戻すと3つとも外れる() {
        let 今 = ルームの印 {
            アイコン: "flag".into(),
            色: "red".into(),
            番号: "7".into(),
        };
        let 青だけ = 書いた印 {
            色: Some("青"),
            ..書いた印::default()
        };
        assert_eq!(
            重ねる(今.clone(), &青だけ).unwrap(),
            ルームの印 {
                色: "blue".into(),
                ..今.clone()
            }
        );
        let 番号を外す = 書いた印 {
            番号: Some(""),
            アイコン: Some("Star"),
            ..書いた印::default()
        };
        let 外した = 重ねる(今.clone(), &番号を外す).unwrap();
        assert_eq!(
            (外した.アイコン.as_str(), 外した.番号.as_str()),
            ("star", "")
        );
        let 戻す = 書いた印 {
            元に戻す: true,
            色: Some("青"),
            ..書いた印::default()
        };
        assert_eq!(重ねる(今.clone(), &戻す).unwrap(), ルームの印::default());
        let 紫 = 書いた印 {
            色: Some("紫"),
            ..書いた印::default()
        };
        assert!(重ねる(今, &紫).unwrap_err().contains("青（blue）"));
    }

    #[test]
    fn 主催が配り直したものと本人からのものだけ受け取る() {
        assert!(受け取るか(鍵(1), 鍵(1), Some(鍵(9))));
        assert!(受け取るか(鍵(1), 鍵(9), Some(鍵(9))));
        assert!(!受け取るか(鍵(1), 鍵(2), Some(鍵(9))));
    }
}
