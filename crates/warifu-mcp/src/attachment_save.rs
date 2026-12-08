//! **メールの添付をファイルに書き出す**（`inbox_save`）。
//!
//! 席は `inbox_open` の attachments 段で添付の名前と大きさを見られても、ファイルとして持てなかった。
//! 届いた見積書や請求書の PDF を手元に置けないので、使えなかった。
//!
//! # 名前を信じない
//!
//! 添付の名前は**送り手が自由に書ける文字列**である（`../../.ssh/authorized_keys` も書ける）。
//! 名前の検めは `warifu-quarantine` の [`warifu_quarantine::inspect`] 1 か所に寄せる
//! （道の成分・`..`・表示を裏返す文字・制御文字を落とし、隠しファイルにしない）。
//! ここでもう一度、書く先がフォルダの直下かを確かめる。
//!
//! # 上書きしない
//!
//! 既に同じ名前があれば `名 (2).拡張子`・`名 (3).拡張子` … と番号を足す。
//! 書くときは `create_new` で開くので、確かめてから書くまでの間に置かれたファイルも消さない。
//! 書く先がシンボリックリンクなら、`create_new` は既にあるものとして断る（リンクの先へ書かない）。
//!
//! # フォルダは作らない
//!
//! 書く先のフォルダは既にあるものだけ。無いフォルダを作ると、届いた文字に乗せられた席が
//! 思わぬ所に置き場を作れてしまう。

use std::io::Write as _;
use std::path::{Path, PathBuf};

use warifu_quarantine::{Incoming, Reason, Verdict};
use warifu_read::Attachment;

use crate::tools::ToolError;

/// 番号を足して探す上限。ここまで埋まっていたら断る（同じ名前が千もあるのは様子がおかしい）。
const 番号の上限: u32 = 1000;

fn 断る(訳: impl Into<String>) -> ToolError {
    ToolError::BadArgs(訳.into())
}

/// **書き出す添付を選ぶ。**`name` が無ければ、添付が 1 つのときだけそれを選ぶ。
///
/// `name` は届いた名前そのままで探し、無ければ検めたあとの名前でも探す
/// （`inbox_open` の名前と、書き出した名前のどちらを渡されても当たるように）。
///
/// # Errors
/// 添付が無い・`name` が無くて添付が 2 つ以上ある・その名前の添付が無いとき。断りに名前を並べる。
pub fn 選ぶ<'a>(
    添付: &'a [Attachment], name: Option<&str>
) -> Result<&'a Attachment, ToolError> {
    if 添付.is_empty() {
        return Err(断る("この通には添付がありません"));
    }
    let 並び = || {
        添付
            .iter()
            .map(|a| format!("「{}」", a.name()))
            .collect::<Vec<_>>()
            .join("・")
    };
    let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) else {
        if let [一つ] = 添付 {
            return Ok(一つ);
        }
        return Err(断る(format!(
            "添付が {} つあります。name にどれかの名前を書いてください: {}",
            添付.len(),
            並び()
        )));
    };
    if let Some(a) = 添付.iter().find(|a| a.name() == name) {
        return Ok(a);
    }
    添付
        .iter()
        .find(|a| 安全な名(a.name()).0 == name)
        .ok_or_else(|| {
            断る(format!(
                "「{name}」という添付はありません。この通の添付: {}",
                並び()
            ))
        })
}

/// **置くときの名前**と、検めて気づいたこと。`warifu-quarantine` の検めをそのまま使う。
///
/// 大きさはここでは見ない（中身はもう手元にあり、書くかどうかは名前で決める）。
#[must_use]
pub fn 安全な名(元: &str) -> (String, Vec<Reason>) {
    match warifu_quarantine::inspect(&Incoming::new(元, Vec::new())) {
        Verdict::Hold { safe_name, reasons } => (safe_name, reasons),
        // 中身を空で渡しているので大きさでは断られない。知らない判断が来たら、名前を使わない
        _ => ("no-name".to_owned(), Vec::new()),
    }
}

/// `名` に番号を足す。`見積.pdf` → `見積 (2).pdf`。拡張子が無ければ末尾に足す。
#[must_use]
pub fn 番号を足す(名: &str, 番号: u32) -> String {
    match 名.rsplit_once('.') {
        Some((語幹, 拡張子)) if !語幹.is_empty() => format!("{語幹} ({番号}).{拡張子}"),
        _ => format!("{名} ({番号})"),
    }
}

/// 書く先のフォルダを決める。`dir` が無ければ家の `Downloads`。
///
/// `~/` で始まれば家から数え、相対パスはこの口を立ち上げた場所から数える。
/// **既にあるフォルダだけ**を通し、実体のパス（シンボリックリンクを解いた絶対パス）で返す。
///
/// # Errors
/// 家が分からない・フォルダが無い・フォルダでないとき。
pub fn フォルダを決める(
    dir: Option<&str>,
    家: Option<&Path>,
) -> Result<PathBuf, ToolError> {
    let 家が要る = || {
        家.map(Path::to_path_buf).ok_or_else(|| {
            断る("家のフォルダ（HOME / USERPROFILE）が分かりません。dir に書く先のフォルダを書いてください")
        })
    };
    let 道 = match dir.map(str::trim).filter(|d| !d.is_empty()) {
        None => 家が要る()?.join("Downloads"),
        Some("~") => 家が要る()?,
        Some(d) => match d.strip_prefix("~/") {
            Some(残り) => 家が要る()?.join(残り),
            None => PathBuf::from(d),
        },
    };
    let 様子 = std::fs::metadata(&道).map_err(|_| {
        断る(format!(
            "書く先のフォルダがありません（{}）。既にあるフォルダを dir に書いてください（フォルダは作りません）",
            道.display()
        ))
    })?;
    if !様子.is_dir() {
        return Err(断る(format!(
            "書く先がフォルダではありません（{}）",
            道.display()
        )));
    }
    道.canonicalize()
        .map_err(|e| 断る(format!("書く先を確かめられません（{}: {e}）", 道.display())))
}

/// 書き出した結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 書いた {
    /// 書いたファイルの絶対パス。
    pub 道: PathBuf,
    /// 書いたバイト数。
    pub バイト: usize,
    /// 置くときの名前（番号を足す前）。
    pub 置く名: String,
    /// 同じ名前が既にあったので番号を足したか。
    pub 番号を足した: bool,
    /// 名前を検めて気づいたこと。
    pub 気づき: Vec<Reason>,
}

/// **書き出す。**`フォルダ` の直下へ、上書きせずに書く。
///
/// # Errors
/// 名前が直下を指さない・番号を足しても空きが無い・書けないとき。
pub fn 書き出す(
    フォルダ: &Path, 元の名: &str, 中身: &[u8]
) -> Result<書いた, ToolError> {
    let (置く名, 気づき) = 安全な名(元の名);
    // 検めのあとでも、直下の 1 つの名前であることを確かめる（二重に守る）
    if 置く名.contains(['/', '\\']) || matches!(置く名.as_str(), "" | "." | "..") {
        return Err(断る(format!(
            "添付の名前をファイル名にできません（{元の名}）"
        )));
    }
    for 番号 in 1..=番号の上限 {
        let 名 = if 番号 == 1 {
            置く名.clone()
        } else {
            番号を足す(&置く名, 番号)
        };
        let 道 = フォルダ.join(&名);
        if 道.parent() != Some(フォルダ) {
            return Err(断る(format!(
                "添付の名前をファイル名にできません（{元の名}）"
            )));
        }
        let 開いた = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&道);
        let mut f = match 開いた {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(断る(format!("書けません（{}: {e}）", 道.display()))),
        };
        f.write_all(中身)
            .map_err(|e| 断る(format!("書けません（{}: {e}）", 道.display())))?;
        return Ok(書いた {
            道,
            バイト: 中身.len(),
            置く名,
            番号を足した: 番号 > 1,
            気づき,
        });
    }
    Err(断る(format!(
        "「{置く名}」は番号を {番号の上限} まで足しても空きがありません（{}）",
        フォルダ.display()
    )))
}

/// 気づいたことを、席が読める 1 文にする。
fn 気づきの言い方(r: Reason) -> &'static str {
    match r {
        Reason::PathEscape => {
            "名前にフォルダの区切りか `..` が入っていたので、最後の部分だけを使いました"
        }
        Reason::BidiOverride => {
            "名前に表示の向きを変える文字が入っていたので、落としました（見た目と本当の拡張子が違うように細工されていた見込み）"
        }
        Reason::ControlChar => "名前に制御文字が入っていたので、落としました",
        Reason::DoubleExtension => "拡張子が 2 つ重なっています。最後の拡張子が本当の種類です",
        Reason::Executable => "開くと動く種類のファイルです。開く前に人に確かめてください",
        Reason::Hidden => "点で始まる名前だったので、頭に `_` を足しました（隠しファイルにしない）",
        Reason::Truncated => "名前が長すぎたので、拡張子を残して切りました",
        _ => "名前に気になる所がありました",
    }
}

/// **返りの文。**書いた絶対パスとバイト数、番号を足したこと・名前を変えたことを言う。
#[must_use]
pub fn 言い方(元の名: &str, 書いた: &書いた) -> String {
    let mut 行 = vec![format!(
        "添付「{元の名}」を書き出しました: {}（{} バイト）",
        書いた.道.display(),
        書いた.バイト
    )];
    if 書いた.番号を足した {
        let 名 = 書いた
            .道
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        行.push(format!(
            "同じ名前のファイル（{}）が既にあったので、「{名}」にしました。元のファイルは上書きしていません。",
            書いた.置く名
        ));
    } else if 書いた.置く名 != 元の名 {
        行.push(format!("名前は「{}」に変えて置きました。", 書いた.置く名));
    }
    for r in &書いた.気づき {
        行.push(format!("注意: {}。", 気づきの言い方(*r)));
    }
    行.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 試験ごとの空のフォルダ（実体のパス）。
    fn 場所(名: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "warifu-attachment-save-{}-{名}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("作れる");
        d.canonicalize().expect("実体がある")
    }

    fn 添付(名: &str) -> Attachment {
        Attachment::new(名, 名.as_bytes().to_vec())
    }

    #[test]
    fn 名前の道の成分と制御文字を落とし_フォルダの外を指させない() {
        assert_eq!(安全な名("../../.ssh/authorized_keys").0, "authorized_keys");
        assert_eq!(安全な名("..\\..\\boot.ini").0, "boot.ini");
        assert_eq!(安全な名("見積\u{0007}書.pdf").0, "見積書.pdf");
        assert_eq!(安全な名("photo\u{202E}gpj.exe").0, "photogpj.exe");
        // `..` は隠しファイルの扱いで頭に `_` が付き、ただの名前になる（親を指さない）
        assert_eq!(安全な名("..").0, "_..");
        assert_eq!(安全な名("/").0, "no-name");
        assert_eq!(安全な名(".bashrc").0, "_.bashrc");
        assert!(安全な名("../a.pdf").1.contains(&Reason::PathEscape));
    }

    #[test]
    fn 番号は語幹と拡張子の間に足す() {
        assert_eq!(番号を足す("見積.pdf", 2), "見積 (2).pdf");
        assert_eq!(番号を足す("a.tar.gz", 3), "a.tar (3).gz");
        assert_eq!(番号を足す("README", 2), "README (2)");
    }

    #[test]
    fn 既にあれば番号を足して書き_元は上書きしない() {
        let d = 場所("rename");
        std::fs::write(d.join("foo.pdf"), b"keep").expect("書ける");
        std::fs::write(d.join("foo (2).pdf"), b"keep2").expect("書ける");

        let 書いた = 書き出す(&d, "foo.pdf", b"new").expect("書ける");

        assert_eq!(書いた.道, d.join("foo (3).pdf"));
        assert!(書いた.番号を足した);
        assert_eq!(書いた.バイト, 3);
        assert_eq!(std::fs::read(d.join("foo.pdf")).expect("読める"), b"keep");
        assert_eq!(
            std::fs::read(d.join("foo (2).pdf")).expect("読める"),
            b"keep2"
        );
        assert_eq!(
            std::fs::read(d.join("foo (3).pdf")).expect("読める"),
            b"new"
        );
        let 文 = 言い方("foo.pdf", &書いた);
        assert!(
            文.contains("foo (3).pdf") && 文.contains("上書きしていません"),
            "{文}"
        );
    }

    #[test]
    fn 空いていればそのままの名前で書く() {
        let d = 場所("plain");
        let 書いた = 書き出す(&d, "請求書.pdf", b"%PDF").expect("書ける");
        assert_eq!(書いた.道, d.join("請求書.pdf"));
        assert!(!書いた.番号を足した);
        let 文 = 言い方("請求書.pdf", &書いた);
        assert!(!文.contains("上書き"), "{文}");
        assert!(文.contains("4 バイト"), "{文}");
    }

    #[test]
    fn 道を含む名前でも_フォルダの直下に書く() {
        let d = 場所("escape");
        let 書いた = 書き出す(&d, "../../escape.txt", b"x").expect("書ける");
        assert_eq!(書いた.道, d.join("escape.txt"));
        assert!(!d.parent().expect("親").join("escape.txt").exists());
        assert!(言い方("../../escape.txt", &書いた).contains("注意"));
    }

    #[cfg(unix)]
    #[test]
    fn 書く先がシンボリックリンクなら_リンクの先へ書かず番号を足す() {
        let d = 場所("link");
        let 外 = 場所("link-outside").join("target.pdf");
        std::fs::write(&外, b"keep").expect("書ける");
        std::os::unix::fs::symlink(&外, d.join("a.pdf")).expect("リンクを作れる");

        let 書いた = 書き出す(&d, "a.pdf", b"new").expect("書ける");

        assert_eq!(書いた.道, d.join("a (2).pdf"));
        assert_eq!(std::fs::read(&外).expect("読める"), b"keep");
    }

    #[test]
    fn 添付が1つなら名前を省ける() {
        let 並び = [添付("only.pdf")];
        assert_eq!(選ぶ(&並び, None).expect("選べる").name(), "only.pdf");
        assert_eq!(選ぶ(&並び, Some("  ")).expect("選べる").name(), "only.pdf");
    }

    #[test]
    fn 添付が2つ以上で名前が無ければ_名前を並べて断る() {
        let 並び = [添付("a.pdf"), 添付("b.xlsx")];
        let 断り = 選ぶ(&並び, None).expect_err("断る").to_string();
        assert!(断り.contains("a.pdf") && 断り.contains("b.xlsx"), "{断り}");
        assert_eq!(
            選ぶ(&並び, Some("b.xlsx")).expect("選べる").name(),
            "b.xlsx"
        );
    }

    #[test]
    fn 無い名前と_添付の無い通は断る() {
        let 並び = [添付("a.pdf")];
        let 断り = 選ぶ(&並び, Some("z.pdf")).expect_err("断る").to_string();
        assert!(断り.contains("z.pdf") && 断り.contains("a.pdf"), "{断り}");
        assert!(選ぶ(&[], None).is_err());
    }

    #[test]
    fn 検めたあとの名前でも選べる() {
        let 並び = [添付(".env")];
        assert_eq!(選ぶ(&並び, Some("_.env")).expect("選べる").name(), ".env");
    }

    #[test]
    fn 無いフォルダと_フォルダでないものは断り_作らない() {
        let d = 場所("dir");
        let 無い = d.join("nai");
        let 断り = フォルダを決める(Some(無い.to_str().expect("字")), None)
            .expect_err("断る")
            .to_string();
        assert!(断り.contains("フォルダがありません"), "{断り}");
        assert!(!無い.exists(), "フォルダを作ってしまいました");

        let ファイル = d.join("f.txt");
        std::fs::write(&ファイル, b"x").expect("書ける");
        assert!(フォルダを決める(Some(ファイル.to_str().expect("字")), None).is_err());

        assert_eq!(
            フォルダを決める(Some(d.to_str().expect("字")), None).expect("通る"),
            d
        );
    }

    #[test]
    fn 既定は家のダウンロードで_チルダは家から数える() {
        let 家 = 場所("home");
        std::fs::create_dir_all(家.join("Downloads")).expect("作れる");
        std::fs::create_dir_all(家.join("docs")).expect("作れる");
        assert_eq!(
            フォルダを決める(None, Some(&家)).expect("通る"),
            家.join("Downloads")
        );
        assert_eq!(
            フォルダを決める(Some("~/docs"), Some(&家)).expect("通る"),
            家.join("docs")
        );
        assert!(フォルダを決める(None, None).is_err());
    }
}
