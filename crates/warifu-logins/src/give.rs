//! **渡す・受け取る**。1 件のログインを、相手の機械の鍵にだけ開けられる封に入れて運ぶ。
//!
//! - 封の中は、渡した機械が**署名する**。封は使い捨ての鍵で作るので、封だけでは誰が作ったか分からない。
//!   運ぶ機械（ルームの主催など）が偽の荷を作れないよう、受けた機械が署名を確かめる
//! - 署名する中身に**宛の機械の鍵**を入れる。受けた機械が、開けた中身を別の機械宛てに封をし直しても、
//!   その機械は受けない
//! - 受け取るかは、受けた機械の人が画面で決める。受け取ったら、その機械のパスワード帳にしまう
//!
//! 値（パスワード）は会話・記録・エージェントの口に出さない。`{:?}` でも伏せる。

use base64::Engine as _;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use warifu_core::{Device, PublicKey};

use crate::book::{ログイン, 帳, 帳の訳, 書くもの};

/// **渡す荷**（封の中）。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 渡す荷 {
    /// 渡す番号（乱数）。答えで指す。
    pub 番号: String,
    /// 名前。
    pub title: String,
    /// ID。
    pub username: String,
    /// URL。
    pub url: String,
    /// 覚え書き。
    pub note: String,
    /// パスワード。
    pub password: String,
    /// 渡した人の名（人が読む）。
    pub 渡した人: String,
    /// エージェント宛てなら、その名札。人宛てなら `None`。
    pub エージェント: Option<String>,
}

impl std::fmt::Debug for 渡す荷 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("渡す荷")
            .field("番号", &self.番号)
            .field("title", &self.title)
            .field("password", &"（伏せ字）")
            .finish_non_exhaustive()
    }
}

/// **受け取ったかの答え**（封の中）。値は持たない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 渡した答え {
    /// 渡す番号。
    pub 番号: String,
    /// 受け取ったか。
    pub 受けた: bool,
    /// 答えた人の名（人が読む）。
    pub 名: String,
    /// 名前（渡した側で「『○○』を受け取りました」と出すため）。
    pub title: String,
}

/// 署名する包み。`中` は宛の鍵と中身。
#[derive(Serialize, Deserialize)]
struct 包み {
    中: String,
    鍵: String,
    署名: String,
}

#[derive(Serialize, Deserialize)]
struct 宛付き {
    宛: String,
    中: serde_json::Value,
}

fn 符号() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
}

/// 鍵の字（base32）。
#[must_use]
pub fn 鍵の字(k: &PublicKey) -> String {
    warifu_core::base32::encode(&k.to_bytes())
}

/// **封をする。**中身に宛の鍵を入れて署名し、宛の機械の鍵で封をする（1 行の字）。
///
/// # Errors
/// 中身が作れない・封ができないとき。
pub fn 封をする<T: Serialize>(
    自分: &Device, 中: &T, 宛: &PublicKey
) -> Result<String, String> {
    let 中身 = 宛付き {
        宛: 鍵の字(宛),
        中: serde_json::to_value(中).map_err(|e| format!("中身を作れません: {e}"))?,
    };
    let 字 = serde_json::to_vec(&中身).map_err(|e| format!("中身を作れません: {e}"))?;
    let 包 = 包み {
        中: 符号().encode(&字),
        鍵: 鍵の字(&自分.public_key()),
        署名: 符号().encode(自分.sign(&字).to_bytes()),
    };
    let 包の字 = serde_json::to_vec(&包).map_err(|e| format!("中身を作れません: {e}"))?;
    let 封 = warifu_seal::seal(*宛, &包の字).map_err(|e| format!("封ができません: {e}"))?;
    Ok(符号().encode(封.to_bytes()))
}

/// **封を開ける。**この機械宛てで、署名が合い、中の宛がこの機械のものだけを読む。返りは中身と署名した機械の鍵。
///
/// # Errors
/// この機械宛てでない・署名が合わない・形が違うとき。
pub fn 開ける<T: DeserializeOwned>(
    自分: &Device, 封: &str
) -> Result<(T, PublicKey), String> {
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
    let 中身: 宛付き =
        serde_json::from_slice(&中).map_err(|_| "封の中身の形が違います".to_owned())?;
    if 中身.宛 != 鍵の字(&自分.public_key()) {
        return Err("ほかの機械宛てに署名された中身です".into());
    }
    let 読めた =
        serde_json::from_value(中身.中).map_err(|_| "封の中身の形が違います".to_owned())?;
    Ok((読めた, 鍵))
}

/// **渡す荷を作る**（帳の 1 件とパスワードから）。
///
/// # Errors
/// 帳から読めない・乱数が取れないとき。
pub fn 荷を作る(
    b: &帳<'_>,
    id: &str,
    渡した人: &str,
    エージェント: Option<&str>,
) -> Result<渡す荷, 帳の訳> {
    let l = b.引く(id)?;
    let password = b.パスワード(id)?;
    Ok(渡す荷 {
        番号: crate::book::新しい_id()?,
        title: l.title,
        username: l.username,
        url: l.url,
        note: l.note,
        password,
        渡した人: 渡した人.trim().to_owned(),
        エージェント: エージェント
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
    })
}

/// **受け取る**（人が［受け取る］を押した）。同じ名前と ID の 1 件があれば、それを直す。無ければしまう。
///
/// # Errors
/// 形が違う・置けないとき。
pub fn 受け取る(b: &帳<'_>, 荷: &渡す荷) -> Result<ログイン, 帳の訳> {
    let 書く = 書くもの {
        title: 荷.title.clone(),
        username: 荷.username.clone(),
        password: 荷.password.clone(),
        url: 荷.url.clone(),
        note: 荷.note.clone(),
    };
    let 同じ = b
        .並べる()?
        .into_iter()
        .find(|l| l.title == 荷.title.trim() && l.username == 荷.username.trim());
    match 同じ {
        Some(l) => b.直す(&l.id, &書く),
        None => b.しまう(&書く),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::試し::箱;

    fn 機械(名: &str) -> Device {
        warifu_core::Seed::generate()
            .expect("乱数")
            .profile("試験")
            .device(名)
    }

    fn 見本の帳(場: &箱) -> String {
        帳::new(場)
            .しまう(&書くもの {
                title: "見本ショップ".into(),
                username: "user@example.com".into(),
                password: "pa55-見本".into(),
                url: "https://example.com".into(),
                note: String::new(),
            })
            .expect("しまえる")
            .id
    }

    #[test]
    fn 封をして渡し_宛の機械だけが開けて_受け取ると帳に入る() {
        let (渡す側, 受ける側, よそ) = (機械("A"), 機械("B"), 機械("C"));
        let 場a = 箱::default();
        let id = 見本の帳(&場a);
        let 荷 = 荷を作る(&帳::new(&場a), &id, "渡す人", None).expect("作れる");
        let 封 = 封をする(&渡す側, &荷, &受ける側.public_key()).expect("封ができる");
        assert!(!封.contains("pa55"), "封の字に値は見えない");
        assert!(
            開ける::<渡す荷>(&よそ, &封).is_err(),
            "ほかの機械は開けられない"
        );
        let (開けた, 署名した) = 開ける::<渡す荷>(&受ける側, &封).expect("開けられる");
        assert_eq!(署名した, 渡す側.public_key());
        assert_eq!(開けた, 荷);
        let 場b = 箱::default();
        let l = 受け取る(&帳::new(&場b), &開けた).expect("受け取れる");
        assert_eq!(l.title, "見本ショップ");
        assert_eq!(
            帳::new(&場b).パスワード(&l.id).expect("読める"),
            "pa55-見本"
        );
        // 同じ名前と ID なら、2 件にせず直す
        受け取る(&帳::new(&場b), &開けた).expect("受け取れる");
        assert_eq!(帳::new(&場b).並べる().expect("並ぶ").len(), 1);
    }

    #[test]
    fn 開けた中身を別の機械宛てに封をし直しても_その機械は受けない() {
        let (渡す側, 受ける側, よそ) = (機械("A"), 機械("B"), 機械("C"));
        let 答え = 渡した答え {
            番号: "1".into(),
            受けた: true,
            名: "B".into(),
            title: "見本".into(),
        };
        let 封 = 封をする(&渡す側, &答え, &受ける側.public_key()).expect("封ができる");
        // 受けた機械が、包み（署名付き）をそのまま、よその機械宛てに封をし直す
        let 束 = 符号().decode(&封).expect("字");
        let 包の字 = warifu_seal::open(
            &受ける側,
            &warifu_seal::Sealed::from_bytes(&束).expect("封"),
        )
        .expect("開く");
        let 封し直し = warifu_seal::seal(よそ.public_key(), &包の字).expect("封");
        let 封し直し = 符号().encode(封し直し.to_bytes());
        assert!(開ける::<渡した答え>(&よそ, &封し直し).is_err());
    }

    #[test]
    fn 署名の合わない封は受けない() {
        let (渡す側, 受ける側) = (機械("A"), 機械("B"));
        let 字 = serde_json::to_vec(&宛付き {
            宛: 鍵の字(&受ける側.public_key()),
            中: serde_json::json!({"番号":"1","受けた":true,"名":"x","title":"y"}),
        })
        .expect("字");
        let 包 = 包み {
            中: 符号().encode(&字),
            鍵: 鍵の字(&渡す側.public_key()),
            署名: 符号().encode([0u8; 64]),
        };
        let 封 = warifu_seal::seal(受ける側.public_key(), &serde_json::to_vec(&包).expect("字"))
            .expect("封");
        let 封 = 符号().encode(封.to_bytes());
        assert!(開ける::<渡した答え>(&受ける側, &封).is_err());
    }

    #[test]
    fn 荷の記録にパスワードは出ない() {
        let 場 = 箱::default();
        let id = 見本の帳(&場);
        let 荷 = 荷を作る(&帳::new(&場), &id, "渡す人", Some("見本エージェント")).expect("作れる");
        assert!(!format!("{荷:?}").contains("pa55"));
        assert_eq!(荷.エージェント.as_deref(), Some("見本エージェント"));
    }
}
