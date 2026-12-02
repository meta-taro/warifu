//! **部屋の組**（0.1.67・`@男子` のような組での呼び）。
//!
//! 組は名前と、入れた呼び名の並び。誰が決めてもよく、主催が配る。面々が空なら消す。
//! 古い版は知らない知らせとして読み飛ばす（`meeting.*` の知らない種は `NotMeeting`）。

use warifu_core::PublicKey;
use warifu_meeting::{Error, GROUP_MEMBERS_MAX, GROUP_NAME_MAX, MeetingId, Notice};

fn 鍵() -> PublicKey {
    warifu_core::Seed::from_bytes([3; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 組(名前: &str, 面々: &[&str]) -> Notice {
    Notice::部屋の組 {
        meeting: MeetingId::generate(),
        from: 鍵(),
        名前: 名前.to_owned(),
        面々: 面々.iter().map(|m| (*m).to_owned()).collect(),
    }
}

#[test]
fn 組はそのまま往復する_空白や括弧の入った呼び名も() {
    let n = 組("男子", &["たろう", "dbboard（mac mini）", "mac mini"]);
    let i = n.to_intent().unwrap();
    assert_eq!(Notice::from_intent(&i).unwrap(), n);
}

#[test]
fn 面々が空の組は_消したこととして往復する() {
    let n = 組("女子", &[]);
    let i = n.to_intent().unwrap();
    assert_eq!(Notice::from_intent(&i).unwrap(), n);
}

#[test]
fn 名前が空_長すぎる_改行を含む組は組めない() {
    assert!(組("", &["たろう"]).to_intent().is_err());
    assert!(組(" ", &["たろう"]).to_intent().is_err());
    assert!(
        組(&"あ".repeat(GROUP_NAME_MAX), &["たろう"])
            .to_intent()
            .is_err()
    );
    assert!(組("男\n子", &["たろう"]).to_intent().is_err());
    assert!(
        組("男子", &["た\nろう"]).to_intent().is_err(),
        "改行でつなぐので、面々にも入れない"
    );
    assert!(組("男子", &[""]).to_intent().is_err());
    let 多すぎ: Vec<String> = (0..=GROUP_MEMBERS_MAX).map(|n| format!("人{n}")).collect();
    let 多すぎ: Vec<&str> = 多すぎ.iter().map(String::as_str).collect();
    assert!(組("男子", &多すぎ).to_intent().is_err());
}

#[test]
fn 壊れた組の荷物は通さない() {
    let 正しい = 組("男子", &["たろう"]).to_intent().unwrap();
    // 名前の長さが荷物より長い
    let mut 長すぎる名 = 正しい.payload().to_vec();
    長すぎる名[32] = 200;
    for 荷物 in [vec![1u8; 10], vec![], 長すぎる名] {
        let 作った = warifu_intent::Intent::with_correlation(
            正しい.kind().clone(),
            正しい.correlation(),
            荷物,
        );
        assert!(matches!(
            Notice::from_intent(&作った),
            Err(Error::Malformed)
        ));
    }
}

#[test]
fn 組はほかの種と別で_古い版は知らない種として読み飛ばす() {
    let 部屋 = MeetingId::generate();
    let i = 組("男子", &["たろう"]).to_intent().unwrap();
    for 他 in [
        Notice::RoomName {
            meeting: 部屋,
            from: 鍵(),
            名前: "男子".to_owned(),
        },
        Notice::Leave { meeting: 部屋 },
    ] {
        assert_ne!(i.kind(), 他.to_intent().unwrap().kind());
    }
    // **古い版の読み方**：知らない `meeting.*` は `NotMeeting` で捨てる（受け口は `continue` する）。
    // 新しい種を、まだ無い種と同じ形で作って確かめる
    let まだ無い = warifu_intent::Intent::with_correlation(
        warifu_intent::Kind::new("meeting.zznotyet").unwrap(),
        i.correlation(),
        i.payload().to_vec(),
    );
    assert!(matches!(
        Notice::from_intent(&まだ無い),
        Err(Error::NotMeeting)
    ));
}
