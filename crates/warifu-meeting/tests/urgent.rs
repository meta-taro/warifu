//! **急ぎ（汽笛）**（0.1.77）。呼ぶ側の用件と、受けた側の答え。
//!
//! 直接の線でだけ運ぶ知らせ。古い版は知らない知らせとして読み飛ばす（呼んでも何も返らない）。

use warifu_meeting::{Error, MeetingId, Notice, URGENT_FIELD_MAX, 急ぎの種, 急ぎの返事};

fn 鍵(seed: u8) -> warifu_core::PublicKey {
    warifu_core::Seed::from_bytes([seed; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

fn 知らせ(種: 急ぎの種) -> Notice {
    Notice::急ぎ {
        meeting: MeetingId::generate(),
        from: 鍵(1),
        宛: 鍵(2),
        種,
    }
}

fn 往復(n: &Notice) -> Result<Notice, Error> {
    Notice::from_intent(&n.to_intent()?)
}

fn 呼ぶ(やること: &str) -> 急ぎの種 {
    急ぎの種::呼ぶ {
        番号: 7,
        場所: "スマホの SMS".to_owned(),
        やること: やること.to_owned(),
        期限: 1_800_000_540,
        誰から: "進行役".to_owned(),
        見る場所: "携帯の SMS".to_owned(),
    }
}

#[test]
fn 呼ぶ知らせと答えはどれも往復する() {
    let mut 種たち = vec![呼ぶ("認証コードを電話で伝える")];
    for 返事 in [
        急ぎの返事::鳴らしている,
        急ぎの返事::見た,
        急ぎの返事::無理,
        急ぎの返事::期限切れ,
        急ぎの返事::居ない(900),
        急ぎの返事::届かない("許されていない相手です".to_owned()),
    ] {
        種たち.push(急ぎの種::答える { 番号: 7, 返事 });
    }
    for 種 in 種たち {
        let n = 知らせ(種);
        assert_eq!(往復(&n).unwrap(), n);
    }
}

#[test]
fn 空の欄と長すぎる欄と改行は運ばない() {
    assert!(知らせ(呼ぶ("")).to_intent().is_err());
    assert!(
        知らせ(呼ぶ(&"あ".repeat(URGENT_FIELD_MAX)))
            .to_intent()
            .is_err()
    );
    assert!(知らせ(呼ぶ("1\n2")).to_intent().is_err());
    assert!(
        知らせ(急ぎの種::答える {
            番号: 1,
            返事: 急ぎの返事::届かない(String::new()),
        })
        .to_intent()
        .is_err()
    );
}

#[test]
fn 宛と差出人は荷物から読み戻せる() {
    let n = 知らせ(呼ぶ("見る"));
    let Notice::急ぎ { from, 宛, .. } = 往復(&n).unwrap() else {
        panic!("急ぎとして読めない");
    };
    assert_eq!(from, 鍵(1));
    assert_eq!(宛, 鍵(2));
}
