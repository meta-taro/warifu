//! **届いた画像を手元に残す**（0.1.63）。
//!
//! 0.1.43 から 0.1.62 までは、直近の 20 枚を記憶の中だけに持っていた。枚数で押し出されるうえ、
//! 本体を立ち上げ直すと全部消えた。発言の番号は立ち上げ直しても続くので（`番号の控え`）、
//! 画像も番号で引けるように手元に残す。
//!
//! - 置き場は `desk-images/`。1 枚 1 ファイル（`<番号>.<受けた秒>.seal`）。封は自分あて（会話の控えと同じ）
//! - 何を落とすかは [`warifu_desk::image_shelf`] が決める（7 日・合計 200 MiB）
//! - 落としたものは `gone.tsv` に「番号・落とした秒・訳」を残す。指されたときに、いつ・なぜを言うため。
//!   **中身は書かない**
//! - 記録には中身を書かない。番号と数だけ

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use warifu_core::{Device, PublicKey};
use warifu_desk::image_shelf::{self, 持っている画像, 落とした訳};

/// 落とした控えを何行まで持つか。古い行から捨てる。
const 落とした控えの行数: usize = 2000;

#[derive(Serialize, Deserialize)]
struct 一枚 {
    種類: String,
    中身: Vec<u8>,
}

fn 棚の道(置き場: &Path) -> PathBuf {
    置き場.join("desk-images")
}

fn 落とした控えの道(置き場: &Path) -> PathBuf {
    棚の道(置き場).join("gone.tsv")
}

/// ファイル名から（番号・受けた秒）を読む。形が違えば `None`（触らない）。
fn 名を読む(名: &str) -> Option<(u64, u64)> {
    let 本体 = 名.strip_suffix(".seal")?;
    let (id, 秒) = 本体.split_once('.')?;
    Some((id.parse().ok()?, 秒.parse().ok()?))
}

/// 棚にあるもの（番号・受けた秒・大きさ・道）。
fn 並べる(置き場: &Path) -> Vec<(持っている画像, PathBuf)> {
    let Ok(中) = std::fs::read_dir(棚の道(置き場)) else {
        return Vec::new();
    };
    中.filter_map(Result::ok)
        .filter_map(|e| {
            let (id, 受けた) = 名を読む(e.file_name().to_str()?)?;
            let 大きさ = e.metadata().ok()?.len();
            Some((
                持っている画像 {
                    id, 受けた, 大きさ
                },
                e.path(),
            ))
        })
        .collect()
}

/// **決まりに沿って落とす。**落とした番号と訳を返す。
fn 片付ける(
    置き場: &Path,
    いま: u64,
    持つ秒: u64,
    持つ大きさ: u64,
) -> Vec<(u64, 落とした訳)> {
    let 棚 = 並べる(置き場);
    let 並び: Vec<_> = 棚.iter().map(|(g, _)| *g).collect();
    let 落とす = image_shelf::落とすものを選ぶ(&並び, いま, 持つ秒, 持つ大きさ);
    let mut 落とした = Vec::new();
    for (id, 訳) in 落とす {
        if let Some((_, 道)) = 棚.iter().find(|(g, _)| g.id == id)
            && std::fs::remove_file(道).is_ok()
        {
            落とした.push((id, 訳));
        }
    }
    if !落とした.is_empty() {
        落としたと控える(置き場, いま, &落とした);
    }
    落とした
}

fn 落としたと控える(
    置き場: &Path, いま: u64, 落とした: &[(u64, 落とした訳)]
) {
    let 道 = 落とした控えの道(置き場);
    let 前 = std::fs::read_to_string(&道).unwrap_or_default();
    let mut 行たち: Vec<String> = 前.lines().map(str::to_owned).collect();
    行たち.extend(
        落とした
            .iter()
            .map(|(id, 訳)| format!("{id}\t{いま}\t{}", 訳.名())),
    );
    let 飛ばす = 行たち.len().saturating_sub(落とした控えの行数);
    let 中身 = 行たち[飛ばす..].join("\n") + "\n";
    if let Err(e) = std::fs::write(&道, 中身) {
        記録!("落とした画像の控えを書けません: {e}");
    }
}

/// **置く。**封をして書き、決まりに沿って古いものを落とす。落とした番号と訳を返す。
pub(crate) fn 置く(
    置き場: &Path,
    自分: PublicKey,
    id: u64,
    種類: &str,
    中身: &[u8],
    いま: u64,
) -> Result<Vec<(u64, 落とした訳)>, String> {
    置く_決まりで(
        置き場,
        自分,
        (id, 種類, 中身),
        いま,
        image_shelf::画像を持つ秒,
        image_shelf::画像を持つ大きさ,
    )
}

fn 置く_決まりで(
    置き場: &Path,
    自分: PublicKey,
    (id, 種類, 中身): (u64, &str, &[u8]),
    いま: u64,
    持つ秒: u64,
    持つ大きさ: u64,
) -> Result<Vec<(u64, 落とした訳)>, String> {
    let 棚 = 棚の道(置き場);
    std::fs::create_dir_all(&棚).map_err(|e| format!("画像の置き場を作れません: {e}"))?;
    let 形 = serde_json::to_vec(&一枚 {
        種類: 種類.to_owned(),
        中身: 中身.to_vec(),
    })
    .map_err(|e| format!("画像を形にできません: {e}"))?;
    let 封 = warifu_seal::seal(自分, &形).map_err(|e| format!("封ができません: {e}"))?;
    let 途中 = 棚.join(format!("{id}.{いま}.seal.tmp"));
    crate::chat_keep::自分だけで書く(&途中, &封.to_bytes())
        .map_err(|e| format!("画像を書けません: {e}"))?;
    std::fs::rename(&途中, 棚.join(format!("{id}.{いま}.seal")))
        .map_err(|e| format!("画像を置けません: {e}"))?;
    Ok(片付ける(置き場, いま, 持つ秒, 持つ大きさ))
}

/// **取る。**番号の画像（種類・中身）。無ければ `None`。日数を過ぎたものは、ここで落としてから探す。
pub(crate) fn 取る(
    置き場: &Path,
    自分: &Device,
    id: u64,
    いま: u64,
) -> Result<Option<(String, Vec<u8>)>, String> {
    片付ける(
        置き場,
        いま,
        image_shelf::画像を持つ秒,
        image_shelf::画像を持つ大きさ,
    );
    let Some((_, 道)) = 並べる(置き場).into_iter().find(|(g, _)| g.id == id) else {
        return Ok(None);
    };
    let 中身 = std::fs::read(&道).map_err(|e| format!("画像を読めません: {e}"))?;
    let 封 = warifu_seal::Sealed::from_bytes(&中身).ok_or("画像の封を読めません")?;
    let 開いた = warifu_seal::open(自分, &封).map_err(|_| "画像の封を開けません".to_owned())?;
    let 枚: 一枚 =
        serde_json::from_slice(&開いた).map_err(|e| format!("画像の形を読めません: {e}"))?;
    Ok(Some((枚.種類, 枚.中身)))
}

/// **いつ・なぜ落としたか。**控えに無ければ `None`。同じ番号が何度もあれば最後の行。
pub(crate) fn 消えた(置き場: &Path, id: u64) -> Option<(u64, 落とした訳)> {
    let 中身 = std::fs::read_to_string(落とした控えの道(置き場)).ok()?;
    中身.lines().rev().find_map(|行| {
        let mut 欄 = 行.split('\t');
        let 番号: u64 = 欄.next()?.parse().ok()?;
        let 秒: u64 = 欄.next()?.parse().ok()?;
        let 訳 = 落とした訳::名から(欄.next()?)?;
        (番号 == id).then_some((秒, 訳))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use warifu_core::Seed;

    fn 試しの置き場(名: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("warifu-images-{名}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn 身元(n: u8) -> Device {
        Seed::from_bytes([n; 32]).profile("Personal").device("PC")
    }

    const 日: u64 = 24 * 60 * 60;

    /// 0.1.62 までは 21 枚目で 1 枚目が消え、立ち上げ直すと全部消えた。
    #[test]
    fn 二十枚を超えても_立ち上げ直しても_番号で取れる() {
        let 置き場 = 試しの置き場("many");
        let 私 = 身元(1);
        for id in 1..=30 {
            置く(
                &置き場,
                私.public_key(),
                id,
                "image/png",
                &[id as u8; 100],
                1_000,
            )
            .expect("置ける");
        }
        // 記憶の中のものは何も使っていない —— ファイルだけから取る
        let (種類, 中身) = 取る(&置き場, &私, 1, 2_000).expect("読める").expect("在る");
        assert_eq!(種類, "image/png");
        assert_eq!(中身, vec![1u8; 100]);
    }

    #[test]
    fn 日数を過ぎた画像は取ると落ち_いつ_なぜが残る() {
        let 置き場 = 試しの置き場("old");
        let 私 = 身元(2);
        置く(&置き場, 私.public_key(), 5, "image/png", b"x", 0).expect("置ける");
        assert!(取る(&置き場, &私, 5, 8 * 日).expect("読める").is_none());
        assert_eq!(消えた(&置き場, 5), Some((8 * 日, 落とした訳::古い)));
    }

    #[test]
    fn 合計が上限を超えると古い順に落とす() {
        let 置き場 = 試しの置き場("size");
        let 私 = 身元(3);
        let mut 落とした = Vec::new();
        for id in 1..=3 {
            落とした.extend(
                置く_決まりで(
                    &置き場,
                    私.public_key(),
                    (id, "image/png", &[0u8; 1000]),
                    id,
                    image_shelf::画像を持つ秒,
                    2500,
                )
                .expect("置ける"),
            );
        }
        assert_eq!(落とした.first().map(|(id, _)| *id), Some(1));
        assert!(取る(&置き場, &私, 3, 4).expect("読める").is_some());
        assert_eq!(
            消えた(&置き場, 1).map(|(_, 訳)| 訳),
            Some(落とした訳::大きさ)
        );
    }

    #[test]
    fn 置いたファイルに中身の平文は無い() {
        let 置き場 = 試しの置き場("sealed");
        let 私 = 身元(4);
        let 印 = b"PLAINTEXT-MARK-1234";
        置く(&置き場, 私.public_key(), 9, "image/png", 印, 10).expect("置ける");
        let (_, 道) = 並べる(&置き場).pop().expect("在る");
        let 生 = std::fs::read(道).expect("読める");
        assert!(!生.windows(印.len()).any(|w| w == 印));
    }

    #[test]
    fn ほかの機械の鍵では開かない() {
        let 置き場 = 試しの置き場("other");
        置く(&置き場, 身元(5).public_key(), 1, "image/png", b"x", 10).expect("置ける");
        assert!(取る(&置き場, &身元(6), 1, 10).is_err());
    }

    #[test]
    fn 知らない番号は_無いだけで消えた控えも無い() {
        let 置き場 = 試しの置き場("none");
        assert!(取る(&置き場, &身元(7), 42, 10).expect("読める").is_none());
        assert_eq!(消えた(&置き場, 42), None);
    }
}
