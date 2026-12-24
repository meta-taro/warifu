//! **口を全部 1 回呼ぶ**（2026-09-24 の PDCA・A-1）。
//!
//! # なぜ要るのか
//!
//! **2026-09-24、「書いてあるが、一度も通していない」が 5 件出た。**
//!
//! ```text
//! pass_ask      引数名が日本語 → **API が口ごと除外**していた
//! 押した札       起動時に 1 回しか読まない → 押しても効かない
//! 出した鍵       `仕分ける` に `招いた` が無い → **机は出したのに、頼んだ側は時間切れ**
//! Asked         同じ穴（`pass_ask` が返らない）
//! #34 の並べ替え `Address` が数値順に並べ直していた
//! ```
//!
//! **5 件とも、試験は緑だった。**線の形（`line.rs`）も関所（`gate.rs`）も試験が在り、
//! **途中の 1 段だけ、誰も通していなかった。**
//!
//! **見つけ方は 1 つだけだった** —— **手で 1 回呼ぶ。**
//! **それを機械にやらせるのが、この試験である。**
//!
//! # 何を見るか
//!
//! **返り値の中身は見ない**（それは各々の試験の仕事）。見るのは 1 つだけ ——
//!
//! > **呼んで、返ってくること。**
//!
//! **「この機械が返事をしません」で時間切れになる口が 1 つも無いこと。**

use rmcp::handler::server::wrapper::Parameters;
use warifu_capability::{Action, Gate, Grant};
use warifu_desk::{FromDesk, ToDesk, 受け口, 口 as 行の口};
use warifu_mcp::{
    AskArgs, CallArgs, ChangesArgs, ContactAddArgs, InviteArgs, JoinArgs, KeyGiveArgs, ProfileArgs,
    SayArgs, StatusArgs, UrgentArgs, VoiceArgs, WaitArgs, WaitPassArgs, Warifu, subject,
};
use warifu_read::{Body, Received, RuleStore, SenderId, Source};

fn 試験の机() -> std::path::PathBuf {
    let 走り = std::process::id();
    #[cfg(windows)]
    {
        std::path::PathBuf::from(format!(r"\\.\pipe\warifu-mcp-smoke-{走り}"))
    }
    #[cfg(not(windows))]
    {
        std::env::temp_dir().join(format!("warifu-mcp-smoke-{走り}.sock"))
    }
}

fn 試験の控え() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("warifu-mcp-smoke-控え-{}", std::process::id()))
}

/// **全部の札を出した関所**（この試験は関所を見ない。通り道を見る）。
fn 全部許す() -> Gate {
    let mut 関所 = Gate::new();
    for a in [
        "inbox.list",
        "inbox.open.summary",
        "chat.send",
        "chat.read",
        "profile.write",
        "calendar.slots",
        "room.invite",
        "voice.say",
        "contacts.read",
        "contacts.call",
        "contacts.add",
        "screen.read",
        "screen.act",
        "mail.send",
        "room.kick",
        "room.join",
        "chat.export",
        "room.describe",
    ] {
        関所.issue(Grant::new(
            subject(),
            Action::new(a).unwrap(),
            1_798_761_600,
        ));
    }
    関所
}

fn 受信箱() -> Vec<Received> {
    vec![Received::new(
        Source::Imap,
        SenderId::new("billing@例").unwrap(),
        1_756_000_000,
        Body::new(b"\xe8\xab\x8b\xe6\xb1\x82".to_vec()),
    )]
}

/// **何を言われても、約束どおりの返事をする机。**
///
/// **返事を返さない枝が 1 つでもあると、呼んだ側は時間切れになる**（**D49**）。
/// ここは**全部の枝に返事を書く** —— そうしないと、この試験が
/// 「机が黙っていた」のか「仕分けが落とした」のかを見分けられない。
fn 机を立てる(mut 待ち: 受け口) -> tokio::task::JoinHandle<Vec<String>> {
    // **口は、呼ぶ側より先に開けておく**（2026-09-25 に踏んだ）——
    // `spawn` の中で開くと、**繋ぎに行くほうが先に走って `NotFound` で落ちる。**
    tokio::spawn(async move {
        let mut 口 = 行の口::新しく(待ち.受ける().await.expect("繋がること"));
        let mut 受けた = Vec::new();
        while let Ok(Some(行)) = 口.受ける().await {
            let 中身 = match ToDesk::読む(&行) {
                Ok(中身) => 中身,
                Err(_) => continue,
            };
            受けた.push(format!("{中身:?}"));
            let 返し = match 中身 {
                ToDesk::Listen { .. } | ToDesk::Read { .. } => None,
                ToDesk::呼ばれた行を読んだ { .. } => {
                    Some(FromDesk::受けを返した { 数: 0 })
                }
                ToDesk::ファイルを送る { .. }
                | ToDesk::届いたファイルを見る
                | ToDesk::ファイルを置く { .. } => Some(FromDesk::Denied {
                    why: "試しの机はファイルを扱わない".to_owned(),
                }),
                ToDesk::Say { .. } => Some(FromDesk::Sent {
                    to: 1,
                    id: 1,
                    届いた: vec!["画面".to_owned()],
                    room: None,
                    見当たらない: Vec::new(),
                }),
                ToDesk::Status { id } => Some(FromDesk::Status {
                    id,
                    届いた: vec!["画面".to_owned()],
                    読んだ: vec![],
                    まだ: vec![],
                }),
                ToDesk::Status様子 => Some(FromDesk::様子 {
                    食い違い: Vec::new(),
                    読み: Vec::new(),
                    ルーム: Some("ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned()),
                    名簿: vec![],
                    経路: Some("direct".to_owned()),
                    エージェント: vec![],
                    待っているリンク: 0,
                    待っているルーム: vec![],
                    送っている: None,
                    受けている: None,
                    掴んでいる: None,
                    題字: None,
                    離席中の承認: None,
                }),
                ToDesk::Profile { .. } => Some(FromDesk::Wrote {
                    who: "試験の席".to_owned(),
                }),
                // 0.1.53：顔は欠片ごとに返事をし、終わりで「書いた」を返す
                ToDesk::顔 {
                    終わり: false, ..
                } => Some(FromDesk::顔の途中 { 受けた: 0 }),
                ToDesk::顔 { .. } => Some(FromDesk::Wrote {
                    who: "試験の席".to_owned(),
                }),
                // 0.1.56：画像を会話へ流す
                ToDesk::画像 {
                    終わり: false, ..
                } => Some(FromDesk::画像の途中 { 受けた: 0 }),
                ToDesk::画像 { .. } => Some(FromDesk::Sent {
                    to: 1,
                    id: 1,
                    届いた: Vec::new(),
                    room: None,
                    見当たらない: Vec::new(),
                }),
                // 0.1.40：部屋の片付けの 3 つの口
                ToDesk::部屋たち => Some(FromDesk::部屋たち {
                    部屋: vec![warifu_desk::部屋の行 {
                        id: "ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                        名前: Some("試験の部屋".to_owned()),
                        人数: 1,
                        主催か: true,
                        見ているか: true,
                        エージェントの扱い: None,
                        印: None,
                    }],
                }),
                ToDesk::抜ける { 部屋 } => Some(FromDesk::抜けた { 部屋 }),
                // 0.1.41：更新の口
                ToDesk::更新を確かめる => Some(FromDesk::更新 {
                    いまの版: "0.1.41".to_owned(),
                    新しい版: Some("0.1.42".to_owned()),
                    何が変わったか: Some("試験の直し".to_owned()),
                    確かめられない: None,
                }),
                // 0.1.55：画面の前に居ない人の承認の口
                ToDesk::札を取る { 動作, .. } => Some(FromDesk::Asked {
                    動作,
                    答え: warifu_desk::頼みの返り::許した,
                }),
                ToDesk::入れ替える => Some(FromDesk::入れ替え {
                    いまの版: "0.1.55".to_owned(),
                    新しい版: Some("0.1.56".to_owned()),
                    始めた: true,
                    訳: None,
                }),
                ToDesk::相手に名前を付ける { 名前, .. } => {
                    Some(FromDesk::名付けた {
                        鍵: "PEERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                        名前,
                    })
                }
                ToDesk::名前を付ける { 部屋, 名前 } => {
                    Some(FromDesk::付けた { 部屋, 名前 })
                }
                // 0.1.76：ルームの印。返りは口で言える形
                ToDesk::印を決める { 部屋, .. } => Some(FromDesk::印を決めた {
                    部屋,
                    印: "青・星・3 番".to_owned(),
                }),
                // 0.1.67：部屋の組（`@男子`）。決めた・聞いたの返りは、その部屋のいまの組
                ToDesk::組を決める { 名前, 面々, .. } => Some(FromDesk::組たち {
                    部屋: "ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                    組: if 面々.is_empty() {
                        vec![]
                    } else {
                        vec![warifu_desk::組の行 { 名前, 面々 }]
                    },
                }),
                ToDesk::組を聞く { .. } => Some(FromDesk::組たち {
                    部屋: "ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                    組: vec![],
                }),
                // 0.1.69：部屋の使い道。書いた返りは、その部屋のいまの文
                ToDesk::使い道を書く { 文, .. } => Some(FromDesk::使い道 {
                    部屋: "ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                    文,
                }),
                // 0.1.68：部屋の預け物。聞いたら 1 件、頼んだら「まだ」、待ったら値
                ToDesk::預け物を聞く { .. } => Some(FromDesk::預け物たち {
                    部屋: "ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                    行: vec![warifu_desk::預け物の行 {
                        名前: "dev/admin".to_owned(),
                        目的: "試しの管理画面".to_owned(),
                        預けた人: "試験の人".to_owned(),
                        宛先: vec!["試験の席".to_owned()],
                        預けた日: "2026-12-07".to_owned(),
                    }],
                }),
                ToDesk::預け物を頼む { .. } => Some(FromDesk::預け物 {
                    結果: warifu_desk::預け物の返り::まだ { 番号: 7 },
                }),
                ToDesk::預け物を待つ { .. } => Some(FromDesk::預け物 {
                    結果: warifu_desk::預け物の返り::渡した {
                        名前: "dev/admin".to_owned(),
                        値: "smoke-value".to_owned(),
                        押した人: "試験の人".to_owned(),
                    },
                }),
                // 0.1.69：パスワード帳。聞いたら 1 件（パスワードは無い）、頼んだら「まだ」、番号で待ったら渡した
                ToDesk::ログインを聞く {} => Some(FromDesk::ログインたち {
                    行: vec![warifu_desk::ログインの行 {
                        id: "0123456789abcdef".to_owned(),
                        名前: "見本ショップ".to_owned(),
                        ユーザー: "user@example.com".to_owned(),
                        url: "https://example.com".to_owned(),
                        あなた宛て: true,
                        聞かずに渡す: false,
                    }],
                }),
                ToDesk::ログインを使う { 番号: None, .. } => {
                    Some(FromDesk::ログイン {
                        結果: warifu_desk::ログインの返り::まだ { 番号: 9 },
                    })
                }
                ToDesk::ログインを使う {
                    番号: Some(_), ..
                } => Some(FromDesk::ログイン {
                    結果: warifu_desk::ログインの返り::渡した {
                        名前: "見本ショップ".to_owned(),
                        ユーザー: "user@example.com".to_owned(),
                        url: "https://example.com".to_owned(),
                        パスワード: "smoke-pass".to_owned(),
                        押した人: "試験の人".to_owned(),
                    },
                }),
                // 0.1.53：部屋を建てる口
                ToDesk::建てる { 名前 } => Some(FromDesk::建てた {
                    部屋: "ROOMBBBBBBBBBBBBBBBBBBBBBB".to_owned(),
                    名前,
                }),
                ToDesk::Ask { 動作, .. } | ToDesk::札を待つ { 動作, .. } => {
                    Some(FromDesk::Asked {
                        動作,
                        答え: warifu_desk::頼みの返り::まだ,
                    })
                }
                ToDesk::招く { .. } => Some(FromDesk::招いた {
                    鍵たち: vec!["WARIFU1-AAA#BBB#CCC".to_owned()],
                    いつまで: "09-25 00:00 UTC".to_owned(),
                }),
                ToDesk::声 { .. } => Some(FromDesk::声の返り {
                    結果: warifu_desk::声の結果::流した,
                }),
                ToDesk::連絡先 => Some(FromDesk::連絡先たち {
                    行たち: vec![warifu_desk::連絡先の行 {
                        名前: "試験の相手".to_owned(),
                        鍵: "AAAAAAAAAAAAAAAA".to_owned(),
                        住所あり: true,
                    }],
                }),
                ToDesk::呼ぶ { 相手 } => Some(FromDesk::呼んだ { 相手 }),
                ToDesk::鍵を渡す { 相手, .. } => Some(FromDesk::手渡し {
                    結果: warifu_desk::手渡しの返り::渡した {
                        相手,
                        いつまで: "10-21 03:42 UTC".to_owned(),
                    },
                }),
                ToDesk::急ぎ { .. } => Some(FromDesk::急ぎ {
                    結果: warifu_desk::急ぎの答え::見た,
                }),
                ToDesk::連絡先を足す { 名前, .. } => Some(FromDesk::足した { 名前 }),
                ToDesk::画面の写し => Some(FromDesk::写し {
                    中身: "版 0.1.34".to_owned(),
                }),
                ToDesk::外す { 相手, .. } => Some(FromDesk::外した { 相手 }),
                ToDesk::張り直す { .. } => Some(FromDesk::切れたまま {
                    相手: vec![warifu_desk::切れの行 {
                        鍵: "PEERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                        名前: Some("相手A".to_owned()),
                        秒: 610,
                    }],
                }),
                ToDesk::メールを送る { 宛先, .. } => Some(FromDesk::メール {
                    結果: warifu_desk::メールの返り::送った {
                        宛先の数: 宛先.len(),
                    },
                }),
                ToDesk::画面を指す { .. } => Some(FromDesk::指した {
                    結果: "「読み直す」を押しました".to_owned(),
                }),
                ToDesk::入る { .. } => Some(FromDesk::入った {
                    ルーム: "ROOMAAAAAAAAAAAAAAAAAAAAAA".to_owned(),
                }),
                ToDesk::メールの待ち => Some(FromDesk::メールの待ち { 並び: vec![] }),
                ToDesk::書き出す => Some(FromDesk::書き出し {
                    行たち: vec![warifu_desk::書き出しの行 {
                        番号: 1,
                        誰: "試験の相手".to_owned(),
                        時刻: "09:00".to_owned(),
                        本文: "煙の確かめ".to_owned(),
                    }],
                }),
                // 口は居場所を使わない（同時編集の道具が使う・0.1.43）。返事も無い
                ToDesk::居場所を聞く | ToDesk::居場所 { .. } | ToDesk::書き込み { .. } => {
                    None
                }
                // 反応（0.1.63）
                ToDesk::反応 { id, 種, 外す } => Some(FromDesk::反応した {
                    id,
                    種,
                    付いている: !外す,
                    渡した: 1,
                }),
                ToDesk::反応を見る { id } => Some(FromDesk::反応たち {
                    id,
                    並び: vec!["承知しました 1〔試験の相手〕".to_owned()],
                }),
                // 覚えている画像を返す（0.1.43）
                ToDesk::画像を見る { id } => Some(FromDesk::画像 {
                    id,
                    種類: "image/png".to_owned(),
                    中身: "AQID".to_owned(),
                }),
            };
            if let Some(返し) = 返し {
                口.送る(&返し.書く()).await.expect("返せること");
            }
        }
        受けた
    })
}

/// **時間切れは、この試験の落ちである。**
fn 時間切れでないこと(口の名: &str, 返り: &str) {
    for 拙い in ["返事をしません", "想定しない返事", "この機械が閉じ"] {
        assert!(
            !返り.contains(拙い),
            "**{口の名} が返ってこない** —— {返り}"
        );
    }
}

#[tokio::test]
async fn 口を全部_1回ずつ呼ぶ() {
    let 控え = 試験の控え();
    std::fs::create_dir_all(&控え).expect("フォルダが作れること");
    let 場所 = 試験の机();
    let 待ち = 受け口::開く(&場所).await.expect("この機械が開くこと");
    let 机 = 机を立てる(待ち);

    let 口 = Warifu::new(受信箱(), RuleStore::new(), 全部許す(), 1_756_000_000)
        .この機械につながる_控えは(&場所, &控え)
        .await
        .expect("つながれること");

    // **机を使わない口**（受信箱・予定・説明）
    let mut 結果: Vec<(&str, String)> = Vec::new();
    結果.push(("about", format!("{:?}", 口.about().await)));
    結果.push((
        "changes",
        format!("{:?}", 口.changes(Parameters(ChangesArgs::default()))),
    ));
    結果.push(("rules_list", format!("{:?}", 口.rules_list().await)));
    結果.push(("inbox_list", format!("{:?}", 口.inbox_list().await)));
    // 送信済み（0.1.59）。この試験では汲む手を渡していないので「読めません」が返る
    結果.push(("sent_list", format!("{:?}", 口.sent_list().await)));
    // メールの口の控え（0.1.45）。この試験では控えの手を渡していないので「読めません」が返る
    結果.push((
        "mail_account_list",
        format!("{:?}", 口.mail_account_list().await),
    ));
    結果.push((
        "mail_account_add",
        format!(
            "{:?}",
            口.mail_account_add(Parameters(warifu_mcp::MailAccountAddArgs {
                address: "a@example.com".to_owned(),
                kind: "gmail".to_owned(),
                host: None,
                port: None,
                notify: None,
                mailboxes: None,
            }))
            .await
        ),
    ));
    結果.push((
        "mail_account_remove",
        format!(
            "{:?}",
            口.mail_account_remove(Parameters(warifu_mcp::MailAccountRemoveArgs {
                address: "a@example.com".to_owned(),
            }))
            .await
        ),
    ));

    // **机を通る口**（ここが 2026-09-24 に落ちていた所）
    結果.push((
        "chat_send",
        format!(
            "{:?}",
            口.chat_send(Parameters(SayArgs {
                body: "煙の確かめ".to_owned(),
                room: None,
                reply_to: None,
            }))
            .await
        ),
    ));
    結果.push((
        "chat_read",
        format!(
            "{:?}",
            口.chat_read(rmcp::handler::server::wrapper::Parameters(
                warifu_mcp::ReadArgs::default()
            ))
            .await
        ),
    ));
    // **返していない頼み**（0.1.69）。机は使わず、この席の控えを見る・消す
    結果.push(("owed_list", format!("{:?}", 口.owed_list().await)));
    結果.push((
        "owed_dismiss",
        format!(
            "{:?}",
            口.owed_dismiss(Parameters(warifu_mcp::OwedDismissArgs {
                ids: vec![1],
                reason: None,
            }))
            .await
        ),
    ));
    結果.push((
        "chat_image",
        format!(
            "{:?}",
            口.chat_image(Parameters(warifu_mcp::ImageArgs {
                id: 1,
                save_to: None,
                overwrite: false
            }))
            .await
        ),
    ));
    結果.push((
        "chat_status",
        format!(
            "{:?}",
            口.chat_status(Parameters(StatusArgs { id: 1 })).await
        ),
    ));
    結果.push((
        "chat_react",
        format!(
            "{:?}",
            口.chat_react(Parameters(warifu_mcp::ReactArgs {
                id: 1,
                kind: "承知しました".to_owned(),
                remove: false,
            }))
            .await
        ),
    ));
    結果.push((
        "chat_wait",
        format!(
            "{:?}",
            口.chat_wait(Parameters(WaitArgs { seconds: Some(1) }))
                .await
        ),
    ));
    結果.push(("room_status", format!("{:?}", 口.room_status().await)));
    結果.push((
        "room_invite",
        format!(
            "{:?}",
            口.room_invite(Parameters(InviteArgs {
                count: Some(1),
                ttl_secs: Some(3600),
                room: None,
            }))
            .await
        ),
    ));
    結果.push((
        "profile_set",
        format!(
            "{:?}",
            口.profile_set(Parameters(ProfileArgs {
                name: "試験の席".to_owned(),
                bio: "煙の確かめ".to_owned()
            }))
            .await
        ),
    ));
    結果.push((
        "avatar_set",
        format!(
            "{:?}",
            口.avatar_set(Parameters(warifu_mcp::AvatarArgs {
                path: String::new(),
            }))
            .await
        ),
    ));
    結果.push((
        "chat_image_send",
        format!(
            "{:?}",
            口.chat_image_send(Parameters(warifu_mcp::ImageSendArgs {
                path: "まだ無い.png".to_owned(),
                room: None,
                reply_to: None,
            }))
            .await
        ),
    ));
    結果.push((
        "pass_ask",
        format!(
            "{:?}",
            口.pass_ask(Parameters(AskArgs {
                action: "inbox.open.raw".to_owned(),
                why: "煙の確かめ".to_owned()
            }))
            .await
        ),
    ));
    結果.push((
        "pass_wait",
        format!(
            "{:?}",
            口.pass_wait(Parameters(WaitPassArgs {
                action: "inbox.open.raw".to_owned(),
                why: "煙の確かめ".to_owned(),
                seconds: Some(1)
            }))
            .await
        ),
    ));

    結果.push((
        "voice_say",
        format!(
            "{:?}",
            口.voice_say(Parameters(VoiceArgs {
                text: "煙の確かめ".to_owned()
            }))
            .await
        ),
    ));

    結果.push(("contacts_list", format!("{:?}", 口.contacts_list().await)));
    結果.push(("app_view", format!("{:?}", 口.app_view().await)));
    let 張り直し = 口.room_reconnect().await;
    assert!(
        format!("{張り直し:?}").contains("相手A"),
        "room_reconnect が偽の机の返りを言い直していない: {張り直し:?}"
    );
    結果.push(("room_reconnect", format!("{張り直し:?}")));
    結果.push((
        "room_kick",
        format!(
            "{:?}",
            口.room_kick(Parameters(warifu_mcp::RoomKickArgs {
                room: "ROOMAAAA".to_owned(),
                who: "相手A".to_owned(),
            }))
            .await
        ),
    ));
    結果.push((
        "mail_send",
        format!(
            "{:?}",
            口.mail_send(Parameters(warifu_mcp::MailSendArgs {
                body: "確かめました".to_owned(),
                reply_to: None,
                to: Some(vec!["you@example.com".to_owned()]),
                subject: Some("見積".to_owned()),
                from: None,
                sender: None,
                seconds: Some(1),
                send_again: false,
                attachments: None,
            }))
            .await
        ),
    ));
    結果.push((
        "screen",
        format!(
            "{:?}",
            口.screen(Parameters(warifu_mcp::ScreenArgs {
                action: "click".to_owned(),
                target: Some("読み直す".to_owned()),
                value: None,
                message: None,
                seconds: None,
            }))
            .await
        ),
    ));
    結果.push((
        "chat_export",
        format!(
            "{:?}",
            口.chat_export(Parameters(warifu_mcp::ExportArgs::default()))
                .await
        ),
    ));
    結果.push(("mail_pending", format!("{:?}", 口.mail_pending().await)));
    結果.push((
        "contact_call",
        format!(
            "{:?}",
            口.contact_call(Parameters(CallArgs {
                name: "試験の相手".to_owned()
            }))
            .await
        ),
    ));

    結果.push((
        "room_join",
        format!(
            "{:?}",
            口.room_join(Parameters(JoinArgs {
                key: "WARIFU1-AAA#BBB#CCC".to_owned()
            }))
            .await
        ),
    ));

    // **room.join は使ったら消える**（0.1.30・セキュリティ審査）。2 回目は関所が断る
    let 二度目 = 口
        .room_join(Parameters(JoinArgs {
            key: "WARIFU1-AAA#BBB#CCC".to_owned(),
        }))
        .await;
    assert!(
        format!("{二度目:?}").contains("room.join"),
        "2 回目の room_join が通った: {二度目:?}"
    );

    // 0.1.40：相手に名前を付ける口
    結果.push((
        "contact_name",
        format!(
            "{:?}",
            口.contact_name(Parameters(warifu_mcp::ContactNameArgs {
                who: "PEERAAAA".to_owned(),
                name: "試験の相手".to_owned(),
            }))
            .await
        ),
    ));
    // 0.1.40：部屋の片付けの 3 つの口
    結果.push(("room_list", format!("{:?}", 口.room_list().await)));
    // 0.1.41：更新の口（返りの中身まで見る）
    let 更新 = 口.update_check().await;
    結果.push(("update_check", format!("{更新:?}")));
    let 更新の文 = 更新.as_deref().unwrap_or("");
    assert!(
        更新の文.contains("新しい版: 0.1.42") && 更新の文.contains("入れ替えは人が押します"),
        "update_check が偽の机の返りをそのまま言い直していない: {更新の文}"
    );
    // 0.1.55：画面の前に居ない人の承認の口（返りの中身まで見る）
    let 取った = 口
        .pass_take(Parameters(warifu_mcp::TakePassArgs {
            action: "inbox.open.raw".to_owned(),
            until_revoked: Some(true),
        }))
        .await;
    結果.push(("pass_take", format!("{取った:?}")));
    assert!(
        取った.as_deref().unwrap_or("").contains("許されました"),
        "pass_take が許したを言っていない: {取った:?}"
    );
    let 入れ替え = 口.update_install().await;
    結果.push(("update_install", format!("{入れ替え:?}")));
    assert!(
        入れ替え.as_deref().unwrap_or("").contains("0.1.56"),
        "update_install が入れる版を言っていない: {入れ替え:?}"
    );
    結果.push((
        "room_create",
        format!(
            "{:?}",
            口.room_create(Parameters(warifu_mcp::RoomCreateArgs {
                name: Some("2 台の試し".to_owned()),
            }))
            .await
        ),
    ));
    結果.push((
        "room_rename",
        format!(
            "{:?}",
            口.room_rename(Parameters(warifu_mcp::RoomRenameArgs {
                room: "ROOMAAAAAAAA".to_owned(),
                name: "試験の部屋".to_owned(),
            }))
            .await
        ),
    ));
    // **ファイルの口**（M8・12-25）。試しの机はファイルを扱わず断るので、断りが返ることまでを見る
    結果.push(("file_list", format!("{:?}", 口.file_list().await)));
    結果.push((
        "file_send",
        format!(
            "{:?}",
            口.file_send(Parameters(warifu_mcp::FileSendArgs {
                path: "/tmp/試しのファイル.txt".to_owned(),
                why: "試験".to_owned(),
                room: None,
                to: None,
            }))
            .await
        ),
    ));
    結果.push((
        "file_save",
        format!(
            "{:?}",
            口.file_save(Parameters(warifu_mcp::FileSaveArgs {
                id: 1,
                why: "試験".to_owned(),
            }))
            .await
        ),
    ));
    結果.push((
        "room_look",
        format!(
            "{:?}",
            口.room_look(Parameters(warifu_mcp::RoomLookArgs {
                room: "ROOMAAAAAAAA".to_owned(),
                icon: Some("star".to_owned()),
                color: Some("青".to_owned()),
                number: Some("3".to_owned()),
                reset: false,
            }))
            .await
        ),
    ));
    結果.push((
        "room_group_set",
        format!(
            "{:?}",
            口.room_group_set(Parameters(warifu_mcp::RoomGroupSetArgs {
                room: None,
                name: "男子".to_owned(),
                members: vec!["たろう".to_owned()],
            }))
            .await
        ),
    ));
    let 書いた = 口
        .room_describe(Parameters(warifu_mcp::RoomDescribeArgs {
            room: None,
            text: "朝の報告はこの部屋へ".to_owned(),
        }))
        .await;
    assert!(
        書いた
            .as_deref()
            .unwrap_or("")
            .contains("使い道を書きました"),
        "room_describe が書いたと言っていない: {書いた:?}"
    );
    結果.push(("room_describe", format!("{書いた:?}")));
    結果.push((
        "room_group_list",
        format!(
            "{:?}",
            口.room_group_list(Parameters(warifu_mcp::RoomGroupListArgs { room: None }))
                .await
        ),
    ));
    結果.push((
        "secret_list",
        format!(
            "{:?}",
            口.secret_list(Parameters(warifu_mcp::SecretListArgs { room: None }))
                .await
        ),
    ));
    結果.push((
        "secret_get",
        format!(
            "{:?}",
            口.secret_get(Parameters(warifu_mcp::SecretGetArgs {
                room: None,
                name: "dev/admin".to_owned(),
                why: "煙の確かめ".to_owned(),
                seconds: None,
            }))
            .await
        ),
    ));
    結果.push((
        "secret_wait",
        format!(
            "{:?}",
            口.secret_wait(Parameters(warifu_mcp::SecretWaitArgs {
                number: 7,
                seconds: Some(1),
            }))
            .await
        ),
    ));
    結果.push((
        "login_list",
        format!(
            "{:?}",
            口.login_list(Parameters(warifu_mcp::LoginListArgs {}))
                .await
        ),
    ));
    結果.push((
        "login_use",
        format!(
            "{:?}",
            口.login_use(Parameters(warifu_mcp::LoginUseArgs {
                name: "見本ショップ".to_owned(),
                why: "煙の確かめ".to_owned(),
                seconds: Some(1),
                number: None,
            }))
            .await
        ),
    ));
    let 押された = format!(
        "{:?}",
        口.login_use(Parameters(warifu_mcp::LoginUseArgs {
            name: "見本ショップ".to_owned(),
            why: "煙の確かめ".to_owned(),
            seconds: Some(1),
            number: Some(9),
        }))
        .await
    );
    結果.push((
        "room_group_delete",
        format!(
            "{:?}",
            口.room_group_delete(Parameters(warifu_mcp::RoomGroupDeleteArgs {
                room: None,
                name: "男子".to_owned(),
            }))
            .await
        ),
    ));
    結果.push((
        "room_leave",
        format!(
            "{:?}",
            口.room_leave(Parameters(warifu_mcp::RoomLeaveArgs {
                room: "ROOMAAAAAAAA".to_owned(),
            }))
            .await
        ),
    ));

    結果.push((
        "contact_add",
        format!(
            "{:?}",
            口.contact_add(Parameters(ContactAddArgs {
                address: "WARIFU1-AAAA".to_owned(),
                name: "試験の相手".to_owned(),
            }))
            .await
        ),
    ));

    // **contacts.add も使ったら消える**（0.1.33）。戸口も開けるので、2 回目は関所が断る
    let 二度目 = 口
        .contact_add(Parameters(ContactAddArgs {
            address: "WARIFU1-AAAA".to_owned(),
            name: "試験の相手".to_owned(),
        }))
        .await;
    assert!(
        format!("{二度目:?}").contains("contacts.add"),
        "2 回目の contact_add が通った: {二度目:?}"
    );

    結果.push((
        "urgent_call",
        format!(
            "{:?}",
            口.urgent_call(Parameters(UrgentArgs {
                to: "試験の相手".to_owned(),
                look_at: "ターミナル".to_owned(),
                task: "煙の確かめ".to_owned(),
                minutes: 5,
                from: "試験".to_owned(),
                where_to_look: "ターミナルの最後の行".to_owned(),
                seconds: Some(1),
            }))
            .await
        ),
    ));

    結果.push((
        "room_key_give",
        format!(
            "{:?}",
            口.room_key_give(Parameters(KeyGiveArgs {
                to: "試験の相手".to_owned(),
                why: "煙の確かめ".to_owned(),
                seconds: Some(1),
                room: None,
            }))
            .await
        ),
    ));

    for (名, 返り) in &結果 {
        時間切れでないこと(名, 返り);
    }
    // **預け物：頼んだだけでは値が返らず、押されたら（待つ口で）返る**（0.1.68）
    let 返り = |名: &str| {
        結果
            .iter()
            .find(|(n, _)| *n == 名)
            .expect("呼んだ")
            .1
            .clone()
    };
    assert!(
        返り("secret_list").contains("dev/admin"),
        "{}",
        返り("secret_list")
    );
    assert!(
        返り("secret_get").contains("番号 7") && !返り("secret_get").contains("smoke-value"),
        "{}",
        返り("secret_get")
    );
    assert!(
        返り("secret_wait").contains("smoke-value"),
        "{}",
        返り("secret_wait")
    );
    // **パスワード帳：一覧にパスワードは出ず、頼んだだけでは返らず、人が押したら返る**（0.1.69）
    assert!(
        返り("login_list").contains("見本ショップ")
            && 返り("login_list").contains("あなた宛て")
            && !返り("login_list").contains("smoke-pass"),
        "{}",
        返り("login_list")
    );
    assert!(
        返り("login_use").contains("番号 9") && !返り("login_use").contains("smoke-pass"),
        "{}",
        返り("login_use")
    );
    assert!(
        押された.contains("smoke-pass") && 押された.contains("試験の人"),
        "{押された}"
    );
    // **送った返りに、その通の Message-ID が付く**（0.1.59・送信済みと突き合わせるため）
    let 送った = &結果
        .iter()
        .find(|(名, _)| *名 == "mail_send")
        .expect("呼んだ")
        .1;
    assert!(
        送った.contains("Message-ID <") && 送った.contains("@warifu.local>"),
        "{送った}"
    );

    // **呼び残しを、機械が数える** —— 口を足したら、ここに 1 行足すまで落ちる
    let 呼んだ: std::collections::BTreeSet<&str> = 結果.iter().map(|(名, _)| *名).collect();
    let 全部: std::collections::BTreeSet<String> = Warifu::tool_names().into_iter().collect();
    // **この試験で呼べないもの**（引数に実物が要る）——**理由を書いて外す**
    let 外す: std::collections::BTreeSet<&str> = [
        // 受信箱の中身に依る（**段ごとの試験が `gate.rs` に在る**）
        "inbox_open",
        // 受信箱の添付と書く先のフォルダに依る（**`gate.rs` に在る**）
        "inbox_save",
        // 受信箱の中身（Message-ID）と判定の置き場に依る（**`gate.rs` に在る**・0.1.64）
        "mail_judge",
        // 送信済みの中身に依る（**`gate.rs` に在る**）
        "sent_open",
        // 予定表の窓に依る（**`gate.rs` に在る**）
        "calendar_slots",
    ]
    .into_iter()
    .collect();
    let 呼び残し: Vec<&String> = 全部
        .iter()
        .filter(|名| !呼んだ.contains(名.as_str()) && !外す.contains(名.as_str()))
        .collect();
    assert!(
        呼び残し.is_empty(),
        "**呼んでいない口が在る**（足したら、この試験にも 1 行足す）: {呼び残し:?}"
    );

    drop(口);
    let 机が受けた = tokio::time::timeout(std::time::Duration::from_secs(5), 机)
        .await
        .expect("机が閉じること")
        .expect("机が落ちていないこと");
    // **机まで届いていることも見る**（返事だけ作って、送っていない形を防ぐ）
    assert!(
        机が受けた.iter().any(|x| x.contains("招く")),
        "机まで届いていない: {机が受けた:?}"
    );
    assert!(
        机が受けた.iter().any(|x| x.contains("声")),
        "声の頼みが机まで届いていない: {机が受けた:?}"
    );
    assert!(
        机が受けた.iter().any(|x| x.contains("書き出す")),
        "書き出す頼みが机まで届いていない: {机が受けた:?}"
    );
    assert!(
        机が受けた.iter().any(|x| x.contains("呼ぶ")),
        "呼ぶ頼みが机まで届いていない: {机が受けた:?}"
    );
    assert!(
        机が受けた.iter().any(|x| x.contains("入る")),
        "入る頼みが机まで届いていない: {机が受けた:?}"
    );
    let _ = std::fs::remove_dir_all(&控え);
}
