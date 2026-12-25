//! **返していない頼み**（0.1.69）。
//!
//! 席が `@` で呼ばれて読んだのに、返さないまま次の作業へ移ると、呼んだ側は「届いたのか」
//! 「受けたのか」が分からない。送った側が 1 時間待って送り直す決まりはあるが、**受けた側の手元に、
//! 返していないものの一覧が無かった。**読んだ時点で控え、`reply_to` で返したら消す。
//!
//! - 数えるのは、この席を名前で呼んだ発言・`@all`・この席が入っている組で呼んだ発言。
//!   **写し（`cc@`）は数えない**（返事を求めていない）
//! - 消えるのは、`chat_send` の `reply_to` でその発言に返したとき・席が `owed_dismiss` で
//!   「返事は要らない」と決めたとき・7 日たったとき
//! - 一覧は 50 件まで。超えたら古いほうから落とし、落としたことを言う
//!
//! 10 分の起こし直し（`followup`）は「読んでいない」を見る。こちらは「読んだが返していない」を見る。
//! 同じ発言で 2 回起こさないよう、こちらは起こさない（`chat_read` / `chat_wait` の頭に出すだけ）。

/// 控えておく上限。
pub const 上限: usize = 50;
/// これより古い頼みは落とす（秒）。
pub const 期限の秒: u64 = 7 * 24 * 60 * 60;
/// `chat_read` の頭に並べる件数。
pub const 頭に出す件数: usize = 5;
/// 本文の頭として控える字数。
pub const 頭の字数: usize = 40;

const 見出し: &str = "warifu-owed-v1";

/// 返していない頼み 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 頼み {
    /// この機械が振った発言の番号（`chat_read` の `#番号`・`reply_to` に書く番号）
    pub id: u64,
    /// 読んだ時（Unix 秒）
    pub 受けた: u64,
    /// どの部屋か（無ければ空）
    pub 部屋: String,
    /// 送り主
    pub 送り主: String,
    /// 本文の頭（[`頭の字数`] まで・改行とタブは空白へ）
    pub 頭: String,
}

impl 頼み {
    /// 本文から作る（頭を切り、改行を空白にする）。
    #[must_use]
    pub fn new(id: u64, 受けた: u64, 部屋: &str, 送り主: &str, 本文: &str) -> Self {
        Self {
            id,
            受けた,
            部屋: 一行に(部屋),
            送り主: 一行に(送り主),
            頭: 頭を切る(本文),
        }
    }
}

/// 席ごとの控え。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 控え {
    行: Vec<頼み>,
    /// 上限を超えて落とした件数（次の頭で 1 回だけ言う）
    落とした: usize,
    /// **控える前に返した番号**（12-25・この口が動いている間だけ・[`返した番号の上限`] まで）。
    /// 知らせで読んで先に返した呼びを、あとの `chat_read` で控えないため
    返した番号: Vec<u64>,
}

/// 先に返した番号を覚えておく数。
const 返した番号の上限: usize = 200;

impl 控え {
    /// 空の控え。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// いま控えている頼み（古い順）。
    #[cfg(test)]
    #[must_use]
    pub fn 行(&self) -> &[頼み] {
        &self.行
    }

    /// 足す。同じ番号はもう 1 回足さない。上限を超えたら古いほうを落とす。
    pub fn 足す(&mut self, 一つ: 頼み) {
        if 一つ.id == 0
            || self.行.iter().any(|r| r.id == 一つ.id)
            || self.返した番号.contains(&一つ.id)
        {
            return;
        }
        self.行.push(一つ);
        if self.行.len() > 上限 {
            let 多い = self.行.len() - 上限;
            self.行.drain(..多い);
            self.落とした += 多い;
        }
    }

    /// `reply_to` で返した。控えにあれば消して真。
    pub fn 返した(&mut self, id: u64) -> bool {
        if id > 0 && !self.返した番号.contains(&id) {
            self.返した番号.push(id);
            if self.返した番号.len() > 返した番号の上限 {
                self.返した番号.remove(0);
            }
        }
        let 前 = self.行.len();
        self.行.retain(|r| r.id != id);
        self.行.len() != 前
    }

    /// 席が「返事は要らない」と決めたものを消す。消した番号と、控えに無かった番号を返す。
    pub fn 捨てる(&mut self, ids: &[u64]) -> (Vec<u64>, Vec<u64>) {
        let mut 消した = Vec::new();
        let mut 無い = Vec::new();
        for id in ids {
            if self.返した(*id) {
                消した.push(*id);
            } else if !無い.contains(id) && !消した.contains(id) {
                無い.push(*id);
            }
        }
        (消した, 無い)
    }

    /// 期限を過ぎたものを落とす。落とした件数を返す。
    pub fn 古いのを落とす(&mut self, 今: u64) -> usize {
        let 前 = self.行.len();
        self.行.retain(|r| 今.saturating_sub(r.受けた) < 期限の秒);
        前 - self.行.len()
    }

    /// `chat_read` / `chat_wait` の頭に付ける文。無ければ空（末尾は改行）。
    ///
    /// 上限で落とした件数は、ここで 1 回だけ言う。
    pub fn 頭の文(&mut self, 今: u64) -> String {
        self.古いのを落とす(今);
        let 落とした = std::mem::take(&mut self.落とした);
        if self.行.is_empty() && 落とした == 0 {
            return String::new();
        }
        let mut 文 = format!(
            "返していない頼み {} 件（reply_to で返すと消えます。返事が要らなければ owed_dismiss）",
            self.行.len()
        );
        if 落とした > 0 {
            文.push_str(&format!(
                "・{上限} 件を超えた古い {落とした} 件は控えから落としました"
            ));
        }
        文.push('\n');
        // **新しいものから**並べる（古い頼みは owed_list で全部見られる）
        for r in self.行.iter().rev().take(頭に出す件数) {
            文.push_str(&行の文(r, 今));
            文.push('\n');
        }
        if self.行.len() > 頭に出す件数 {
            文.push_str(&format!(
                "（ほか {} 件は owed_list で）\n",
                self.行.len() - 頭に出す件数
            ));
        }
        文.push('\n');
        文
    }

    /// `owed_list` の返り。全部を古い順に。
    pub fn 一覧(&mut self, 今: u64) -> String {
        self.古いのを落とす(今);
        if self.行.is_empty() {
            return "返していない頼みはありません。".to_owned();
        }
        let mut 文 = format!("返していない頼み {} 件（古い順）\n", self.行.len());
        for r in &self.行 {
            文.push_str(&行の文(r, 今));
            文.push('\n');
        }
        文
    }

    /// 控えのファイルの形。
    #[must_use]
    pub fn to_tsv(&self) -> String {
        let mut 文 = format!("{見出し}\n");
        for r in &self.行 {
            文.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\n",
                r.id, r.受けた, r.部屋, r.送り主, r.頭
            ));
        }
        文
    }

    /// 控えのファイルから読む。見出しが違えば空（読めない行は飛ばす）。
    #[must_use]
    pub fn from_tsv(文: &str) -> Self {
        let mut 行たち = 文.lines();
        if 行たち.next() != Some(見出し) {
            return Self::new();
        }
        let mut 控え = Self::new();
        for 行 in 行たち {
            let 欄: Vec<&str> = 行.splitn(5, '\t').collect();
            let [id, 受けた, 部屋, 送り主, 頭] = 欄[..] else {
                continue;
            };
            let (Ok(id), Ok(受けた)) = (id.parse(), 受けた.parse()) else {
                continue;
            };
            控え.足す(頼み {
                id,
                受けた,
                部屋: 部屋.to_owned(),
                送り主: 送り主.to_owned(),
                頭: 頭.to_owned(),
            });
        }
        控え.落とした = 0;
        控え
    }
}

/// `owed_dismiss` の返り。
#[must_use]
pub fn 捨てた言い方(消した: &[u64], 無い: &[u64]) -> String {
    let 並べ = |ids: &[u64]| {
        ids.iter()
            .map(|id| format!("#{id}"))
            .collect::<Vec<_>>()
            .join("・")
    };
    let mut 文 = if 消した.is_empty() {
        "消したものはありません。".to_owned()
    } else {
        format!(
            "{} を返していない頼みから消しました（相手には何も届いていません）。",
            並べ(消した)
        )
    };
    if !無い.is_empty() {
        文.push_str(&format!(
            "{} は控えにありません（もう返したか、7 日たったか、宛てられていない発言です）。",
            並べ(無い)
        ));
    }
    文
}

fn 行の文(r: &頼み, 今: u64) -> String {
    let 部屋 = if r.部屋.is_empty() {
        String::new()
    } else {
        format!("\t部屋 {}", crate::chat::部屋の頭(&r.部屋))
    };
    format!(
        "#{}\t{}\t{}\t{}前{部屋}",
        r.id,
        r.送り主,
        r.頭,
        経過(今.saturating_sub(r.受けた))
    )
}

fn 経過(秒: u64) -> String {
    match 秒 {
        0..60 => format!("{秒} 秒"),
        60..3600 => format!("{} 分", 秒 / 60),
        3600..86400 => format!("{} 時間", 秒 / 3600),
        _ => format!("{} 日", 秒 / 86400),
    }
}

fn 一行に(字: &str) -> String {
    字.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_owned()
}

fn 頭を切る(本文: &str) -> String {
    let 一行 = 一行に(本文);
    let 詰めた: String = 一行.split_whitespace().collect::<Vec<_>>().join(" ");
    if 詰めた.chars().count() > 頭の字数 {
        format!("{}…", 詰めた.chars().take(頭の字数).collect::<String>())
    } else {
        詰めた
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 一つ(id: u64, 受けた: u64) -> 頼み {
        頼み::new(
            id,
            受けた,
            "NBIW3PA2TUQ52DTJ",
            "Plan（PC-A）",
            "@見積くん 見積を出してください",
        )
    }

    #[test]
    fn 読む前に返した呼びは_あとで読んでも控えない() {
        // 12-25：知らせで本文を読み、chat_read より先に reply_to で返した呼びが、
        // あとの chat_read で「返していない頼み」に入り、返したのに残り続けていた
        let mut 控え = 控え::new();
        assert!(!控え.返した(20));
        控え.足す(一つ(20, 100));
        控え.足す(一つ(21, 100));
        assert_eq!(控え.行().len(), 1);
        assert_eq!(控え.行()[0].id, 21);
    }

    #[test]
    fn 足して返すと消える() {
        let mut 控え = 控え::new();
        控え.足す(一つ(10, 100));
        控え.足す(一つ(11, 100));
        assert!(控え.返した(10));
        assert!(!控え.返した(10));
        assert_eq!(控え.行().len(), 1);
        assert_eq!(控え.行()[0].id, 11);
    }

    #[test]
    fn 同じ番号は二重に足さない_番号0も足さない() {
        let mut 控え = 控え::new();
        控え.足す(一つ(10, 100));
        控え.足す(一つ(10, 200));
        控え.足す(一つ(0, 200));
        assert_eq!(控え.行().len(), 1);
    }

    #[test]
    fn 上限を超えたら古いほうを落とし_頭で1回だけ言う() {
        let mut 控え = 控え::new();
        for id in 1..=(上限 as u64 + 3) {
            控え.足す(一つ(id, 1000));
        }
        assert_eq!(控え.行().len(), 上限);
        assert_eq!(控え.行()[0].id, 4);
        let 頭 = 控え.頭の文(1000);
        assert!(頭.contains("古い 3 件は控えから落としました"), "{頭}");
        let 次 = 控え.頭の文(1000);
        assert!(!次.contains("落としました"), "{次}");
    }

    #[test]
    fn 七日たったら落ちる() {
        let mut 控え = 控え::new();
        控え.足す(一つ(1, 0));
        控え.足す(一つ(2, 期限の秒));
        assert_eq!(控え.古いのを落とす(期限の秒), 1);
        assert_eq!(控え.行()[0].id, 2);
    }

    #[test]
    fn 頭は空なら何も出さない() {
        let mut 控え = 控え::new();
        assert_eq!(控え.頭の文(0), "");
    }

    #[test]
    fn 頭は件数と新しい5件と残りの数() {
        let mut 控え = 控え::new();
        for id in 1..=7 {
            控え.足す(一つ(id, 0));
        }
        let 頭 = 控え.頭の文(2 * 3600);
        assert!(頭.starts_with("返していない頼み 7 件"), "{頭}");
        assert!(
            頭.contains(
                "#7\tPlan（PC-A）\t@見積くん 見積を出してください\t2 時間前\t部屋 NBIW3PA2TUQ5…"
            ),
            "{頭}"
        );
        assert!(!頭.contains("#2\t"), "{頭}");
        assert!(頭.contains("ほか 2 件は owed_list で"), "{頭}");
    }

    #[test]
    fn 本文の頭は40字で切り_改行は空白にする() {
        let 長い = format!("一行目\n{}", "あ".repeat(60));
        let r = 頼み::new(1, 0, "", "x", &長い);
        assert_eq!(r.頭.chars().count(), 頭の字数 + 1);
        assert!(r.頭.starts_with("一行目 あ"), "{}", r.頭);
        assert!(r.頭.ends_with('…'));
    }

    #[test]
    fn 捨てると消え_無い番号は無いと返す() {
        let mut 控え = 控え::new();
        控え.足す(一つ(1, 0));
        控え.足す(一つ(2, 0));
        let (消した, 無い) = 控え.捨てる(&[1, 9, 9]);
        assert_eq!(消した, vec![1]);
        assert_eq!(無い, vec![9]);
        assert_eq!(控え.行().len(), 1);
    }

    #[test]
    fn ファイルに書いて読み戻せる_見出し違いは空() {
        let mut 控え = 控え::new();
        控え.足す(一つ(1, 5));
        控え.足す(頼み::new(2, 6, "", "席\tB", "本文\tタブ"));
        let 戻した = 控え::from_tsv(&控え.to_tsv());
        assert_eq!(戻した.行(), 控え.行());
        assert!(
            控え::from_tsv("warifu-owed-v0\n1\t2\t\tx\ty\n")
                .行()
                .is_empty()
        );
        assert!(控え::from_tsv("warifu-owed-v1\n壊れた行\n").行().is_empty());
    }

    #[test]
    fn 捨てた返りは消したものと無いものを言う() {
        let 文 = 捨てた言い方(&[1, 2], &[9]);
        assert!(
            文.starts_with("#1・#2 を返していない頼みから消しました"),
            "{文}"
        );
        assert!(文.contains("#9 は控えにありません"), "{文}");
        assert_eq!(捨てた言い方(&[], &[]), "消したものはありません。");
    }

    #[test]
    fn 一覧は古い順に全部() {
        let mut 控え = 控え::new();
        assert_eq!(控え.一覧(0), "返していない頼みはありません。");
        for id in 1..=7 {
            控え.足す(一つ(id, 0));
        }
        let 文 = 控え.一覧(30);
        assert!(文.starts_with("返していない頼み 7 件（古い順）"), "{文}");
        let 一 = 文.find("#1\t").expect("1");
        let 七 = 文.find("#7\t").expect("7");
        assert!(一 < 七);
    }
}
