//! **ファイルの欠片を、会議の知らせとして運ぶ**（M8・12-25）。

use warifu_meeting::file_piece::{FILE_PIECE_MAX, 分ける};
use warifu_meeting::{MeetingId, Notice};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

#[test]
fn ファイルの欠片は_知らせに詰めて読むと_同じ欠片に戻る() {
    let 部屋 = MeetingId::generate();
    let 中身 = vec![5u8; FILE_PIECE_MAX + 3];
    for 欠片 in 分ける(
        鍵(1),
        Some("見積くん".to_owned()),
        None,
        [4; 16],
        "見積.md",
        &中身,
    )
    .unwrap()
    {
        let 知らせ = Notice::ファイル {
            meeting: 部屋,
            欠片,
        };
        let 読んだ = Notice::from_intent(&知らせ.to_intent().unwrap()).unwrap();
        assert_eq!(読んだ, 知らせ);
        assert_eq!(読んだ.meeting(), 部屋);
    }
}
