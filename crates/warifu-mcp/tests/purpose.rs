//! **部屋の使い道**（0.1.69）を、席が読む前に見せる。
//!
//! 机が流した `使い道が変わった` を口が控え、`chat_read` の頭に 1 回だけ出す。
//! `room_list` には全文を添える。

use rmcp::handler::server::wrapper::Parameters;
use warifu_capability::{Action, Gate, Grant};
use warifu_desk::{FromDesk, ToDesk, 受け口, 口 as 行の口};
use warifu_mcp::{Warifu, subject};
use warifu_read::RuleStore;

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

/// その OS で使える机の口（走るたびに別にする・`gate.rs` と同じ理由）。
fn 試験の机(名: &str) -> std::path::PathBuf {
    let 走り = std::process::id();
    #[cfg(windows)]
    {
        std::path::PathBuf::from(format!(r"\\.\pipe\warifu-mcp-{名}-{走り}"))
    }
    #[cfg(not(windows))]
    {
        std::env::temp_dir().join(format!("warifu-mcp-{名}-{走り}.sock"))
    }
}

fn 試験の控え(名: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("warifu-mcp-控え-{名}-{}", std::process::id()))
}

const 部屋: &str = "ROOMAAAAAAAAAAAAAAAAAAAAAA";

#[tokio::test]
async fn 入った直後の使い道は_chat_readの頭に1回だけ出て_room_listには全文が添う() {
    let 控え = 試験の控え("purpose");
    std::fs::create_dir_all(&控え).expect("フォルダが作れること");
    let _ = std::fs::remove_dir_all(控え.join("heard"));
    let 場所 = 試験の机("purpose");
    let mut 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    let (つながった, つながった_待つ) = tokio::sync::oneshot::channel::<()>();
    let 机 = tokio::spawn(async move {
        let mut 口 = 行の口::新しく(待ち.受ける().await.unwrap());
        // 1 本目は「聞く」の挨拶。使い道も聞くと名乗る
        let 挨拶 = 口.受ける().await.unwrap().unwrap();
        assert!(matches!(
            ToDesk::読む(&挨拶).unwrap(),
            ToDesk::Listen {
                使い道も聞く: true,
                ..
            }
        ));
        // つながったときに、居る部屋の使い道を流す（本物の机と同じ）
        口.送る(
            &FromDesk::使い道が変わった {
                部屋: 部屋.to_owned(),
                文: "- 朝の報告はこの部屋へ\n- お客の名前は書かない".to_owned(),
            }
            .書く(),
        )
        .await
        .unwrap();
        let _ = つながった.send(());
        // あとは聞かれたことに答える
        while let Ok(Some(行)) = 口.受ける().await {
            let 返し = match ToDesk::読む(&行) {
                Ok(ToDesk::部屋たち) => Some(FromDesk::部屋たち {
                    部屋: vec![warifu_desk::部屋の行 {
                        id: 部屋.to_owned(),
                        名前: Some("試験の部屋".to_owned()),
                        人数: 2,
                        主催か: false,
                        見ているか: true,
                        エージェントの扱い: None,
                        印: None,
                    }],
                }),
                _ => None,
            };
            if let Some(返し) = 返し {
                口.送る(&返し.書く()).await.unwrap();
            }
        }
    });

    let 口 = Warifu::new(
        Vec::new(),
        RuleStore::new(),
        札を出す(&["chat.read"]),
        1_756_000_000,
    )
    .この機械につながる_控えは(&場所, &控え)
    .await
    .expect("つながれること");
    つながった_待つ.await.unwrap();
    // 机が流した行を口が控えるまで待つ（読みの手が回るのを待つだけ）
    let mut 一回目 = String::new();
    for _ in 0..50 {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        let 一覧 = 口.room_list().await.expect("並ぶ");
        if 一覧.contains("使い道") {
            assert!(
                一覧.contains("  - 朝の報告はこの部屋へ\n  - お客の名前は書かない"),
                "{一覧}"
            );
            一回目 = 口
                .chat_read(Parameters(warifu_mcp::ReadArgs::default()))
                .await
                .expect("読める");
            break;
        }
    }
    assert!(
        一回目.starts_with("## 部屋 ROOMAAAAAAAA… の使い道"),
        "頭に使い道が無い: {一回目}"
    );
    assert!(一回目.contains("- 朝の報告はこの部屋へ\n- お客の名前は書かない"));
    let 二回目 = 口
        .chat_read(Parameters(warifu_mcp::ReadArgs::default()))
        .await
        .expect("読める");
    assert!(
        !二回目.contains("の使い道"),
        "同じ文を 2 度見せた: {二回目}"
    );
    drop(口);
    机.abort();
}
