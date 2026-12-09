//! **部屋の預け物を、人が画面で扱う・席が頼む**（0.1.68）。
//!
//! - 人：預ける・直す・取り消す（預けた人だけ）、見る（対象者だけ・見た記録が残る）
//! - 席：宛先の席でも、取り出すたびにこの PC の人が押す。押せるのは対象者の人（預けた人か宛先の人）だけで、
//!   主催は対象者でなければ押せない。押した許しはその 1 回の取り出しだけ
//!
//! 値は会話・記録（warifu.log）・ほかの機械へ出さない。席へは頼んだ席の口にだけ返す。
//!
//! **押せる人がほかの機械に居るとき**（第 2 段）は、頼みをその機械へ封をして届け（`room_secret_net`）、
//! 押した答えを受けたら、値はこの機械の写しから出す（値は線に載らない）。いちばん先に来た答えが勝つ。

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_desk::{預け物の行, 預け物の返り};
use warifu_meeting::MeetingId;
use warifu_vault::Vault;

use crate::room_secret::{self, OSの置き場, 中身, 相手, 相手の種};
use crate::{Answer, Bridge, Failure};

/// 画面へ「渡してよいか」の頼みの並びを渡す。
pub const EVENT_ASK: &str = "warifu://room-secret-ask";
/// 画面へ「預け物が変わった」を知らせる（一覧を読み直す）。
pub const EVENT_CHANGED: &str = "warifu://room-secret";

/// 席が頼んで、人の答えを待っている 1 件。**値は持たない。**
#[derive(Debug, Clone, serde::Serialize)]
pub struct 頼み {
    /// 答えるときに指す番号。
    pub 番号: u64,
    /// 部屋の id（全文）。
    pub 部屋: String,
    /// 部屋の名前（無ければ空）。
    pub 部屋の名: String,
    /// 預け物の id。
    #[serde(skip)]
    id: String,
    /// 預け物の名前。
    pub 名前: String,
    /// 何のための値か。
    pub 目的: String,
    /// どの席が頼んだか（名札）。
    pub 席: String,
    /// なぜ要るか（席が書いた）。
    pub 訳: String,
    /// いつ頼んだか（`MM-DD HH:MM`）。
    pub 頼んだ時刻: String,
    /// どの PC の席か（この PC なら空）。
    pub 機械: String,
    /// ほかの機械の席からの頼みなら、答えを返す先。
    #[serde(skip)]
    遠く: Option<遠くの頼み>,
}

/// ほかの機械の席からの頼み（答えを封をして返す先）。
#[derive(Debug, Clone)]
struct 遠くの頼み {
    meeting: MeetingId,
    席の機械: PublicKey,
    番号: u64,
}

/// **頼みと答えの帳**。答えは頼んだ席だけが、1 回だけ取れる（押した許しはその 1 回の取り出しだけ）。
#[derive(Default)]
pub(crate) struct 帳 {
    棚: Vec<頼み>,
    /// 番号 → 頼んだ席・答え。**取ったら消える。**
    答え: BTreeMap<u64, (String, 預け物の返り)>,
    /// この機械の席が、ほかの機械の人の答えを待っている頼み（番号 → 席・部屋・id）。
    遠く: BTreeMap<u64, (String, String, String)>,
}

impl 帳 {
    const fn new() -> Self {
        Self {
            棚: Vec::new(),
            答え: BTreeMap::new(),
            遠く: BTreeMap::new(),
        }
    }
    fn 積む(&mut self, 頼: 頼み) {
        self.棚.push(頼);
    }
    fn 引く(&self, 番号: u64) -> Option<頼み> {
        self.棚.iter().find(|頼| 頼.番号 == 番号).cloned()
    }
    /// 人が答えた。棚から下ろし、頼んだ席への答えを置く（ほかの機械の答えを待つのもやめる）。
    fn 答える(&mut self, 番号: u64, 答え: 預け物の返り) -> Option<頼み> {
        let i = self.棚.iter().position(|頼| 頼.番号 == 番号)?;
        let 頼 = self.棚.remove(i);
        self.遠く.remove(&番号);
        self.答え.insert(番号, (頼.席.clone(), 答え));
        Some(頼)
    }
    /// ほかの機械の席からの頼みを、答えずに棚から下ろす（答えはその機械へ返す）。
    fn 下ろす(&mut self, 番号: u64) -> Option<頼み> {
        let i = self.棚.iter().position(|頼| 頼.番号 == 番号)?;
        Some(self.棚.remove(i))
    }
    /// この機械の席が、ほかの機械の人の答えを待つ。
    fn 遠くで待つ(&mut self, 番号: u64, 席: &str, 部屋: &str, id: &str) {
        self.遠く
            .insert(番号, (席.to_owned(), 部屋.to_owned(), id.to_owned()));
    }
    /// 待っている頼みの部屋と id（答えを確かめるため）。
    fn 待っている(&self, 番号: u64) -> Option<(String, String, String)> {
        self.遠く.get(&番号).cloned()
    }
    /// ほかの機械の人が答えた。**いちばん先に来た答えだけ**を置く（この PC の帯も下ろす）。置けたら `true`。
    fn 遠くから答える(&mut self, 番号: u64, 答え: 預け物の返り) -> bool {
        let Some((席, _, _)) = self.遠く.remove(&番号) else {
            return false;
        };
        self.棚.retain(|頼| 頼.番号 != 番号);
        self.答え.insert(番号, (席, 答え));
        true
    }
    /// 頼んだ席が答えを取る。**取ったら消える。**ほかの席には渡さない。
    fn 取る(&mut self, 番号: u64, 名札: &str) -> Option<預け物の返り> {
        if self.答え.get(&番号).is_some_and(|(席, _)| 席 == 名札) {
            return self.答え.remove(&番号).map(|(_, 答え)| 答え);
        }
        None
    }
    /// その席の頼みか（まだ答えていない・答えたがまだ取っていない）。
    fn その席のものか(&self, 番号: u64, 名札: &str) -> bool {
        self.棚
            .iter()
            .any(|頼| 頼.番号 == 番号 && 頼.席 == 名札 && 頼.遠く.is_none())
            || self.遠く.get(&番号).is_some_and(|(席, _, _)| 席 == 名札)
            || self.答え.get(&番号).is_some_and(|(席, _)| 席 == 名札)
    }
    /// 取り消した預け物への頼みを、見当たらないで閉じる。
    fn 閉じる(&mut self, 部屋: &str, id: &str) {
        let 閉じる: Vec<u64> = self
            .棚
            .iter()
            .filter(|頼| 頼.部屋 == 部屋 && 頼.id == id)
            .map(|頼| 頼.番号)
            .collect();
        for 番号 in 閉じる {
            if self
                .棚
                .iter()
                .any(|頼| 頼.番号 == 番号 && 頼.遠く.is_some())
            {
                self.下ろす(番号);
            } else {
                self.答える(番号, 預け物の返り::見当たらない);
            }
        }
        let 遠く: Vec<u64> = self
            .遠く
            .iter()
            .filter(|(_, (_, r, i))| r == 部屋 && i == id)
            .map(|(n, _)| *n)
            .collect();
        for 番号 in 遠く {
            self.遠くから答える(番号, 預け物の返り::見当たらない);
        }
    }
}

static 帳面: Mutex<帳> = Mutex::new(帳::new());
static 次の番号: AtomicU64 = AtomicU64::new(1);

fn 帳を開く() -> std::sync::MutexGuard<'static, 帳> {
    帳面.lock().expect("毒されていない")
}
static 答えの知らせ: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();

fn 答えの知らせ口() -> &'static tokio::sync::Notify {
    答えの知らせ.get_or_init(tokio::sync::Notify::new)
}

fn 今() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn 自分の鍵(app: &AppHandle) -> String {
    crate::key_to_string(app.state::<Bridge>().device.public_key())
}

fn 人の名() -> String {
    crate::自分の名乗り()
        .ok()
        .map(|(名, _)| 名.trim().to_owned())
        .filter(|名| !名.is_empty())
        .unwrap_or_else(|| "この PC の人".to_owned())
}

fn 置き場所() -> Result<Vault, String> {
    Vault::default_location().map_err(|e| e.to_string())
}

fn 部屋の名(部屋: &str) -> String {
    crate::room_name::room_names()
        .get(部屋)
        .cloned()
        .unwrap_or_default()
}

fn 日付(秒: u64) -> String {
    i64::try_from(秒)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%Y-%m-%d")
                .to_string()
        })
        .unwrap_or_default()
}

fn 時刻(秒: u64) -> String {
    i64::try_from(秒)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

/// 画面へ「預け物が変わった」を知らせる。
pub(crate) fn 変わった(app: &AppHandle) {
    let _ = app.emit(EVENT_CHANGED, ());
}

/// **取り消した・消えた預け物への頼みを閉じる**（封で「消した」が届いたとき）。
pub(crate) fn 閉じる(部屋: &str, id: &str) {
    帳を開く().閉じる(部屋, id);
    答えの知らせ口().notify_waiters();
}

// ───────────── 席から ─────────────

/// **席が取り出せる預け物**（宛先のものだけ・値は持たない）。
#[must_use]
pub fn 席に見せる(
    app: &AppHandle, 部屋: &str, 名札: Option<&str>
) -> Vec<預け物の行> {
    let (Ok(v), Some(名札)) = (置き場所(), 名札) else {
        return Vec::new();
    };
    席の行(
        &room_secret::写したち(&v, &OSの置き場),
        部屋,
        &自分の鍵(app),
        名札,
    )
}

/// その部屋で、その席が宛先の預け物（名前の順）。宛先でないものは名前も出さない。
fn 席の行(
    写したち: &[中身], 部屋: &str, 鍵: &str, 名札: &str
) -> Vec<預け物の行> {
    let mut 行: Vec<預け物の行> = 写したち
        .iter()
        .filter(|c| c.部屋 == 部屋 && room_secret::席が対象か(c, 鍵, 名札))
        .map(|c| 預け物の行 {
            名前: c.名前.clone(),
            目的: c.目的.clone(),
            預けた人: c.預けた人.名.clone(),
            宛先: c.宛先.iter().map(|a| a.名.clone()).collect(),
            預けた日: 日付(c.預けた日),
        })
        .collect();
    行.sort_by(|a, b| a.名前.cmp(&b.名前));
    行
}

/// **席が値を頼む。**宛先でなければ「見当たらない」（有るか無いかを分けない）。
/// 押せる人がこの PC に居なければ断る。押されるまで最長 `秒` 待ち、`None` なら待たずに番号を返す。
pub async fn 頼む(
    app: &AppHandle,
    部屋: &str,
    名前: &str,
    名札: Option<&str>,
    訳: &str,
    秒: Option<u64>,
) -> 預け物の返り {
    let Some(名札) = 名札.map(str::trim).filter(|s| !s.is_empty()) else {
        return 預け物の返り::渡せない {
            訳: "名乗っていない席には渡せません（先に profile_set で名乗ってください）".into(),
        };
    };
    let Ok(v) = 置き場所() else {
        return 預け物の返り::見当たらない;
    };
    let 鍵 = 自分の鍵(app);
    let Some(c) = room_secret::写したち(&v, &OSの置き場)
        .into_iter()
        .find(|c| c.部屋 == 部屋 && c.名前 == 名前 && room_secret::席が対象か(c, &鍵, 名札))
    else {
        return 預け物の返り::見当たらない;
    };
    let ここで押せる = room_secret::人が対象か(&c, &鍵);
    let 遠くの押せる人: Vec<PublicKey> = room_secret::押せる機械(&c)
        .into_iter()
        .filter(|k| *k != 鍵)
        .filter_map(|k| k.parse().ok())
        .collect();
    let meeting: Option<MeetingId> = c.部屋.parse().ok();
    if !ここで押せる && (遠くの押せる人.is_empty() || meeting.is_none()) {
        return 預け物の返り::渡せない {
            訳: "渡してよいと押せる人（預けた人か宛先の人）が居ません".into(),
        };
    }
    let 番号 = 次の番号.fetch_add(1, Ordering::Relaxed);
    if ここで押せる {
        帳を開く().積む(頼み {
            番号,
            部屋: c.部屋.clone(),
            部屋の名: 部屋の名(&c.部屋),
            id: c.id.clone(),
            名前: c.名前.clone(),
            目的: c.目的.clone(),
            席: 名札.to_owned(),
            訳: 訳.trim().to_owned(),
            頼んだ時刻: chrono::Local::now().format("%m-%d %H:%M").to_string(),
            機械: String::new(),
            遠く: None,
        });
        if let Err(e) = app.emit(EVENT_ASK, 並べる()) {
            記録!("預け物: 画面へ知らせられませんでした: {e}");
        }
        crate::notify::承認を頼む(app, "エージェントが預け物を取り出してよいか、聞いています");
    }
    if let (Some(meeting), false) = (meeting, 遠くの押せる人.is_empty()) {
        帳を開く().遠くで待つ(番号, 名札, &c.部屋, &c.id);
        let 頼 = room_secret::頼みの中 {
            部屋: c.部屋.clone(),
            id: c.id.clone(),
            番号,
            席: 名札.to_owned(),
            訳: 訳.trim().to_owned(),
        };
        let bridge = app.state::<Bridge>();
        let mut 届いた = 0;
        for 宛 in &遠くの押せる人 {
            let Ok(封) =
                room_secret::封をして渡す(&bridge.device, &頼, &crate::key_to_string(*宛))
            else {
                continue;
            };
            if crate::room_secret_net::出す(&bridge, meeting, *宛, &room_secret::便::頼み { 封 })
                .await
            {
                届いた += 1;
            }
        }
        記録!("預け物: ほかの PC の押せる人 {届いた} 台へ頼みを届けました（番号 {番号}）");
        if 届いた == 0 && !ここで押せる {
            帳を開く().遠くから答える(番号, 預け物の返り::見当たらない);
            let _ = 帳を開く().取る(番号, 名札);
            return 預け物の返り::渡せない {
                訳: "押せる人（預けた人か宛先の人）の PC に、いまつながっていません".into(),
            };
        }
    }
    // 名前は記録に書かない（番号と席だけ）
    記録!("預け物: {名札} が取り出しを頼みました（番号 {番号}）");
    match 秒 {
        None => 預け物の返り::まだ { 番号 },
        Some(秒) => 答えを待つ(番号, 名札, 秒).await,
    }
}

/// **頼んだ答えを待つ。**頼んだ席でなければ渡さない。
pub async fn 待つ(番号: u64, 名札: Option<&str>, 秒: u64) -> 預け物の返り {
    let 名札 = 名札.unwrap_or_default().trim().to_owned();
    if !帳を開く().その席のものか(番号, &名札) {
        return 預け物の返り::渡せない {
            訳: format!(
                "番号 {番号} の頼みは、この席には見当たりません（渡し終えたか、番号が違います）"
            ),
        };
    }
    答えを待つ(番号, &名札, 秒).await
}

fn 答えを取る(番号: u64, 名札: &str) -> Option<預け物の返り> {
    帳を開く().取る(番号, 名札)
}

async fn 答えを待つ(番号: u64, 名札: &str, 秒: u64) -> 預け物の返り {
    let 終わり = tokio::time::Instant::now() + std::time::Duration::from_secs(秒);
    loop {
        let 起きた = 答えの知らせ口().notified();
        tokio::pin!(起きた);
        起きた.as_mut().enable();
        if let Some(答え) = 答えを取る(番号, 名札) {
            return 答え;
        }
        if tokio::time::timeout_at(終わり, 起きた).await.is_err() {
            return 答えを取る(番号, 名札).unwrap_or(預け物の返り::まだ { 番号 });
        }
    }
}

/// **ほかの PC の席から頼みが届いた**（押せる人の PC で）。宛先の席で、この PC の人が押せるときだけ帯に出す。
pub(crate) fn ほかの機械から頼まれた(
    app: &AppHandle,
    meeting: MeetingId,
    from: PublicKey,
    封: &str,
) {
    let Ok(v) = 置き場所() else { return };
    let bridge = app.state::<Bridge>();
    let (頼, 署名した) =
        match room_secret::開けて読む::<room_secret::頼みの中>(&bridge.device, 封) {
            Ok(読めた) => 読めた,
            Err(e) => {
                記録!("預け物の頼みを受けませんでした: {e}");
                return;
            }
        };
    // 運ばれてきた知らせの出し手と、署名した機械が同じであること
    if 署名した != crate::key_to_string(from) || 頼.部屋 != meeting.to_string() {
        記録!("預け物の頼みを捨てました（出した機械と署名が合わない）");
        return;
    }
    let Some(c) =
        room_secret::頼みを受けるか(&v, &OSの置き場, &bridge.device, &頼, &署名した)
    else {
        記録!("預け物の頼みを捨てました（宛先の席でない・この PC の人が押せない）");
        return;
    };
    let 番号 = 次の番号.fetch_add(1, Ordering::Relaxed);
    帳を開く().積む(頼み {
        番号,
        部屋: c.部屋.clone(),
        部屋の名: 部屋の名(&c.部屋),
        id: c.id.clone(),
        名前: c.名前.clone(),
        目的: c.目的.clone(),
        席: 頼.席.clone(),
        訳: 頼.訳.trim().to_owned(),
        頼んだ時刻: chrono::Local::now().format("%m-%d %H:%M").to_string(),
        機械: 機械の名(&署名した),
        遠く: Some(遠くの頼み {
            meeting,
            席の機械: from,
            番号: 頼.番号,
        }),
    });
    記録!(
        "預け物: ほかの PC の席 {} が取り出しを頼みました（番号 {番号}）",
        頼.席
    );
    if let Err(e) = app.emit(EVENT_ASK, 並べる()) {
        記録!("預け物: 画面へ知らせられませんでした: {e}");
    }
    crate::notify::承認を頼む(
        app,
        "ほかの PC のエージェントが、預け物を取り出してよいか聞いています",
    );
}

/// **ほかの PC の人が答えた**（席の PC で）。いちばん先の答えだけを受け、渡すなら値はこの PC の写しから出す。
pub(crate) fn ほかの機械から答えた(app: &AppHandle, 封: &str) {
    let Ok(v) = 置き場所() else { return };
    let bridge = app.state::<Bridge>();
    let (答, 署名した) =
        match room_secret::開けて読む::<room_secret::答えの中>(&bridge.device, 封) {
            Ok(読めた) => 読めた,
            Err(e) => {
                記録!("預け物の答えを受けませんでした: {e}");
                return;
            }
        };
    let Some((席, 部屋, id)) = 帳を開く().待っている(答.番号) else {
        記録!("預け物の答えを捨てました（もう答えが来ているか、待っていない番号）");
        return;
    };
    if 部屋 != 答.部屋 || id != 答.id {
        記録!("預け物の答えを捨てました（頼んだ預け物と違う）");
        return;
    }
    let Some(c) = room_secret::写しを引く(&v, &OSの置き場, &部屋, &id) else {
        帳を開く().遠くから答える(答.番号, 預け物の返り::見当たらない);
        答えの知らせ口().notify_waiters();
        return;
    };
    if !room_secret::答えを受けるか(&c, &署名した) {
        記録!("預け物の答えを捨てました（押せる人の PC ではない）");
        return;
    }
    let 押した人 = 答.押した人.trim().to_owned();
    let 返り = if 答.渡す {
        room_secret::記録する(&v, &部屋, &id, "取り出した", &席, &押した人, 今());
        預け物の返り::渡した {
            名前: c.名前.clone(),
            値: c.値.clone(),
            押した人: 押した人.clone(),
        }
    } else {
        room_secret::記録する(&v, &部屋, &id, "断った", &席, &押した人, 今());
        預け物の返り::断った
    };
    if 帳を開く().遠くから答える(答.番号, 返り) {
        if 答.渡す {
            預けた人へ記録を返す(app, &c, "取り出した", &席, &押した人);
        } else {
            預けた人へ記録を返す(app, &c, "断った", &席, &押した人);
        }
        記録!("預け物: ほかの PC の人が番号 {} に答えました", 答.番号);
        答えの知らせ口().notify_waiters();
        let _ = app.emit(EVENT_ASK, 並べる());
        変わった(app);
    }
}

/// **預けた人へ記録を返す**（預けた人がほかの PC のとき）。値も名前も運ばない。
fn 預けた人へ記録を返す(
    app: &AppHandle, c: &中身, 何: &str, 誰: &str, 押した: &str
) {
    let 自分 = 自分の鍵(app);
    if c.預けた人.鍵 == 自分 {
        return;
    }
    let (Ok(meeting), Ok(宛)) = (
        c.部屋.parse::<MeetingId>(),
        c.預けた人.鍵.parse::<PublicKey>(),
    ) else {
        return;
    };
    let 中 = room_secret::記録の中 {
        部屋: c.部屋.clone(),
        id: c.id.clone(),
        何: 何.to_owned(),
        誰: 誰.to_owned(),
        押した: 押した.to_owned(),
        いつ: 今(),
    };
    let bridge = app.state::<Bridge>();
    let Ok(封) = room_secret::封をして渡す(&bridge.device, &中, &c.預けた人.鍵) else {
        return;
    };
    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        let bridge = app2.state::<Bridge>();
        if !crate::room_secret_net::出す(&bridge, meeting, 宛, &room_secret::便::記録 { 封 }).await
        {
            記録!("預け物: 預けた人の PC へ記録を返せませんでした");
        }
    });
}

/// ほかの PC の呼び名（名乗りか連絡先の名・無ければ鍵の頭）。
fn 機械の名(鍵: &str) -> String {
    crate::claimed::引く(鍵)
        .or_else(|| {
            crate::desk::連絡先の組()
                .into_iter()
                .find(|(k, _)| k == 鍵)
                .map(|(_, n)| n)
        })
        .unwrap_or_else(|| crate::短く(鍵))
}

/// 人の答えを待っている頼み（画面が読む）。
#[must_use]
pub fn 並べる() -> Vec<頼み> {
    帳を開く().棚.clone()
}

/// 画面が帯を出すための並び（立ち上げ直したときに取りに来る）。
#[tauri::command]
pub fn pending_room_secret_asks() -> Vec<頼み> {
    並べる()
}

/// **人が答えた**（画面の帯の［渡す］／［渡さない］）。**ここが席へ値を渡す唯一の所である。**
/// 押せるのは、その預け物の対象者の人（預けた人か宛先の人）だけ。
#[tauri::command]
pub fn answer_room_secret(app: AppHandle, 番号: u64, 渡す: bool) -> Answer<()> {
    let Some(頼) = 帳を開く().引く(番号) else {
        return Err(Failure {
            message: "その頼みには、もう答えています".into(),
            code: None,
        });
    };
    let v = 置き場所()?;
    let 鍵 = 自分の鍵(&app);
    let 写し = room_secret::写しを引く(&v, &OSの置き場, &頼.部屋, &頼.id);
    if !写し
        .as_ref()
        .is_some_and(|c| room_secret::人が対象か(c, &鍵))
    {
        return Err(Failure {
            message: "押せるのは、この預け物の預けた人か宛先の人だけです".into(),
            code: None,
        });
    }
    let 押した人 = 人の名();
    // **ほかの PC の席からの頼み**：答えだけを封をして返す（値は運ばない。値は席の PC が自分の写しから出す）
    if let Some(遠く) = 頼.遠く.clone() {
        帳を開く().下ろす(番号);
        let 答 = room_secret::答えの中 {
            部屋: 頼.部屋.clone(),
            id: 頼.id.clone(),
            番号: 遠く.番号,
            渡す,
            押した人: 押した人.clone(),
        };
        let bridge = app.state::<Bridge>();
        let 封 = room_secret::封をして渡す(
            &bridge.device,
            &答,
            &crate::key_to_string(遠く.席の機械),
        )?;
        let 便 = room_secret::便::答え { 封 };
        let app2 = app.clone();
        tauri::async_runtime::spawn(async move {
            let bridge = app2.state::<Bridge>();
            if !crate::room_secret_net::出す(&bridge, 遠く.meeting, 遠く.席の機械, &便).await
            {
                記録!(
                    "預け物: 席の PC へ答えを返せませんでした（番号 {}）",
                    遠く.番号
                );
            }
        });
        記録!(
            "預け物: ほかの PC の頼み {番号} に{}（押したのは {押した人}）",
            if 渡す {
                "渡すと答えました"
            } else {
                "断りました"
            }
        );
        let _ = app.emit(EVENT_ASK, 並べる());
        return Ok(());
    }
    let 答え = match 写し {
        Some(c) if 渡す => {
            room_secret::記録する(&v, &頼.部屋, &頼.id, "取り出した", &頼.席, &押した人, 今());
            預けた人へ記録を返す(&app, &c, "取り出した", &頼.席, &押した人);
            預け物の返り::渡した {
                名前: c.名前,
                値: c.値,
                押した人: 押した人.clone(),
            }
        }
        _ => {
            room_secret::記録する(&v, &頼.部屋, &頼.id, "断った", &頼.席, &押した人, 今());
            預け物の返り::断った
        }
    };
    記録!(
        "預け物: 番号 {番号} を{}（押したのは {押した人}）",
        if 渡す {
            "渡しました"
        } else {
            "断りました"
        }
    );
    帳を開く().答える(番号, 答え);
    答えの知らせ口().notify_waiters();
    let _ = app.emit(EVENT_ASK, 並べる());
    変わった(&app);
    Ok(())
}

// ───────────── 人の画面から ─────────────

/// 画面に出す 1 件（値は持たない）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 見せる行 {
    部屋: String,
    部屋の名: String,
    id: String,
    名前: String,
    目的: String,
    預けた人: String,
    宛先: Vec<相手>,
    預けた日: String,
    版: u64,
    /// この PC の人が預けたか（直す・取り消すを出す）。
    自分が預けた: bool,
}

fn 見せる形(c: &中身, 自分の鍵: &str) -> 見せる行 {
    見せる行 {
        部屋: c.部屋.clone(),
        部屋の名: 部屋の名(&c.部屋),
        id: c.id.clone(),
        名前: c.名前.clone(),
        目的: c.目的.clone(),
        預けた人: c.預けた人.名.clone(),
        宛先: c.宛先.clone(),
        預けた日: 日付(c.預けた日),
        版: c.版,
        自分が預けた: c.預けた人.鍵 == 自分の鍵,
    }
}

/// **この PC の人が見られる預け物**（全部の部屋・預けた人か宛先の人のものだけ）。値は返さない。
#[tauri::command]
pub fn room_secret_list(app: AppHandle) -> Answer<Vec<見せる行>> {
    let v = 置き場所()?;
    let 鍵 = 自分の鍵(&app);
    let mut 行: Vec<見せる行> = room_secret::写したち(&v, &OSの置き場)
        .iter()
        .filter(|c| room_secret::人が対象か(c, &鍵))
        .map(|c| 見せる形(c, &鍵))
        .collect();
    行.sort_by(|a, b| (&a.部屋, &a.名前).cmp(&(&b.部屋, &b.名前)));
    Ok(行)
}

fn 人に見せる写し(app: &AppHandle, v: &Vault, 部屋: &str, id: &str) -> Answer<中身> {
    let 鍵 = 自分の鍵(app);
    room_secret::写しを引く(v, &OSの置き場, 部屋, id)
        .filter(|c| room_secret::人が対象か(c, &鍵))
        .ok_or_else(|| Failure {
            message: "その預け物は見当たりません".into(),
            code: None,
        })
}

/// **値を見る**（対象者の人だけ）。見た記録を残す。
#[tauri::command]
pub fn room_secret_reveal(app: AppHandle, 部屋: String, id: String) -> Answer<String> {
    let v = 置き場所()?;
    let c = 人に見せる写し(&app, &v, &部屋, &id)?;
    room_secret::記録する(&v, &部屋, &id, "見た", &人の名(), "", 今());
    変わった(&app);
    Ok(c.値)
}

/// 見た記録の 1 行。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 記録の行 {
    何: String,
    誰: String,
    押した: String,
    いつ: String,
}

/// **その預け物の見た記録**（新しい順・対象者の人だけ）。第 1 段はこの PC での分だけ。
#[tauri::command]
pub fn room_secret_log(app: AppHandle, 部屋: String, id: String) -> Answer<Vec<記録の行>> {
    let v = 置き場所()?;
    人に見せる写し(&app, &v, &部屋, &id)?;
    let mut 行: Vec<記録の行> = v
        .room_secret_log()?
        .into_iter()
        .filter(|l| l.room == 部屋 && l.id == id)
        .map(|l| 記録の行 {
            何: l.what,
            誰: l.who,
            押した: l.pressed,
            いつ: 時刻(l.at),
        })
        .collect();
    行.reverse();
    Ok(行)
}

/// 宛先に選べる相手。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 候補 {
    種: 相手の種,
    鍵: String,
    名: String,
    /// この PC の人・席か。
    この機械: bool,
    /// その PC の割符が古く（〜0.1.67）、預け物を受け取れないか（いまつながっていないときも、こう出る）。
    古い: bool,
}

/// 「読めますか」の答えを待つ長さ。
const 読めるかを待つ: std::time::Duration = std::time::Duration::from_millis(1500);

/// **宛先に選べる相手**（その部屋の顔ぶれ）。この PC の人と席、部屋に居るほかの機械の人と、その部屋で話した席。
/// ほかの機械には「預け物の便を読めますか」と聞き、答えなかった機械は古い（渡せない）として出す。
#[tauri::command]
pub async fn room_secret_candidates(app: AppHandle, 部屋: String) -> Answer<Vec<候補>> {
    let bridge = app.state::<Bridge>();
    let 鍵 = 自分の鍵(&app);
    let mut 並び = vec![候補 {
        種: 相手の種::人,
        鍵: 鍵.clone(),
        名: 人の名(),
        この機械: true,
        古い: false,
    }];
    for 名札 in crate::desk::席の名札たち() {
        並び.push(候補 {
            種: 相手の種::席,
            鍵: 鍵.clone(),
            名: 名札,
            この機械: true,
            古い: false,
        });
    }
    let id: Option<MeetingId> = 部屋.parse().ok();
    let 面々: Vec<String> = match id {
        Some(id) => bridge
            .conferences
            .lock()
            .await
            .get(&id)
            .map(|c| {
                c.members()
                    .iter()
                    .map(|k| crate::key_to_string(*k))
                    .collect()
            })
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let ほか: Vec<String> = 面々.iter().filter(|k| **k != 鍵).cloned().collect();
    let 読める = match id {
        Some(id) if !ほか.is_empty() => {
            let 鍵たち: Vec<PublicKey> = ほか.iter().filter_map(|k| k.parse().ok()).collect();
            crate::room_secret_net::読める機械たち(&bridge, id, &鍵たち, 読めるかを待つ).await
        }
        _ => std::collections::HashSet::new(),
    };
    let 古いか = |k: &str| crate::room_secret_net::古い機械か(&読める, k, &鍵);
    let 連絡先 = crate::desk::連絡先の組();
    for k in &ほか {
        // **名簿と同じ名で出す**：人が連絡先に付けた呼び名が先、相手の名乗りはその次
        let 名 = 連絡先
            .iter()
            .find(|(c, _)| c == k)
            .map(|(_, n)| n.clone())
            .or_else(|| crate::claimed::引く(k))
            .unwrap_or_else(|| crate::短く(k));
        並び.push(候補 {
            種: 相手の種::人,
            鍵: k.clone(),
            名,
            この機械: false,
            古い: 古いか(k),
        });
    }
    for (k, 札) in crate::desk::部屋で話した席(&部屋, &ほか) {
        並び.push(候補 {
            種: 相手の種::席,
            古い: 古いか(&k),
            鍵: k,
            名: 札,
            この機械: false,
        });
    }
    Ok(並び)
}

async fn 居る部屋(app: &AppHandle, 部屋: &str) -> Option<MeetingId> {
    let id = 部屋.parse::<MeetingId>().ok()?;
    let bridge = app.state::<Bridge>();
    bridge
        .conferences
        .lock()
        .await
        .contains_key(&id)
        .then_some(id)
}

/// **預ける**（人だけ）。居る部屋ならどこでも。主催でなければ、封の束を主催へ渡す（主催は開けられない）。
#[tauri::command]
pub async fn room_secret_deposit(
    app: AppHandle,
    部屋: String,
    名前: String,
    目的: String,
    値: String,
    宛先: Vec<相手>,
) -> Answer<()> {
    let Some(meeting) = 居る部屋(&app, &部屋).await else {
        return Err(Failure {
            message: "居ない部屋には預けられません".into(),
            code: None,
        });
    };
    let bridge = app.state::<Bridge>();
    if !crate::room_secret_net::主催か(&bridge, meeting).await {
        let 主催 = bridge.主催たち.lock().await.get(&meeting).copied();
        let 読める = match 主催 {
            Some(主催) => {
                crate::room_secret_net::読める機械たち(
                    &bridge,
                    meeting,
                    &[主催],
                    読めるかを待つ,
                )
                .await
            }
            None => std::collections::HashSet::new(),
        };
        if 主催.is_none_or(|k| !読める.contains(&crate::key_to_string(k))) {
            return Err(Failure {
                message: "主催の PC の割符が古いか、いまつながっていないので、預けられません"
                    .into(),
                code: None,
            });
        }
    }
    let v = 置き場所()?;
    let 名前 = 名前.trim();
    if room_secret::写したち(&v, &OSの置き場)
        .iter()
        .any(|c| c.部屋 == 部屋 && c.名前 == 名前)
    {
        return Err(Failure {
            message: "その部屋には、同じ名前の預け物があります（直すなら一覧から）".into(),
            code: None,
        });
    }
    let (_, 束) = room_secret::預ける(
        &v,
        &OSの置き場,
        &bridge.device,
        &部屋,
        名前,
        &目的,
        &値,
        &人の名(),
        宛先,
        今(),
    )?;
    crate::room_secret_net::束を配る(&app, meeting, &束).await;
    記録!("預け物: 部屋 {} に 1 件預けました", crate::短く(&部屋));
    変わった(&app);
    Ok(())
}

/// **直す**（預けた人だけ）。`None` の欄はそのまま。
#[tauri::command]
pub async fn room_secret_edit(
    app: AppHandle,
    部屋: String,
    id: String,
    目的: Option<String>,
    値: Option<String>,
    宛先: Option<Vec<相手>>,
) -> Answer<()> {
    let v = 置き場所()?;
    let 束 = {
        let 身元 = &app.state::<Bridge>().device;
        room_secret::直す(
            &v,
            &OSの置き場,
            身元,
            &部屋,
            &id,
            room_secret::直し {
                目的, 値, 宛先
            },
        )?
        .1
    };
    if let Some(meeting) = 居る部屋(&app, &部屋).await {
        crate::room_secret_net::束を配る(&app, meeting, &束).await;
    }
    記録!("預け物: 部屋 {} の 1 件を直しました", crate::短く(&部屋));
    変わった(&app);
    Ok(())
}

/// **取り消す**（預けた人だけ）。
#[tauri::command]
pub async fn room_secret_cancel(app: AppHandle, 部屋: String, id: String) -> Answer<()> {
    let v = 置き場所()?;
    let 束 = {
        let 身元 = &app.state::<Bridge>().device;
        room_secret::取り消す(&v, &OSの置き場, 身元, &部屋, &id)?
    };
    if let Some(meeting) = 居る部屋(&app, &部屋).await {
        crate::room_secret_net::束を配る(&app, meeting, &束).await;
    }
    // 取り消した預け物への頼みは、断ったことにする
    帳を開く().閉じる(&部屋, &id);
    答えの知らせ口().notify_waiters();
    let _ = app.emit(EVENT_ASK, 並べる());
    記録!(
        "預け物: 部屋 {} の 1 件を取り消しました",
        crate::短く(&部屋)
    );
    変わった(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 頼(番号: u64, 席: &str) -> 頼み {
        頼み {
            番号,
            部屋: "R1".into(),
            部屋の名: String::new(),
            id: "x1".into(),
            名前: "k".into(),
            目的: "試し".into(),
            席: 席.into(),
            訳: "入るため".into(),
            頼んだ時刻: String::new(),
            機械: String::new(),
            遠く: None,
        }
    }

    fn 渡した() -> 預け物の返り {
        預け物の返り::渡した {
            名前: "k".into(),
            値: "v".into(),
            押した人: "人".into(),
        }
    }

    #[test]
    fn 押す前は値が返らない() {
        let mut 帳 = 帳::default();
        帳.積む(頼(1, "shopapp"));
        assert!(帳.取る(1, "shopapp").is_none());
        assert!(帳.その席のものか(1, "shopapp"));
    }

    #[test]
    fn 一回押したら一回だけ_頼んだ席にだけ渡る() {
        let mut 帳 = 帳::default();
        帳.積む(頼(1, "shopapp"));
        assert!(帳.答える(1, 渡した()).is_some());
        assert!(帳.取る(1, "helper").is_none(), "ほかの席には渡さない");
        assert_eq!(帳.取る(1, "shopapp"), Some(渡した()));
        assert!(帳.取る(1, "shopapp").is_none(), "2 回目は無い");
        assert!(!帳.その席のものか(1, "shopapp"));
        assert!(
            帳.答える(1, 渡した()).is_none(),
            "もう答えた頼みには押せない"
        );
    }

    #[test]
    fn 断ったら値は返らない() {
        let mut 帳 = 帳::default();
        帳.積む(頼(2, "shopapp"));
        帳.答える(2, 預け物の返り::断った);
        assert_eq!(帳.取る(2, "shopapp"), Some(預け物の返り::断った));
    }

    #[test]
    fn 取り消した預け物の頼みは_見当たらないで閉じる() {
        let mut 帳 = 帳::default();
        帳.積む(頼(3, "shopapp"));
        帳.閉じる("R1", "x1");
        assert!(帳.棚.is_empty());
        assert_eq!(帳.取る(3, "shopapp"), Some(預け物の返り::見当たらない));
    }

    #[test]
    fn ほかの機械の人の答えは_いちばん先の1回だけ_頼んだ席に渡る() {
        let mut 帳 = 帳::default();
        // この PC にも押せる人が居て、ほかの PC にも頼んだ
        帳.積む(頼(5, "shopapp"));
        帳.遠くで待つ(5, "shopapp", "R1", "x1");
        assert!(帳.その席のものか(5, "shopapp"));
        assert!(帳.取る(5, "shopapp").is_none(), "押す前は値が返らない");
        assert!(帳.遠くから答える(5, 渡した()));
        assert!(帳.棚.is_empty(), "この PC の帯も下ろす");
        assert!(
            !帳.遠くから答える(5, 預け物の返り::断った),
            "2 つ目の答えは受けない"
        );
        assert!(
            帳.答える(5, 預け物の返り::断った).is_none(),
            "この PC の帯ももう押せない"
        );
        assert!(帳.取る(5, "helper").is_none());
        assert_eq!(帳.取る(5, "shopapp"), Some(渡した()));
        assert!(帳.取る(5, "shopapp").is_none(), "2 回目は無い");
    }

    #[test]
    fn この機械の人が先に押したら_ほかの機械の答えは受けない() {
        let mut 帳 = 帳::default();
        帳.積む(頼(6, "shopapp"));
        帳.遠くで待つ(6, "shopapp", "R1", "x1");
        帳.答える(6, 預け物の返り::断った);
        assert!(!帳.遠くから答える(6, 渡した()));
        assert_eq!(帳.取る(6, "shopapp"), Some(預け物の返り::断った));
    }

    #[test]
    fn ほかの機械の席からの頼みは_答えても_この機械の席には何も渡らない() {
        let mut 帳 = 帳::default();
        let mut 遠い = 頼(7, "shopapp");
        遠い.遠く = Some(遠くの頼み {
            meeting: MeetingId::generate(),
            席の機械: warifu_core::Seed::from_bytes([3; 32])
                .profile("p")
                .device("d")
                .public_key(),
            番号: 1,
        });
        帳.積む(遠い);
        assert!(
            !帳.その席のものか(7, "shopapp"),
            "この PC の同じ名札の席は、その頼みを待てない"
        );
        assert!(帳.下ろす(7).is_some());
        assert!(帳.取る(7, "shopapp").is_none());
    }

    #[test]
    fn 取り消した預け物は_ほかの機械の答え待ちも見当たらないで閉じる() {
        let mut 帳 = 帳::default();
        帳.遠くで待つ(8, "shopapp", "R1", "x1");
        帳.閉じる("R1", "x1");
        assert_eq!(帳.取る(8, "shopapp"), Some(預け物の返り::見当たらない));
    }

    #[test]
    fn 宛先でない席は一覧に出ない() {
        let 鍵 = "KEY";
        let 相手 = |種, 名: &str| 相手 {
            種,
            鍵: 鍵.into(),
            名: 名.into(),
        };
        let 写し = 中身 {
            部屋: "R1".into(),
            id: "x1".into(),
            版: 1,
            名前: "shop-develop/admin".into(),
            目的: "試し".into(),
            値: "v".into(),
            預けた人: 相手(相手の種::人, "あ"),
            宛先: vec![相手(相手の種::席, "shopapp")],
            預けた日: 0,
        };
        let 写したち = vec![写し];
        assert_eq!(席の行(&写したち, "R1", 鍵, "shopapp").len(), 1);
        assert!(席の行(&写したち, "R1", 鍵, "helper").is_empty());
        assert!(
            席の行(&写したち, "R1", "OTHER", "shopapp").is_empty(),
            "別の機械の同じ名札"
        );
        assert!(
            席の行(&写したち, "R2", 鍵, "shopapp").is_empty(),
            "別の部屋"
        );
    }
}
