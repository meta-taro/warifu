//! **画面を見る**（0.1.75）。見る側の頼み・見せる側の断り・画面の 1 枚・やめる。
//!
//! 直接の線でだけ運ぶ知らせ。古い版は知らない知らせとして読み飛ばす。

use warifu_meeting::{Error, MeetingId, Notice, SCREEN_FRAME_MAX, SCREEN_REASON_MAX, 画面の種};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 知らせ(種: 画面の種) -> Notice {
    Notice::画面 {
        meeting: MeetingId::generate(),
        from: 鍵(1),
        宛: 鍵(2),
        種,
    }
}

fn 往復(n: &Notice) -> Result<Notice, Error> {
    Notice::from_intent(&n.to_intent()?)
}

fn jpeg(大きさ: usize) -> Vec<u8> {
    let mut 絵 = vec![0xFF, 0xD8, 0xFF];
    絵.resize(大きさ, 0);
    絵
}

#[test]
fn 画面の知らせは4種とも往復する() {
    for 種 in [
        画面の種::頼む,
        画面の種::断る("任せる相手ではありません".to_owned()),
        画面の種::一枚(jpeg(1000)),
        画面の種::止める,
    ] {
        let n = 知らせ(種);
        assert_eq!(往復(&n).unwrap(), n);
    }
}

#[test]
fn 大きすぎる1枚と_jpeg_でない1枚は送れない() {
    assert!(
        知らせ(画面の種::一枚(jpeg(SCREEN_FRAME_MAX)))
            .to_intent()
            .is_ok()
    );
    assert!(
        知らせ(画面の種::一枚(jpeg(SCREEN_FRAME_MAX + 1)))
            .to_intent()
            .is_err()
    );
    assert!(
        知らせ(画面の種::一枚(b"\x89PNG....".to_vec()))
            .to_intent()
            .is_err()
    );
}

#[test]
fn 空や長すぎる訳_行を壊す訳では断れない() {
    assert!(知らせ(画面の種::断る(String::new())).to_intent().is_err());
    assert!(
        知らせ(画面の種::断る("あ".repeat(SCREEN_REASON_MAX)))
            .to_intent()
            .is_err()
    );
    assert!(
        知らせ(画面の種::断る("一行目\n二行目".to_owned()))
            .to_intent()
            .is_err()
    );
}

// ─── 操作（0.1.75・2 段目）────────────────────────────

use warifu_meeting::{SCREEN_KEY_MAX, SCREEN_TEXT_MAX, 修飾, 押すボタン, 画面の入力};

#[test]
fn 操作の知らせは5種とも往復する() {
    for 種 in [
        画面の種::操作を頼む,
        画面の種::操作を始めた,
        画面の種::操作を断る("この機械は操作を許していません".to_owned()),
        画面の種::操作をやめる,
        画面の種::入力(画面の入力::動かす { x: 0, y: u16::MAX }),
        画面の種::入力(画面の入力::ボタン {
            押す: true,
            ボタン: 押すボタン::右,
            x: 100,
            y: 200,
        }),
        画面の種::入力(画面の入力::回す { 縦: -3, 横: 2 }),
        画面の種::入力(画面の入力::キー {
            名: "ArrowLeft".to_owned(),
            修飾: 修飾::SHIFT | 修飾::主,
        }),
        画面の種::入力(画面の入力::文字("こんにちは abc".to_owned())),
    ] {
        let n = 知らせ(種);
        assert_eq!(往復(&n).unwrap(), n);
    }
}

#[test]
fn 空や長すぎるキーの名_行を壊す文字は運ばない() {
    let キー = |名: &str| {
        知らせ(画面の種::入力(画面の入力::キー {
            名: 名.to_owned(),
            修飾: 0,
        }))
        .to_intent()
    };
    assert!(キー("Enter").is_ok());
    assert!(キー("").is_err());
    assert!(キー(&"a".repeat(SCREEN_KEY_MAX + 1)).is_err());
    assert!(キー("あ").is_err(), "キーの名は ASCII だけ");
    let 文字 = |s: &str| 知らせ(画面の種::入力(画面の入力::文字(s.to_owned()))).to_intent();
    assert!(文字("日本語").is_ok());
    assert!(文字("").is_err());
    assert!(文字(&"a".repeat(SCREEN_TEXT_MAX + 1)).is_err());
    assert!(文字("一行目\n二行目").is_err(), "改行は Enter のキーで送る");
}
