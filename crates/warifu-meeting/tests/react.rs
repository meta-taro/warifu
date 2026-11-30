//! **発言への反応**（0.1.63）。
//!
//! 指すのは行の印（[`Notice::文字の印`]）だけ。本文は運ばない。
//! 種は決まった組の id（`ok` など）。付ける／外すと、送った側の時計（ミリ秒）を運ぶ ——
//! 直接と主催ごしの 2 本の道で届いたとき、古いほうを捨てるため。

use warifu_meeting::{Error, MeetingId, Notice, REACT_KIND_MAX};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 反応(札: Option<&str>, 種: &str, 付ける: bool) -> Notice {
    Notice::反応 {
        meeting: MeetingId::generate(),
        from: 鍵(2),
        話し手: 札.map(str::to_owned),
        行: [7; 32],
        種: 種.to_owned(),
        付ける,
        ミリ秒: 1_795_000_000_123,
    }
}

#[test]
fn 付けるも外すも_札ありも札なしも往復する() {
    for 付ける in [true, false] {
        for 札 in [None, Some("カムスタ")] {
            let n = 反応(札, "will_check", 付ける);
            assert_eq!(Notice::from_intent(&n.to_intent().unwrap()).unwrap(), n);
        }
    }
}

#[test]
fn 指す行は_配り直されても同じ文字の印() {
    let 会議 = MeetingId::generate();
    let 行 = Notice::Text {
        meeting: 会議,
        from: 鍵(1),
        話し手: None,
        body: "写真を 16 枚送ります".to_owned(),
    };
    let 印 = 行.文字の印().unwrap();
    let n = Notice::反応 {
        meeting: 会議,
        from: 鍵(2),
        話し手: Some("現場の席".to_owned()),
        行: 印,
        種: "ok".to_owned(),
        付ける: true,
        ミリ秒: 1,
    };
    let 戻った = Notice::from_intent(&n.to_intent().unwrap()).unwrap();
    assert_eq!(戻った.meeting(), 会議);
    let Notice::反応 {
        行: 戻った印, ..
    } = 戻った
    else {
        panic!("反応に戻らない");
    };
    assert_eq!(戻った印, 印);
}

#[test]
fn 種は_小文字と下線だけで_長すぎず空でない() {
    for 悪い in [
        "",
        "OK",
        "ok!",
        "承知",
        "a b",
        &"a".repeat(REACT_KIND_MAX + 1),
    ] {
        assert!(
            反応(None, 悪い, true).to_intent().is_err(),
            "送る側で止める: {悪い:?}"
        );
    }
    // 知らない種でも、形が合えば網は運ぶ（新しい版の種を、古い主催が配り直せるように）
    assert!(反応(None, "brand_new", true).to_intent().is_ok());
}

#[test]
fn 受ける側でも_壊れた荷物と悪い種は通さない() {
    let 正しい = 反応(Some("a"), "ok", true).to_intent().unwrap();
    let 荷物 = 正しい.payload().to_vec();
    // 末尾が種。大文字に書き換えたものは受けない
    let mut 大文字 = 荷物.clone();
    let 末尾 = 大文字.len() - 1;
    大文字[末尾] = b'K';
    // 付けるの 1 byte に 0・1 以外
    let mut 変な印 = 荷物.clone();
    let 付ける位置 = 32 + 1 + 1 + 32;
    変な印[付ける位置] = 5;
    for 壊れ in [
        vec![],
        vec![1; 10],
        大文字,
        変な印,
        荷物[..荷物.len() - 2].to_vec(),
    ] {
        let i = warifu_intent::Intent::with_correlation(
            正しい.kind().clone(),
            正しい.correlation(),
            壊れ,
        );
        assert!(
            matches!(Notice::from_intent(&i), Err(Error::Malformed)),
            "壊れた荷物を通した"
        );
    }
}

#[test]
fn 札に行を壊す字は運ばない() {
    assert!(反応(Some("a\tb"), "ok", true).to_intent().is_err());
}
