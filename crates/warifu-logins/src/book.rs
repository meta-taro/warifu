//! **パスワード帳の置き方**。OS の秘密の置き場の「サービス」`shared-logins` に、ほかのアプリ（sshboard）と同じ形で置く。
//!
//! ```text
//! index          {"version":2,"chunks":N}
//! index.0 …      {"version":2,"ids":[…]}            1 つに 32 件まで
//! entry.<id>     {"version":1,"id","title","username","url","note"}
//! password.<id>  パスワードの字そのもの
//! ```
//!
//! - id は乱数の 16 桁の 16 進
//! - 1 つの項目は UTF-16 で 1200 単位まで（Windows の資格情報マネージャーの上限に合わせる）。**書く前に断る**
//! - 知らない `version` は読まない・上書きしない（新しい版のアプリが書いたものを壊さない）
//! - **足すときも消すときも、パスワード → entry → index の順に書く。**index は書く直前に読み直し、
//!   自分の id だけを足す・外す（同じ帳を、ほかのアプリが同時に書いているかもしれない）
//! - index にあるのに entry が無い id は、消している途中で止まったもの。次に書くときに index から外す
//! - entry があるのに index に無いものは、足している途中で止まったもの。並べない
//!
//! sshboard が同じサービスに置くほかの項目（unlock-settings・master-password-hash・totp-seed）には触らない。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// OS の置き場の「サービス」。sshboard と同じ名前（同じ帳を読み書きする）。
pub const サービス: &str = "shared-logins";
/// index の 1 つに入れる id の数。
pub const 一束の数: usize = 32;
/// 1 つの項目の長さ（UTF-16 の単位）。
pub const 項目の上限: usize = 1200;

const 目録の版: u64 = 2;
const 項目の版: u64 = 1;
const 目録: &str = "index";

/// **OS の秘密の置き場**（試験では手元の箱に替える）。サービスは決めてあり、ここでは項目の名前だけを渡す。
pub trait 置き場 {
    /// 読む。無ければ `None`。
    ///
    /// # Errors
    /// 置き場が読めないとき。
    fn 読む(&self, 名: &str) -> Result<Option<String>, 帳の訳>;
    /// 置く（同じ名前は置き換える）。
    ///
    /// # Errors
    /// 置けないとき。
    fn 置く(&self, 名: &str, 字: &str) -> Result<(), 帳の訳>;
    /// 消す（無くても通す）。
    ///
    /// # Errors
    /// 消せないとき。
    fn 消す(&self, 名: &str) -> Result<(), 帳の訳>;
}

/// うまくいかなかった訳（人が読む文）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 帳の訳 {
    /// OS の置き場が読めない・書けない。
    置き場(String),
    /// 知らない版で書かれている（新しいアプリが書いたもの）。読まない・上書きしない。
    知らない版(String),
    /// 長すぎる（UTF-16 で 1200 単位を超える）。
    長すぎる(&'static str),
    /// 入れなければならない欄が空。
    空(&'static str),
    /// 1 行の欄に改行などが入っている。
    字(&'static str),
    /// その id は帳に無い。
    見当たらない,
    /// 置いてある字の形が違う。
    形(String),
}

impl std::fmt::Display for 帳の訳 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::置き場(e) => write!(f, "OS の秘密の置き場を使えません（{e}）"),
            Self::知らない版(何) => write!(
                f,
                "{何} が新しい形で書かれているので、触りません（割符を新しくしてください）"
            ),
            Self::長すぎる(何) => write!(f, "{何}が長すぎます"),
            Self::空(何) => write!(f, "{何}を入れてください"),
            Self::字(何) => write!(f, "{何}に改行は入れられません"),
            Self::見当たらない => write!(f, "そのログインは見当たりません"),
            Self::形(何) => write!(f, "{何} の形が読めません"),
        }
    }
}

impl std::error::Error for 帳の訳 {}

/// 帳の 1 件（パスワードは持たない）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ログイン {
    /// 乱数の id（16 桁の 16 進）。
    pub id: String,
    /// 名前（「お名前.com」など）。
    pub title: String,
    /// ID（利用者名・メールアドレス）。
    pub username: String,
    /// URL（無ければ空）。
    pub url: String,
    /// 覚え書き（無ければ空）。
    pub note: String,
}

/// しまう・直すときの中身。**パスワードを記録に出さない**（`{:?}` で伏せる）。
#[derive(Clone, Default, PartialEq, Eq)]
pub struct 書くもの {
    /// 名前。
    pub title: String,
    /// ID。
    pub username: String,
    /// パスワード。
    pub password: String,
    /// URL。
    pub url: String,
    /// 覚え書き。
    pub note: String,
}

impl std::fmt::Debug for 書くもの {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("書くもの")
            .field("title", &self.title)
            .field("username", &self.username)
            .field("password", &"（伏せ字）")
            .finish_non_exhaustive()
    }
}

/// UTF-16 の長さ。
#[must_use]
pub fn utf16の長さ(s: &str) -> usize {
    s.encode_utf16().count()
}

fn 一行か(s: &str) -> bool {
    !s.chars().any(char::is_control)
}

/// **しまう形を検める**（書く前に断る）。名前とパスワードは要る。名前・ID・URL は 1 行。
///
/// # Errors
/// 空・長すぎる・改行が入っているとき。
pub fn 検める(書く: &書くもの) -> Result<(), 帳の訳> {
    if 書く.title.trim().is_empty() {
        return Err(帳の訳::空("名前"));
    }
    if 書く.password.is_empty() {
        return Err(帳の訳::空("パスワード"));
    }
    for (字, 何) in [
        (&書く.title, "名前"),
        (&書く.username, "ID"),
        (&書く.url, "URL"),
    ] {
        if !一行か(字) {
            return Err(帳の訳::字(何));
        }
    }
    if utf16の長さ(&書く.password) > 項目の上限 {
        return Err(帳の訳::長すぎる("パスワード"));
    }
    // 名前・ID・URL・覚え書きは 1 つの項目（entry）に入る。まとめた長さで数える
    let 試し = 項目の字(&Map::new(), "0000000000000000", 書く)?;
    if utf16の長さ(&試し) > 項目の上限 {
        return Err(帳の訳::長すぎる(
            "名前・ID・URL・覚え書きを合わせた長さ",
        ));
    }
    Ok(())
}

/// entry の字を作る。`元` は前に置いてあった項目（知らない欄を残す）。
///
/// 欄の並びは sshboard と同じ（version・id・title・username・url・note、そのあとに知らない欄）。
fn 項目の字(
    元: &Map<String, Value>, id: &str, 書く: &書くもの
) -> Result<String, 帳の訳> {
    let 決まった: [(&str, Value); 6] = [
        ("version", Value::from(項目の版)),
        ("id", Value::from(id)),
        ("title", Value::from(書く.title.trim())),
        ("username", Value::from(書く.username.trim())),
        ("url", Value::from(書く.url.trim())),
        ("note", Value::from(書く.note.as_str())),
    ];
    let 知らない = 元
        .iter()
        .filter(|(k, _)| !決まった.iter().any(|(名, _)| 名 == k))
        .map(|(k, v)| (k.as_str(), v.clone()));
    let mut 欄たち = Vec::new();
    for (k, v) in 決まった
        .iter()
        .map(|(k, v)| (*k, v.clone()))
        .chain(知らない)
    {
        let 鍵 = serde_json::to_string(k).map_err(|e| 帳の訳::形(e.to_string()))?;
        let 値 = serde_json::to_string(&v).map_err(|e| 帳の訳::形(e.to_string()))?;
        欄たち.push(format!("{鍵}:{値}"));
    }
    Ok(format!("{{{}}}", 欄たち.join(",")))
}

fn 項目の名(id: &str) -> String {
    format!("entry.{id}")
}

fn パスワードの名(id: &str) -> String {
    format!("password.{id}")
}

fn 束の名(n: usize) -> String {
    format!("index.{n}")
}

fn 版を読む(v: &Value) -> Option<u64> {
    v.get("version").and_then(Value::as_u64)
}

/// 置き場の字を JSON の箱として読む。
fn 箱として読む(名: &str, 字: &str) -> Result<Map<String, Value>, 帳の訳> {
    match serde_json::from_str::<Value>(字) {
        Ok(Value::Object(m)) => Ok(m),
        _ => Err(帳の訳::形(名.to_owned())),
    }
}

/// 項目の読み方。
enum 項目 {
    /// 無い（消している途中で止まった・まだ置いていない）。
    無い,
    /// 知らない版（読まない・上書きしない）。
    知らない,
    /// 読めた。
    ある(ログイン, Map<String, Value>),
}

/// **パスワード帳**。置き場の上で、決めた順に読み書きする。
pub struct 帳<'a> {
    場: &'a dyn 置き場,
}

impl<'a> 帳<'a> {
    /// その置き場の帳。
    #[must_use]
    pub fn new(場: &'a dyn 置き場) -> Self {
        Self { 場 }
    }

    /// **index の id**（並びのまま）。index が無ければ空。知らない版なら読まない。
    fn 目録を読む(&self) -> Result<Vec<String>, 帳の訳> {
        let Some(字) = self.場.読む(目録)? else {
            return Ok(Vec::new());
        };
        let 頭 = 箱として読む(目録, &字)?;
        if 版を読む(&Value::Object(頭.clone())) != Some(目録の版) {
            return Err(帳の訳::知らない版(目録.into()));
        }
        let 束の数 = 頭.get("chunks").and_then(Value::as_u64).unwrap_or(0);
        let mut ids: Vec<String> = Vec::new();
        for n in 0..usize::try_from(束の数).unwrap_or(0) {
            let 名 = 束の名(n);
            // 書いている途中で止まった束は空として読む（id の entry は並べないだけで、消しはしない）
            let Some(字) = self.場.読む(&名)? else {
                continue;
            };
            let 束 = 箱として読む(&名, &字)?;
            if 版を読む(&Value::Object(束.clone())) != Some(目録の版) {
                return Err(帳の訳::知らない版(名));
            }
            for id in 束
                .get("ids")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if !ids.iter().any(|x| x == id) {
                    ids.push(id.to_owned());
                }
            }
        }
        Ok(ids)
    }

    /// 前に書いた束の数（書き直したあとで余りを消すため）。
    fn 束の数(&self) -> Result<usize, 帳の訳> {
        let Some(字) = self.場.読む(目録)? else {
            return Ok(0);
        };
        let 頭 = 箱として読む(目録, &字)?;
        Ok(頭
            .get("chunks")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0))
    }

    /// **index を書く**（束 → 頭 → 余った束を消す）。
    fn 目録を書く(&self, ids: &[String]) -> Result<(), 帳の訳> {
        let 前の数 = self.束の数()?;
        let 束たち: Vec<&[String]> = ids.chunks(一束の数).collect();
        for (n, 束) in 束たち.iter().enumerate() {
            let 並び = serde_json::to_string(束).map_err(|e| 帳の訳::形(e.to_string()))?;
            let 字 = format!(r#"{{"version":{目録の版},"ids":{並び}}}"#);
            self.場.置く(&束の名(n), &字)?;
        }
        let 頭 = format!(r#"{{"version":{目録の版},"chunks":{}}}"#, 束たち.len());
        self.場.置く(目録, &頭)?;
        for n in 束たち.len()..前の数 {
            self.場.消す(&束の名(n))?;
        }
        Ok(())
    }

    /// **index を読み直して、自分の id だけを足す・外す。**entry の無い id（消している途中）も外す。
    fn 目録を直す(&self, 足す: Option<&str>, 外す: Option<&str>) -> Result<(), 帳の訳> {
        let 今 = self.目録を読む()?;
        let mut 新 = Vec::with_capacity(今.len() + 1);
        for id in 今 {
            if Some(id.as_str()) == 外す {
                continue;
            }
            if matches!(self.項目を読む(&id)?, 項目::無い) {
                continue;
            }
            新.push(id);
        }
        if let Some(id) = 足す {
            if !新.iter().any(|x| x == id) {
                新.push(id.to_owned());
            }
        }
        self.目録を書く(&新)
    }

    fn 項目を読む(&self, id: &str) -> Result<項目, 帳の訳> {
        let 名 = 項目の名(id);
        let Some(字) = self.場.読む(&名)? else {
            return Ok(項目::無い);
        };
        let 箱 = 箱として読む(&名, &字)?;
        if 版を読む(&Value::Object(箱.clone())) != Some(項目の版) {
            return Ok(項目::知らない);
        }
        let 欄 = |k: &str| {
            箱.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        Ok(項目::ある(
            ログイン {
                id: id.to_owned(),
                title: 欄("title"),
                username: 欄("username"),
                url: 欄("url"),
                note: 欄("note"),
            },
            箱,
        ))
    }

    /// **並べる**（index の並び）。entry の無い id・知らない版は出さない。パスワードは持たない。
    ///
    /// # Errors
    /// 置き場が読めない・index が知らない版のとき。
    pub fn 並べる(&self) -> Result<Vec<ログイン>, 帳の訳> {
        let mut 並び = Vec::new();
        for id in self.目録を読む()? {
            if let 項目::ある(l, _) = self.項目を読む(&id)? {
                並び.push(l);
            }
        }
        Ok(並び)
    }

    /// その id の 1 件。
    ///
    /// # Errors
    /// 置き場が読めない・index に無い・知らない版のとき。
    pub fn 引く(&self, id: &str) -> Result<ログイン, 帳の訳> {
        if !self.目録を読む()?.iter().any(|x| x == id) {
            return Err(帳の訳::見当たらない);
        }
        match self.項目を読む(id)? {
            項目::ある(l, _) => Ok(l),
            項目::知らない => Err(帳の訳::知らない版(項目の名(id))),
            項目::無い => Err(帳の訳::見当たらない),
        }
    }

    /// **名前か id で引く**（エージェントが指すとき）。id が先、次に名前がちょうど同じもの（2 件あれば引かない）。
    ///
    /// # Errors
    /// 置き場が読めない・見当たらない・同じ名前が 2 件あるとき。
    pub fn 名か_idで引く(&self, 指す: &str) -> Result<ログイン, 帳の訳> {
        let 指す = 指す.trim();
        let 並び = self.並べる()?;
        if let Some(l) = 並び.iter().find(|l| l.id == 指す) {
            return Ok(l.clone());
        }
        let mut 当たる = 並び.into_iter().filter(|l| l.title == 指す);
        match (当たる.next(), 当たる.next()) {
            (Some(l), None) => Ok(l),
            _ => Err(帳の訳::見当たらない),
        }
    }

    /// **パスワード**（その 1 件）。
    ///
    /// # Errors
    /// 置き場が読めない・無いとき。
    pub fn パスワード(&self, id: &str) -> Result<String, 帳の訳> {
        self.引く(id)?;
        self.場
            .読む(&パスワードの名(id))?
            .ok_or(帳の訳::見当たらない)
    }

    /// **しまう**。パスワード → entry → index の順に書く。返りは新しい 1 件。
    ///
    /// # Errors
    /// 形が違う・index が知らない版・置けないとき。
    pub fn しまう(&self, 書く: &書くもの) -> Result<ログイン, 帳の訳> {
        検める(書く)?;
        // 知らない版の帳には、何も書かないうちに断る
        let 今 = self.目録を読む()?;
        let id = loop {
            let id = 新しい_id()?;
            if !今.contains(&id) && matches!(self.項目を読む(&id)?, 項目::無い) {
                break id;
            }
        };
        self.場.置く(&パスワードの名(&id), &書く.password)?;
        self.場
            .置く(&項目の名(&id), &項目の字(&Map::new(), &id, 書く)?)?;
        self.目録を直す(Some(&id), None)?;
        self.引く(&id)
    }

    /// **直す**。パスワードが空なら今のまま。パスワード → entry → index の順。知らない欄は残す。
    ///
    /// # Errors
    /// 無い・知らない版・形が違う・置けないとき。
    pub fn 直す(&self, id: &str, 書く: &書くもの) -> Result<ログイン, 帳の訳> {
        let 元 = match self.項目を読む(id)? {
            項目::ある(_, 元) => 元,
            項目::知らない => return Err(帳の訳::知らない版(項目の名(id))),
            項目::無い => return Err(帳の訳::見当たらない),
        };
        let mut 確かめる = 書く.clone();
        if 確かめる.password.is_empty() {
            確かめる.password = "x".into();
        }
        検める(&確かめる)?;
        // 知らない版の帳には、何も書かないうちに断る
        self.目録を読む()?;
        if !書く.password.is_empty() {
            self.場.置く(&パスワードの名(id), &書く.password)?;
        }
        self.場.置く(&項目の名(id), &項目の字(&元, id, 書く)?)?;
        self.目録を直す(Some(id), None)?;
        self.引く(id)
    }

    /// **消す**。パスワード → entry → index の順。知らない版の項目は消さない。
    ///
    /// # Errors
    /// 知らない版・置き場が使えないとき。
    pub fn 消す(&self, id: &str) -> Result<(), 帳の訳> {
        if let 項目::知らない = self.項目を読む(id)? {
            return Err(帳の訳::知らない版(項目の名(id)));
        }
        self.目録を読む()?;
        self.場.消す(&パスワードの名(id))?;
        self.場.消す(&項目の名(id))?;
        self.目録を直す(None, Some(id))
    }
}

/// 乱数の id（16 桁の 16 進）。
///
/// # Errors
/// 乱数が取れないとき。
pub fn 新しい_id() -> Result<String, 帳の訳> {
    let mut 字 = [0u8; 8];
    getrandom::fill(&mut 字).map_err(|_| 帳の訳::置き場("乱数が取れません".into()))?;
    Ok(字.iter().map(|b| format!("{b:02x}")).collect())
}

/// **手元の箱**（OS の置き場の代わり・試験用）。書いた順を覚え、決めた回で書くのを落とせる。
pub mod 試し {
    use super::{帳の訳, 置き場};
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    /// 手元の箱。
    #[derive(Default)]
    pub struct 箱 {
        /// 中身（名前 → 字）。
        pub 中: Mutex<BTreeMap<String, String>>,
        /// 書いた・消した順（`置く 名` / `消す 名`）。
        pub 順: Mutex<Vec<String>>,
        /// この回数だけ書いたら、次の書くを落とす（`None` なら落とさない）。
        pub 落とす: Mutex<Option<usize>>,
    }

    impl 箱 {
        /// 置いてある名前（並び順）。
        #[must_use]
        pub fn 名前たち(&self) -> Vec<String> {
            self.中
                .lock()
                .map(|m| m.keys().cloned().collect())
                .unwrap_or_default()
        }
        /// 直に置く（ほかのアプリが書いた形を作る）。
        pub fn 直に置く(&self, 名: &str, 字: &str) {
            if let Ok(mut m) = self.中.lock() {
                m.insert(名.to_owned(), 字.to_owned());
            }
        }
        /// 直に読む。
        #[must_use]
        pub fn 直に読む(&self, 名: &str) -> Option<String> {
            self.中.lock().ok()?.get(名).cloned()
        }
        fn 書いてよいか(&self) -> Result<(), 帳の訳> {
            let mut 残り = self
                .落とす
                .lock()
                .map_err(|_| 帳の訳::置き場("毒".into()))?;
            match *残り {
                Some(0) => Err(帳の訳::置き場("試しに落とした".into())),
                Some(n) => {
                    *残り = Some(n - 1);
                    Ok(())
                }
                None => Ok(()),
            }
        }
    }

    impl 置き場 for 箱 {
        fn 読む(&self, 名: &str) -> Result<Option<String>, 帳の訳> {
            Ok(self.直に読む(名))
        }
        fn 置く(&self, 名: &str, 字: &str) -> Result<(), 帳の訳> {
            self.書いてよいか()?;
            if let Ok(mut 順) = self.順.lock() {
                順.push(format!("置く {名}"));
            }
            self.直に置く(名, 字);
            Ok(())
        }
        fn 消す(&self, 名: &str) -> Result<(), 帳の訳> {
            self.書いてよいか()?;
            if let Ok(mut 順) = self.順.lock() {
                順.push(format!("消す {名}"));
            }
            if let Ok(mut m) = self.中.lock() {
                m.remove(名);
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::試し::箱;
    use super::*;

    fn 見本(名: &str) -> 書くもの {
        書くもの {
            title: 名.into(),
            username: "user@example.com".into(),
            password: "pa55-見本".into(),
            url: "https://example.com/login".into(),
            note: String::new(),
        }
    }

    #[test]
    fn しまうと_sshboard_と同じ形で置き_並べるとパスワード抜きで出る() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let l = b.しまう(&見本("見本ショップ")).expect("しまえる");
        assert_eq!(l.id.len(), 16);
        assert!(l.id.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(
            場.直に読む("index").as_deref(),
            Some(r#"{"version":2,"chunks":1}"#)
        );
        let 束: Value = serde_json::from_str(&場.直に読む("index.0").expect("束")).expect("JSON");
        assert_eq!(束["version"], 2);
        assert_eq!(束["ids"][0], l.id.as_str());
        let 項: Value =
            serde_json::from_str(&場.直に読む(&format!("entry.{}", l.id)).expect("項目"))
                .expect("JSON");
        assert_eq!(項["version"], 1);
        assert_eq!(項["id"], l.id.as_str());
        assert_eq!(項["title"], "見本ショップ");
        assert_eq!(項["username"], "user@example.com");
        assert_eq!(項["url"], "https://example.com/login");
        assert_eq!(項["note"], "");
        assert!(項.get("password").is_none(), "entry にパスワードを入れない");
        // 欄の並びも sshboard と同じ
        assert_eq!(
            場.直に読む(&format!("entry.{}", l.id)),
            Some(format!(
                r#"{{"version":1,"id":"{}","title":"見本ショップ","username":"user@example.com","url":"https://example.com/login","note":""}}"#,
                l.id
            ))
        );
        assert_eq!(
            場.直に読む(&format!("password.{}", l.id)).as_deref(),
            Some("pa55-見本")
        );
        assert_eq!(b.並べる().expect("並ぶ"), vec![l.clone()]);
        assert_eq!(b.パスワード(&l.id).expect("読める"), "pa55-見本");
    }

    #[test]
    fn 足すときは_パスワード_entry_index_の順に書く() {
        let 場 = 箱::default();
        let l = 帳::new(&場).しまう(&見本("A")).expect("しまえる");
        let 順 = 場.順.lock().expect("順").clone();
        assert_eq!(
            順,
            vec![
                format!("置く password.{}", l.id),
                format!("置く entry.{}", l.id),
                "置く index.0".to_owned(),
                "置く index".to_owned(),
            ]
        );
    }

    #[test]
    fn 消すときも_パスワード_entry_index_の順に書く() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let l = b.しまう(&見本("A")).expect("しまえる");
        場.順.lock().expect("順").clear();
        b.消す(&l.id).expect("消せる");
        let 順 = 場.順.lock().expect("順").clone();
        assert_eq!(
            順,
            vec![
                format!("消す password.{}", l.id),
                format!("消す entry.{}", l.id),
                "置く index".to_owned(),
                "消す index.0".to_owned(),
            ]
        );
        assert!(b.並べる().expect("並ぶ").is_empty());
    }

    #[test]
    fn 書く直前に_index_を読み直し_ほかのアプリが足した_id_を消さない() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let a = b.しまう(&見本("A")).expect("しまえる");
        // ほかのアプリが、同じ帳に 1 件足した
        場.直に置く("password.ffffffffffffffff", "x");
        場.直に置く(
            "entry.ffffffffffffffff",
            r#"{"version":1,"id":"ffffffffffffffff","title":"よそ","username":"","url":"","note":""}"#,
        );
        場.直に置く(
            "index.0",
            &format!(r#"{{"version":2,"ids":["{}","ffffffffffffffff"]}}"#, a.id),
        );
        let c = b.しまう(&見本("C")).expect("しまえる");
        let 名: Vec<String> = b
            .並べる()
            .expect("並ぶ")
            .into_iter()
            .map(|l| l.title)
            .collect();
        assert_eq!(名, vec!["A", "よそ", "C"]);
        b.消す(&c.id).expect("消せる");
        let 名: Vec<String> = b
            .並べる()
            .expect("並ぶ")
            .into_iter()
            .map(|l| l.title)
            .collect();
        assert_eq!(名, vec!["A", "よそ"], "自分の id だけを外す");
    }

    #[test]
    fn entry_の無い_id_は消している途中として_次に書くときに外す() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let a = b.しまう(&見本("A")).expect("しまえる");
        // A を消す途中（パスワードと entry を消したところ）で止まった
        場.直に置く(
            "index.0",
            &format!(r#"{{"version":2,"ids":["{}","0123456789abcdef"]}}"#, a.id),
        );
        assert_eq!(
            b.並べる().expect("並ぶ").len(),
            1,
            "entry の無い id は並べない"
        );
        b.しまう(&見本("B")).expect("しまえる");
        let 束: Value = serde_json::from_str(&場.直に読む("index.0").expect("束")).expect("JSON");
        let ids: Vec<&str> = 束["ids"]
            .as_array()
            .expect("並び")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(!ids.contains(&"0123456789abcdef"), "外れている");
        assert_eq!(ids.len(), 2);
    }

    #[test]
    fn index_に無い_entry_は足している途中として並べない() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        // entry を書いたあと、index を書く前に落ちる
        *場.落とす.lock().expect("落とす") = Some(2);
        assert!(b.しまう(&見本("途中")).is_err());
        assert!(場.名前たち().iter().any(|n| n.starts_with("entry.")));
        assert!(b.並べる().expect("並ぶ").is_empty());
    }

    #[test]
    fn 知らない版の_index_は読まず_何も書かない() {
        let 場 = 箱::default();
        場.直に置く("index", r#"{"version":3,"chunks":1}"#);
        let b = 帳::new(&場);
        assert!(matches!(b.並べる(), Err(帳の訳::知らない版(_))));
        assert!(matches!(b.しまう(&見本("A")), Err(帳の訳::知らない版(_))));
        assert!(場.順.lock().expect("順").is_empty(), "1 つも書いていない");
        assert_eq!(
            場.直に読む("index").as_deref(),
            Some(r#"{"version":3,"chunks":1}"#)
        );
    }

    #[test]
    fn 知らない版の_entry_は並べず_直さず_消さない() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let a = b.しまう(&見本("A")).expect("しまえる");
        let 新しい = format!(r#"{{"version":2,"id":"{}","title":"新"}}"#, a.id);
        場.直に置く(&format!("entry.{}", a.id), &新しい);
        assert!(b.並べる().expect("並ぶ").is_empty());
        assert!(matches!(
            b.直す(&a.id, &見本("B")),
            Err(帳の訳::知らない版(_))
        ));
        assert!(matches!(b.消す(&a.id), Err(帳の訳::知らない版(_))));
        assert_eq!(場.直に読む(&format!("entry.{}", a.id)), Some(新しい));
        // 次に書いても、index から外さない（無いのではなく、読めないだけ）
        b.しまう(&見本("C")).expect("しまえる");
        let 束 = 場.直に読む("index.0").expect("束");
        assert!(束.contains(&a.id));
    }

    #[test]
    fn 長すぎる項目は_書く前に断る() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let mut 長い = 見本("A");
        長い.password = "x".repeat(項目の上限 + 1);
        assert_eq!(b.しまう(&長い), Err(帳の訳::長すぎる("パスワード")));
        let mut 長い = 見本("A");
        // UTF-16 で数える（絵文字は 2 単位）
        長い.note = "😀".repeat(項目の上限 / 2);
        assert!(matches!(b.しまう(&長い), Err(帳の訳::長すぎる(_))));
        assert!(場.順.lock().expect("順").is_empty(), "1 つも書いていない");
    }

    #[test]
    fn 名前とパスワードは要り_1行の欄に改行は入れない() {
        let mut 書く = 見本(" ");
        assert_eq!(検める(&書く), Err(帳の訳::空("名前")));
        書く = 見本("A");
        書く.password.clear();
        assert_eq!(検める(&書く), Err(帳の訳::空("パスワード")));
        書く = 見本("A\nB");
        assert_eq!(検める(&書く), Err(帳の訳::字("名前")));
        書く = 見本("A");
        書く.note = "1 行目\n2 行目".into();
        assert_eq!(検める(&書く), Ok(()), "覚え書きは複数行でよい");
    }

    #[test]
    fn 三十三件目で_束が_2_つになり_減れば余った束を消す() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let mut ids = Vec::new();
        for n in 0..=一束の数 {
            ids.push(b.しまう(&見本(&format!("見本{n}"))).expect("しまえる").id);
        }
        assert_eq!(
            場.直に読む("index").as_deref(),
            Some(r#"{"version":2,"chunks":2}"#)
        );
        assert_eq!(b.並べる().expect("並ぶ").len(), 一束の数 + 1);
        b.消す(&ids[0]).expect("消せる");
        assert_eq!(
            場.直に読む("index").as_deref(),
            Some(r#"{"version":2,"chunks":1}"#)
        );
        assert!(場.直に読む("index.1").is_none());
    }

    #[test]
    fn 直すと_知らない欄を残し_パスワードが空ならそのまま() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let a = b.しまう(&見本("A")).expect("しまえる");
        let 名 = format!("entry.{}", a.id);
        let mut 項: Value = serde_json::from_str(&場.直に読む(&名).expect("項目")).expect("JSON");
        項["favorite"] = Value::Bool(true);
        場.直に置く(&名, &項.to_string());
        let mut 直し = 見本("A2");
        直し.password.clear();
        let l = b.直す(&a.id, &直し).expect("直せる");
        assert_eq!(l.title, "A2");
        assert_eq!(b.パスワード(&a.id).expect("読める"), "pa55-見本");
        let 項: Value = serde_json::from_str(&場.直に読む(&名).expect("項目")).expect("JSON");
        assert_eq!(項["favorite"], true);
    }

    #[test]
    fn ほかの項目には触らない() {
        let 場 = 箱::default();
        for 名 in ["unlock-settings", "master-password-hash", "totp-seed"] {
            場.直に置く(名, "そのまま");
        }
        let b = 帳::new(&場);
        let a = b.しまう(&見本("A")).expect("しまえる");
        b.消す(&a.id).expect("消せる");
        for 名 in ["unlock-settings", "master-password-hash", "totp-seed"] {
            assert_eq!(場.直に読む(名).as_deref(), Some("そのまま"));
        }
    }

    #[test]
    fn 名前か_id_で引き_同じ名前が_2_件なら引かない() {
        let 場 = 箱::default();
        let b = 帳::new(&場);
        let a = b.しまう(&見本("A")).expect("しまえる");
        b.しまう(&見本("B")).expect("しまえる");
        b.しまう(&見本("B")).expect("しまえる");
        assert_eq!(b.名か_idで引く("A").expect("引ける").id, a.id);
        assert_eq!(b.名か_idで引く(&a.id).expect("引ける").title, "A");
        assert_eq!(b.名か_idで引く("B"), Err(帳の訳::見当たらない));
        assert_eq!(b.名か_idで引く("無い"), Err(帳の訳::見当たらない));
    }

    #[test]
    fn 書くものの記録にパスワードは出ない() {
        assert!(!format!("{:?}", 見本("A")).contains("pa55"));
    }
}
