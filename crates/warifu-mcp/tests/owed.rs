//! **返していない頼み**（0.1.69・`owed`）を、偽の机で通す。
//!
//! 読んだ `@` が控えに入り、`chat_read` の頭に出て、`reply_to` で返すと消え、
//! `owed_dismiss` で消え、席ごとの控えのファイルに残ることを見る。

use std::time::Duration;

use rmcp::handler::server::wrapper::Parameters;
use warifu_capability::{Action, Gate, Grant};
use warifu_desk::{FromDesk, ToDesk, 受け口, 口 as 行の口};
use warifu_mcp::{OwedDismissArgs, ReadArgs, SayArgs, Warifu, subject};
use warifu_read::RuleStore;

fn 試験の机() -> std::path::PathBuf {
    let 走り = std::process::id();
    #[cfg(windows)]
    {
        std::path::PathBuf::from(format!(r"\\.\pipe\warifu-mcp-owed-{走り}"))
    }
    #[cfg(not(windows))]
    {
        std::env::temp_dir().join(format!("warifu-mcp-owed-{走り}.sock"))
    }
}

fn 試験の控え() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("warifu-mcp-owed-控え-{}", std::process::id()))
}

/// 聞くと言われたら 4 つの発言を渡し、送れと言われたら「流した」と返す机。
fn 机を立てる(mut 待ち: 受け口) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut 口 = 行の口::新しく(待ち.受ける().await.expect("繋がること"));
        while let Ok(Some(行)) = 口.受ける().await {
            let 返し: Vec<FromDesk> = match ToDesk::読む(&行) {
                Ok(ToDesk::Listen { .. }) => [
                    (5, "Plan（PC-A）", "@見積くん 12 月分の見積を出してください"),
                    (6, "Plan（PC-A）", "cc@見積くん 知らせだけです"),
                    (7, "経理（PC-B）", "@all 午後に止めます"),
                    (8, "経理（PC-B）", "関係のない話"),
                    (9, "見積くん", "@見積くん 自分で自分を呼んだ"),
                ]
                .into_iter()
                .map(|(id, from, body)| FromDesk::Heard {
                    id,
                    from: from.to_owned(),
                    body: body.to_owned(),
                    at: "13:07".to_owned(),
                    room: Some("ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned()),
                    任された: false,
                })
                .collect(),
                Ok(ToDesk::Say { .. }) => vec![FromDesk::Sent {
                    to: 1,
                    id: 20,
                    届いた: vec!["画面".to_owned()],
                    room: Some("ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned()),
                    見当たらない: Vec::new(),
                }],
                _ => Vec::new(),
            };
            for 一つ in 返し {
                if 口.送る(&一つ.書く()).await.is_err() {
                    return;
                }
            }
        }
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn 読んだ呼びを控え_頭に出し_返すと消え_ファイルに残る() {
    let 控え = 試験の控え();
    let _ = std::fs::remove_dir_all(&控え);
    std::fs::create_dir_all(&控え).expect("フォルダが作れること");
    let 場所 = 試験の机();
    let 待ち = 受け口::開く(&場所).await.expect("この机が開くこと");
    let _机 = 机を立てる(待ち);

    let mut 関所 = Gate::new();
    for a in ["chat.read", "chat.send"] {
        関所.issue(Grant::new(
            subject(),
            Action::new(a).unwrap(),
            1_798_761_600,
        ));
    }
    let 口 = Warifu::new(Vec::new(), RuleStore::new(), 関所, 1_756_000_000)
        .名乗る("見積くん")
        .この機械につながる_控えは(&場所, &控え)
        .await
        .expect("つながれること");
    tokio::time::sleep(Duration::from_millis(300)).await;

    // 1 回目：発言は本文に出る。頭は前からの分だけなので、まだ無い
    let 一回目 = 口
        .chat_read(Parameters(ReadArgs::default()))
        .await
        .expect("読めること");
    assert!(!一回目.contains("返していない頼み"), "{一回目}");
    assert!(一回目.contains("12 月分の見積"), "{一回目}");

    // 2 回目：@名前 と @all の 2 件。写し・宛てていない発言・自分の発言は入らない
    let 二回目 = 口
        .chat_read(Parameters(ReadArgs::default()))
        .await
        .expect("読めること");
    assert!(二回目.starts_with("返していない頼み 2 件"), "{二回目}");
    assert!(二回目.contains("#5\tPlan（PC-A）"), "{二回目}");
    assert!(二回目.contains("#7\t経理（PC-B）"), "{二回目}");
    for 無い in ["#6\t", "#8\t", "#9\t"] {
        assert!(!二回目.contains(無い), "{無い} が入った: {二回目}");
    }

    // reply_to で返すと消える
    口.chat_send(Parameters(SayArgs {
        body: "受けました".to_owned(),
        room: None,
        reply_to: Some(5),
    }))
    .await
    .expect("送れること");
    let 一覧 = 口.owed_list().await.expect("並べられること");
    assert!(一覧.starts_with("返していない頼み 1 件"), "{一覧}");
    assert!(一覧.contains("#7\t"), "{一覧}");

    // 席ごとの控えのファイルに残る（立ち上げ直しても続く）
    let ファイル = std::fs::read_to_string(控え.join("heard").join("見積くん.owed"))
        .expect("控えが書かれていること");
    assert!(ファイル.starts_with("warifu-owed-v1\n7\t"), "{ファイル}");

    // owed_dismiss で消える。控えに無い番号はそう言う
    let 消した = 口
        .owed_dismiss(Parameters(OwedDismissArgs {
            ids: vec![7, 99],
            reason: Some("知らせだけだった".to_owned()),
        }))
        .await
        .expect("消せること");
    assert!(
        消した.starts_with("#7 を返していない頼みから消しました"),
        "{消した}"
    );
    assert!(消した.contains("#99 は控えにありません"), "{消した}");
    assert_eq!(
        口.owed_list().await.expect("並べられること"),
        "返していない頼みはありません。"
    );

    let _ = std::fs::remove_dir_all(&控え);
}
