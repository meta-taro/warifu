//! `warifu setup` —— **配る相手に、1 行で入れてもらう。**
//!
//! MCP の口は、使うフォルダごとに `.mcp.json` を書くこともできるが、
//! **リポジトリの数だけ書くことになり、不便である**（2026-09-08）。
//!
//! Claude Code には**利用者ごとの設定**（`--scope user`）があり、
//! そこへ入れれば**どのフォルダでも出る。**ここはその 1 行を代わりに打つ。
//!
//! # ここで守ること
//!
//! - **何を許すかを、入れる前に画面へ出す。**札を出すのは人である（**D56**）。
//!   黙って許可を増やさない
//! - **確かめてから入れる。**`--yes` を書いた人だけが飛ばせる（baseline §13）
//! - **`claude` が無ければ、手で書くものを出す。**代わりに何かを入れない

use std::process::Command;

/// 既定で許す動作。**会話と、自分のエージェントの名乗りだけ。**
///
/// 受信箱も予定表も既定では許さない —— **要る人が自分で足す。**
/// 「とりあえず全部許す」を配ると、それが既定として広まる。
///
/// `profile.write` を既定に入れたのは、**つながったエージェントが自分で名乗れると楽**
/// だからである（2026-09-08）。**書けるのは自分のエージェントだけ**で、
/// **名乗り（どこで動いているか）は変えられない** —— あれは立ち上げるときに人が決める。
const 既定で許す: &[&str] = &["chat.send", "chat.read", "profile.write"];

/// `warifu setup` の設定。
pub struct 設定 {
    /// 確かめずに入れるか。
    pub 確かめない: bool,
    /// 使い方を出すだけか（`--help`）。何も入れない。
    pub 使い方だけ: bool,
}

/// `warifu setup --help` が出す文。
pub const 使い方: &str = "使い方: warifu setup [--yes]

  Claude Code の席に、warifu の口（MCP）を登録します。
  Windows で画面の中のコマンド（…\\warifu\\cli\\warifu.exe）から打つと、画面の外
  （…\\warifu\\warifu.exe）へ写して、そちらを登録します（更新で古いまま残らないように）。

  --yes, -y   確かめずに入れる（y/N を聞かない）
  --help, -h  この使い方を出す";

/// **登録する引数**（`warifu` の後ろ）。もう入っていれば**今の引数をそのまま残す**（11-12）。
///
/// 入れ直しは実体の場所を替えるためのもので、名乗り（`--as`）や人が足した札を消すためではない。
/// 前は既定の札で作り直していて、入れ直すたびに `--as` と足した札が消えた。
/// 初めて入れるとき・今の引数が `warifu mcp` のものと読めないときは、既定の札で入れる。
/// （`claude mcp get` の `Args:` は空白で区切られているので、空白を含む名乗りは分かれて戻る）
#[must_use]
fn 入れる引数(いまの札: Option<&str>) -> Vec<String> {
    if let Some(いま) = いまの札 {
        let 並び: Vec<String> = いま.split_whitespace().map(str::to_owned).collect();
        if 並び.first().is_some_and(|a| a == "mcp") {
            return 並び;
        }
    }
    std::iter::once("mcp".to_owned())
        .chain(
            既定で許す
                .iter()
                .flat_map(|a| ["--allow".to_owned(), (*a).to_owned()]),
        )
        .collect()
}

/// 引数を読む。
pub fn 読む(args: &mut impl Iterator<Item = String>) -> Result<設定, String> {
    let mut 設 = 設定 {
        確かめない: false,
        使い方だけ: false,
    };
    for 一つ in args {
        match 一つ.as_str() {
            "--yes" | "-y" => 設.確かめない = true,
            "--help" | "-h" | "help" => 設.使い方だけ = true,
            他 => return Err(format!("知らない指定です: {他}")),
        }
    }
    Ok(設)
}

/// 入れる。
pub fn 入れる(設: &設定) -> Result<(), Box<dyn std::error::Error>> {
    if 設.使い方だけ {
        println!("{使い方}");
        return Ok(());
    }
    let 実体 = 登録する実体(std::env::current_exe()?)?;
    // **もう入っているなら、先に言う。**あとから 2 回目を尋ねない
    let いまの札 = すでに入っている();
    let 引数 = 入れる引数(いまの札.as_deref());
    if いまの札.is_some() {
        // **端末は Markdown を解釈しない。**`**` をそのまま出さない
        println!("warifu の口は、もう入っています。入れ直します。");
    } else {
        println!("warifu の口を、Claude Code の利用者ごとの設定へ入れます。");
    }
    println!();
    println!("  実体   {}", 実体.display());
    if let Some(古い) = &いまの札 {
        println!("  いまの札 {古い}");
        println!("  これから {} {}", 実体.display(), 引数.join(" "));
    } else {
        println!("  許す   {}", 既定で許す.join(" "));
    }
    println!();
    if いまの札.is_some() {
        // 入れ直しは実体の場所だけを替える。名乗りと札は今のまま（11-12）
        println!("いまの名乗りと札は、そのまま残します。替わるのは実体の場所だけです。");
    } else {
        println!("会話と、自分のエージェントの名乗り（プロフィール）だけを許します。");
        println!("受信箱も予定表も許しません（要るなら自分で足してください）。");
        println!(
            "名乗りで書けるのは自分のエージェントだけです。どこで動いているかは変えられません。"
        );
    }
    println!("入れたあと、Claude Code を立て直すと承認を聞かれます。");
    println!();

    if !設.確かめない && !尋ねる()? {
        println!("やめました。何も入れていません。");
        return Ok(());
    }

    if which_claude().is_none() {
        // **代わりに何かを入れない。**手で書くものを出して終わる
        eprintln!("`claude` が見つかりません。手で入れる場合はこれを打ってください:");
        eprintln!();
        let 引数: Vec<&str> = 引数.iter().map(String::as_str).collect();
        eprintln!(
            "  {}",
            手で打つ行(cfg!(windows), &実体.display().to_string(), &引数)
        );
        return Ok(());
    }

    // **入れ直すときは、先に外す。**`claude mcp add` は同じ名前があると断る ——
    // そのままだと**「入れ直せない」＝ 許す動作を増やせない**
    // （2026-09-08 に踏んだ。札を 1 つ足したのに、
    // 前に入れた人はいつまでも古い札のままになる）
    if いまの札.is_some() {
        let 消した = claude()
            .args(["mcp", "remove", "warifu", "--scope", "user"])
            .status()?;
        if !消した.success() {
            return Err("いまの設定を外せませんでした".into());
        }
    }

    let mut 命令 = claude();
    命令.args(["mcp", "add", "warifu", "--scope", "user", "--"]);
    命令.arg(&実体);
    命令.args(&引数);
    let 出た = 命令.status()?;
    if !出た.success() {
        return Err("`claude mcp add` が失敗しました".into());
    }
    println!();
    println!("入りました。Claude Code を立て直すと、どのフォルダでも warifu が出ます。");
    フォルダごとに残っていれば言う();
    Ok(())
}

/// **フォルダごとの設定に、画面の中のコマンドを指す warifu が残っていれば言う**（0.1.50・Windows）。
///
/// `setup` が書き換えるのは利用者ごとの設定だけで、フォルダごとの設定（`~/.claude.json` の `projects`）は
/// そちらが先に効く。画面の中を指したまま残ると、その席だけ更新で古い口のまま残る。
/// **人の設定ファイルは書き換えない**（Claude Code のもの）。場所と、外し方を言う。
fn フォルダごとに残っていれば言う() {
    let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) else {
        return;
    };
    let Ok(文) = std::fs::read_to_string(std::path::Path::new(&home).join(".claude.json")) else {
        return;
    };
    let Ok(設定) = serde_json::from_str::<serde_json::Value>(&文) else {
        return;
    };
    let 残り = 束の中を指すフォルダ(&設定);
    if 残り.is_empty() {
        return;
    }
    println!();
    println!(
        "フォルダごとの設定にも、画面の中のコマンドを指す warifu が残っています（そちらが先に効きます）:"
    );
    for フォルダ in &残り {
        println!("  {フォルダ}");
    }
    println!(
        "そのフォルダで `claude mcp remove warifu --scope local` を打つと、いま入れた設定が使われます。"
    );
}

/// フォルダごとの設定のうち、warifu の `command` が画面の中のコマンドを指しているフォルダ（純粋）。
#[must_use]
fn 束の中を指すフォルダ(設定: &serde_json::Value) -> Vec<String> {
    let Some(フォルダたち) = 設定.get("projects").and_then(serde_json::Value::as_object)
    else {
        return Vec::new();
    };
    フォルダたち
        .iter()
        .filter_map(|(フォルダ, 中)| {
            let 命令 = 中
                .get("mcpServers")?
                .get("warifu")?
                .get("command")?
                .as_str()?;
            // `\` 区切りでも `/` 区切りでも同じに読む（mac の試験でも Windows の道を読めるように）
            let 道 = std::path::PathBuf::from(命令.replace('\\', "/"));
            束の外の置き場所(&道, true).map(|_| フォルダ.clone())
        })
        .collect()
}

/// channels を受ける印（Claude Code の研究段階の機能）。**これを付けないと、届いた知らせは黙って捨てられる**
const 知らせを受ける印: &str = "--dangerously-load-development-channels";

/// `warifu claude` が `claude` に渡す引数（0.1.43・内部の Issue 030）。
///
/// 知らせ（`push.rs`）は、channels を付けて立ち上げたセッションにしか届かない。
/// **付け方が長く、付けずに立ち上げた席は、呼ばれても気づかなかった。**
/// 人が書いた引数は後ろへそのまま渡す。**印をもう書いていれば、二重に足さない。**
#[must_use]
pub fn claude_へ渡す引数(人の引数: &[String]) -> Vec<String> {
    let mut 引数 = Vec::new();
    if !人の引数.iter().any(|a| a == 知らせを受ける印) {
        引数.push(知らせを受ける印.to_owned());
        引数.push("server:warifu".to_owned());
    }
    引数.extend(人の引数.iter().cloned());
    引数
}

/// `warifu claude [claude の引数…]` —— **割符の知らせを受ける形で Claude Code を立ち上げる。**
///
/// 口（`warifu setup`）が入っていなければ、先に入れるよう言って止める。
pub fn claude_を立ち上げる(
    args: &mut impl Iterator<Item = String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let 人の引数: Vec<String> = args.collect();
    if which_claude().is_none() {
        return Err("`claude` が見つかりません。Claude Code を入れてから打ってください".into());
    }
    if すでに入っている().is_none() {
        return Err("warifu の口がまだ入っていません。先に `warifu setup` を打ってください".into());
    }
    let mut 命令 = claude();
    命令.args(claude_へ渡す引数(&人の引数));
    #[cfg(unix)]
    {
        // **この端末を Claude Code に明け渡す**（子として抱えると、Ctrl+C や終わり方が二重になる）
        use std::os::unix::process::CommandExt;
        Err(命令.exec().into())
    }
    #[cfg(not(unix))]
    {
        let 出た = 命令.status()?;
        if 出た.success() {
            Ok(())
        } else {
            Err(format!("claude が {出た} で終わりました").into())
        }
    }
}

/// すでに入っているか。入っていれば、**いま許してある札**を返す。
///
/// **入っているかどうかを、当てずっぽうで決めない。**`claude` に聞く。
fn すでに入っている() -> Option<String> {
    let 出た = claude().args(["mcp", "get", "warifu"]).output().ok()?;
    if !出た.status.success() {
        return None;
    }
    let 文 = String::from_utf8_lossy(&出た.stdout);
    // `Args: mcp --allow chat.send …` の行から札だけを拾う
    let 札 = 文.lines().find_map(|l| l.trim().strip_prefix("Args:"))?;
    Some(札.trim().to_owned())
}

/// `claude` を呼ぶ命令を作る。**`claude` はここでしか起こさない。**
fn claude() -> Command {
    let (頭, 前置き) = claude_の呼び方(cfg!(windows));
    let mut 命令 = Command::new(頭);
    命令.args(前置き);
    命令
}

/// `claude` をどう呼ぶか（頭と、その後ろに付ける前置き）。
///
/// **Windows では `cmd /c` 越しに呼ぶ**（2026-10-15）。
/// npm で入れた Claude Code は `claude.cmd` / `claude.ps1` で、`claude.exe` が無い。
/// `Command::new("claude")` は `.exe` しか探さないので、**入っているのに見つからなかった。**
/// `cmd` は `PATHEXT` で `.cmd` も探す（`.exe` の Claude Code もそのまま見つかる）。
fn claude_の呼び方(windows: bool) -> (&'static str, &'static [&'static str]) {
    if windows {
        ("cmd", &["/c", "claude"])
    } else {
        ("claude", &[])
    }
}

/// `claude` が見つからないときに、**人が手で打つ 1 行。**
///
/// **Windows では `cmd /c "…"` で包む**（2026-10-15）。PowerShell 5.1 から
/// `claude.ps1` を呼ぶと **`--` が食われ**、`--allow` を claude が自分の指定として読んで止まった。
fn 手で打つ行(windows: bool, 実体: &str, 引数: &[&str]) -> String {
    if !windows {
        return format!(
            "claude mcp add warifu --scope user -- {実体} {}",
            引数.join(" ")
        );
    }
    let 実体 = if 実体.contains(' ') {
        format!("\"{実体}\"")
    } else {
        実体.to_owned()
    };
    format!(
        "cmd /c \"claude mcp add warifu --scope user -- {実体} {}\"",
        引数.join(" ")
    )
}

/// **画面の束の中のコマンドを、席の口に登録しない**（11-10・Windows）。
///
/// Windows の画面は `%LOCALAPPDATA%\warifu\cli\warifu.exe` にコマンドを入れる。そこを席の口に登録すると、
/// 席が動いている間はその exe を使っているので、**画面の更新が書き換えられず、黙って古いまま残った**
/// （画面は 0.1.48、席の口は 0.1.46）。束の 1 つ上（`…\warifu\warifu.exe`）へ写して、そちらを登録する。
/// 画面はそこを「古い」と見つけ、［入れ替える］で名前を変えて退けてから置ける（0.1.46）。
fn 登録する実体(実体: std::path::PathBuf) -> std::io::Result<std::path::PathBuf> {
    let Some(写す先) = 束の外の置き場所(&実体, cfg!(windows)) else {
        return Ok(実体);
    };
    if 写す先.exists() {
        // 動いている席が使っていても、名前は変えられる（消せない）
        let 退け先 = 退け先_で(&写す先, |p| {
            !p.exists() || std::fs::remove_file(p).is_ok()
        });
        std::fs::rename(&写す先, &退け先)?;
    }
    std::fs::copy(&実体, &写す先)?;
    println!(
        "画面の中のコマンドではなく、写した {} を登録します（画面の更新を止めないため）。",
        写す先.display()
    );
    Ok(写す先)
}

/// 退ける先の名。`.old` が空いていなければ（前に退けたものを席がまだ使っていて消せなければ）、
/// `.old1`・`.old2`… と番号を付ける（0.1.50）。
///
/// 前は `.old` を消せないと名前を変えられずに止まり、束の外が古いまま残った
/// （`setup` を続けて 2 回打つと、1 回目の写しを席が使ったまま `.old` に居る）。
fn 退け先_で(
    写す先: &std::path::Path,
    空ける: impl Fn(&std::path::Path) -> bool,
) -> std::path::PathBuf {
    let 名 = 写す先
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let 先 = 写す先.with_file_name(format!("{名}.old"));
    if 空ける(&先) {
        return 先;
    }
    (1..100)
        .map(|n| 写す先.with_file_name(format!("{名}.old{n}")))
        .find(|p| 空ける(p))
        .unwrap_or(先)
}

/// [`登録する実体`] の判定（純粋）。束の中（`…\warifu\cli\warifu.exe`）なら写す先を返す。
fn 束の外の置き場所(実体: &std::path::Path, windows: bool) -> Option<std::path::PathBuf> {
    if !windows {
        return None;
    }
    let 束 = 実体.parent()?;
    let 名 = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase());
    if 名(束)?.as_str() != "cli" {
        return None;
    }
    let アプリ = 束.parent()?;
    if 名(アプリ)?.as_str() != "warifu" {
        return None;
    }
    Some(アプリ.join("warifu.exe"))
}

/// 人に尋ねる。**押していないものを押したことにしない。**
fn 尋ねる() -> std::io::Result<bool> {
    use std::io::{BufRead as _, Write as _};
    print!("入れてよいですか [y/N] ");
    std::io::stdout().flush()?;
    let mut 答え = String::new();
    std::io::stdin().lock().read_line(&mut 答え)?;
    Ok(matches!(答え.trim(), "y" | "Y" | "yes"))
}

fn which_claude() -> Option<()> {
    claude()
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()
        .filter(std::process::ExitStatus::success)
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn フォルダごとの設定に残る画面の中のコマンドを見つける() {
        let 設定 = serde_json::json!({
            "mcpServers": { "warifu": { "command": "C:\\Users\\x\\AppData\\Local\\warifu\\warifu.exe" } },
            "projects": {
                "C:/work/a": { "mcpServers": { "warifu": { "command": "C:\\Users\\x\\AppData\\Local\\warifu\\cli\\warifu.exe" } } },
                "C:/work/b": { "mcpServers": { "warifu": { "command": "C:/Users/x/AppData/Local/warifu/warifu.exe" } } },
                "C:/work/c": { "mcpServers": { "other": { "command": "C:/Users/x/AppData/Local/warifu/cli/warifu.exe" } } },
                "C:/work/d": {}
            }
        });
        assert_eq!(束の中を指すフォルダ(&設定), vec!["C:/work/a".to_owned()]);
        assert!(束の中を指すフォルダ(&serde_json::json!({})).is_empty());
    }

    #[test]
    fn 前に退けたものが使われていれば_番号を付けた名へ退ける() {
        let 先 = std::path::Path::new("C:/x/warifu/warifu.exe");
        assert_eq!(
            退け先_で(先, |_| true),
            std::path::PathBuf::from("C:/x/warifu/warifu.exe.old")
        );
        // .old と .old1 を席が使っていて消せない
        let 使用中 = |p: &std::path::Path| {
            let n = p.to_string_lossy();
            !(n.ends_with(".old") || n.ends_with(".old1"))
        };
        assert_eq!(
            退け先_で(先, 使用中),
            std::path::PathBuf::from("C:/x/warifu/warifu.exe.old2")
        );
    }

    #[test]
    fn help_は使い方を出すだけで_知らない指定にしない() {
        let 設 = 読む(&mut ["--help".to_owned()].into_iter()).expect("読める");
        assert!(設.使い方だけ);
        let 設 = 読む(&mut ["-y".to_owned()].into_iter()).expect("読める");
        assert!(設.確かめない && !設.使い方だけ);
        assert!(使い方.contains("--yes"));
    }

    #[test]
    fn 入れ直しても_今の名乗りと札を残す() {
        // 11-12、入れ直したら `--as` と人が足した札 5 本が消え、既定の 3 本だけになった
        let いま = "mcp --as Plan --allow chat.send --allow chat.read --allow profile.write --allow contacts.read --allow room.invite";
        assert_eq!(
            入れる引数(Some(いま)),
            いま.split(' ').map(str::to_owned).collect::<Vec<_>>()
        );
    }

    #[test]
    fn 初めてか_読めない札なら_既定の札で入れる() {
        let 既定 = vec![
            "mcp",
            "--allow",
            "chat.send",
            "--allow",
            "chat.read",
            "--allow",
            "profile.write",
        ];
        assert_eq!(入れる引数(None), 既定);
        assert_eq!(入れる引数(Some("")), 既定, "空");
        assert_eq!(
            入れる引数(Some("serve --port 1")),
            既定,
            "warifu mcp でない"
        );
    }

    #[test]
    fn windows_では画面の束の中のコマンドを_束の外へ写して登録する() {
        let 束の中 = std::path::Path::new("C:/Users/x/AppData/Local/warifu/cli/warifu.exe");
        assert_eq!(
            束の外の置き場所(束の中, true),
            Some(std::path::PathBuf::from(
                "C:/Users/x/AppData/Local/warifu/warifu.exe"
            ))
        );
        // 束の外・mac・別のフォルダの cli は触らない
        let 外 = std::path::Path::new("C:/Users/x/AppData/Local/warifu/warifu.exe");
        assert_eq!(束の外の置き場所(外, true), None);
        assert_eq!(束の外の置き場所(束の中, false), None);
        let 別 = std::path::Path::new("C:/tools/cli/warifu.exe");
        assert_eq!(束の外の置き場所(別, true), None);
    }

    // **Windows では `claude` を `cmd /c` 越しに呼ぶ**（2026-10-15）。
    //
    // npm で入れた Claude Code は `claude.cmd` / `claude.ps1` で、`claude.exe` が無い。
    // `Command::new("claude")` は `.exe` しか探さないので、**入っているのに「見つかりません」**になった。
    // 手で打つ 1 行も、PowerShell 5.1 から `.ps1` を呼ぶと **`--` が食われ**、
    // `--allow` を claude が自分の指定として読んで止まった。
    #[test]
    fn claude_には_知らせを受ける印を付けて_人の引数は後ろへ渡す() {
        let 人 = vec!["--resume".to_owned()];
        assert_eq!(
            claude_へ渡す引数(&人),
            [知らせを受ける印, "server:warifu", "--resume"]
        );
        assert_eq!(claude_へ渡す引数(&[]), [知らせを受ける印, "server:warifu"]);
    }

    #[test]
    fn 印をもう書いていれば_二重に足さない() {
        let 人 = vec![
            知らせを受ける印.to_owned(),
            "server:warifu,server:other".to_owned(),
        ];
        assert_eq!(claude_へ渡す引数(&人), 人);
    }

    #[test]
    fn windows_では_cmd_越しに呼ぶ() {
        let (頭, 前置き) = claude_の呼び方(true);
        assert_eq!(頭, "cmd");
        assert_eq!(前置き, ["/c", "claude"]);
    }

    #[test]
    fn ほかでは_claude_をそのまま呼ぶ() {
        let (頭, 前置き) = claude_の呼び方(false);
        assert_eq!(頭, "claude");
        assert!(前置き.is_empty());
    }

    #[test]
    fn windows_の手で打つ行は_cmd_で包む() {
        let 行 = 手で打つ行(
            true,
            r"C:\tools\warifu.exe",
            &["mcp", "--allow", "chat.send"],
        );
        assert_eq!(
            行,
            r#"cmd /c "claude mcp add warifu --scope user -- C:\tools\warifu.exe mcp --allow chat.send""#
        );
    }

    #[test]
    fn windows_で空白のある場所は引用符で囲む() {
        let 行 = 手で打つ行(true, r"C:\My Tools\warifu.exe", &["mcp"]);
        assert_eq!(
            行,
            r#"cmd /c "claude mcp add warifu --scope user -- "C:\My Tools\warifu.exe" mcp""#
        );
    }

    #[test]
    fn ほかの手で打つ行はこれまでどおり() {
        let 行 = 手で打つ行(false, "/opt/warifu", &["mcp", "--allow", "chat.send"]);
        assert_eq!(
            行,
            "claude mcp add warifu --scope user -- /opt/warifu mcp --allow chat.send"
        );
    }
}
