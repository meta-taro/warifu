//! **札を 1 枚も持たない口で、出している口を全部呼ぶ**（仕様 S04-15・12-25）。
//!
//! 口の一覧は手で書かず、`tools/list` が返すもの（いま実際に出している口）から取る。
//! 札の要らない口は下の表に理由を 1 言ずつ書いて外し、ほかの口は必ず「札が無いので断りました」で断る。
//! 口を足して表にも札にも入れなければ、ここで落ちる（足したら、札を付けるか、表に理由を書く）。

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// **札の要らない口と、その理由**（`crates/warifu-mcp/tests/gate.rs` に経緯がある）。
const 札の要らない口: &[(&str, &str)] = &[
    (
        "about",
        "この実行ファイル自身の説明だけで、人のものを返さない",
    ),
    ("changes", "版ごとの変更の見出しだけで、人のものを返さない"),
    (
        "pass_ask",
        "札をもらうための最初の 1 歩。札で閉じると頼めなくなる",
    ),
    (
        "pass_wait",
        "pass_ask の答えを待つだけ。返すものは同じ 1 行",
    ),
    (
        "pass_take",
        "画面の前に居ない人が許した札を受け取るだけ。許すのは人",
    ),
    (
        "secret_list",
        "許しは預けた人が決めた宛先で、取り出すたびに人が画面で押す",
    ),
    ("secret_get", "取り出すたびに、この PC の対象者が画面で押す"),
    ("secret_wait", "secret_get の答えを待つだけ"),
    ("login_list", "名前・ID・URL だけでパスワードを持たない"),
    (
        "login_use",
        "使うたびに、この PC の人が画面で［渡す］を押す",
    ),
    ("update_check", "版を見比べるだけで、人のものを返さない"),
    (
        "update_install",
        "画面の前に居ないときの許しが入った機械でだけ通り、人は道具の確認で見て許す",
    ),
];

/// 引数を先に検める口（札より前に、空の引数を断る）に渡す、通る形の引数。
fn 引数の上書き(口: &str) -> Option<Value> {
    match 口 {
        "inbox_open" => Some(json!({ "index": 1, "level": "summary" })),
        "room_group_set" => Some(json!({ "room": "ROOMAAAAAAAA", "name": "x", "members": ["x"] })),
        "room_look" => Some(json!({ "room": "ROOMAAAAAAAA", "icon": "star" })),
        _ => None,
    }
}

/// スキーマの必須の欄に、型どおりの仮の値を入れる。
fn 仮の引数(スキーマ: &Value) -> Value {
    let 必須: Vec<&str> = スキーマ
        .get("required")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut 引数 = serde_json::Map::new();
    if let Some(欄) = スキーマ.get("properties").and_then(Value::as_object) {
        for (名, 形) in 欄 {
            if !必須.contains(&名.as_str()) {
                continue;
            }
            let 型 = match 形.get("type") {
                Some(Value::String(t)) => t.as_str(),
                Some(Value::Array(ts)) => ts
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|t| *t != "null")
                    .unwrap_or("null"),
                _ => "string",
            };
            let 値 = match 型 {
                "integer" | "number" => json!(1),
                "boolean" => json!(false),
                "array" => json!([]),
                "object" => json!({}),
                _ => json!("x"),
            };
            引数.insert(名.clone(), 値);
        }
    }
    Value::Object(引数)
}

#[test]
fn 札が無ければ_札の要る口は全部断り_要らない口は表の理由の分だけ() {
    let 家 = std::env::temp_dir().join(format!("wnp-{}", std::process::id()));
    std::fs::create_dir_all(&家).expect("置き場所");
    let mut 子 = Command::new(env!("CARGO_BIN_EXE_warifu"))
        .args(["mcp", "--as", "no-pass"])
        .env("WARIFU_HOME", &家)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("warifu mcp が動く");
    let mut 入 = 子.stdin.take().expect("標準入力");
    let mut 出 = BufReader::new(子.stdout.take().expect("標準出力"));
    let mut 番号 = 0u64;
    let mut 頼む = |method: &str, params: Value| -> Value {
        // 知らせ（notifications/…）には返りが無い
        if method.starts_with("notifications/") {
            writeln!(入, "{}", json!({ "jsonrpc": "2.0", "method": method })).expect("書ける");
            入.flush().expect("流せる");
            return Value::Null;
        }
        番号 += 1;
        let 行 = json!({ "jsonrpc": "2.0", "id": 番号, "method": method, "params": params });
        writeln!(入, "{行}").expect("書ける");
        入.flush().expect("流せる");
        loop {
            let mut 一行 = String::new();
            assert!(出.read_line(&mut 一行).expect("読める") > 0, "口が閉じた");
            let 返り: Value = serde_json::from_str(&一行).expect("JSON");
            if 返り.get("id") == Some(&json!(番号)) {
                return 返り;
            }
        }
    };
    頼む(
        "initialize",
        json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "0" } }),
    );
    頼む("notifications/initialized", json!({}));
    let 一覧 = 頼む("tools/list", json!({}));
    let 口たち = 一覧["result"]["tools"]
        .as_array()
        .expect("口の一覧")
        .clone();
    assert!(口たち.len() > 50, "口が少なすぎる: {}", 口たち.len());

    let mut 通った札の要る口 = Vec::new();
    let mut 札で断った要らない口 = Vec::new();
    for 口 in &口たち {
        let 名 = 口["name"].as_str().expect("名");
        let 引数 = 引数の上書き(名).unwrap_or_else(|| 仮の引数(&口["inputSchema"]));
        let 返り = 頼む("tools/call", json!({ "name": 名, "arguments": 引数 }));
        let 断りの文 = 返り["error"]["message"].as_str().unwrap_or("");
        let 札で断った = 断りの文.contains("札 `") && 断りの文.contains("が無いので断りました");
        let 要らない = 札の要らない口.iter().any(|(n, _)| *n == 名);
        if 要らない && 札で断った {
            札で断った要らない口.push(名.to_owned());
        }
        if !要らない && !札で断った {
            通った札の要る口.push(format!(
                "{名}: {}",
                返り.to_string().chars().take(120).collect::<String>()
            ));
        }
    }
    let _ = 子.kill();
    let _ = 子.wait();
    let _ = std::fs::remove_dir_all(&家);
    assert!(
        通った札の要る口.is_empty(),
        "**札が無いのに断らなかった口がある**（札を付けるか、札の要らない口の表に理由を書く）: {通った札の要る口:#?}"
    );
    assert!(
        札で断った要らない口.is_empty(),
        "**札の要らない口の表にあるのに、札で断った**（表を直す）: {札で断った要らない口:?}"
    );
    // 表にあるのに出していない口が無いか（消した口を表に残さない）
    let 出している: Vec<&str> = 口たち.iter().filter_map(|t| t["name"].as_str()).collect();
    for (名, _) in 札の要らない口 {
        assert!(
            出している.contains(名),
            "表の {名} はもう出していない（表から消す）"
        );
    }
}
