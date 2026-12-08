//! **部屋の使い道**（0.1.69）。掲示板のスレッドの 1 番目の書き込みのように、部屋ごとに決まりを書いておく。
//!
//! この部屋で何を話すか・話さないか、誰が何の役で居るか、報告はどの部屋へ出すか。
//! 席が書く前に読めば、別の部屋へ書く・関係の無い話を流す、が減る。
//!
//! ```text
//!   主催（人が画面で・席が room_describe で） ── Notice::部屋の使い道 ──► ほかの人
//!   新しく入った人 ◄── 主催が、いまの使い道を渡す
//! ```
//!
//! **書けるのは主催だけ。**受け取る側は、主催から直に来たものだけを受ける
//! （ゲストが書き換えると、ほかの人の席の振る舞いを変えられてしまう）。
//! 主催も客も、居る部屋の使い道を置き場所（`room-purposes.tsv`）に控える。部屋を畳むと消す。
//! 古い版（〜0.1.68）の機械は知らせを読み飛ばす（その機械には出ない）。

use std::collections::HashMap;

use tauri::{AppHandle, Emitter as _, Manager as _, State};
use warifu_core::PublicKey;
use warifu_desk::FromDesk;
use warifu_meeting::{MeetingId, Notice};

use crate::{Answer, Bridge, 短く};

/// 使い道が届いた・変わったことを画面へ知らせる（ルーム id・文。空なら外した）。
pub const EVENT_ROOM_PURPOSE: &str = "warifu://room-purpose";

/// **届いた使い道を受け取るか。**そのルームの主催から直に来たものだけ。
///
/// 主催を覚えていない（自分が建てた）ルームへ、他人が送ってきたものは捨てる。
#[must_use]
pub fn 受け取るか(経路の相手: PublicKey, 主催: Option<PublicKey>) -> bool {
    主催 == Some(経路の相手)
}

/// **書けるか**（主催か）。覚えていない部屋は、自分が建てたもの（`ルームの並び` と同じ読み方）。
#[must_use]
pub fn 書けるか(自分: PublicKey, 主催: Option<PublicKey>) -> bool {
    主催.is_none_or(|主催| 主催 == 自分)
}

/// **送る形に揃える**。CRLF・CR を改行に直し、行末と全体の前後の空白を落とす。
///
/// 画面の欄（Windows）から CR が混ざると、会議の層の検め（改行のほかの制御文字を通さない）で落ちるため。
#[must_use]
pub fn 揃える(文: &str) -> String {
    let 改行 = 文.replace("\r\n", "\n").replace('\r', "\n");
    let 行: Vec<&str> = 改行.lines().map(str::trim_end).collect();
    行.join("\n").trim().to_owned()
}

/// 控えてある使い道（ルーム id → 文）。
pub fn 控え() -> HashMap<String, String> {
    match warifu_vault::Vault::default_location().and_then(|v| v.room_purposes()) {
        Ok(並び) => 並び.into_iter().collect(),
        Err(e) => {
            // **握り潰さない。**読めなければ使い道が出ない（席が別の部屋へ書きうる）ので、記録に残す
            記録!("部屋の使い道を読めませんでした: {e}");
            HashMap::new()
        }
    }
}

/// そのルームの使い道。無ければ空。
pub fn 文(id: &str) -> String {
    控え().remove(id).unwrap_or_default()
}

/// **控えて、画面とこの機械の席（`使い道も聞く` と言った口）へ知らせる。**
fn 控えて知らせる(app: &AppHandle, id: &str, 文: &str) {
    if let Err(e) =
        warifu_vault::Vault::default_location().and_then(|v| v.save_room_purpose(id, 文))
    {
        // **握り潰さない。**書けなければ、次の起動で使い道が消える
        記録!("部屋の使い道を書けませんでした: {e}");
    }
    let _ = app.emit(EVENT_ROOM_PURPOSE, (id.to_owned(), 文.to_owned()));
    crate::desk::配る(
        &app.state::<Bridge>(),
        FromDesk::使い道が変わった {
            部屋: id.to_owned(),
            文: 文.to_owned(),
        },
    );
}

/// 画面が起き上がったときに読む、**ルームごとの使い道**。
#[tauri::command]
pub fn room_purposes() -> HashMap<String, String> {
    控え()
}

/// **主催の人が画面で使い道を書いた。**主催でなければ断る。
#[tauri::command]
pub async fn set_room_purpose(app: AppHandle, id: String, text: String) -> Answer<String> {
    let meeting = id
        .parse::<MeetingId>()
        .map_err(|_| format!("部屋の id が読めません（{id}）"))?;
    Ok(書く(&app, meeting, &text).await?)
}

/// **使い道を書く**（画面と口の両方の道）。主催でなければ断る。揃えた文を返す（空なら外した）。
///
/// # Errors
/// 主催でない・形が悪い（長すぎる・制御文字）。
pub async fn 書く(app: &AppHandle, meeting: MeetingId, 文: &str) -> Result<String, String> {
    let bridge: State<'_, Bridge> = app.state::<Bridge>();
    let me = bridge.device.public_key();
    let 主催 = bridge.主催たち.lock().await.get(&meeting).copied();
    if !書けるか(me, 主催) {
        return Err(
            "部屋の使い道を書けるのは、その部屋の主催だけです（主催に頼んでください）".into(),
        );
    }
    let 文 = 揃える(文);
    warifu_desk::使い道を検める(&文).map_err(|e| format!("使い道を書けません: {e}"))?;
    let notice = Notice::部屋の使い道 {
        meeting,
        文: 文.clone(),
    };
    // **組めないものは、送る前に断る**（会議の層の上限と検め）
    notice
        .to_intent()
        .map_err(|e| format!("使い道を組めませんでした: {e}"))?;
    let id = meeting.to_string();
    控えて知らせる(app, &id, &文);
    let 送り先 =
        crate::そのルームの相手(&bridge.conferences, &bridge.outbound, meeting, me).await;
    記録!(
        "部屋の使い道: {} 人へ渡します（ルーム {}・{} 文字）",
        送り先.len(),
        短く(&id),
        文.chars().count()
    );
    // 届かない相手が居ても止めない（詰まった線は諦める・0.1.63）
    crate::desk::添え物を配る(&送り先, &notice).await;
    Ok(文)
}

/// **使い道が届いた。**主催からのものだけを控えて、画面と席へ出す。
pub fn 届いた(
    app: &AppHandle,
    meeting: MeetingId,
    経路の相手: PublicKey,
    主催: Option<PublicKey>,
    文: &str,
) {
    if !受け取るか(経路の相手, 主催) {
        記録!(
            "部屋の使い道を捨てました（主催 {} からではない）",
            短く(&crate::key_to_string(経路の相手))
        );
        return;
    }
    let id = meeting.to_string();
    記録!(
        "部屋の使い道が届きました（ルーム {}・{} 文字）",
        短く(&id),
        文.chars().count()
    );
    控えて知らせる(app, &id, 文);
}

/// **新しく入った人へ、いまの使い道を渡す。**主催が、名前を渡すのと同じ瞬間に呼ぶ。
///
/// 空でも渡す（前に別の使い道で居た人の控えを、外したことに揃えるため）。
pub async fn 新入りへ渡す(bridge: &Bridge, 相手: PublicKey, meeting: MeetingId) {
    let 文 = 文(&meeting.to_string());
    let tx = bridge.outbound.lock().await.get(&相手.to_bytes()).cloned();
    let Some(tx) = tx else {
        return;
    };
    crate::desk::線へ渡す(&tx, Notice::部屋の使い道 { meeting, 文 }).await;
}

/// **部屋を畳んだ。**その部屋の使い道を消す（使わない控えを持ち続けない）。
pub fn 畳む(部屋: &str) {
    if let Err(e) =
        warifu_vault::Vault::default_location().and_then(|v| v.save_room_purpose(部屋, ""))
    {
        記録!("部屋の使い道を消せませんでした: {e}");
    }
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
    fn 主催から直に来たものだけを受け取る() {
        assert!(受け取るか(鍵(9), Some(鍵(9))));
        assert!(
            !受け取るか(鍵(2), Some(鍵(9))),
            "ゲストが書いたものは捨てる"
        );
        assert!(
            !受け取るか(鍵(2), None),
            "自分が建てた部屋へ他人が送ったものは捨てる"
        );
    }

    #[test]
    fn 書けるのは主催だけ_覚えていない部屋は自分が建てたもの() {
        assert!(書けるか(鍵(1), None));
        assert!(書けるか(鍵(1), Some(鍵(1))));
        assert!(!書けるか(鍵(1), Some(鍵(9))));
    }

    #[test]
    fn 改行を揃え_行末と前後の空白を落とす() {
        assert_eq!(
            揃える("  - 朝の報告はここへ  \r\n- お客の名前は書かない\r\r\n"),
            "- 朝の報告はここへ\n- お客の名前は書かない"
        );
        assert_eq!(揃える(" \n "), "");
        assert!(warifu_desk::使い道を検める(&揃える("a\r\nb")).is_ok());
    }
}
