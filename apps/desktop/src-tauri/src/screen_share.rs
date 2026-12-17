//! **画面を見る**（0.1.75）。ルームの機械の画面を、割符の窓で見る。
//!
//! ノート PC を持ち歩いていても、割符がルームをつないでいれば、置いてきた機械の画面が見られる
//! （次の段で、マウスとキーで操作できるようにする）。
//!
//! - **見せるかを決めるのは、見せる側の機械。**その人が「任せる相手」にした機械にだけ見せる
//! - **直接の線でだけ運ぶ。**主催ごしの頼みは受けない（主催は差出人を名乗れるので、確かめられない）
//! - 見せている間は、見せている側の画面に帯と［止める］を出す。任せるのを取り消したら、その場でやめる
//! - 画面は撮った絵（JPEG・幅 1280 まで・1 秒に 5 枚まで）を `Notice::画面` で送る。
//!   線が詰まっていれば、その 1 枚は送らずに捨てる（会話の発言を待たせない）
//! - 古い版の機械は知らない知らせとして読み飛ばす（頼んでも何も返らないので、見る側は時間で諦める）

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_meeting::{MeetingId, Notice, SCREEN_FRAME_MAX, 画面の種};

use crate::{Bridge, key_to_string};

/// 画面へ出す知らせの名。
pub(crate) const EVENT_SCREEN: &str = "warifu://screen";

/// 1 枚ごとの間（1 秒に 5 枚）。
const 間: Duration = Duration::from_millis(200);

/// 送る絵の幅の上限。
const 幅の上限: u32 = 1280;

/// 任せるのを取り消していないかを、これだけの枚数ごとに見直す（約 5 秒）。
const 見直す枚数: u32 = 25;

/// 線の送り口に、これだけの空きが無ければその 1 枚は捨てる（送り口は 32 通）。
const 要る空き: usize = 24;

/// 送る前に頼みの返りを待つ長さ。
const 送りの待ち: Duration = Duration::from_secs(5);

/// **画面へ渡す形。**`kind` は `sharing`・`share_stopped`・`frame`・`refused`・`stopped`。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct 画面の様子 {
    kind: &'static str,
    /// 相手の機械の鍵（全文）。
    peer: String,
    /// どのルームか。
    room: String,
    /// 断られた訳（`refused`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    /// 画面の 1 枚（`data:image/jpeg;base64,…`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    frame: Option<String>,
}

impl 画面の様子 {
    fn new(kind: &'static str, peer: PublicKey, room: MeetingId) -> Self {
        Self {
            kind,
            peer: key_to_string(peer),
            room: room.to_string(),
            reason: None,
            frame: None,
        }
    }
}

/// いま見せている相手。**1 人だけ**（2 人目の頼みは断る）。
struct 見せ中 {
    相手: PublicKey,
    部屋: MeetingId,
    止め: Arc<AtomicBool>,
}

static 見せている: Mutex<Option<見せ中>> = Mutex::new(None);
static 見ている: Mutex<Option<(PublicKey, MeetingId)>> = Mutex::new(None);

fn 錠<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// **見せない訳**（純粋・試験で見る）。見せてよければ `None`。
///
/// - `直接`：頼みが直接の線で届いたか（差出人が線の相手）
/// - `任せている`：この機械の人が、頼んだ機械を「任せる相手」にしているか
/// - `撮れる`：OS が画面を撮ることを許しているか（mac の画面収録）
/// - `ほかへ見せている`：いま別の相手に見せているか
#[must_use]
pub(crate) fn 見せない訳(
    直接: bool,
    任せている: bool,
    撮れる: bool,
    ほかへ見せている: bool,
) -> Option<&'static str> {
    if !直接 {
        return Some(
            "主催ごしの頼みでは画面を見せません。この機械と直接つながってから頼んでください",
        );
    }
    if !任せている {
        return Some(
            "この機械の人が、あなたの機械を「任せる相手」にしていません。見せる側の割符の連絡帳で任せてもらってください",
        );
    }
    if !撮れる {
        return Some(
            "この機械は、割符が画面を撮ることを OS で許していません（mac はシステム設定の「画面収録」で割符を入れてください）",
        );
    }
    if ほかへ見せている {
        return Some("この機械は、いまほかの相手に画面を見せています");
    }
    None
}

/// **OS が画面を撮ることを許しているか。**mac は画面収録の許し。まだなら、許しを求める窓を 1 度出す。
#[cfg(target_os = "macos")]
fn 撮れるか() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
    }
    // SAFETY: 引数の無い問い合わせ。macOS 10.15 から在る
    if unsafe { CGPreflightScreenCaptureAccess() } {
        return true;
    }
    // SAFETY: 同上。許しを求める窓を出すだけで、すぐ返る（許されても、立ち上げ直すまで偽のことがある）
    unsafe { CGRequestScreenCaptureAccess() }
}

#[cfg(not(target_os = "macos"))]
fn 撮れるか() -> bool {
    true
}

/// **画面を 1 枚撮って、送れる JPEG にする。**幅を縮め、大きすぎれば質を落とす。
fn 一枚撮る() -> Result<Vec<u8>, String> {
    let 画面たち = xcap::Monitor::all().map_err(|e| format!("画面が見つかりません: {e}"))?;
    let 画面 = 画面たち
        .iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or_else(|| 画面たち.first())
        .ok_or("画面が見つかりません")?;
    let 絵 = 画面
        .capture_image()
        .map_err(|e| format!("画面を撮れません: {e}"))?;
    let 絵 = image::DynamicImage::ImageRgba8(絵);
    let 絵 = if 絵.width() > 幅の上限 {
        let 高さ = u32::try_from(
            u64::from(絵.height()) * u64::from(幅の上限) / u64::from(絵.width().max(1)),
        )
        .unwrap_or(u32::MAX)
        .max(1);
        絵.resize_exact(幅の上限, 高さ, image::imageops::FilterType::Triangle)
    } else {
        絵
    };
    let 絵 = image::DynamicImage::ImageRgb8(絵.to_rgb8());
    jpeg_に収める(&絵)
}

/// **JPEG にして [`SCREEN_FRAME_MAX`] に収める。**質を下げても収まらなければ誤り。
fn jpeg_に収める(絵: &image::DynamicImage) -> Result<Vec<u8>, String> {
    for 質 in [70u8, 55, 40, 25] {
        let mut 塊 = Vec::new();
        let 書き手 = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut 塊, 質);
        絵.write_with_encoder(書き手)
            .map_err(|e| format!("JPEG にできません: {e}"))?;
        if 塊.len() <= SCREEN_FRAME_MAX {
            return Ok(塊);
        }
    }
    Err("画面の 1 枚が大きすぎて送れません".to_owned())
}

/// 相手への直接の線の送り口。無ければ `None`（主催ごしにしか届かない相手）。
async fn 直接の線(
    app: &AppHandle,
    相手: PublicKey,
) -> Option<tokio::sync::mpsc::Sender<Notice>> {
    let bridge = app.state::<Bridge>();
    bridge.outbound.lock().await.get(&相手.to_bytes()).cloned()
}

/// 直接の線へ 1 通送る（待つのは [`送りの待ち`] まで）。
async fn 送る(
    app: &AppHandle,
    相手: PublicKey,
    部屋: MeetingId,
    種: 画面の種,
) -> Result<(), String> {
    let 線 = 直接の線(app, 相手)
        .await
        .ok_or("この機械とは直接つながっていません（主催ごしでは画面を見られません）")?;
    let 自分 = app.state::<Bridge>().device.public_key();
    let 知らせ = Notice::画面 {
        meeting: 部屋,
        from: 自分,
        宛: 相手,
        種,
    };
    tokio::time::timeout(送りの待ち, 線.send(知らせ))
        .await
        .map_err(|_| "線が詰まっていて送れませんでした".to_owned())?
        .map_err(|_| "線が切れていて送れませんでした".to_owned())
}

/// **相手から画面の知らせが届いた。**差出人が線の相手で、宛が自分のときだけ読む。
pub(crate) async fn 届いた(app: &AppHandle, 線の相手: PublicKey, 知らせ: Notice) {
    let Notice::画面 {
        meeting,
        from,
        宛,
        種,
    } = 知らせ
    else {
        return;
    };
    let 自分 = app.state::<Bridge>().device.public_key();
    if 宛 != 自分 {
        return;
    }
    let 直接 = from == 線の相手;
    match 種 {
        画面の種::頼む => 頼まれた(app, from, meeting, 直接).await,
        // 見る側の知らせは、直接の線から来た分だけ受ける
        _ if !直接 => 記録!("画面: 主催ごしに届いた画面の知らせを捨てました"),
        画面の種::一枚(中身) => {
            if *錠(&見ている) != Some((from, meeting)) {
                return;
            }
            let mut 様子 = 画面の様子::new("frame", from, meeting);
            様子.frame = Some(format!("data:image/jpeg;base64,{}", base64_にする(&中身)));
            let _ = app.emit(EVENT_SCREEN, 様子);
        }
        画面の種::断る(訳) => {
            if 錠(&見ている).take_if(|v| *v == (from, meeting)).is_none() {
                return;
            }
            記録!(
                "画面: {} に断られました（{訳}）",
                crate::短く(&key_to_string(from))
            );
            let mut 様子 = 画面の様子::new("refused", from, meeting);
            様子.reason = Some(訳);
            let _ = app.emit(EVENT_SCREEN, 様子);
        }
        画面の種::止める => {
            if let Some(中) = 錠(&見せている).as_ref()
                && 中.相手 == from
            {
                中.止め.store(true, Ordering::SeqCst);
            }
            if 錠(&見ている).take_if(|v| v.0 == from).is_some() {
                let _ = app.emit(EVENT_SCREEN, 画面の様子::new("stopped", from, meeting));
            }
        }
    }
}

fn base64_にする(中身: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(中身)
}

/// **見せてと頼まれた。**見せてよければ撮って送り始め、だめなら訳を添えて断る。
async fn 頼まれた(app: &AppHandle, 相手: PublicKey, 部屋: MeetingId, 直接: bool) {
    let 任せている = 直接 && crate::delegate::控えを見て任されたか(&相手, &相手);
    let ほかへ = 錠(&見せている).as_ref().is_some_and(|中| 中.相手 != 相手);
    let 撮れる = 直接 && 任せている && tokio::task::spawn_blocking(撮れるか).await.unwrap_or(false);
    if let Some(訳) = 見せない訳(直接, 任せている, 撮れる, ほかへ) {
        記録!(
            "画面: {} の頼みを断りました（{訳}）",
            crate::短く(&key_to_string(相手))
        );
        if 直接 && let Err(e) = 送る(app, 相手, 部屋, 画面の種::断る(訳.to_owned())).await
        {
            記録!("画面: 断りを送れませんでした（{e}）");
        }
        return;
    }
    let 止め = Arc::new(AtomicBool::new(false));
    {
        let mut 中 = 錠(&見せている);
        if let Some(前) = 中.as_ref() {
            // 同じ相手が頼み直した：前の送りを止めて、送り直す
            前.止め.store(true, Ordering::SeqCst);
        }
        *中 = Some(見せ中 {
            相手,
            部屋,
            止め: 止め.clone(),
        });
    }
    記録!(
        "画面: {} に画面を見せ始めます",
        crate::短く(&key_to_string(相手))
    );
    let _ = app.emit(EVENT_SCREEN, 画面の様子::new("sharing", 相手, 部屋));
    tokio::spawn(送り続ける(app.clone(), 相手, 部屋, 止め));
}

/// **撮って送り続ける。**止められる・線が切れる・任せるのを取り消す・撮れなくなるまで。
async fn 送り続ける(
    app: AppHandle, 相手: PublicKey, 部屋: MeetingId, 止め: Arc<AtomicBool>
) {
    let 自分 = app.state::<Bridge>().device.public_key();
    let mut 枚 = 0u32;
    let 終わった訳 = loop {
        if 止め.load(Ordering::SeqCst) {
            break "止めました";
        }
        枚 = 枚.wrapping_add(1);
        if 枚 % 見直す枚数 == 0 && !crate::delegate::控えを見て任されたか(&相手, &相手)
        {
            break "任せるのを取り消しました";
        }
        let Some(線) = 直接の線(&app, 相手).await else {
            break "線が切れました";
        };
        if 線.capacity() >= 要る空き {
            match tokio::task::spawn_blocking(一枚撮る).await {
                Ok(Ok(絵)) => {
                    let 知らせ = Notice::画面 {
                        meeting: 部屋,
                        from: 自分,
                        宛: 相手,
                        種: 画面の種::一枚(絵),
                    };
                    // 詰まっていれば、その 1 枚は捨てる（次の 1 枚が新しい）
                    let _ = 線.try_send(知らせ);
                }
                Ok(Err(e)) => {
                    記録!("画面: {e}");
                    break "画面を撮れません";
                }
                Err(_) => break "画面を撮れません",
            }
        }
        tokio::time::sleep(間).await;
    };
    記録!(
        "画面: {} に見せるのをやめました（{終わった訳}）",
        crate::短く(&key_to_string(相手))
    );
    {
        let mut 中 = 錠(&見せている);
        if 中.as_ref().is_some_and(|v| Arc::ptr_eq(&v.止め, &止め)) {
            *中 = None;
        }
    }
    let _ = 送る(&app, 相手, 部屋, 画面の種::止める).await;
    let _ = app.emit(EVENT_SCREEN, 画面の様子::new("share_stopped", 相手, 部屋));
}

fn 鍵を読む(鍵: &str) -> Result<PublicKey, String> {
    use std::str::FromStr as _;
    PublicKey::from_str(鍵.trim()).map_err(|_| "相手の鍵が読めません".to_owned())
}

fn ルームを読む(部屋: &str) -> Result<MeetingId, String> {
    use std::str::FromStr as _;
    MeetingId::from_str(部屋.trim()).map_err(|_| "ルームが読めません".to_owned())
}

/// **相手の画面を見せてと頼む**（見る側）。直接の線が無ければ断る。
#[tauri::command]
pub(crate) async fn screen_view(app: AppHandle, peer: String, room: String) -> Result<(), String> {
    let 相手 = 鍵を読む(&peer)?;
    let 部屋 = ルームを読む(&room)?;
    let 前 = 錠(&見ている).replace((相手, 部屋));
    if let Some((前の相手, 前の部屋)) = 前
        && 前の相手 != 相手
    {
        let _ = 送る(&app, 前の相手, 前の部屋, 画面の種::止める).await;
    }
    記録!(
        "画面: {} に画面を見せてと頼みます",
        crate::短く(&key_to_string(相手))
    );
    if let Err(e) = 送る(&app, 相手, 部屋, 画面の種::頼む).await {
        錠(&見ている).take_if(|v| *v == (相手, 部屋));
        return Err(e);
    }
    Ok(())
}

/// **見るのをやめる**（見る側）。
#[tauri::command]
pub(crate) async fn screen_view_stop(app: AppHandle) -> Result<(), String> {
    let Some((相手, 部屋)) = 錠(&見ている).take() else {
        return Ok(());
    };
    送る(&app, 相手, 部屋, 画面の種::止める).await
}

/// **見せるのをやめる**（見せる側の［止める］）。
#[tauri::command]
pub(crate) fn screen_share_stop() {
    if let Some(中) = 錠(&見せている).as_ref() {
        中.止め.store(true, Ordering::SeqCst);
    }
}

/// **いま見せている相手**（画面を開き直したときに帯を戻す）。見せていなければ `None`。
#[tauri::command]
pub(crate) fn screen_share_state() -> Option<画面の様子> {
    錠(&見せている)
        .as_ref()
        .map(|中| 画面の様子::new("sharing", 中.相手, 中.部屋))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 見せるのは_直接の線で_任せた相手に_撮れて_ほかへ見せていないときだけ() {
        assert_eq!(見せない訳(true, true, true, false), None);
        assert!(
            見せない訳(false, true, true, false)
                .unwrap()
                .contains("主催ごし")
        );
        assert!(
            見せない訳(true, false, true, false)
                .unwrap()
                .contains("任せる相手")
        );
        assert!(
            見せない訳(true, true, false, false)
                .unwrap()
                .contains("画面収録")
        );
        assert!(
            見せない訳(true, true, true, true)
                .unwrap()
                .contains("ほかの相手")
        );
        // 主催ごしなら、任せていても見せない（差出人を確かめられない）
        assert!(
            見せない訳(false, true, true, true)
                .unwrap()
                .contains("主催ごし")
        );
    }

    #[test]
    fn 断る訳はどれも運べる長さに収まる() {
        for 組 in [
            (false, true, true, false),
            (true, false, true, false),
            (true, true, false, false),
            (true, true, true, true),
        ] {
            let 訳 = 見せない訳(組.0, 組.1, 組.2, 組.3).unwrap();
            assert!(訳.len() <= warifu_meeting::SCREEN_REASON_MAX, "{訳}");
        }
    }

    #[test]
    fn 大きな画面も_送れる大きさの_jpeg_に収まる() {
        // 細かい模様（縮めにくい絵）でも、幅 1280 の JPEG にすれば上限に収まる
        let 絵 = image::RgbImage::from_fn(1280, 800, |x, y| {
            image::Rgb([
                (x * 7 % 256) as u8,
                (y * 13 % 256) as u8,
                ((x ^ y) % 256) as u8,
            ])
        });
        let 塊 = jpeg_に収める(&image::DynamicImage::ImageRgb8(絵)).unwrap();
        assert!(塊.len() <= SCREEN_FRAME_MAX);
        assert!(塊.starts_with(&[0xFF, 0xD8, 0xFF]));
    }
}
