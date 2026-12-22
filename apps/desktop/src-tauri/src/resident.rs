//! **窓を閉じても、割符を後ろで動かし続ける**（0.1.77）。
//!
//! ほかの機械とつながっているのは、この画面のアプリだけである。エージェントの口（`warifu mcp`）は
//! このアプリの受け口に話しかけているだけなので、**アプリが終わると、その機械には何も届かない。**
//! 前は窓を閉じるとアプリごと終わっていたので、画面を開かない人の機械には、急ぎの呼び出しも届かなかった。
//!
//! - 窓を閉じたら、**隠すだけにする。**終わるのは、帯の印（mac はメニューバー・Windows は通知領域）の［終わる］から
//! - **PC を立ち上げたら、割符も起動する。**初めて動いたときに 1 回だけ入れ、人が外したら外したままにする

use std::path::Path;

use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager as _, Runtime};
use tauri_plugin_autostart::ManagerExt as _;

/// 帯の印の id。言葉を差し替えるときに引く。
pub const 帯の印: &str = "resident";
const 開く_ID: &str = "resident.open";
const 終わる_ID: &str = "resident.quit";

/// 自動で起動を入れたことの控え（身元と同じ置き場所）。**中身は使わない。在るかだけを見る。**
const 入れた控え: &str = "autostart-once";

/// 帯の印のメニューに出す文言。
pub struct 帯の文言 {
    pub 開く: &'static str,
    pub 終わる: &'static str,
    pub 題: &'static str,
}

/// 対応ロケールは OS のメニューと同じ 4 つ。知らないものは英語へ落とす。
#[must_use]
pub fn 帯の文言(locale: &str) -> 帯の文言 {
    match locale {
        "ja" => 帯の文言 {
            開く: "割符を開く",
            終わる: "終わる",
            題: "割符（後ろで動いています）",
        },
        "zh" => 帯の文言 {
            開く: "打开 warifu",
            終わる: "退出",
            題: "warifu（正在后台运行）",
        },
        "ko" => 帯の文言 {
            開く: "warifu 열기",
            終わる: "종료",
            題: "warifu (백그라운드에서 실행 중)",
        },
        _ => 帯の文言 {
            開く: "Open warifu",
            終わる: "Quit",
            題: "warifu (running in the background)",
        },
    }
}

/// **起動のときに、自動で起動を入れるか。**
///
/// - 一度入れたなら、もう触らない —— 人が外したら、外したままにする
/// - 試しの身元（`WARIFU_HOME`）や手元で建てた版では入れない。試しの割符が、PC を立ち上げるたびに起動してしまう
#[must_use]
pub fn 自動で起動を入れるか(
    入れたことがある: bool,
    試しの身元: bool,
    手元の建て: bool,
) -> bool {
    !入れたことがある && !試しの身元 && !手元の建て
}

/// 窓を出して前へ。
pub fn 窓を出す<R: Runtime>(app: &AppHandle<R>) {
    if let Some(窓) = app.get_webview_window("main") {
        let _ = 窓.unminimize();
        let _ = 窓.show();
        let _ = 窓.set_focus();
    }
}

/// 帯の印を立てる。言葉は、画面が言語を言ってきたら [`帯の言葉を替える`] で差し替える。
pub fn 帯を立てる<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let 文言 = 帯の文言("en");
    let mut 組 = TrayIconBuilder::with_id(帯の印)
        .menu(&帯のメニュー(app, &文言)?)
        .tooltip(文言.題)
        // 左を押したら窓を出す。メニューは右で出す（mac は左でもメニュー）
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            開く_ID => 窓を出す(app),
            終わる_ID => {
                記録!("終わり方: 帯の［終わる］が押されました");
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                窓を出す(tray.app_handle());
            }
        });
    if let Some(絵) = app.default_window_icon() {
        組 = 組.icon(絵.clone());
    }
    組.build(app)?;
    Ok(())
}

fn 帯のメニュー<R: Runtime>(
    app: &AppHandle<R>,
    文言: &帯の文言,
) -> tauri::Result<tauri::menu::Menu<R>> {
    let 開く = MenuItemBuilder::with_id(開く_ID, 文言.開く).build(app)?;
    let 終わる = MenuItemBuilder::with_id(終わる_ID, 文言.終わる).build(app)?;
    MenuBuilder::new(app)
        .item(&開く)
        .separator()
        .item(&終わる)
        .build()
}

/// 帯の印の言葉を、画面の言語に合わせる。**メインスレッドで呼ぶ。**
pub fn 帯の言葉を替える<R: Runtime>(app: &AppHandle<R>, locale: &str) {
    let Some(帯) = app.tray_by_id(帯の印) else {
        return;
    };
    let 文言 = 帯の文言(locale);
    match 帯のメニュー(app, &文言) {
        Ok(m) => {
            if let Err(e) = 帯.set_menu(Some(m)) {
                記録!("帯の印のメニューを差し替えられませんでした: {e}");
            }
        }
        Err(e) => 記録!("帯の印のメニューを組めませんでした: {e}"),
    }
    let _ = 帯.set_tooltip(Some(文言.題));
}

/// 起動のときに 1 回だけ、自動で起動を入れる。
pub fn 初めてなら自動で起動を入れる<R: Runtime>(
    app: &AppHandle<R>, 置き場: &Path
) {
    let 控え = 置き場.join(入れた控え);
    let 入れる = 自動で起動を入れるか(
        控え.exists(),
        std::env::var_os(warifu_vault::HOME_ENV).is_some(),
        cfg!(debug_assertions),
    );
    if !入れる {
        return;
    }
    match app.autolaunch().enable() {
        Ok(()) => {
            記録!("PC を立ち上げたら割符も起動するようにしました（初めての起動）");
            控えを書く(&控え);
        }
        Err(e) => 記録!("自動で起動を入れられませんでした: {e}"),
    }
}

fn 控えを書く(控え: &Path) {
    if let Err(e) = std::fs::write(控え, b"1") {
        // 書けなくても動きは変わらない。次の起動でもう一度入れに行くだけ
        記録!("自動で起動の控えを書けませんでした: {e}");
    }
}

/// 画面の設定から：いま入っているか。
#[tauri::command]
pub fn autostart_get(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

/// 画面の設定から：入れる／外す。**人が選んだことを控える**ので、次の起動で勝手に戻さない。
#[tauri::command]
pub fn autostart_set(app: AppHandle, on: bool) -> Result<(), String> {
    let 口 = app.autolaunch();
    if on { 口.enable() } else { 口.disable() }.map_err(|e| e.to_string())?;
    if let Ok(vault) = warifu_vault::Vault::default_location() {
        控えを書く(&vault.dir().join(入れた控え));
    }
    記録!(
        "PC を立ち上げたときの起動を{}にしました",
        if on { "入れる" } else { "外す" }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 初めての本番だけ入れる() {
        assert!(自動で起動を入れるか(false, false, false));
    }

    #[test]
    fn 一度入れたら_人が外しても戻さない() {
        assert!(!自動で起動を入れるか(true, false, false));
    }

    #[test]
    fn 試しの身元と手元の建てでは入れない() {
        assert!(!自動で起動を入れるか(false, true, false));
        assert!(!自動で起動を入れるか(false, false, true));
    }

    #[test]
    fn 帯の文言は4言語とも空でない() {
        for l in crate::menu::LOCALES {
            let 文言 = 帯の文言(l);
            assert!(!文言.開く.is_empty() && !文言.終わる.is_empty() && !文言.題.is_empty());
        }
        assert_eq!(帯の文言("xx").終わる, "Quit");
    }
}
