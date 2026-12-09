//! **部屋の預け物**（0.1.68）。開発・試しの ID・パスワード・API キーを、部屋の決めた相手にだけ渡す。
//!
//! 人が ID とパスワードを忘れて困らないためにある。値は会話に流さない。
//!
//! # 形
//!
//! - **対象者**は、預けた人と宛先（人・席）だけ。主催でも、対象者でなければ見られない・押せない
//! - 預けるとき、預けた人の機械で中身（名前・目的・値・預けた人・宛先・版・預けた日）をまとめ、
//!   **対象者の機械の身元の鍵ごとに封をする**（同じ機械の対象者は 1 封）。名前と目的も封の中
//! - **主催の機械**は封の束（乱数の id・版・どの封がどの鍵宛てか）だけを持つ。対象者でなければ開けられない
//! - **対象者の機械**は、自分宛ての封を受け取ったらその場で開けて、**OS の秘密の置き場**へ入れる。
//!   平文のファイルには部屋の id・乱数の id・版だけを書く（`warifu-vault` の目録）
//! - 直す・取り消すたびに版を上げ、封を配り直す。取り消しと、宛先から外れた機械には「消した」の印の封を配る。
//!   受けた機械は新しい版で置き換えるか、消す
//!
//! - **封の中は、預けた機械が署名する。**封は使い捨ての鍵で作るので、封だけでは誰が作ったか分からない。
//!   運ぶ主催や部屋のほかの面々が、偽の預け物や偽の「消した」を作れないように、受けた機械が署名を確かめる
//!
//! # ほかの機械へ（第 2 段）
//!
//! 預けた機械 ──［束］──► 主催 ──［封］──► 対象者の機械。主催は束を控え、対象者が入ってきたときに渡す。
//! 席の取り出しの頼み・人の答え・取り出しの記録も、宛の機械の鍵で封をして同じ道で運ぶ（[`便`]）。
//! 主催は荷を開けられない。
//!
//! # 足りないもの
//!
//! 同じ PC の人と席は身元の鍵を共有するので、席が宛先ならその PC の人も技術上は開けうる（画面・口では出さない）。
//! 主催の機械は、どの機械が預けたか（預けた機械の鍵）と、どの機械宛ての封かは知る（中身は知らない）。

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use warifu_core::{Device, PublicKey};
use warifu_vault::{RoomSecretBundle, RoomSecretCopy, RoomSecretLog, Vault};

/// OS の置き場の「サービス」。メールの秘密と混ぜない。
pub const サービス: &str = "warifu-room-secret";
/// 名前の長さ（文字）。
pub const 名前の上限: usize = 64;
/// 目的の 1 行の長さ（文字）。
pub const 目的の上限: usize = 200;
/// 値の長さ（文字）。
pub const 値の上限: usize = 4096;
/// 宛先の数。
pub const 宛先の上限: usize = 32;

/// 対象者が人か席か。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum 相手の種 {
    /// 人（その機械の人）。
    人,
    /// 席（その機械のエージェント。名札で分ける）。
    席,
}

/// 預けた人・宛先の 1 人。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 相手 {
    /// 人か席か。
    pub 種: 相手の種,
    /// その人・席が居る機械の身元の鍵（文字）。
    pub 鍵: String,
    /// 呼び名（人の名乗り・席の名札）。席はこの名で見分ける。
    pub 名: String,
}

/// **封の中身**（開けた写し）。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 中身 {
    /// 部屋の id（全文）。
    pub 部屋: String,
    /// 預け物の id（乱数）。
    pub id: String,
    /// 版。
    pub 版: u64,
    /// 名前（`shop-develop/admin` など）。
    pub 名前: String,
    /// 何のための値か（1 行）。
    pub 目的: String,
    /// 値。
    pub 値: String,
    /// 預けた人。
    pub 預けた人: 相手,
    /// 宛先。
    pub 宛先: Vec<相手>,
    /// 預けた日（UNIX 秒）。
    pub 預けた日: u64,
}

/// **値を記録に出さない**（`{:?}` で値が写らないように）。
impl std::fmt::Debug for 中身 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("中身")
            .field("部屋", &self.部屋)
            .field("id", &self.id)
            .field("版", &self.版)
            .field("値", &"（伏せ字）")
            .finish_non_exhaustive()
    }
}

/// 封に入れるもの。預け物か、「消した」の印。
#[derive(Serialize, Deserialize)]
#[serde(tag = "型")]
enum 封の中 {
    預け物(中身),
    消した {
        部屋: String,
        id: String,
        版: u64,
    },
}

/// **署名した包み**（封の中に入れる）。`中` を、`鍵` の機械が署名した。
#[derive(Serialize, Deserialize)]
struct 包み {
    中: String,
    鍵: String,
    署名: String,
}

/// 中身を包んで署名し、`鍵` の機械宛てに封をする（base64）。
fn 封じる(自分: &Device, 中: &[u8], 鍵: &str) -> Result<String, String> {
    let 包 = 包み {
        中: 符号().encode(中),
        鍵: 鍵の字(自分),
        署名: 符号().encode(自分.sign(中).to_bytes()),
    };
    let 字 = serde_json::to_vec(&包).map_err(|e| format!("封の中身を作れません: {e}"))?;
    let 相手: PublicKey = 鍵.parse().map_err(|_| "宛の鍵が読めません".to_owned())?;
    let 封 = warifu_seal::seal(相手, &字).map_err(|e| format!("封ができません: {e}"))?;
    Ok(符号().encode(封.to_bytes()))
}

/// 自分宛ての封を開けて、署名を確かめる。返りは中身と、署名した機械の鍵。
fn 開けて確かめる(自分: &Device, 封: &str) -> Result<(Vec<u8>, String), String> {
    let 束 = 符号().decode(封).map_err(|_| "封が読めません".to_owned())?;
    let 封 = warifu_seal::Sealed::from_bytes(&束).ok_or("封が読めません")?;
    let 字 =
        warifu_seal::open(自分, &封).map_err(|_| "この機械宛ての封ではありません".to_owned())?;
    let 包: 包み = serde_json::from_slice(&字).map_err(|_| "封の中身の形が違います".to_owned())?;
    let 中 = 符号()
        .decode(&包.中)
        .map_err(|_| "封の中身の形が違います".to_owned())?;
    let 署名: [u8; 64] = 符号()
        .decode(&包.署名)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or("署名が読めません")?;
    let 鍵: PublicKey = 包
        .鍵
        .parse()
        .map_err(|_| "署名した機械の鍵が読めません".to_owned())?;
    鍵.verify(&中, &warifu_core::Signature::from_bytes(署名))
        .map_err(|_| "署名が合いません".to_owned())?;
    Ok((中, 包.鍵))
}

/// **OS の秘密の置き場**（試験では手元の箱に替える）。
pub trait 置き場 {
    /// 置く（同じ利用者は置き換える）。
    ///
    /// # Errors
    /// 置けないとき。
    fn 置く(&self, 利用者: &str, 字: &str) -> Result<(), String>;
    /// 読む。
    ///
    /// # Errors
    /// 無い・読めないとき。
    fn 読む(&self, 利用者: &str) -> Result<String, String>;
    /// 消す（無くても通す）。
    ///
    /// # Errors
    /// 消せないとき。
    fn 消す(&self, 利用者: &str) -> Result<(), String>;
}

/// キーチェーン（macOS）・資格情報マネージャー（Windows）。
pub struct OSの置き場;

impl 置き場 for OSの置き場 {
    fn 置く(&self, 利用者: &str, 字: &str) -> Result<(), String> {
        warifu_imap::keychain::符号の字を置く(サービス, 利用者, "warifu 部屋の預け物", 字)
            .map_err(|e| e.to_string())
    }
    fn 読む(&self, 利用者: &str) -> Result<String, String> {
        warifu_imap::keychain::読む_口(サービス, 利用者).map_err(|e| e.to_string())
    }
    fn 消す(&self, 利用者: &str) -> Result<(), String> {
        warifu_imap::keychain::消す_口(サービス, 利用者)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

fn 利用者(部屋: &str, id: &str) -> String {
    format!("{部屋}/{id}")
}

fn 符号() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
}

pub fn 鍵の字(d: &Device) -> String {
    warifu_core::base32::encode(&d.public_key().to_bytes())
}

/// **預ける形を検める。**名前は空白なし、目的は 1 行、値は制御文字なし、宛先は 1 人以上。
///
/// # Errors
/// 形が違うとき、人が読む訳。
pub fn 検める(名前: &str, 目的: &str, 値: &str, 宛先: &[相手]) -> Result<(), String> {
    let 名前の数 = 名前.chars().count();
    if 名前の数 == 0
        || 名前の数 > 名前の上限
        || 名前.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(format!(
            "名前は 1〜{名前の上限} 字で、空白を入れずに書いてください"
        ));
    }
    let 目的の数 = 目的.trim().chars().count();
    if 目的の数 == 0 || 目的の数 > 目的の上限 || 目的.chars().any(char::is_control) {
        return Err(format!(
            "何のための値かを 1 行（{目的の上限} 字まで）で書いてください"
        ));
    }
    let 値の数 = 値.chars().count();
    if 値の数 == 0 || 値の数 > 値の上限 || 値.chars().any(char::is_control) {
        return Err(format!(
            "値は 1〜{値の上限} 字で、改行を入れずに書いてください"
        ));
    }
    if 宛先.is_empty() || 宛先.len() > 宛先の上限 {
        return Err(format!("宛先を 1〜{宛先の上限} 人選んでください"));
    }
    for 一人 in 宛先 {
        if 一人.鍵.parse::<PublicKey>().is_err() || 一人.名.trim().is_empty() {
            return Err("宛先の機械の鍵が読めません".into());
        }
    }
    Ok(())
}

/// **対象者の機械の鍵**（預けた人と宛先・重ねない）。
#[must_use]
pub fn 対象の鍵(c: &中身) -> Vec<String> {
    let mut 鍵たち: Vec<String> = Vec::new();
    for k in std::iter::once(&c.預けた人.鍵).chain(c.宛先.iter().map(|a| &a.鍵)) {
        if !鍵たち.contains(k) {
            鍵たち.push(k.clone());
        }
    }
    鍵たち
}

/// **この機械の人が対象者か**（預けた人か、宛先の人）。人が画面で見られ、エージェントの頼みに押せるのはこの人だけ。
#[must_use]
pub fn 人が対象か(c: &中身, 自分の鍵: &str) -> bool {
    c.預けた人.鍵 == 自分の鍵
        || c.宛先
            .iter()
            .any(|a| a.種 == 相手の種::人 && a.鍵 == 自分の鍵)
}

/// **この機械のその席が宛先か。**席は名札で見分ける。
#[must_use]
pub fn 席が対象か(c: &中身, 自分の鍵: &str, 名札: &str) -> bool {
    let 名札 = 名札.trim();
    !名札.is_empty()
        && c.宛先
            .iter()
            .any(|a| a.種 == 相手の種::席 && a.鍵 == 自分の鍵 && a.名.trim() == 名札)
}

fn 封をする(
    自分: &Device,
    中: &封の中,
    鍵たち: &[String],
) -> Result<Vec<(String, String)>, String> {
    let 字 = serde_json::to_vec(中).map_err(|e| format!("封の中身を作れません: {e}"))?;
    鍵たち
        .iter()
        .map(|k| Ok((k.clone(), 封じる(自分, &字, k)?)))
        .collect()
}

/// 受け取った封をどうしたか。
#[derive(Debug, PartialEq, Eq)]
pub enum 受けた {
    /// 置き場へ入れた（新しい・新しい版）。
    置いた,
    /// 置き場から消した（取り消し・宛先から外れた）。
    消した,
    /// 持っている版より古いので、何もしなかった。
    古い,
}

/// **自分宛ての封を受け取る**（ここが、封を開ける唯一の所）。開けた中身は OS の置き場へ入れ、目録には版だけを書く。
///
/// ほかの機械から届いた封もここを通す。
///
/// # Errors
/// 開けられない・形が違う・置けないとき。
pub fn 受け取る(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    部屋: &str,
    id: &str,
    封: &str,
) -> Result<受けた, String> {
    let (字, 署名した) = 開けて確かめる(自分, 封)?;
    let 中: 封の中 =
        serde_json::from_slice(&字).map_err(|_| "封の中身の形が違います".to_owned())?;
    let (封の部屋, 封のid, 版) = match &中 {
        封の中::預け物(c) => (c.部屋.as_str(), c.id.as_str(), c.版),
        封の中::消した { 部屋, id, 版 } => (部屋.as_str(), id.as_str(), *版),
    };
    // **預けた機械が署名したものだけを受ける**（運ぶ主催・部屋の面々が偽の封を作れないように）
    let 前の写し = 写しを引く(v, 場, 部屋, id);
    match &中 {
        封の中::預け物(c) if c.預けた人.鍵 != 署名した => {
            return Err("預けた人の機械が署名した封ではありません".into());
        }
        // 「消した」は、いま持っている写しを預けた機械からだけ受ける。持っていなければ消すものが無い
        封の中::消した { .. } => match &前の写し {
            Some(c) if c.預けた人.鍵 == 署名した => {}
            Some(_) => return Err("預けた人の機械が署名した封ではありません".into()),
            None => return Ok(受けた::古い),
        },
        // 直した版は、前の版を預けた機械からだけ受ける
        封の中::預け物(c) => {
            if 前の写し
                .as_ref()
                .is_some_and(|p| p.預けた人.鍵 != c.預けた人.鍵)
            {
                return Err("預けた人の機械が署名した封ではありません".into());
            }
        }
    }
    // 外の札と中身が食い違う封（すり替え）は受けない
    if 封の部屋 != 部屋 || 封のid != id {
        return Err("封の中身が、届いた部屋と食い違っています".into());
    }
    let 前 = v
        .room_secret_copies()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|c| c.room == 部屋 && c.id == id);
    if 前.as_ref().is_some_and(|c| c.version >= 版) {
        return Ok(受けた::古い);
    }
    let 自分の鍵 = 鍵の字(自分);
    match 中 {
        封の中::預け物(c) if 対象の鍵(&c).contains(&自分の鍵) => {
            let 置く字 = 符号().encode(serde_json::to_vec(&c).map_err(|e| e.to_string())?);
            場.置く(&利用者(部屋, id), &置く字)?;
            v.save_room_secret_copy(&RoomSecretCopy {
                room: 部屋.to_owned(),
                id: id.to_owned(),
                version: 版,
            })
            .map_err(|e| e.to_string())?;
            Ok(受けた::置いた)
        }
        _ => {
            写しを消す(v, 場, 部屋, id)?;
            Ok(受けた::消した)
        }
    }
}

fn 写しを消す(v: &Vault, 場: &dyn 置き場, 部屋: &str, id: &str) -> Result<(), String> {
    場.消す(&利用者(部屋, id))?;
    v.forget_room_secret_copy(部屋, id)
        .map_err(|e| e.to_string())?;
    v.forget_room_secret_log(部屋, id)
        .map_err(|e| e.to_string())
}

/// **封の束のうち、この機械宛てを受け取る。**ほかの機械宛ては束に残し、[`配る封`] から渡す。
///
/// # Errors
/// この機械宛ての封を受け取れなかったとき。
pub fn 配る(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    束: &RoomSecretBundle,
) -> Result<(), String> {
    let 自分の鍵 = 鍵の字(自分);
    for (鍵, 封) in &束.seals {
        if *鍵 == 自分の鍵 {
            受け取る(v, 場, 自分, &束.room, &束.id, 封)?;
        }
    }
    Ok(())
}

/// **その鍵の機械へ渡す封**（主催の機械）。入ってきた時・求められた時に、ここから渡す。
#[must_use]
pub fn 配る封(v: &Vault, 部屋: &str, 鍵: &str) -> Vec<(String, u64, String)> {
    v.room_secret_bundles()
        .unwrap_or_default()
        .into_iter()
        .filter(|b| b.room == 部屋)
        .filter_map(|b| {
            let 封 = b.seals.iter().find(|(k, _)| k == 鍵)?.1.clone();
            Some((b.id, b.version, 封))
        })
        .collect()
}

fn 新しい_id() -> Result<String, String> {
    let mut 字 = [0u8; 16];
    getrandom::fill(&mut 字).map_err(|_| "乱数が取れません".to_owned())?;
    Ok(字.iter().map(|b| format!("{b:02x}")).collect())
}

/// **預ける**（預けた人の機械）。封をして束を控え、この機械宛ての封を受け取る。
/// 返りの束を、主催へ（主催なら対象者へ）渡すのは呼ぶ側。
///
/// # Errors
/// 形が違う・封ができない・置けないとき。
#[allow(clippy::too_many_arguments)]
pub fn 預ける(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    部屋: &str,
    名前: &str,
    目的: &str,
    値: &str,
    預けた人の名: &str,
    宛先: Vec<相手>,
    今: u64,
) -> Result<(中身, RoomSecretBundle), String> {
    検める(名前, 目的, 値, &宛先)?;
    let c = 中身 {
        部屋: 部屋.to_owned(),
        id: 新しい_id()?,
        版: 1,
        名前: 名前.to_owned(),
        目的: 目的.trim().to_owned(),
        値: 値.to_owned(),
        預けた人: 相手 {
            種: 相手の種::人,
            鍵: 鍵の字(自分),
            名: 預けた人の名.to_owned(),
        },
        宛先,
        預けた日: 今,
    };
    let 束 = RoomSecretBundle {
        room: c.部屋.clone(),
        id: c.id.clone(),
        version: c.版,
        owner: 鍵の字(自分),
        seals: 封をする(自分, &封の中::預け物(c.clone()), &対象の鍵(&c))?,
    };
    v.save_room_secret_bundle(&束).map_err(|e| e.to_string())?;
    配る(v, 場, 自分, &束)?;
    Ok((c, 束))
}

/// **この機械に置いている写し**（全部の部屋）。置き場から読めないものは飛ばす。
#[must_use]
pub fn 写したち(v: &Vault, 場: &dyn 置き場) -> Vec<中身> {
    v.room_secret_copies()
        .unwrap_or_default()
        .iter()
        .filter_map(|c| 写しを読む(場, &c.room, &c.id))
        .collect()
}

/// その 1 件の写し。
#[must_use]
pub fn 写しを引く(v: &Vault, 場: &dyn 置き場, 部屋: &str, id: &str) -> Option<中身> {
    v.room_secret_copies()
        .ok()?
        .iter()
        .any(|c| c.room == 部屋 && c.id == id)
        .then(|| 写しを読む(場, 部屋, id))
        .flatten()
}

fn 写しを読む(場: &dyn 置き場, 部屋: &str, id: &str) -> Option<中身> {
    let 字 = 場.読む(&利用者(部屋, id)).ok()?;
    let c: 中身 = serde_json::from_slice(&符号().decode(字).ok()?).ok()?;
    (c.部屋 == 部屋 && c.id == id).then_some(c)
}

/// 直すもの（`None` はそのまま）。
#[derive(Default)]
pub struct 直し {
    /// 目的。
    pub 目的: Option<String>,
    /// 値。
    pub 値: Option<String>,
    /// 宛先。
    pub 宛先: Option<Vec<相手>>,
}

fn 預けた本人の写し(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    部屋: &str,
    id: &str,
) -> Result<(中身, RoomSecretBundle), String> {
    let c = 写しを引く(v, 場, 部屋, id).ok_or("その預け物は見当たりません")?;
    if c.預けた人.鍵 != 鍵の字(自分) {
        return Err("直す・取り消すのは、預けた人だけです".into());
    }
    let 束 = v
        .room_secret_bundles()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|b| b.room == 部屋 && b.id == id)
        .ok_or("この機械に封の束がありません（預けた PC で直してください）")?;
    Ok((c, 束))
}

/// 前の束と前の中身から、新しい版で外れる鍵（前に配った鍵のうち、新しい対象に無いもの）。
fn 外れる鍵(
    前の束: &RoomSecretBundle, 前: &中身, 新しい対象: &[String]
) -> Vec<String> {
    let mut 外れる: Vec<String> = Vec::new();
    for k in 前の束
        .seals
        .iter()
        .map(|(k, _)| k)
        .chain(対象の鍵(前).iter())
    {
        if !新しい対象.contains(k) && !外れる.contains(k) {
            外れる.push(k.clone());
        }
    }
    外れる
}

/// **直す**（預けた人だけ）。版を上げて封をし直し、宛先から外れた機械には「消した」の印を配る。
///
/// # Errors
/// 預けた人でない・形が違う・置けないとき。
pub fn 直す(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    部屋: &str,
    id: &str,
    直し: 直し,
) -> Result<(中身, RoomSecretBundle), String> {
    let (前, 前の束) = 預けた本人の写し(v, 場, 自分, 部屋, id)?;
    let mut c = 前.clone();
    if let Some(目的) = 直し.目的 {
        c.目的 = 目的.trim().to_owned();
    }
    if let Some(値) = 直し.値 {
        c.値 = 値;
    }
    if let Some(宛先) = 直し.宛先 {
        c.宛先 = 宛先;
    }
    検める(&c.名前, &c.目的, &c.値, &c.宛先)?;
    c.版 = 前の束.version.max(前.版) + 1;
    let 新しい対象 = 対象の鍵(&c);
    let 外れる = 外れる鍵(&前の束, &前, &新しい対象);
    let mut seals = 封をする(自分, &封の中::預け物(c.clone()), &新しい対象)?;
    seals.extend(封をする(
        自分,
        &封の中::消した {
            部屋: c.部屋.clone(),
            id: c.id.clone(),
            版: c.版,
        },
        &外れる,
    )?);
    let 束 = RoomSecretBundle {
        room: c.部屋.clone(),
        id: c.id.clone(),
        version: c.版,
        owner: 鍵の字(自分),
        seals,
    };
    v.save_room_secret_bundle(&束).map_err(|e| e.to_string())?;
    配る(v, 場, 自分, &束)?;
    Ok((c, 束))
}

/// **取り消す**（預けた人だけ）。前に配った全部の機械へ「消した」の印を配る。
///
/// # Errors
/// 預けた人でない・置けないとき。
pub fn 取り消す(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    部屋: &str,
    id: &str,
) -> Result<RoomSecretBundle, String> {
    let (前, 前の束) = 預けた本人の写し(v, 場, 自分, 部屋, id)?;
    let 版 = 前の束.version.max(前.版) + 1;
    let 外れる = 外れる鍵(&前の束, &前, &[]);
    let 束 = RoomSecretBundle {
        room: 部屋.to_owned(),
        id: id.to_owned(),
        version: 版,
        owner: 鍵の字(自分),
        seals: 封をする(
            自分,
            &封の中::消した {
                部屋: 部屋.to_owned(),
                id: id.to_owned(),
                版,
            },
            &外れる,
        )?,
    };
    v.save_room_secret_bundle(&束).map_err(|e| e.to_string())?;
    配る(v, 場, 自分, &束)?;
    Ok(束)
}

/// **見た・取り出したを記録する**（ここが記録の唯一の入口）。値も名前も書かない。
/// ほかの機械での取り出しを預けた人へ返したもの（[`記録を受ける`]）も、ここを通す。
pub fn 記録する(
    v: &Vault, 部屋: &str, id: &str, 何: &str, 誰: &str, 押した: &str, 今: u64
) {
    if let Err(e) = v.append_room_secret_log(&RoomSecretLog {
        room: 部屋.to_owned(),
        id: id.to_owned(),
        what: 何.to_owned(),
        who: 誰.to_owned(),
        pressed: 押した.to_owned(),
        at: 今,
    }) {
        記録!("預け物: 見た記録を書けませんでした: {e}");
    }
}

/// **主催が、預けた機械から束を受ける。**控えて、この機械宛ての封を受け取り、ほかの機械へ渡す封を返す。
///
/// 束は預けた機械から直に来たもの（`出した` = 経路の相手）だけを受ける。同じ預け物を直す・取り消すのは、
/// 前の束を預けた機械だけで、版は上がっていなければならない。主催は封を開けない。
///
/// # Errors
/// 預けた機械と出した機械が違う・版が古い・置けないとき。
pub fn 主催が束を受ける(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    出した: &str,
    束: &RoomSecretBundle,
) -> Result<Vec<(String, String)>, String> {
    if 束.owner != 出した {
        return Err("預けた機械から直に来た束ではありません".into());
    }
    let 前 = v
        .room_secret_bundles()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|b| b.room == 束.room && b.id == 束.id);
    if let Some(前) = 前 {
        if 前.owner != 束.owner {
            return Err("ほかの機械が預けたものは、直せません".into());
        }
        if 前.version >= 束.version {
            return Err("持っている版より古い束です".into());
        }
    }
    v.save_room_secret_bundle(束).map_err(|e| e.to_string())?;
    let 自分の鍵 = 鍵の字(自分);
    let mut ほか = Vec::new();
    for (鍵, 封) in &束.seals {
        if *鍵 == 自分の鍵 {
            if let Err(e) = 受け取る(v, 場, 自分, &束.room, &束.id, 封) {
                記録!("預け物: 主催宛ての封を受け取れませんでした: {e}");
            }
        } else {
            ほか.push((鍵.clone(), 封.clone()));
        }
    }
    Ok(ほか)
}

/// **機械どうしで運ぶ荷**（`Notice::預け物` の荷）。束と封のほかは、宛の機械の鍵で封をして署名してある。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "種")]
pub enum 便 {
    /// 預けた機械 → 主催。封の束（開けられない）。
    束 {
        /// 預け物の id。
        id: String,
        /// 版。
        版: u64,
        /// 鍵と封。
        封たち: Vec<(String, String)>,
    },
    /// 主催 → 対象者の機械。その機械宛ての封。
    封 {
        /// 預け物の id。
        id: String,
        /// 版。
        版: u64,
        /// 封（base64）。
        封: String,
    },
    /// 対象者 → 主催。「自分宛ての封を全部ください」。
    求める,
    /// 「預け物の便を読めますか」（宛先の候補を出すときに聞く）。
    聞く {
        /// 問いの番号。
        番号: u64,
    },
    /// 「読めます」。
    読める {
        /// 問いの番号。
        番号: u64,
    },
    /// 席の機械 → 押せる人の機械。席の取り出しの頼み（封）。
    頼み {
        /// 封（base64）。
        封: String,
    },
    /// 押せる人の機械 → 席の機械。押した答え（封）。
    答え {
        /// 封（base64）。
        封: String,
    },
    /// 取り出した機械 → 預けた人の機械。記録（封）。
    記録 {
        /// 封（base64）。
        封: String,
    },
    /// **パスワード帳の 1 件**（0.1.69）。渡す機械 → 受ける機械。宛の機械の鍵で封をして署名してある。
    ログイン {
        /// 封（base64）。
        封: String,
    },
    /// **受け取ったかの答え**（0.1.69）。受けた機械 → 渡した機械（封）。
    ログインの答え {
        /// 封（base64）。
        封: String,
    },
}

impl 便 {
    /// 荷にする。
    #[must_use]
    pub fn 荷(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
    /// 荷を読む。知らない形は `None`（新しい版の便を、古い形に読み替えない）。
    #[must_use]
    pub fn 読む(荷: &[u8]) -> Option<Self> {
        serde_json::from_slice(荷).ok()
    }
}

/// 席の取り出しの頼み（封の中）。**値は持たない。**
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 頼みの中 {
    /// 部屋の id。
    pub 部屋: String,
    /// 預け物の id。
    pub id: String,
    /// 席の機械の番号（答えで返す）。
    pub 番号: u64,
    /// どの席か（名札）。
    pub 席: String,
    /// なぜ要るか。
    pub 訳: String,
}

/// 押した答え（封の中）。**値は持たない**（値は席の機械が自分の写しから出す）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 答えの中 {
    /// 部屋の id。
    pub 部屋: String,
    /// 預け物の id。
    pub id: String,
    /// 席の機械の番号。
    pub 番号: u64,
    /// 渡してよいか。
    pub 渡す: bool,
    /// 押した人の名。
    pub 押した人: String,
}

/// 取り出しの記録（封の中）。値も名前も持たない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 記録の中 {
    /// 部屋の id。
    pub 部屋: String,
    /// 預け物の id。
    pub id: String,
    /// 何をしたか。
    pub 何: String,
    /// 誰が。
    pub 誰: String,
    /// 押した人。
    pub 押した: String,
    /// いつ（UNIX 秒）。
    pub いつ: u64,
}

/// 中身を `宛` の機械宛てに封をして署名する（頼み・答え・記録）。
///
/// # Errors
/// 宛の鍵が読めない・封ができないとき。
pub fn 封をして渡す<T: Serialize>(
    自分: &Device, 中: &T, 宛: &str
) -> Result<String, String> {
    let 字 = serde_json::to_vec(中).map_err(|e| format!("中身を作れません: {e}"))?;
    封じる(自分, &字, 宛)
}

/// 自分宛ての封を開け、署名を確かめて中身を読む。返りは中身と、署名した機械の鍵。
///
/// # Errors
/// 開けられない・署名が合わない・形が違うとき。
pub fn 開けて読む<T: serde::de::DeserializeOwned>(
    自分: &Device,
    封: &str,
) -> Result<(T, String), String> {
    let (字, 鍵) = 開けて確かめる(自分, 封)?;
    let 中 = serde_json::from_slice(&字).map_err(|_| "封の中身の形が違います".to_owned())?;
    Ok((中, 鍵))
}

/// **押せる人の機械**（預けた人と宛先の人・重ねない）。席の頼みはここへ届ける。
#[must_use]
pub fn 押せる機械(c: &中身) -> Vec<String> {
    let mut 鍵たち = vec![c.預けた人.鍵.clone()];
    for a in &c.宛先 {
        if a.種 == 相手の種::人 && !鍵たち.contains(&a.鍵) {
            鍵たち.push(a.鍵.clone());
        }
    }
    鍵たち
}

/// **ほかの機械から届いた頼みを受けるか**（押せる人の機械で）。
/// 署名した機械のその席が宛先で、この機械の人が押せる人のときだけ。返りはその預け物の写し。
#[must_use]
pub fn 頼みを受けるか(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    頼: &頼みの中,
    署名した: &str,
) -> Option<中身> {
    let c = 写しを引く(v, 場, &頼.部屋, &頼.id)?;
    (席が対象か(&c, 署名した, &頼.席) && 人が対象か(&c, &鍵の字(自分))).then_some(c)
}

/// **届いた答えを受けるか**（席の機械で）。署名した機械が、その預け物の押せる人の機械のときだけ。
#[must_use]
pub fn 答えを受けるか(c: &中身, 署名した: &str) -> bool {
    押せる機械(c).iter().any(|k| k == 署名した)
}

/// **ほかの機械での取り出しの記録を受ける**（預けた人の機械で）。
/// 署名した機械が対象者で、この機械が預けた機械のときだけ記録する。受けたら `true`。
pub fn 記録を受ける(
    v: &Vault,
    場: &dyn 置き場,
    自分: &Device,
    中: &記録の中,
    署名した: &str,
) -> bool {
    let Some(c) = 写しを引く(v, 場, &中.部屋, &中.id) else {
        return false;
    };
    if c.預けた人.鍵 != 鍵の字(自分) || !対象の鍵(&c).iter().any(|k| k == 署名した)
    {
        return false;
    }
    記録する(v, &中.部屋, &中.id, &中.何, &中.誰, &中.押した, 中.いつ);
    true
}

/// **部屋を畳んだ。**その部屋の封の束・写し（置き場から）・記録を消す。
pub fn 畳む_置き場(v: &Vault, 場: &dyn 置き場, 部屋: &str) {
    match v.forget_room_secrets(部屋) {
        Ok(消した) => {
            for c in 消した {
                if let Err(e) = 場.消す(&利用者(&c.room, &c.id)) {
                    記録!("預け物: 置き場から消せませんでした: {e}");
                }
            }
        }
        Err(e) => 記録!("預け物: 部屋の預け物を消せませんでした: {e}"),
    }
}

/// 部屋を畳んだ（この機械の置き場で）。
pub fn 畳む(部屋: &str) {
    if let Ok(v) = Vault::default_location() {
        畳む_置き場(&v, &OSの置き場, 部屋);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// 手元の箱（OS の置き場の代わり）。
    #[derive(Default)]
    struct 箱(RefCell<HashMap<String, String>>);

    impl 置き場 for 箱 {
        fn 置く(&self, 利用者: &str, 字: &str) -> Result<(), String> {
            self.0.borrow_mut().insert(利用者.to_owned(), 字.to_owned());
            Ok(())
        }
        fn 読む(&self, 利用者: &str) -> Result<String, String> {
            self.0
                .borrow()
                .get(利用者)
                .cloned()
                .ok_or_else(|| "無い".into())
        }
        fn 消す(&self, 利用者: &str) -> Result<(), String> {
            self.0.borrow_mut().remove(利用者);
            Ok(())
        }
    }

    struct 機械 {
        v: Vault,
        場: 箱,
        身元: Device,
    }

    impl 機械 {
        fn new(名: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "warifu-room-secret-{名}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("作れる");
            Self {
                v: Vault::at(dir),
                場: 箱::default(),
                身元: warifu_core::Seed::generate()
                    .expect("乱数")
                    .profile("試験")
                    .device(名),
            }
        }
        fn 鍵(&self) -> String {
            鍵の字(&self.身元)
        }
        /// 第 2 段の代わりに、主催の束からこの機械宛ての封を受け取る。
        fn 主催から受け取る(&self, 主催: &機械, 部屋: &str) {
            for (id, _, 封) in 配る封(&主催.v, 部屋, &self.鍵()) {
                受け取る(&self.v, &self.場, &self.身元, 部屋, &id, &封).expect("受け取れる");
            }
        }
    }

    fn 席(m: &機械, 名: &str) -> 相手 {
        相手 {
            種: 相手の種::席,
            鍵: m.鍵(),
            名: 名.into(),
        }
    }
    fn 人(m: &機械, 名: &str) -> 相手 {
        相手 {
            種: 相手の種::人,
            鍵: m.鍵(),
            名: 名.into(),
        }
    }

    const 値: &str = "pa$$ word!42";

    #[test]
    fn 預けると_預けた機械の置き場に入り_控えのファイルには名前も目的も値も無い() {
        let a = 機械::new("預け");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "shop-develop/admin",
            "試しの管理画面",
            値,
            "あ",
            vec![席(&a, "shopapp")],
            1,
        )
        .expect("預けられる");
        assert_eq!(写したち(&a.v, &a.場).len(), 1);
        assert_eq!(
            写しを引く(&a.v, &a.場, "R1", &c.id).map(|c| c.値),
            Some(値.to_owned())
        );
        for path in [a.v.room_secret_bundles_path(), a.v.room_secret_index_path()] {
            let 字 = std::fs::read_to_string(&path).expect("読める");
            for 出ないもの in ["shop-develop", "試しの管理画面", 値, "pa$$"] {
                assert!(!字.contains(出ないもの), "{path:?} に {出ないもの} が出た");
            }
        }
        // 置き場の字も平文ではない（符号にしてある）
        assert!(a.場.0.borrow().values().all(|s| !s.contains(値)));
    }

    #[test]
    fn 主催が対象者でないとき_主催の機械の控えから名前も値も読めない() {
        let 主催 = 機械::new("主催");
        let b = 機械::new("宛先");
        // 主催の機械の上で、宛先 b だけに向けた預け物を作る（預けた人も b）。第 1 段の形を崩さないことを見る
        let 中 = 中身 {
            部屋: "R1".into(),
            id: "x1".into(),
            版: 1,
            名前: "shop-develop/admin".into(),
            目的: "試し".into(),
            値: 値.into(),
            預けた人: 人(&b, "び"),
            宛先: vec![席(&b, "shopapp")],
            預けた日: 1,
        };
        let 束 = RoomSecretBundle {
            room: "R1".into(),
            id: "x1".into(),
            version: 1,
            owner: b.鍵(),
            seals: 封をする(&b.身元, &封の中::預け物(中.clone()), &対象の鍵(&中))
                .expect("封ができる"),
        };
        主催.v.save_room_secret_bundle(&束).expect("置ける");
        配る(&主催.v, &主催.場, &主催.身元, &束).expect("配れる");
        // 主催には写しが無く、束の封も開かない
        assert!(写したち(&主催.v, &主催.場).is_empty());
        assert!(主催.場.0.borrow().is_empty());
        let (_, 封) = &束.seals[0];
        assert!(受け取る(&主催.v, &主催.場, &主催.身元, "R1", "x1", 封).is_err());
        let 字 = std::fs::read_to_string(主催.v.room_secret_bundles_path()).expect("読める");
        assert!(!字.contains("shopapp") && !字.contains(値));
        // 宛先の機械は開けられる
        b.主催から受け取る(&主催, "R1");
        assert_eq!(写したち(&b.v, &b.場).len(), 1);
    }

    #[test]
    fn 封は対象者の鍵でしか開かない() {
        let a = 機械::new("開く");
        let 他 = 機械::new("他人");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "k",
            "目的",
            値,
            "あ",
            vec![席(&a, "s")],
            1,
        )
        .expect("預けられる");
        let 封 = 配る封(&a.v, "R1", &a.鍵()).pop().expect("封がある").2;
        assert!(受け取る(&他.v, &他.場, &他.身元, "R1", &c.id, &封).is_err());
        assert!(
            配る封(&a.v, "R1", &他.鍵()).is_empty(),
            "対象者でない鍵には封が無い"
        );
    }

    #[test]
    fn 宛先でない席と人は対象にならない() {
        let a = 機械::new("見分け");
        let b = 機械::new("見分け2");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "k",
            "目的",
            値,
            "あ",
            vec![席(&a, "shopapp"), 人(&b, "び")],
            1,
        )
        .expect("預けられる");
        assert!(席が対象か(&c, &a.鍵(), "shopapp"));
        assert!(!席が対象か(&c, &a.鍵(), "helper"));
        assert!(
            !席が対象か(&c, &b.鍵(), "shopapp"),
            "別の機械の同じ名札は別の席"
        );
        assert!(人が対象か(&c, &a.鍵()), "預けた人は対象者");
        assert!(人が対象か(&c, &b.鍵()));
        let 他 = 機械::new("見分け3");
        assert!(!人が対象か(&c, &他.鍵()));
    }

    #[test]
    fn 直したら対象者の写しが新しい版に_取り消したら消える() {
        let a = 機械::new("直し");
        let b = 機械::new("直し宛先");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び")],
            1,
        )
        .expect("預けられる");
        b.主催から受け取る(&a, "R1");
        let (直した, _) = 直す(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            &c.id,
            直し {
                値: Some("new-pass".into()),
                ..直し::default()
            },
        )
        .expect("直せる");
        assert_eq!(直した.版, 2);
        b.主催から受け取る(&a, "R1");
        for (m, 名) in [(&a, "預けた機械"), (&b, "宛先の機械")] {
            let 写し = 写しを引く(&m.v, &m.場, "R1", &c.id).expect(名);
            assert_eq!((写し.版, 写し.値.as_str()), (2, "new-pass"), "{名}");
        }
        取り消す(&a.v, &a.場, &a.身元, "R1", &c.id).expect("取り消せる");
        b.主催から受け取る(&a, "R1");
        assert!(写したち(&a.v, &a.場).is_empty());
        assert!(写したち(&b.v, &b.場).is_empty());
        assert!(b.場.0.borrow().is_empty(), "置き場からも消える");
    }

    #[test]
    fn 宛先から外したら_その機械の写しは消える() {
        let a = 機械::new("外す");
        let b = 機械::new("外す宛先");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び"), 席(&a, "s")],
            1,
        )
        .expect("預けられる");
        b.主催から受け取る(&a, "R1");
        assert_eq!(写したち(&b.v, &b.場).len(), 1);
        直す(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            &c.id,
            直し {
                宛先: Some(vec![席(&a, "s")]),
                ..直し::default()
            },
        )
        .expect("直せる");
        b.主催から受け取る(&a, "R1");
        assert!(写したち(&b.v, &b.場).is_empty());
        assert_eq!(写したち(&a.v, &a.場).len(), 1, "預けた機械には残る");
    }

    #[test]
    fn 直す_取り消すのは預けた人だけ() {
        let a = 機械::new("本人");
        let b = 機械::new("本人でない");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び")],
            1,
        )
        .expect("預けられる");
        b.主催から受け取る(&a, "R1");
        assert!(取り消す(&b.v, &b.場, &b.身元, "R1", &c.id).is_err());
        assert!(直す(&b.v, &b.場, &b.身元, "R1", &c.id, 直し::default()).is_err());
    }

    #[test]
    fn 部屋を畳むと_束も写しも記録も消える() {
        let a = 機械::new("畳む");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R1",
            "k",
            "目的",
            値,
            "あ",
            vec![席(&a, "s")],
            1,
        )
        .expect("預けられる");
        記録する(&a.v, "R1", &c.id, "見た", "あ", "", 2);
        畳む_置き場(&a.v, &a.場, "R1");
        assert!(写したち(&a.v, &a.場).is_empty());
        assert!(a.場.0.borrow().is_empty());
        assert!(a.v.room_secret_bundles().expect("読める").is_empty());
        assert!(a.v.room_secret_log().expect("読める").is_empty());
    }

    #[test]
    fn 形の悪い預け物は断る() {
        let a = 機械::new("形");
        let 宛 = vec![席(&a, "s")];
        assert!(検める("a b", "目的", 値, &宛).is_err(), "名前に空白");
        assert!(検める("k", "", 値, &宛).is_err(), "目的が空");
        assert!(検める("k", "目的", "a\nb", &宛).is_err(), "値に改行");
        assert!(検める("k", "目的", 値, &[]).is_err(), "宛先が空");
        assert!(検める("k", "目的", 値, &宛).is_ok());
        // 中身の {:?} に値が出ない
        let (c, _) =
            預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", 宛, 1).expect("預けられる");
        assert!(!format!("{c:?}").contains(値));
    }

    // ───────────── ほかの機械へ（第 2 段）─────────────

    /// 主催が束を受け、その鍵の機械へ渡す封を届けたことにする（便の道の代わり）。
    fn 主催へ(主催: &機械, 出した: &機械, 束: &RoomSecretBundle) -> Vec<String> {
        主催が束を受ける(&主催.v, &主催.場, &主催.身元, &出した.鍵(), 束)
            .expect("受けられる")
            .into_iter()
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn ほかの機械の預け物を_主催は運ぶだけで開けず_対象者の機械にだけ封がある() {
        let 主催 = 機械::new("運ぶ主催");
        let a = 機械::new("運ぶ預け");
        let b = 機械::new("運ぶ宛先");
        let 他 = 機械::new("運ぶ他人");
        let (c, 束) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び")],
            1,
        )
        .expect("預けられる");
        let mut 渡す先 = 主催へ(&主催, &a, &束);
        渡す先.sort();
        let mut 対象 = vec![a.鍵(), b.鍵()];
        対象.sort();
        assert_eq!(渡す先, 対象, "渡すのは対象者の機械だけ");
        // 主催は控えるが、開けられない
        assert!(写したち(&主催.v, &主催.場).is_empty());
        assert!(主催.場.0.borrow().is_empty());
        for (_, 封) in &束.seals {
            assert!(受け取る(&主催.v, &主催.場, &主催.身元, "R2", &c.id, 封).is_err());
        }
        // 対象者でない機械には、封が 1 つも無い（有ることも分からない）
        assert!(配る封(&主催.v, "R2", &他.鍵()).is_empty());
        b.主催から受け取る(&主催, "R2");
        assert_eq!(
            写しを引く(&b.v, &b.場, "R2", &c.id).map(|c| c.値),
            Some(値.to_owned())
        );
    }

    #[test]
    fn 遅れて入った対象者は_いちばん新しい版に追いつく() {
        let 主催 = 機械::new("追い主催");
        let a = 機械::new("追い預け");
        let b = 機械::new("追い宛先");
        let (c, 束) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び")],
            1,
        )
        .expect("預けられる");
        主催へ(&主催, &a, &束);
        let (_, 束2) = 直す(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            &c.id,
            直し {
                値: Some("v2".into()),
                ..直し::default()
            },
        )
        .expect("直せる");
        主催へ(&主催, &a, &束2);
        // b はここで初めて入る
        b.主催から受け取る(&主催, "R2");
        let 写し = 写しを引く(&b.v, &b.場, "R2", &c.id).expect("届く");
        assert_eq!((写し.版, 写し.値.as_str()), (2, "v2"));
    }

    #[test]
    fn 取り消しは_遅れて入った機械にも効く() {
        let 主催 = 機械::new("消し主催");
        let a = 機械::new("消し預け");
        let b = 機械::new("消し宛先");
        let (c, 束) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び")],
            1,
        )
        .expect("預けられる");
        主催へ(&主催, &a, &束);
        b.主催から受け取る(&主催, "R2");
        assert_eq!(写したち(&b.v, &b.場).len(), 1);
        // b が抜けている間に取り消す
        let 束2 = 取り消す(&a.v, &a.場, &a.身元, "R2", &c.id).expect("取り消せる");
        主催へ(&主催, &a, &束2);
        b.主催から受け取る(&主催, "R2");
        assert!(写したち(&b.v, &b.場).is_empty());
        assert!(b.場.0.borrow().is_empty());
    }

    #[test]
    fn 預けた機械でない束と_偽の封は受けない() {
        let 主催 = 機械::new("偽主催");
        let a = 機械::new("偽預け");
        let b = 機械::new("偽宛先");
        let (c, 束) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            "k",
            "目的",
            値,
            "あ",
            vec![人(&b, "び")],
            1,
        )
        .expect("預けられる");
        主催へ(&主催, &a, &束);
        // b が a のふりをして、同じ預け物を直した束を出す
        let mut 偽 = 束.clone();
        偽.version = 9;
        assert!(
            主催が束を受ける(&主催.v, &主催.場, &主催.身元, &b.鍵(), &偽).is_err(),
            "出した機械と持ち主が違う"
        );
        偽.owner = b.鍵();
        assert!(
            主催が束を受ける(&主催.v, &主催.場, &主催.身元, &b.鍵(), &偽).is_err(),
            "前の束の持ち主と違う"
        );
        // 主催が a を名乗った預け物を作り、b へ渡しても b は受けない（署名が a ではない）
        let 中 = 中身 {
            id: "偽".into(),
            ..写しを引く(&a.v, &a.場, "R2", &c.id).expect("ある")
        };
        let 偽の封 = 封をする(&主催.身元, &封の中::預け物(中), &[b.鍵()]).expect("封はできる");
        assert!(受け取る(&b.v, &b.場, &b.身元, "R2", "偽", &偽の封[0].1).is_err());
        // 主催が「消した」を作っても、b の写しは消えない
        b.主催から受け取る(&主催, "R2");
        let 偽の消し = 封をする(
            &主催.身元,
            &封の中::消した {
                部屋: "R2".into(),
                id: c.id.clone(),
                版: 99,
            },
            &[b.鍵()],
        )
        .expect("封はできる");
        assert!(受け取る(&b.v, &b.場, &b.身元, "R2", &c.id, &偽の封[0].1).is_err());
        assert!(受け取る(&b.v, &b.場, &b.身元, "R2", &c.id, &偽の消し[0].1).is_err());
        assert_eq!(写したち(&b.v, &b.場).len(), 1);
    }

    #[test]
    fn ほかの機械の席の頼みは_押せる人の機械で受け_答えは押せる人のものだけ受ける() {
        let 主催 = 機械::new("頼み主催");
        let a = 機械::new("頼み預け");
        let 席の機械 = 機械::new("頼み席");
        let 他 = 機械::new("頼み他人");
        let (c, 束) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            "k",
            "目的",
            値,
            "あ",
            vec![席(&席の機械, "s")],
            1,
        )
        .expect("預けられる");
        主催へ(&主催, &a, &束);
        席の機械.主催から受け取る(&主催, "R2");
        let 写し = 写しを引く(&席の機械.v, &席の機械.場, "R2", &c.id).expect("届く");
        assert_eq!(
            押せる機械(&写し),
            vec![a.鍵()],
            "席の機械に人の宛先が無ければ、押せるのは預けた人だけ"
        );
        // 席の機械 → 預けた人の機械
        let 頼 = 頼みの中 {
            部屋: "R2".into(),
            id: c.id.clone(),
            番号: 7,
            席: "s".into(),
            訳: "試しの画面に入る".into(),
        };
        let 封 = 封をして渡す(&席の機械.身元, &頼, &a.鍵()).expect("封ができる");
        assert!(
            開けて読む::<頼みの中>(&主催.身元, &封).is_err(),
            "運ぶ主催は開けられない"
        );
        let (届いた, 署名した): (頼みの中, String) = 開けて読む(&a.身元, &封).expect("開く");
        assert!(頼みを受けるか(&a.v, &a.場, &a.身元, &届いた, &署名した).is_some());
        // 宛先でない席の名・宛先でない機械からの頼みは受けない
        let 違う席 = 頼みの中 {
            席: "helper".into(),
            ..届いた.clone()
        };
        assert!(頼みを受けるか(&a.v, &a.場, &a.身元, &違う席, &署名した).is_none());
        assert!(頼みを受けるか(&a.v, &a.場, &a.身元, &届いた, &他.鍵()).is_none());
        // 答え：押せる人の機械が署名したものだけ
        let 答 = 答えの中 {
            部屋: "R2".into(),
            id: c.id.clone(),
            番号: 7,
            渡す: true,
            押した人: "あ".into(),
        };
        let (_, 署名) = 開けて読む::<答えの中>(
            &席の機械.身元,
            &封をして渡す(&a.身元, &答, &席の機械.鍵()).expect("封"),
        )
        .expect("開く");
        assert!(答えを受けるか(&写し, &署名));
        let (_, 偽) = 開けて読む::<答えの中>(
            &席の機械.身元,
            &封をして渡す(&主催.身元, &答, &席の機械.鍵()).expect("封"),
        )
        .expect("開く");
        assert!(!答えを受けるか(&写し, &偽), "主催は押せない");
    }

    #[test]
    fn ほかの機械での取り出しの記録は_預けた人の機械に残り_対象者でない機械の記録は受けない() {
        let a = 機械::new("記録預け");
        let b = 機械::new("記録宛先");
        let 他 = 機械::new("記録他人");
        let (c, _) = 預ける(
            &a.v,
            &a.場,
            &a.身元,
            "R2",
            "k",
            "目的",
            値,
            "あ",
            vec![席(&b, "s")],
            1,
        )
        .expect("預けられる");
        let 中 = 記録の中 {
            部屋: "R2".into(),
            id: c.id.clone(),
            何: "取り出した".into(),
            誰: "s".into(),
            押した: "あ".into(),
            いつ: 5,
        };
        assert!(記録を受ける(&a.v, &a.場, &a.身元, &中, &b.鍵()));
        assert!(!記録を受ける(&a.v, &a.場, &a.身元, &中, &他.鍵()));
        let 記録 = a.v.room_secret_log().expect("読める");
        assert_eq!(記録.len(), 1);
        assert_eq!(
            (記録[0].who.as_str(), 記録[0].pressed.as_str()),
            ("s", "あ")
        );
        // 値も名前も記録に出ない
        let 字 = std::fs::read_to_string(a.v.room_secret_log_path()).expect("読める");
        assert!(!字.contains(値) && !字.contains("\tk\t"));
    }

    #[test]
    fn 便は荷に往復し_知らない形は読まない() {
        for b in [
            便::束 {
                id: "x".into(),
                版: 2,
                封たち: vec![("K".into(), "S".into())],
            },
            便::封 {
                id: "x".into(),
                版: 1,
                封: "S".into(),
            },
            便::求める,
            便::聞く { 番号: 3 },
            便::読める { 番号: 3 },
        ] {
            assert_eq!(便::読む(&b.荷()), Some(b));
        }
        assert_eq!(便::読む(r#"{"種":"新しい形"}"#.as_bytes()), None);
    }
}
