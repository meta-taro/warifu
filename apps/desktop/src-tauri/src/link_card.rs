//! **リンクの札**（0.1.75）。発言に書いた URL の先の、題・説明・サイト名・小さな絵を、行の下に出す。
//!
//! - **URL の先を読むのは、書いた人の機械だけ。**送った機械が先を読んで札を作り、
//!   発言とは別の知らせ（`Notice::リンクの札`）でルームへ配る。受けた機械は URL の先へ行かない ——
//!   行けば、ルームの全員の住所が先のサイトに知られ、社内の網の中を読ませる道にもなる
//! - **網の中（自分の機械・社内・家の網）は読まない。**名前を引いた先が外の住所でなければつながない
//!   （転送の先も同じ）。席が書いた URL で、社内のページの題がルームへ出ないように
//! - 発言は待たせない。発言を配り終えてから、別の仕事で読みに行く
//! - 主催は、届いた札をほかの面々へ配る（`sent_at` と同じ）
//! - 古い版の機械は知らない知らせとして読み飛ばし、URL の文字だけが出る

use std::collections::VecDeque;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine as _;
use serde::Serialize;
use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_meeting::{
    LINK_CARD_DESC_MAX, LINK_CARD_IMAGE_MAX, LINK_CARD_SITE_MAX, LINK_CARD_TITLE_MAX,
    LINK_CARD_URL_MAX, MeetingId, Notice,
};

use crate::Bridge;
use crate::reply::印;

/// 画面へ札を渡す出来事。
pub(crate) const EVENT_LINK_CARD: &str = "warifu://linkcard";

/// 覚えておく札の数。**溜め込む所にしない。**
const 覚える数: usize = 256;
/// 読む HTML の上限（バイト）。題と説明は頭の方にある。
const HTML_MAX: usize = 1024 * 1024;
/// 読む絵の上限（バイト）。縮める前の大きさ。
const 絵_MAX: usize = 5 * 1024 * 1024;
/// 縮めた絵の長い辺（px）。
const 絵の辺: u32 = 480;
/// 1 回の読みに掛けてよい長さ。
const 待てる: Duration = Duration::from_secs(8);
/// 転送をたどる回数。
const 転送の上限: usize = 3;

/// 読んだ札（絵は縮める前の URL）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct 読んだ札 {
    pub(crate) 題: String,
    pub(crate) 説明: String,
    pub(crate) サイト: String,
    pub(crate) 絵の先: Option<String>,
}

/// 画面へ渡す形。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct 画面の札 {
    room: String,
    mark: String,
    url: String,
    title: String,
    desc: String,
    site: String,
    /// `data:` の URL。無ければ `None`。
    image: Option<String>,
}

static 控え: Mutex<VecDeque<(MeetingId, 印, 画面の札)>> = Mutex::new(VecDeque::new());

// ───────────── 純粋な部分（試験で見る） ─────────────

/// URL に使える字（画面の `markdown.ts` と同じ組）。
fn url_の字か(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'*+,;=%".contains(c)
}

/// **本文の最初の URL**（`http` / `https`）。コードの囲み（```）と `…` の中は見ない。
/// 末の句読点（`.` `,` など）は URL に含めない。
#[must_use]
pub(crate) fn 最初の_url(本文: &str) -> Option<String> {
    let mut 囲み = false;
    for 行 in 本文.lines() {
        if 行.trim_start().starts_with("```") {
            囲み = !囲み;
            continue;
        }
        if 囲み {
            continue;
        }
        // `…` の中を外す（奇数番目の切れ端だけ見る）
        for (n, 切れ) in 行.split('`').enumerate() {
            if n % 2 == 1 {
                continue;
            }
            if let Some(url) = 切れから_url(切れ) {
                return Some(url);
            }
        }
    }
    None
}

fn 切れから_url(字: &str) -> Option<String> {
    let mut 先 = 0;
    while let Some(i) = 字[先..].find("http") {
        let 頭 = 先 + i;
        let 残り = &字[頭..];
        let 中 = ["https://", "http://"]
            .into_iter()
            .find(|p| 残り.starts_with(p))
            .map(str::len);
        if let Some(中) = 中 {
            let 長さ = 残り[中..]
                .char_indices()
                .find(|(_, c)| !url_の字か(*c))
                .map_or(残り.len() - 中, |(j, _)| j);
            let url = 残り[..中 + 長さ].trim_end_matches(['.', ',', ';', ':', '!', '?', '\'']);
            if url.len() > 中 && url.len() <= LINK_CARD_URL_MAX {
                return Some(url.to_owned());
            }
        }
        先 = 頭 + 4;
    }
    None
}

/// **外の住所か。**自分の機械・社内や家の網・決まった用途の住所は外ではない。
#[must_use]
pub(crate) fn 公の住所か(住所: IpAddr) -> bool {
    match 住所 {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.is_multicast()
                || a == 0
                || (a == 100 && (64..128).contains(&b)) // 共有の住所（CGNAT）
                || (a == 192 && b == 0 && c == 0)
                || (a == 198 && (b == 18 || b == 19)) // 試験の網
                || a >= 240)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return 公の住所か(IpAddr::V4(v4));
            }
            let 頭 = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (頭[0] & 0xfe00) == 0xfc00 // 網の中だけの住所
                || (頭[0] & 0xffc0) == 0xfe80 // 同じ線の上だけの住所
                || (頭[0] == 0x2001 && 頭[1] == 0x0db8) // 文書用
                || (頭[0] == 0x0064 && 頭[1] == 0xff9b) // NAT64（中の v4 へ抜けうる）
                || (頭[0] == 0x0100 && 頭[1] == 0 && 頭[2] == 0 && 頭[3] == 0)
                || 頭[..6] == [0; 6]) // v4 互換の古い形
        }
    }
}

/// URL の先の住所が、名前を引かずに書いてあるなら、それが外か。名前なら `true`（引いてから見る）。
fn url_の住所が公か(url: &reqwest::Url) -> bool {
    let Some(名) = url.host_str() else {
        return false;
    };
    match 名
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
    {
        Ok(住所) => 公の住所か(住所),
        Err(_) => true,
    }
}

/// **HTML から札を読む。**OGP → Twitter カード → `<title>` の順。題が無ければ `None`。
#[must_use]
pub(crate) fn 札を読む(html: &str, 元: &reqwest::Url) -> Option<読んだ札> {
    let mut 欄: Vec<(String, String)> = Vec::new();
    for 札 in タグたち(html, "meta") {
        let 名 = 属性(札, "property").or_else(|| 属性(札, "name"));
        let (Some(名), Some(中身)) = (名, 属性(札, "content")) else {
            continue;
        };
        欄.push((名.to_ascii_lowercase(), 字を戻す(&中身)));
    }
    let 引く = |名たち: &[&str]| {
        名たち.iter().find_map(|名| {
            欄.iter()
                .find(|(n, v)| n == 名 && !v.trim().is_empty())
                .map(|(_, v)| v.clone())
        })
    };
    let 題 = 引く(&["og:title", "twitter:title"]).or_else(|| 題の札(html))?;
    let 説明 = 引く(&["og:description", "twitter:description", "description"]).unwrap_or_default();
    let サイト = 引く(&["og:site_name"])
        .or_else(|| 元.host_str().map(str::to_owned))
        .unwrap_or_default();
    let 絵の先 = 引く(&[
        "og:image:secure_url",
        "og:image",
        "og:image:url",
        "twitter:image",
        "twitter:image:src",
    ])
    .and_then(|先| 元.join(先.trim()).ok())
    .filter(|u| matches!(u.scheme(), "http" | "https"))
    .map(String::from);
    Some(読んだ札 {
        題: 詰める(&題, LINK_CARD_TITLE_MAX, false),
        説明: 詰める(&説明, LINK_CARD_DESC_MAX, true),
        サイト: 詰める(&サイト, LINK_CARD_SITE_MAX, false),
        絵の先,
    })
    .filter(|札| !札.題.is_empty())
}

/// `<名 …>` の中身（`<` と `>` を除く）を並べる。大文字小文字は見ない。
fn タグたち<'a>(html: &'a str, 名: &str) -> Vec<&'a str> {
    let 小 = html.to_ascii_lowercase();
    let 頭 = format!("<{名}");
    let mut 出す = Vec::new();
    let mut 先 = 0;
    while let Some(i) = 小[先..].find(&頭) {
        let 始め = 先 + i + 頭.len();
        let 次の字 = 小[始め..].chars().next();
        if !matches!(次の字, Some(c) if c.is_ascii_whitespace() || c == '/' || c == '>') {
            先 = 始め;
            continue;
        }
        let Some(j) = 小[始め..].find('>') else {
            break;
        };
        出す.push(&html[始め..始め + j]);
        先 = 始め + j;
    }
    出す
}

/// 属性の値（`"…"`・`'…'`・囲み無し）。大文字小文字は見ない。
fn 属性(札: &str, 名: &str) -> Option<String> {
    let 小 = 札.to_ascii_lowercase();
    let mut 先 = 0;
    while let Some(i) = 小[先..].find(名) {
        let 頭 = 先 + i;
        先 = 頭 + 名.len();
        let 前が区切り = 頭 == 0 || 小[..頭].ends_with(|c: char| c.is_ascii_whitespace());
        let 後 = 小[先..].trim_start();
        if !前が区切り || !後.starts_with('=') {
            continue;
        }
        let 値の頭 = 札.len() - 後.len() + 1;
        let 値 = 札[値の頭..].trim_start();
        return Some(match 値.chars().next() {
            Some(q @ ('"' | '\'')) => 値[1..].split(q).next().unwrap_or_default().to_owned(),
            _ => 値
                .split(|c: char| c.is_ascii_whitespace() || c == '/')
                .next()
                .unwrap_or_default()
                .to_owned(),
        });
    }
    None
}

fn 題の札(html: &str) -> Option<String> {
    let 小 = html.to_ascii_lowercase();
    let 頭 = 小.find("<title")?;
    let 始め = 頭 + 小[頭..].find('>')? + 1;
    let 終わり = 始め + 小[始め..].find("</title")?;
    Some(字を戻す(&html[始め..終わり])).filter(|t| !t.trim().is_empty())
}

/// HTML の字の参照（`&amp;` `&#39;` `&#x27;` など）を戻す。知らない参照はそのまま。
fn 字を戻す(字: &str) -> String {
    let mut 出す = String::with_capacity(字.len());
    let mut 残り = 字;
    while let Some(i) = 残り.find('&') {
        出す.push_str(&残り[..i]);
        残り = &残り[i..];
        let Some(j) = 残り[..残り.len().min(12)].find(';') else {
            出す.push('&');
            残り = &残り[1..];
            continue;
        };
        let 名 = &残り[1..j];
        let 戻した = match 名 {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ if 名.starts_with("#x") || 名.starts_with("#X") => {
                u32::from_str_radix(&名[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if 名.starts_with('#') => 名[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match 戻した {
            Some(c) => {
                出す.push(c);
                残り = &残り[j + 1..];
            }
            None => {
                出す.push('&');
                残り = &残り[1..];
            }
        }
    }
    出す.push_str(残り);
    出す
}

/// 空白をまとめ、制御文字を落とし、`上限` バイトに収める（字の途中では切らない）。
fn 詰める(字: &str, 上限: usize, 改行を残す: bool) -> String {
    let 一行に = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let 整えた = if 改行を残す {
        字.lines()
            .map(一行に)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        一行に(字)
    };
    let 整えた: String = 整えた
        .chars()
        .filter(|c| !c.is_control() || (改行を残す && *c == '\n'))
        .collect();
    if 整えた.len() <= 上限 {
        return 整えた;
    }
    let mut 切る = 上限.saturating_sub('…'.len_utf8());
    while !整えた.is_char_boundary(切る) {
        切る -= 1;
    }
    format!("{}…", &整えた[..切る])
}

/// 絵の形（頭のバイト）から `data:` の型を引く。
fn 絵の型(絵: &[u8]) -> Option<&'static str> {
    if 絵.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if 絵.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if 絵.starts_with(b"GIF8") {
        Some("image/gif")
    } else if 絵.starts_with(b"RIFF") {
        Some("image/webp")
    } else {
        None
    }
}

/// **絵を縮める。**長い辺を [`絵の辺`] に収め、JPEG にして [`LINK_CARD_IMAGE_MAX`] に収める。
/// 読めない絵・大きすぎる絵は `None`（札は絵なしで出す）。
pub(crate) fn 絵を縮める(元: &[u8]) -> Option<Vec<u8>> {
    let mut 読み = image::ImageReader::new(std::io::Cursor::new(元))
        .with_guessed_format()
        .ok()?;
    let mut 限り = image::Limits::default();
    限り.max_image_width = Some(8000);
    限り.max_image_height = Some(8000);
    限り.max_alloc = Some(128 * 1024 * 1024);
    読み.limits(限り);
    let 絵 = 読み.decode().ok()?;
    for 辺 in [絵の辺, 絵の辺 * 2 / 3, 絵の辺 / 2] {
        let 小さい = 絵.thumbnail(辺, 辺).into_rgb8();
        for 質 in [80u8, 65, 50, 35] {
            let mut 出す = Vec::new();
            let mut 書き = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut 出す, 質);
            if 書き.encode_image(&小さい).is_err() {
                return None;
            }
            if 出す.len() <= LINK_CARD_IMAGE_MAX {
                return Some(出す);
            }
        }
    }
    None
}

// ───────────── 網へ読みに行く ─────────────

/// **外の住所だけを返す名前引き。**網の中の住所しか無い名前は引けなかったことにする。
struct 外だけ;

impl reqwest::dns::Resolve for 外だけ {
    fn resolve(&self, 名: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let 住所たち: Vec<SocketAddr> = tokio::net::lookup_host((名.as_str(), 0))
                .await?
                .filter(|a| 公の住所か(a.ip()))
                .collect();
            if 住所たち.is_empty() {
                return Err("外の住所がありません".into());
            }
            let 返す: reqwest::dns::Addrs = Box::new(住所たち.into_iter());
            Ok(返す)
        })
    }
}

fn 読み手() -> Result<reqwest::Client, String> {
    // 更新の確かめ（updater）と同じく、TLS の暗号は ring を使う（まだ決まっていなければ決める）
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    reqwest::Client::builder()
        .dns_resolver(Arc::new(外だけ))
        .redirect(reqwest::redirect::Policy::custom(|行き| {
            if 行き.previous().len() >= 転送の上限 {
                行き.error("転送が多すぎます")
            } else if !matches!(行き.url().scheme(), "http" | "https")
                || !url_の住所が公か(行き.url())
            {
                行き.error("網の中へは転送しません")
            } else {
                行き.follow()
            }
        }))
        .timeout(待てる)
        .connect_timeout(Duration::from_secs(5))
        .no_proxy()
        .user_agent("Mozilla/5.0 (compatible; warifu-link-preview)")
        .build()
        .map_err(|e| format!("読み手を作れません: {e}"))
}

/// 上限まで読む。超えたら上限で打ち切る（頭だけで足りる）。
async fn 上限まで読む(
    mut 返り: reqwest::Response, 上限: usize
) -> Result<Vec<u8>, String> {
    let mut 中身 = Vec::new();
    while let Some(塊) = 返り.chunk().await.map_err(|e| format!("読めません: {e}"))? {
        let 入る = (上限 - 中身.len()).min(塊.len());
        中身.extend_from_slice(&塊[..入る]);
        if 中身.len() >= 上限 {
            break;
        }
    }
    Ok(中身)
}

fn 型が合うか(返り: &reqwest::Response, 頭: &[&str]) -> bool {
    返り
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            let v = v.to_ascii_lowercase();
            頭.iter().any(|h| v.starts_with(h))
        })
}

/// **URL の先を読み、札を作る。**読めない・題が無い・網の中なら `Err`（札は出さない）。
async fn 読みに行く(url: &str) -> Result<(String, 読んだ札, Vec<u8>), String> {
    let 先 = reqwest::Url::parse(url).map_err(|e| format!("URL が読めません: {e}"))?;
    if !matches!(先.scheme(), "http" | "https") || !url_の住所が公か(&先) {
        return Err("網の中の URL は読みません".to_owned());
    }
    let 手 = 読み手()?;
    let 返り = 手
        .get(先)
        .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml")
        .header(reqwest::header::ACCEPT_LANGUAGE, "ja,en;q=0.8")
        .send()
        .await
        .map_err(|e| format!("つながりません: {e}"))?;
    if !返り.status().is_success() {
        return Err(format!("返りが {}", 返り.status()));
    }
    if !型が合うか(&返り, &["text/html", "application/xhtml+xml"]) {
        return Err("HTML ではありません".to_owned());
    }
    let 着いた = 返り.url().clone();
    let html = 上限まで読む(返り, HTML_MAX).await?;
    let html = String::from_utf8_lossy(&html);
    let 札 = 札を読む(&html, &着いた).ok_or("題がありません")?;
    let 絵 = match &札.絵の先 {
        Some(絵の先) => 絵を取る(&手, 絵の先).await.unwrap_or_default(),
        None => Vec::new(),
    };
    Ok((url.to_owned(), 札, 絵))
}

async fn 絵を取る(手: &reqwest::Client, 先: &str) -> Option<Vec<u8>> {
    let 先 = reqwest::Url::parse(先).ok().filter(url_の住所が公か)?;
    let 返り = 手.get(先).send().await.ok()?;
    if !返り.status().is_success() || !型が合うか(&返り, &["image/"]) {
        return None;
    }
    let 中身 = 上限まで読む(返り, 絵_MAX).await.ok()?;
    if 中身.len() >= 絵_MAX {
        return None;
    }
    tokio::task::spawn_blocking(move || 絵を縮める(&中身))
        .await
        .ok()
        .flatten()
}

// ───────────── 配る・受ける ─────────────

fn 画面の形(部屋: MeetingId, 行: &印, 知らせ: &Notice) -> Option<画面の札> {
    let Notice::リンクの札 {
        url,
        題,
        説明,
        サイト,
        画像,
        ..
    } = 知らせ
    else {
        return None;
    };
    let image = 絵の型(画像).map(|型| {
        format!(
            "data:{型};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(画像)
        )
    });
    Some(画面の札 {
        room: 部屋.to_string(),
        mark: crate::ack::印を字に(行),
        url: url.clone(),
        title: 題.clone(),
        desc: 説明.clone(),
        site: サイト.clone(),
        image,
    })
}

/// 控える。**同じ行の同じ札は 1 つだけ**（直接と主催ごしの 2 本で届く）。初めてなら `true`。
fn 控える(部屋: MeetingId, 行: 印, 札: 画面の札) -> bool {
    let mut 棚 = 控え
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if 棚
        .iter()
        .any(|(m, l, f)| *m == 部屋 && *l == 行 && f.url == 札.url)
    {
        return false;
    }
    棚.push_back((部屋, 行, 札));
    while 棚.len() > 覚える数 {
        棚.pop_front();
    }
    true
}

/// **発言を配り終えたあとに呼ぶ。**本文に URL があれば、別の仕事で読みに行き、札を配って画面へ出す。
/// 発言は待たせない。読めなければ何もしない（記録に 1 行）。
pub(crate) fn 作って配る(app: &AppHandle, 文: &Notice) {
    let Notice::Text {
        meeting,
        from,
        body,
        ..
    } = 文
    else {
        return;
    };
    let (Some(url), Some(行)) = (最初の_url(body), 文.文字の印()) else {
        return;
    };
    let (app, 部屋, 自分) = (app.clone(), *meeting, *from);
    tauri::async_runtime::spawn(async move {
        let (url, 札, 絵) = match 読みに行く(&url).await {
            Ok(読んだ) => 読んだ,
            Err(訳) => {
                記録!("リンクの札: 作りませんでした（{訳}）");
                return;
            }
        };
        let 知らせ = Notice::リンクの札 {
            meeting: 部屋,
            from: 自分,
            行,
            url,
            題: 札.題,
            説明: 札.説明,
            サイト: 札.サイト,
            画像: 絵,
        };
        if 知らせ.to_intent().is_err() {
            記録!("リンクの札: 運べる形になりませんでした");
            return;
        }
        let Some(画面へ) = 画面の形(部屋, &行, &知らせ) else {
            return;
        };
        if !控える(部屋, 行, 画面へ.clone()) {
            return;
        }
        記録!(
            "リンクの札: 作りました（絵 {}）",
            if 画面へ.image.is_some() {
                "あり"
            } else {
                "なし"
            }
        );
        let _ = app.emit(EVENT_LINK_CARD, 画面へ);
        let bridge = app.state::<Bridge>();
        let 送り先 =
            crate::そのルームの相手(&bridge.conferences, &bridge.outbound, 部屋, 自分).await;
        crate::desk::添え物を配る(&送り先, &知らせ).await;
    });
}

/// **相手から札が届いた。**控えて画面へ出し、主催ならほかの面々へ配る。
///
/// 差出人の確かめ（主催ごしの分だけ通す）は、呼ぶ側が会話の発言と同じ規則で済ませてある。
pub(crate) async fn 届いた(
    app: &AppHandle, 線の相手: PublicKey, 知らせ: &Notice, 主催だ: bool
) {
    let Notice::リンクの札 {
        meeting, from, 行, ..
    } = 知らせ
    else {
        return;
    };
    let Some(画面へ) = 画面の形(*meeting, 行, 知らせ) else {
        return;
    };
    if !控える(*meeting, *行, 画面へ.clone()) {
        return;
    }
    let _ = app.emit(EVENT_LINK_CARD, 画面へ);
    if !主催だ {
        return;
    }
    // **主催は、ほかの面々へそのまま配る**（差出人は書き換えない）
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    let 面々 =
        crate::そのルームの面々(&bridge.conferences, &bridge.outbound, *meeting, 自分).await;
    for (鍵, 線) in 面々 {
        if 鍵 == 線の相手 || 鍵 == *from {
            continue;
        }
        if let Some(tx) = 線 {
            crate::desk::線へ渡す(&tx, 知らせ.clone()).await;
        }
    }
}

/// **画面が開いたときに、控えた札を渡す**（画面を開き直しても、行に札が戻るように）。
#[tauri::command]
pub(crate) fn link_cards() -> Vec<画面の札> {
    控え
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .map(|(_, _, f)| f.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 元() -> reqwest::Url {
        reqwest::Url::parse("https://example.com/a/b").unwrap()
    }

    #[test]
    fn 本文の最初の_url_を拾い_コードの中と末の句読点は外す() {
        assert_eq!(
            最初の_url("見てください https://example.com/x?a=1。ほか"),
            Some("https://example.com/x?a=1".to_owned())
        );
        assert_eq!(
            最初の_url("先は https://example.com/x. です"),
            Some("https://example.com/x".to_owned())
        );
        assert_eq!(
            最初の_url("`https://a.example/` と https://b.example/"),
            Some("https://b.example/".to_owned())
        );
        assert_eq!(
            最初の_url("```\nhttps://a.example/\n```\n[リンク](http://c.example/p)"),
            Some("http://c.example/p".to_owned())
        );
        assert_eq!(最初の_url("http だけ・https:// だけ"), None);
        assert_eq!(最初の_url("ftp://a.example/"), None);
    }

    #[test]
    fn 外の住所だけを通す() {
        for 中 in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "203.0.113.5",
            "255.255.255.255",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:192.168.1.1",
            "2001:db8::1",
            "64:ff9b::a00:1",
        ] {
            assert!(!公の住所か(中.parse().unwrap()), "{中}");
        }
        // 試験の網（198.18/15）は数で組む（字で書くと、外向きの住所の見張りに掛かる）
        assert!(!公の住所か(IpAddr::from([198, 18, 0, 1])));
        for 外 in [IpAddr::from([8, 8, 8, 8]), IpAddr::from([1, 1, 1, 1])] {
            assert!(公の住所か(外), "{外}");
        }
        assert!(!url_の住所が公か(
            &reqwest::Url::parse("http://192.168.0.1/").unwrap()
        ));
        assert!(!url_の住所が公か(
            &reqwest::Url::parse("http://[::1]:8080/").unwrap()
        ));
        assert!(url_の住所が公か(
            &reqwest::Url::parse("https://example.com/").unwrap()
        ));
    }

    #[test]
    fn ogp_を読み_無ければ_twitter_と_title_に倒す() {
        let html = r#"<html><head>
            <meta content="説明 &amp; その先" property="og:description">
            <META PROPERTY='og:title' CONTENT='見本の題 &#x27;一&#39;'>
            <meta name="twitter:image" content="/img/c.png" />
            <meta property="og:site_name" content="見本">
            <title>使わない題</title></head></html>"#;
        let 札 = 札を読む(html, &元()).unwrap();
        assert_eq!(札.題, "見本の題 '一'");
        assert_eq!(札.説明, "説明 & その先");
        assert_eq!(札.サイト, "見本");
        assert_eq!(札.絵の先.as_deref(), Some("https://example.com/img/c.png"));

        let 札 = 札を読む("<title>\n  ただの題 </title>", &元()).unwrap();
        assert_eq!(札.題, "ただの題");
        assert_eq!(札.サイト, "example.com", "サイト名が無ければ名前");
        assert_eq!(札.絵の先, None);

        assert_eq!(札を読む("<p>題なし</p>", &元()), None);
        // metadata のような似た名のタグは見ない
        assert_eq!(
            札を読む(r#"<metadata property="og:title" content="x">"#, &元()),
            None
        );
    }

    #[test]
    fn 長い題は字の途中で切らずに縮める() {
        let 題 = "あ".repeat(200);
        let 詰めた = 詰める(&題, LINK_CARD_TITLE_MAX, false);
        assert!(詰めた.len() <= LINK_CARD_TITLE_MAX);
        assert!(詰めた.ends_with('…'));
        assert_eq!(詰める("a\u{7}b\n\n c", 100, true), "ab\nc");
    }

    #[test]
    fn 大きな絵は_64_kib_の_jpeg_に縮める() {
        let mut 絵 = image::RgbImage::new(1600, 900);
        for (x, y, p) in 絵.enumerate_pixels_mut() {
            *p = image::Rgb([
                (x * 7 % 256) as u8,
                (y * 13 % 256) as u8,
                ((x ^ y) % 256) as u8,
            ]);
        }
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(絵)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let 縮めた = 絵を縮める(&png).unwrap();
        assert!(縮めた.len() <= LINK_CARD_IMAGE_MAX);
        assert_eq!(絵の型(&縮めた), Some("image/jpeg"));
        assert_eq!(絵を縮める(b"not an image"), None);
    }

    #[test]
    fn 同じ行の同じ札は_1_度だけ控える() {
        let 部屋 = MeetingId::generate();
        let 札 = 画面の札 {
            room: 部屋.to_string(),
            mark: "00".repeat(32),
            url: "https://example.com/".to_owned(),
            title: "題".to_owned(),
            desc: String::new(),
            site: String::new(),
            image: None,
        };
        assert!(控える(部屋, [9; 32], 札.clone()));
        assert!(!控える(部屋, [9; 32], 札.clone()), "主催ごしの 2 本目");
        assert!(控える(MeetingId::generate(), [9; 32], 札));
    }
}
