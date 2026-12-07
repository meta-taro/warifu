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
//! # 足りないもの（第 1 段）
//!
//! 配るのは同じ機械の中だけ（[`配る`]）。ほかの機械へ封を渡す道と、そこでの取り出しの記録を預けた人へ
//! 返す道は第 2 段で、それぞれ [`配る封`] と [`記録する`] に寄せてある。
//! 同じ PC の人と席は身元の鍵を共有するので、席が宛先ならその PC の人も技術上は開けうる（画面・口では出さない）。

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
    消した { 部屋: String, id: String, 版: u64 },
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

fn 鍵の字(d: &Device) -> String {
    warifu_core::base32::encode(&d.public_key().to_bytes())
}

/// **預ける形を検める。**名前は空白なし、目的は 1 行、値は制御文字なし、宛先は 1 人以上。
///
/// # Errors
/// 形が違うとき、人が読む訳。
pub fn 検める(名前: &str, 目的: &str, 値: &str, 宛先: &[相手]) -> Result<(), String> {
    let 名前の数 = 名前.chars().count();
    if 名前の数 == 0 || 名前の数 > 名前の上限 || 名前.chars().any(|c| c.is_whitespace() || c.is_control()) {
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
        return Err(format!("値は 1〜{値の上限} 字で、改行を入れずに書いてください"));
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
        || c
            .宛先
            .iter()
            .any(|a| a.種 == 相手の種::人 && a.鍵 == 自分の鍵)
}

/// **この機械のその席が宛先か。**席は名札で見分ける。
#[must_use]
pub fn 席が対象か(c: &中身, 自分の鍵: &str, 名札: &str) -> bool {
    let 名札 = 名札.trim();
    !名札.is_empty()
        && c
            .宛先
            .iter()
            .any(|a| a.種 == 相手の種::席 && a.鍵 == 自分の鍵 && a.名.trim() == 名札)
}

fn 封をする(中: &封の中, 鍵たち: &[String]) -> Result<Vec<(String, String)>, String> {
    let 字 = serde_json::to_vec(中).map_err(|e| format!("封の中身を作れません: {e}"))?;
    鍵たち
        .iter()
        .map(|k| {
            let 鍵: PublicKey = k.parse().map_err(|_| "対象者の鍵が読めません".to_owned())?;
            let 封 = warifu_seal::seal(鍵, &字).map_err(|e| format!("封ができません: {e}"))?;
            Ok((k.clone(), 符号().encode(封.to_bytes())))
        })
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
/// 第 2 段で、ほかの機械から届いた封もここを通す。
///
/// # Errors
/// 開けられない・形が違う・置けないとき。
pub fn 受け取る(
    v: &Vault, 場: &dyn 置き場, 自分: &Device, 部屋: &str, id: &str, 封: &str
) -> Result<受けた, String> {
    let 束 = 符号().decode(封).map_err(|_| "封が読めません".to_owned())?;
    let 封 = warifu_seal::Sealed::from_bytes(&束).ok_or("封が読めません")?;
    let 字 = warifu_seal::open(自分, &封).map_err(|_| "この機械宛ての封ではありません".to_owned())?;
    let 中: 封の中 = serde_json::from_slice(&字).map_err(|_| "封の中身の形が違います".to_owned())?;
    let (封の部屋, 封のid, 版) = match &中 {
        封の中::預け物(c) => (c.部屋.as_str(), c.id.as_str(), c.版),
        封の中::消した { 部屋, id, 版 } => (部屋.as_str(), id.as_str(), *版),
    };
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
    v.forget_room_secret_copy(部屋, id).map_err(|e| e.to_string())?;
    v.forget_room_secret_log(部屋, id).map_err(|e| e.to_string())
}

/// **封の束を配る**（主催の機械）。第 1 段は、この機械宛ての封をこの機械で受け取るだけ。
/// ほかの機械宛ては束に残し、第 2 段で [`配る封`] から渡す。
///
/// # Errors
/// この機械宛ての封を受け取れなかったとき。
pub fn 配る(v: &Vault, 場: &dyn 置き場, 自分: &Device, 束: &RoomSecretBundle) -> Result<(), String> {
    let 自分の鍵 = 鍵の字(自分);
    for (鍵, 封) in &束.seals {
        if *鍵 == 自分の鍵 {
            受け取る(v, 場, 自分, &束.room, &束.id, 封)?;
        }
    }
    Ok(())
}

/// **その鍵の機械へ渡す封**（主催の機械・第 2 段の入口）。入ってきた時・求められた時に、ここから渡す。
#[must_use]
// 第 2 段（ほかの機械へ渡す道）で呼ぶ。いまは試験だけが使う
#[allow(dead_code)]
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

/// **預ける**（預けた人の機械・第 1 段では主催の機械）。封をして束に置き、この機械へ配る。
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
) -> Result<中身, String> {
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
        seals: 封をする(&封の中::預け物(c.clone()), &対象の鍵(&c))?,
    };
    v.save_room_secret_bundle(&束).map_err(|e| e.to_string())?;
    配る(v, 場, 自分, &束)?;
    Ok(c)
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
    v: &Vault, 場: &dyn 置き場, 自分: &Device, 部屋: &str, id: &str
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
        .ok_or("この機械に封の束がありません（主催の機械で直してください）")?;
    Ok((c, 束))
}

/// 前の束と前の中身から、新しい版で外れる鍵（前に配った鍵のうち、新しい対象に無いもの）。
fn 外れる鍵(前の束: &RoomSecretBundle, 前: &中身, 新しい対象: &[String]) -> Vec<String> {
    let mut 外れる: Vec<String> = Vec::new();
    for k in 前の束.seals.iter().map(|(k, _)| k).chain(対象の鍵(前).iter()) {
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
    v: &Vault, 場: &dyn 置き場, 自分: &Device, 部屋: &str, id: &str, 直し: 直し
) -> Result<中身, String> {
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
    let mut seals = 封をする(&封の中::預け物(c.clone()), &新しい対象)?;
    seals.extend(封をする(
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
        seals,
    };
    v.save_room_secret_bundle(&束).map_err(|e| e.to_string())?;
    配る(v, 場, 自分, &束)?;
    Ok(c)
}

/// **取り消す**（預けた人だけ）。前に配った全部の機械へ「消した」の印を配る。
///
/// # Errors
/// 預けた人でない・置けないとき。
pub fn 取り消す(v: &Vault, 場: &dyn 置き場, 自分: &Device, 部屋: &str, id: &str) -> Result<(), String> {
    let (前, 前の束) = 預けた本人の写し(v, 場, 自分, 部屋, id)?;
    let 版 = 前の束.version.max(前.版) + 1;
    let 外れる = 外れる鍵(&前の束, &前, &[]);
    let 束 = RoomSecretBundle {
        room: 部屋.to_owned(),
        id: id.to_owned(),
        version: 版,
        seals: 封をする(
            &封の中::消した {
                部屋: 部屋.to_owned(),
                id: id.to_owned(),
                版,
            },
            &外れる,
        )?,
    };
    v.save_room_secret_bundle(&束).map_err(|e| e.to_string())?;
    配る(v, 場, 自分, &束)
}

/// **見た・取り出したを記録する**（ここが記録の唯一の入口）。値も名前も書かない。
/// 第 2 段で、ほかの機械での取り出しを預けた人へ返すときも、ここを通す。
pub fn 記録する(v: &Vault, 部屋: &str, id: &str, 何: &str, 誰: &str, 押した: &str, 今: u64) {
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
            self.0.borrow().get(利用者).cloned().ok_or_else(|| "無い".into())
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
                身元: warifu_core::Seed::generate().expect("乱数").profile("試験").device(名),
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
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "shop-develop/admin", "試しの管理画面", 値, "あ", vec![席(&a, "shopapp")], 1)
            .expect("預けられる");
        assert_eq!(写したち(&a.v, &a.場).len(), 1);
        assert_eq!(写しを引く(&a.v, &a.場, "R1", &c.id).map(|c| c.値), Some(値.to_owned()));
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
            seals: 封をする(&封の中::預け物(中.clone()), &対象の鍵(&中)).expect("封ができる"),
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
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", vec![席(&a, "s")], 1).expect("預けられる");
        let 封 = 配る封(&a.v, "R1", &a.鍵()).pop().expect("封がある").2;
        assert!(受け取る(&他.v, &他.場, &他.身元, "R1", &c.id, &封).is_err());
        assert!(配る封(&a.v, "R1", &他.鍵()).is_empty(), "対象者でない鍵には封が無い");
    }

    #[test]
    fn 宛先でない席と人は対象にならない() {
        let a = 機械::new("見分け");
        let b = 機械::new("見分け2");
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", vec![席(&a, "shopapp"), 人(&b, "び")], 1)
            .expect("預けられる");
        assert!(席が対象か(&c, &a.鍵(), "shopapp"));
        assert!(!席が対象か(&c, &a.鍵(), "helper"));
        assert!(!席が対象か(&c, &b.鍵(), "shopapp"), "別の機械の同じ名札は別の席");
        assert!(人が対象か(&c, &a.鍵()), "預けた人は対象者");
        assert!(人が対象か(&c, &b.鍵()));
        let 他 = 機械::new("見分け3");
        assert!(!人が対象か(&c, &他.鍵()));
    }

    #[test]
    fn 直したら対象者の写しが新しい版に_取り消したら消える() {
        let a = 機械::new("直し");
        let b = 機械::new("直し宛先");
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", vec![人(&b, "び")], 1).expect("預けられる");
        b.主催から受け取る(&a, "R1");
        let 直した = 直す(&a.v, &a.場, &a.身元, "R1", &c.id, 直し {
            値: Some("new-pass".into()),
            ..直し::default()
        })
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
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", vec![人(&b, "び"), 席(&a, "s")], 1)
            .expect("預けられる");
        b.主催から受け取る(&a, "R1");
        assert_eq!(写したち(&b.v, &b.場).len(), 1);
        直す(&a.v, &a.場, &a.身元, "R1", &c.id, 直し {
            宛先: Some(vec![席(&a, "s")]),
            ..直し::default()
        })
        .expect("直せる");
        b.主催から受け取る(&a, "R1");
        assert!(写したち(&b.v, &b.場).is_empty());
        assert_eq!(写したち(&a.v, &a.場).len(), 1, "預けた機械には残る");
    }

    #[test]
    fn 直す_取り消すのは預けた人だけ() {
        let a = 機械::new("本人");
        let b = 機械::new("本人でない");
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", vec![人(&b, "び")], 1).expect("預けられる");
        b.主催から受け取る(&a, "R1");
        assert!(取り消す(&b.v, &b.場, &b.身元, "R1", &c.id).is_err());
        assert!(直す(&b.v, &b.場, &b.身元, "R1", &c.id, 直し::default()).is_err());
    }

    #[test]
    fn 部屋を畳むと_束も写しも記録も消える() {
        let a = 機械::new("畳む");
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", vec![席(&a, "s")], 1).expect("預けられる");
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
        let c = 預ける(&a.v, &a.場, &a.身元, "R1", "k", "目的", 値, "あ", 宛, 1).expect("預けられる");
        assert!(!format!("{c:?}").contains(値));
    }
}
