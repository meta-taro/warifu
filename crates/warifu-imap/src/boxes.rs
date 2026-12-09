//! **どの箱を読むか**（0.1.69）。受信箱だけ・名指しの箱（ラベル）・全部。
//!
//! Gmail のフィルタで「受信トレイをスキップ」してラベルだけを付けた通は、受信箱（`INBOX`）に入らない。
//! 受信箱だけを読んでいると、その通は一覧に一度も出ない。口ごとに、読む箱を選べるようにする。
//!
//! ここはサーバに繋がない（**純粋**）。`LIST` の返りから開く箱を決める・ラベルの字を読む・
//! 同じ通をまとめる・1 通の在り場所を字にする、を置く。繋ぐのは [`crate::Mailbox`]。

/// **口ごとに、どの箱を読むか**。既定は受信箱だけ（今までと同じ）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum 読む箱 {
    /// 受信箱（`INBOX`）だけ。**今までの口はみなこれ**で、サーバへ送る命令も今までと同じ。
    #[default]
    受信箱,
    /// 名指しの箱。Gmail ならラベル、ほかのサーバならフォルダ。
    名指し(Vec<String>),
    /// 全部。Gmail は「すべてのメール」（`\All` の印の箱）。ほかのサーバは、ごみ箱・迷惑・送信済み・下書きを除く、
    /// 開ける箱の全部。
    全部,
}

/// `LIST` の返りの 1 行（箱の名前と、付いていた印）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 箱の名 {
    /// サーバでの名前（**修正 UTF-7 のまま**・`EXAMINE` にそのまま渡す）。
    pub 名前: String,
    /// 付いていた印（RFC 6154 の特別な用途と、開けない印）。
    pub 印: Vec<箱の印>,
}

/// 箱の印（`LIST` の属性のうち、読む箱を決めるのに使うものだけ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 箱の印 {
    /// `\All`（Gmail の「すべてのメール」）。
    全部,
    /// `\Trash`。
    ごみ箱,
    /// `\Junk`（Gmail の迷惑メール）。
    迷惑,
    /// `\Sent`。
    送信済み,
    /// `\Drafts`。
    下書き,
    /// `\Flagged`（スター付きなど、ほかの箱の通を集めて見せる箱）。
    旗付き,
    /// `\Noselect`（開けない箱・階層の見出しだけ）。
    開けない,
}

impl 箱の名 {
    fn ある(&self, 印: 箱の印) -> bool {
        self.印.contains(&印)
    }
}

/// 開くと決めた箱。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 開く箱 {
    /// サーバでの名前（`EXAMINE` に渡す）。
    pub 名前: String,
    /// 人が読む名前（修正 UTF-7 を解いたもの）。
    pub 見せる名: String,
}

impl 開く箱 {
    fn から(名前: &str) -> Self {
        Self {
            名前: 名前.to_owned(),
            見せる名: 修正utf7を解く(名前),
        }
    }
}

/// **`LIST` の返りと、Gmail かどうかと、選びから、開く箱を決める**（純粋）。
///
/// - 受信箱：`INBOX` だけ（`LIST` を見ない）
/// - Gmail の全部：`\All` の印の箱 1 つ（**名前では決めない**。表示の言語で名前が変わるため）。
///   「すべてのメール」はもともとごみ箱と迷惑メールを含まない
/// - ほかのサーバの全部：開ける箱のうち、ごみ箱・迷惑・送信済み・下書き・`\All`・`\Flagged` を除く全部
///   （`\All` と `\Flagged` は、ほかの箱の通を集めて見せる箱なので、読むと同じ通が二度出る）
/// - 名指し：名前が合う開ける箱（人が読む名前でも、サーバでの名前でもよい。`INBOX` は大小を問わない）
///
/// # 失敗
///
/// 名指しの箱が見つからない・Gmail に `\All` の箱が無い・読む箱が 1 つも無いとき。人とエージェントが読む訳。
pub fn 開く箱を決める(
    並び: &[箱の名],
    gmail: bool,
    選び: &読む箱,
) -> Result<Vec<開く箱>, String> {
    match 選び {
        読む箱::受信箱 => Ok(vec![開く箱::から("INBOX")]),
        読む箱::全部 if gmail => 並び
            .iter()
            .find(|b| b.ある(箱の印::全部) && !b.ある(箱の印::開けない))
            .map(|b| vec![開く箱::から(&b.名前)])
            .ok_or_else(|| {
                "Gmail の「すべてのメール」（\\All の印の箱）が見つかりません。\
                 Gmail の設定の［ラベル］で「すべてのメール」を IMAP に表示にしてください"
                    .to_owned()
            }),
        読む箱::全部 => {
            let 除く = [
                箱の印::開けない,
                箱の印::ごみ箱,
                箱の印::迷惑,
                箱の印::送信済み,
                箱の印::下書き,
                箱の印::全部,
                箱の印::旗付き,
            ];
            let 箱たち: Vec<開く箱> = 並び
                .iter()
                .filter(|b| !除く.iter().any(|印| b.ある(*印)))
                .map(|b| 開く箱::から(&b.名前))
                .collect();
            if 箱たち.is_empty() {
                return Err("読める箱が 1 つもありません".to_owned());
            }
            Ok(箱たち)
        }
        読む箱::名指し(名たち) => {
            let mut 箱たち = Vec::new();
            let mut 無い = Vec::new();
            for 名 in 名たち {
                match 並び
                    .iter()
                    .find(|b| !b.ある(箱の印::開けない) && 名が合う(b, 名))
                {
                    Some(b) if !箱たち.iter().any(|x: &開く箱| x.名前 == b.名前) => {
                        箱たち.push(開く箱::から(&b.名前));
                    }
                    Some(_) => {}
                    None => 無い.push(名.clone()),
                }
            }
            if !無い.is_empty() {
                return Err(format!(
                    "{}「{}」が見つかりません（名前を確かめてください。大文字と小文字は区別します）",
                    if gmail { "ラベル" } else { "フォルダ" },
                    無い.join("」「")
                ));
            }
            Ok(箱たち)
        }
    }
}

fn 名が合う(箱: &箱の名, 名: &str) -> bool {
    let 名 = 名.trim();
    if 名.eq_ignore_ascii_case("INBOX") {
        return 箱.名前.eq_ignore_ascii_case("INBOX");
    }
    箱.名前 == 名 || 修正utf7を解く(&箱.名前) == 名
}

/// **箱の名前の修正 UTF-7（RFC 3501 §5.1.3）を解く**。解けない字はそのまま返す（名前を落とさない）。
///
/// Gmail は日本語のラベルを `&MOkw2TDr-` のような形で返す。人に見せる前に解く。
#[must_use]
pub fn 修正utf7を解く(名: &str) -> String {
    let mut 出 = String::new();
    let mut 残り = 名;
    while let Some(i) = 残り.find('&') {
        出.push_str(&残り[..i]);
        let 後 = &残り[i + 1..];
        let Some(j) = 後.find('-') else {
            return 名.to_owned();
        };
        let 中 = &後[..j];
        if 中.is_empty() {
            出.push('&');
        } else {
            match 修正base64の字(中) {
                Some(字) => 出.push_str(&字),
                None => return 名.to_owned(),
            }
        }
        残り = &後[j + 1..];
    }
    出.push_str(残り);
    出
}

/// 修正 base64（`/` の代わりに `,`・詰め物なし）で書いた UTF-16BE を解く。
fn 修正base64の字(中: &str) -> Option<String> {
    let mut ビット: u32 = 0;
    let mut 数: u32 = 0;
    let mut 二字 = Vec::new();
    for c in 中.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b',' => 63,
            _ => return None,
        };
        ビット = (ビット << 6) | u32::from(v);
        数 += 6;
        if 数 >= 16 {
            数 -= 16;
            二字.push(u16::try_from((ビット >> 数) & 0xFFFF).ok()?);
        }
    }
    String::from_utf16(&二字).ok()
}

/// **`X-GM-LABELS` の 1 つを、人が読む名前にする**。
///
/// 下の層（imap-proto）は、引用符の中の `\\` `\"` を**解かずに**渡してくる。ここで解く。
/// Gmail の決まったラベル（`\Inbox` `\Important` `\Starred` など）は、頭の `\` を落とす。
/// `\Inbox` だけは、箱の名前にそろえて `INBOX` にする。ほかは修正 UTF-7 を解く。
#[must_use]
pub fn ラベルを読む(生: &str) -> String {
    let mut 字 = String::with_capacity(生.len());
    let mut 前が逃がし = false;
    for c in 生.chars() {
        if 前が逃がし {
            if c != '\\' && c != '"' {
                字.push('\\');
            }
            字.push(c);
            前が逃がし = false;
        } else if c == '\\' {
            前が逃がし = true;
        } else {
            字.push(c);
        }
    }
    if 前が逃がし {
        字.push('\\');
    }
    if let Some(決まり) = 字.strip_prefix('\\') {
        if 決まり.eq_ignore_ascii_case("Inbox") {
            return "INBOX".to_owned();
        }
        return 決まり.to_owned();
    }
    修正utf7を解く(&字)
}

/// ラベルの並びのうち、ごみ箱か迷惑メールに入っている印があるか（`\Trash` `\Spam`）。
#[must_use]
pub fn ごみか迷惑か(ラベル: &[String]) -> bool {
    ラベル
        .iter()
        .any(|l| l.eq_ignore_ascii_case("Trash") || l.eq_ignore_ascii_case("Spam"))
}

/// **同じ通をまとめる**。Gmail の `X-GM-MSGID` が同じものは、最初の 1 つだけ残す。
///
/// Gmail は 1 通に 2 つのラベルが付いていると、2 つの箱のどちらにも出す。名指しで 2 つのラベルを読むと、
/// 同じ通が 2 回並ぶ。`X-GM-MSGID` はラベルをまたいで同じなので、これでまとめる。印の無い通はまとめない。
pub fn 同じ通をまとめる<T>(通: Vec<T>, 印: impl Fn(&T) -> Option<u64>) -> Vec<T> {
    let mut 見た = std::collections::HashSet::new();
    通.into_iter()
        .filter(|t| 印(t).is_none_or(|m| 見た.insert(m)))
        .collect()
}

/// **1 通がサーバのどこにあるか**。開くときに使う。
///
/// - 受信箱だけを読む口：受信箱の UID（今までと同じ）
/// - ほかのサーバ：箱の名前・`UIDVALIDITY`・UID の組。箱をまたいで UID がぶつかっても混ざらない
/// - Gmail：`X-GM-MSGID`。ラベルをまたいで同じなので、どのラベルから読んだ通でも同じ印になる
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 通の所 {
    /// 受信箱の UID。
    受信箱 {
        /// UID。
        uid: u32,
    },
    /// 名前の付いた箱の UID。
    箱 {
        /// サーバでの箱の名前。
        箱: String,
        /// 箱の `UIDVALIDITY`（返らなければ `None`）。開くときに違えば、箱が作り直されている。
        uidvalidity: Option<u32>,
        /// UID。
        uid: u32,
    },
    /// Gmail の `X-GM-MSGID`。
    Gmail {
        /// `X-GM-MSGID`。
        msgid: u64,
    },
}

impl 通の所 {
    /// **字にする**（画面へ渡し、開くときに返してもらう）。`inbox:30` / `box:7:30:Work` / `gm:1278455344230334865`。
    ///
    /// Gmail の印は 64 ビットで、JavaScript の数に入りきらないので、字で渡す。
    #[must_use]
    pub fn 字にする(&self) -> String {
        match self {
            Self::受信箱 { uid } => format!("inbox:{uid}"),
            Self::箱 {
                箱,
                uidvalidity,
                uid,
            } => format!(
                "box:{}:{uid}:{箱}",
                uidvalidity.map(|v| v.to_string()).unwrap_or_default()
            ),
            Self::Gmail { msgid } => format!("gm:{msgid}"),
        }
    }

    /// 字から戻す。読めなければ `None`。
    #[must_use]
    pub fn 字から(字: &str) -> Option<Self> {
        let (種, 残り) = 字.split_once(':')?;
        match 種 {
            "inbox" => Some(Self::受信箱 {
                uid: 残り.parse().ok()?,
            }),
            "gm" => Some(Self::Gmail {
                msgid: 残り.parse().ok()?,
            }),
            "box" => {
                let mut 欄 = 残り.splitn(3, ':');
                let v = 欄.next()?;
                let uid = 欄.next()?.parse().ok()?;
                let 箱 = 欄.next()?;
                if 箱.is_empty() {
                    return None;
                }
                Some(Self::箱 {
                    箱: 箱.to_owned(),
                    uidvalidity: if v.is_empty() {
                        None
                    } else {
                        Some(v.parse().ok()?)
                    },
                    uid,
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod 試験 {
    use super::*;

    fn 箱(名前: &str, 印: &[箱の印]) -> 箱の名 {
        箱の名 {
            名前: 名前.to_owned(),
            印: 印.to_vec(),
        }
    }

    /// Gmail の LIST の返り（表示の言語が日本語のとき）。
    fn gmailの並び() -> Vec<箱の名> {
        vec![
            箱("INBOX", &[]),
            箱("Clients/ACME", &[]),
            箱("&istsQmb4-", &[]),
            箱("[Gmail]", &[箱の印::開けない]),
            箱("[Gmail]/&MFkweTBmMG4w4TD8MOs-", &[箱の印::全部]),
            箱("[Gmail]/&MLQw33ux-", &[箱の印::ごみ箱]),
            箱("[Gmail]/&j,dg0TDhMPww6w-", &[箱の印::迷惑]),
            箱("[Gmail]/&kAFP4W4IMH8wojDrMEs-", &[箱の印::送信済み]),
            箱("[Gmail]/&Tgtm+DBN-", &[箱の印::下書き]),
            箱("[Gmail]/&MLkwvzD8TtgwTQ-", &[箱の印::旗付き]),
        ]
    }

    #[test]
    fn 既定は受信箱だけで_今までと同じ() {
        assert_eq!(読む箱::default(), 読む箱::受信箱);
        let 箱たち = 開く箱を決める(&[], true, &読む箱::受信箱).unwrap();
        assert_eq!(箱たち, vec![開く箱::から("INBOX")]);
    }

    #[test]
    fn gmail_の全部は_all_の印の箱_1_つで_名前では決めない() {
        let 箱たち = 開く箱を決める(&gmailの並び(), true, &読む箱::全部).unwrap();
        assert_eq!(箱たち.len(), 1);
        assert_eq!(箱たち[0].名前, "[Gmail]/&MFkweTBmMG4w4TD8MOs-");
        assert_eq!(箱たち[0].見せる名, "[Gmail]/すべてのメール");
        // \All の印が無ければ、名前が「All Mail」でも選ばない
        let 印なし = vec![箱("INBOX", &[]), 箱("[Gmail]/All Mail", &[])];
        assert!(開く箱を決める(&印なし, true, &読む箱::全部).is_err());
    }

    #[test]
    fn ほかのサーバの全部は_ごみ箱_迷惑_送信済み_下書き_開けない箱を除く() {
        let 並び = vec![
            箱("INBOX", &[]),
            箱("Work", &[]),
            箱("Work/2026", &[]),
            箱("Archive", &[]),
            箱("Trash", &[箱の印::ごみ箱]),
            箱("Junk", &[箱の印::迷惑]),
            箱("Sent", &[箱の印::送信済み]),
            箱("Drafts", &[箱の印::下書き]),
            箱("Shared", &[箱の印::開けない]),
            箱("Virtual/All", &[箱の印::全部]),
        ];
        let 名: Vec<String> = 開く箱を決める(&並び, false, &読む箱::全部)
            .unwrap()
            .into_iter()
            .map(|b| b.名前)
            .collect();
        assert_eq!(名, ["INBOX", "Work", "Work/2026", "Archive"]);
    }

    #[test]
    fn 名指しは人の読む名でもサーバの名でも当たり_無い名は名指しで断る() {
        let 並び = gmailの並び();
        let 選び =
            読む箱::名指し(vec!["請求書".into(), "Clients/ACME".into(), "inbox".into()]);
        let 名: Vec<String> = 開く箱を決める(&並び, true, &選び)
            .unwrap()
            .into_iter()
            .map(|b| b.名前)
            .collect();
        assert_eq!(名, ["&istsQmb4-", "Clients/ACME", "INBOX"]);

        let 無い = 読む箱::名指し(vec!["clients/acme".into(), "Nothing".into()]);
        let 訳 = 開く箱を決める(&並び, true, &無い).unwrap_err();
        assert!(訳.contains("「clients/acme」「Nothing」"), "{訳}");
        assert!(訳.starts_with("ラベル"), "{訳}");
        // 開けない箱は名指ししても開かない
        let 見出しだけ = 読む箱::名指し(vec!["[Gmail]".into()]);
        assert!(開く箱を決める(&並び, true, &見出しだけ).is_err());
        // 同じ箱を 2 度名指ししても 1 回だけ開く
        let 二度 = 読む箱::名指し(vec!["INBOX".into(), "Inbox".into()]);
        assert_eq!(開く箱を決める(&並び, true, &二度).unwrap().len(), 1);
    }

    #[test]
    fn 修正utf7を解き_解けない名前はそのまま返す() {
        assert_eq!(
            修正utf7を解く("[Gmail]/&kAFP4W4IMH8w4TD8MOs-"),
            "[Gmail]/送信済みメール"
        );
        assert_eq!(修正utf7を解く("Tom &- Jerry"), "Tom & Jerry");
        assert_eq!(修正utf7を解く("plain"), "plain");
        assert_eq!(修正utf7を解く("bad&***-"), "bad&***-");
        assert_eq!(修正utf7を解く("open&abc"), "open&abc");
    }

    #[test]
    fn ラベルは引用符の逃がしを解き_決まったラベルの頭の逃がしを落とす() {
        // 下の層は、flag の形（\Inbox）も、引用符の形（"\\Inbox"）の中身（\\Inbox）も渡してくる
        assert_eq!(ラベルを読む("\\Inbox"), "INBOX");
        assert_eq!(ラベルを読む("\\\\Inbox"), "INBOX");
        assert_eq!(ラベルを読む("\\Important"), "Important");
        assert_eq!(ラベルを読む("\\\\Important"), "Important");
        assert_eq!(ラベルを読む("\\Starred"), "Starred");
        assert_eq!(ラベルを読む("Muy Importante"), "Muy Importante");
        assert_eq!(ラベルを読む("Say \\\"hi\\\""), "Say \"hi\"");
        assert_eq!(ラベルを読む("a\\\\b"), "a\\b");
        assert_eq!(ラベルを読む("&istsQmb4-"), "請求書");
        assert_eq!(ラベルを読む("Clients/ACME"), "Clients/ACME");
    }

    #[test]
    fn ごみ箱か迷惑のラベルを見分ける() {
        assert!(ごみか迷惑か(&["INBOX".into(), "Trash".into()]));
        assert!(ごみか迷惑か(&["Spam".into()]));
        assert!(!ごみか迷惑か(&["INBOX".into(), "Important".into()]));
    }

    #[test]
    fn gmail_の印が同じ通は_最初の_1_つだけ残し_印の無い通はまとめない() {
        let 通 = vec![
            (Some(11_u64), "Clients から"),
            (Some(12), "請求書から"),
            (Some(11), "請求書から（同じ通）"),
            (None, "印なし 1"),
            (None, "印なし 2"),
        ];
        let まとめた = 同じ通をまとめる(通, |t| t.0);
        let 名: Vec<&str> = まとめた.iter().map(|t| t.1).collect();
        assert_eq!(名, ["Clients から", "請求書から", "印なし 1", "印なし 2"]);
    }

    #[test]
    fn 通の所は字にして戻せ_箱の名前に区切りが入っていてもよい() {
        for 所 in [
            通の所::受信箱 { uid: 30 },
            通の所::箱 {
                箱: "Work:2026/a b".into(),
                uidvalidity: Some(7),
                uid: 30,
            },
            通の所::箱 {
                箱: "Work".into(),
                uidvalidity: None,
                uid: 1,
            },
            通の所::Gmail {
                msgid: 1_278_455_344_230_334_865,
            },
        ] {
            assert_eq!(通の所::字から(&所.字にする()), Some(所.clone()), "{所:?}");
        }
        assert_eq!(
            通の所::Gmail {
                msgid: 1_278_455_344_230_334_865
            }
            .字にする(),
            "gm:1278455344230334865"
        );
        assert_eq!(通の所::字から("box:7:30:"), None);
        assert_eq!(通の所::字から("pop:1"), None);
        assert_eq!(通の所::字から("inbox:x"), None);
    }
}
