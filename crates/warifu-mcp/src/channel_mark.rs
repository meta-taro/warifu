//! **この口を立ち上げた Claude Code が、知らせ（channels）を受けるか**（12-25）。
//!
//! 知らせで本文を渡しても、channels を付けずに立ち上げたセッションは黙って捨てる（公式の文書も、
//! 受け取りの返事は無く、落とすときも黙って落とすと書いている）。Claude Code は接続のときに
//! 知らせを受けるかを名乗らない（2.1.346 で channels 無しは `roots` と `elicitation` だけだった）。
//!
//! そこで、**立ち上げのコマンドに付いた印**で見分ける。席は `warifu claude` か、立ち上げ直しの 1 行
//! （`claude --dangerously-load-development-channels server:warifu --continue`）で立ち上がり、
//! どちらも Claude Code の引数に「知らせを受ける印」と `server:warifu` が並ぶ。
//! この口の親（とその上）のプロセスの引数を読み、両方があれば「知らせを受ける席」とする。
//!
//! 読めないとき（権限・OS の道具が無い）は「受けない」に倒す（読んでいないのに読んだとは言わない）。

use std::sync::OnceLock;

/// 遡る親の数。Claude Code と口のあいだに、シェルや node の包みが挟まることがある。
const 遡る数: usize = 4;

/// 知らせを受ける印（Claude Code の引数）。
const 受ける印: [&str; 2] = ["--dangerously-load-development-channels", "--channels"];

/// この口の名（`server:warifu`・プラグインなら `plugin:warifu…`）。
const 口の名: [&str; 2] = ["server:warifu", "plugin:warifu"];

/// **引数の並びに、知らせを受ける印とこの口の名があるか。**
#[must_use]
pub fn 引数に印があるか(引数: &str) -> bool {
    let 語: Vec<&str> = 引数.split_whitespace().collect();
    let 印 = 語.iter().any(|w| {
        受ける印
            .iter()
            .any(|印| w == 印 || w.starts_with(&format!("{印}=")))
    });
    let 名 = 語.iter().any(|w| {
        w.split(',').any(|名| {
            口の名
                .iter()
                .any(|口| 名 == *口 || 名.starts_with(&format!("{口}@")))
        })
    });
    印 && 名
}

/// **この口は、知らせを受ける席として立ち上がったか**（一度だけ調べて覚える）。
pub fn 知らせを受ける席か() -> bool {
    static 答え: OnceLock<bool> = OnceLock::new();
    *答え.get_or_init(|| 親たちの引数().iter().any(|a| 引数に印があるか(a)))
}

/// 親から順に、引数の並び（読めた分だけ）。
fn 親たちの引数() -> Vec<String> {
    let mut 並び = Vec::new();
    let Some(mut 番号) = 親の番号(std::process::id()) else {
        return 並び;
    };
    for _ in 0..遡る数 {
        if 番号 <= 1 {
            break;
        }
        let Some((親, 引数)) = 親と引数(番号) else {
            break;
        };
        並び.push(引数);
        番号 = 親;
    }
    並び
}

#[cfg(unix)]
fn 親の番号(_自分: u32) -> Option<u32> {
    Some(std::os::unix::process::parent_id())
}

/// その番号のプロセスの、親の番号と引数。
#[cfg(unix)]
fn 親と引数(番号: u32) -> Option<(u32, String)> {
    let 出 = std::process::Command::new("ps")
        .args(["-o", "ppid=,args=", "-p", &番号.to_string()])
        .output()
        .ok()?;
    if !出.status.success() {
        return None;
    }
    let 文 = String::from_utf8_lossy(&出.stdout);
    let 文 = 文.trim();
    let (親, 引数) = 文.split_once(char::is_whitespace)?;
    Some((親.trim().parse().ok()?, 引数.trim().to_owned()))
}

#[cfg(windows)]
fn 親の番号(自分: u32) -> Option<u32> {
    親と引数(自分).map(|(親, _)| 親)
}

/// その番号のプロセスの、親の番号と引数（PowerShell の CIM で読む）。
#[cfg(windows)]
fn 親と引数(番号: u32) -> Option<(u32, String)> {
    let 式 = format!(
        "$p = Get-CimInstance Win32_Process -Filter 'ProcessId={番号}'; \
         if ($p) {{ \"$($p.ParentProcessId)`t$($p.CommandLine)\" }}"
    );
    let 出 = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &式])
        .output()
        .ok()?;
    let 文 = String::from_utf8_lossy(&出.stdout);
    let (親, 引数) = 文.trim().split_once('\t')?;
    Some((親.trim().parse().ok()?, 引数.trim().to_owned()))
}

#[cfg(not(any(unix, windows)))]
fn 親の番号(_自分: u32) -> Option<u32> {
    None
}

#[cfg(not(any(unix, windows)))]
fn 親と引数(_番号: u32) -> Option<(u32, String)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 立ち上げ直しの_1_行と_warifu_claude_の形は_知らせを受ける席() {
        assert!(引数に印があるか(
            "claude --dangerously-load-development-channels server:warifu --continue"
        ));
        assert!(引数に印があるか(
            "node /usr/local/lib/cli.js --dangerously-load-development-channels server:warifu"
        ));
        assert!(引数に印があるか(
            "claude --channels server:zumen,server:warifu"
        ));
        assert!(引数に印があるか(
            "claude --channels plugin:warifu@market"
        ));
    }

    #[test]
    fn 印が無いか_ほかの口の名だけなら_受けない席() {
        assert!(!引数に印があるか("claude --continue"));
        assert!(!引数に印があるか(
            "claude --dangerously-load-development-channels server:zumen"
        ));
        assert!(!引数に印があるか("claude server:warifu"));
        assert!(!引数に印があるか(
            "claude --dangerously-load-development-channels server:warifu-dev"
        ));
    }
}
