//! **主催が客を外したと告げる**（0.1.67）。
//!
//! `Leave` は「主催が居ない・名簿に居ない」とも読めるので、客は入り直しに回っていた。
//! 外したことは別の知らせで告げる。古い版は知らない知らせとして読み飛ばす。

use warifu_meeting::{Error, MeetingId, Notice};

#[test]
fn 外したはそのまま往復し_leaveとは別の種になる() {
    let 部屋 = MeetingId::generate();
    let n = Notice::外した { meeting: 部屋 };
    let i = n.to_intent().unwrap();
    assert_eq!(Notice::from_intent(&i).unwrap(), n);
    assert_eq!(n.meeting(), 部屋);
    let 抜ける = Notice::Leave { meeting: 部屋 }.to_intent().unwrap();
    assert_ne!(i.kind(), 抜ける.kind(), "古い版が Leave と取り違えない");
}

#[test]
fn 荷物の付いた外したは通さない() {
    let 正しい = Notice::外した {
        meeting: MeetingId::generate(),
    }
    .to_intent()
    .unwrap();
    let 作った = warifu_intent::Intent::with_correlation(
        正しい.kind().clone(),
        正しい.correlation(),
        vec![1],
    );
    assert!(matches!(
        Notice::from_intent(&作った),
        Err(Error::Malformed)
    ));
}
