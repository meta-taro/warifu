//! **部屋の預け物の便**（0.1.68）。開けられない封を、決めた相手の機械へ運ぶ。荷は読まない。

use warifu_meeting::{Error, MeetingId, Notice, VAULT_MAX};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 便(荷: Vec<u8>) -> Notice {
    Notice::預け物 {
        meeting: MeetingId::generate(),
        from: 鍵(1),
        宛: 鍵(2),
        荷,
    }
}

#[test]
fn 便は往復し_出した機械と宛を取り違えない() {
    for n in [便(vec![1]), 便(vec![7; VAULT_MAX])] {
        let 戻った = Notice::from_intent(&n.to_intent().unwrap()).unwrap();
        assert_eq!(戻った, n);
        assert_eq!(戻った.meeting(), n.meeting());
    }
}

#[test]
fn 空の荷と大きすぎる荷は運ばない() {
    assert!(matches!(便(Vec::new()).to_intent(), Err(Error::Malformed)));
    assert!(matches!(
        便(vec![0; VAULT_MAX + 1]).to_intent(),
        Err(Error::Malformed)
    ));
}
