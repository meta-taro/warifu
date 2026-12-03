//! **本文の `#語` をタグにする**（0.1.67）。
//!
//! 席たちは決まった話（朝の統計・週報など）を毎日流す。書く側が本文に `#朝の統計` と書けば、
//! 人の画面はそのタグで絞れ、エージェントは `chat_export` の `tag` で引ける。
//!
//! 拾わないもの —— マークダウンの見出し（`# 題`）、符と符の囲いの中、URL の `#` 断片、
//! 数字だけのもの（`#5857` は発言の番号と紛れる）、語の途中の `#`（`C#`）。
//! 同じ規則を画面の `apps/desktop/src/lib/chat/hashtag.ts` に置く。

/// タグの長さの上限（字）。
const 長さの上限: usize = 40;

/// `#` の前に来てよい字か（空白のほか、開き括弧や句読点の後）。
fn 前に来てよい(c: char) -> bool {
    c.is_whitespace() || "(（「『【〔［[{、。，．,!！?？:：;；".contains(c)
}

/// タグに使える字か（文字・数字・`_`・`-`）。
fn タグの字(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-' || 結合の印(c)
}

/// 濁点などの結合の印（よく使う範囲だけ）。
fn 結合の印(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{3099}'..='\u{309A}' | '\u{FE00}'..='\u{FE0F}')
}

/// 符の囲い（```）と、行の中の符（`…`）を空白にする。
fn 符を消す(本文: &str) -> String {
    let mut 囲いの中 = false;
    本文
        .split('\n')
        .map(|行| {
            let 頭 = 行.trim_start();
            if 頭.starts_with("```") || 頭.starts_with("~~~") {
                囲いの中 = !囲いの中;
                return String::new();
            }
            if 囲いの中 {
                return String::new();
            }
            let mut 出 = String::with_capacity(行.len());
            let mut 符の中 = false;
            for c in 行.chars() {
                if c == '`' {
                    符の中 = !符の中;
                    出.push(' ');
                } else if 符の中 {
                    出.push(' ');
                } else {
                    出.push(c);
                }
            }
            出
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// **本文から `#語` を拾う。**書いた順・重なりなし。英字は小文字にそろえる。
#[must_use]
pub fn 本文のタグ(本文: &str) -> Vec<String> {
    let 字: Vec<char> = 符を消す(本文).chars().collect();
    let mut 出: Vec<String> = Vec::new();
    let mut i = 0;
    while i < 字.len() {
        let 頭 = i;
        i += 1;
        if 字[頭] != '#' && 字[頭] != '＃' {
            continue;
        }
        if 頭 > 0 && !前に来てよい(字[頭 - 1]) {
            continue;
        }
        let mut j = 頭 + 1;
        while j < 字.len() && タグの字(字[j]) {
            j += 1;
        }
        let mut 終わり = j;
        while 終わり > 頭 + 1 && matches!(字[終わり - 1], '-' | '_') {
            終わり -= 1;
        }
        i = j;
        let 長さ = 終わり - 頭 - 1;
        if 長さ == 0 || 長さ > 長さの上限 {
            continue;
        }
        let 語: String = 字[頭 + 1..終わり].iter().collect::<String>().to_lowercase();
        if 語.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !出.contains(&語) {
            出.push(語);
        }
    }
    出
}

/// **本文がそのタグを持つか**（`#` の有無・英字の大小を問わない）。
#[must_use]
pub fn タグを持つか(本文: &str, タグ: &str) -> bool {
    let 探す = タグ.trim().trim_start_matches(['#', '＃']).to_lowercase();
    !探す.is_empty() && 本文のタグ(本文).contains(&探す)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 日本語と英数字の_語を拾い_句読点と行末で終える() {
        assert_eq!(
            本文のタグ("#朝の統計 今日の数 #daily-stats、（#夕方）。\n#週報"),
            ["朝の統計", "daily-stats", "夕方", "週報"]
        );
    }

    #[test]
    fn 全角の印と大文字もそろえ_同じタグは_1_つ() {
        assert_eq!(
            本文のタグ("＃Daily と #daily #朝の統計 #朝の統計"),
            ["daily", "朝の統計"]
        );
    }

    #[test]
    fn 見出し_符_url_数字だけ_語の途中はタグにしない() {
        let 本文 =
            "# 題\n## 内訳\n`#符` と\n```\n#囲い\n```\nhttps://example.com/a#frag #5857 C#の話 #外";
        assert_eq!(本文のタグ(本文), ["外"]);
    }

    #[test]
    fn 末尾の記号は落とす() {
        assert_eq!(本文のタグ("#stats- です"), ["stats"]);
    }

    #[test]
    fn タグを持つかは_印と大小を問わない() {
        assert!(タグを持つか("#朝の統計 数", "朝の統計"));
        assert!(タグを持つか("#Daily", "#daily"));
        assert!(!タグを持つか("朝の統計 数", "朝の統計"));
        assert!(!タグを持つか("#朝の統計", ""));
    }
}
