//! **エージェントの判定**（0.1.64）。
//!
//! 受信箱の仕分けは、ヘッダだけから機械が付ける（`warifu-read`）。本文を読める席は、本文まで見て
//! 札と理由を 1 行で書き足せる。**機械の判定は消さず、横に並べて持つ**（人の画面は両方を出す）。
//!
//! 通は `Message-ID` で結び付ける。IMAP の UID は口ごと・受信箱ごとの番号で、エージェントの口と
//! 画面が別々に汲むと揃わないため。`Message-ID` の無い通には判定を残さない。
//!
//! 置き場は口の控え（`mail.tsv`）とは別のファイルにする。口を控え直しても消えない。

use std::fs;
use std::path::PathBuf;

use crate::{Error, Vault};

/// 置き場の見出し。
const HEADER: &str = "warifu-mail-judgments-v1";
/// 理由の上限（字）。机の行の訳と同じ長さにそろえる。
pub const JUDGE_REASON_MAX: usize = 140;
/// 残す判定の数。超えたら古い順に落とす。
const 残す数: usize = 2000;

/// 1 通へのエージェントの判定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailJudgment {
    /// `Message-ID`（`<…>` 込み）。
    pub id: String,
    /// 札の名（`warifu-read` の札の名。検めるのは書く側）。
    pub label: String,
    /// なぜその札か（1 行）。
    pub reason: String,
    /// 判定した席の名乗り。
    pub who: String,
    /// 書いた時刻（epoch 秒）。
    pub at: u64,
}

fn 字だけか(s: &str) -> bool {
    !s.chars().any(char::is_control)
}

fn 検める(j: &MailJudgment) -> Result<(), String> {
    let id = j.id.trim();
    if id.is_empty() || id.len() > 998 || id.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Message-ID が読めません（空・空白入り・長すぎる）".to_owned());
    }
    let label = j.label.trim();
    if label.is_empty() || label.chars().count() > 32 || !字だけか(label) {
        return Err("札が読めません".to_owned());
    }
    let reason = j.reason.trim();
    if reason.is_empty() {
        return Err("理由が空です".to_owned());
    }
    if !字だけか(reason) {
        return Err("理由は 1 行で書いてください（改行・タブは入れられません）".to_owned());
    }
    if reason.chars().count() > JUDGE_REASON_MAX {
        return Err(format!("理由が長すぎます（上限 {JUDGE_REASON_MAX} 字）"));
    }
    let who = j.who.trim();
    if who.chars().count() > 64 || !字だけか(who) {
        return Err("判定した席の名が読めません".to_owned());
    }
    Ok(())
}

impl Vault {
    /// エージェントの判定の置き場所。
    #[must_use]
    pub fn mail_judgments_path(&self) -> PathBuf {
        self.dir.join("mail-judgments.tsv")
    }

    /// **エージェントの判定を全部読む**（`Message-ID` ごとに 1 つ）。置き場が無ければ空。
    ///
    /// 読めない行（欄が足りない・時刻が数でない）は飛ばす。手で触った置き場で全部を失わないため。
    ///
    /// # Errors
    /// 読めないとき [`Error::Io`]、見出しが違うとき [`Error::Malformed`]。
    pub fn mail_judgments(&self) -> Result<Vec<MailJudgment>, Error> {
        let path = self.mail_judgments_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "エージェントの判定を読む")(e)),
        };
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|l| {
                let mut 欄 = l.split('\t');
                let id = 欄.next()?.to_owned();
                let label = 欄.next()?.to_owned();
                let reason = 欄.next()?.to_owned();
                let who = 欄.next()?.to_owned();
                let at = 欄.next()?.trim().parse().ok()?;
                Some(MailJudgment {
                    id,
                    label,
                    reason,
                    who,
                    at,
                })
            })
            .collect())
    }

    /// **エージェントの判定を書く。**同じ `Message-ID` の判定があれば置き換える。
    ///
    /// # Errors
    /// 書けない形（空の印・改行入りや長すぎる理由など）は [`Error::Malformed`]。
    /// 読めない・書けないとき [`Error::Io`]。
    pub fn set_mail_judgment(&self, j: &MailJudgment) -> Result<(), Error> {
        let path = self.mail_judgments_path();
        検める(j).map_err(|why| Error::malformed(&path, why))?;
        let mut 全部 = self.mail_judgments()?;
        全部.retain(|x| x.id != j.id.trim());
        全部.push(MailJudgment {
            id: j.id.trim().to_owned(),
            label: j.label.trim().to_owned(),
            reason: j.reason.trim().to_owned(),
            who: j.who.trim().to_owned(),
            at: j.at,
        });
        if 全部.len() > 残す数 {
            全部.sort_by_key(|x| x.at);
            let 落とす = 全部.len() - 残す数;
            全部.drain(..落とす);
        }
        let mut out = format!("{HEADER}\n");
        for x in &全部 {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\n",
                x.id, x.label, x.reason, x.who, x.at
            ));
        }
        self.write_private(&path, &out, "エージェントの判定を書く")
    }
}
