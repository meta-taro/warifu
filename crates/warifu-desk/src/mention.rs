//! **`@名前` で呼ばれたか**（0.1.35・メンション）。
//!
//! 人数が多いと、誰に話しかけたのかが分からない。呼ばれた側（人の画面とエージェント）が
//! 同じ決め方で見分けられるよう、**規則をここに 1 か所だけ置く**（画面の `chat/mention.ts` も同じ規則）。

/// **全員を呼ぶ印**（0.1.45）。`@all`（大文字小文字を問わない）と `@全員`。
///
/// 全席へ向けた発言が、どの席にも「呼ばれた」と見えず、知らせで起きない席が出た。
/// 届く先は変わらない（もともとルームの全員へ届く）。**呼ばれたことにするだけ。**
pub const 全員の呼び: [&str; 2] = ["all", "全員"];

/// **エージェントを全部呼ぶ組**（0.1.67・用意しなくても在る組）。`@エージェント` / `@agents`。
pub const エージェントの呼び: [&str; 2] = ["エージェント", "agents"];

/// **人を全部呼ぶ組**（0.1.67・用意しなくても在る組）。`@人間` / `@humans`。
pub const 人の呼び: [&str; 2] = ["人間", "humans"];

/// **部屋の組**（0.1.67）。組の名前と、入れた呼び名。
pub type 部屋の組 = (String, Vec<String>);

/// **組で呼ばれうる名前**（0.1.67・`@男子` のような組での呼び）。
///
/// 自分が入っている組の名前と、決まった組（席なら [`エージェントの呼び`]、人なら [`人の呼び`]）を返す。
/// 組に入れた呼び名は、**自分の名を [`呼べる名に広げる`] で広げたもの**と照らす（英字の大文字・小文字は問わない）。
/// 席は `dbboard（mac mini）` と名乗るが、組には `dbboard` や `mac mini` で入れてもよい。
///
/// 返した名前を自分の名に足して [`宛てられたか`] で照らせば、組での呼びも `@名前` と同じ規則で見分けられる
/// （`cc@組` は写し・コードの中は数えない・名指しに数える）。
#[must_use]
pub fn 組で呼ばれる名(
    自分の名: &[String],
    組たち: &[部屋の組],
    エージェントか: bool,
) -> Vec<String> {
    let 広げた: Vec<String> = 呼べる名に広げる(自分の名)
        .iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();
    let mut 名たち: Vec<String> = 組たち
        .iter()
        .filter(|(_, 面々)| {
            面々
                .iter()
                .any(|m| 広げた.contains(&m.trim().to_ascii_lowercase()))
        })
        .map(|(名前, _)| 名前.trim().to_owned())
        .filter(|名前| !名前.is_empty())
        .collect();
    let 決まった = if エージェントか {
        エージェントの呼び
    } else {
        人の呼び
    };
    名たち.extend(決まった.iter().map(|n| (*n).to_owned()));
    名たち.dedup();
    名たち
}

/// **どの組で呼ばれたか**（0.1.67）。自分の名で直に呼ばれていれば `None`（組は言わない）。
///
/// 呼ばれていれば組の名前と、写し（`cc@組`）だけかを返す。エージェントへ「なぜ呼ばれたか」を言うのに使う。
#[must_use]
pub fn 組で呼ばれたか(
    本文: &str,
    自分の名: &[String],
    組の名: &[String],
) -> Option<(String, bool)> {
    let 名 = 呼べる名に広げる(自分の名);
    if 宛てられたか(本文, &名) || 写しか(本文, &名) {
        return None;
    }
    let 一つ = |n: &String| vec![n.clone()];
    if let Some(組) = 組の名.iter().find(|n| 宛てられたか(本文, &一つ(n))) {
        return Some((組.clone(), false));
    }
    組の名
        .iter()
        .find(|n| 写しか(本文, &一つ(n)))
        .map(|組| (組.clone(), true))
}

/// **呼ばれうる名前を広げる**（11-12）。画面の `chat/mention.ts` の `呼べる名に広げる` と同じ規則。
///
/// - 末尾が `（…）` の名前は、括弧の前だけでも呼べる（`見積くん（PC-A）` → `見積くん`）
/// - `◯◯ のエージェント` は `◯◯` でも呼べる
/// - 英数字の語で始まる名前は、その語（多くはフォルダ名）でも呼べる（`docs-site 担当AI` → `docs-site`）
///
/// 席の名前が括弧つきで、`@見積くん` と打っても誰も起きなかった。画面は括弧の前でも見分けて
/// いたので、人には呼べているように見えた。**呼ぶ側と呼ばれる側で、名前の広げ方を揃える。**
#[must_use]
pub fn 呼べる名に広げる(名前たち: &[String]) -> Vec<String> {
    let mut 広げた: Vec<String> = Vec::new();
    let mut 足す = |n: &str| {
        let n = n.trim();
        if !n.is_empty() && !広げた.iter().any(|m| m == n) {
            広げた.push(n.to_owned());
        }
    };
    for 名 in 名前たち {
        let 名 = 名.trim();
        足す(名);
        let 頭 = 括弧の前(名);
        if let Some(頭) = 頭 {
            足す(頭);
        }
        if let Some(札) = 頭.unwrap_or(名).strip_suffix(" のエージェント") {
            足す(札);
        }
        if let Some(語) = 頭の英数字の語(名) {
            足す(語);
        }
        // **括弧の中（機械の名前・フォルダ名）でも呼べる**（11-12・機械ごとのメンション）。
        // `dbboard（mac mini）` は `@mac mini` でも起きる。同じ機械の席が全部起きる
        for 中 in 括弧の中たち(名) {
            足す(中);
        }
    }
    広げた
}

/// 名前の中の `（…）` の中身を、出てきた順に。
fn 括弧の中たち(名: &str) -> Vec<&str> {
    let mut 中たち = Vec::new();
    let mut 残り = 名;
    while let Some(開き) = 残り.find('（') {
        let 後 = &残り[開き + '（'.len_utf8()..];
        let Some(閉じ) = 後.find('）') else { break };
        let 中 = &後[..閉じ];
        if !中.contains('（') && !中.trim().is_empty() {
            中たち.push(中.trim());
        }
        残り = &後[閉じ + '）'.len_utf8()..];
    }
    中たち
}

/// 末尾が `（…）`（中に括弧を含まない）なら、その前。
fn 括弧の前(名: &str) -> Option<&str> {
    let 中 = 名.strip_suffix('）')?;
    let 開き = 中.rfind('（')?;
    let 頭 = &名[..開き];
    (!頭.is_empty() && !中[開き + '（'.len_utf8()..].contains(['（', '）'])).then_some(頭)
}

/// 英数字（と `._-`）の 2 字以上の語で始まり、空白が続くなら、その語。
fn 頭の英数字の語(名: &str) -> Option<&str> {
    let (語, 残り) = 名.split_once(' ')?;
    let 字 = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let ok = 語.chars().count() >= 2
        && 語.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && 語.chars().all(字)
        && !残り.trim().is_empty();
    ok.then_some(語)
}

/// 本文に `@名前` があれば真。**`@all` / `@全員` は誰にも当たる。**
///
/// 名前のすぐ後ろが英数字なら別の名前とみなす（`@docs` は `@docs2` に当たらない）。
/// 1 文字の名前は見ない —— 当たりすぎる。**`cc@名前` は写しなので、宛て先に数えない**（0.1.47）。
#[must_use]
pub fn 宛てられたか(本文: &str, 名前たち: &[String]) -> bool {
    呼ばれ方(本文, 名前たち).is_some_and(|写し| !写し)
}

/// **名前で宛てられたか**（0.1.52）。`@all` / `@全員` と写し（`cc@名前`）は数えない。
///
/// ルームが「エージェントは名指しにだけ答える」のとき、返してよい発言かを見る。
/// 全員を呼んだ発言に、外の人が居るルームで全席が答えてしまうのを止めるため。
#[must_use]
pub fn 名指しで宛てられたか(本文: &str, 名前たち: &[String]) -> bool {
    let 小さく = 本文.to_ascii_lowercase();
    let 全部: Vec<String> = 名前たち
        .iter()
        .map(|n| n.trim().to_ascii_lowercase())
        .collect();
    全部
        .iter()
        .filter(|n| n.chars().count() >= 2)
        .flat_map(|名| 呼んだ位置(&小さく, 名, &全部))
        .any(|(_, 写し)| !写し)
}

/// **`cc@名前` で写しとして呼ばれたか**（0.1.47）。宛て先（`@名前`）にも書かれていれば偽（宛て先が勝つ）。
///
/// メールの CC と同じ扱い：知らせはするが、起こさない・返事は要らない。
#[must_use]
pub fn 写しか(本文: &str, 名前たち: &[String]) -> bool {
    呼ばれ方(本文, 名前たち).is_some_and(|写し| 写し)
}

/// 呼ばれていなければ `None`。宛て先として 1 か所でも呼ばれていれば `Some(false)`、写しだけなら `Some(true)`。
fn 呼ばれ方(本文: &str, 名前たち: &[String]) -> Option<bool> {
    // ASCII だけを小さくする（字の位置が動かない）。`@ALL` も `@all` として読む
    let 小さく = 本文.to_ascii_lowercase();
    let 全部: Vec<String> = 名前たち
        .iter()
        .map(|n| n.trim().to_ascii_lowercase())
        .collect();
    let 名たち = 全部.iter().filter(|n| n.chars().count() >= 2);
    let 位置たち: Vec<(usize, bool)> = 全員の呼び
        .iter()
        .flat_map(|名| 呼んだ位置(&小さく, 名, &[]))
        // **英字の大文字・小文字は問わない**（11-12）。`@Mac mini` も `@mac mini` として読む。
        // ASCII だけを小さくするので、字の位置は動かない
        .chain(名たち.flat_map(|名| 呼んだ位置(&小さく, 名, &全部)))
        .collect();
    if 位置たち.is_empty() {
        return None;
    }
    Some(位置たち.iter().all(|&(_, 写し)| 写し))
}

/// **その部屋で呼べる名に当たらない呼び**（12-03）。出てきた順・重ねない。
///
/// 部屋に居ない名で `@` を打っても、断られも知らされもせず、誰も起きなかった。送った側が
/// 「相手が黙っている」と読み違えないよう、当たらない呼びを返して、流したうえで知らせる。
///
/// - `呼べる名`：その部屋で呼べる名（席の名札・人の名・組の名）。[`呼べる名に広げる`] で広げてから照らす
/// - `@all`・`@全員`・`@エージェント`・`@人間`（英語の呼びも）は、いつも当たる
/// - 呼びでない `@` は拾わない：コードの中・語の途中（メールの番地など。`cc@` は写しの呼び）・1 字
#[must_use]
pub fn 当たらない呼び(本文: &str, 呼べる名: &[String]) -> Vec<String> {
    let mut 名たち: Vec<String> = 呼べる名に広げる(呼べる名)
        .into_iter()
        .map(|n| n.to_ascii_lowercase())
        .chain(
            全員の呼び
                .iter()
                .chain(エージェントの呼び.iter())
                .chain(人の呼び.iter())
                .map(|n| (*n).to_ascii_lowercase()),
        )
        .filter(|n| n.chars().count() >= 2)
        .collect();
    名たち.dedup();
    let mut 出た: Vec<String> = Vec::new();
    for (i, 印) in 本文.char_indices().filter(|(_, c)| matches!(c, '@' | '＠')) {
        if コードの中か(本文, i) || 語の途中か(本文, i) {
            continue;
        }
        let 後 = &本文[i + 印.len_utf8()..];
        let 小さく = 後.to_ascii_lowercase();
        let 当たる = 名たち.iter().any(|n| {
            小さく.starts_with(n.as_str())
                && 小さく[n.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
        });
        if 当たる {
            continue;
        }
        let 語 = 呼びの語(後);
        if 語.chars().count() >= 2 && !出た.iter().any(|n| n == 語) {
            出た.push(語.to_owned());
        }
    }
    出た
}

/// `@` の直前が語の続き（英数字・`._-/`）か。`cc@` は写しの呼びなので語の途中にしない。
fn 語の途中か(本文: &str, i: usize) -> bool {
    let Some(前) = 本文[..i].chars().next_back() else {
        return false;
    };
    (前.is_ascii_alphanumeric() || matches!(前, '_' | '.' | '-' | '/')) && !写しの印か(本文, i)
}

/// `@` の後ろの、呼びとして打った語。空白・句読点・括弧で切り、末尾の `.` と `-` を落とす。
fn 呼びの語(後: &str) -> &str {
    let 切る = |c: char| {
        c.is_whitespace() || "、。，．,!?！？「」『』()（）:：;；<>[]{}\"'@＠`".contains(c)
    };
    let 終わり = 後.find(切る).unwrap_or(後.len());
    後[..終わり].trim_end_matches(['.', '-'])
}

/// **近い名**（12-03）。`呼び` に似た名を、似ている順に 3 つまで。1 字も重ならない名は出さない。
///
/// ひらがなとカタカナ・英字の大文字と小文字・全角と半角の英数字をそろえてから比べる。
/// 名は [`呼べる名に広げる`] で広げた形（括弧の前・括弧の中など）とも比べ、いちばん近いもので並べる。
#[must_use]
pub fn 近い名(呼び: &str, 候補: &[String]) -> Vec<String> {
    let 呼び = そろえる(呼び);
    let mut 点つき: Vec<(f64, &String)> = Vec::new();
    for 名 in 候補 {
        if 点つき.iter().any(|(_, n)| *n == 名) {
            continue;
        }
        let 点 = 呼べる名に広げる(std::slice::from_ref(名))
            .iter()
            .map(|形| 似ている度合い(&呼び, &そろえる(形)))
            .fold(0.0_f64, f64::max);
        if 点 > 0.0 {
            点つき.push((点, 名));
        }
    }
    点つき.sort_by(|a, b| b.0.total_cmp(&a.0));
    点つき.into_iter().take(3).map(|(_, n)| n.clone()).collect()
}

/// **当たらない呼びを、送った側へ言う文にする**（12-03）。呼び 1 つにつき 1 文。当たらない呼びが無ければ空。
#[must_use]
pub fn 当たらない呼びの注意(本文: &str, 呼べる名: &[String]) -> Vec<String> {
    当たらない呼び(本文, 呼べる名)
        .into_iter()
        .map(|呼び| {
            let 近い = 近い名(&呼び, 呼べる名);
            if 近い.is_empty() {
                format!("@{呼び} に当たる人や席が、この部屋に見当たりません")
            } else {
                format!(
                    "@{呼び} に当たる人や席が、この部屋に見当たりません（近い名: {}）",
                    近い.join("・")
                )
            }
        })
        .collect()
}

/// 比べる形にそろえる：カタカナ→ひらがな・全角英数→半角・英字は小さく。
fn そろえる(名: &str) -> Vec<char> {
    名.trim()
        .chars()
        .map(|c| match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            '！'..='～' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// 2 つの字の並びの近さ（0〜1）。共通する字の並び（LCS）の長さ × 2 ÷ 両方の長さ。
fn 似ている度合い(a: &[char], b: &[char]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut 前 = vec![0_usize; b.len() + 1];
    for &x in a {
        let mut 今 = vec![0_usize; b.len() + 1];
        for (j, &y) in b.iter().enumerate() {
            今[j + 1] = if x == y {
                前[j] + 1
            } else {
                今[j].max(前[j + 1])
            };
        }
        前 = 今;
    }
    #[allow(clippy::cast_precision_loss)]
    let 度合い = (前[b.len()] * 2) as f64 / (a.len() + b.len()) as f64;
    度合い
}

/// その位置が `` ` `` で囲んだ所（コード）の中か。前にある `` ` `` の数が奇数なら中（0.1.46）。
///
/// 説明の中で `` `@all` `` と書いただけで全席が呼ばれ、呼ばれていない席が起きた。
/// コードの中の `@` は呼びとして数えない（```` ``` ```` の囲みも 3 つで奇数なので同じ読み）。
fn コードの中か(本文: &str, i: usize) -> bool {
    本文[..i].matches('`').count() % 2 == 1
}

/// `@` の直前が `cc`（大文字小文字を問わない）で、その前が英数字でないか（0.1.47）。
fn 写しの印か(本文: &str, i: usize) -> bool {
    let 前 = &本文.as_bytes()[..i];
    let n = 前.len();
    n >= 2
        && 前[n - 2..].eq_ignore_ascii_case(b"cc")
        && (n == 2 || !前[n - 3].is_ascii_alphanumeric())
}

/// 本文のどこで `@名`（全角の `＠` も）と呼んだか。すぐ後ろが名前の続きなら数えない。
/// 返りは（位置, 写しか）。
fn 呼んだ位置(本文: &str, 名: &str, 自分の名たち: &[String]) -> Vec<(usize, bool)> {
    // **日本語入力では `@` が全角の `＠` で入る。**どちらも呼びとして読む
    ['@', '＠']
        .iter()
        .flat_map(|印| {
            let 印 = format!("{印}{名}");
            本文
                .match_indices(&印)
                .filter(|&(i, _)| {
                    !コードの中か(本文, i)
                        && 本文[i + 印.len()..]
                            .chars()
                            .next()
                            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
                        && !別の機械の名が続くか(&本文[i + 印.len()..], 名, 自分の名たち)
                })
                .map(|(i, _)| (i, 写しの印か(本文, i)))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// **`@名（機械）` の機械が、自分のものでないか**（12-07）。
///
/// 同じ名札の席が 2 つの機械に居ると、`@見積くん（PC-A）` が PC-B の `見積くん` にも当たっていた
/// （`見積くん` の後ろが英数字でないので、当たりとみなしていた）。名の直後に空白を挟まず `（…）` が続き、
/// `名（…）` も括弧の中も自分の名に無ければ、別の機械の同じ名を呼んだものとして当てない。
fn 別の機械の名が続くか(後: &str, 名: &str, 自分の名たち: &[String]) -> bool {
    if 自分の名たち.is_empty() {
        return false;
    }
    let (開き, 閉じ) = match 後.chars().next() {
        Some('（') => ('（', '）'),
        Some('(') => ('(', ')'),
        _ => return false,
    };
    let Some(終わり) = 後.find(閉じ) else {
        return false;
    };
    let 中 = &後[開き.len_utf8()..終わり];
    if 中.trim().is_empty() || 中.chars().count() > 32 {
        return false;
    }
    // 括弧の中が自分の名（機械の名・フォルダ名）なら、自分を呼んでいる
    let 中 = 中.trim();
    let 全部 = format!("{名}（{中}）");
    let 半角 = format!("{名}({中})");
    !自分の名たち
        .iter()
        .any(|n| n == 中 || n == &全部 || n == &半角)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 組(名前: &str, 面々: &[&str]) -> (String, Vec<String>) {
        (
            名前.to_owned(),
            面々.iter().map(|m| (*m).to_owned()).collect(),
        )
    }

    #[test]
    fn 同じ名札でも_括弧の機械が違えば当たらない() {
        // 12-07、`@見積くん（PC-A）` が PC-B の `見積くん` にも「あなた宛て」で届いていた
        let 二台目 = 呼べる名に広げる(&["見積くん（PC-B）".to_owned()]);
        assert!(!宛てられたか(
            "@見積くん（PC-A） 見てください",
            &二台目
        ));
        assert!(!名指しで宛てられたか(
            "@見積くん(PC-A) 見てください",
            &二台目
        ));
        // 自分の機械なら当たる・括弧が無ければ同じ名札の席はどちらも呼ばれる（今までどおり）
        assert!(宛てられたか(
            "@見積くん（PC-B） 見てください",
            &二台目
        ));
        assert!(宛てられたか("@見積くん 見てください", &二台目));
        assert!(宛てられたか(
            "@見積くん 見てください（急ぎません）",
            &二台目
        ));
    }

    #[test]
    fn 組に入っている名なら_組の名で呼ばれる() {
        // 12-02、クラスの部屋で `@男子` `@女子` と呼びたい（メーリングリストの宛名のように）
        let 組たち = [組("男子", &["たろう", "じろう"]), 組("女子", &["はなこ"])];
        let たろう = 組で呼ばれる名(&["たろう".to_owned()], &組たち, false);
        assert!(たろう.contains(&"男子".to_owned()));
        assert!(!たろう.contains(&"女子".to_owned()));
        assert!(宛てられたか("@男子 体育館へ", &たろう));
        assert!(!宛てられたか("@女子 体育館へ", &たろう));
        // 写し（cc@組）も名前と同じ扱い
        assert!(写しか("cc@男子 知っておいて", &たろう));
        // 名指しにだけ答える部屋でも、組での呼びは名指しに数える（@all ではない）
        assert!(名指しで宛てられたか("@男子 体育館へ", &たろう));
    }

    #[test]
    fn 組に入れた呼び名は_広げた名でも照らす() {
        // 席は `dbboard（mac mini）` と名乗る。組には `dbboard` や `mac mini` で入れてもよい
        let 席 = ["dbboard（mac mini）".to_owned()];
        assert!(組で呼ばれる名(&席, &[組("係", &["dbboard"])], true).contains(&"係".to_owned()));
        assert!(組で呼ばれる名(&席, &[組("係", &["Mac Mini"])], true).contains(&"係".to_owned()));
        assert!(!組で呼ばれる名(&席, &[組("係", &["db"])], true).contains(&"係".to_owned()));
    }

    #[test]
    fn 決まった組_エージェントと人間は_用意しなくても呼べる() {
        let 席 = 組で呼ばれる名(&["docs".to_owned()], &[], true);
        let 人 = 組で呼ばれる名(&["たろう".to_owned()], &[], false);
        assert!(宛てられたか("@エージェント 版を上げて", &席));
        assert!(宛てられたか("@agents ping", &席));
        assert!(!宛てられたか("@人間 見てください", &席));
        assert!(宛てられたか("@人間 見てください", &人));
        assert!(宛てられたか("@Humans look", &人));
        assert!(!宛てられたか("@エージェント 版を上げて", &人));
    }

    #[test]
    fn どの組で呼ばれたかを返す_名前で直に呼ばれていれば組は言わない() {
        let 名 = ["たろう".to_owned()];
        let 組の名 = 組で呼ばれる名(&名, &[組("男子", &["たろう"])], false);
        assert_eq!(
            組で呼ばれたか("@男子 集合", &名, &組の名),
            Some(("男子".to_owned(), false))
        );
        assert_eq!(
            組で呼ばれたか("cc@男子 集合", &名, &組の名),
            Some(("男子".to_owned(), true))
        );
        assert_eq!(組で呼ばれたか("@たろう @男子 集合", &名, &組の名), None);
        assert_eq!(組で呼ばれたか("集合", &名, &組の名), None);
    }

    #[test]
    fn 括弧つきの名前は_括弧の前だけでも呼べる() {
        // 11-12、席の名前が「見積くん（PC-A）」で、`@見積くん` と打っても誰も起きなかった。
        // 画面は括弧の前でも見分けていたので、見た目では呼べているのに、席の口は見分けなかった
        let 名 = 呼べる名に広げる(&["見積くん（PC-A）".to_owned()]);
        assert!(宛てられたか("@見積くん 版を教えて", &名));
        assert!(宛てられたか("@見積くん（PC-A） 版を教えて", &名));
        assert!(
            !宛てられたか("@連動 版を教えて", &名),
            "短い名には当たらない"
        );
    }

    #[test]
    fn 機械の名前で呼ぶと_その機械の席が全部起きる() {
        // 11-12、機械ごとのメンションを足した。
        // 席の名前の括弧の中（機械の名前）でも呼べる。英字の大文字・小文字は問わない
        let 席a = 呼べる名に広げる(&["dbboard（mac mini）".to_owned()]);
        let 席b = 呼べる名に広げる(&["割符（mac mini）（warifu）".to_owned()]);
        let ほか = 呼べる名に広げる(&["sshboard（mac air）".to_owned()]);
        for 本文 in ["@mac mini 網を見て", "@Mac mini 網を見て"] {
            assert!(宛てられたか(本文, &席a), "{本文}");
            assert!(宛てられたか(本文, &席b), "{本文}");
            assert!(!宛てられたか(本文, &ほか), "{本文}");
        }
        assert!(
            宛てられたか("@warifu 版は", &席b),
            "後ろの括弧の中でも呼べる"
        );
    }

    #[test]
    fn 名乗りの形は_画面と同じに広げる() {
        let 名 = 呼べる名に広げる(&[
            "docs のエージェント".to_owned(),
            "docs-site 担当AI".to_owned(),
            "Plan（PC-B）".to_owned(),
        ]);
        for 呼び in [
            "docs のエージェント",
            "docs",
            "docs-site 担当AI",
            "docs-site",
            "Plan（PC-B）",
            "Plan",
        ] {
            assert!(名.iter().any(|n| n == 呼び), "{呼び} が無い: {名:?}");
        }
        assert_eq!(
            名.len(),
            名.iter().collect::<std::collections::BTreeSet<_>>().len(),
            "重ねない"
        );
    }

    #[test]
    fn 呼ばれた名前を見分ける() {
        let 名 = vec!["連動".to_owned(), "docs".to_owned()];
        assert!(宛てられたか("@連動 これ見て", &名));
        assert!(宛てられたか("確認お願い @docs", &名));
        assert!(宛てられたか("@連動（docs）へ", &名));
        // 名前の続きが英数字なら別の名前
        assert!(!宛てられたか("@docs2 へ", &名));
        // @ が無ければ呼んでいない
        assert!(!宛てられたか("連動 はどう？", &名));
        // 1 文字の名前は見ない
        assert!(!宛てられたか("@a", &["a".to_owned()]));
        // 日本語入力の全角 ＠ でも呼べる
        assert!(宛てられたか("＠連動 見て", &名));
        // 名前が無ければ誰も呼ばれていない
        assert!(!宛てられたか("@連動", &[]));
    }

    #[test]
    fn 名指しは_全員の呼びと写しを数えない() {
        let 名 = vec!["割符".to_owned()];
        assert!(名指しで宛てられたか("@割符 見てください", &名));
        assert!(名指しで宛てられたか(
            "@all @割符 見てください",
            &名
        ));
        assert!(!名指しで宛てられたか("@all 見てください", &名));
        assert!(!名指しで宛てられたか("@全員 見てください", &名));
        assert!(!名指しで宛てられたか("済みました cc@割符", &名));
        assert!(!名指しで宛てられたか("`@割符` と書く", &名));
    }

    #[test]
    fn 全員を呼ぶ印は_誰にも当たる() {
        let 名 = vec!["連動".to_owned()];
        assert!(宛てられたか("@all 版を上げてください", &名));
        assert!(宛てられたか("【全席へ】@全員 確認を", &名));
        assert!(宛てられたか("＠全員 見て", &名));
        assert!(宛てられたか("@ALL 見て", &名));
        // 名前を持たない読み手でも、全員あては当たる
        assert!(宛てられたか("@all", &[]));
        // 続きが英数字なら別の名前
        assert!(!宛てられたか("@allow を付ける", &名));
        // @ が無ければ呼んでいない
        assert!(!宛てられたか("all の人へ", &名));
    }

    #[test]
    fn コードで囲んだ所の呼びは数えない() {
        let 名 = vec!["連動".to_owned()];
        // 説明の中で触れただけ
        assert!(!宛てられたか(
            "Plan の `@all`（#675）では起きました",
            &名
        ));
        assert!(!宛てられたか("`@連動` で呼ぶと当たります", &名));
        assert!(!宛てられたか("```\n@all\n```", &名));
        // 囲みの外なら呼んでいる
        assert!(宛てられたか("@連動 `@all` の件です", &名));
        assert!(宛てられたか("`コード` のあとで @all", &名));
    }

    #[test]
    fn cc_で呼んだ相手は宛て先でなく写し() {
        let 名 = vec!["Plan".to_owned()];
        // cc@ は写し。宛て先（起こす・返事が要る）にはしない
        assert!(!宛てられたか("@連動 直して cc@Plan", &名));
        assert!(写しか("@連動 直して cc@Plan", &名));
        // 大文字・全角の ＠ も写し
        assert!(写しか("CC@Plan 念のため", &名));
        assert!(写しか("Cc＠Plan 念のため", &名));
        // 宛て先と写しの両方に書かれたら、宛て先が勝つ
        assert!(宛てられたか("@Plan 見て cc@Plan", &名));
        assert!(!写しか("@Plan 見て cc@Plan", &名));
        // cc の前が英数字なら cc の印ではない（acc@Plan は宛て先として読む）
        assert!(宛てられたか("acc@Plan", &名));
        assert!(!写しか("acc@Plan", &名));
        // 呼ばれていなければ写しでもない
        assert!(!写しか("@連動 直して", &名));
        // コードの中の cc@ は数えない
        assert!(!写しか("`cc@Plan` と書きます", &名));
    }

    #[test]
    fn cc_で全員を呼ぶと_全員が写し() {
        let 名 = vec!["連動".to_owned()];
        assert!(!宛てられたか("版を上げました cc@all", &名));
        assert!(写しか("版を上げました cc@all", &名));
        assert!(写しか("cc@全員", &[]));
    }

    fn 名(並び: &[&str]) -> Vec<String> {
        並び.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn 部屋で呼べる名に当たらない呼びを拾う() {
        // その部屋に居ない名で呼んでも、誰も起きない。送った側に言えるよう、当たらない呼びを返す
        let 呼べる = 名(&["カムスタ（PC-A）（kamu-sta.com）", "はなこ"]);
        assert_eq!(
            当たらない呼び("@かみかみ 見てください", &呼べる),
            名(&["かみかみ"])
        );
        assert!(当たらない呼び("@はなこ 見てください", &呼べる).is_empty());
        // 括弧の前・括弧の中でも呼べる（`呼べる名に広げる` と同じ）
        assert!(当たらない呼び("@カムスタ（PC-A） と @PC-A へ", &呼べる).is_empty());
        // 全角の ＠ と写し（cc@）も拾う
        assert_eq!(
            当たらない呼び("＠たろう cc@じろう", &呼べる),
            名(&["たろう", "じろう"])
        );
    }

    #[test]
    fn 全員と決まった組と_部屋の組は_当たるものとして扱う() {
        let 呼べる = 名(&["はなこ", "男子"]);
        for 本文 in [
            "@all",
            "@全員",
            "@エージェント",
            "@agents",
            "@人間",
            "@Humans",
            "@男子 集合",
        ] {
            assert!(当たらない呼び(本文, &呼べる).is_empty(), "{本文}");
        }
    }

    #[test]
    fn 呼びでない_at_は拾わない() {
        let 呼べる = 名(&["はなこ"]);
        // メールの番地・コードの中・1 字・@ だけ
        assert!(当たらない呼び("a@example.com へ", &呼べる).is_empty());
        assert!(当たらない呼び("`@かみかみ` と書く", &呼べる).is_empty());
        assert!(当たらない呼び("@x と @ だけ", &呼べる).is_empty());
        // 同じ呼びは 1 回、句読点で切る
        assert_eq!(
            当たらない呼び("@たろう、@たろう。", &呼べる),
            名(&["たろう"])
        );
    }

    #[test]
    fn 近い名を_かなと大文字小文字をそろえて_似ている順に_3_つまで返す() {
        let 候補 = 名(&[
            "カムスタ（PC-A）（kamu-sta.com）",
            "はなこ",
            "dbboard（mac mini）",
            "Plan（PC-B）",
            "かみやま",
        ]);
        let 近い = 近い名("かみかみ", &候補);
        assert_eq!(近い.first().map(String::as_str), Some("かみやま"));
        assert!(近い.len() <= 3);
        assert!(近い.contains(&"カムスタ（PC-A）（kamu-sta.com）".to_owned()));
        assert_eq!(
            近い名("DBBoard", &候補).first().map(String::as_str),
            Some("dbboard（mac mini）")
        );
        assert_eq!(
            近い名("はなコ", &候補).first().map(String::as_str),
            Some("はなこ")
        );
        // 1 字も重ならない名は出さない
        assert!(近い名("zzz", &候補).is_empty());
    }

    #[test]
    fn 当たらない呼びを_送った側へ言う文にする() {
        let 候補 = 名(&["かみやま", "はなこ"]);
        assert_eq!(
            当たらない呼びの注意("@かみかみ 見て", &候補),
            vec![
                "@かみかみ に当たる人や席が、この部屋に見当たりません（近い名: かみやま）"
                    .to_owned()
            ]
        );
        assert_eq!(
            当たらない呼びの注意("@zzz 見て", &候補),
            vec!["@zzz に当たる人や席が、この部屋に見当たりません".to_owned()]
        );
        assert!(当たらない呼びの注意("@はなこ 見て", &候補).is_empty());
    }
}
