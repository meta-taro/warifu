//! **部屋の預け物を、ほかの機械へ運ぶ**（0.1.68・第 2 段）。
//!
//! ```text
//!   預けた機械 ──［束］──► 主催 ──［封］──► 対象者の機械（いま居なければ、入ってきたときに）
//!   席の機械 ──［頼み］──► 押せる人の機械 ──［答え］──► 席の機械 ──［記録］──► 預けた人の機械
//! ```
//!
//! 荷は `Notice::預け物`（`宛` の機械へ運ぶ）。束のほかは宛の機械の鍵で封をして署名してあり、
//! 運ぶ主催には開けられない。相手と直に線があれば直に、無ければ主催が運ぶ。主催の前に宛が居なければ、
//! 主催が預かり、その機械が入ってきたときに渡す（預かりは立ち上げ直すと消える。封の束は控えから渡し直す）。
//!
//! **対象者でない機械へは何も送らない**（有ることも漏らさない）。

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Manager as _};
use warifu_core::PublicKey;
use warifu_meeting::{MeetingId, Notice};
use warifu_vault::{RoomSecretBundle, Vault};

use crate::room_secret::{self, OSの置き場, 便};
use crate::{Bridge, key_to_string, 短く};

/// 主催が預かっておく便の数（宛ての機械ごと）。古いものから落とす。
const 預かる数: usize = 64;

/// **主催が預かっている便**（部屋・宛 → 便）。宛の機械が入ってきたときに渡す。
static 預かり: Mutex<Vec<(MeetingId, [u8; 32], Notice)>> = Mutex::new(Vec::new());

/// 「読めますか」の問いの番号と、答えた機械。
static 問いの番号: AtomicU64 = AtomicU64::new(1);
static 読める機械: Mutex<Vec<(u64, String)>> = Mutex::new(Vec::new());

fn 置き場所() -> Option<Vault> {
    Vault::default_location().ok()
}

/// その部屋の主催か（覚えていない部屋は、自分が建てたもの）。
pub(crate) async fn 主催か(bridge: &Bridge, meeting: MeetingId) -> bool {
    let me = bridge.device.public_key();
    bridge
        .主催たち
        .lock()
        .await
        .get(&meeting)
        .is_none_or(|主催| *主催 == me)
}

async fn 主催の鍵(bridge: &Bridge, meeting: MeetingId) -> PublicKey {
    bridge
        .主催たち
        .lock()
        .await
        .get(&meeting)
        .copied()
        .unwrap_or_else(|| bridge.device.public_key())
}

/// **便を宛の機械へ出す。**直に線があれば直に、無ければ主催へ（主催なら預かる）。届けられそうなら `true`。
pub(crate) async fn 出す(bridge: &Bridge, meeting: MeetingId, 宛: PublicKey, 便: &便) -> bool {
    let 知らせ = Notice::預け物 {
        meeting,
        from: bridge.device.public_key(),
        宛,
        荷: 便.荷(),
    };
    運ぶ(bridge, meeting, 宛, 知らせ).await
}

/// 知らせを宛へ運ぶ（出した機械は知らせの `from` のまま）。
async fn 運ぶ(bridge: &Bridge, meeting: MeetingId, 宛: PublicKey, 知らせ: Notice) -> bool {
    let me = bridge.device.public_key();
    if 宛 == me {
        return false;
    }
    let 直 = bridge.outbound.lock().await.get(&宛.to_bytes()).cloned();
    if let Some(tx) = 直 {
        if crate::desk::渡せた数(&[tx], &知らせ).await == 1 {
            return true;
        }
    }
    if 主催か(bridge, meeting).await {
        預かる(meeting, 宛, 知らせ);
        return true;
    }
    let 主催 = 主催の鍵(bridge, meeting).await;
    let 主催へ = bridge.outbound.lock().await.get(&主催.to_bytes()).cloned();
    match 主催へ {
        Some(tx) => crate::desk::渡せた数(&[tx], &知らせ).await == 1,
        None => false,
    }
}

fn 預かる(meeting: MeetingId, 宛: PublicKey, 知らせ: Notice) {
    let Ok(mut 棚) = 預かり.lock() else {
        return;
    };
    棚.push((meeting, 宛.to_bytes(), 知らせ));
    let 数 = 棚
        .iter()
        .filter(|(m, k, _)| *m == meeting && *k == 宛.to_bytes())
        .count();
    if 数 > 預かる数 {
        if let Some(i) = 棚
            .iter()
            .position(|(m, k, _)| *m == meeting && *k == 宛.to_bytes())
        {
            棚.remove(i);
        }
    }
}

/// **束を配る**（預けた機械で、預ける・直す・取り消すのあと）。主催なら対象者へ封を、そうでなければ主催へ束を。
pub(crate) async fn 束を配る(app: &AppHandle, meeting: MeetingId, 束: &RoomSecretBundle) {
    let bridge = app.state::<Bridge>();
    let me = key_to_string(bridge.device.public_key());
    if 主催か(&bridge, meeting).await {
        for (鍵, 封) in 束.seals.iter().filter(|(k, _)| *k != me) {
            封を渡す(&bridge, meeting, 鍵, &束.id, 束.version, 封).await;
        }
        return;
    }
    let 主催 = 主催の鍵(&bridge, meeting).await;
    let 便 = 便::束 {
        id: 束.id.clone(),
        版: 束.version,
        封たち: 束.seals.clone(),
    };
    if !出す(&bridge, meeting, 主催, &便).await {
        記録!(
            "預け物: 主催へ束を渡せませんでした（ルーム {}）",
            短く(&meeting.to_string())
        );
    }
}

async fn 封を渡す(
    bridge: &Bridge, meeting: MeetingId, 鍵: &str, id: &str, 版: u64, 封: &str
) {
    let Ok(宛) = 鍵.parse::<PublicKey>() else {
        return;
    };
    let 便 = 便::封 {
        id: id.to_owned(),
        版,
        封: 封.to_owned(),
    };
    let _ = 出す(bridge, meeting, 宛, &便).await;
}

/// **入ってきた機械へ渡す**（主催が、名前や組を渡すのと同じ瞬間に呼ぶ）。その機械宛ての封と、預かっていた便。
pub(crate) async fn 新入りへ渡す(bridge: &Bridge, 相手: PublicKey, meeting: MeetingId) {
    let 部屋 = meeting.to_string();
    if let Some(v) = 置き場所() {
        for (id, 版, 封) in room_secret::配る封(&v, &部屋, &key_to_string(相手)) {
            封を渡す(bridge, meeting, &key_to_string(相手), &id, 版, &封).await;
        }
    }
    let 渡す: Vec<Notice> = 預かり
        .lock()
        .map(|mut 棚| {
            let (渡す, 残す): (Vec<_>, Vec<_>) = std::mem::take(&mut *棚)
                .into_iter()
                .partition(|(m, k, _)| *m == meeting && *k == 相手.to_bytes());
            *棚 = 残す;
            渡す.into_iter().map(|(_, _, n)| n).collect()
        })
        .unwrap_or_default();
    let tx = bridge.outbound.lock().await.get(&相手.to_bytes()).cloned();
    if let Some(tx) = tx {
        for 知らせ in 渡す {
            let _ = crate::desk::渡せた数(std::slice::from_ref(&tx), &知らせ).await;
        }
    }
}

/// **部屋の機械に「預け物の便を読めますか」と聞く**（宛先の候補を出すとき）。`待つ` だけ待ち、読めると答えた機械を返す。
pub(crate) async fn 読める機械たち(
    bridge: &Bridge,
    meeting: MeetingId,
    鍵たち: &[PublicKey],
    待つ: std::time::Duration,
) -> HashSet<String> {
    let 番号 = 問いの番号.fetch_add(1, Ordering::Relaxed);
    for 鍵 in 鍵たち {
        let _ = 出す(bridge, meeting, *鍵, &便::聞く { 番号 }).await;
    }
    tokio::time::sleep(待つ).await;
    読める機械
        .lock()
        .map(|mut 棚| {
            let (この問い, 残す): (Vec<_>, Vec<_>) = std::mem::take(&mut *棚)
                .into_iter()
                .partition(|(n, _)| *n == 番号);
            *棚 = 残す;
            この問い.into_iter().map(|(_, k)| k).collect()
        })
        .unwrap_or_default()
}

/// **預け物の便が届いた。**宛が自分でなければ、主催なら運ぶ。自分宛てなら開けて扱う。
pub(crate) async fn 届いた(
    app: &AppHandle,
    meeting: MeetingId,
    from: PublicKey,
    経路の相手: PublicKey,
    宛: PublicKey,
    荷: &[u8],
) {
    let bridge = app.state::<Bridge>();
    let me = bridge.device.public_key();
    if !bridge.conferences.lock().await.contains_key(&meeting) {
        記録!("預け物の便を捨てました（居ないルームあて）");
        return;
    }
    if 宛 != me {
        // **主催だけが運ぶ。**荷は開けない。運ぶ先は、その部屋の面々に限る
        if 主催か(&bridge, meeting).await && 面々か(&bridge, meeting, 宛).await {
            let 知らせ = Notice::預け物 {
                meeting,
                from,
                宛,
                荷: 荷.to_vec(),
            };
            let _ = 運ぶ(&bridge, meeting, 宛, 知らせ).await;
        }
        return;
    }
    let Some(便) = 便::読む(荷) else {
        記録!("預け物の便を捨てました（知らない形）");
        return;
    };
    let (Some(v), 身元) = (置き場所(), &bridge.device) else {
        return;
    };
    let 部屋 = meeting.to_string();
    match 便 {
        便::束 { id, 版, 封たち } => {
            // 預けた機械から直に来たものだけ（運ばれてきた束は受けない）
            if from != 経路の相手 || !主催か(&bridge, meeting).await {
                記録!("預け物の束を捨てました（預けた機械から直に来ていない・主催でない）");
                return;
            }
            let 束 = RoomSecretBundle {
                room: 部屋.clone(),
                id: id.clone(),
                version: 版,
                owner: key_to_string(from),
                seals: 封たち,
            };
            match room_secret::主催が束を受ける(
                &v,
                &OSの置き場,
                身元,
                &key_to_string(from),
                &束,
            ) {
                Ok(渡す) => {
                    記録!(
                        "預け物: 束を控え、{} 台へ渡します（ルーム {}）",
                        渡す.len(),
                        短く(&部屋)
                    );
                    for (鍵, 封) in 渡す {
                        if 鍵 != key_to_string(from) {
                            封を渡す(&bridge, meeting, &鍵, &id, 版, &封).await;
                        }
                    }
                    crate::room_secret_ask::変わった(app);
                }
                Err(e) => 記録!("預け物の束を受けませんでした: {e}"),
            }
        }
        便::封 { id, 封, .. } => {
            match room_secret::受け取る(&v, &OSの置き場, 身元, &部屋, &id, &封) {
                Ok(受けた) => {
                    記録!(
                        "預け物: 封を受けました（{受けた:?}・ルーム {}）",
                        短く(&部屋)
                    );
                    if 受けた == room_secret::受けた::消した {
                        crate::room_secret_ask::閉じる(&部屋, &id);
                    }
                    crate::room_secret_ask::変わった(app);
                }
                Err(e) => 記録!("預け物の封を受けませんでした: {e}"),
            }
        }
        便::求める => {
            if 主催か(&bridge, meeting).await && from == 経路の相手 {
                新入りへ渡す(&bridge, from, meeting).await;
            }
        }
        便::聞く { 番号 } => {
            let _ = 出す(&bridge, meeting, from, &便::読める { 番号 }).await;
        }
        便::読める { 番号 } => {
            if let Ok(mut 棚) = 読める機械.lock() {
                棚.push((番号, key_to_string(from)));
            }
        }
        便::頼み { 封 } => {
            crate::room_secret_ask::ほかの機械から頼まれた(app, meeting, from, &封)
        }
        便::答え { 封 } => crate::room_secret_ask::ほかの機械から答えた(app, &封),
        // **パスワード帳**（0.1.69）。ルームは運ぶ道に使うだけ（中身はルームと結び付かない）
        便::ログイン { 封 } => crate::login_give::届いた(app, from, &封),
        便::ログインの答え { 封 } => crate::login_give::答えが届いた(app, &封),
        便::記録 { 封 } => {
            match room_secret::開けて読む::<room_secret::記録の中>(身元, &封) {
                Ok((中, 署名した)) => {
                    if room_secret::記録を受ける(&v, &OSの置き場, 身元, &中, &署名した)
                    {
                        crate::room_secret_ask::変わった(app);
                    }
                }
                Err(e) => 記録!("預け物の記録を受けませんでした: {e}"),
            }
        }
    }
}

async fn 面々か(bridge: &Bridge, meeting: MeetingId, 鍵: PublicKey) -> bool {
    bridge
        .conferences
        .lock()
        .await
        .get(&meeting)
        .is_some_and(|c| c.members().contains(&鍵))
}

/// 候補の機械ごとに「読めるか」を引くための写し（試験で使う形）。
#[must_use]
pub fn 古い機械か(読める: &HashSet<String>, 鍵: &str, この機械: &str) -> bool {
    鍵 != この機械 && !読める.contains(鍵)
}

/// 部屋ごとの預かりの数（試験と記録のため）。
#[must_use]
#[allow(dead_code)]
pub fn 預かりの数() -> HashMap<String, usize> {
    let mut 数 = HashMap::new();
    if let Ok(棚) = 預かり.lock() {
        for (m, _, _) in 棚.iter() {
            *数.entry(m.to_string()).or_insert(0) += 1;
        }
    }
    数
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 読めると答えなかった機械は古い機械として出す() {
        let 読める: HashSet<String> = ["B".to_owned()].into_iter().collect();
        assert!(!古い機械か(&読める, "A", "A"), "この機械は古くない");
        assert!(!古い機械か(&読める, "B", "A"));
        assert!(古い機械か(&読める, "C", "A"));
    }
}
