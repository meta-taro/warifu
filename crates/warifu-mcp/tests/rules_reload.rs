//! **人が画面で承認した規則が、口を立て直さずに効く**（0.1.69）。
//!
//! 前は `warifu mcp` が規則を空のまま立ち上がり、置き場所の規則を読まなかった。
//! そのため structured の段は、どの通でも開かなかった。
//! 札と同じく、**読む所は外から渡し、呼びのたびに読み直す**。

use std::sync::{Arc, Mutex};

use rmcp::handler::server::wrapper::Parameters;
use warifu_capability::{Action, Gate, Grant};
use warifu_mcp::{OpenArgs, Warifu, subject};
use warifu_read::{Body, Extract, Kind, Received, RuleDraft, RuleStore, SenderId, Source};

fn 受信箱() -> Vec<Received> {
    vec![Received::new(
        Source::Imap,
        SenderId::new("billing@example.com").unwrap(),
        1_756_000_000,
        Body::new("請求書\n合計 12,000 円\n".as_bytes().to_vec()),
    )]
}

fn 札を出す(動作: &[&str]) -> Gate {
    let mut 関所 = Gate::new();
    for a in 動作 {
        関所.issue(Grant::new(
            subject(),
            Action::new(a).unwrap(),
            1_798_761_600,
        ));
    }
    関所
}

fn 請求の規則() -> String {
    let mut 棚 = RuleStore::new();
    棚.approve(
        RuleDraft::new(
            SenderId::new("billing@example.com").unwrap(),
            Kind::new("invoice").unwrap(),
        )
        .marker("請求書")
        .extract(Extract::new("金額", "合計 ")),
    )
    .unwrap();
    棚.to_tsv()
}

/// 置き場所の代わり。画面が書き換えるファイルの中身
type 置き場 = Arc<Mutex<Result<String, String>>>;

fn 口(置き場: &置き場) -> Warifu {
    let 読む = Arc::clone(置き場);
    Warifu::new(
        受信箱(),
        RuleStore::new(),
        札を出す(&["rules.list", "inbox.open.structured"]),
        1_756_000_000,
    )
    .規則を読み直すには(Arc::new(move || {
        let 中身 = 読む.lock().unwrap().clone()?;
        RuleStore::from_tsv(&中身).map_err(|e| e.to_string())
    }))
}

async fn 構造化(口: &Warifu) -> Result<String, String> {
    口.inbox_open(Parameters(OpenArgs {
        index: 0,
        level: "structured".to_owned(),
    }))
    .await
    .map_err(|e| e.message.to_string())
}

#[tokio::test]
async fn 人が承認した規則は_立て直さずに_次の呼びから効く() {
    let 置き場: 置き場 = Arc::new(Mutex::new(Ok(String::new())));
    let 口 = 口(&置き場);

    assert_eq!(
        口.rules_list().await.unwrap(),
        "承認済みの規則はありません。"
    );
    let 開かない = 構造化(&口).await.unwrap_err();
    assert!(開かない.contains("この送り元の規則を作る"), "{開かない}");

    // 画面で［承認］を押した
    *置き場.lock().unwrap() = Ok(請求の規則());
    assert!(
        口.rules_list()
            .await
            .unwrap()
            .contains("billing@example.com")
    );
    assert_eq!(構造化(&口).await.unwrap(), "金額\t12,000 円");

    // 画面で［外す］を押した
    *置き場.lock().unwrap() = Ok(String::new());
    assert!(構造化(&口).await.is_err());
}

/// **読めないときは、前に読めた規則のまま動く**（書きかけ・壊れたファイルで規則を全部落とさない）
#[tokio::test]
async fn 規則が読めなければ_前の規則のまま() {
    let 置き場: 置き場 = Arc::new(Mutex::new(Ok(請求の規則())));
    let 口 = 口(&置き場);
    assert!(構造化(&口).await.is_ok());

    *置き場.lock().unwrap() = Ok("でたらめ".to_owned());
    assert!(構造化(&口).await.is_ok(), "壊れた中身で規則が消えた");

    *置き場.lock().unwrap() = Err("読めません".to_owned());
    assert!(
        口.rules_list()
            .await
            .unwrap()
            .contains("billing@example.com")
    );
}
