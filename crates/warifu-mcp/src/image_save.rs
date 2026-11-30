//! **届いた画像をファイルに書き出す**（0.1.63・`chat_image` の `save_to`）。
//!
//! 席は `chat_image` で画像を見られても、ファイルとして持てなかった。差し替えに使う写真を受けても、
//! 手元に置けないので使えなかった。
//!
//! # 書く場所を疑う
//!
//! 中身は**ほかの機械から届いたもの**である。書く先は席が決めるが、席は届いた文字に乗せられうる。
//! だから**この口を立ち上げた場所（作業しているフォルダ）の中だけ**に書く。
//!
//! - `..` を含むパスは断る
//! - 絶対パスは、立ち上げた場所の中を指すときだけ通す
//! - 途中のフォルダがシンボリックリンクで外を指していたら断る（実体のパスで確かめる）
//! - 書く先そのものがシンボリックリンクなら、上書きを許していても断る
//! - 拡張子は画像のものだけ・届いた種類と合うものだけ（`.sh` などに画像の中身を書かない）
//! - 既にあるファイルは、`overwrite: true` が無ければ断る

use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

use crate::tools::ToolError;

/// 届いた種類（MIME）から、書く拡張子を決める。画像でなければ `None`。
#[must_use]
pub fn 種類の拡張子(種類: &str) -> Option<&'static str> {
    match 種類 {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/webp" => Some("webp"),
        "image/gif" => Some("gif"),
        _ => None,
    }
}

/// 拡張子が、その種類の画像のものか（大文字・小文字は問わない）。
fn 拡張子が合うか(拡張子: &str, 種類: &str) -> bool {
    let 拡張子 = 拡張子.to_ascii_lowercase();
    match 種類 {
        "image/png" => 拡張子 == "png",
        "image/jpeg" => 拡張子 == "jpg" || 拡張子 == "jpeg",
        "image/webp" => 拡張子 == "webp",
        "image/gif" => 拡張子 == "gif",
        _ => false,
    }
}

fn 断る(訳: impl Into<String>) -> ToolError {
    ToolError::BadArgs(訳.into())
}

/// **書く先を決める。**`基` は立ち上げた場所。まだ何も書かない（フォルダも作らない）。
///
/// `save_to` がフォルダ（既にあるフォルダか、末尾が `/`）なら、名前は `warifu-image-<id>.<拡張子>`。
///
/// # Errors
/// 空・`..` を含む・立ち上げた場所の外・画像でない拡張子・種類と合わない拡張子のとき。
pub fn 書く先を決める(
    基: &Path,
    save_to: &str,
    id: u64,
    種類: &str,
) -> Result<PathBuf, ToolError> {
    let save_to = save_to.trim();
    if save_to.is_empty() {
        return Err(断る(
            "save_to が空です。書く先のファイルかフォルダを渡してください",
        ));
    }
    let 拡張子 = 種類の拡張子(種類)
        .ok_or_else(|| 断る(format!("画像でない種類（{種類}）は書き出しません")))?;
    let 渡した = Path::new(save_to);
    if 渡した
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(断る(format!(
            "`..` を含むパスには書きません（{save_to}）。この口を立ち上げた場所の中を指してください"
        )));
    }
    let 道 = if 渡した.is_absolute() {
        渡した.to_path_buf()
    } else {
        基.join(渡した)
    };
    if !道.starts_with(基) {
        return Err(断る(format!(
            "この口を立ち上げた場所（{}）の外には書きません（{save_to}）",
            基.display()
        )));
    }
    let フォルダか = save_to.ends_with('/') || std::fs::metadata(&道).is_ok_and(|m| m.is_dir());
    if フォルダか {
        return Ok(道.join(format!("warifu-image-{id}.{拡張子}")));
    }
    let 付いた = 道.extension().and_then(|e| e.to_str()).unwrap_or_default();
    if !拡張子が合うか(付いた, 種類) {
        return Err(断る(format!(
            "拡張子が届いた画像の種類（{種類}）と合いません（{save_to}）。`.{拡張子}` で書いてください"
        )));
    }
    Ok(道)
}

/// いちばん深い「既にある」祖先の実体のパスが、`基` の実体の中か。
fn 実体が中か(基: &Path, 道: &Path) -> Result<bool, ToolError> {
    let 基の実体 = 基.canonicalize().map_err(|e| {
        断る(format!(
            "立ち上げた場所を確かめられません（{}: {e}）",
            基.display()
        ))
    })?;
    let mut 祖先 = 道.parent();
    while let Some(p) = 祖先 {
        if let Ok(実体) = p.canonicalize() {
            return Ok(実体.starts_with(&基の実体));
        }
        祖先 = p.parent();
    }
    Ok(false)
}

/// **書き出す。**決めた先へ、中身をそのまま書く。足りないフォルダは作る（立ち上げた場所の中だけ）。
///
/// 返りは書いたパス。
///
/// # Errors
/// [`書く先を決める`] が断るとき、途中がシンボリックリンクで外を指すとき、書く先がシンボリックリンクのとき、
/// 既にあって上書きを許していないとき、書けないとき。
pub fn 書き出す(
    基: &Path,
    save_to: &str,
    id: u64,
    種類: &str,
    中身: &[u8],
    上書き: bool,
) -> Result<PathBuf, ToolError> {
    let 道 = 書く先を決める(基, save_to, id, 種類)?;
    if !実体が中か(基, &道)? {
        return Err(断る(format!(
            "書く先の途中が、立ち上げた場所の外を指しています（シンボリックリンク）。書きません（{}）",
            道.display()
        )));
    }
    if let Ok(様子) = std::fs::symlink_metadata(&道) {
        if 様子.file_type().is_symlink() {
            return Err(断る(format!(
                "書く先がシンボリックリンクです。書きません（{}）",
                道.display()
            )));
        }
        if !上書き {
            return Err(断る(format!(
                "既にファイルがあります（{}）。上書きするなら overwrite: true を付けてください",
                道.display()
            )));
        }
        if !様子.is_file() {
            return Err(断る(format!(
                "ファイルでないものがあります（{}）",
                道.display()
            )));
        }
    }
    if let Some(親) = 道.parent() {
        std::fs::create_dir_all(親)
            .map_err(|e| 断る(format!("フォルダを作れません（{}: {e}）", 親.display())))?;
        // 作ったあとで、もう一度実体を確かめる（作る間に差し替えられていないか）
        if !実体が中か(基, &道)? {
            return Err(断る(
                "書く先の途中が、立ち上げた場所の外を指しています。書きません",
            ));
        }
    }
    let mut 開き方 = std::fs::OpenOptions::new();
    開き方.write(true);
    if 上書き {
        開き方.create(true).truncate(true);
    } else {
        開き方.create_new(true);
    }
    let mut f = 開き方
        .open(&道)
        .map_err(|e| 断る(format!("書けません（{}: {e}）", 道.display())))?;
    f.write_all(中身)
        .map_err(|e| 断る(format!("書けません（{}: {e}）", 道.display())))?;
    Ok(道)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 試験ごとの空のフォルダ（実体のパス）。
    fn 場所(名: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("warifu-image-save-{}-{名}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("作れる");
        d.canonicalize().expect("実体がある")
    }

    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3];

    #[test]
    fn ファイル名を渡せば_そこへ中身のまま書く() {
        let 基 = 場所("file");
        let 道 = 書き出す(&基, "cast.png", 7, "image/png", PNG, false).expect("書ける");
        assert_eq!(道, 基.join("cast.png"));
        assert_eq!(std::fs::read(&道).expect("読める"), PNG);
    }

    #[test]
    fn フォルダを渡せば_番号の名で書き_足りないフォルダは作る() {
        let 基 = 場所("dir");
        let 道 = 書き出す(&基, "photos/", 12, "image/jpeg", b"x", false).expect("書ける");
        assert_eq!(道, 基.join("photos/warifu-image-12.jpg"));
        assert!(道.is_file());
    }

    #[test]
    fn 既にあれば断り_overwriteで上書きする() {
        let 基 = 場所("over");
        書き出す(&基, "a.png", 1, "image/png", PNG, false).expect("1 回目");
        let 断り = 書き出す(&基, "a.png", 1, "image/png", b"new", false).expect_err("断る");
        assert!(断り.to_string().contains("overwrite"));
        書き出す(&基, "a.png", 1, "image/png", b"new", true).expect("上書き");
        assert_eq!(std::fs::read(基.join("a.png")).expect("読める"), b"new");
    }

    #[test]
    fn 親へ出るパスは断る() {
        let 基 = 場所("dotdot");
        let 断り = 書き出す(&基, "../x.png", 1, "image/png", PNG, false).expect_err("断る");
        assert!(断り.to_string().contains(".."));
        assert!(!基.parent().expect("親").join("x.png").exists());
    }

    #[test]
    fn 立ち上げた場所の外の絶対パスは断り_中なら通す() {
        let 基 = 場所("abs");
        let 外 = 場所("abs-outside").join("x.png");
        assert!(書き出す(&基, 外.to_str().expect("字"), 1, "image/png", PNG, false).is_err());
        assert!(!外.exists());
        let 中 = 基.join("in.png");
        書き出す(&基, 中.to_str().expect("字"), 1, "image/png", PNG, false).expect("中は書ける");
    }

    #[test]
    fn 画像でない拡張子や_種類と合わない拡張子は断る() {
        let 基 = 場所("ext");
        assert!(書き出す(&基, "run.sh", 1, "image/png", PNG, false).is_err());
        assert!(書き出す(&基, "a.jpg", 1, "image/png", PNG, false).is_err());
        assert!(書き出す(&基, "a.JPEG", 1, "image/jpeg", b"x", false).is_ok());
        assert!(書き出す(&基, "a.png", 1, "text/plain", b"x", false).is_err());
        assert!(!基.join("run.sh").exists());
    }

    #[cfg(unix)]
    #[test]
    fn 途中のフォルダが外を指すシンボリックリンクなら断る() {
        let 基 = 場所("link-dir");
        let 外 = 場所("link-dir-outside");
        std::os::unix::fs::symlink(&外, 基.join("out")).expect("リンクを作れる");
        let 断り = 書き出す(&基, "out/x.png", 1, "image/png", PNG, false).expect_err("断る");
        assert!(断り.to_string().contains("シンボリックリンク"));
        assert!(!外.join("x.png").exists());
    }

    #[cfg(unix)]
    #[test]
    fn 書く先がシンボリックリンクなら_上書きを許していても断る() {
        let 基 = 場所("link-file");
        let 外 = 場所("link-file-outside").join("target.png");
        std::fs::write(&外, b"keep").expect("書ける");
        std::os::unix::fs::symlink(&外, 基.join("a.png")).expect("リンクを作れる");
        assert!(書き出す(&基, "a.png", 1, "image/png", PNG, true).is_err());
        assert_eq!(std::fs::read(&外).expect("読める"), b"keep");
    }

    #[test]
    fn 空のsave_toは断る() {
        let 基 = 場所("empty");
        assert!(書き出す(&基, "  ", 1, "image/png", PNG, false).is_err());
    }
}
