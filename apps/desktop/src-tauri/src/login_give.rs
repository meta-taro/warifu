//! **パスワード帳の 1 件を、人やエージェントへ渡す・受け取る**（0.1.69）。
//!
//! ```text
//!   渡す機械 ──［封をした 1 件］──► 受ける機械の画面「○○さんから『…』が届きました」［受け取る］［受け取らない］
//!            ◄──［受け取ったかの答え（封）］──
//! ```
//!
//! - 相手を 1 人選んで［渡す］だけ。ルームは選ばせない。運ぶ道は、その相手が入っているルームを裏で選ぶ
//!   （預け物と同じ `Notice::預け物` の便。直に線があれば直に、無ければ主催が運ぶ。主催は開けられない）
//! - いまつながっていなければ、封のまま控えて、つながったら届ける（`login-give-queue.tsv`）
//! - 封の中は渡した機械が署名し、宛の機械の鍵も入れる（`warifu-logins` の `give`）
//! - 受け取るかは、受ける機械の人が決める。エージェント宛てでも、その機械の人の画面に出る
//! - **この PC のエージェントへ渡す**ときは、線に載せない。そのログインに「このエージェント宛て」の印を付けるだけ
//!
//! 値（パスワード）は会話・記録・エージェントの口に出さない。

use std::sync::Mutex;

use tauri::{AppHandle, Emitter as _, Manager as _};
use warifu_core::PublicKey;
use warifu_logins::{give, 帳, 渡した答え, 渡す荷};
use warifu_meeting::MeetingId;
use warifu_vault::{LoginAgentMark, LoginMark, LoginParcel};

use crate::login_book::{人の名, 今, 控え, 置き場, 記録する};
use crate::room_secret::便;
use crate::{Answer, Bridge, Failure, key_to_string};

/// 画面へ「届いた」の並びを渡す。
pub const EVENT_OFFERS: &str = "warifu://login-offers";
/// 画面へ、渡した相手の答えを 1 行で知らせる。
pub const EVENT_NOTICE: &str = "warifu://login-notice";

/// 渡す相手の候補。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct 渡す相手 {
    /// `人` か `エージェント`。
    pub 種: String,
    /// その人・エージェントの機械の鍵（文字）。
    pub 鍵: String,
    /// 呼び名（人の名・エージェントの名札）。
    pub 名: String,
    /// この PC のエージェントか。
    #[serde(default)]
    pub この機械: bool,
    /// いまつながっているか（つながっていなければ、つながったら届く）。
    #[serde(default)]
    pub つながっている: bool,
}

/// 届いて、人の答えを待っている 1 件。**パスワードは持たない**（封のまま持ち、受け取るときに開ける）。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 届いた荷 {
    /// 答えるときに指す番号。
    pub 番号: String,
    /// 渡した人の名。
    pub 渡した人: String,
    /// 名前。
    pub title: String,
    /// ID。
    pub username: String,
    /// エージェント宛てなら、その名札。
    pub エージェント: Option<String>,
    #[serde(skip)]
    封: String,
    #[serde(skip)]
    渡した機械: Option<PublicKey>,
}

static 届いた棚: Mutex<Vec<届いた荷>> = Mutex::new(Vec::new());
/// 渡した番号 → ログインの id（答えが来たときに記録へ書くため）。
static 渡した番号: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn 棚() -> std::sync::MutexGuard<'static, Vec<届いた荷>> {
    届いた棚.lock().expect("毒されていない")
}

/// **その相手の機械と同じルーム**。無ければ `None`。
///
/// 直に線があれば、どのルームの便でも直に届く（`room_secret_net::出す` が先に直の線を試す）。
/// 無ければ、そのルームの主催が運ぶ。同じ相手には毎回同じルームを選ぶ（並びを決めておく）。
async fn 道を選ぶ(bridge: &Bridge, 宛: PublicKey) -> Option<MeetingId> {
    let 会議 = bridge.conferences.lock().await;
    let mut 入っている: Vec<MeetingId> = 会議
        .iter()
        .filter(|(_, c)| c.members().contains(&宛))
        .map(|(m, _)| *m)
        .collect();
    入っている.sort_by_key(ToString::to_string);
    入っている.into_iter().next()
}

/// **渡す相手の候補**。この PC のエージェント、覚えている人、ルームで話したほかの PC のエージェント。
#[tauri::command]
pub async fn login_give_candidates(app: AppHandle) -> Answer<Vec<渡す相手>> {
    let bridge = app.state::<Bridge>();
    let me = key_to_string(bridge.device.public_key());
    let mut 並び: Vec<渡す相手> = crate::desk::席の名札たち()
        .into_iter()
        .map(|名| 渡す相手 {
            種: "エージェント".into(),
            鍵: me.clone(),
            名,
            この機械: true,
            つながっている: true,
        })
        .collect();
    let 会議: Vec<(MeetingId, Vec<String>)> = bridge
        .conferences
        .lock()
        .await
        .iter()
        .map(|(m, c)| (*m, c.members().iter().map(|k| key_to_string(*k)).collect()))
        .collect();
    let つながっている = |鍵: &str| 会議.iter().any(|(_, 面々)| 面々.iter().any(|k| k == 鍵));
    for (鍵, 名) in crate::desk::連絡先の組() {
        if 鍵 == me || 並び.iter().any(|a| a.種 == "人" && a.鍵 == 鍵) {
            continue;
        }
        並び.push(渡す相手 {
            種: "人".into(),
            つながっている: つながっている(&鍵),
            鍵,
            名,
            この機械: false,
        });
    }
    let 面々: Vec<String> = 会議
        .iter()
        .flat_map(|(_, 面々)| 面々.iter().cloned())
        .collect();
    名の無い人を足す(&mut 並び, &me, &面々, crate::claimed::引く);
    for (m, 面々) in &会議 {
        let ほか: Vec<String> = 面々.iter().filter(|k| **k != me).cloned().collect();
        for (鍵, 名) in crate::desk::部屋で話した席(&m.to_string(), &ほか) {
            if 並び
                .iter()
                .any(|a| a.種 == "エージェント" && a.鍵 == 鍵 && a.名 == 名)
            {
                continue;
            }
            並び.push(渡す相手 {
                種: "エージェント".into(),
                鍵,
                名,
                この機械: false,
                つながっている: true,
            });
        }
    }
    Ok(並び)
}

/// **連絡先に名前を付けていない、いまルームに居る人**を候補へ足す（0.1.69）。
///
/// 名前を付けた相手だけを出すと、初めて会った人へは渡せず、なぜ出ないかも分からない。
/// 名は相手の名乗り、無ければ鍵の頭。同じ機械は 1 回だけ出す。
fn 名の無い人を足す(
    並び: &mut Vec<渡す相手>,
    me: &str,
    面々: &[String],
    名乗り: impl Fn(&str) -> Option<String>,
) {
    for 鍵 in 面々 {
        if 鍵 == me || 並び.iter().any(|a| a.種 == "人" && &a.鍵 == 鍵) {
            continue;
        }
        let 名 = 名乗り(鍵).unwrap_or_else(|| {
            let 頭: String = 鍵.chars().take(12).collect();
            format!("{頭}…")
        });
        並び.push(渡す相手 {
            種: "人".into(),
            鍵: 鍵.clone(),
            名,
            この機械: false,
            つながっている: true,
        });
    }
}

/// 渡した結果。
#[derive(Debug, Clone, serde::Serialize)]
pub struct 渡した結果 {
    /// いま届けたか（`false` なら、つながったら届く）。
    pub 届いた: bool,
}

/// **渡す**（人だけ）。相手を 1 人選ぶだけ。つながっていなければ控えて、つながったら届ける。
#[tauri::command]
pub async fn login_give(
    app: AppHandle, id: String, 相手: 渡す相手
) -> Answer<渡した結果> {
    let bridge = app.state::<Bridge>();
    let me = key_to_string(bridge.device.public_key());
    let エージェント = (相手.種 == "エージェント").then_some(相手.名.as_str());
    // **この PC のエージェントへ**：線に載せず、印を付けるだけ（渡すのはこの PC の人なので、受け取るかは聞かない）
    if 相手.鍵 == me {
        let Some(名札) = エージェント else {
            return Err(Failure::from("自分には渡せません"));
        };
        帳::new(置き場()).引く(&id)?;
        控え()?.set_login_agent_mark(
            &LoginAgentMark {
                id: id.clone(),
                agent: 名札.to_owned(),
                mark: LoginMark::For,
            },
            true,
        )?;
        記録する(&id, "渡した", 名札, &人の名());
        crate::login_book::変わった(&app);
        return Ok(渡した結果 { 届いた: true });
    }
    let 宛: PublicKey = 相手
        .鍵
        .parse()
        .map_err(|_| Failure::from("相手の機械の鍵が読めません"))?;
    let 荷 = give::荷を作る(&帳::new(置き場()), &id, &人の名(), エージェント)?;
    let 封 = give::封をする(&bridge.device, &荷, &宛)?;
    if let Ok(mut 控え) = 渡した番号.lock() {
        控え.push((荷.番号.clone(), id.clone()));
        let 余り = 控え.len().saturating_sub(256);
        控え.drain(..余り);
    }
    記録する(&id, "渡した", &相手.名, &人の名());
    let 届いた = 運ぶ(&bridge, 宛, &便::ログイン { 封: 封.clone() }).await;
    if !届いた {
        let v = 控え()?;
        let mut 荷たち = v.login_queue().unwrap_or_default();
        荷たち.push(LoginParcel {
            number: 荷.番号.clone(),
            to: 相手.鍵.clone(),
            seal: 封,
            at: 今(),
        });
        v.save_login_queue(&荷たち)?;
        記録!("パスワード帳: 相手がつながっていないので、封のまま控えました");
    } else {
        記録!("パスワード帳: 1 件を封にして渡しました");
    }
    crate::login_book::変わった(&app);
    Ok(渡した結果 { 届いた })
}

/// 便をその機械へ出す。同じルームが無ければ `false`。
async fn 運ぶ(bridge: &Bridge, 宛: PublicKey, 便: &便) -> bool {
    match 道を選ぶ(bridge, 宛).await {
        Some(m) => crate::room_secret_net::出す(bridge, m, 宛, 便).await,
        None => false,
    }
}

/// **控えた荷を届け直す**（つながったら届く）。届いたものを控えから外す。
pub(crate) async fn 届け直す(app: &AppHandle) {
    let Ok(v) = 控え() else {
        return;
    };
    let 荷たち = v.login_queue().unwrap_or_default();
    if 荷たち.is_empty() {
        return;
    }
    let bridge = app.state::<Bridge>();
    let mut 残す = Vec::new();
    for 荷 in 荷たち {
        let 届いた = match 荷.to.parse::<PublicKey>() {
            Ok(宛) => {
                運ぶ(
                    &bridge,
                    宛,
                    &便::ログイン {
                        封: 荷.seal.clone(),
                    },
                )
                .await
            }
            Err(_) => true, // 読めない宛は、いつまでも届かない。控えに残さない
        };
        if !届いた {
            残す.push(荷);
        }
    }
    if let Err(e) = v.save_login_queue(&残す) {
        記録!("パスワード帳: 控えた荷を書き直せませんでした: {e}");
    }
}

/// **控えた荷の見張り**（20 秒ごと）。
pub(crate) async fn 見張る(app: AppHandle) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        届け直す(&app).await;
    }
}

/// **封をした 1 件が届いた**（`room_secret_net` から）。開けて確かめ、人の答えを待つ棚に置く。
pub(crate) fn 届いた(app: &AppHandle, from: PublicKey, 封: &str) {
    let bridge = app.state::<Bridge>();
    let (荷, 署名した) = match give::開ける::<渡す荷>(&bridge.device, 封) {
        Ok(x) => x,
        Err(e) => {
            記録!("パスワード帳: 届いた封を受けませんでした: {e}");
            return;
        }
    };
    {
        let mut 棚 = 棚();
        if 棚.iter().any(|x| x.番号 == 荷.番号) {
            return;
        }
        棚.push(届いた荷 {
            番号: 荷.番号.clone(),
            渡した人: 渡した人の名(&荷.渡した人, &署名した),
            title: 荷.title.clone(),
            username: 荷.username.clone(),
            エージェント: 荷.エージェント.clone(),
            封: 封.to_owned(),
            渡した機械: Some(署名した),
        });
    }
    let _ = from;
    記録!("パスワード帳: 封をした 1 件が届きました（人の答えを待ちます）");
    let _ = app.emit(EVENT_OFFERS, 並べる());
    crate::notify::承認を頼む(app, "パスワードが届きました。受け取るか決めてください");
}

/// 渡した人の名（連絡帳の名があればそれ。無ければ荷に書いてあった名）。
fn 渡した人の名(書いてあった: &str, 鍵: &PublicKey) -> String {
    let 字 = key_to_string(*鍵);
    crate::desk::連絡先の組()
        .into_iter()
        .find(|(k, _)| *k == 字)
        .map(|(_, n)| n)
        .or_else(|| crate::claimed::引く(&字))
        .unwrap_or_else(|| {
            if 書いてあった.trim().is_empty() {
                crate::短く(&字)
            } else {
                書いてあった.trim().to_owned()
            }
        })
}

/// **答えが届いた**（渡した機械で）。1 行で知らせる。
pub(crate) fn 答えが届いた(app: &AppHandle, 封: &str) {
    let bridge = app.state::<Bridge>();
    let (答え, _) = match give::開ける::<渡した答え>(&bridge.device, 封) {
        Ok(x) => x,
        Err(e) => {
            記録!("パスワード帳: 届いた答えを受けませんでした: {e}");
            return;
        }
    };
    let id = 渡した番号.lock().ok().and_then(|控え| {
        控え
            .iter()
            .find(|(n, _)| *n == 答え.番号)
            .map(|(_, id)| id.clone())
    });
    if let Some(id) = id {
        記録する(
            &id,
            if 答え.受けた {
                "受け取られた"
            } else {
                "受け取られなかった"
            },
            &答え.名,
            "",
        );
        crate::login_book::変わった(app);
    }
    // 文は画面が訳す（名前と受け取ったかだけを渡す）
    let _ = app.emit(EVENT_NOTICE, &答え);
}

/// 人の答えを待っている、届いた荷。
#[must_use]
pub fn 並べる() -> Vec<届いた荷> {
    棚().clone()
}

/// 画面が窓を出すための並び（立ち上げ直したときに取りに来る）。
#[tauri::command]
pub fn login_offers() -> Vec<届いた荷> {
    並べる()
}

/// **人が答えた**（［受け取る］／［受け取らない］）。受け取るなら、ここで初めて帳にしまう。渡した機械へ答えを返す。
#[tauri::command]
pub async fn login_offer_answer(app: AppHandle, 番号: String, 受ける: bool) -> Answer<()> {
    let 荷 = {
        let mut 棚 = 棚();
        let Some(i) = 棚.iter().position(|x| x.番号 == 番号) else {
            return Err(Failure::from("その荷には、もう答えています"));
        };
        棚.remove(i)
    };
    let _ = app.emit(EVENT_OFFERS, 並べる());
    let bridge = app.state::<Bridge>();
    let (しまった, 返す) =
        答えをまとめる(置き場(), &控え()?, &bridge.device, &荷, 受ける, &人の名())?;
    if しまった.is_some() {
        crate::login_book::変わった(&app);
    }
    記録!(
        "パスワード帳: 届いた 1 件を{}",
        if 受ける {
            "受け取りました"
        } else {
            "受け取りませんでした"
        }
    );
    if let Some((渡した機械, 封)) = 返す {
        if !運ぶ(&bridge, 渡した機械, &便::ログインの答え { 封 }).await {
            記録!("パスワード帳: 渡した PC へ答えを返せませんでした（いまつながっていません）");
        }
    }
    Ok(())
}

/// しまった 1 件と、渡した機械へ返す答えの封（宛の鍵・封）。
type 答えのまとめ = (Option<warifu_logins::ログイン>, Option<(PublicKey, String)>);

/// **人の答えをまとめる。**受け取るなら、ここで初めて封を開けて帳にしまう（エージェント宛てなら、その印も付ける）。
/// 返りは、しまった 1 件と、渡した機械へ返す答えの封。
pub(crate) fn 答えをまとめる(
    場: &dyn warifu_logins::置き場,
    v: &warifu_vault::Vault,
    自分: &warifu_core::Device,
    荷: &届いた荷,
    受ける: bool,
    自分の名: &str,
) -> Result<答えのまとめ, String> {
    let しまった = if 受ける {
        let (中, _) = give::開ける::<渡す荷>(自分, &荷.封)?;
        let l = give::受け取る(&帳::new(場), &中).map_err(|e| e.to_string())?;
        if let Some(名札) = &中.エージェント {
            v.set_login_agent_mark(
                &LoginAgentMark {
                    id: l.id.clone(),
                    agent: 名札.clone(),
                    mark: LoginMark::For,
                },
                true,
            )
            .map_err(|e| e.to_string())?;
        }
        if let Err(e) = v.append_login_log(&warifu_vault::LoginLog {
            id: l.id.clone(),
            what: "受け取った".into(),
            who: 荷.渡した人.clone(),
            pressed: 自分の名.to_owned(),
            at: 今(),
        }) {
            記録!("パスワード帳: 記録を書けませんでした: {e}");
        }
        Some(l)
    } else {
        None
    };
    let 返す = match 荷.渡した機械 {
        Some(渡した機械) => {
            let 答え = 渡した答え {
                番号: 荷.番号.clone(),
                受けた: 受ける,
                名: 自分の名.to_owned(),
                title: 荷.title.clone(),
            };
            Some((渡した機械, give::封をする(自分, &答え, &渡した機械)?))
        }
        None => None,
    };
    Ok((しまった, 返す))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 渡した側への知らせは_名前と受け取ったかだけで_パスワードは無い() {
        let 答え = 渡した答え {
            番号: "1".into(),
            受けた: true,
            名: "見本".into(),
            title: "見本ショップ".into(),
        };
        let 字 = serde_json::to_string(&答え).expect("字");
        assert!(字.contains(r#""受けた":true"#) && 字.contains("見本ショップ"));
        assert!(!字.contains("password"));
    }

    #[test]
    fn 名前を付けていない_ルームの人も候補に出て_自分と重なりは出ない() {
        let mut 並び = vec![渡す相手 {
            種: "人".into(),
            鍵: "BBBB".into(),
            名: "付けた名".into(),
            この機械: false,
            つながっている: true,
        }];
        let 面々: Vec<String> = ["ME", "BBBB", "CCCCCCCCCCCCCCCC", "DDDD", "CCCCCCCCCCCCCCCC"]
            .map(String::from)
            .to_vec();
        名の無い人を足す(&mut 並び, "ME", &面々, |k| {
            (k == "DDDD").then(|| "名乗った人".into())
        });
        let 名: Vec<&str> = 並び.iter().map(|a| a.名.as_str()).collect();
        assert_eq!(名, ["付けた名", "CCCCCCCCCCCC…", "名乗った人"]);
        assert!(並び.iter().all(|a| a.種 == "人" && a.つながっている));
    }

    fn 機械(名: &str) -> warifu_core::Device {
        warifu_core::Seed::generate()
            .expect("乱数")
            .profile("試験")
            .device(名)
    }

    fn 仮の控え(名: &str) -> warifu_vault::Vault {
        let dir = std::env::temp_dir().join(format!(
            "warifu-login-give-{名}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("作れる");
        warifu_vault::Vault::at(dir)
    }

    /// 渡す機械で封をし、受ける機械で開けて棚に置いた形（`届いた` と同じ手順）。
    fn 届いた形(
        渡す側: &warifu_core::Device,
        受ける側: &warifu_core::Device,
        エージェント: Option<&str>,
    ) -> 届いた荷 {
        let 場 = warifu_logins::book::試し::箱::default();
        let id = 帳::new(&場)
            .しまう(&warifu_logins::書くもの {
                title: "見本ショップ".into(),
                username: "user@example.com".into(),
                password: "pa55-見本".into(),
                url: "https://example.com".into(),
                note: String::new(),
            })
            .expect("しまえる")
            .id;
        let 荷 = give::荷を作る(&帳::new(&場), &id, "渡す人", エージェント).expect("作れる");
        let 封 = give::封をする(渡す側, &荷, &受ける側.public_key()).expect("封");
        let (開けた, 署名した) = give::開ける::<渡す荷>(受ける側, &封).expect("開く");
        届いた荷 {
            番号: 開けた.番号,
            渡した人: 開けた.渡した人,
            title: 開けた.title,
            username: 開けた.username,
            エージェント: 開けた.エージェント,
            封,
            渡した機械: Some(署名した),
        }
    }

    #[test]
    fn 受け取ると帳に入り_エージェント宛てなら印が付き_渡した機械にだけ開ける答えを返す() {
        let (渡す側, 受ける側) = (機械("A"), 機械("B"));
        let 荷 = 届いた形(&渡す側, &受ける側, Some("見本エージェント"));
        let 場 = warifu_logins::book::試し::箱::default();
        let v = 仮の控え("受ける");
        let (しまった, 返す) =
            答えをまとめる(&場, &v, &受ける側, &荷, true, "受ける人").expect("まとまる");
        let l = しまった.expect("しまった");
        assert_eq!(帳::new(&場).パスワード(&l.id).expect("読める"), "pa55-見本");
        let 印 = v.login_agent_marks().expect("読める");
        assert_eq!(印.len(), 1);
        assert_eq!(印[0].agent, "見本エージェント");
        assert_eq!(印[0].mark, LoginMark::For);
        assert_eq!(v.login_log().expect("読める")[0].what, "受け取った");
        let (宛, 封) = 返す.expect("返す");
        assert_eq!(宛, 渡す側.public_key());
        let (答え, _) = give::開ける::<渡した答え>(&渡す側, &封).expect("開く");
        assert!(答え.受けた);
        assert_eq!(答え.名, "受ける人");
        assert!(give::開ける::<渡した答え>(&受ける側, &封).is_err());
    }

    #[test]
    fn 受け取らないと帳は変わらず_受け取らなかったと返す() {
        let (渡す側, 受ける側) = (機械("A"), 機械("B"));
        let 荷 = 届いた形(&渡す側, &受ける側, None);
        let 場 = warifu_logins::book::試し::箱::default();
        let v = 仮の控え("断る");
        let (しまった, 返す) =
            答えをまとめる(&場, &v, &受ける側, &荷, false, "受ける人").expect("まとまる");
        assert!(しまった.is_none());
        assert!(場.名前たち().is_empty(), "置き場に何も書いていない");
        let (_, 封) = 返す.expect("返す");
        let (答え, _) = give::開ける::<渡した答え>(&渡す側, &封).expect("開く");
        assert!(!答え.受けた);
        assert_eq!(答え.title, "見本ショップ");
    }

    #[test]
    fn 届いた荷の並びに_封もパスワードも出ない() {
        let 荷 = 届いた荷 {
            番号: "1".into(),
            渡した人: "見本".into(),
            title: "見本ショップ".into(),
            username: "u".into(),
            エージェント: None,
            封: "SEALED".into(),
            渡した機械: None,
        };
        let 字 = serde_json::to_string(&荷).expect("字");
        assert!(!字.contains("SEALED") && !字.contains("password"));
    }
}
