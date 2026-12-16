//! **切れたゲストどうしの線を、自分で張り直す**（0.1.49）。
//!
//! ```text
//!   主催 ── ゲスト A
//!     └──── ゲスト B        A ↔ B の線は、入ったときに主催の紹介で張るだけ
//! ```
//!
//! 主催と切れたゲストは、帰り道から自分で戻る（`come_back`）。ところが
//! **ゲストどうしの線**が切れても、張り直す者が居なかった。主催とは繋がったままなので
//! 戻る条件に当たらず、10 分後に「戻っていません」と知らせるだけだった（`absence`）。
//! 11-13、1 台から見て 3 台が同時に切れ、人がその機械の割符を立ち上げ直すまで戻らなかった。
//!
//! だから、**名簿に居た相手との線が切れたら、その相手だけを呼び直す。**
//! 道は紹介で呼ぶときと同じ（部屋の合言葉の証しを見せる・`call::部屋の合言葉で呼ぶ`）。
//!
//! - **主催の線は、まずゲストに任せる。**自分が主催の部屋なら、ゲストが帰り道から戻ってくる。
//!   相手が主催なら、`come_back` が戻る。両方から叩くと入り直しが重なる。
//!   ただし**主催は、[`主催が呼び戻す秒`] たっても戻らないゲストを自分から呼び戻す**（0.1.74）。
//!   12-16、ゲストの機械が約 20 時間戻らず、主催の側からは何もできなかった（相手が別の人なら、気づく手も無い）
//! - **両側から同時に叩かない。**鍵の小さい側が先に叩き、大きい側は遅れて叩く
//!   （先の側が叩けない機械でも、遅れた側が張り直せる）
//! - しくじったら間を延ばす（`come_back::次に待つ秒`・上限 10 分）。**諦めない** ——
//!   相手が抜けたら（`Notice::Leave`）やめる

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager as _};
use warifu_core::PublicKey;
use warifu_meeting::MeetingId;

use crate::Bridge;

/// 見直す間。
const 見直す秒: u64 = 15;
/// 切れてから、最初に叩くまで（鍵の小さい側）。**揺れてすぐ戻る線を叩かない。**
pub const 先に叩く秒: u64 = 20;
/// 鍵の大きい側が、最初に叩くまで。先の側の入り直しと重ねない。
pub const 後で叩く秒: u64 = 50;
/// **主催が、戻らないゲストを自分から呼び戻すまで**（0.1.74）。ゲストの帰り道（30 秒から倍に延ばす）が
/// 何度か叩き終わるのを待つ。「戻っていません」を知らせる頃（`absence`・10 分）と同じ。
pub const 主催が呼び戻す秒: u64 = 600;

/// 1 人ぶんの控え。
#[derive(Debug, Clone)]
pub struct 控え {
    /// 切れたときに一緒に居た部屋（主催の部屋は除く前の、ありのまま）。
    pub 部屋たち: Vec<MeetingId>,
    /// 切れた時刻（最初の）。
    pub 切れた時刻: Instant,
    /// 次に叩いてよい時刻。
    pub 次: Instant,
    /// 続けてしくじった回数。
    pub しくじった: u32,
}

/// 切れた相手の帳面。**鍵ごと。**
#[derive(Default)]
pub struct 張り直し帳 {
    棚: HashMap<String, 控え>,
}

impl 張り直し帳 {
    /// 線が切れた。**揺れて何度も切れても、最初の時刻を残す**（部屋は足す）。
    pub fn 切れた(
        &mut self, 鍵: &str, 部屋たち: &[MeetingId], いま: Instant, 先に叩く: bool
    ) {
        let 待つ = Duration::from_secs(if 先に叩く {
            先に叩く秒
        } else {
            後で叩く秒
        });
        let 控え = self.棚.entry(鍵.to_owned()).or_insert_with(|| 控え {
            部屋たち: Vec::new(),
            切れた時刻: いま,
            次: いま + 待つ,
            しくじった: 0,
        });
        for 部屋 in 部屋たち {
            if !控え.部屋たち.contains(部屋) {
                控え.部屋たち.push(*部屋);
            }
        }
    }

    /// 戻ってきた（どちらが叩いたかは問わない）。
    pub fn 戻った(&mut self, 鍵: &str) {
        self.棚.remove(鍵);
    }

    /// **その部屋に戻ってきた**（11-20）。その部屋だけを控えから外し、部屋が残っていなければ控えごと消す。
    ///
    /// 0.1.52 までは、どの部屋に入り直しても控えごと消していた。自分が主催の部屋へ相手が戻ると、
    /// **ゲストどうしで居た別の部屋の張り直しまで消え**、その部屋の名簿から相手が抜けたままになった
    /// （相手の発言だけが届き「名簿に居ない相手から」と出続けた・11-20）。
    pub fn 部屋で戻った(&mut self, 鍵: &str, 部屋: MeetingId) {
        let Some(c) = self.棚.get_mut(鍵) else {
            return;
        };
        c.部屋たち.retain(|r| *r != 部屋);
        if c.部屋たち.is_empty() {
            self.棚.remove(鍵);
        }
    }

    /// 本人が抜けた。**一員でなくなったので、呼ばない。**
    pub fn 抜けた(&mut self, 鍵: &str) {
        self.棚.remove(鍵);
    }

    /// **いま叩く相手**（鍵と部屋たち）。鍵の順に並べる。
    pub fn 叩く頃(&self, いま: Instant) -> Vec<(String, Vec<MeetingId>)> {
        let mut 並び: Vec<_> = self
            .棚
            .iter()
            .filter(|(_, c)| いま >= c.次)
            .map(|(鍵, c)| (鍵.clone(), c.部屋たち.clone()))
            .collect();
        並び.sort_by(|a, b| a.0.cmp(&b.0));
        並び
    }

    /// 叩いたが戻らなかった。間を延ばす。
    pub fn しくじった(&mut self, 鍵: &str, いま: Instant) {
        if let Some(c) = self.棚.get_mut(鍵) {
            c.しくじった = c.しくじった.saturating_add(1);
            c.次 = いま + Duration::from_secs(crate::come_back::次に待つ秒(c.しくじった));
        }
    }

    /// **切れたままの相手**（鍵と切れた時刻）。`room_status` が並べる。
    pub fn 切れたまま(&self) -> Vec<(String, Instant)> {
        let mut 並び: Vec<_> = self
            .棚
            .iter()
            .map(|(鍵, c)| (鍵.clone(), c.切れた時刻))
            .collect();
        並び.sort_by(|a, b| a.0.cmp(&b.0));
        並び
    }

    /// **主催の部屋で戻らないまま、もう待った相手**（0.1.74）。主催が立ち上げ直すと切れた控えは消えるので、
    /// 名簿の控え（入って抜けていない相手）から、戻らなかった相手をここで足す。すぐ呼べるようにする。
    pub fn 戻らないまま(&mut self, 鍵: &str, 部屋: MeetingId, いま: Instant) {
        let 前 = いま
            .checked_sub(Duration::from_secs(主催が呼び戻す秒))
            .unwrap_or(いま);
        let 控え = self.棚.entry(鍵.to_owned()).or_insert_with(|| 控え {
            部屋たち: Vec::new(),
            切れた時刻: 前,
            次: いま,
            しくじった: 0,
        });
        if !控え.部屋たち.contains(&部屋) {
            控え.部屋たち.push(部屋);
        }
    }

    /// 切れてからの秒（控えに無ければ 0）。
    pub fn 切れてからの秒(&self, 鍵: &str, いま: Instant) -> u64 {
        self.棚
            .get(鍵)
            .map_or(0, |c| いま.saturating_duration_since(c.切れた時刻).as_secs())
    }

    /// 次に叩く時刻を決め直す（主催が呼び戻す頃まで待つとき）。
    pub fn 次を決める(&mut self, 鍵: &str, 次: Instant) {
        if let Some(c) = self.棚.get_mut(鍵) {
            c.次 = 次;
        }
    }

    /// **その部屋で切れたままの相手**（鍵と切れた時刻・0.1.74）。画面の「戻っていない人」が並べる。
    pub fn 部屋で切れたまま(&self, 部屋: MeetingId) -> Vec<(String, Instant)> {
        let mut 並び: Vec<_> = self
            .棚
            .iter()
            .filter(|(_, c)| c.部屋たち.contains(&部屋))
            .map(|(鍵, c)| (鍵.clone(), c.切れた時刻))
            .collect();
        並び.sort_by(|a, b| a.0.cmp(&b.0));
        並び
    }

    /// **いますぐ叩く**（エージェントの `room_reconnect`）。間の控えを捨てる。
    pub fn 今すぐにする(&mut self, いま: Instant) -> usize {
        for c in self.棚.values_mut() {
            c.次 = いま;
        }
        self.棚.len()
    }
}

/// **先に叩く側か。**鍵の小さい側が先。
pub fn 先に叩くか(自分: &str, 相手: &str) -> bool {
    自分 < 相手
}

/// **その部屋で、この相手を自分が呼び直すか。**
///
/// - 部屋をもう持っていない …… 呼ばない（抜けた・畳んだ）
/// - 自分が主催 …… [`主催が呼び戻す秒`] まではゲストに任せ、過ぎたら呼び戻す（0.1.74）
/// - 相手が主催 …… 呼ばない（`come_back` が戻る）
pub fn 呼び直すか<K: PartialEq>(
    持っている: bool,
    主催: Option<&K>,
    自分: &K,
    相手: &K,
    切れてからの秒: u64,
) -> bool {
    if !持っている {
        return false;
    }
    // 主催を知らない部屋は、自分が建てた部屋（`主催か` と同じ読み）
    match 主催 {
        None => 切れてからの秒 >= 主催が呼び戻す秒,
        Some(主催) if 主催 == 自分 => 切れてからの秒 >= 主催が呼び戻す秒,
        Some(主催) => 主催 != 相手,
    }
}

static 張り直しの棚: Mutex<Option<張り直し帳>> = Mutex::new(None);

fn 帳を使う<R>(f: impl FnOnce(&mut 張り直し帳) -> R) -> R {
    let mut 中 = 張り直しの棚.lock().expect("毒されていない");
    f(中.get_or_insert_with(張り直し帳::default))
}

/// 線が切れた（名簿に居た部屋たちと一緒に）。
pub fn 切れた(自分: &str, 鍵: &str, 部屋たち: &[MeetingId]) {
    let 先 = 先に叩くか(自分, 鍵);
    帳を使う(|帳| 帳.切れた(鍵, 部屋たち, Instant::now(), 先));
}

/// 戻ってきた。
pub fn 戻った(鍵: &str) {
    帳を使う(|帳| 帳.戻った(鍵));
}

/// その部屋に戻ってきた（ほかの部屋の張り直しは残す）。
pub fn 部屋で戻った(鍵: &str, 部屋: MeetingId) {
    帳を使う(|帳| 帳.部屋で戻った(鍵, 部屋));
}

/// 本人が抜けた。
pub fn 抜けた(鍵: &str) {
    帳を使う(|帳| 帳.抜けた(鍵));
}

/// 切れたままの相手と、切れてからの秒。
pub fn 切れたまま() -> Vec<(String, u64)> {
    let いま = Instant::now();
    帳を使う(|帳| {
        帳.切れたまま()
            .into_iter()
            .map(|(鍵, t)| (鍵, いま.saturating_duration_since(t).as_secs()))
            .collect()
    })
}

/// 主催の部屋で、戻らないまま待った相手を足す（0.1.74・立ち上げ直したあとの猶予が明けたとき）。
pub fn 戻らないまま(鍵: &str, 部屋: MeetingId) {
    帳を使う(|帳| 帳.戻らないまま(鍵, 部屋, Instant::now()));
}

/// その部屋で切れたままの相手と、切れてからの秒（0.1.74・画面の「戻っていない人」）。
pub fn 部屋で切れたまま(部屋: MeetingId) -> Vec<(String, u64)> {
    let いま = Instant::now();
    帳を使う(|帳| {
        帳.部屋で切れたまま(部屋)
            .into_iter()
            .map(|(鍵, t)| (鍵, いま.saturating_duration_since(t).as_secs()))
            .collect()
    })
}

/// **画面の［呼び戻す］**（0.1.74）。主催でも待たずに、いますぐ叩く（主催が呼び戻す頃まで待つのを飛ばす）。
pub fn 人が呼び戻す() -> usize {
    帳を使う(|帳| {
        let いま = Instant::now();
        let 前 = いま
            .checked_sub(Duration::from_secs(主催が呼び戻す秒))
            .unwrap_or(いま);
        for c in 帳.棚.values_mut() {
            c.次 = いま;
            if c.切れた時刻 > 前 {
                c.切れた時刻 = 前;
            }
        }
        帳.棚.len()
    })
}

/// 戻っていない人の 1 行（画面へ渡す形）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 戻っていない人 {
    pub key: String,
    pub 秒: u64,
}

/// **その部屋で戻っていない人**（0.1.74・画面のルームの欄）。
#[tauri::command]
pub fn absent_members(meeting: String) -> Vec<戻っていない人> {
    let Ok(部屋) = meeting.parse::<MeetingId>() else {
        return Vec::new();
    };
    部屋で切れたまま(部屋)
        .into_iter()
        .map(|(key, 秒)| 戻っていない人 { key, 秒 })
        .collect()
}

/// **画面の［呼び戻す］**（0.1.74）。叩くのは見張り（15 秒以内）。
#[tauri::command]
pub fn recall_absent() -> usize {
    let 数 = 人が呼び戻す();
    記録!("張り直し: 人が［呼び戻す］を押しました（{数} 人）");
    数
}

/// いますぐ張り直す。張り直しを待っている相手の数を返す（叩くのは見張り）。
pub fn 今すぐ張り直す() -> usize {
    帳を使う(|帳| 帳.今すぐにする(Instant::now()))
}

/// **見張る。**起動したら 1 本だけ立てる。
pub async fn 見張る(app: AppHandle) {
    loop {
        tokio::time::sleep(Duration::from_secs(見直す秒)).await;
        let 叩く = 帳を使う(|帳| 帳.叩く頃(Instant::now()));
        // **まとめて呼ぶ**（0.1.74）。1 人ずつ待つと、居ない相手の「届きません」の待ちが後ろの相手に乗った
        // （［呼び戻す］で 3 人を呼ぶと、戻れる客が呼ばれるまで 20 秒近くかかった）
        let mut 呼び = tokio::task::JoinSet::new();
        for (鍵, 部屋たち) in 叩く {
            let app = app.clone();
            呼び.spawn(async move { 一人呼ぶ(&app, &鍵, &部屋たち).await });
        }
        while 呼び.join_next().await.is_some() {}
    }
}

async fn 一人呼ぶ(app: &AppHandle, 鍵: &str, 部屋たち: &[MeetingId]) {
    let bridge = app.state::<Bridge>();
    let Ok(相手) = 鍵.parse::<PublicKey>() else {
        抜けた(鍵);
        return;
    };
    let 自分 = bridge.device.public_key();
    let 繋がっている = bridge.outbound.lock().await.contains_key(&相手.to_bytes());
    let 経った = 帳を使う(|帳| 帳.切れてからの秒(鍵, Instant::now()));
    let 呼ぶ部屋 = {
        let 棚 = bridge.conferences.lock().await;
        let 主催たち = bridge.主催たち.lock().await;
        部屋たち
            .iter()
            .find(|部屋| {
                呼び直すか(棚.contains_key(部屋), 主催たち.get(部屋), &自分, &相手, 経った)
                    // **線が繋がっていても、その部屋の名簿に居なければ呼ぶ**（11-20）。
                    // 別の部屋の線で戻ってきただけで、この部屋には戻っていない
                    && !(繋がっている && 名簿に居るか(&棚, 部屋, &相手))
            })
            .copied()
    };
    if 呼ぶ部屋.is_none() && 繋がっている {
        記録!("張り直し: {} はもう繋がっています", crate::短く(鍵));
        戻った(鍵);
        return;
    }
    let Some(部屋) = 呼ぶ部屋 else {
        // **自分が主催の部屋で、まだ呼び戻す頃でない**（0.1.74）。控えは残し、その頃にもう一度見る
        let 主催の部屋を持っている = {
            let 棚 = bridge.conferences.lock().await;
            let 主催たち = bridge.主催たち.lock().await;
            部屋たち.iter().any(|部屋| {
                棚.contains_key(部屋)
                    && crate::roster_sync::主催か(主催たち.get(部屋), &自分)
            })
        };
        if 主催の部屋を持っている && !繋がっている {
            let 残り = 主催が呼び戻す秒.saturating_sub(経った);
            帳を使う(|帳| 帳.次を決める(鍵, Instant::now() + Duration::from_secs(残り.max(1))));
            return;
        }
        // 主催どうしの線か、部屋がもう無い。**こちらからは呼ばない**
        抜けた(鍵);
        return;
    };
    // **紹介で教わった住所が無ければ、連絡帳とルームで会ったときの住所を使う**（0.1.74）。
    // 主催は紹介を受けないので、立ち上げ直したあとは紹介の住所を持っていない
    let 住所 = match bridge.addresses.lock().await.get(&相手.to_bytes()).cloned() {
        Some(住所) => Some(住所),
        None => crate::contacts::住所を引く(相手).ok(),
    };
    let Some(住所) = 住所 else {
        記録!("張り直し: {} の住所を知りません", crate::短く(鍵));
        帳を使う(|帳| 帳.しくじった(鍵, Instant::now()));
        return;
    };
    記録!(
        "張り直し: {} を部屋 {} の証しで呼びます",
        crate::短く(鍵),
        crate::短く(&部屋.to_string())
    );
    match crate::call::部屋の合言葉で呼ぶ(app, &bridge, 相手, &住所, 部屋).await {
        Ok(()) => {
            記録!("張り直し: {} と繋がり直しました", crate::短く(鍵));
            戻った(鍵);
            // **主催が呼び戻したなら、いまの名簿を配る**（0.1.74）。戻った本人にも、ほかの面々にも
            if crate::roster_sync::主催か(bridge.主催たち.lock().await.get(&部屋), &自分) {
                crate::主催が呼び戻した名簿を配る(&bridge, 部屋).await;
            }
        }
        Err(e) => {
            記録!(
                "張り直し: {} に届きません（{}）",
                crate::短く(鍵),
                e.message
            );
            帳を使う(|帳| 帳.しくじった(鍵, Instant::now()));
        }
    }
}

fn 名簿に居るか(
    棚: &HashMap<MeetingId, warifu_app::Conference>,
    部屋: &MeetingId,
    相手: &PublicKey,
) -> bool {
    棚.get(部屋).is_some_and(|c| c.members().contains(相手))
}

#[cfg(test)]
mod 試験 {
    use super::*;

    /// 試験のあいだ同じ値を返す部屋 id（n ごとに 1 つ）。
    fn 部屋(n: usize) -> MeetingId {
        static 棚: std::sync::OnceLock<Vec<MeetingId>> = std::sync::OnceLock::new();
        棚.get_or_init(|| (0..4).map(|_| MeetingId::generate()).collect())[n]
    }

    #[test]
    fn 切れてすぐは叩かず_先の側は20秒で叩く() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, true);
        assert!(帳.叩く頃(t0 + Duration::from_secs(19)).is_empty());
        assert_eq!(
            帳.叩く頃(t0 + Duration::from_secs(先に叩く秒)),
            vec![("B".to_owned(), vec![部屋(1)])]
        );
    }

    #[test]
    fn 後の側は先の側より遅れて叩く() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, false);
        assert!(帳.叩く頃(t0 + Duration::from_secs(先に叩く秒)).is_empty());
        assert_eq!(帳.叩く頃(t0 + Duration::from_secs(後で叩く秒)).len(), 1);
    }

    #[test]
    fn 揺れて何度切れても最初の時刻のままで_部屋は足す() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, true);
        帳.切れた("B", &[部屋(2), 部屋(1)], t0 + Duration::from_secs(15), true);
        let 並び = 帳.叩く頃(t0 + Duration::from_secs(先に叩く秒));
        assert_eq!(並び, vec![("B".to_owned(), vec![部屋(1), 部屋(2)])]);
        assert_eq!(帳.切れたまま()[0].1, t0);
    }

    #[test]
    fn しくじったら間を延ばし_10分で止める() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, true);
        帳.しくじった("B", t0);
        assert!(帳.叩く頃(t0 + Duration::from_secs(59)).is_empty());
        assert_eq!(帳.叩く頃(t0 + Duration::from_secs(60)).len(), 1);
        for _ in 0..20 {
            帳.しくじった("B", t0);
        }
        assert_eq!(帳.叩く頃(t0 + Duration::from_secs(600)).len(), 1);
    }

    #[test]
    fn 戻ったか抜けたら叩かない() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, true);
        帳.切れた("C", &[部屋(1)], t0, true);
        帳.戻った("B");
        帳.抜けた("C");
        assert!(帳.叩く頃(t0 + Duration::from_secs(600)).is_empty());
        assert!(帳.切れたまま().is_empty());
    }

    #[test]
    fn 一つの部屋に戻っても_ほかの部屋の張り直しは残す() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1), 部屋(2)], t0, true);
        帳.部屋で戻った("B", 部屋(1));
        assert_eq!(
            帳.叩く頃(t0 + Duration::from_secs(先に叩く秒)),
            vec![("B".to_owned(), vec![部屋(2)])]
        );
        帳.部屋で戻った("B", 部屋(2));
        assert!(
            帳.切れたまま().is_empty(),
            "全部の部屋に戻ったら控えごと消す"
        );
    }

    #[test]
    fn 今すぐにすると_待ちを捨てて叩く() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, false);
        帳.しくじった("B", t0);
        assert_eq!(帳.今すぐにする(t0 + Duration::from_secs(1)), 1);
        assert_eq!(帳.叩く頃(t0 + Duration::from_secs(1)).len(), 1);
    }

    #[test]
    fn 鍵の小さい側が先に叩く() {
        assert!(先に叩くか("A", "B"));
        assert!(!先に叩くか("B", "A"));
    }

    #[test]
    fn ゲストどうしの線は呼び直し_主催は待ってから呼び戻す() {
        let (主, 甲, 乙) = (1, 2, 3);
        let 待った = 主催が呼び戻す秒;
        // 自分も相手もゲスト
        assert!(呼び直すか(true, Some(&主), &甲, &乙, 0));
        // 自分が主催：まずゲストが帰り道から戻るのを待つ。待っても戻らなければ呼び戻す（0.1.74）
        assert!(!呼び直すか(true, Some(&主), &主, &乙, 待った - 1));
        assert!(呼び直すか(true, Some(&主), &主, &乙, 待った));
        // 相手が主催：come_back が戻る（待っても主催は叩かない）
        assert!(!呼び直すか(true, Some(&主), &甲, &主, 待った));
        // 主催を知らない部屋は自分が建てた部屋（主催と同じ）
        assert!(!呼び直すか(true, None, &甲, &乙, 0));
        assert!(呼び直すか(true, None, &甲, &乙, 待った));
        // 部屋をもう持っていない
        assert!(!呼び直すか(false, Some(&主), &甲, &乙, 待った));
    }

    #[test]
    fn 部屋で切れたままは_その部屋の相手だけを並べる() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now();
        帳.切れた("B", &[部屋(1)], t0, true);
        帳.切れた("C", &[部屋(2)], t0, true);
        let 並び = 帳.部屋で切れたまま(部屋(1));
        assert_eq!(並び.len(), 1);
        assert_eq!(並び[0].0, "B");
    }

    #[test]
    fn 立ち上げ直した主催が足した_戻らない相手は_すぐ叩く頃に入る() {
        let mut 帳 = 張り直し帳::default();
        let t0 = Instant::now() + Duration::from_secs(1000);
        帳.戻らないまま("Z", 部屋(1), t0);
        assert_eq!(帳.叩く頃(t0), vec![("Z".to_owned(), vec![部屋(1)])]);
        assert!(帳.切れてからの秒("Z", t0) >= 主催が呼び戻す秒);
        // しくじったら間を延ばし、諦めない
        帳.しくじった("Z", t0);
        assert!(帳.叩く頃(t0).is_empty());
        assert_eq!(帳.叩く頃(t0 + Duration::from_secs(600)).len(), 1);
    }
}
