//! **リンクの札**（0.1.75）。発言に書いた URL の先の題・説明・サイト名・小さな絵。
//!
//! 送った機械が先を読んで作り、発言とは別の知らせで配る（受けた機械は URL の先へ行かない）。
//! 指すのは行の印（[`Notice::文字の印`]）だけ。古い版は知らない知らせとして読み飛ばす。

use warifu_meeting::{
    Error, LINK_CARD_DESC_MAX, LINK_CARD_IMAGE_MAX, LINK_CARD_TITLE_MAX, LINK_CARD_URL_MAX,
    MeetingId, Notice,
};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 札(画像: Vec<u8>) -> Notice {
    Notice::リンクの札 {
        meeting: MeetingId::generate(),
        from: 鍵(1),
        行: [7; 32],
        url: "https://example.com/page?a=1".to_owned(),
        題: "見本のページ".to_owned(),
        説明: "見本の説明です。".to_owned(),
        サイト: "Example".to_owned(),
        画像,
    }
}

fn 往復(n: &Notice) -> Result<Notice, Error> {
    Notice::from_intent(&n.to_intent()?)
}

#[test]
fn リンクの札は往復し_会議を取り違えない() {
    let 絵 = [&[0xFF, 0xD8, 0xFF][..], &[0; 100]].concat();
    for n in [札(Vec::new()), 札(絵)] {
        let 戻った = 往復(&n).unwrap();
        assert_eq!(戻った, n);
        assert_eq!(戻った.meeting(), n.meeting());
    }
}

#[test]
fn 長すぎる欄と_絵でない中身は送らない() {
    let Notice::リンクの札 {
        meeting,
        from,
        行,
        url,
        題,
        説明,
        サイト,
        ..
    } = 札(Vec::new())
    else {
        unreachable!()
    };
    let 作る = |url: String, 題: String, 説明: String, サイト: String, 画像: Vec<u8>| {
        Notice::リンクの札 {
            meeting,
            from,
            行,
            url,
            題,
            説明,
            サイト,
            画像,
        }
    };
    let 壊れ = [
        作る(
            format!("https://e.com/{}", "a".repeat(LINK_CARD_URL_MAX)),
            題.clone(),
            説明.clone(),
            サイト.clone(),
            vec![],
        ),
        作る(
            url.clone(),
            "題".repeat(LINK_CARD_TITLE_MAX),
            説明.clone(),
            サイト.clone(),
            vec![],
        ),
        作る(
            url.clone(),
            題.clone(),
            "説".repeat(LINK_CARD_DESC_MAX),
            サイト.clone(),
            vec![],
        ),
        作る(
            url.clone(),
            題.clone(),
            説明.clone(),
            "s".repeat(256),
            vec![],
        ),
        作る(
            url.clone(),
            題.clone(),
            説明.clone(),
            サイト.clone(),
            vec![0xFF, 0xD8, 0xFF]
                .into_iter()
                .chain(vec![0; LINK_CARD_IMAGE_MAX])
                .collect(),
        ),
        作る(
            url.clone(),
            題.clone(),
            説明.clone(),
            サイト.clone(),
            b"<svg>".to_vec(),
        ),
        作る(
            "ftp://e.com/".to_owned(),
            題.clone(),
            説明.clone(),
            サイト.clone(),
            vec![],
        ),
        作る(
            url.clone(),
            "題\u{0}".to_owned(),
            説明.clone(),
            サイト.clone(),
            vec![],
        ),
        作る(url, String::new(), String::new(), サイト, vec![]),
    ];
    for n in 壊れ {
        assert!(matches!(n.to_intent(), Err(Error::Malformed)), "{n:?}");
    }
}

#[test]
fn 受ける側でも_切れた荷物は通さない() {
    let 正しい = 札(Vec::new()).to_intent().unwrap();
    let 荷 = 正しい.payload();
    for 壊れ in [vec![], 荷[..40].to_vec(), 荷[..荷.len() - 1].to_vec()] {
        let i = warifu_intent::Intent::with_correlation(
            正しい.kind().clone(),
            正しい.correlation(),
            壊れ,
        );
        assert!(matches!(Notice::from_intent(&i), Err(Error::Malformed)));
    }
}
