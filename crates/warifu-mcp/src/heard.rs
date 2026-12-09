//! **どこまで聞いたか**を控える（内部の Issue 019）。
//!
//! **エージェントは落ちる。**`warifu agent` は繋ぎ直せるが（**D93**）、
//! **繋ぎ直した瞬間、溜めは空である**（溜めはこのプロセスの中にある）。
//! つまり**切れている間の言葉は、永久に届かない。しかも落ちたことが誰にも見えない。**
//!
//! 2026-09-12、この形で**33 分前に来ていた返事を見落とした。**
//!
//! **「どこから」は読み手が言う。**この機械（机）は「誰がどこまで読んだか」を
//! 覚えない —— 覚えると**既読を作ることになる**（**D94** で作らないと決めた）。
//! だから**控えるのはこちら側**である。

use std::path::{Path, PathBuf};

/// 名乗らないエージェントの控え先。
///
/// **名乗らない相手は机に着けない**（`desk.rs`）ので、ここは本来使われない。
/// それでも名前を持つのは、**書く先が無いことを理由に黙って落とさない**ため。
const 名無し: &str = "名乗りなし";

/// 控えを置く場所。**渡された「控えのフォルダ」の下**に置く。
///
/// # 口の親フォルダを使ってはいけない
///
/// 最初は「机（口）と同じフォルダの下」にしていた。**それは Unix のパスの形を
/// 前提にしていた** —— **Windows の名前付きパイプに、フォルダは無い。**
///
/// `gh issue 15`（2026-09-14・Windows の人が実測）——
/// `cargo test --workspace` が **7 件落ちた。**
/// 場所は `warifu_desk::在り処を決める` が組で返す（**D109**）。
///
/// **名乗りをそのままファイル名にしない** —— `..` や `/` が来ると、
/// 外へ書けてしまう。**英数と、日本語をそのまま通す以外は落とす。**
#[must_use]
pub fn 印の場所(控えのフォルダ: &Path, 名乗り: Option<&str>) -> PathBuf {
    let 名 = 名乗り.map_or_else(|| 名無し.to_owned(), 安全な名);
    控えのフォルダ.join("heard").join(名)
}

/// ファイル名にしてよい形へ直す。
fn 安全な名(名乗り: &str) -> String {
    let 直した: String = 名乗り
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c == '.' || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let 削った = 直した.trim();
    if 削った.is_empty() {
        名無し.to_owned()
    } else {
        削った.to_owned()
    }
}

/// 控えを読む。**読めなければ `None`**（初めて繋ぐときはこれ）。
///
/// **`None` を「どう扱うか」は呼ぶ側が決める**（`どこから決める`）——
/// ここは**読めたかどうかだけ**を返す。
#[must_use]
pub fn 印を読む(道: &Path) -> Option<u64> {
    let 文 = std::fs::read_to_string(道).ok()?;
    文.trim().parse().ok()
}

/// **どこから聞かせてもらうかを決める**（**#35**・2026-09-16）。
///
/// # なぜ要るか —— 印が無いと、永久に読めなかった
///
/// 印は**読めたときだけ**書く（`汲んで告げる`）。ところが ——
///
/// ```text
/// 印が無い → Listen は どこから=None → 机は過去を渡さない
///         → 汲めるものが無い → **印は書かれない** → 次も None → …
/// ```
///
/// **一度も読めていないエージェントは、永久に読めない。**
/// **2 日で 53 件のうち 1 件も読めなかった**のはこれ（#35）。
/// **画面には届いていた**ので、片方向に見えていた。
///
/// # D102 は守る
///
/// **「どこから」は読み手が言う。**机は押し付けない。
/// **初回だけ、読み手が「持っている分の頭から」と言う** ——
/// 繋いだばかりのエージェントは、**その部屋の話を知らないので、要るのが普通**である。
/// 2 回目以降は控えた印から続ける（**同じ行を二度渡さない**）。
#[must_use]
pub const fn どこから決める(印: Option<u64>) -> Option<u64> {
    match 印 {
        Some(まで) => Some(まで),
        // **0 より後**＝机が持っている全部。持っていなければ何も来ない
        None => Some(0),
    }
}

/// 控えを書く。**書けなくても会話は止めない。**
///
/// 控えが書けないのは困るが、**そのために会話を落とすほうが困る。**
/// 書けなかったことは呼び手へ返す（握り潰さない）。
pub fn 印を書く(道: &Path, まで: u64) -> std::io::Result<()> {
    if let Some(親) = 道.parent() {
        std::fs::create_dir_all(親)?;
    }
    std::fs::write(道, まで.to_string())
}

/// **印より後で、もう出した発言の番号**の控え（`heard/<名>` の隣の `heard/<名>.shown`・12-09）。
///
/// 量の上限で古い分を残すと、印は残した中でいちばん古いものの手前に置く（残しを次の口へ渡すため）。
/// すると次の口は、出した分もまた受け取る。選び方は新しい順なので、**同じ分を何度でも選び、
/// 残した古い分にいつまでも届かなかった**（呼ぶたびに口を立て直す席で、同じ 20 件が繰り返し返った）。
/// 出した番号を控えておき、次の口はそれを外してから選ぶ。
#[must_use]
pub fn 出した控えの場所(印の道: &Path) -> PathBuf {
    let mut 名 = 印の道.as_os_str().to_owned();
    名.push(".shown");
    PathBuf::from(名)
}

/// 出した番号を読む。**読めなければ空**（控えが無いのは、残しが無いということ）。
#[must_use]
pub fn 出したのを読む(道: &Path) -> std::collections::BTreeSet<u64> {
    std::fs::read_to_string(道)
        .map(|文| {
            文.split_whitespace()
                .filter_map(|一つ| 一つ.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// 出した番号を書く。**空なら控えを消す。**
pub fn 出したのを書く(
    道: &Path,
    番号: &std::collections::BTreeSet<u64>,
) -> std::io::Result<()> {
    if 番号.is_empty() {
        return match std::fs::remove_file(道) {
            Err(なぜ) if なぜ.kind() == std::io::ErrorKind::NotFound => Ok(()),
            それ以外 => それ以外,
        };
    }
    if let Some(親) = 道.parent() {
        std::fs::create_dir_all(親)?;
    }
    let 文: Vec<String> = 番号.iter().map(u64::to_string).collect();
    std::fs::write(道, 文.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 出した番号は書いて読め_空にすると控えが消える() {
        let 場所 = std::env::temp_dir().join(format!("warifu-heard-shown-{}", std::process::id()));
        let 道 = 出した控えの場所(&印の場所(&場所, Some("docs")));
        assert_eq!(道, 場所.join("heard").join("docs.shown"));
        let 番号: std::collections::BTreeSet<u64> = [12, 30, 11].into_iter().collect();
        出したのを書く(&道, &番号).unwrap();
        assert_eq!(出したのを読む(&道), 番号);
        出したのを書く(&道, &std::collections::BTreeSet::new()).unwrap();
        assert!(!道.exists());
        assert!(出したのを読む(&道).is_empty());
        let _ = std::fs::remove_dir_all(&場所);
    }

    #[test]
    fn 渡されたフォルダの下に置く() {
        // **口の親フォルダを使わない**（`gh issue 15`）——
        // Windows の口はパイプの名前で、フォルダを持たない
        let 道 = 印の場所(Path::new("/tmp/warifu"), Some("docs"));
        assert_eq!(道, Path::new("/tmp/warifu/heard/docs"));
    }

    #[test]
    fn 名乗りに区切りが入っていても_外へ出ない() {
        // **`..` や `/` で机の外へ書かせない**
        let 道 = 印の場所(Path::new("/tmp/warifu"), Some("../../etc/passwd"));
        assert_eq!(道, Path::new("/tmp/warifu/heard/______etc_passwd"));
    }

    #[test]
    fn 名乗らない相手にも_置き場所はある() {
        let 道 = 印の場所(Path::new("/tmp/warifu"), None);
        assert_eq!(道, Path::new("/tmp/warifu/heard/名乗りなし"));
    }

    #[test]
    fn 空の名乗りも_名無しとして扱う() {
        let 道 = 印の場所(Path::new("/tmp/warifu"), Some("   "));
        assert_eq!(道, Path::new("/tmp/warifu/heard/名乗りなし"));
    }

    #[test]
    fn 書いて読み直せる() {
        let 所 = std::env::temp_dir().join(format!("warifu-heard-{}", std::process::id()));
        let 道 = 所.join("heard").join("docs");
        印を書く(&道, 42).expect("書ける");
        assert_eq!(印を読む(&道), Some(42));
        let _ = std::fs::remove_dir_all(&所);
    }

    #[test]
    fn まだ無いなら_新しい分だけ聞く() {
        // **初めてのエージェントに、頼まれてもいない過去を押し付けない**
        assert_eq!(印を読む(Path::new("/tmp/warifu-無い-控え")), None);
    }

    #[test]
    fn 読めない中身は_無いものとして扱う() {
        let 所 = std::env::temp_dir().join(format!("warifu-heard-x-{}", std::process::id()));
        let 道 = 所.join("heard").join("docs");
        印を書く(&道, 7).expect("書ける");
        std::fs::write(&道, "こわれている").expect("書ける");
        // **決めつけない。**数でなければ「無い」と同じ
        assert_eq!(印を読む(&道), None);
        let _ = std::fs::remove_dir_all(&所);
    }
}
