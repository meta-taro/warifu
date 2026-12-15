//! **ほかの PC の席を `@` で呼んだ発言が、読まれたか**（0.1.69）。
//!
//! 呼んだ側の席は、10 分たっても相手が読んでいなければ次の `chat_read` の頭で知らされる（`followup`）。
//! ところが数えていたのは同じ PC の席だけで、ほかの PC の席を呼んだときは、読まれなくても何も言われなかった。
//!
//! ほかの PC の席は、自分を呼んだ行を読むと［受けました］（`受け方::読んだ`・`ack`）を返す。
//! 既読を網の向こうへ出すのではない —— **呼ばれた行に、呼ばれた席が返す受けた**だけを使う。
//!
//! - 流したとき：本文で名指しした、ほかの PC の席（この部屋で発言を見たことのある名）を控える
//! - 受けたが届いたとき：その席を「読んだ」に入れる
//! - 机の `Status` は、この 2 つを届いた先・読んだに足して返す（`chat_status` と 10 分の知らせが、そのまま使う）
//!
//! 一度も発言を見ていない席の名は分からないので、数えない（知らせが無いだけで、今までと同じ）。

use std::collections::BTreeMap;
use std::sync::Mutex;

/// 覚えておく発言の数（机の `覚える発言` と同じ）。**溜め込む所にしない。**
const 覚える発言: usize = 200;

/// 発言ごとに、名指ししたほかの PC の席の名。
static 呼んだ: Mutex<BTreeMap<u64, Vec<String>>> = Mutex::new(BTreeMap::new());

/// 発言ごとに、受けた（読んだ）を返したほかの PC の席の名。
static 読んだ: Mutex<BTreeMap<u64, Vec<String>>> = Mutex::new(BTreeMap::new());

/// **本文で名指しした、ほかの PC の席の名**（出てきた順・重ねない）。
///
/// - `差出人たち`：この機械に届いた発言の差出人（`鍵の頭…（席の名）`）
/// - `この機械`：この機械の鍵（全文）。頭が合う差出人は、この PC の席なので外す（そちらは机が数える）
#[must_use]
pub fn ほかの席で呼んだ名<'a>(
    本文: &str,
    差出人たち: impl IntoIterator<Item = &'a str>,
    この機械: &str,
) -> Vec<String> {
    let mut 名たち: Vec<String> = Vec::new();
    for 差出人 in 差出人たち {
        let Some((頭, 札)) = crate::mention_room::席の名札を分ける(差出人) else {
            continue;
        };
        if この機械.starts_with(頭) || 名たち.iter().any(|n| n == 札) {
            continue;
        }
        if warifu_desk::名指しで宛てられたか(
            本文,
            &warifu_desk::呼べる名に広げる(&[札.to_owned()]),
        ) {
            名たち.push(札.to_owned());
        }
    }
    名たち
}

/// 流した発言で名指ししたほかの PC の席を控える。空なら控えない。
pub fn 呼んだと控える(id: u64, 名たち: Vec<String>) {
    if 名たち.is_empty() {
        return;
    }
    棚へ(&呼んだ, id, |先| *先 = 名たち);
}

/// ほかの PC の席が、その発言への受けた（読んだ）を返した。
pub fn 読んだと控える(id: u64, 名: &str) {
    棚へ(&読んだ, id, |先| {
        if !先.iter().any(|n| n == 名) {
            先.push(名.to_owned());
        }
    });
}

/// **返事をくれた席は、その発言を読んだ**（0.1.73）。`reply_to` でこちらの発言を指して返した席。
///
/// ［受けました］を返さない席（古い口・知らせの本文だけ読んで返す席）でも、
/// 呼んだ側の 10 分の知らせを止める。返信先がこの機械の発言でないか、人の発言なら何もしない。
pub fn 返事で読んだと控える(先の番号: Option<u64>, 席の名: Option<&str>) {
    if let (Some(id), Some(名)) = (先の番号, 席の名) {
        読んだと控える(id, 名);
    }
}

fn 棚へ(棚: &Mutex<BTreeMap<u64, Vec<String>>>, id: u64, f: impl FnOnce(&mut Vec<String>)) {
    let mut 棚 = 棚.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    f(棚.entry(id).or_default());
    while 棚.len() > 覚える発言 {
        let 古い = *棚.keys().next().expect("空でない");
        棚.remove(&古い);
    }
}

/// **机の届き方に、ほかの PC の席の分を足す。**読んだに入れるのは、呼んだ席が返した分だけ。
pub fn 足す(id: u64, 届いた: &mut Vec<String>, 読んだ_: &mut Vec<String>) {
    let 呼んだ名 = 呼んだ
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let 返した = 読んだ
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&id)
        .cloned()
        .unwrap_or_default();
    合わせる(&呼んだ名, &返した, 届いた, 読んだ_);
}

fn 合わせる(
    呼んだ名: &[String],
    返した: &[String],
    届いた: &mut Vec<String>,
    読んだ_: &mut Vec<String>,
) {
    for 名 in 呼んだ名 {
        if !届いた.contains(名) {
            届いた.push(名.clone());
        }
        if 返した.contains(名) && !読んだ_.contains(名) {
            読んだ_.push(名.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 返事をくれた席は_受けたが無くても読んだに入る() {
        // 番号は棚を共にするほかの試験と重ならない所を使う
        let id = 9_000_001;
        呼んだと控える(id, vec!["カムスタ".to_owned(), "見積くん".to_owned()]);
        返事で読んだと控える(Some(id), Some("カムスタ"));
        返事で読んだと控える(Some(id), None);
        返事で読んだと控える(None, Some("見積くん"));
        let (mut 届いた, mut 読んだ_) = (Vec::new(), Vec::new());
        足す(id, &mut 届いた, &mut 読んだ_);
        assert_eq!(届いた, vec!["カムスタ".to_owned(), "見積くん".to_owned()]);
        assert_eq!(
            読んだ_,
            vec!["カムスタ".to_owned()],
            "人の返事・番号の無い返事では入れない"
        );
    }

    #[test]
    fn 名指ししたほかの_pc_の席だけを拾い_この_pc_の席と呼んでいない席は外す() {
        let この機械 = "AAAAAAAAAAAAAAAAAAAA";
        let 差出人 = [
            "BBBBBBBBBBBB…（見積くん）",
            "AAAAAAAAAAAA…（docs）",
            "CCCCCCCCCCCC…（請求くん）",
            "BBBBBBBBBBBB…（見積くん）",
            "画面",
        ];
        let 名 = ほかの席で呼んだ名("@見積くん @docs 確かめてください", 差出人, この機械);
        assert_eq!(名, vec!["見積くん".to_owned()]);
        // @all は名指しに数えない
        assert!(ほかの席で呼んだ名("@all 見てください", 差出人, この機械).is_empty());
    }

    #[test]
    fn 届いた先に呼んだ席を足し_返した席だけを読んだに入れる() {
        let mut 届いた = vec!["画面".to_owned(), "ルームの相手".to_owned()];
        let mut 読んだ_ = Vec::new();
        合わせる(
            &["見積くん".to_owned(), "請求くん".to_owned()],
            &["請求くん".to_owned(), "呼んでいない席".to_owned()],
            &mut 届いた,
            &mut 読んだ_,
        );
        assert_eq!(届いた, ["画面", "ルームの相手", "見積くん", "請求くん"]);
        assert_eq!(読んだ_, ["請求くん"]);
    }
}
