//! **この口が、入れ替わる前の古い版のまま動いていないか**（0.1.76）。
//!
//! 割符を更新すると、ファイルは新しくなる。だが、エージェントが前から立てていた `warifu mcp` は、
//! 立てたときの中身のまま動き続ける。新しい呼び方（`@エージェント`）を知らないので、
//! その呼び方で呼ばれても「あなた宛て」と見えず、起きなかった。動いている版は外から見えず、
//! 何週間も気づかれなかった。
//!
//! - 見比べる相手は、**この口の実行ファイルと同じ場所に、いま置いてあるもの**（`<exe> version`）。
//!   更新は同じ場所のファイルを入れ替えるので、入れ替わったかはそこを聞けば分かる
//! - 置いてあるほうが新しい（版の数が上・同じ数で commit が違う）ときだけ言う。
//!   読めない・古い・同じなら言わない（読めないものを古いと決めつけない）
//! - 聞くのは 5 分に 1 回まで。1 回の聞きは 5 秒で諦める
//! - エージェントへは、同じ食い違いを 1 回だけ言う（置いてある版が変われば、もう 1 回）。
//!   `about`・`room_status` には毎回出す

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 置いてあるものを聞き直す間。
const 聞き直す間: Duration = Duration::from_secs(300);

/// 1 回の聞きを待つ上限。
const 聞くのを待つ上限: Duration = Duration::from_secs(5);

/// `warifu version` の出力から、版の語（`0.1.74+1e5bfc9`）を拾う。
fn 版の語(出たもの: &str) -> Option<&str> {
    出たもの
        .split_whitespace()
        .find(|語| 語.chars().next().is_some_and(|c| c.is_ascii_digit()))
}

/// **置いてあるほうが新しいなら、エージェントへ言う 1 行**（純粋）。
///
/// 版の数が上か、同じ数で語（commit）が違うときだけ。読めない・古い・同じなら `None`。
#[must_use]
pub fn 古いままの一行(
    自分の版: &str, 置いてあるものの出力: &str
) -> Option<String> {
    let 置いてある = 版の語(置いてあるものの出力)?;
    if 置いてある == 自分の版 {
        return None;
    }
    let そちら = warifu_desk::on_path::版を読む(置いてある)?;
    let こちら = warifu_desk::on_path::版を読む(自分の版)?;
    if そちら < こちら {
        return None;
    }
    Some(format!(
        "この割符の口は {自分の版} のまま動いています（入っている割符は {置いてある}）。\
         新しい呼び方（@エージェント など）や直しが、この口には届きません。\
         人に、このエージェントの立ち上げ直しを頼んでください。"
    ))
}

/// **古いままの口なら、メールを送る前に止める訳**（純粋・0.1.77）。
///
/// メールは送ったら取り消せない。古い口は、新しい画面との受け渡し（問い合わせ・許しの欄）を
/// 知らないまま送ろうとして、送れないか、人の思った道と違う道で送る。なので送る前に止め、
/// 立ち上げ直しを頼ませる。食い違いが無い・読めないなら止めない。
#[must_use]
pub fn 送る前に止める(古いままの行: Option<&str>) -> Option<String> {
    let 行 = 古いままの行?;
    Some(format!(
        "メールは送っていません。{行}\
         メールは送ったら取り消せないので、古い口からは送りません。立ち上げ直したあとで、もう一度 mail_send を呼んでください。"
    ))
}

/// **言ったかを覚える**（純粋）。まだ言っていない 1 行なら返し、言ったと覚える。
#[derive(Debug, Default)]
pub struct 言った控え {
    言った: Option<String>,
}

impl 言った控え {
    /// 同じ 1 行は 2 度返さない。違う 1 行（置いてある版が変わった）は、もう 1 回返す。
    pub fn まだなら(&mut self, 行: Option<&str>) -> Option<String> {
        let 行 = 行?;
        if self.言った.as_deref() == Some(行) {
            return None;
        }
        self.言った = Some(行.to_owned());
        Some(行.to_owned())
    }
}

#[derive(Default)]
struct 見張り {
    聞いた時: Option<Instant>,
    行: Option<String>,
    頭で: 言った控え,
    知らせで: 言った控え,
}

static 見張る: Mutex<Option<見張り>> = Mutex::new(None);

/// 実行ファイルの場所。Linux で入れ替わったあとは ` (deleted)` が付くので外す。
///
/// **名前が `warifu` のときだけ**（試験の実行ファイルなど、ほかのものに `version` を渡して動かさない）。
fn この口の場所() -> Option<PathBuf> {
    let 道 = std::env::current_exe().ok()?;
    let 字 = 道.to_string_lossy();
    let 道 = match 字.strip_suffix(" (deleted)") {
        Some(元) => PathBuf::from(元),
        None => 道,
    };
    割符の実行ファイルか(&道).then_some(道)
}

/// 名前が `warifu`（Windows は `warifu.exe`）か（純粋）。
fn 割符の実行ファイルか(道: &Path) -> bool {
    道.file_stem().is_some_and(|名| 名 == "warifu")
}

/// `<道> version` の出力。動かない・遅いなら `None`。
pub async fn 置いてあるものに聞く(道: &Path) -> Option<String> {
    let mut 子 = tokio::process::Command::new(道);
    子.arg("version").kill_on_drop(true);
    let 出た = tokio::time::timeout(聞くのを待つ上限, 子.output())
        .await
        .ok()?
        .ok()?;
    Some(String::from_utf8_lossy(&出た.stdout).into_owned())
}

/// **いまの食い違いの 1 行**（5 分に 1 回まで聞き直す）。無ければ `None`。
pub async fn いまの行() -> Option<String> {
    {
        let 控え = 見張る
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(見) = 控え.as_ref()
            && 見.聞いた時.is_some_and(|t| t.elapsed() < 聞き直す間)
        {
            return 見.行.clone();
        }
    }
    let 出た = match この口の場所() {
        Some(道) => 置いてあるものに聞く(&道).await,
        None => None,
    };
    let 行 = 出た.and_then(|o| 古いままの一行(crate::建てた版, &o));
    let mut 控え = 見張る
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let 見 = 控え.get_or_insert_with(見張り::default);
    見.聞いた時 = Some(Instant::now());
    見.行.clone_from(&行);
    行
}

/// `chat_read` / `chat_wait` の頭に置く分（まだ言っていなければ・末尾に改行 2 つ）。
pub async fn 頭の分() -> String {
    let 行 = いまの行().await;
    let mut 控え = 見張る
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    控え
        .get_or_insert_with(見張り::default)
        .頭で
        .まだなら(行.as_deref())
        .map(|行| format!("{行}\n\n"))
        .unwrap_or_default()
}

/// 起こす知らせで言う分（まだ言っていなければ）。
pub async fn 知らせの分() -> Option<String> {
    let 行 = いまの行().await;
    let mut 控え = 見張る
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    控え
        .get_or_insert_with(見張り::default)
        .知らせで
        .まだなら(行.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 置いてあるほうが新しい版なら_言う() {
        let 行 = 古いままの一行("0.1.62+e565d21", "warifu 0.1.74+1e5bfc9\n").expect("言う");
        assert!(行.contains("0.1.62+e565d21 のまま"), "{行}");
        assert!(行.contains("入っている割符は 0.1.74+1e5bfc9"), "{行}");
        assert!(行.contains("@エージェント"), "{行}");
        assert!(行.contains("立ち上げ直し"), "{行}");
    }

    #[test]
    fn 同じ版の数で_commit_が違えば言う() {
        assert!(古いままの一行("0.1.75+31ab88d", "warifu 0.1.75+decedcb").is_some());
    }

    #[test]
    fn 同じ_古い_読めないなら言わない() {
        assert_eq!(
            古いままの一行("0.1.75+31ab88d", "warifu 0.1.75+31ab88d"),
            None
        );
        assert_eq!(
            古いままの一行("0.1.75+31ab88d", "warifu 0.1.74+1e5bfc9"),
            None
        );
        assert_eq!(古いままの一行("0.1.75+31ab88d", ""), None);
        assert_eq!(古いままの一行("0.1.75+31ab88d", "知らない指定です"), None);
    }

    #[test]
    fn 同じ食い違いは_1_回だけ言い_変われば_もう_1_回() {
        let mut 控え = 言った控え::default();
        assert_eq!(控え.まだなら(None), None);
        assert!(控え.まだなら(Some("A")).is_some());
        assert_eq!(控え.まだなら(Some("A")), None, "同じ行は 2 度言わない");
        assert!(
            控え.まだなら(Some("B")).is_some(),
            "置いてある版が変われば言う"
        );
    }

    #[test]
    fn 古いままの口は_メールを送る前に止め_立ち上げ直しを言う() {
        let 行 = 古いままの一行("0.1.70+aaaaaaa", "warifu 0.1.76+bbbbbbb");
        let 訳 = 送る前に止める(行.as_deref()).expect("止める");
        assert!(訳.contains("送っていません"), "{訳}");
        assert!(訳.contains("0.1.70+aaaaaaa のまま"), "{訳}");
        assert!(訳.contains("立ち上げ直し"), "{訳}");
        // 食い違いが無い・読めないなら止めない（読めないものを古いと決めつけない）
        assert_eq!(送る前に止める(None), None);
    }

    #[test]
    fn 割符の実行ファイルにだけ聞く() {
        assert!(割符の実行ファイルか(Path::new(
            "/Users/a/.local/bin/warifu"
        )));
        assert!(割符の実行ファイルか(Path::new("C:/x/warifu.exe")));
        assert!(!割符の実行ファイルか(Path::new(
            "/x/target/debug/deps/smoke-6fb1c7c4"
        )));
        assert!(!割符の実行ファイルか(
            Path::new("/x/warifu-desktop")
        ));
    }

    #[tokio::test]
    async fn 置いてあるものに聞いて_出力を受け取る() {
        // 本物の入れ替えの代わりに、版を名乗るだけのファイルを置いて聞く
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let 場 = std::env::temp_dir().join(format!("warifu-stale-{}", std::process::id()));
            std::fs::create_dir_all(&場).unwrap();
            let 道 = 場.join("warifu");
            std::fs::write(&道, "#!/bin/sh\necho \"warifu 9.9.9+abcdef0\"\n").unwrap();
            std::fs::set_permissions(&道, std::fs::Permissions::from_mode(0o755)).unwrap();
            let 出た = 置いてあるものに聞く(&道).await.expect("動く");
            let 行 = 古いままの一行("0.1.62+e565d21", &出た).expect("言う");
            assert!(行.contains("9.9.9+abcdef0"), "{行}");
            let _ = std::fs::remove_dir_all(&場);
        }
    }
}
