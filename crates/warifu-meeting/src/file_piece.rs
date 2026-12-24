//! **ファイルを、欠片に割って運ぶ**（M8・12-25）。
//!
//! 割符はファイルの中身を読まない。名前・大きさ・中身の指紋（SHA-256）だけを持ち、欠片に割って
//! 部屋の線で運ぶ。受けた機械は全部の欠片がそろったら指紋を確かめ、合ったときだけ「届いた」とする。
//! 置く（保存する）のは人が押したときだけで、それはこの層の外（画面と机）が決める。
//!
//! - 1 本のファイルは [`FILE_MAX`] まで。欠片は [`FILE_PIECE_MAX`] ごと（部屋の発言を長く止めない）
//! - どの欠片にも同じ頭（束・名前・大きさ・指紋・総数）を付ける。順が入れ替わっても、途中から受けても組める
//! - 名前は網から来た字なので、道を作れる字（`/`・`\`・制御の字）と `.`・`..` を通さない

use std::collections::HashMap;

use sha2::{Digest, Sha256};
use warifu_core::PublicKey;

use crate::Error;

/// 1 本のファイルの大きさの上限（バイト）。メールの添付と同じ 10 MB。**受け取る側でも数える**（D15）。
pub const FILE_MAX: u64 = 10 * 1024 * 1024;
/// 欠片の大きさ（バイト）。最後の欠片だけ短い。
pub const FILE_PIECE_MAX: usize = 256 * 1024;
/// 名前の長さの上限（バイト）。多くの OS のファイル名の上限と同じ。
pub const FILE_NAME_MAX: usize = 255;
/// 同じ機械で同時に組み直している束の数の上限。**網の向こうに置き場所を埋めさせない。**
pub const FILE_ASSEMBLING_MAX: usize = 8;
/// 話し手（席の名札）の長さの上限（バイト）。文字の発言と同じ。
const SPEAKER_MAX: usize = 255;

/// **ファイルの欠片 1 つ**（線に載る形）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ファイルの欠片 {
    /// 誰が送ったか（機械の鍵）。主催が配り直しても変えない。
    pub from: PublicKey,
    /// その機械の誰が送ったか（席の名札・人なら `None`）。
    pub 話し手: Option<String>,
    /// 名指しした 1 台（`None` なら部屋ぜんたい）。主催は宛ての機械にだけ運ぶ。
    pub 宛: Option<PublicKey>,
    /// 送るたびに作る乱数の束の印。同じファイルを 2 度送っても別の束になる。
    pub 束: [u8; 16],
    /// ファイルの名前（道は含まない）。
    pub 名前: String,
    /// 全体の大きさ（バイト）。
    pub 大きさ: u64,
    /// 全体の SHA-256。
    pub 印: [u8; 32],
    /// 何番目の欠片か（0 から）。
    pub 番号: u32,
    /// 欠片の数。
    pub 総数: u32,
    /// 中身の一部。
    pub 中身: Vec<u8>,
}

/// **組み直して、指紋が合ったファイル**。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 届いたファイル {
    /// 誰が送ったか。
    pub from: PublicKey,
    /// その機械の誰が送ったか。
    pub 話し手: Option<String>,
    /// 名指しした 1 台（`None` なら部屋ぜんたい）。
    pub 宛: Option<PublicKey>,
    /// 束の印。
    pub 束: [u8; 16],
    /// 名前。
    pub 名前: String,
    /// 全体の SHA-256。
    pub 印: [u8; 32],
    /// 中身。
    pub 中身: Vec<u8>,
}

/// 大きさから、欠片の数。0 バイトは送らない。
fn 欠片の数(大きさ: u64) -> Option<u32> {
    if 大きさ == 0 || 大きさ > FILE_MAX {
        return None;
    }
    let 一つ = FILE_PIECE_MAX as u64;
    u32::try_from(大きさ.div_ceil(一つ)).ok()
}

/// その番号の欠片の長さ。
fn 欠片の長さ(大きさ: u64, 番号: u32, 総数: u32) -> usize {
    let 一つ = FILE_PIECE_MAX as u64;
    if 番号 + 1 < 総数 {
        FILE_PIECE_MAX
    } else {
        // 大きさ ≤ FILE_MAX なので usize に収まる
        usize::try_from(大きさ - 一つ * u64::from(番号)).unwrap_or(FILE_PIECE_MAX)
    }
}

/// **名前を検める。**道を作れる字・制御の字・`.`・`..`・空・長すぎるものを通さない。
pub fn 名前を検める(名前: &str) -> Result<(), Error> {
    let 悪い字 = |c: char| c.is_control() || c == '/' || c == '\\';
    if 名前.trim().is_empty()
        || 名前.len() > FILE_NAME_MAX
        || 名前 == "."
        || 名前 == ".."
        || 名前.chars().any(悪い字)
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// **実行できる型か**（名前の後ろで見る）。置く前に人へ「実行できるファイルです」と出すため。
///
/// 中身は見ない（割符は中身を読まない）。名前だけなので、見落としはありうる。
#[must_use]
pub fn 実行できる型か(名前: &str) -> bool {
    const 型: [&str; 24] = [
        "app",
        "command",
        "sh",
        "bash",
        "zsh",
        "pkg",
        "dmg",
        "scpt",
        "applescript",
        "workflow",
        "exe",
        "msi",
        "bat",
        "cmd",
        "com",
        "ps1",
        "vbs",
        "js",
        "jar",
        "scr",
        "lnk",
        "reg",
        "py",
        "appimage",
    ];
    let Some((_, 後ろ)) = 名前.rsplit_once('.') else {
        return false;
    };
    let 後ろ = 後ろ.to_ascii_lowercase();
    型.contains(&後ろ.as_str())
}

/// **指紋の頭**（人が読み上げて照らし合わせる分・16 進の 8 字を 4 字ずつ）。
#[must_use]
pub fn 指紋の頭(印: &[u8; 32]) -> String {
    let 字: String = 印.iter().take(4).map(|b| format!("{b:02X}")).collect();
    format!("{}-{}", &字[..4], &字[4..])
}

/// **ファイルを欠片に割る。**大きさの上限を超えるか、名前が通らなければ断る。
pub fn 分ける(
    from: PublicKey,
    話し手: Option<String>,
    宛: Option<PublicKey>,
    束: [u8; 16],
    名前: &str,
    中身: &[u8],
) -> Result<Vec<ファイルの欠片>, Error> {
    名前を検める(名前)?;
    let 大きさ = u64::try_from(中身.len()).map_err(|_| Error::Malformed)?;
    let 総数 = 欠片の数(大きさ).ok_or(Error::Malformed)?;
    let 印: [u8; 32] = Sha256::digest(中身).into();
    Ok(中身
        .chunks(FILE_PIECE_MAX)
        .zip(0u32..)
        .map(|(一部, 番号)| ファイルの欠片 {
            from,
            話し手: 話し手.clone(),
            宛,
            束,
            名前: 名前.to_owned(),
            大きさ,
            印,
            番号,
            総数,
            中身: 一部.to_vec(),
        })
        .collect())
}

/// **線に載せる形に詰める。**`[from 32][宛の有無 1][宛 32?][束 16][印 32][大きさ 8][番号 4][総数 4][札の長さ 1][札][名前の長さ 1][名前][中身]`
pub fn 詰める(欠片: &ファイルの欠片) -> Result<Vec<u8>, Error> {
    検める(欠片)?;
    let 札 = 欠片.話し手.as_deref().unwrap_or_default();
    let mut 荷 = Vec::with_capacity(
        32 + 1 + 32 + 16 + 32 + 16 + 2 + 札.len() + 欠片.名前.len() + 欠片.中身.len(),
    );
    荷.extend_from_slice(&欠片.from.to_bytes());
    match 欠片.宛 {
        Some(宛) => {
            荷.push(1);
            荷.extend_from_slice(&宛.to_bytes());
        }
        None => 荷.push(0),
    }
    荷.extend_from_slice(&欠片.束);
    荷.extend_from_slice(&欠片.印);
    荷.extend_from_slice(&欠片.大きさ.to_be_bytes());
    荷.extend_from_slice(&欠片.番号.to_be_bytes());
    荷.extend_from_slice(&欠片.総数.to_be_bytes());
    荷.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
    荷.extend_from_slice(札.as_bytes());
    荷.push(u8::try_from(欠片.名前.len()).map_err(|_| Error::Malformed)?);
    荷.extend_from_slice(欠片.名前.as_bytes());
    荷.extend_from_slice(&欠片.中身);
    Ok(荷)
}

/// [`詰める`] の逆。**詰める側と同じ検めをする**（相手が守る保証は無い）。
pub fn 読む(荷: &[u8]) -> Result<ファイルの欠片, Error> {
    let mut 位置 = 0usize;
    let mut 取る = |n: usize| -> Result<&[u8], Error> {
        let 欄 = 荷.get(位置..位置 + n).ok_or(Error::Malformed)?;
        位置 += n;
        Ok(欄)
    };
    let 鍵 = |b: &[u8]| -> Result<PublicKey, Error> {
        let b: [u8; 32] = b.try_into().map_err(|_| Error::Malformed)?;
        PublicKey::from_bytes(b).map_err(|_| Error::Malformed)
    };
    let from = 鍵(取る(32)?)?;
    let 宛 = match 取る(1)?[0] {
        0 => None,
        1 => Some(鍵(取る(32)?)?),
        _ => return Err(Error::Malformed),
    };
    let 束: [u8; 16] = 取る(16)?.try_into().map_err(|_| Error::Malformed)?;
    let 印: [u8; 32] = 取る(32)?.try_into().map_err(|_| Error::Malformed)?;
    let 大きさ = u64::from_be_bytes(取る(8)?.try_into().map_err(|_| Error::Malformed)?);
    let 番号 = u32::from_be_bytes(取る(4)?.try_into().map_err(|_| Error::Malformed)?);
    let 総数 = u32::from_be_bytes(取る(4)?.try_into().map_err(|_| Error::Malformed)?);
    let 札の長さ = usize::from(取る(1)?[0]);
    let 札 = String::from_utf8(取る(札の長さ)?.to_vec()).map_err(|_| Error::Malformed)?;
    let 名前の長さ = usize::from(取る(1)?[0]);
    let 名前 = String::from_utf8(取る(名前の長さ)?.to_vec()).map_err(|_| Error::Malformed)?;
    let 中身 = 荷.get(位置..).ok_or(Error::Malformed)?.to_vec();
    let 欠片 = ファイルの欠片 {
        from,
        話し手: (!札.is_empty()).then_some(札),
        宛,
        束,
        名前,
        大きさ,
        印,
        番号,
        総数,
        中身,
    };
    検める(&欠片)?;
    Ok(欠片)
}

/// 欠片 1 つとして筋が通るか（大きさ・総数・番号・長さ・名前・札）。
fn 検める(欠片: &ファイルの欠片) -> Result<(), Error> {
    名前を検める(&欠片.名前)?;
    if let Some(札) = &欠片.話し手
        && (札.trim().is_empty() || 札.len() > SPEAKER_MAX || 札.chars().any(|c| c.is_control()))
    {
        return Err(Error::Malformed);
    }
    let 総数 = 欠片の数(欠片.大きさ).ok_or(Error::Malformed)?;
    if 欠片.総数 != 総数 || 欠片.番号 >= 総数 {
        return Err(Error::Malformed);
    }
    if 欠片.中身.len() != 欠片の長さ(欠片.大きさ, 欠片.番号, 総数) {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// 組み直している途中の束。
#[derive(Debug)]
struct 途中 {
    頭: ファイルの欠片,
    欠片たち: HashMap<u32, Vec<u8>>,
}

/// **欠片を受けて組み直す棚。**束ごとに集め、全部そろったら指紋を確かめて返す。
#[derive(Debug, Default)]
pub struct 組み直しの棚 {
    束たち: HashMap<(PublicKey, [u8; 16]), 途中>,
    /// **組み終えた束**（新しい順に [`済んだ束の数`] まで）。直接の線と主催の配り直しの両方で
    /// 届いた 2 本目の欠片で、組み終えた束をもう一度組み始めない
    済んだ: std::collections::VecDeque<(PublicKey, [u8; 16])>,
}

/// 組み終えた束を覚えておく数。
const 済んだ束の数: usize = 64;

/// 欠片を足した結果。
#[derive(Debug, PartialEq, Eq)]
pub enum 足した結果 {
    /// まだそろっていない（そろった数・総数）。
    途中(u32, u32),
    /// そろって、指紋が合った。
    そろった(届いたファイル),
    /// もう組み終えた束の欠片（2 本目の道で届いた分）。何もしない。
    もう届いた,
}

impl 組み直しの棚 {
    /// **欠片を足す。**頭が前の欠片と食い違う・指紋が合わない・同時に組む束が多すぎるなら断る
    /// （食い違った束と、合わなかった束は捨てる）。
    pub fn 足す(&mut self, 欠片: ファイルの欠片) -> Result<足した結果, Error> {
        検める(&欠片)?;
        let 鍵 = (欠片.from, 欠片.束);
        if self.済んだ.contains(&鍵) {
            return Ok(足した結果::もう届いた);
        }
        if !self.束たち.contains_key(&鍵) && self.束たち.len() >= FILE_ASSEMBLING_MAX {
            return Err(Error::Malformed);
        }
        let 途中 = self.束たち.entry(鍵).or_insert_with(|| 途中 {
            頭: ファイルの欠片 {
                中身: Vec::new(),
                番号: 0,
                ..欠片.clone()
            },
            欠片たち: HashMap::new(),
        });
        let 頭 = &途中.頭;
        if 頭.名前 != 欠片.名前
            || 頭.大きさ != 欠片.大きさ
            || 頭.印 != 欠片.印
            || 頭.総数 != 欠片.総数
            || 頭.宛 != 欠片.宛
            || 頭.話し手 != 欠片.話し手
        {
            self.束たち.remove(&鍵);
            return Err(Error::Malformed);
        }
        途中.欠片たち.insert(欠片.番号, 欠片.中身);
        let そろった数 = u32::try_from(途中.欠片たち.len()).unwrap_or(u32::MAX);
        let 総数 = 途中.頭.総数;
        if そろった数 < 総数 {
            return Ok(足した結果::途中(そろった数, 総数));
        }
        let 途中 = self.束たち.remove(&鍵).ok_or(Error::Malformed)?;
        self.済んだ.push_front(鍵);
        self.済んだ.truncate(済んだ束の数);
        let mut 中身 = Vec::with_capacity(usize::try_from(途中.頭.大きさ).unwrap_or(0));
        for 番号 in 0..総数 {
            中身.extend_from_slice(途中.欠片たち.get(&番号).ok_or(Error::Malformed)?);
        }
        let 印: [u8; 32] = Sha256::digest(&中身).into();
        if 印 != 途中.頭.印 {
            return Err(Error::Malformed);
        }
        let 頭 = 途中.頭;
        Ok(足した結果::そろった(届いたファイル {
            from: 頭.from,
            話し手: 頭.話し手,
            宛: 頭.宛,
            束: 頭.束,
            名前: 頭.名前,
            印,
            中身,
        }))
    }

    /// 組み直している束の数。
    #[must_use]
    pub fn 途中の数(&self) -> usize {
        self.束たち.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 鍵(n: u8) -> PublicKey {
        warifu_core::Seed::from_bytes([n; 32])
            .profile("Personal")
            .device("PC")
            .public_key()
    }

    #[test]
    fn 割って詰めて読んで組み直すと_元のファイルに戻り_指紋の頭も出る() {
        let 中身: Vec<u8> = (0..(FILE_PIECE_MAX * 2 + 1000))
            .map(|i| (i % 251) as u8)
            .collect();
        let 欠片たち = 分ける(
            鍵(1),
            Some("見積くん".to_owned()),
            Some(鍵(2)),
            [7; 16],
            "見積.md",
            &中身,
        )
        .expect("割れる");
        assert_eq!(欠片たち.len(), 3);
        let mut 棚 = 組み直しの棚::default();
        // 順を入れ替えて受けても組める
        let mut 結果 = None;
        for 欠片 in 欠片たち.iter().rev() {
            let 読んだ = 読む(&詰める(欠片).expect("詰める")).expect("読める");
            assert_eq!(&読んだ, 欠片);
            結果 = Some(棚.足す(読んだ).expect("足せる"));
        }
        let Some(足した結果::そろった(届いた)) = 結果 else {
            panic!("そろっていない: {結果:?}");
        };
        assert_eq!(届いた.中身, 中身);
        assert_eq!(届いた.名前, "見積.md");
        assert_eq!(届いた.話し手.as_deref(), Some("見積くん"));
        assert_eq!(棚.途中の数(), 0);
        // 2 本目の道で届いた同じ欠片で、組み終えた束を組み始めない
        assert!(matches!(
            棚.足す(欠片たち[0].clone()),
            Ok(足した結果::もう届いた)
        ));
        assert_eq!(棚.途中の数(), 0);
        let 頭 = 指紋の頭(&届いた.印);
        assert_eq!(頭.len(), 9);
        assert!(頭.contains('-'));
    }

    #[test]
    fn 中身を書き換えた欠片は_指紋が合わず_届いたことにしない() {
        let 中身 = vec![1u8; FILE_PIECE_MAX + 10];
        let mut 欠片たち = 分ける(鍵(1), None, None, [1; 16], "a.txt", &中身).expect("割れる");
        欠片たち[1].中身[0] ^= 0xFF;
        let mut 棚 = 組み直しの棚::default();
        assert!(matches!(
            棚.足す(欠片たち[0].clone()),
            Ok(足した結果::途中(1, 2))
        ));
        assert!(棚.足す(欠片たち[1].clone()).is_err());
        assert_eq!(棚.途中の数(), 0);
    }

    #[test]
    fn 頭が前の欠片と食い違えば_その束を捨てる() {
        let 中身 = vec![2u8; FILE_PIECE_MAX + 10];
        let 欠片たち = 分ける(鍵(1), None, None, [2; 16], "a.txt", &中身).expect("割れる");
        let mut 棚 = 組み直しの棚::default();
        棚.足す(欠片たち[0].clone()).expect("1 つ目");
        let mut 偽 = 欠片たち[1].clone();
        偽.名前 = "b.txt".to_owned();
        assert!(棚.足す(偽).is_err());
        assert_eq!(棚.途中の数(), 0);
    }

    #[test]
    fn 道を作れる名前と_大きすぎるファイルと_空のファイルは送らない() {
        for 名前 in ["../etc/passwd", "a/b", "a\\b", "..", ".", "", "改\n行"] {
            assert!(
                分ける(鍵(1), None, None, [0; 16], 名前, b"x").is_err(),
                "{名前:?}"
            );
        }
        assert!(分ける(鍵(1), None, None, [0; 16], "空.txt", b"").is_err());
        let 大きい = vec![0u8; usize::try_from(FILE_MAX).unwrap() + 1];
        assert!(分ける(鍵(1), None, None, [0; 16], "大.bin", &大きい).is_err());
    }

    #[test]
    fn 長さの合わない欠片と_番号が総数を超える欠片は読まない() {
        let 欠片 =
            分ける(鍵(1), None, None, [3; 16], "a.txt", b"hello").expect("割れる")[0].clone();
        let mut 長い = 欠片.clone();
        長い.中身.push(0);
        assert!(詰める(&長い).is_err());
        let mut 荷 = 詰める(&欠片).expect("詰める");
        荷.push(0);
        assert!(読む(&荷).is_err());
        let mut 外 = 欠片;
        外.番号 = 1;
        assert!(詰める(&外).is_err());
    }

    #[test]
    fn 同時に組む束が多すぎれば_新しい束は断る() {
        let mut 棚 = 組み直しの棚::default();
        let 中身 = vec![0u8; FILE_PIECE_MAX + 1];
        for i in 0..FILE_ASSEMBLING_MAX {
            let 束 = [u8::try_from(i).unwrap(); 16];
            let 一つ目 = 分ける(鍵(1), None, None, 束, "a", &中身).expect("割れる")[0].clone();
            棚.足す(一つ目).expect("足せる");
        }
        let 次 = 分ける(鍵(1), None, None, [99; 16], "a", &中身).expect("割れる")[0].clone();
        assert!(棚.足す(次).is_err());
    }

    #[test]
    fn 実行できる型は_名前の後ろで見分ける() {
        for 名前 in [
            "setup.EXE",
            "run.sh",
            "x.command",
            "a.ps1",
            "Tool.app",
            "b.JAR",
        ] {
            assert!(実行できる型か(名前), "{名前}");
        }
        for 名前 in ["見積.md", "写真.jpg", "data.csv", "README", "a.pdf"] {
            assert!(!実行できる型か(名前), "{名前}");
        }
    }
}
