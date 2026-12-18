//! **ルームの印を、居る人みんなで持つ**（0.1.76）。アイコン・色・番号。
//!
//! 印は人が決めるもので、秘密ではない。ただし**行と欄を壊すものは運ばない。**

use warifu_meeting::{Error, MeetingId, Notice, ROOM_LOOK_NUMBER_MAX, ROOM_LOOK_WORD_MAX};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 印(アイコン: &str, 色: &str, 番号: &str) -> Notice {
    Notice::ルームの印 {
        meeting: MeetingId::generate(),
        from: 鍵(1),
        アイコン: アイコン.to_owned(),
        色: 色.to_owned(),
        番号: 番号.to_owned(),
    }
}

fn 往復(n: &Notice) -> Notice {
    Notice::from_intent(&n.to_intent().unwrap()).unwrap()
}

#[test]
fn 印がそのまま往復する() {
    for n in [
        印("star", "blue", "3"),
        印("chat", "none", ""),
        印("", "", ""),
    ] {
        assert_eq!(往復(&n), n);
    }
    // 番号は日本語でも運ぶ（「三」「Ａ」など）
    let n = 印("", "", "三");
    assert_eq!(往復(&n), n);
}

#[test]
fn 行を壊すものと名に使えない字は運ばない() {
    for n in [
        印("st\nar", "blue", "1"),
        印("star", "Blue", "1"),
        印("star", "blue", "1\n2"),
        印("star", "blue", "\t"),
        印("星", "blue", "1"),
        印(&"a".repeat(ROOM_LOOK_WORD_MAX + 1), "blue", "1"),
        印("star", "blue", &"1".repeat(ROOM_LOOK_NUMBER_MAX + 1)),
    ] {
        assert!(
            matches!(n.to_intent(), Err(Error::Malformed)),
            "通してしまった: {n:?}"
        );
    }
}

#[test]
fn 届いた塊でも同じ検めをする() {
    let 正しい = 印("star", "blue", "3").to_intent().unwrap();
    let mut 荷物 = 正しい.payload().to_vec();
    荷物.extend_from_slice(b"\nextra");
    let 作った =
        warifu_intent::Intent::with_correlation(正しい.kind().clone(), 正しい.correlation(), 荷物);
    assert!(matches!(
        Notice::from_intent(&作った),
        Err(Error::Malformed)
    ));
    let 短い = warifu_intent::Intent::with_correlation(
        正しい.kind().clone(),
        正しい.correlation(),
        vec![0; 10],
    );
    assert!(matches!(Notice::from_intent(&短い), Err(Error::Malformed)));
}
