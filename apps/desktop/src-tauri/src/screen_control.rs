//! **画面を操作する**（0.1.75・2 段目）。見せている画面を、見ている機械のマウスとキーで動かす。
//!
//! - **操作を受けるのは、いま画面を見せている相手からだけ。**見せる門（直接の線・任せる相手・止めていない）を
//!   通った相手が［操作する］を押したときに、この機械の割符が OS へマウスとキーを入れる
//! - 見せている側の帯は「画面を見せて、操作されています」に変わる。［止める］で見せるのも操作もやめる
//! - **古い画面には入れない。**最後の 1 枚を送ってから [`古い画面の長さ`] たっていれば、入力を捨てる
//! - 1 秒に [`一秒の上限`] 個より多い入力は捨てる（見る側でも動かすのはまとめて送る）
//! - 座標は見せている画面の幅と高さを 0〜65535 にしたもの。mac は点（Retina の倍率をかける前）、
//!   Windows は画素で、撮る部品（xcap）と入れる部品（enigo）が同じ単位を使うので、そのまま当てる
//! - mac は「アクセシビリティ」の許しが要る。無ければ、見る側へ訳を返し、見せる側にも出す
//! - キーは「1 回打つ」だけを運ぶ（押したまま・離すは運ばない）。修飾キーが見せる側に取り残されない

use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard as _, Mouse as _, Settings};
use warifu_meeting::{修飾, 押すボタン, 画面の入力};

/// 最後の 1 枚からこれより長くたった画面には、入力を入れない。
pub(crate) const 古い画面の長さ: Duration = Duration::from_secs(5);

/// 1 秒に受ける入力の数の上限。
pub(crate) const 一秒の上限: usize = 120;

/// **見せている画面の枠**（撮った画面の左上と幅・高さ。mac は点、Windows は画素）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 画面の枠 {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) 幅: u32,
    pub(crate) 高さ: u32,
}

/// **0〜65535 の座標を、画面の上の位置にする**（純粋）。右端・下端は画面の中に収める。
#[must_use]
pub(crate) fn 座標に直す(x: u16, y: u16, 枠: 画面の枠) -> (i32, i32) {
    let 当てる = |v: u16, 長さ: u32| -> i32 {
        let 長さ = i64::from(長さ.max(1));
        let 位置 = (i64::from(v) * 長さ / 65_535).min(長さ - 1);
        i32::try_from(位置).unwrap_or(i32::MAX)
    };
    (
        枠.x.saturating_add(当てる(x, 枠.幅)),
        枠.y.saturating_add(当てる(y, 枠.高さ)),
    )
}

/// **操作させない訳**（純粋・試験で見る）。入れてよければ `None`。
///
/// - `直接`：入力が直接の線で届いたか
/// - `見せている相手か`：いま画面を見せている相手からの入力か
/// - `操作中`：その相手の［操作する］を受け付けたか
/// - `新しい画面`：最後の 1 枚を [`古い画面の長さ`] より前に送ったか
#[must_use]
pub(crate) fn 入れない訳(
    直接: bool,
    見せている相手か: bool,
    操作中: bool,
    新しい画面: bool,
) -> Option<&'static str> {
    if !直接 {
        return Some("主催ごしの入力は入れません");
    }
    if !見せている相手か {
        return Some("画面を見せていない相手の入力です");
    }
    if !操作中 {
        return Some("操作を受け付けていません");
    }
    if !新しい画面 {
        return Some("画面をしばらく送れていないので、入力を入れません");
    }
    None
}

/// **1 秒あたりの入力の関**（純粋・試験で見る）。
#[derive(Debug, Default)]
pub(crate) struct 入力の関 {
    通した: VecDeque<Instant>,
}

impl 入力の関 {
    /// この入力を通すか。直近 1 秒に [`一秒の上限`] 個通していれば捨てる。
    pub(crate) fn 通すか(&mut self, 今: Instant) -> bool {
        while let Some(前) = self.通した.front()
            && 今.saturating_duration_since(*前) >= Duration::from_secs(1)
        {
            self.通した.pop_front();
        }
        if self.通した.len() >= 一秒の上限 {
            return false;
        }
        self.通した.push_back(今);
        true
    }
}

/// 押す修飾キー（見せる側の OS に合わせたもの）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 修飾キー {
    Shift,
    Control,
    Alt,
    Meta,
}

/// **修飾のビットを、見せる側の OS で押すキーの並びにする**（純粋）。
///
/// `主` は見せる側の主のキー（mac なら command、ほかは Ctrl）にする。重なれば 1 回だけ押す。
#[must_use]
pub(crate) fn 修飾の並び(ビット: u8, mac: bool) -> Vec<修飾キー> {
    let mut 並び = Vec::new();
    let mut 足す = |k: 修飾キー| {
        if !並び.contains(&k) {
            並び.push(k);
        }
    };
    if ビット & 修飾::主 != 0 {
        足す(if mac {
            修飾キー::Meta
        } else {
            修飾キー::Control
        });
    }
    if ビット & 修飾::CONTROL != 0 {
        足す(修飾キー::Control);
    }
    if ビット & 修飾::ALT != 0 {
        足す(修飾キー::Alt);
    }
    if ビット & 修飾::META != 0 {
        足す(修飾キー::Meta);
    }
    if ビット & 修飾::SHIFT != 0 {
        足す(修飾キー::Shift);
    }
    並び
}

fn 修飾のキー(k: 修飾キー) -> Key {
    match k {
        修飾キー::Shift => Key::Shift,
        修飾キー::Control => Key::Control,
        修飾キー::Alt => Key::Alt,
        修飾キー::Meta => Key::Meta,
    }
}

/// **キーの名（ブラウザの `KeyboardEvent.key`）を、打つキーにする**（純粋）。知らない名は `None`。
#[must_use]
pub(crate) fn キーを読む(名: &str) -> Option<Key> {
    let キー = match 名 {
        "Enter" => Key::Return,
        "Backspace" => Key::Backspace,
        "Tab" => Key::Tab,
        "Escape" => Key::Escape,
        "Delete" => Key::Delete,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        "ArrowLeft" => Key::LeftArrow,
        "ArrowRight" => Key::RightArrow,
        "ArrowUp" => Key::UpArrow,
        "ArrowDown" => Key::DownArrow,
        " " | "Space" => Key::Space,
        "F1" => Key::F1,
        "F2" => Key::F2,
        "F3" => Key::F3,
        "F4" => Key::F4,
        "F5" => Key::F5,
        "F6" => Key::F6,
        "F7" => Key::F7,
        "F8" => Key::F8,
        "F9" => Key::F9,
        "F10" => Key::F10,
        "F11" => Key::F11,
        "F12" => Key::F12,
        _ => {
            let mut 字 = 名.chars();
            let (Some(c), None) = (字.next(), 字.next()) else {
                return None;
            };
            // 修飾キーと一緒に打つ文字のキーは、小文字で打つ（Shift は修飾で押す）
            Key::Unicode(c.to_ascii_lowercase())
        }
    };
    Some(キー)
}

/// 打ち手へ渡す 1 つ。
pub(crate) enum 打つ {
    /// 入力を 1 つ入れる（そのときの画面の枠で）。
    入れる(画面の入力, 画面の枠),
}

/// **打ち手を立てる。**OS へ入れる部品は、この糸の中だけで持つ（作った糸の外へ出さない）。
///
/// 立てられなければ（mac のアクセシビリティの許しが無いなど）、人が読める訳を返す。
/// 返した送り口を落とすと、押したままのボタンを離して糸が終わる。
pub(crate) fn 打ち手を立てる() -> Result<mpsc::Sender<打つ>, String> {
    let (送り, 受け) = mpsc::channel::<打つ>();
    let (立った, 立ったか) = mpsc::sync_channel::<Result<(), String>>(1);
    std::thread::Builder::new()
        .name("warifu-screen-control".to_owned())
        .spawn(move || {
            let 設定 = Settings {
                open_prompt_to_get_permissions: true,
                ..Settings::default()
            };
            let mut 手 = match Enigo::new(&設定) {
                Ok(手) => {
                    let _ = 立った.send(Ok(()));
                    手
                }
                Err(e) => {
                    let _ = 立った.send(Err(立てられない訳(&e)));
                    return;
                }
            };
            let mut 押している: Vec<Button> = Vec::new();
            while let Ok(打つ::入れる(入力, 枠)) = 受け.recv() {
                if let Err(e) = 一つ入れる(&mut 手, &入力, 枠, &mut 押している) {
                    記録!("画面: 入力を入れられませんでした（{e}）");
                }
            }
            for ボタン in 押している {
                let _ = 手.button(ボタン, Direction::Release);
            }
        })
        .map_err(|e| format!("操作の糸を立てられません: {e}"))?;
    match 立ったか.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(())) => Ok(送り),
        Ok(Err(訳)) => Err(訳),
        Err(_) => Err("操作の部品が返事をしません".to_owned()),
    }
}

fn 立てられない訳(e: &enigo::NewConError) -> String {
    if matches!(e, enigo::NewConError::NoPermission) {
        return "この機械は、割符がマウスとキーを動かすことを OS で許していません（mac はシステム設定の「アクセシビリティ」で割符を入れてください）".to_owned();
    }
    format!("この機械でマウスとキーを動かせません（{e}）")
}

fn ボタンを読む(ボタン: 押すボタン) -> Button {
    match ボタン {
        押すボタン::左 => Button::Left,
        押すボタン::右 => Button::Right,
        押すボタン::中 => Button::Middle,
    }
}

fn 一つ入れる(
    手: &mut Enigo,
    入力: &画面の入力,
    枠: 画面の枠,
    押している: &mut Vec<Button>,
) -> Result<(), enigo::InputError> {
    match 入力 {
        画面の入力::動かす { x, y } => {
            let (x, y) = 座標に直す(*x, *y, 枠);
            手.move_mouse(x, y, Coordinate::Abs)
        }
        画面の入力::ボタン {
            押す, ボタン, x, y
        } => {
            let (x, y) = 座標に直す(*x, *y, 枠);
            手.move_mouse(x, y, Coordinate::Abs)?;
            let ボタン = ボタンを読む(*ボタン);
            if *押す {
                押している.push(ボタン);
                手.button(ボタン, Direction::Press)
            } else {
                押している.retain(|b| *b != ボタン);
                手.button(ボタン, Direction::Release)
            }
        }
        画面の入力::回す { 縦, 横 } => {
            if *縦 != 0 {
                手.scroll(i32::from(*縦), Axis::Vertical)?;
            }
            if *横 != 0 {
                手.scroll(i32::from(*横), Axis::Horizontal)?;
            }
            Ok(())
        }
        画面の入力::キー { 名, 修飾 } => {
            let Some(キー) = キーを読む(名) else {
                return Ok(());
            };
            let 並び = 修飾の並び(*修飾, cfg!(target_os = "macos"));
            for k in &並び {
                手.key(修飾のキー(*k), Direction::Press)?;
            }
            let 打った = 手.key(キー, Direction::Click);
            // 打てなくても、押した修飾キーは必ず離す
            for k in 並び.iter().rev() {
                let _ = 手.key(修飾のキー(*k), Direction::Release);
            }
            打った
        }
        画面の入力::文字(字) => 手.text(字),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const 枠: 画面の枠 = 画面の枠 {
        x: 0,
        y: 0,
        幅: 1512,
        高さ: 982,
    };

    #[test]
    fn 座標は画面の幅と高さに当て_端は画面の中に収める() {
        assert_eq!(座標に直す(0, 0, 枠), (0, 0));
        assert_eq!(座標に直す(u16::MAX, u16::MAX, 枠), (1511, 981));
        assert_eq!(座標に直す(32_768, 32_768, 枠), (756, 491));
        // 2 枚目の画面（左上が 1512・-200）でも、その画面の中に当てる
        let 右の画面 = 画面の枠 {
            x: 1512,
            y: -200,
            幅: 2560,
            高さ: 1440,
        };
        assert_eq!(座標に直す(0, 0, 右の画面), (1512, -200));
        assert_eq!(
            座標に直す(u16::MAX, u16::MAX, 右の画面),
            (1512 + 2559, -200 + 1439)
        );
    }

    #[test]
    fn mac_の_retina_でも_点の幅に当てる() {
        // 撮る部品は mac で点（1512×982）を返し、入れる部品も点で動かす。
        // 撮った絵の画素（3024×1964）を使うと、右下の 4 分の 3 には当たらない
        let 真ん中 = 座標に直す(32_768, 32_768, 枠);
        assert!(真ん中.0 < 1512 && 真ん中.1 < 982);
    }

    #[test]
    fn 入れるのは_直接の線で_見せている相手が_操作中で_画面が新しいときだけ() {
        assert_eq!(入れない訳(true, true, true, true), None);
        assert!(
            入れない訳(false, true, true, true)
                .unwrap()
                .contains("主催ごし")
        );
        assert!(
            入れない訳(true, false, true, true)
                .unwrap()
                .contains("見せていない")
        );
        assert!(
            入れない訳(true, true, false, true)
                .unwrap()
                .contains("受け付けて")
        );
        assert!(
            入れない訳(true, true, true, false)
                .unwrap()
                .contains("送れていない")
        );
    }

    #[test]
    fn 一秒に上限より多い入力は捨て_一秒たてばまた通す() {
        let mut 関 = 入力の関::default();
        let 始め = Instant::now();
        for _ in 0..一秒の上限 {
            assert!(関.通すか(始め));
        }
        assert!(!関.通すか(始め + Duration::from_millis(500)));
        assert!(関.通すか(始め + Duration::from_secs(1)));
    }

    #[test]
    fn 主のキーは_見せる側の_os_の主のキーにする() {
        assert_eq!(修飾の並び(修飾::主, true), vec![修飾キー::Meta]);
        assert_eq!(修飾の並び(修飾::主, false), vec![修飾キー::Control]);
        // Windows で主（Ctrl）と Ctrl が重なっても 1 回だけ押す
        assert_eq!(
            修飾の並び(修飾::主 | 修飾::CONTROL | 修飾::SHIFT, false),
            vec![修飾キー::Control, 修飾キー::Shift]
        );
        assert!(修飾の並び(0, true).is_empty());
    }

    #[test]
    fn キーの名は特別なキーと1文字だけ読む() {
        assert_eq!(キーを読む("Enter"), Some(Key::Return));
        assert_eq!(キーを読む("ArrowLeft"), Some(Key::LeftArrow));
        assert_eq!(キーを読む("F12"), Some(Key::F12));
        assert_eq!(キーを読む("C"), Some(Key::Unicode('c')));
        assert_eq!(キーを読む("Unidentified"), None);
    }
}
