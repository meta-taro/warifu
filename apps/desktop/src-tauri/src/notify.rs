//! 届いたことを、**窓の外へ押し出す。**
//!
//! 2026-09-07。こちらから押し出せなければ、チャットとしては機能しない。
//! ただし押し出しは**2 つの別の問題**に分かれる。**混ぜない。**
//!
//! | | いま |
//! |---|---|
//! | **A 人が気づかない**（窓が後ろ・別の作業中） | **ここで直す** |
//! | **B 相手が落ちていると、そもそも届かない** | **直らない。**預かり所が要る（D13 / D7） |
//!
//! B は度を超えるとうるさくなるので、今回は見送った（2026-09-07）。
//! **相手が起動していない間のものは、いまも消える。**
//!
//! # うるさくしないための 3 つ
//!
//! - **窓が前に居るときは鳴らさない。**見えているものを知らせない
//! - **本文を出さない。**通知はロック画面にも出る ——
//!   会議の中身をそこへ置かない（`warifu.log` に中身を書かないのと同じ筋）
//! - **短い間に何度も鳴らさない**

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter as _, Manager as _};
use tauri_plugin_notification::{NotificationExt as _, PermissionState};

/// 次に鳴らしてよくなるまでの間（秒）。
///
/// **1 通ごとに鳴らさない。**会話は続けて飛んでくるものなので、
/// 1 通ずつ鳴らすと、それだけで人の注意を使い切る（**D31** と同じ考え）。
const 鳴らす間隔の秒: u64 = 20;

/// 最後に鳴らした時刻（Unix 秒）。
static 最後に鳴らした: AtomicU64 = AtomicU64::new(0);

/// 発言が届いたことを知らせる。
///
/// **中身は渡さない。**渡す口を作らないので、うっかり出すこともない。
/// 題に**どの部屋か**、本文に**誰が**を出す（12-03）。鍵の頭と「届きました」だけでは、
/// 押す前に何の知らせか分からなかった。押して窓が前に出たら、その部屋を開く（[`前に出たら部屋を開く`]）。
pub fn 届いたと知らせる(app: &AppHandle, 誰から: &str, 部屋: Option<&str>) {
    if 前に居る(app) {
        // 見えている。**知らせる必要が無い**
        return;
    }
    if !間が空いた() {
        return;
    }

    // **窓そのものにも合図する。**通知が切られていても、これは効く
    // （macOS は Dock が跳ね、Windows はタスクバーが光る）。核の口なので依存が増えない
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }

    部屋の知らせを出す(app, 部屋, &format!("{誰から} が発言しました"));
}

/// **画像が届いた**ことを知らせる（12-03）。決まりは発言と同じ。
pub fn 画像が届いたと知らせる(app: &AppHandle, 誰から: &str, 部屋: Option<&str>) {
    if 前に居る(app) || !間が空いた() {
        return;
    }
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
    部屋の知らせを出す(app, 部屋, &format!("{誰から} が画像を送りました"));
}

/// **`@名前` で呼ばれた**ことを知らせる（0.1.35・メンション）。
///
/// 呼ばれたものは**間を空けずに鳴らす** —— 届いた知らせのすぐ後でも、呼ばれたことは落とさない。
/// 窓が前に居るときは鳴らさない（画面の行に印が付く）。中身は出さない。
pub fn 呼ばれたと知らせる(app: &AppHandle, 誰から: &str, 部屋: Option<&str>) {
    if 前に居る(app) {
        return;
    }
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Critical));
    }
    部屋の知らせを出す(app, 部屋, &format!("{誰から} があなたを呼んでいます"));
}

/// 知らせを押して窓が前に出たら開く部屋と、知らせた時刻（Unix 秒）。
static 知らせた部屋: Mutex<Option<(String, u64)>> = Mutex::new(None);

/// 知らせてから、押されたとみなす間（秒）。過ぎてから窓を前に出しても、部屋は移さない。
/// 長くすると、知らせを押さずに自分で窓へ戻った人の部屋まで移してしまう。
const 押されたとみなす秒: u64 = 120;

/// 部屋の発言の知らせを出し、**押されたら開く部屋**として控える。
fn 部屋の知らせを出す(app: &AppHandle, 部屋: Option<&str>, 本文: &str) {
    let 題 = 部屋.map_or_else(|| "warifu".to_owned(), 部屋の題);
    if 題を付けて出す(app, &題, 本文)
        && let Some(id) = 部屋
        && let Ok(mut 控え) = 知らせた部屋.lock()
    {
        *控え = Some((id.to_owned(), crate::now_secs()));
    }
}

/// 知らせの題にする部屋の呼び方。名前が付いていれば名前、無ければ id の頭。
fn 部屋の題(id: &str) -> String {
    部屋の呼び方(&crate::room_name::room_names(), id)
}

fn 部屋の呼び方(
    名前たち: &std::collections::HashMap<String, String>, id: &str
) -> String {
    match 名前たち.get(id).map(|n| n.trim()).filter(|n| !n.is_empty()) {
        Some(名) => 名.to_owned(),
        None => format!("ルーム {}…", id.chars().take(8).collect::<String>()),
    }
}

/// 知らせに出す差出人の名。**鍵を出さない**（人には読めない）。
///
/// 席の札 → 連絡先の呼び名 → 相手の名乗り の順。どれも無ければ鍵の頭。
#[must_use]
pub fn 差出人の名(
    帳: &[(String, String)],
    名乗り: Option<&str>,
    鍵: &str,
    札: Option<&str>,
) -> String {
    let 空でない = |s: Option<&str>| {
        s.map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    if let Some(札) = 空でない(札) {
        return 札;
    }
    if let Some((_, 名)) = 帳.iter().find(|(k, _)| k == 鍵) {
        if let Some(名) = 空でない(Some(名)) {
            return 名;
        }
    }
    空でない(名乗り).unwrap_or_else(|| crate::短く(鍵))
}

/// **窓が前に出たら、知らせた部屋を開く**（12-03）。
///
/// OS の知らせを押すと、窓が前に出る（macOS は app が前に、Windows は 2 つ目の起動が窓を前に出す）。
/// 押されたかを直に受ける口は OS ごとに違うので、**知らせてから間もなく窓が前に出た**ことで読む。
/// 1 回開いたら控えを消す（あとで窓を前にしても、勝手に部屋を移さない）。
pub fn 前に出たら部屋を開く(app: &AppHandle) {
    let Some(id) = 開く部屋を引く(crate::now_secs()) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let bridge = app.state::<crate::Bridge>();
        if crate::部屋を見る(&bridge, &id).await {
            記録!("通知: 押されたので、知らせた部屋を開きました");
            let _ = app.emit(crate::EVENT_LOOK, ());
        }
    });
}

fn 開く部屋を引く(今: u64) -> Option<String> {
    let mut 控え = 知らせた部屋.lock().ok()?;
    let (id, いつ) = 控え.take()?;
    (今.saturating_sub(いつ) <= 押されたとみなす秒).then_some(id)
}

/// **人に決めてもらうことがある**と知らせる（鍵の手渡し・2026-10-20）。
///
/// 承認の帯は窓の中に出る。**窓が後ろにあると、帯が出ていることに気づけない。**
/// 窓が前に居るときは鳴らさない（帯が見えている）。
pub fn 承認を頼む(app: &AppHandle, 本文: &str) {
    if 前に居る(app) || !間が空いた() {
        return;
    }
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Critical));
    }
    知らせを出す(app, 本文);
}

/// **札の頼みが来たら、窓を前に出す**（0.1.57）。
///
/// 頼みは窓の中の窓（ポップアップ）に出る。窓が後ろや最小化のままだと、人は頼みに気づけず、
/// 席は待ち続けた。前に出したうえで、OS の知らせも出す（画面の前に居なくても、戻ったときに分かる）。
pub fn 札の頼みで前に出す(app: &AppHandle, 本文: &str) {
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.unminimize();
        let _ = 窓.show();
        let _ = 窓.set_focus();
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Critical));
    }
    知らせを出す(app, 本文);
}

/// **誰かがルームに入った**ことを知らせる（2026-10-20）。
///
/// 連絡先から呼ばれた側は、知り合いなら人に聞かずにルームへ入る。
/// **鳴らさないと、呼んだ相手だけが画面の前で待つことになる。**
/// 届いたときと同じく、窓が前に居るときは鳴らさず、短い間に何度も鳴らさない。
pub fn 入ったと知らせる(app: &AppHandle, 誰: &str) {
    if 前に居る(app) || !間が空いた() {
        return;
    }
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
    知らせを出す(app, &format!("{誰} がルームに入りました"));
}

/// **中継に届いていない**と知らせる（0.1.74）。**いつも鳴らす**（1 起動に 1 度だけ呼ばれる）。
pub fn 中継に届いていないと知らせる(app: &AppHandle) {
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
    知らせを出す(
        app,
        "中継に届いていません。別の網に居る相手とは、つながれません",
    );
}

/// **長く戻らない人がいる**と知らせる（0.1.28）。窓が前に居るときは鳴らさない。
pub fn 不在を知らせる(app: &AppHandle, 誰: &str, 分: u64) {
    if 前に居る(app) || !間が空いた() {
        return;
    }
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
    知らせを出す(app, &format!("{誰} が {分} 分、ルームに戻っていません"));
}

/// **エージェントがルームキーで入った**（0.1.30）。**いつも鳴らす**（間を空けない・前に居ても）。
///
/// 人が画面の前に居なくても入れる口なので、**入ったことは必ず人に見せる**
/// （流れてきた鍵で入れられたなら、人が気づいて抜けられるように）。
pub fn エージェントが入ったと知らせる(app: &AppHandle, 誰: &str, 主催: &str) {
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
    知らせを出す(
        app,
        &format!(
            "{誰} がルームキーで別のルームへ入りました（主催 {主催}）。心当たりが無ければ、そのルームを抜けてください"
        ),
    );
}

/// **エージェントが住所から連絡先を足したら、人に必ず知らせる**（0.1.33）。
///
/// 戸口にも載せるので、その相手は鍵なしでこの PC を呼べるようになる。心当たりが無ければ人が降ろす。
pub fn エージェントが連絡先を足したと知らせる(
    app: &AppHandle,
    誰: &str,
    名前: &str,
    鍵の頭: &str,
) {
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
    知らせを出す(
        app,
        &format!(
            "{誰} が「{名前}」（{鍵の頭}）を連絡先に足しました。この相手は鍵なしでこの PC を呼べます。心当たりが無ければ、連絡帳から降ろしてください"
        ),
    );
}

fn 前に居る(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false)
}

fn 間が空いた() -> bool {
    let 今 = crate::now_secs();
    let 前 = 最後に鳴らした.load(Ordering::Relaxed);
    if 今.saturating_sub(前) < 鳴らす間隔の秒 {
        return false;
    }
    最後に鳴らした.store(今, Ordering::Relaxed);
    true
}

/// OS の通知を出す。**出せなくても止めない。**
///
/// 人が通知を切っていることも、まだ許していないこともある。
/// **そのときは Dock が跳ねるだけで済ませる** —— 会議は続く。
fn 知らせを出す(app: &AppHandle, 本文: &str) {
    題を付けて出す(app, "warifu", 本文);
}

/// 題を付けて OS の通知を出す。出せたら `true`。
fn 題を付けて出す(app: &AppHandle, 題: &str, 本文: &str) -> bool {
    let 口 = app.notification();
    // 許可を尋ねるのは 1 回だけ。**断られたら、もう尋ねない**（D31 と同じ構え）
    if matches!(口.permission_state(), Ok(PermissionState::Prompt)) {
        let _ = 口.request_permission();
    }
    if !matches!(口.permission_state(), Ok(PermissionState::Granted)) {
        記録!("通知: 許可が無いので出さない（窓の合図だけ）");
        return false;
    }
    // **会話の本文を入れない。**誰が・どの部屋で・何が起きたかだけ。通知はロック画面にも出る
    match 口.builder().title(題).body(本文).show() {
        Ok(()) => true,
        Err(e) => {
            記録!("通知: 出せませんでした: {e}");
            false
        }
    }
}

#[cfg(test)]
mod 試験 {
    use super::*;

    fn 帳() -> Vec<(String, String)> {
        vec![("KEYAAAAAAAAAAAAAAAA".to_owned(), "経理の机".to_owned())]
    }

    #[test]
    fn 席の札があれば札で呼ぶ() {
        assert_eq!(
            差出人の名(
                &帳(),
                Some("名乗り"),
                "KEYAAAAAAAAAAAAAAAA",
                Some("割符（ZenBook）")
            ),
            "割符（ZenBook）"
        );
    }

    #[test]
    fn 人の発言は呼び名を名乗りより先に使う() {
        assert_eq!(
            差出人の名(&帳(), Some("名乗り"), "KEYAAAAAAAAAAAAAAAA", None),
            "経理の机"
        );
    }

    #[test]
    fn 呼び名が無ければ名乗りを使う() {
        assert_eq!(
            差出人の名(&帳(), Some(" 花子 "), "KEYBBBBBBBBBBBBBBBB", None),
            "花子"
        );
    }

    #[test]
    fn 何も無ければ鍵の頭だけ() {
        assert_eq!(
            差出人の名(&帳(), None, "KEYBBBBBBBBBBBBBBBB", None),
            "KEYBBBBBBBBB…"
        );
    }

    #[test]
    fn 部屋は名前があれば名前_無ければ_id_の頭() {
        let mut 名 = std::collections::HashMap::new();
        名.insert("ROOMAAAAAAAAAAAA".to_owned(), "クラスメイト".to_owned());
        assert_eq!(部屋の呼び方(&名, "ROOMAAAAAAAAAAAA"), "クラスメイト");
        assert_eq!(部屋の呼び方(&名, "ROOMBBBBBBBBBBBB"), "ルーム ROOMBBBB…");
    }

    #[test]
    fn 知らせてから間もなく前に出たら_その部屋を開き_2_度目は開かない() {
        *知らせた部屋.lock().unwrap() = Some(("ROOMAAAA".to_owned(), 1000));
        assert_eq!(
            開く部屋を引く(1000 + 押されたとみなす秒),
            Some("ROOMAAAA".to_owned())
        );
        assert_eq!(開く部屋を引く(1001 + 押されたとみなす秒), None);
        *知らせた部屋.lock().unwrap() = Some(("ROOMAAAA".to_owned(), 1000));
        assert_eq!(開く部屋を引く(1001 + 押されたとみなす秒), None);
    }
}
