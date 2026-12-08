//! **部屋の使い道**（0.1.69）。
//!
//! 主催が書いた「この部屋で何を話すか」を、居る人みんなへ運ぶ。
//! 改行は通す（箇条書きで書くため）。ほかの制御文字と、長すぎる文は運ばない。

use warifu_meeting::{Error, MeetingId, Notice, ROOM_PURPOSE_MAX};

fn 書く(文: &str) -> Notice {
    Notice::部屋の使い道 {
        meeting: MeetingId::generate(),
        文: 文.to_owned(),
    }
}

#[test]
fn 改行を含む文も_空の文も_そのまま往復する() {
    for 文 in [
        "朝の報告はこの部屋へ。\n- 話さないこと：お客の名前\n- 役：PC-A は見積",
        "",
        &"あ".repeat(ROOM_PURPOSE_MAX),
    ] {
        let n = 書く(文);
        let 戻り = Notice::from_intent(&n.to_intent().unwrap()).unwrap();
        assert_eq!(戻り, n);
    }
}

#[test]
fn 長すぎる文と_改行のほかの制御文字は組まない() {
    for 文 in [
        "あ".repeat(ROOM_PURPOSE_MAX + 1),
        "タブ\tは通さない".to_owned(),
        "CR\r\nは通さない".to_owned(),
    ] {
        assert!(
            matches!(書く(&文).to_intent(), Err(Error::Malformed)),
            "組んでしまった: {文:?}"
        );
    }
}

fn 塊を差し替える(荷物: Vec<u8>) -> warifu_intent::Intent {
    let 正しい = 書く("使い道").to_intent().unwrap();
    warifu_intent::Intent::with_correlation(正しい.kind().clone(), 正しい.correlation(), 荷物)
}

#[test]
fn 読めない塊と_長すぎる塊は捨てる() {
    let 長い = "あ".repeat(ROOM_PURPOSE_MAX + 1).into_bytes();
    for 荷物 in [vec![0xff, 0xfe], b"a\tb".to_vec(), 長い] {
        assert!(
            matches!(
                Notice::from_intent(&塊を差し替える(荷物.clone())),
                Err(Error::Malformed)
            ),
            "通してしまった: {} バイト",
            荷物.len()
        );
    }
}
