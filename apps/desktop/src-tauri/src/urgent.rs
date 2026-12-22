//! **急ぎ（汽笛）**（0.1.77）。人がいますぐ手を動かさないと止まる用事で、相手の機械の人を呼ぶ。
//!
//! - **送る側**：席の `urgent_call` → 机（`ToDesk::急ぎ`）→ [`頼む`]。相手の機械へ直接の線で `Notice::急ぎ` を送り、
//!   答えを待つ。**1 つの急ぎに答えが出るまで、次は送れない**（連投させない）。鳴らせるのは 1 時間に 1 回まで
//! - **受ける側**：[`届いた`]。許した相手（連絡先か任せる相手）からで、人が前に居て、ほかの急ぎを出していなければ、
//!   窓を全画面でいちばん前に出し、画面が鳴らし続ける。席（エージェント）にも「急ぎ」として渡す
//! - 人が［見た・いまやる］か［いまは無理］を押す（[`answer_urgent`]）か、期限が来れば、送った側へ答えを返す
//!
//! 中身の決まり（欄が欠けていない・期限がある・認証コードを書かない）は `warifu_desk::急ぎを検める`。
//! 送る側の口と、受けた側のここで、同じものを通す。

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_desk::{急ぎの答え, 急ぎの用件};
use warifu_meeting::{MeetingId, Notice, 急ぎの返事, 急ぎの種};

use crate::{Answer, Bridge, Failure, key_to_string};

/// 画面へ出す知らせの名。中身は [`出している急ぎ`]（出していなければ `null`）。
pub(crate) const EVENT_URGENT: &str = "warifu://urgent";

/// 鳴らしてから次に鳴らせるまで（秒）。送る側でも受ける側でも数える。
pub(crate) const 鳴らす間の秒: u64 = 60 * 60;

/// 送る前に線の空きを待つ長さ。
const 送りの待ち: Duration = Duration::from_secs(5);

fn 錠<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

// ───────────── 送る側 ─────────────

/// いま送っている急ぎ（答えが決まるまで次を送らない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 送り中 {
    番号: u64,
    宛: [u8; 32],
    期限: u64,
    答え: 急ぎの答え,
}

static 送り: Mutex<Option<送り中>> = Mutex::new(None);
/// 最後に相手の画面で鳴った時刻（送る側の回数の数え）。
static 最後に鳴った: Mutex<Option<u64>> = Mutex::new(None);
static 次の番号: AtomicU64 = AtomicU64::new(1);
static 答えの知らせ: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();

fn 答えの知らせ口() -> &'static tokio::sync::Notify {
    答えの知らせ.get_or_init(tokio::sync::Notify::new)
}

/// **送ってよいか**（純粋・試験で見る）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 送りの判断 {
    /// 新しく送る。
    送る,
    /// 同じ相手への前の急ぎがまだ鳴っている。新しく鳴らさずに、その続きを待つ。
    続きを待つ(u64),
    /// 送らない。
    断る(String),
}

pub(crate) fn 送れるか(
    中: Option<&送り中>,
    最後: Option<u64>,
    宛: &[u8; 32],
    今: u64,
) -> 送りの判断 {
    if let Some(中) = 中
        && !中.答え.決まりか()
        && 中.期限 > 今
    {
        if &中.宛 == 宛 {
            return 送りの判断::続きを待つ(中.番号);
        }
        return 送りの判断::断る(
            "前の急ぎに、まだ答えが出ていません。1 つの急ぎに答えが出るまで、次は送れません".to_owned(),
        );
    }
    if let Some(最後) = 最後
        && 今 < 最後 + 鳴らす間の秒
    {
        let あと = (最後 + 鳴らす間の秒 - 今).div_ceil(60);
        return 送りの判断::断る(format!(
            "急ぎは 1 時間に 1 回までです（あと {あと} 分）。電話など別の手を使ってください"
        ));
    }
    送りの判断::送る
}

/// **机から：急ぎで相手を呼び、答えを最長 `待つ秒` 待つ**（`ToDesk::急ぎ`）。
pub(crate) async fn 頼む(app: &AppHandle, 指定: &str, 用件: 急ぎの用件, 待つ秒: u64) -> 急ぎの答え {
    let 今 = crate::now_secs();
    if let Err(訳) = warifu_desk::急ぎを検める(&用件, 今) {
        return 急ぎの答え::届かない(訳);
    }
    let bridge = app.state::<Bridge>();
    let つながっている: Vec<String> = bridge
        .outbound
        .lock()
        .await
        .keys()
        .filter_map(|k| PublicKey::from_bytes(*k).ok())
        .map(key_to_string)
        .collect();
    let 帳 = crate::key_give::宛先の帳(crate::desk::連絡先の組(), &つながっている);
    let 鍵 = match crate::contacts::呼ぶ相手を決める(&帳, 指定) {
        Ok(鍵) => 鍵,
        Err(訳) => return 急ぎの答え::届かない(訳),
    };
    let Ok(相手) = 鍵.parse::<PublicKey>() else {
        return 急ぎの答え::届かない("相手の鍵が読めません".to_owned());
    };
    let 宛 = 相手.to_bytes();
    let 判断 = 送れるか(錠(&送り).as_ref(), *錠(&最後に鳴った), &宛, 今);
    let 番号 = match 判断 {
        送りの判断::断る(訳) => return 急ぎの答え::届かない(訳),
        送りの判断::続きを待つ(番号) => 番号,
        送りの判断::送る => {
            let Some(部屋) = bridge.conferences.lock().await.keys().next().copied() else {
                return 急ぎの答え::届かない("どのルームにも入っていません".to_owned());
            };
            let 番号 = 次の番号.fetch_add(1, Ordering::Relaxed);
            let 種 = 急ぎの種::呼ぶ {
                番号,
                場所: 用件.場所.clone(),
                やること: 用件.やること.clone(),
                期限: 用件.期限,
                誰から: 用件.誰から.clone(),
                見る場所: 用件.見る場所.clone(),
            };
            if let Err(訳) = 送る(app, 相手, 部屋, 種).await {
                return 急ぎの答え::届かない(訳);
            }
            *錠(&送り) = Some(送り中 {
                番号,
                宛,
                期限: 用件.期限,
                // **返りが来るまでは「決まっていない」に置く。**来なければ、待ち終わりに「届かない」にする
                答え: 急ぎの答え::鳴らしている,
            });
            記録!(
                "急ぎ: {} へ送りました（番号 {番号}）",
                crate::短く(&key_to_string(相手))
            );
            番号
        }
    };
    if let Some(答え) = 答えを待つ(番号, 待つ秒).await {
        return 答え;
    }
    // **何も返らなかった。**次の急ぎを止めないよう、決まりにしておく
    let 答え = 急ぎの答え::届かない(
        "相手から何も返りません（相手の割符が古い版か、線が切れています）".to_owned(),
    );
    if let Some(中) = 錠(&送り).as_mut().filter(|中| 中.番号 == 番号) {
        中.答え = 答え.clone();
    }
    答え
}

/// 答えが決まるか、相手の画面で鳴り始めたと返るまで、最長 `秒` 待つ。
/// 鳴り始めの返りも来なければ `None`。
async fn 答えを待つ(番号: u64, 秒: u64) -> Option<急ぎの答え> {
    let 終わり = tokio::time::Instant::now() + Duration::from_secs(秒);
    loop {
        let 起きた = 答えの知らせ口().notified();
        tokio::pin!(起きた);
        起きた.as_mut().enable();
        let いま = 錠(&送り).as_ref().filter(|中| 中.番号 == 番号).map(|中| 中.答え.clone());
        match いま {
            None => return None,
            Some(答え) if 答え.決まりか() => return Some(答え),
            Some(_) => {}
        }
        if tokio::time::timeout_at(終わり, 起きた).await.is_err() {
            return 鳴ったか(番号).then_some(急ぎの答え::鳴らしている);
        }
    }
}

/// 相手から「鳴らしている」が返ったか。
static 鳴ったと返った: Mutex<Option<u64>> = Mutex::new(None);

fn 鳴ったか(番号: u64) -> bool {
    *錠(&鳴ったと返った) == Some(番号)
}

/// 相手からの答えを置く（送る側）。
fn 答えを置く(from: &PublicKey, 番号: u64, 返事: 急ぎの返事) {
    let mut 中 = 錠(&送り);
    let Some(送) = 中.as_mut().filter(|s| s.番号 == 番号 && s.宛 == from.to_bytes()) else {
        return;
    };
    let 答え = match 返事 {
        急ぎの返事::鳴らしている => {
            *錠(&鳴ったと返った) = Some(番号);
            *錠(&最後に鳴った) = Some(crate::now_secs());
            急ぎの答え::鳴らしている
        }
        急ぎの返事::見た => 急ぎの答え::見た,
        急ぎの返事::無理 => 急ぎの答え::無理,
        急ぎの返事::期限切れ => 急ぎの答え::期限切れ,
        急ぎの返事::居ない(秒) => 急ぎの答え::居ない { 触ってからの秒: 秒 },
        急ぎの返事::届かない(訳) => 急ぎの答え::届かない(訳),
    };
    記録!("急ぎ: 番号 {番号} の答え（{}）", 答え.言い方());
    送.答え = 答え;
    drop(中);
    答えの知らせ口().notify_waiters();
}

async fn 送る(app: &AppHandle, 相手: PublicKey, 部屋: MeetingId, 種: 急ぎの種) -> Result<(), String> {
    let bridge = app.state::<Bridge>();
    let 線 = bridge
        .outbound
        .lock()
        .await
        .get(&相手.to_bytes())
        .cloned()
        .ok_or("この機械とは、いま直接つながっていません（急ぎは直接の線でだけ送ります）")?;
    let 知らせ = Notice::急ぎ {
        meeting: 部屋,
        from: bridge.device.public_key(),
        宛: 相手,
        種,
    };
    tokio::time::timeout(送りの待ち, 線.send(知らせ))
        .await
        .map_err(|_| "線が詰まっていて送れませんでした".to_owned())?
        .map_err(|_| "線が切れていて送れませんでした".to_owned())
}

// ───────────── 受ける側 ─────────────

/// **画面に出している急ぎ**（画面へ渡す形）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct 出している急ぎ {
    /// 送った側の番号。
    pub 番号: u64,
    /// 見出しに入る場所。
    pub 場所: String,
    /// やること。
    pub やること: String,
    /// 期限（Unix 秒）。
    pub 期限: u64,
    /// 誰から。
    pub 誰から: String,
    /// 見る場所。
    pub 見る場所: String,
    /// 送った機械の名前（連絡先の名、無ければ鍵の頭）。
    pub 機械: String,
    #[serde(skip)]
    相手: Option<PublicKey>,
    #[serde(skip)]
    部屋: Option<MeetingId>,
}

static 出している: Mutex<Option<出している急ぎ>> = Mutex::new(None);
/// 相手ごとに、最後に鳴らした時刻（受ける側の回数の数え）。
static 受けて鳴らした: Mutex<Option<HashMap<[u8; 32], u64>>> = Mutex::new(None);

/// **鳴らすか**（純粋・試験で見る）。鳴らすなら `None`、鳴らさないなら返す答え。
pub(crate) fn 鳴らさない訳(
    許している: bool,
    ほかを出している: bool,
    最後に鳴らした: Option<u64>,
    触ってからの秒: Option<u64>,
    今: u64,
) -> Option<急ぎの返事> {
    if !許している {
        return Some(急ぎの返事::届かない(
            "この機械の人が、急ぎを許していない相手です（連絡先か任せる相手に入っていません）".to_owned(),
        ));
    }
    if ほかを出している {
        return Some(急ぎの返事::届かない(
            "この機械は、いま別の急ぎを出しています".to_owned(),
        ));
    }
    if let Some(最後) = 最後に鳴らした
        && 今 < 最後 + 鳴らす間の秒
    {
        return Some(急ぎの返事::届かない(
            "この相手からの急ぎは 1 時間に 1 回までです".to_owned(),
        ));
    }
    if let Some(秒) = 触ってからの秒
        && 秒 >= warifu_desk::居ないと見る秒
    {
        return Some(急ぎの返事::居ない(秒));
    }
    None
}

/// **相手から急ぎの知らせが届いた。**差出人が線の相手で、宛が自分のときだけ読む。
pub(crate) async fn 届いた(app: &AppHandle, 線の相手: PublicKey, 知らせ: Notice) {
    let Notice::急ぎ {
        meeting,
        from,
        宛,
        種,
    } = 知らせ
    else {
        return;
    };
    if 宛 != app.state::<Bridge>().device.public_key() {
        return;
    }
    if from != 線の相手 {
        記録!("急ぎ: 主催ごしに届いた急ぎを捨てました");
        return;
    }
    match 種 {
        急ぎの種::答える { 番号, 返事 } => 答えを置く(&from, 番号, 返事),
        急ぎの種::呼ぶ {
            番号,
            場所,
            やること,
            期限,
            誰から,
            見る場所,
        } => {
            let 用件 = 急ぎの用件 {
                場所,
                やること,
                期限,
                誰から,
                見る場所,
            };
            呼ばれた(app, from, meeting, 番号, 用件).await;
        }
    }
}

async fn 呼ばれた(app: &AppHandle, 相手: PublicKey, 部屋: MeetingId, 番号: u64, 用件: 急ぎの用件) {
    let 今 = crate::now_secs();
    if let Err(訳) = warifu_desk::急ぎを検める(&用件, 今) {
        返す(app, 相手, 部屋, 番号, 急ぎの返事::届かない(訳)).await;
        return;
    }
    let 鍵 = key_to_string(相手);
    let 帳 = crate::desk::連絡先の組();
    let 許している = 帳.iter().any(|(k, _)| *k == 鍵)
        || crate::delegate::控えを見て任されたか(&相手, &相手);
    let ほかを出している = 錠(&出している).is_some();
    let 最後 = 錠(&受けて鳴らした)
        .as_ref()
        .and_then(|m| m.get(&相手.to_bytes()).copied());
    let 触って = tokio::task::spawn_blocking(触ってからの秒).await.ok().flatten();
    if let Some(返事) = 鳴らさない訳(許している, ほかを出している, 最後, 触って, 今) {
        記録!("急ぎ: {} からの急ぎを鳴らしませんでした（{返事:?}）", crate::短く(&鍵));
        返す(app, 相手, 部屋, 番号, 返事).await;
        return;
    }
    let 機械 = 帳
        .iter()
        .find(|(k, _)| *k == 鍵)
        .map_or_else(|| crate::短く(&鍵), |(_, 名)| 名.clone());
    let 出す = 出している急ぎ {
        番号,
        場所: 用件.場所.clone(),
        やること: 用件.やること.clone(),
        期限: 用件.期限,
        誰から: 用件.誰から.clone(),
        見る場所: 用件.見る場所.clone(),
        機械: 機械.clone(),
        相手: Some(相手),
        部屋: Some(部屋),
    };
    *錠(&出している) = Some(出す.clone());
    錠(&受けて鳴らした)
        .get_or_insert_with(HashMap::new)
        .insert(相手.to_bytes(), 今);
    記録!("急ぎ: {機械} からの急ぎを出します（番号 {番号}）");
    前に出す(app, true);
    let _ = app.emit(EVENT_URGENT, Some(&出す));
    // **席（エージェント）にも渡す。**ターミナルだけを見ている人には、エージェントの最後の行が届き先になる
    let 本文 = format!(
        "{} 【急ぎ】{}を見てください／やること：{}／期限：{}／誰から：{}／見る場所：{}（{} から。画面を全画面にして鳴らしています。人にターミナルで伝えてください）",
        format!("@{}", warifu_desk::エージェントの呼び[0]),
        用件.場所,
        用件.やること,
        format!("あと {} 分", 用件.期限.saturating_sub(今).div_ceil(60)),
        用件.誰から,
        用件.見る場所,
        機械,
    );
    let 行 = crate::desk::聞いた_送った時刻で(&機械, &本文, Some(部屋.to_string()), false, None);
    crate::desk::配る(&app.state::<Bridge>(), 行);
    返す(app, 相手, 部屋, 番号, 急ぎの返事::鳴らしている).await;
    // **押すまで、間を置いて鳴らし続ける**（画面の音は、窓が後ろだと止められることがあるので、OS の音で）
    tauri::async_runtime::spawn(async move {
        while 錠(&出している).as_ref().is_some_and(|e| e.番号 == 番号) {
            tauri::async_runtime::spawn_blocking(音を出す);
            tokio::time::sleep(鳴らす間).await;
        }
    });
    // **期限が来たら、鳴らすのをやめて返す**
    let app = app.clone();
    let 待つ = 用件.期限.saturating_sub(今);
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(待つ)).await;
        終える(&app, 番号, 急ぎの返事::期限切れ).await;
    });
}

/// 出している急ぎを下げて、送った側へ答えを返す。もう下げていれば何もしない（`false`）。
async fn 終える(app: &AppHandle, 番号: u64, 返事: 急ぎの返事) -> bool {
    let 下げた = 錠(&出している).take_if(|e| e.番号 == 番号);
    let Some(下げた) = 下げた else {
        return false;
    };
    前に出す(app, false);
    let _ = app.emit(EVENT_URGENT, None::<出している急ぎ>);
    if let (Some(相手), Some(部屋)) = (下げた.相手, 下げた.部屋) {
        記録!("急ぎ: 番号 {番号} を下げました（{返事:?}）");
        返す(app, 相手, 部屋, 番号, 返事).await;
    }
    true
}

async fn 返す(app: &AppHandle, 相手: PublicKey, 部屋: MeetingId, 番号: u64, 返事: 急ぎの返事) {
    if let Err(e) = 送る(app, 相手, 部屋, 急ぎの種::答える { 番号, 返事 }).await {
        記録!("急ぎ: 答えを返せませんでした（{e}）");
    }
}

/// 窓を全画面でいちばん前に出す（`true`）／元に戻す（`false`）。
fn 前に出す(app: &AppHandle, 出す: bool) {
    let Some(窓) = app.get_webview_window("main") else {
        記録!("急ぎ: 窓が見つかりません");
        return;
    };
    let 結果 = if 出す {
        窓.show()
            .and_then(|()| 窓.unminimize())
            .and_then(|()| 窓.set_always_on_top(true))
            .and_then(|()| 窓.set_fullscreen(true))
            .and_then(|()| 窓.set_focus())
    } else {
        窓.set_fullscreen(false)
            .and_then(|()| 窓.set_always_on_top(false))
    };
    if let Err(e) = 結果 {
        記録!("急ぎ: 窓を動かせませんでした（{e}）");
    }
    if 出す {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Critical));
    }
}

/// 画面が立ち上がったときに、出している急ぎを取りに来る。
#[tauri::command]
pub(crate) fn urgent_current() -> Option<出している急ぎ> {
    錠(&出している).clone()
}

/// **人が押した**（［見た・いまやる］＝ `見た: true`／［いまは無理］＝ `false`）。
#[tauri::command]
pub(crate) async fn answer_urgent(app: AppHandle, 番号: u64, 見た: bool) -> Answer<()> {
    let 返事 = if 見た { 急ぎの返事::見た } else { 急ぎの返事::無理 };
    if 終える(&app, 番号, 返事).await {
        Ok(())
    } else {
        Err(Failure {
            message: "その急ぎは、もう下げています".into(),
            code: None,
        })
    }
}

/// 鳴らす間。
const 鳴らす間: Duration = Duration::from_secs(4);

/// OS の音を 1 回鳴らす。**鳴らせなくても落とさない**（記録にだけ残す）。
fn 音を出す() {
    #[cfg(target_os = "macos")]
    let 結果 = std::process::Command::new("afplay")
        .arg("/System/Library/Sounds/Sosumi.aiff")
        .status();
    #[cfg(windows)]
    let 結果 = {
        use std::os::windows::process::CommandExt as _;
        const 窓を出さない: u32 = 0x0800_0000;
        std::process::Command::new("rundll32.exe")
            .args(["user32.dll,MessageBeep"])
            .creation_flags(窓を出さない)
            .status()
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    let 結果: std::io::Result<std::process::ExitStatus> =
        Err(std::io::Error::other("この OS では鳴らしません"));
    if let Err(e) = 結果 {
        記録!("急ぎ: 音を出せませんでした（{e}）");
    }
}

// ───────────── 人が前に居るか ─────────────

/// 最後にキーかマウスを触ってからの秒。**分からなければ `None`**（そのときは鳴らす）。
fn 触ってからの秒() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        let 出 = std::process::Command::new("ioreg")
            .args(["-c", "IOHIDSystem", "-d", "4"])
            .output()
            .ok()?;
        ioreg_の触ってからの秒(&String::from_utf8_lossy(&出.stdout))
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const 窓を出さない: u32 = 0x0800_0000;
        let 式 = "Add-Type 'using System;using System.Runtime.InteropServices;public static class I{[StructLayout(LayoutKind.Sequential)]public struct L{public uint s;public uint t;}[DllImport(\"user32.dll\")]public static extern bool GetLastInputInfo(ref L l);public static uint S(){L l=new L();l.s=8;GetLastInputInfo(ref l);return ((uint)Environment.TickCount-l.t)/1000;}}';[I]::S()";
        let 出 = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", 式])
            .creation_flags(窓を出さない)
            .output()
            .ok()?;
        String::from_utf8_lossy(&出.stdout).trim().parse().ok()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        None
    }
}

/// `ioreg` の出力から `HIDIdleTime`（ナノ秒）を読んで秒にする。
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn ioreg_の触ってからの秒(出: &str) -> Option<u64> {
    let 行 = 出.lines().find(|l| l.contains("\"HIDIdleTime\""))?;
    let 値: u64 = 行.rsplit('=').next()?.trim().parse().ok()?;
    Some(値 / 1_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const 今: u64 = 1_800_000_000;

    fn 中(答え: 急ぎの答え) -> 送り中 {
        送り中 {
            番号: 3,
            宛: [7; 32],
            期限: 今 + 600,
            答え,
        }
    }

    #[test]
    fn 鳴っている間は_同じ相手なら続きを待ち_ほかへは送れない() {
        let 鳴 = 中(急ぎの答え::鳴らしている);
        assert_eq!(送れるか(Some(&鳴), None, &[7; 32], 今), 送りの判断::続きを待つ(3));
        assert!(matches!(
            送れるか(Some(&鳴), None, &[8; 32], 今),
            送りの判断::断る(_)
        ));
    }

    #[test]
    fn 答えが出るか期限を過ぎれば_次を送れる_ただし鳴ってから_1_時間は送れない() {
        let 見 = 中(急ぎの答え::見た);
        assert_eq!(送れるか(Some(&見), None, &[8; 32], 今), 送りの判断::送る);
        let 鳴 = 中(急ぎの答え::鳴らしている);
        assert_eq!(送れるか(Some(&鳴), None, &[8; 32], 今 + 601), 送りの判断::送る);
        let 断り = 送れるか(None, Some(今 - 60), &[8; 32], 今);
        assert_eq!(
            断り,
            送りの判断::断る(
                "急ぎは 1 時間に 1 回までです（あと 59 分）。電話など別の手を使ってください".to_owned()
            )
        );
        assert_eq!(送れるか(None, Some(今 - 鳴らす間の秒), &[8; 32], 今), 送りの判断::送る);
    }

    #[test]
    fn 許していない_出している_回数_居ないの順で鳴らさない() {
        assert!(matches!(
            鳴らさない訳(false, false, None, Some(0), 今),
            Some(急ぎの返事::届かない(_))
        ));
        assert!(matches!(
            鳴らさない訳(true, true, None, Some(0), 今),
            Some(急ぎの返事::届かない(_))
        ));
        assert!(matches!(
            鳴らさない訳(true, false, Some(今 - 10), Some(0), 今),
            Some(急ぎの返事::届かない(_))
        ));
        assert_eq!(
            鳴らさない訳(true, false, None, Some(900), 今),
            Some(急ぎの返事::居ない(900))
        );
        assert_eq!(鳴らさない訳(true, false, None, Some(30), 今), None);
        // 触ってからの秒が分からなければ鳴らす
        assert_eq!(鳴らさない訳(true, false, None, None, 今), None);
    }

    #[test]
    fn ioreg_から触ってからの秒を読む() {
        let 出 = "    | |   \"HIDIdleTime\" = 125000000000\n";
        assert_eq!(ioreg_の触ってからの秒(出), Some(125));
        assert_eq!(ioreg_の触ってからの秒("なし"), None);
    }
}
