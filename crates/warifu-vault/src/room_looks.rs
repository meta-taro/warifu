//! **ルームの印**（0.1.76）。アイコン・色・番号を、ルームごとに控える（`room-looks.tsv`）。
//!
//! 印は居る人みんなで同じにする（主催が配る）。どの機械も、居るルームの印を控え、
//! 立ち上げ直しても同じ印で出す。ルームを畳むと、その印も消す。

use std::fs;

use crate::{Error, ROOM_NAMES_MAX, Vault};

const ROOM_LOOKS_HEADER: &str = "warifu-room-looks-v1";

/// ルームの印 1 つ（アイコン・色・番号。空は「決めていない」）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ルームの印 {
    /// アイコンの名。
    pub アイコン: String,
    /// 色の名（`none` は色なし）。
    pub 色: String,
    /// 番号。
    pub 番号: String,
}

impl ルームの印 {
    /// 3 つとも空か（印を外したこと）。
    #[must_use]
    pub fn 空か(&self) -> bool {
        self.アイコン.is_empty() && self.色.is_empty() && self.番号.is_empty()
    }
}

/// TSV を壊す字（タブ・改行）を空白にして、前後を詰める。
fn 整える(文: &str) -> String {
    文.chars()
        .map(|c| {
            if matches!(c, '\t' | '\n' | '\r') {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Vault {
    /// ルームの印のファイル（0.1.76）。
    #[must_use]
    pub fn room_looks_path(&self) -> std::path::PathBuf {
        self.dir.join("room-looks.tsv")
    }

    /// **ルームの印**（id と印）。古く決めたものから並ぶ。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_looks(&self) -> Result<Vec<(String, ルームの印)>, Error> {
        let path = self.room_looks_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "ルームの印を読む"))?;
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != ROOM_LOOKS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_LOOKS_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let id = 欄.next().unwrap_or_default().trim().to_owned();
                let 印 = ルームの印 {
                    アイコン: 欄.next().unwrap_or_default().trim().to_owned(),
                    色: 欄.next().unwrap_or_default().trim().to_owned(),
                    番号: 欄.next().unwrap_or_default().trim().to_owned(),
                };
                (!id.is_empty() && !印.空か()).then_some((id, 印))
            })
            .collect())
    }

    /// ルームの印を書く。**同じルームは差し替えて後ろへ回す。3 つとも空なら行を消す。**
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_room_look(&self, id: &str, 印: &ルームの印) -> Result<(), Error> {
        let id = 整える(id);
        let 印 = ルームの印 {
            アイコン: 整える(&印.アイコン),
            色: 整える(&印.色),
            番号: 整える(&印.番号),
        };
        let mut 並び = self.room_looks()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        if !印.空か() {
            並び.push((id, 印));
        }
        let 余り = 並び.len().saturating_sub(ROOM_NAMES_MAX);
        並び.drain(..余り);
        let mut out = format!("{ROOM_LOOKS_HEADER}\n");
        for (id, 印) in &並び {
            out.push_str(&format!("{id}\t{}\t{}\t{}\n", 印.アイコン, 印.色, 印.番号));
        }
        self.write_private(&self.room_looks_path(), &out, "ルームの印を書く")
    }
}
