//! **部屋の預け物の控え**（0.1.68）。開発・試しの ID・パスワード・API キーを、部屋の決めた相手にだけ渡す。
//!
//! 中身（名前・目的・値・預けた人・宛先）は**ここに書かない**。ここに置くのは、開けられないものと乱数の id だけ。
//!
//! - **封の束**（`room-secret-bundles.tsv`）：部屋の主催の機械が持つ。預け物の id・版・対象者の機械の鍵ごとの封。
//!   主催が対象者でなければ、主催には開けられない（配るだけ）
//! - **写しの目録**（`room-secret-index.tsv`）：対象者の機械が持つ。部屋 id・預け物の id・版だけ。
//!   中身は OS の秘密の置き場（キーチェーン／資格情報マネージャー）にあり、この目録から引く
//! - **見た記録**（`room-secret-log.tsv`）：対象者の機械が持つ。部屋 id・預け物の id・何をしたか・誰が・誰が押したか・いつ。
//!   値も名前も書かない（名前は画面が写しから引いて見せる）
//!
//! 封を作る・開ける・置き場へ入れるのは画面の側（`warifu-seal` と OS の置き場を持つ所）で、ここは読み書きだけ。

use std::fs;
use std::path::PathBuf;

use crate::{Error, Vault};

const BUNDLES_HEADER: &str = "warifu-room-secret-bundles-v1";
const INDEX_HEADER: &str = "warifu-room-secret-index-v1";
const LOG_HEADER: &str = "warifu-room-secret-log-v1";

/// 1 つの預け物につき残す見た記録の数（古いものから落とす）。
pub const ROOM_SECRET_LOG_MAX: usize = 200;

/// **封の束**の 1 件（主催の機械が持つ）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSecretBundle {
    /// 部屋の id（全文）。
    pub room: String,
    /// 預け物の id（乱数・中身と結び付かない）。
    pub id: String,
    /// 版。直す・取り消すたびに 1 つ上がる。
    pub version: u64,
    /// 預けた機械の鍵（文字）。直す・取り消すのは、この機械から来たものだけを受ける。
    pub owner: String,
    /// 対象者の機械の鍵（文字）と、その鍵宛ての封（base64）。取り消した版では「消した」の印の封。
    pub seals: Vec<(String, String)>,
}

/// **写しの目録**の 1 件（対象者の機械が持つ）。中身は OS の置き場にある。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSecretCopy {
    /// 部屋の id（全文）。
    pub room: String,
    /// 預け物の id。
    pub id: String,
    /// いま置いている版。
    pub version: u64,
}

/// **見た記録**の 1 行。値も名前も持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSecretLog {
    /// 部屋の id（全文）。
    pub room: String,
    /// 預け物の id。
    pub id: String,
    /// 何をしたか（`見た`・`取り出した`・`断った` など）。
    pub what: String,
    /// 誰が（人の名乗りか席の名札）。
    pub who: String,
    /// エージェントの取り出しなら、許可を押した人。人が見たときは空。
    pub pressed: String,
    /// いつ（UNIX 秒）。
    pub at: u64,
}

/// 封の束の 1 行（部屋・id・版・持ち主・鍵=封…）。
fn 束の行(b: &RoomSecretBundle) -> Vec<String> {
    let mut 行 = vec![
        b.room.clone(),
        b.id.clone(),
        b.version.to_string(),
        b.owner.clone(),
    ];
    行.extend(b.seals.iter().map(|(k, s)| format!("{k}={s}")));
    行
}

/// タブ区切りの 1 欄に置いてよいか（空でなく、タブ・改行・制御文字を含まない）。
fn 欄か(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(char::is_control)
}

impl Vault {
    /// 封の束の置き場所。
    #[must_use]
    pub fn room_secret_bundles_path(&self) -> PathBuf {
        self.dir.join("room-secret-bundles.tsv")
    }

    /// 写しの目録の置き場所。
    #[must_use]
    pub fn room_secret_index_path(&self) -> PathBuf {
        self.dir.join("room-secret-index.tsv")
    }

    /// 見た記録の置き場所。
    #[must_use]
    pub fn room_secret_log_path(&self) -> PathBuf {
        self.dir.join("room-secret-log.tsv")
    }

    pub(crate) fn 預け物の行たち(
        &self,
        path: &PathBuf,
        header: &str,
        doing: &'static str,
    ) -> Result<Vec<Vec<String>>, Error> {
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(path, doing)(e)),
        };
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != header {
            return Err(Error::malformed(
                path,
                format!("見出しが違います（{header} を待っていました）"),
            ));
        }
        Ok(lines
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.split('\t').map(str::to_owned).collect())
            .collect())
    }

    pub(crate) fn 預け物の行を書く(
        &self,
        path: &PathBuf,
        header: &str,
        行たち: &[Vec<String>],
        doing: &'static str,
    ) -> Result<(), Error> {
        if 行たち.is_empty() {
            return match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(Error::io(path, doing)(e)),
            };
        }
        let mut out = format!("{header}\n");
        for 行 in 行たち {
            out.push_str(&行.join("\t"));
            out.push('\n');
        }
        self.write_private(path, &out, doing)
    }

    /// **封の束**（主催の機械が持つもの・全部の部屋）。
    ///
    /// # Errors
    /// 見出しが違う・読めないとき。
    pub fn room_secret_bundles(&self) -> Result<Vec<RoomSecretBundle>, Error> {
        let path = self.room_secret_bundles_path();
        Ok(self
            .預け物の行たち(&path, BUNDLES_HEADER, "預け物の封を読む")?
            .into_iter()
            .filter_map(|欄| {
                let [部屋, id, 版, 持ち主, 封たち @ ..] = 欄.as_slice() else {
                    return None;
                };
                let seals: Vec<(String, String)> = 封たち
                    .iter()
                    .filter_map(|f| {
                        let (鍵, 封) = f.split_once('=')?;
                        (欄か(鍵) && 欄か(封)).then(|| (鍵.to_owned(), 封.to_owned()))
                    })
                    .collect();
                let version = 版.parse().ok()?;
                (欄か(部屋) && 欄か(id) && 欄か(持ち主) && !seals.is_empty()).then(|| {
                    RoomSecretBundle {
                        room: 部屋.clone(),
                        id: id.clone(),
                        version,
                        owner: 持ち主.clone(),
                        seals,
                    }
                })
            })
            .collect())
    }

    /// 封の束を 1 件置き換える（同じ部屋・同じ id は新しいものに）。
    ///
    /// # Errors
    /// 欄に置けない字がある・読めない・書けないとき。
    pub fn save_room_secret_bundle(&self, 束: &RoomSecretBundle) -> Result<(), Error> {
        let path = self.room_secret_bundles_path();
        if !欄か(&束.room)
            || !欄か(&束.id)
            || !欄か(&束.owner)
            || 束.seals.is_empty()
            || 束
                .seals
                .iter()
                .any(|(k, s)| !欄か(k) || !欄か(s) || k.contains('='))
        {
            return Err(Error::malformed(&path, "預け物の封の形が違います"));
        }
        let mut 残す: Vec<RoomSecretBundle> = self
            .room_secret_bundles()?
            .into_iter()
            .filter(|b| !(b.room == 束.room && b.id == 束.id))
            .collect();
        残す.push(束.clone());
        let 行たち: Vec<Vec<String>> = 残す.iter().map(束の行).collect();
        self.預け物の行を書く(&path, BUNDLES_HEADER, &行たち, "預け物の封を書く")
    }

    /// **写しの目録**（この機械に置いている預け物）。
    ///
    /// # Errors
    /// 見出しが違う・読めないとき。
    pub fn room_secret_copies(&self) -> Result<Vec<RoomSecretCopy>, Error> {
        let path = self.room_secret_index_path();
        Ok(self
            .預け物の行たち(&path, INDEX_HEADER, "預け物の目録を読む")?
            .into_iter()
            .filter_map(|欄| {
                let [部屋, id, 版] = 欄.as_slice() else {
                    return None;
                };
                let version = 版.parse().ok()?;
                (欄か(部屋) && 欄か(id)).then(|| RoomSecretCopy {
                    room: 部屋.clone(),
                    id: id.clone(),
                    version,
                })
            })
            .collect())
    }

    /// 目録に 1 件置き換える（同じ部屋・同じ id は新しい版に）。
    ///
    /// # Errors
    /// 欄に置けない字がある・読めない・書けないとき。
    pub fn save_room_secret_copy(&self, 写し: &RoomSecretCopy) -> Result<(), Error> {
        let path = self.room_secret_index_path();
        if !欄か(&写し.room) || !欄か(&写し.id) {
            return Err(Error::malformed(&path, "預け物の目録の形が違います"));
        }
        let mut 残す: Vec<RoomSecretCopy> = self
            .room_secret_copies()?
            .into_iter()
            .filter(|c| !(c.room == 写し.room && c.id == 写し.id))
            .collect();
        残す.push(写し.clone());
        self.目録を書く(&残す)
    }

    /// 目録から 1 件消す。消えたら `true`。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn forget_room_secret_copy(&self, 部屋: &str, id: &str) -> Result<bool, Error> {
        let 前 = self.room_secret_copies()?;
        let 残す: Vec<RoomSecretCopy> = 前
            .iter()
            .filter(|c| !(c.room == 部屋 && c.id == id))
            .cloned()
            .collect();
        if 残す.len() == 前.len() {
            return Ok(false);
        }
        self.目録を書く(&残す)?;
        Ok(true)
    }

    fn 目録を書く(&self, 写したち: &[RoomSecretCopy]) -> Result<(), Error> {
        let 行たち: Vec<Vec<String>> = 写したち
            .iter()
            .map(|c| vec![c.room.clone(), c.id.clone(), c.version.to_string()])
            .collect();
        self.預け物の行を書く(
            &self.room_secret_index_path(),
            INDEX_HEADER,
            &行たち,
            "預け物の目録を書く",
        )
    }

    /// **見た記録**（全部・古い順）。
    ///
    /// # Errors
    /// 見出しが違う・読めないとき。
    pub fn room_secret_log(&self) -> Result<Vec<RoomSecretLog>, Error> {
        let path = self.room_secret_log_path();
        Ok(self
            .預け物の行たち(&path, LOG_HEADER, "預け物の記録を読む")?
            .into_iter()
            .filter_map(|欄| {
                let [部屋, id, 何, 誰, 押した, いつ] = 欄.as_slice() else {
                    return None;
                };
                Some(RoomSecretLog {
                    room: 部屋.clone(),
                    id: id.clone(),
                    what: 何.clone(),
                    who: 誰.clone(),
                    pressed: 押した.clone(),
                    at: いつ.parse().ok()?,
                })
            })
            .collect())
    }

    /// 見た記録に 1 行足す。1 つの預け物につき [`ROOM_SECRET_LOG_MAX`] 行まで（古いものから落とす）。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn append_room_secret_log(&self, 行: &RoomSecretLog) -> Result<(), Error> {
        let 整える = |s: &str| -> String {
            s.chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect()
        };
        let mut 全部 = self.room_secret_log()?;
        全部.push(RoomSecretLog {
            who: 整える(&行.who),
            pressed: 整える(&行.pressed),
            what: 整える(&行.what),
            ..行.clone()
        });
        let 同じ数 = 全部
            .iter()
            .filter(|l| l.room == 行.room && l.id == 行.id)
            .count();
        let mut 落とす = 同じ数.saturating_sub(ROOM_SECRET_LOG_MAX);
        全部.retain(|l| {
            if 落とす > 0 && l.room == 行.room && l.id == 行.id {
                落とす -= 1;
                return false;
            }
            true
        });
        self.記録を書く(&全部)
    }

    fn 記録を書く(&self, 全部: &[RoomSecretLog]) -> Result<(), Error> {
        let 行たち: Vec<Vec<String>> = 全部
            .iter()
            .map(|l| {
                vec![
                    l.room.clone(),
                    l.id.clone(),
                    l.what.clone(),
                    l.who.clone(),
                    l.pressed.clone(),
                    l.at.to_string(),
                ]
            })
            .collect();
        self.預け物の行を書く(
            &self.room_secret_log_path(),
            LOG_HEADER,
            &行たち,
            "預け物の記録を書く",
        )
    }

    /// その預け物の見た記録を消す（写しが消えたとき）。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn forget_room_secret_log(&self, 部屋: &str, id: &str) -> Result<(), Error> {
        let mut 全部 = self.room_secret_log()?;
        let 前 = 全部.len();
        全部.retain(|l| !(l.room == 部屋 && l.id == id));
        if 全部.len() == 前 {
            return Ok(());
        }
        self.記録を書く(&全部)
    }

    /// **部屋を畳んだ。**その部屋の封の束・目録・記録を消し、消した目録（OS の置き場から消すもの）を返す。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn forget_room_secrets(&self, 部屋: &str) -> Result<Vec<RoomSecretCopy>, Error> {
        let 束 = self.room_secret_bundles()?;
        if 束.iter().any(|b| b.room == 部屋) {
            let 行たち: Vec<Vec<String>> =
                束.iter().filter(|b| b.room != 部屋).map(束の行).collect();
            self.預け物の行を書く(
                &self.room_secret_bundles_path(),
                BUNDLES_HEADER,
                &行たち,
                "預け物の封を書く",
            )?;
        }
        let 写し = self.room_secret_copies()?;
        let (消す, 残す): (Vec<_>, Vec<_>) = 写し.into_iter().partition(|c| c.room == 部屋);
        if !消す.is_empty() {
            self.目録を書く(&残す)?;
        }
        let mut 記録 = self.room_secret_log()?;
        let 前 = 記録.len();
        記録.retain(|l| l.room != 部屋);
        if 記録.len() != 前 {
            self.記録を書く(&記録)?;
        }
        Ok(消す)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 仮の置き場(名: &str) -> Vault {
        let dir = std::env::temp_dir().join(format!(
            "warifu-vault-room-secret-{名}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("作れる");
        Vault::at(dir)
    }

    fn 束(部屋: &str, id: &str, 版: u64) -> RoomSecretBundle {
        RoomSecretBundle {
            room: 部屋.into(),
            id: id.into(),
            version: 版,
            owner: "KEYA".into(),
            seals: vec![
                ("KEYA".into(), "c2VhbA".into()),
                ("KEYB".into(), "c2VhbDI".into()),
            ],
        }
    }

    #[test]
    fn 封の束は_部屋と_id_ごとに置き換わり_畳めば部屋ごと消える() {
        let v = 仮の置き場("束");
        assert!(v.room_secret_bundles().expect("無くても読める").is_empty());
        v.save_room_secret_bundle(&束("A", "x1", 1))
            .expect("書ける");
        v.save_room_secret_bundle(&束("A", "x2", 1))
            .expect("書ける");
        v.save_room_secret_bundle(&束("B", "y1", 1))
            .expect("書ける");
        v.save_room_secret_bundle(&束("A", "x1", 2))
            .expect("書ける");
        let 全部 = v.room_secret_bundles().expect("読める");
        assert_eq!(全部.len(), 3);
        assert_eq!(
            全部.iter().find(|b| b.id == "x1").map(|b| b.version),
            Some(2)
        );
        assert_eq!(全部[0].seals.len(), 2);
        v.forget_room_secrets("A").expect("消せる");
        let 残り = v.room_secret_bundles().expect("読める");
        assert_eq!(残り.len(), 1);
        assert_eq!(残り[0].room, "B");
    }

    #[test]
    fn 封の束の控えには_名前も目的も値も無い() {
        // 書くのは id・版・預けた機械の鍵・鍵・封だけ。形の上で、中身を受ける欄が無いことを確かめる
        let v = 仮の置き場("平文");
        v.save_room_secret_bundle(&束("A", "x1", 1))
            .expect("書ける");
        let 字 = fs::read_to_string(v.room_secret_bundles_path()).expect("読める");
        let 行 = 字.lines().nth(1).expect("1 行ある");
        assert_eq!(行, "A\tx1\t1\tKEYA\tKEYA=c2VhbA\tKEYB=c2VhbDI");
    }

    #[test]
    fn 目録は_版を置き換え_消せて_畳めば消したものを返す() {
        let v = 仮の置き場("目録");
        let 写し = |部屋: &str, id: &str, 版| RoomSecretCopy {
            room: 部屋.into(),
            id: id.into(),
            version: 版,
        };
        v.save_room_secret_copy(&写し("A", "x1", 1))
            .expect("書ける");
        v.save_room_secret_copy(&写し("A", "x1", 3))
            .expect("書ける");
        v.save_room_secret_copy(&写し("B", "y1", 1))
            .expect("書ける");
        assert_eq!(v.room_secret_copies().expect("読める").len(), 2);
        assert!(v.forget_room_secret_copy("B", "y1").expect("消せる"));
        assert!(!v.forget_room_secret_copy("B", "y1").expect("無くても通る"));
        let 消した = v.forget_room_secrets("A").expect("消せる");
        assert_eq!(消した, vec![写し("A", "x1", 3)]);
        assert!(!v.room_secret_index_path().exists(), "空になったら消える");
    }

    #[test]
    fn 記録は_預け物ごとに上限まで残し_改行は書かない() {
        let v = 仮の置き場("記録");
        for n in 0..(ROOM_SECRET_LOG_MAX + 5) {
            v.append_room_secret_log(&RoomSecretLog {
                room: "A".into(),
                id: "x1".into(),
                what: "見た".into(),
                who: format!("人\n{n}"),
                pressed: String::new(),
                at: n as u64,
            })
            .expect("書ける");
        }
        v.append_room_secret_log(&RoomSecretLog {
            room: "A".into(),
            id: "x2".into(),
            what: "取り出した".into(),
            who: "席".into(),
            pressed: "人".into(),
            at: 1,
        })
        .expect("書ける");
        let 全部 = v.room_secret_log().expect("読める");
        assert_eq!(
            全部.iter().filter(|l| l.id == "x1").count(),
            ROOM_SECRET_LOG_MAX
        );
        assert_eq!(
            全部.iter().filter(|l| l.id == "x1").map(|l| l.at).min(),
            Some(5)
        );
        assert!(全部.iter().all(|l| !l.who.contains('\n')));
        v.forget_room_secret_log("A", "x1").expect("消せる");
        assert_eq!(v.room_secret_log().expect("読める").len(), 1);
    }
}
