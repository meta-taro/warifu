//! **SMTP で 1 通送る**（D132・11-12）。エージェントが書いた返信を、人が画面で押してから送る道。
//!
//! - 繋ぐのは受信箱と同じ TLS（[`crate::connect`]）。Gmail は `smtp.gmail.com:465`（はじめから TLS）
//! - 資格は受信箱と同じアプリパスワード（`AUTH PLAIN`）。**新しい秘密を増やさない**
//! - **見出しに改行を入れさせない**（宛先・件名に改行があると、見出しを差し込まれる）
//! - 件名と本文は UTF-8。件名は MIME の encoded-word、本文は base64 で運ぶ（7bit の経路でも崩れない）
//! - 返信なら `In-Reply-To` と `References` を付け、相手のメーラーで同じスレッドに並ぶようにする

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use tokio::io::{AsyncBufReadExt as _, AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader};

use crate::Error;

/// 送る 1 通。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 送る通 {
    /// 差出人（口のアドレス）。
    pub 差出人: String,
    /// 宛先（1 つ以上）。
    pub 宛先: Vec<String>,
    /// 件名。
    pub 件名: String,
    /// 本文（文字だけ）。
    pub 本文: String,
    /// 返信なら、元の通の `Message-ID`（`<…>` 込み）。
    pub 返信先: Option<String>,
    /// 返信なら、元の通の `References`（無ければ `返信先` だけ）。
    pub 参照: Option<String>,
    /// **添付**（0.1.71）。空なら今までどおり本文だけの通を組む。
    pub 添付: Vec<添付>,
}

/// 添える 1 つ（0.1.71）。中身の種類は [`中身の種類`] で決めたもの。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 添付 {
    /// 相手に見せるファイル名（パスは含まない）。
    pub 名前: String,
    /// `image/png` など。
    pub 種類: &'static str,
    /// 中身。
    pub 中身: Vec<u8>,
}

/// 1 通に添えられる数（0.1.71）。
pub const 添付の数の上限: usize = 5;
/// 1 通に添えられる大きさの合計（0.1.71・10 MB）。Gmail の上限（25 MB）より十分小さく、base64 で 4/3 に膨らんでも収まる。
pub const 添付の大きさの上限: usize = 10 * 1024 * 1024;

/// **中身の頭から種類を決める**（0.1.71）。拡張子は見ない（名前を変えた実行ファイルを付けさせない）。
/// 付けてよいのは PNG・JPEG・PDF だけ。
#[must_use]
pub fn 中身の種類(中身: &[u8]) -> Option<&'static str> {
    if 中身.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if 中身.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if 中身.starts_with(b"%PDF-") {
        Some("application/pdf")
    } else {
        None
    }
}

/// 包んだ語の長さの上限（0.1.74）。見出しの 1 行は 998 字まで（RFC 5322）なので、行の頭と引用符の分を残す。
const 語の長さの上限: usize = 900;

/// ファイル名を、引用符の中の encoded-word にする（0.1.71）。古い Outlook は RFC 2231 の形を読まないので、
/// Gmail が自分で送るときと同じ形も並べる。**1 語のまま切らない** —— 引用符の中で切った語のあいだの空白を、
/// 名前の一部として残す読み手がある（試験で、名前の途中に空白が入った）。
/// 1 語が長すぎるときは、拡張子を残して名前の頭だけにする（0.1.74）。全文は `filename*` の続きの形で渡る。
fn 名前を言葉で包む(名前: &str) -> String {
    if 名前.is_ascii() && !名前.contains(['"', '\\']) && 名前.len() <= 語の長さの上限 {
        return format!("\"{名前}\"");
    }
    let 包む = |s: &str| format!("\"=?UTF-8?B?{}?=\"", B64.encode(s.as_bytes()));
    let 全部 = 包む(名前);
    if 全部.len() <= 語の長さの上限 {
        return 全部;
    }
    let (頭, 尾) = match 名前.rfind('.') {
        Some(i) if 名前.len() - i <= 10 => 名前.split_at(i),
        _ => (名前, ""),
    };
    // base64 は 3 バイトで 4 字。引用符と =?UTF-8?B? ?= の 14 字を引いた残りに収める
    let 入るバイト = (語の長さの上限 - 14) / 4 * 3 - 尾.len() - "…".len();
    let mut 切る所 = 入るバイト.min(頭.len());
    while !頭.is_char_boundary(切る所) {
        切る所 -= 1;
    }
    包む(&format!("{}…{尾}", &頭[..切る所]))
}

/// ファイル名を RFC 2231 の形にする（UTF-8 を % で包む）。1 行に収まらなければ続きの形（`*0*`・`*1*`…）に分け、
/// 1 行に 1 つずつ置く（0.1.74）。返すのは `欄の名` を頭に付けた見出しの中身（行の頭のタブ込み）。
fn 名前を包む(欄の名: &str, 名前: &str) -> String {
    let mut 切れ: Vec<String> = vec![String::new()];
    for ch in 名前.chars() {
        let mut 字 = String::new();
        let mut buf = [0u8; 4];
        for b in ch.encode_utf8(&mut buf).bytes() {
            if b.is_ascii_alphanumeric() || b"-._".contains(&b) {
                字.push(char::from(b));
            } else {
                字.push_str(&format!("%{b:02X}"));
            }
        }
        // 1 字（% の 3 字ずつ）を途中で割らない。1 切れは 1 行に収まる長さまで
        if 切れ
            .last()
            .is_some_and(|c| c.len() + 字.len() > 語の長さの上限)
        {
            切れ.push(String::new());
        }
        if let Some(c) = 切れ.last_mut() {
            c.push_str(&字);
        }
    }
    if 切れ.len() == 1 {
        return format!("\t{欄の名}*=UTF-8''{}", 切れ[0]);
    }
    切れ
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let 頭 = if i == 0 { "UTF-8''" } else { "" };
            format!("\t{欄の名}*{i}*={頭}{c}")
        })
        .collect::<Vec<_>>()
        .join(";\r\n")
}

/// 見出しに入れてよい字か（改行・制御字を入れさせない）。
fn 見出しに入れてよいか(s: &str) -> bool {
    !s.chars().any(|c| c.is_control())
}

/// アドレスとして読めるか（`a@b` の形・空白や括弧や区切りを含まない）。**送り先を差し込ませない。**
fn アドレスか(s: &str) -> bool {
    let Some((前, 後)) = s.split_once('@') else {
        return false;
    };
    !前.is_empty()
        && 後.contains('.')
        && !s
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "<>,;:\"()[]\\".contains(c))
}

/// **形を検める。**おかしければ人が読む理由で断る。
///
/// # Errors
/// 宛先が無い・アドレスとして読めない・見出しに改行がある・本文が空。
pub fn 検める(通: &送る通) -> Result<(), String> {
    if 通.宛先.is_empty() {
        return Err("宛先がありません".to_owned());
    }
    for a in std::iter::once(&通.差出人).chain(&通.宛先) {
        if !アドレスか(a) {
            return Err(format!("アドレスとして読めません: {a}"));
        }
    }
    for 見出し in [Some(&通.件名), 通.返信先.as_ref(), 通.参照.as_ref()]
        .into_iter()
        .flatten()
    {
        if !見出しに入れてよいか(見出し) {
            return Err("件名や返信先に改行は入れられません".to_owned());
        }
    }
    if 通.本文.trim().is_empty() {
        return Err("本文が空です".to_owned());
    }
    if 通.添付.len() > 添付の数の上限 {
        return Err(format!("添付は 1 通に {添付の数の上限} つまでです"));
    }
    if 通.添付.iter().map(|a| a.中身.len()).sum::<usize>() > 添付の大きさの上限 {
        return Err("添付の大きさの合計が 10 MB を超えています".to_owned());
    }
    for a in &通.添付 {
        if a.名前.is_empty() || !見出しに入れてよいか(&a.名前) || a.名前.contains(['/', '\\'])
        {
            return Err(format!("添付の名前として使えません: {}", a.名前));
        }
        if 中身の種類(&a.中身) != Some(a.種類) {
            return Err(format!("添付は PNG・JPEG・PDF だけです: {}", a.名前));
        }
    }
    Ok(())
}

/// 件名を MIME の encoded-word にする（ASCII だけならそのまま）。長ければ 45 バイトごとの語に分け、
/// 語ごとに行を折る（0.1.74・RFC 2047。語と語のあいだの空白は読み手が捨てる）。字の途中では割らない。
fn 件名を包む(件名: &str) -> String {
    if 件名.is_ascii() {
        return 件名.to_owned();
    }
    let mut 語たち: Vec<String> = Vec::new();
    let mut いま = String::new();
    for ch in 件名.chars() {
        if いま.len() + ch.len_utf8() > 45 {
            語たち.push(std::mem::take(&mut いま));
        }
        いま.push(ch);
    }
    語たち.push(いま);
    語たち
        .iter()
        .map(|w| format!("=?UTF-8?B?{}?=", B64.encode(w.as_bytes())))
        .collect::<Vec<_>>()
        .join("\r\n ")
}

/// 本文の base64 を 76 字ごとに折る（RFC 2045）。
fn 折る(字: &str) -> String {
    字.as_bytes()
        .chunks(76)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// **1 通を RFC 5322 の形に組む**（純粋な関数・試験で見る）。`日時` は RFC 2822 の形、`id` は `Message-ID`。
#[must_use]
pub fn 組む(通: &送る通, 日時: &str, id: &str) -> String {
    let mut 見出し = vec![
        format!("From: {}", 通.差出人),
        format!("To: {}", 通.宛先.join(", ")),
        format!("Subject: {}", 件名を包む(&通.件名)),
        format!("Date: {日時}"),
        format!("Message-ID: {id}"),
    ];
    if let Some(先) = &通.返信先 {
        見出し.push(format!("In-Reply-To: {先}"));
        見出し.push(format!("References: {}", 通.参照.as_deref().unwrap_or(先)));
    }
    見出し.push("MIME-Version: 1.0".to_owned());
    let 本文 = 通.本文.replace("\r\n", "\n").replace('\n', "\r\n");
    let 本文の字 = 折る(&B64.encode(本文.as_bytes()));
    if 通.添付.is_empty() {
        見出し.push("Content-Type: text/plain; charset=UTF-8".to_owned());
        見出し.push("Content-Transfer-Encoding: base64".to_owned());
        return format!("{}\r\n\r\n{本文の字}\r\n", 見出し.join("\r\n"));
    }
    // **添付があれば multipart/mixed**（0.1.71）。区切りは Message-ID から作る（base64 の字には `=` 以外の記号が出ないので、
    // `=_` を含む区切りは中身とぶつからない）
    let 区切り = format!(
        "=_warifu_{}",
        id.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
    );
    見出し.push(format!(
        "Content-Type: multipart/mixed; boundary=\"{区切り}\""
    ));
    let mut 中 = format!(
        "--{区切り}\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{本文の字}\r\n"
    );
    for a in &通.添付 {
        let 名 = 名前を包む("filename", &a.名前);
        let 言葉 = 名前を言葉で包む(&a.名前);
        // 続きの形に分けたときは、古い形の filename を並べない。並べると、古い形を続きの 0 番として
        // つないで読む読み手がある（試験で、名前が二重になった）。古いメーラーには Content-Type の name が残る
        let 古い形 = if 名.contains("*0*=") {
            String::new()
        } else {
            format!("\tfilename={言葉};\r\n")
        };
        中.push_str(&format!(
            "--{区切り}\r\nContent-Type: {};\r\n\tname={言葉}\r\nContent-Disposition: attachment;\r\n{古い形}{名}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
            a.種類,
            折る(&B64.encode(&a.中身))
        ));
    }
    中.push_str(&format!("--{区切り}--\r\n"));
    format!("{}\r\n\r\n{中}", 見出し.join("\r\n"))
}

/// サーバの返りを 1 つ読む（`250-…` の続きの行は読み飛ばし、最後の行の番号を返す）。
async fn 返りを読む<R: AsyncRead + Unpin>(
    読む: &mut BufReader<R>,
) -> Result<(u16, String), Error> {
    loop {
        let mut 行 = String::new();
        let n = 読む
            .read_line(&mut 行)
            .await
            .map_err(|e| Error::Network(e.to_string()))?;
        if n == 0 {
            return Err(Error::Smtp("サーバが途中で切りました".to_owned()));
        }
        let 番号: u16 = 行
            .get(..3)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::Smtp("返りが読めません".to_owned()))?;
        // `250-` は続きがある。`250 ` が最後の行
        if 行.as_bytes().get(3) != Some(&b'-') {
            // **返りの頭だけ残す**（長い文言に何が入っているか分からない）
            let 頭: String = 行.trim_end().chars().take(80).collect();
            return Ok((番号, 頭));
        }
    }
}

async fn 言って待つ<S: AsyncRead + AsyncWrite + Unpin>(
    流れ: &mut BufReader<S>,
    行: &str,
    待つ番号: &[u16],
    何を: &str,
) -> Result<(), Error> {
    let 書く = 流れ.get_mut();
    書く
        .write_all(format!("{行}\r\n").as_bytes())
        .await
        .map_err(|e| Error::Network(e.to_string()))?;
    // **返りを待つ前に flush する**（0.1.73）。TLS の層は、網が詰まると書いた残りを手元に溜めて
    // 「書けた」と返す。flush しないと本文の終わりが相手へ出ず、4.7 MB の添付で 250 を待ち続けた
    書く
        .flush()
        .await
        .map_err(|e| Error::Network(e.to_string()))?;
    let (番号, 頭) = 返りを読む(流れ).await?;
    if 待つ番号.contains(&番号) {
        Ok(())
    } else {
        Err(Error::Smtp(format!("{何を}で断られました（{頭}）")))
    }
}

/// **SMTP で送る。**`流れ` は繋いだ TLS（[`crate::connect`]）。`利用者`・`パスワード` は口の資格。
///
/// # Errors
/// 形がおかしい（[`Error::Smtp`]・送る前に止める）・認証で断られた・宛先で断られた・経路で落ちた。
/// **パスワードは誤りの文に載せない。**
pub async fn 送る<S: AsyncRead + AsyncWrite + Unpin>(
    流れ: S,
    利用者: &str,
    パスワード: &str,
    通: &送る通,
    日時: &str,
    id: &str,
) -> Result<(), Error> {
    検める(通).map_err(Error::Smtp)?;
    let mut 流れ = BufReader::new(流れ);
    let (番号, 頭) = 返りを読む(&mut 流れ).await?;
    if 番号 != 220 {
        return Err(Error::Smtp(format!("挨拶が違います（{頭}）")));
    }
    言って待つ(&mut 流れ, "EHLO warifu", &[250], "挨拶").await?;
    let 資格 = B64.encode(format!("\0{利用者}\0{パスワード}").as_bytes());
    言って待つ(&mut 流れ, &format!("AUTH PLAIN {資格}"), &[235], "認証").await?;
    言って待つ(
        &mut 流れ,
        &format!("MAIL FROM:<{}>", 通.差出人),
        &[250],
        "差出人",
    )
    .await?;
    for 先 in &通.宛先 {
        言って待つ(&mut 流れ, &format!("RCPT TO:<{先}>"), &[250, 251], "宛先").await?;
    }
    言って待つ(&mut 流れ, "DATA", &[354], "本文の前").await?;
    // 本文は base64 なので、行頭の `.` は出てこない（点の重ねは要らない）
    let 中身 = 組む(通, 日時, id);
    言って待つ(&mut 流れ, &format!("{中身}."), &[250], "本文").await?;
    // 閉じるときの返りは待たない（送れたことは本文の 250 で決まっている）
    // 閉じるのは短い上限で包む（ここで詰まって外の上限に当たると、送れた通を「分からない」と言ってしまう）
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        let 書く = 流れ.get_mut();
        let _ = 書く.write_all(b"QUIT\r\n").await;
        let _ = 書く.flush().await;
    })
    .await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll};
    use tokio::io::ReadBuf;

    fn 通() -> 送る通 {
        送る通 {
            添付: Vec::new(),
            差出人: "me@example.com".to_owned(),
            宛先: vec!["you@example.org".to_owned()],
            件名: "Re: 見積の件".to_owned(),
            本文: "確かめました。\n明日お送りします。".to_owned(),
            返信先: Some("<abc@example.org>".to_owned()),
            参照: None,
        }
    }

    #[test]
    fn 返信は_同じスレッドに並ぶ見出しを付け_件名と本文は_utf8_で運ぶ() {
        let 組んだ = 組む(&通(), "Thu, 12 Nov 2026 14:00:00 +0900", "<1@warifu>");
        assert!(組んだ.contains("In-Reply-To: <abc@example.org>\r\n"));
        assert!(組んだ.contains("References: <abc@example.org>\r\n"));
        assert!(組んだ.contains("Subject: =?UTF-8?B?"));
        assert!(組んだ.contains("Content-Transfer-Encoding: base64"));
        let 本文の字 = 組んだ.split("\r\n\r\n").nth(1).unwrap().replace("\r\n", "");
        let 戻した = String::from_utf8(B64.decode(本文の字).unwrap()).unwrap();
        assert_eq!(戻した, "確かめました。\r\n明日お送りします。");
    }

    /// **添付は multipart/mixed で組み、中身の頭で種類を決める**（0.1.71）。
    #[test]
    fn 添付を付けると_multipart_で組み_名前を包み_中身を戻せる() {
        let png = b"\x89PNG\r\n\x1a\nabc".to_vec();
        assert_eq!(中身の種類(&png), Some("image/png"));
        assert_eq!(中身の種類(b"%PDF-1.7"), Some("application/pdf"));
        assert_eq!(中身の種類(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(中身の種類(b"MZ\x90\x00"), None);
        let mut 付き = 通();
        付き.添付 = vec![添付 {
            名前: "画面 1.png".to_owned(),
            種類: "image/png",
            中身: png.clone(),
        }];
        assert!(検める(&付き).is_ok());
        let 組んだ = 組む(&付き, "Thu, 12 Nov 2026 14:00:00 +0900", "<1@warifu>");
        assert!(組んだ.contains("Content-Type: multipart/mixed; boundary=\"=_warifu_1warifu\""));
        assert!(組んだ.contains("filename*=UTF-8''%E7%94%BB%E9%9D%A2%201.png"));
        assert!(組んだ.contains(&B64.encode(&png)));
        assert!(組んだ.trim_end().ends_with("--=_warifu_1warifu--"));
        // 種類が中身と合わない・名前にパス・多すぎる・大きすぎるは送らない
        let mut 偽 = 付き.clone();
        偽.添付[0].中身 = b"MZ".to_vec();
        assert!(検める(&偽).is_err());
        let mut 道 = 付き.clone();
        道.添付[0].名前 = "../x.png".to_owned();
        assert!(検める(&道).is_err());
        let mut 多い = 付き.clone();
        多い.添付 = vec![付き.添付[0].clone(); 添付の数の上限 + 1];
        assert!(検める(&多い).is_err());
        let mut 重い = 付き;
        重い.添付[0].中身.resize(添付の大きさの上限 + 1, 0);
        assert!(検める(&重い).is_err());
    }

    /// **日本語・空白・全角括弧の名前を、受け取った側で元に戻せる**（0.1.71）。4 つ・合わせて 4.8 MB も通る
    #[test]
    fn 日本語の名前と_合わせて_5_メガ近くの添付を_受け取った側で戻せる() {
        use mail_parser::{MessageParser, MimeHeaders as _};
        let 名前たち = [
            "1_代理店さま向け ライセンスシステムご案内_v1.5.1.pdf",
            "2_料金表（2026年12月版）.pdf",
            "3_導入の流れ.pdf",
            "画面 (1).png",
        ];
        let 大きさ = [3_200_000usize, 300_000, 1_100_000, 200_000];
        let mut 付き = 通();
        付き.添付 = 名前たち
            .iter()
            .zip(大きさ)
            .map(|(名, n)| {
                let mut 中身 = if 名.ends_with(".png") {
                    b"\x89PNG\r\n\x1a\n".to_vec()
                } else {
                    b"%PDF-1.7".to_vec()
                };
                中身.resize(n, 7);
                添付 {
                    名前: (*名).to_owned(),
                    種類: 中身の種類(&中身).unwrap(),
                    中身,
                }
            })
            .collect();
        assert!(検める(&付き).is_ok());
        let 組んだ = 組む(&付き, "Thu, 12 Nov 2026 14:00:00 +0900", "<9@warifu>");
        // 見出しの行は 998 字を超えない（RFC 5322）
        assert!(組んだ.split("\r\n").all(|l| l.len() <= 998));
        let 読んだ = MessageParser::default().parse(組んだ.as_bytes()).unwrap();
        let 戻った: Vec<_> = 読んだ
            .attachments()
            .map(|a| {
                (
                    a.attachment_name().unwrap_or_default().to_owned(),
                    a.contents().len(),
                )
            })
            .collect();
        let 期待: Vec<_> = 名前たち
            .iter()
            .map(|n| (*n).to_owned())
            .zip(大きさ)
            .collect();
        assert_eq!(戻った, 期待);
        // 古いメーラー向けの形（encoded-word）も並んでいる
        assert!(組んだ.contains("name=\"=?UTF-8?B?"), "{}", &組んだ[..800]);
    }

    /// **長い日本語の名前と件名でも、1 行が 998 字を超えず、受け取った側で全文に戻る**（0.1.74）。
    /// mac の名前の上限（255 字）に近い長さ。包んだ字は 1 語のままだと 1,000 字を超える
    #[test]
    fn 長い日本語の名前と件名でも_行が_998_字を超えず_全文に戻る() {
        use mail_parser::{MessageParser, MimeHeaders as _};
        let 名前 = format!(
            "{}.pdf",
            "代理店さま向けライセンスご案内（二〇二六年十二月版）".repeat(9)
        );
        assert!(名前.chars().count() > 200);
        let 件名 = "お見積りとご案内の件について、".repeat(20);
        let mut 付き = 通();
        付き.件名 = 件名.clone();
        付き.添付 = vec![添付 {
            名前: 名前.clone(),
            種類: "application/pdf",
            中身: b"%PDF-1.7 abc".to_vec(),
        }];
        assert!(検める(&付き).is_ok());
        let 組んだ = 組む(&付き, "Thu, 12 Nov 2026 14:00:00 +0900", "<8@warifu>");
        let 長い行: Vec<usize> = 組んだ
            .split("\r\n")
            .map(str::len)
            .filter(|n| *n > 998)
            .collect();
        assert!(長い行.is_empty(), "998 字を超える行: {長い行:?}");
        // 名前は続きの形で分け、古い形の filename は並べない（name は頭だけ残す）
        assert!(組んだ.contains("filename*0*=UTF-8''"));
        assert!(組んだ.contains("filename*1*="));
        assert!(!組んだ.contains("\tfilename=\""));
        assert!(組んだ.contains("\tname=\"=?UTF-8?B?"));
        let 読んだ = MessageParser::default().parse(組んだ.as_bytes()).unwrap();
        assert_eq!(読んだ.subject(), Some(件名.as_str()));
        let 戻った: Vec<_> = 読んだ
            .attachments()
            .map(|a| a.attachment_name().unwrap_or_default().to_owned())
            .collect();
        assert_eq!(戻った, vec![名前]);
    }

    #[test]
    fn 見出しに改行や_読めないアドレスがあれば_送らない() {
        let mut 件名に改行 = 通();
        件名に改行.件名 = "a\r\nBcc: x@example.net".to_owned();
        assert!(検める(&件名に改行).is_err());
        for 悪い in [
            "you@example.org\r\nBcc: x@example.net",
            "a b@example.org",
            "<x@example.net>",
            "nobody",
        ] {
            let mut 宛先 = 通();
            宛先.宛先 = vec![悪い.to_owned()];
            assert!(検める(&宛先).is_err(), "{悪い:?}");
        }
        let mut 空 = 通();
        空.宛先.clear();
        assert!(検める(&空).is_err());
        assert!(検める(&通()).is_ok());
    }

    struct 台本 {
        読ませる: Vec<u8>,
        位置: usize,
        書かれた: Arc<Mutex<Vec<u8>>>,
    }
    impl AsyncRead for 台本 {
        fn poll_read(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            let 残り = &self.読ませる[self.位置..];
            let n = 残り.len().min(buf.remaining());
            buf.put_slice(&残り[..n]);
            self.位置 += n;
            Poll::Ready(Ok(()))
        }
    }
    impl AsyncWrite for 台本 {
        fn poll_write(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
            b: &[u8],
        ) -> Poll<std::io::Result<usize>> {
            self.書かれた.lock().unwrap().extend_from_slice(b);
            Poll::Ready(Ok(b.len()))
        }
        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            Poll::Ready(Ok(()))
        }
        fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    /// **TLS の層を真似る流れ**：書いた分は手元に溜まり、flush で初めて相手へ出る。
    /// 溜まりが残っている間、相手（サーバ）は返りを返せない（受け取っていないので）。
    struct 溜める台本 {
        中: 台本,
        溜まり: Vec<u8>,
    }
    impl AsyncRead for 溜める台本 {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            if !self.溜まり.is_empty() {
                // 相手へ出ていない。返りは来ない（起こす手も無い。試験は時間切れで落ちる）
                return Poll::Pending;
            }
            // **1 回に 1 行だけ返す**（サーバは、受け取った頼みにだけ返す）
            let _ = cx;
            let 残り = &self.中.読ませる[self.中.位置..];
            let 行末 = 残り
                .iter()
                .position(|c| *c == b'\n')
                .map_or(残り.len(), |i| i + 1);
            let n = 行末.min(buf.remaining());
            buf.put_slice(&残り[..n]);
            self.中.位置 += n;
            Poll::Ready(Ok(()))
        }
    }
    impl AsyncWrite for 溜める台本 {
        fn poll_write(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            b: &[u8],
        ) -> Poll<std::io::Result<usize>> {
            self.溜まり.extend_from_slice(b);
            Poll::Ready(Ok(b.len()))
        }
        fn poll_flush(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            let 出す = std::mem::take(&mut self.溜まり);
            self.中.書かれた.lock().unwrap().extend_from_slice(&出す);
            Poll::Ready(Ok(()))
        }
        fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    /// **書いたら flush してから返りを待つ**（0.1.73）。TLS の層は、網が詰まると書いた残りを手元に溜め、
    /// flush するまで出さない。4.7 MB の添付で本文の終わりが出ず、250 を待ち続けていた
    #[tokio::test]
    async fn 書いた分は_返りを待つ前に_相手へ出し切る() {
        let (中, 書かれた) = 台本で(
            "220 smtp.example ready\r\n250 OK\r\n235 ok\r\n250 ok\r\n250 ok\r\n354 go\r\n250 queued\r\n221 bye\r\n",
        );
        let 流れ = 溜める台本 {
            中,
            溜まり: Vec::new(),
        };
        let 一通 = 通();
        let 送り = 送る(
            流れ,
            "me@example.com",
            "himitsu",
            &一通,
            "Thu, 12 Nov 2026 14:00:00 +0900",
            "<1@warifu>",
        );
        tokio::time::timeout(std::time::Duration::from_secs(5), 送り)
            .await
            .expect("flush せずに返りを待つと、ここで止まる")
            .unwrap();
        let 送った = String::from_utf8(書かれた.lock().unwrap().clone()).unwrap();
        assert!(
            送った.contains("\r\n.\r\n"),
            "本文の終わりの点まで相手へ出ている"
        );
    }

    fn 台本で(返り: &str) -> (台本, Arc<Mutex<Vec<u8>>>) {
        let 書かれた = Arc::new(Mutex::new(Vec::new()));
        (
            台本 {
                読ませる: 返り.as_bytes().to_vec(),
                位置: 0,
                書かれた: Arc::clone(&書かれた),
            },
            書かれた,
        )
    }

    #[tokio::test]
    async fn 認証して_差出人と宛先と本文を渡し_250_で送れたとする() {
        let (流れ, 書かれた) = 台本で(
            "220 smtp.example ready\r\n250-smtp.example\r\n250-AUTH PLAIN\r\n250 OK\r\n235 ok\r\n250 ok\r\n250 ok\r\n354 go\r\n250 queued\r\n221 bye\r\n",
        );
        送る(
            流れ,
            "me@example.com",
            "himitsu",
            &通(),
            "Thu, 12 Nov 2026 14:00:00 +0900",
            "<1@warifu>",
        )
        .await
        .unwrap();
        let 送った = String::from_utf8(書かれた.lock().unwrap().clone()).unwrap();
        assert!(送った.contains("EHLO warifu\r\n"));
        assert!(送った.contains(&format!(
            "AUTH PLAIN {}\r\n",
            B64.encode("\0me@example.com\0himitsu")
        )));
        assert!(送った.contains("MAIL FROM:<me@example.com>\r\n"));
        assert!(送った.contains("RCPT TO:<you@example.org>\r\n"));
        assert!(送った.contains("\r\n.\r\n"), "本文の終わりの点");
    }

    #[tokio::test]
    async fn 認証で断られたら_送らずに理由を返し_パスワードを載せない() {
        let (流れ, 書かれた) =
            台本で("220 ready\r\n250 OK\r\n535 5.7.8 Username and Password not accepted\r\n");
        let 誤り = 送る(流れ, "me@example.com", "himitsu", &通(), "x", "<1@warifu>")
            .await
            .unwrap_err()
            .to_string();
        assert!(誤り.contains("認証"), "{誤り}");
        assert!(!誤り.contains("himitsu"));
        let 送った = String::from_utf8(書かれた.lock().unwrap().clone()).unwrap();
        assert!(!送った.contains("MAIL FROM"), "断られたら先へ進まない");
    }
}
