//! **ほかの機械で見かけた席の名札を控える**（0.1.74）。
//!
//! 割符の名簿は機械ごとで、ほかの機械にどの席（エージェント）が居るかは知らせが無い。
//! 席の名は、届いた発言の差出人（`鍵の頭…（名札）`）からしか分からない。
//! これまでは直近の発言（200 行）からだけ拾っていたので、発言の多い部屋では、しばらく話していない
//! 席が候補から落ち、`@` で呼ぶと「当たる人や席が見当たりません」と出た（相手には届いていた）。
//!
//! 一度話した席の名札を、直近の発言とは別に控え、立ち上げ直しても残す。
//! 部屋に居るかは、これまでどおり鍵の頭が面々に当たるかで見る（控えにあるだけでは居ることにしない）。
//!
//! - 封は `warifu-seal`（自分あて）。直近の発言の控えと同じ置き方
//! - 読めない控えは上書きしない。脇へ退けてから空で始める

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use warifu_core::{Device, PublicKey};

/// （鍵の頭・名札）。
pub(crate) type 席 = (String, String);

/// 控える席の数の上限。超えたら古く見かけたものから捨てる。
const 上限: usize = 512;

static 控えた席たち: Mutex<Vec<席>> = Mutex::new(Vec::new());
static 残す先: OnceLock<(PathBuf, PublicKey)> = OnceLock::new();

/// **控えに足す**（純粋・試験で見る）。新しく足したら真。同じ組は足さない（書き直しを減らす）。
fn 足す(棚: &mut Vec<席>, 頭: &str, 札: &str) -> bool {
    let (頭, 札) = (頭.trim(), 札.trim());
    if 頭.is_empty() || 札.is_empty() || 棚.iter().any(|(h, f)| h == 頭 && f == 札) {
        return false;
    }
    棚.push((頭.to_owned(), 札.to_owned()));
    if 棚.len() > 上限 {
        let 捨てる = 棚.len() - 上限;
        棚.drain(..捨てる);
    }
    true
}

/// **届いた発言の差出人から、席の名札を控える。**人の行・名札の無い行は見ない。
pub(crate) fn 聞いた(差出人: &str) {
    let Some((頭, 札)) = crate::mention_room::席の名札を分ける(差出人) else {
        return;
    };
    let 足した = 足す(
        &mut 控えた席たち
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
        頭,
        札,
    );
    if 足した && let Some((道, 自分)) = 残す先.get() {
        残す(道, *自分);
    }
}

/// **控えた席の並び**（古く見かけた順）。
pub(crate) fn 並び() -> Vec<席> {
    控えた席たち
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

fn 控えの道(置き場: &Path) -> PathBuf {
    置き場.join("seen-seats.seal")
}

fn 残す(置き場: &Path, 自分: PublicKey) {
    let 写し = 並び();
    if let Err(e) = 書く(置き場, 自分, &写し) {
        記録!("見かけた席の名札を残せませんでした: {e}");
    }
}

/// **封をして置く。**先に別の名で書き、書き終えてから入れ替える。
fn 書く(置き場: &Path, 自分: PublicKey, 席たち: &[席]) -> Result<(), String> {
    let 中身 = serde_json::to_vec(席たち).map_err(|e| format!("形にできません: {e}"))?;
    let 封 = warifu_seal::seal(自分, &中身).map_err(|e| format!("封ができません: {e}"))?;
    std::fs::create_dir_all(置き場).map_err(|e| format!("置き場所を作れません: {e}"))?;
    let 途中 = 置き場.join("seen-seats.seal.tmp");
    crate::chat_keep::自分だけで書く(&途中, &封.to_bytes())
        .map_err(|e| format!("書けません: {e}"))?;
    std::fs::rename(&途中, 控えの道(置き場)).map_err(|e| format!("置けません: {e}"))
}

/// **読む。**控えが無ければ空。開けなければ `seen-seats.seal.unreadable` へ退けて誤りを返す。
fn 読む(置き場: &Path, 自分: &Device) -> Result<Vec<席>, String> {
    let 道 = 控えの道(置き場);
    let 中身 = match std::fs::read(&道) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("見かけた席の名札を読めません: {e}")),
    };
    warifu_seal::Sealed::from_bytes(&中身)
        .ok_or(())
        .and_then(|封| warifu_seal::open(自分, &封).map_err(|_| ()))
        .and_then(|b| serde_json::from_slice::<Vec<席>>(&b).map_err(|_| ()))
        .map_err(|()| {
            let _ = std::fs::rename(&道, 置き場.join("seen-seats.seal.unreadable"));
            "見かけた席の名札の控えを開けません。seen-seats.seal.unreadable へ退けました".to_owned()
        })
}

/// **立ち上げで 1 度だけ。**残した控えを戻し、直近の発言の差出人も足し、以後は足すたびに残す。
pub(crate) fn 開く<'a>(
    置き場: &Path,
    自分: &Device,
    直近の差出人: impl Iterator<Item = &'a str>,
) {
    let 戻した = match 読む(置き場, 自分) {
        Ok(v) => v,
        Err(e) => {
            記録!("{e}");
            Vec::new()
        }
    };
    {
        let mut 今 = 控えた席たち
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for (頭, 札) in &戻した {
            足す(&mut 今, 頭, 札);
        }
        for 差出人 in 直近の差出人 {
            if let Some((頭, 札)) = crate::mention_room::席の名札を分ける(差出人) {
                足す(&mut 今, 頭, 札);
            }
        }
    }
    let _ = 残す先.set((置き場.to_path_buf(), 自分.public_key()));
    残す(置き場, 自分.public_key());
}

#[cfg(test)]
mod tests {
    use super::*;
    use warifu_core::Seed;

    #[test]
    fn 同じ席は重ねず_上限を超えたら古いものから捨てる() {
        let mut 棚 = Vec::new();
        assert!(足す(&mut 棚, "6L7Q", "kuro：相談役（kaji PC）"));
        assert!(
            !足す(&mut 棚, "6L7Q", "kuro：相談役（kaji PC）"),
            "同じ組は足さない"
        );
        assert!(
            足す(&mut 棚, "6L7Q", "uranai のエージェント"),
            "同じ機械のほかの席は足す"
        );
        assert!(!足す(&mut 棚, "", "名"));
        for i in 0..上限 {
            足す(&mut 棚, "AAAA", &format!("席{i}"));
        }
        assert_eq!(棚.len(), 上限);
        assert!(
            !棚.iter().any(|(_, f)| f.starts_with("kuro")),
            "古いものから捨てる"
        );
    }

    #[test]
    fn 封をして残した控えを_同じ機械で読み戻せる() {
        let 場 = std::env::temp_dir().join(format!("warifu-seen-seats-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&場);
        let 自分 = Seed::from_bytes([3; 32]).profile("Personal").device("PC");
        let 席たち = vec![("6L7Q".to_owned(), "kuro：相談役（kaji PC）".to_owned())];
        書く(場.as_path(), 自分.public_key(), &席たち).expect("書ける");
        assert_eq!(読む(場.as_path(), &自分).expect("読める"), 席たち);
        let ほか = Seed::from_bytes([4; 32]).profile("Personal").device("PC");
        assert!(読む(場.as_path(), &ほか).is_err(), "ほかの機械では開けない");
        assert!(
            場.join("seen-seats.seal.unreadable").exists(),
            "読めない控えは退ける"
        );
        let _ = std::fs::remove_dir_all(&場);
    }
}
