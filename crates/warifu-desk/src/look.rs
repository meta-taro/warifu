//! **ルームの印の言葉**（0.1.76）。アイコン・色・番号として選べるものと、口で言える名前。
//!
//! 画面（`room-look.ts` の `選べるアイコン`・`選べる色`）と同じ並び。
//! 本体（エージェントへの言い方・元の形）とエージェントの口（`room_look`）が、ここを共に使う。
//! エージェントは英語の名（`blue`）でも、`room_list` に出る日本語（`青`）でも書ける。

/// 選べるアイコン（画面の `選べるアイコン` と同じ並び）と、口で言う名前。
pub const 印のアイコン: [(&str, &str); 12] = [
    ("chat", "吹き出し"),
    ("folder", "フォルダ"),
    ("people", "人"),
    ("star", "星"),
    ("flag", "旗"),
    ("book", "本"),
    ("calendar", "暦"),
    ("mail", "封筒"),
    ("key", "鍵"),
    ("desk", "デスク"),
    ("camera", "カメラ"),
    ("image", "絵"),
];

/// 選べる色（画面の `選べる色` と同じ並び）と、口で言う名前。ほかに `none`（色なし）が選べる。
pub const 印の色: [(&str, &str); 6] = [
    ("brown", "茶"),
    ("green", "緑"),
    ("yellow", "黄"),
    ("red", "赤"),
    ("blue", "青"),
    ("gray", "灰"),
];

/// 色なしの名。
pub const 色なし: (&str, &str) = ("none", "色なし");

/// 番号の上限（文字）。画面の `番号の長さ` と同じ。
pub const 印の番号の上限: usize = 4;

/// **アイコンの名を引く**（英語の名か、口で言う名前）。知らない名なら `None`。
#[must_use]
pub fn アイコンを引く(語: &str) -> Option<&'static str> {
    let 語 = 語.trim();
    印のアイコン
        .iter()
        .find(|(英, 和)| 英.eq_ignore_ascii_case(語) || *和 == 語)
        .map(|(英, _)| *英)
}

/// **色の名を引く**（英語の名か、口で言う名前。`none`・`色なし` も）。知らない名なら `None`。
#[must_use]
pub fn 色を引く(語: &str) -> Option<&'static str> {
    let 語 = 語.trim();
    印の色
        .iter()
        .chain(std::iter::once(&色なし))
        .find(|(英, 和)| 英.eq_ignore_ascii_case(語) || *和 == 語)
        .map(|(英, _)| *英)
}

/// **番号として置けるか。**空は通す（番号を外す）。前後の空白は落とす。
///
/// # Errors
/// [`印の番号の上限`] より長いか、空白のほかの制御文字・タブ・改行を含むとき。
pub fn 番号を検める(番号: &str) -> Result<String, String> {
    let 番号 = 番号.trim();
    let 数 = 番号.chars().count();
    if 数 > 印の番号の上限 {
        return Err(format!(
            "番号は {印の番号の上限} 文字までです（{数} 文字ありました）"
        ));
    }
    if 番号.chars().any(char::is_control) {
        return Err("番号に改行やタブは使えません".to_owned());
    }
    Ok(番号.to_owned())
}

/// 選べるアイコンを口で言う一覧（`星（star）・旗（flag）…`）。断りの文に添える。
#[must_use]
pub fn アイコンの一覧() -> String {
    印のアイコン
        .iter()
        .map(|(英, 和)| format!("{和}（{英}）"))
        .collect::<Vec<_>>()
        .join("・")
}

/// 選べる色を口で言う一覧（`茶（brown）・…・色なし（none）`）。断りの文に添える。
#[must_use]
pub fn 色の一覧() -> String {
    印の色
        .iter()
        .chain(std::iter::once(&色なし))
        .map(|(英, 和)| format!("{和}（{英}）"))
        .collect::<Vec<_>>()
        .join("・")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 英語の名でも_口で言う名前でも引ける() {
        assert_eq!(アイコンを引く("star"), Some("star"));
        assert_eq!(アイコンを引く("Star"), Some("star"));
        assert_eq!(アイコンを引く("星"), Some("star"));
        assert_eq!(アイコンを引く(" 封筒 "), Some("mail"));
        assert_eq!(アイコンを引く("rocket"), None);
        assert_eq!(色を引く("blue"), Some("blue"));
        assert_eq!(色を引く("青"), Some("blue"));
        assert_eq!(色を引く("色なし"), Some("none"));
        assert_eq!(色を引く("NONE"), Some("none"));
        assert_eq!(色を引く("紫"), None);
    }

    #[test]
    fn 番号は4文字まで_空は外す_改行は受けない() {
        assert_eq!(番号を検める(" 3 ").unwrap(), "3");
        assert_eq!(番号を検める("A-12").unwrap(), "A-12");
        assert_eq!(番号を検める("").unwrap(), "");
        assert!(番号を検める("12345").is_err());
        assert!(番号を検める("1\n2").is_err());
        assert!(番号を検める("1\t2").is_err());
    }

    #[test]
    fn 一覧は断りの文に添えられる形() {
        assert!(アイコンの一覧().starts_with("吹き出し（chat）・"));
        assert!(色の一覧().ends_with("色なし（none）"));
    }
}
