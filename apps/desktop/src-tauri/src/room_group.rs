//! **部屋の組を、居る人みんなで持つ**（0.1.67・`@男子` のような組での呼び）。
//!
//! クラスの部屋で `@男子` `@女子` と呼びたい（メーリングリストの宛名のように）。
//! 組は名前と、入れた**呼び名**（席の名札・人の名乗り）の並び。呼ばれたかの見分けは `@名前` と同じ規則で、
//! 呼ばれる側の機械が自分の名で照らす（`warifu_desk::組で呼ばれる名`）。
//!
//! ```text
//!   決めた人 ── Notice::部屋の組 ──► 主催 ── 配り直す ──► ほかの人
//!   新しく入った人 ◄── 主催が、いまの組を全部渡す
//! ```
//!
//! ルームの名前（`room_name`）と同じく、**誰が決めてもよい。いちばん新しいものが勝つ。**面々が空なら組を消す。
//! 主催も客も、居る部屋の組を置き場所（`room-groups.tsv`）に控える。立ち上げ直しても消えない。
//! 部屋を畳むと、その部屋の組も消す。

use std::collections::HashMap;

use serde::Serialize;
use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_desk::{FromDesk, 組の行};
use warifu_meeting::{MeetingId, Notice};

use crate::{Bridge, key_to_string, 短く};

/// 組が届いた・変わったことを画面へ知らせる（ルーム id・その部屋の組の全部）。
pub const EVENT_ROOM_GROUPS: &str = "warifu://room-groups";

/// 画面へ渡す組の 1 つ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupRow {
    /// 組の名前（`@` のあとに打つ）。
    pub name: String,
    /// 入れた呼び名。
    pub members: Vec<String>,
}

/// **届いた組を受け取るか。**`room_name::受け取るか` と同じ決まり ——
/// 決めた本人から直に来たもの、またはそのルームの主催が配り直したものだけ。
#[must_use]
pub fn 受け取るか(
    決めた人: PublicKey,
    経路の相手: PublicKey,
    主催: Option<PublicKey>,
) -> bool {
    決めた人 == 経路の相手 || 主催 == Some(経路の相手)
}

/// その部屋の組（名前の順）。読めなければ空（記録には残す）。
#[must_use]
pub fn 組たち(部屋: &str) -> Vec<(String, Vec<String>)> {
    match warifu_vault::Vault::default_location().and_then(|v| v.room_groups_of(部屋)) {
        Ok(組) => 組,
        Err(e) => {
            記録!("部屋の組を読めませんでした: {e}");
            Vec::new()
        }
    }
}

/// その部屋の組の名前（呼ぶ側が「居ない相手」と取り違えないための見分けに使う）。決まった組も入れる。
#[must_use]
pub fn 組の名前たち(部屋: &str) -> Vec<String> {
    let mut 名: Vec<String> = 組たち(部屋).into_iter().map(|(n, _)| n).collect();
    名.extend(
        warifu_desk::エージェントの呼び
            .iter()
            .chain(warifu_desk::人の呼び.iter())
            .map(|n| (*n).to_owned()),
    );
    名
}

/// その席（名札）が、その部屋で呼ばれうる名前（名札を広げたものに、入っている組と `@エージェント`）。
#[must_use]
pub fn 席の呼ばれる名(名札: &str, 部屋: Option<&str>) -> Vec<String> {
    let 名 = [名札.to_owned()];
    let mut 呼ばれる名 = warifu_desk::呼べる名に広げる(&名);
    let 組 = 部屋.map(組たち).unwrap_or_default();
    呼ばれる名.extend(warifu_desk::組で呼ばれる名(&名, &組, true));
    呼ばれる名
}

/// 机の口へ渡す形にする。
#[must_use]
pub fn 机の行(組: &[(String, Vec<String>)]) -> Vec<組の行> {
    組.iter()
        .map(|(名前, 面々)| 組の行 {
            名前: 名前.clone(),
            面々: 面々.clone(),
        })
        .collect()
}

/// 画面が起き上がったときに読む、**ルームごとの組**（ルーム id → 組）。
#[tauri::command]
pub fn room_groups() -> HashMap<String, Vec<GroupRow>> {
    let 行たち = warifu_vault::Vault::default_location()
        .and_then(|v| v.room_groups())
        .unwrap_or_else(|e| {
            記録!("部屋の組を読めませんでした: {e}");
            Vec::new()
        });
    let mut 棚: HashMap<String, Vec<GroupRow>> = HashMap::new();
    for (部屋, name, members) in 行たち {
        棚.entry(部屋).or_default().push(GroupRow { name, members });
    }
    for 並び in 棚.values_mut() {
        並び.sort_by(|a, b| a.name.cmp(&b.name));
    }
    棚
}

/// **控えて、画面とこの機械の席へ知らせる。**
fn 控えて知らせる(app: &AppHandle, 部屋: &str, 名前: &str, 面々: &[String]) {
    if let Err(e) =
        warifu_vault::Vault::default_location().and_then(|v| v.save_room_group(部屋, 名前, 面々))
    {
        // **握り潰さない。**書けなければ、次の起動で組が消える
        記録!("部屋の組を書けませんでした: {e}");
    }
    知らせる(app, 部屋);
}

/// いまの組を、画面とこの機械の席（`組も聞く` と言った口）へ知らせる。
fn 知らせる(app: &AppHandle, 部屋: &str) {
    let 組 = 組たち(部屋);
    let 行: Vec<GroupRow> = 組
        .iter()
        .map(|(name, members)| GroupRow {
            name: name.clone(),
            members: members.clone(),
        })
        .collect();
    let _ = app.emit(EVENT_ROOM_GROUPS, (部屋.to_owned(), 行));
    crate::desk::配る(
        &app.state::<Bridge>(),
        FromDesk::組が変わった {
            部屋: 部屋.to_owned(),
            組: 机の行(&組),
        },
    );
}

/// **人かエージェントが組を決めた。**控えて、そのルームの相手へ渡す。面々が空なら消す。
///
/// # Errors
/// 組めない形（知らせの検めで止まる）。
pub async fn 決める(
    app: &AppHandle,
    meeting: MeetingId,
    名前: &str,
    面々: &[String],
) -> Result<(), String> {
    let bridge = app.state::<Bridge>();
    let me = bridge.device.public_key();
    let notice = Notice::部屋の組 {
        meeting,
        from: me,
        名前: 名前.trim().to_owned(),
        面々: 面々.iter().map(|m| m.trim().to_owned()).collect(),
    };
    // **組めないものは、送る前に断る**（長すぎる・改行を含む）
    notice
        .to_intent()
        .map_err(|e| format!("組を組めませんでした: {e}"))?;
    控えて知らせる(app, &meeting.to_string(), 名前.trim(), 面々);
    let 送り先 =
        crate::そのルームの相手(&bridge.conferences, &bridge.outbound, meeting, me).await;
    記録!(
        "部屋の組: {} 人へ渡します（ルーム {}・{} 人の組）",
        送り先.len(),
        短く(&meeting.to_string()),
        面々.len()
    );
    // 届かない相手が居ても止めない（詰まった線は諦める・0.1.63）
    crate::desk::添え物を配る(&送り先, &notice).await;
    Ok(())
}

/// **組が届いた。**受け取るかを決め、控えて、画面と席へ出す。
///
/// 受け取ったら `true`（主催なら、呼ぶ側がほかの人へ配り直す）。
pub fn 届いた(
    app: &AppHandle,
    meeting: MeetingId,
    決めた人: PublicKey,
    経路の相手: PublicKey,
    主催: Option<PublicKey>,
    名前: &str,
    面々: &[String],
) -> bool {
    if !受け取るか(決めた人, 経路の相手, 主催) {
        記録!(
            "部屋の組を捨てました（決めた人と経路の相手 {} が違い、主催でもない）",
            短く(&key_to_string(経路の相手))
        );
        return false;
    }
    記録!(
        "部屋の組が届きました（ルーム {}・{} 人の組）",
        短く(&meeting.to_string()),
        面々.len()
    );
    控えて知らせる(app, &meeting.to_string(), 名前, 面々);
    true
}

/// **新しく入った人へ、いまの組を全部渡す。**主催が、ルームの名前を渡すのと同じ瞬間に呼ぶ。
pub async fn 新入りへ渡す(bridge: &Bridge, 相手: PublicKey, meeting: MeetingId) {
    let 組 = 組たち(&meeting.to_string());
    if 組.is_empty() {
        return;
    }
    let tx = bridge.outbound.lock().await.get(&相手.to_bytes()).cloned();
    let Some(tx) = tx else {
        return;
    };
    for (名前, 面々) in 組 {
        let _ = tx
            .send(Notice::部屋の組 {
                meeting,
                from: bridge.device.public_key(),
                名前,
                面々,
            })
            .await;
    }
}

/// **部屋を畳んだ。**その部屋の組を消す（使わない控えを持ち続けない）。
pub fn 畳む(部屋: &str) {
    if let Err(e) = warifu_vault::Vault::default_location().and_then(|v| v.forget_room_groups(部屋))
    {
        記録!("部屋の組を消せませんでした: {e}");
    }
}

/// 部屋の顔ぶれの 1 人（組に入れられる相手）。鍵が分かれば鍵、呼び名。
pub type 顔ぶれ = (Option<String>, String);

/// **組に入れる呼び名を、部屋の顔ぶれと照らして決める**（純粋・0.1.67）。
///
/// - 鍵の頭（8 文字以上）で指したら、その相手の呼び名に置き換える（呼ばれたかは名で見分けるので）
/// - 呼び名なら、顔ぶれの名を広げたもの（`dbboard（mac mini）` → `dbboard`・`mac mini`）のどれかに当たれば、打ったとおり入れる
/// - 当たらない名があれば、全部並べて断る（この部屋で呼べる名も添える）
///
/// # Errors
/// 顔ぶれに無い名・名の分からない鍵があったとき（人が読む訳）。
pub fn 呼び名を決める(
    指定: &[String], 顔ぶれ: &[顔ぶれ]
) -> Result<Vec<String>, String> {
    let mut 決めた: Vec<String> = Vec::new();
    let mut 知らない: Vec<String> = Vec::new();
    for m in 指定 {
        let m = m.trim();
        if m.is_empty() {
            continue;
        }
        let 鍵で = (m.len() >= 8)
            .then(|| {
                顔ぶれ
                    .iter()
                    .find(|(鍵, _)| 鍵.as_deref().is_some_and(|k| k.starts_with(m)))
            })
            .flatten();
        let 名 = if let Some((_, 名)) = 鍵で {
            Some(名.clone())
        } else {
            let 小 = m.to_ascii_lowercase();
            顔ぶれ
                .iter()
                .any(|(_, 名)| {
                    warifu_desk::呼べる名に広げる(std::slice::from_ref(名))
                        .iter()
                        .any(|n| n.to_ascii_lowercase() == 小)
                })
                .then(|| m.to_owned())
        };
        match 名 {
            Some(名) if !決めた.contains(&名) => 決めた.push(名),
            Some(_) => {}
            None => 知らない.push(m.to_owned()),
        }
    }
    if 知らない.is_empty() {
        return Ok(決めた);
    }
    let mut 呼べる: Vec<&str> = 顔ぶれ.iter().map(|(_, n)| n.as_str()).collect();
    呼べる.sort_unstable();
    呼べる.dedup();
    Err(format!(
        "この部屋の顔ぶれに無い名前です: {}（この部屋で呼べる名: {}）。席の名札か人の名乗りで指してください",
        知らない.join("・"),
        if 呼べる.is_empty() {
            "まだ分かりません".to_owned()
        } else {
            呼べる.join("・")
        }
    ))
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
    fn 決めた本人か主催が配り直したものだけ受け取る() {
        assert!(受け取るか(鍵(1), 鍵(1), Some(鍵(9))));
        assert!(受け取るか(鍵(1), 鍵(9), Some(鍵(9))));
        assert!(!受け取るか(鍵(1), 鍵(2), Some(鍵(9))));
        assert!(!受け取るか(鍵(1), 鍵(2), None));
    }

    fn 顔(鍵: Option<&str>, 名: &str) -> 顔ぶれ {
        (鍵.map(str::to_owned), 名.to_owned())
    }

    #[test]
    fn 組に入れる名は_顔ぶれの名か広げた名か鍵の頭で指せる() {
        let 顔ぶれ = [
            顔(Some("ABCDEFGHIJKLMNOP"), "たろう"),
            顔(None, "dbboard（mac mini）"),
            顔(Some("QRSTUVWXYZ234567"), "はなこ"),
        ];
        let 決めた = 呼び名を決める(
            &[
                "たろう".to_owned(),
                "dbboard".to_owned(),
                "Mac Mini".to_owned(),
                "QRSTUVWX".to_owned(),
                "たろう".to_owned(),
            ],
            &顔ぶれ,
        )
        .unwrap();
        // 鍵の頭は呼び名に置き換える。同じ名は 1 回だけ
        assert_eq!(決めた, vec!["たろう", "dbboard", "Mac Mini", "はなこ"]);
    }

    #[test]
    fn 顔ぶれに無い名は_全部並べて断り_呼べる名を添える() {
        let 顔ぶれ = [顔(Some("ABCDEFGHIJKLMNOP"), "たろう")];
        let e = 呼び名を決める(&["じろう".to_owned(), "さぶろう".to_owned()], &顔ぶれ).unwrap_err();
        assert!(e.contains("じろう・さぶろう"), "{e}");
        assert!(e.contains("たろう"), "呼べる名を添える: {e}");
        // 短い鍵の頭（8 文字未満）は鍵として読まない
        assert!(呼び名を決める(&["ABCD".to_owned()], &顔ぶれ).is_err());
    }
}
