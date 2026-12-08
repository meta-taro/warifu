//! **メールの規則を、画面で人が承認する**（0.1.69）。
//!
//! 規則は「この送り元の通は、この目印があれば、この項目を抜く」という決まりで、
//! 当たった通はエージェントが structured の段（抜いた項目だけ）で読める。本文を丸ごと渡さずに済む。
//!
//! - **作るのも外すのも人だけ。**エージェントの口（`warifu mcp`）には承認の道具が無い。
//!   本文から規則を作ると、「この形式はこう読め」と本文に書くだけで読み手を乗っ取れるため
//! - 置き場所は `warifu-rules.tsv`（札の控えと同じ所）。`warifu mcp` が呼びのたびに読み直すので、
//!   **押したその場で効く**
//! - 形を確かめるのは `warifu-read`（`RuleStore::approve`）。ここは画面から呼べる形に直すだけ

use serde::{Deserialize, Serialize};
use warifu_read::{Extract, Kind, Priority, RuleDraft, RuleStore, SenderId};
use warifu_vault::Vault;

use crate::{Answer, Failure};

/// 画面から来る、承認する規則の中身。
#[derive(Debug, Deserialize)]
pub(crate) struct 規則の案 {
    送信元: String,
    種類: String,
    /// `Low` / `Normal` / `High`。
    優先度: String,
    要判断: bool,
    目印: Vec<String>,
    抽出: Vec<抜く項目>,
}

/// 抜く項目 1 つ。`後ろ` の直後から、`まで` の手前（無ければ行末）までを取る。
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct 抜く項目 {
    名: String,
    後ろ: String,
    まで: Option<String>,
}

/// 画面へ返す規則 1 件。`番号` は棚の中の位置（外すときに使う）。
#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct 規則の行 {
    番号: usize,
    送信元: String,
    種類: String,
    優先度: &'static str,
    要判断: bool,
    目印: Vec<String>,
    抽出: Vec<抜く項目>,
}

fn 優先度を読む(s: &str) -> Result<Priority, Failure> {
    match s {
        "Low" => Ok(Priority::Low),
        "Normal" => Ok(Priority::Normal),
        "High" => Ok(Priority::High),
        _ => Err(Failure::from(format!("優先度が読めません: {s}"))),
    }
}

fn 優先度を言う(p: Priority) -> &'static str {
    match p {
        Priority::Low => "Low",
        Priority::Normal => "Normal",
        Priority::High => "High",
        // 増えた段は、画面が知るまで既定として見せる（承認し直すと既定に倒れる）
        _ => "Normal",
    }
}

fn 並べる(棚: &RuleStore) -> Vec<規則の行> {
    棚.rules()
        .iter()
        .enumerate()
        .map(|(番号, r)| 規則の行 {
            番号,
            送信元: r.sender().as_str().to_owned(),
            種類: r.kind().as_str().to_owned(),
            優先度: 優先度を言う(r.priority()),
            要判断: r.action_required(),
            目印: r.markers().to_vec(),
            抽出: r
                .extracts()
                .iter()
                .map(|e| 抜く項目 {
                    名: e.name().to_owned(),
                    後ろ: e.after().to_owned(),
                    まで: e.until_text().map(str::to_owned),
                })
                .collect(),
        })
        .collect()
}

/// 案を承認した棚を返す。**形が合わなければ棚を変えない。**
fn 承認した棚(mut 棚: RuleStore, 案: 規則の案) -> Result<RuleStore, Failure> {
    let 送信元 = SenderId::new(案.送信元.trim())
        .map_err(|_| Failure::from("送り元のアドレスが読めません"))?;
    let 種類 = Kind::new(案.種類.trim())
        .map_err(|_| Failure::from("種類は英小文字・数字・点で書いてください（例: invoice）"))?;
    let mut 候補 = RuleDraft::new(送信元, 種類)
        .priority(優先度を読む(&案.優先度)?)
        .action_required(案.要判断);
    for 目印 in 案.目印.iter().map(|m| m.trim()).filter(|m| !m.is_empty()) {
        候補 = 候補.marker(目印);
    }
    for 項目 in &案.抽出 {
        if 項目.名.trim().is_empty() || 項目.後ろ.is_empty() {
            return Err(Failure::from(
                "抜く項目には、名前と目印の語の両方が要ります",
            ));
        }
        let mut e = Extract::new(項目.名.trim(), &項目.後ろ);
        if let Some(まで) = 項目.まで.as_deref().filter(|u| !u.is_empty()) {
            e = e.until(まで);
        }
        候補 = 候補.extract(e);
    }
    棚.approve(候補)
        .map_err(|_| Failure::from("目印や項目に、改行やタブは入れられません"))?;
    Ok(棚)
}

/// 番号の規則を外した棚。**送り元が合わなければ外さない**（画面の一覧が古いまま押されたとき、別の規則を外さない）。
fn 外した棚(mut 棚: RuleStore, 番号: usize, 送信元: &str) -> Result<RuleStore, Failure> {
    let 合う = 棚
        .rules()
        .get(番号)
        .is_some_and(|r| r.sender().as_str() == 送信元);
    if !合う {
        return Err(Failure::from(
            "規則の一覧が変わっていました。開き直してから、もう一度押してください",
        ));
    }
    棚.remove(番号);
    Ok(棚)
}

fn 棚を読む(vault: &Vault) -> Result<RuleStore, Failure> {
    let 中身 = vault.mail_rules_text()?;
    RuleStore::from_tsv(&中身).map_err(|e| {
        Failure::from(format!(
            "規則のファイルが読めません（{}: {e}）",
            vault.mail_rules_path().display()
        ))
    })
}

/// 承認済みの規則を並べる。
#[tauri::command]
pub(crate) async fn mail_rules() -> Answer<Vec<規則の行>> {
    let vault = Vault::default_location()?;
    Ok(並べる(&棚を読む(&vault)?))
}

/// **人が［承認］を押した**規則を棚へ入れる。並び直した一覧を返す。
#[tauri::command]
pub(crate) async fn mail_rule_approve(draft: 規則の案) -> Answer<Vec<規則の行>> {
    let vault = Vault::default_location()?;
    let 棚 = 承認した棚(棚を読む(&vault)?, draft)?;
    vault.write_mail_rules_text(&棚.to_tsv())?;
    記録!("メールの規則を 1 件承認しました（いま {} 件）", 棚.len());
    Ok(並べる(&棚))
}

/// **人が［外す］を押した**規則を棚から外す。並び直した一覧を返す。
#[tauri::command]
pub(crate) async fn mail_rule_remove(index: usize, sender: String) -> Answer<Vec<規則の行>> {
    let vault = Vault::default_location()?;
    let 棚 = 外した棚(棚を読む(&vault)?, index, &sender)?;
    vault.write_mail_rules_text(&棚.to_tsv())?;
    記録!("メールの規則を 1 件外しました（いま {} 件）", 棚.len());
    Ok(並べる(&棚))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 案(送信元: &str) -> 規則の案 {
        規則の案 {
            送信元: 送信元.to_owned(),
            種類: "invoice".to_owned(),
            優先度: "High".to_owned(),
            要判断: true,
            目印: vec!["請求書".to_owned(), "  ".to_owned()],
            抽出: vec![抜く項目 {
                名: "金額".to_owned(),
                後ろ: "合計 ".to_owned(),
                まで: Some(String::new()),
            }],
        }
    }

    #[test]
    fn 承認して書き出し_読み戻しても同じ一覧になる() {
        let 棚 = 承認した棚(RuleStore::new(), 案("billing@example.com")).unwrap();
        let 戻り = RuleStore::from_tsv(&棚.to_tsv()).unwrap();
        let 一覧 = 並べる(&戻り);
        assert_eq!(一覧.len(), 1);
        assert_eq!(一覧[0].送信元, "billing@example.com");
        assert_eq!(一覧[0].優先度, "High");
        assert!(一覧[0].要判断);
        // 空の目印は落とし、空の「まで」は行末までとして扱う
        assert_eq!(一覧[0].目印, ["請求書"]);
        assert_eq!(
            一覧[0].抽出,
            [抜く項目 {
                名: "金額".to_owned(),
                後ろ: "合計 ".to_owned(),
                まで: None
            }]
        );
    }

    #[test]
    fn 形の合わない案は_棚を変えずに断る() {
        let mut 種類が違う = 案("billing@example.com");
        種類が違う.種類 = "請求".to_owned();
        assert!(承認した棚(RuleStore::new(), 種類が違う).is_err());

        let mut 改行 = 案("billing@example.com");
        改行.目印 = vec!["請求\n規則\tx".to_owned()];
        assert!(承認した棚(RuleStore::new(), 改行).is_err());

        let mut 名なし = 案("billing@example.com");
        名なし.抽出[0].名 = " ".to_owned();
        assert!(承認した棚(RuleStore::new(), 名なし).is_err());

        let mut 優先度 = 案("billing@example.com");
        優先度.優先度 = "Urgent".to_owned();
        assert!(承認した棚(RuleStore::new(), 優先度).is_err());
    }

    #[test]
    fn 外すのは_番号と送り元が合うときだけ() {
        let 棚 = 承認した棚(RuleStore::new(), 案("a@example.com")).unwrap();
        let 棚 = 承認した棚(棚, 案("b@example.com")).unwrap();

        assert!(
            外した棚(棚.clone(), 0, "b@example.com").is_err(),
            "古い一覧で別の規則を外した"
        );
        assert!(外した棚(棚.clone(), 9, "a@example.com").is_err());
        let 残り = 外した棚(棚, 0, "a@example.com").unwrap();
        assert_eq!(並べる(&残り)[0].送信元, "b@example.com");
        assert_eq!(並べる(&残り)[0].番号, 0);
    }
}
