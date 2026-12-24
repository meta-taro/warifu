//! **ファイルを 2 台で渡す**（M8・12-25）。欠片の形と組み直しは `warifu_meeting::file_piece`。
//!
//! - 送る：人が会話の欄で選んだファイルを欠片に割り、名指しなら宛ての機械（直接の線が無ければ主催）へ、
//!   部屋ぜんたいなら面々へ送る
//! - 受ける：差出人の確かめは文字と同じ（主催ごしの分だけ通す）。主催は、名指しなら宛ての機械にだけ、
//!   部屋ぜんたいなら面々へ運ぶ。**中身は読まない**
//! - 届いたファイルは**記憶の中だけ**に置き（[`届いた分の数`] 本・[`届いた分の大きさ`] まで）、画面へ知らせる。
//!   **置くのは人が［保存］を押したときだけ**（~/Downloads・上書きしない）。閉じれば消える
//! - 部屋ぜんたいへ送る前に、連絡先に無い人（外の人）が居れば画面が「外の人にも届きます」と出す

use std::collections::VecDeque;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter as _, Manager as _, State};
use warifu_core::PublicKey;
use warifu_meeting::file_piece::{self, 届いたファイル, 組み直しの棚, 足した結果};
use warifu_meeting::{MeetingId, Notice};

use crate::{Answer, Bridge, Failure};

/// 画面へ「ファイルが届いた」を渡す出来事。中身は [`届いたファイルの行`]。
pub const EVENT_FILE: &str = "warifu://file";

/// 記憶に置いておく、届いたファイルの数。
const 届いた分の数: usize = 20;
/// 記憶に置いておく、届いたファイルの大きさの合計（バイト）。
const 届いた分の大きさ: usize = 50 * 1024 * 1024;
/// 欠片 1 つを線へ渡すのを待つ長さ。部屋の発言（[`crate::desk::線へ渡す`] の 1.5 秒）より長く待つ ——
/// 欠片を 1 つでも落とすと、受け手は組み直せない。
const 欠片を待てる: std::time::Duration = std::time::Duration::from_secs(10);

/// 欠片を 1 つ線へ渡す。渡せたら真。
async fn 欠片を渡す(tx: &tokio::sync::mpsc::Sender<Notice>, 知らせ: Notice) -> bool {
    matches!(tokio::time::timeout(欠片を待てる, tx.send(知らせ)).await, Ok(Ok(())))
}

/// 番号を足して空きを探す上限（`見積 (2).md` …）。
const 番号の上限: u32 = 999;

static 組み直し: LazyLock<Mutex<組み直しの棚>> = LazyLock::new(|| Mutex::new(組み直しの棚::default()));

/// 届いたファイル（記憶の中）。
struct 控え {
    番号: u64,
    部屋: MeetingId,
    ファイル: 届いたファイル,
}

static 届いた: LazyLock<Mutex<(u64, VecDeque<控え>)>> =
    LazyLock::new(|| Mutex::new((0, VecDeque::new())));

/// 画面に出す、届いたファイルの 1 行。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct 届いたファイルの行 {
    /// この機械での番号（［保存］で指す）。
    pub id: u64,
    /// どの部屋か。
    pub room: String,
    /// 送った機械の鍵（全文）。
    pub from: String,
    /// 送った席の名札（人なら空）。
    pub seat: String,
    /// 名前。
    pub name: String,
    /// 大きさ（バイト）。
    pub size: u64,
    /// 指紋の頭（`ABCD-EF01`）。
    pub fingerprint: String,
    /// 実行できる型か（置く前に警告する）。
    pub executable: bool,
    /// 自分だけに宛てたものか（部屋ぜんたいなら偽）。
    pub to_me: bool,
}

fn 行にする(c: &控え) -> 届いたファイルの行 {
    let f = &c.ファイル;
    届いたファイルの行 {
        id: c.番号,
        room: c.部屋.to_string(),
        from: crate::key_to_string(f.from),
        seat: f.話し手.clone().unwrap_or_default(),
        name: f.名前.clone(),
        size: f.中身.len() as u64,
        fingerprint: file_piece::指紋の頭(&f.印),
        executable: file_piece::実行できる型か(&f.名前),
        to_me: f.宛.is_some(),
    }
}

/// **届いたファイルを記憶に置く。**数と大きさの上限を超えたら古いほうから捨てる。返りは画面に出す行。
fn 置いておく(部屋: MeetingId, ファイル: 届いたファイル) -> 届いたファイルの行 {
    let mut 棚 = 届いた.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    棚.0 += 1;
    let 控え = 控え {
        番号: 棚.0,
        部屋,
        ファイル,
    };
    let 行 = 行にする(&控え);
    棚.1.push_back(控え);
    while 棚.1.len() > 届いた分の数
        || 棚.1.iter().map(|c| c.ファイル.中身.len()).sum::<usize>() > 届いた分の大きさ
    {
        棚.1.pop_front();
    }
    行
}

/// **欠片を受けた。**`通す` は差出人の確かめ（主催ごしの分だけ真）を済ませた結果。
pub(crate) async fn 欠片が届いた(app: &AppHandle, 線の相手: PublicKey, 知らせ: &Notice, 主催だ: bool) {
    let Notice::ファイル { meeting, 欠片 } = 知らせ else {
        return;
    };
    let bridge = app.state::<Bridge>();
    let 自分 = bridge.device.public_key();
    if 主催だ {
        運ぶ(&bridge, *meeting, 線の相手, 知らせ).await;
    }
    // 自分が送ったものが回ってきた・ほかの機械を名指ししたものは組まない
    if 欠片.from == 自分 || 欠片.宛.is_some_and(|宛| 宛 != 自分) {
        return;
    }
    let 結果 = 組み直し
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .足す(欠片.clone());
    match 結果 {
        Ok(足した結果::そろった(ファイル)) => {
            記録!(
                "受信: ファイル（{}・{} バイト・指紋 {}）",
                crate::短く(&crate::key_to_string(ファイル.from)),
                ファイル.中身.len(),
                file_piece::指紋の頭(&ファイル.印)
            );
            let 行 = 置いておく(*meeting, ファイル);
            let _ = app.emit(EVENT_FILE, 行);
        }
        Ok(_) => {}
        Err(_) => 記録!("受信: ファイルの欠片を受けませんでした（形・指紋・数のどれかが合わない）"),
    }
}

/// **主催が運ぶ。**名指しなら宛ての機械にだけ、部屋ぜんたいなら面々へ（言った人と線の相手を除く）。
async fn 運ぶ(bridge: &Bridge, meeting: MeetingId, 線の相手: PublicKey, 知らせ: &Notice) {
    let Notice::ファイル { 欠片, .. } = 知らせ else {
        return;
    };
    let 自分 = bridge.device.public_key();
    let 面々 = crate::そのルームの面々(&bridge.conferences, &bridge.outbound, meeting, 自分).await;
    for (相手, 線) in 面々 {
        if 相手 == 線の相手 || 相手 == 欠片.from {
            continue;
        }
        if 欠片.宛.is_some_and(|宛| 宛 != 相手) {
            continue;
        }
        if let Some(tx) = 線 {
            // **受けた線を止めない。**運ぶのは別の仕事で（欠片は長く待つので）
            let 知らせ = 知らせ.clone();
            tauri::async_runtime::spawn(async move {
                if !欠片を渡す(&tx, 知らせ).await {
                    記録!("運び: ファイルの欠片を渡せませんでした（相手の線が詰まっている）");
                }
            });
        }
    }
}

/// 送った結果（画面の「送った」の行に出す）。
#[derive(Debug, Clone, Serialize)]
pub struct 送ったファイル {
    /// 指紋の頭。
    pub fingerprint: String,
    /// 何人（何台）へ渡したか。
    pub to: usize,
    /// 欠片の数。
    pub pieces: usize,
}

/// **ファイルを送る**（人が会話の欄で選んだもの）。`to` は名指しの機械の鍵（無ければ部屋ぜんたい）。
#[tauri::command]
pub async fn send_file(
    bridge: State<'_, Bridge>,
    name: String,
    bytes: Vec<u8>,
    to: Option<String>,
    room: Option<String>,
) -> Answer<送ったファイル> {
    let meeting = 部屋を決める(&bridge, room.as_deref()).await?;
    let 宛 = 宛を読む(to.as_deref())?;
    送る(&bridge, meeting, 宛, None, &name, &bytes).await
}

fn 断る(message: String, code: &str) -> Failure {
    Failure {
        message,
        code: Some(code.into()),
    }
}

/// 送る部屋。指定が無ければ画面が見ている部屋。
pub(crate) async fn 部屋を決める(bridge: &Bridge, room: Option<&str>) -> Answer<MeetingId> {
    let 居る部屋: Vec<MeetingId> = bridge.conferences.lock().await.keys().copied().collect();
    crate::送る部屋を決める(room, &居る部屋, crate::いま見ているルーム(&bridge.いまのルーム).await)?
        .ok_or_else(|| 断る("ファイルはルームの中でだけ送れます".into(), "file.no_room"))
}

/// 名指しの鍵を読む（空なら部屋ぜんたい）。
pub(crate) fn 宛を読む(to: Option<&str>) -> Answer<Option<PublicKey>> {
    match to.map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => t
            .parse::<PublicKey>()
            .map(Some)
            .map_err(|_| 断る("宛ての鍵が読めません".into(), "file.bad_to")),
        None => Ok(None),
    }
}

/// **欠片に割って送る**（画面とエージェントの口の両方から）。`話し手` は席の名札（人なら `None`）。
pub(crate) async fn 送る(
    bridge: &Bridge,
    meeting: MeetingId,
    宛: Option<PublicKey>,
    話し手: Option<String>,
    name: &str,
    bytes: &[u8],
) -> Answer<送ったファイル> {
    if bytes.is_empty() || bytes.len() as u64 > file_piece::FILE_MAX {
        return Err(断る(
            format!(
                "ファイルは 1 本 {} MB までです（いまのファイルは {} KB）",
                file_piece::FILE_MAX / 1024 / 1024,
                bytes.len().div_ceil(1024)
            ),
            "file.too_large",
        ));
    }
    let 自分 = bridge.device.public_key();
    let mut 束 = [0u8; 16];
    getrandom::fill(&mut 束).map_err(|_| 断る("乱数が取れません".into(), "file.random"))?;
    let 欠片たち = file_piece::分ける(自分, 話し手, 宛, 束, name, bytes).map_err(|_| {
        断る(
            "この名前では送れません（フォルダの区切りや制御の字を含まない名前にしてください）".into(),
            "file.bad_name",
        )
    })?;
    let 線たち = 送る線(bridge, meeting, 宛).await;
    if 線たち.is_empty() {
        return Err(断る(
            "送れる相手がいません（まだ誰も居ないか、宛ての機械につながっていません）".into(),
            "file.nobody",
        ));
    }
    let 指紋 = file_piece::指紋の頭(&欠片たち[0].印);
    let 数 = 欠片たち.len();
    記録!(
        "送信: ファイル（{} バイト・欠片 {数}・指紋 {指紋}）を {} 本の線へ",
        bytes.len(),
        線たち.len()
    );
    let mut 落とした = 0usize;
    for 欠片 in 欠片たち {
        let 知らせ = Notice::ファイル { meeting, 欠片 };
        for tx in &線たち {
            if !欠片を渡す(tx, 知らせ.clone()).await {
                落とした += 1;
            }
        }
    }
    if 落とした > 0 {
        return Err(断る(
            format!("途中で送れなくなりました（欠片 {落とした} 個を渡せませんでした）。相手には届いていません。もう一度送ってください"),
            "file.partial",
        ));
    }
    Ok(送ったファイル {
        fingerprint: 指紋,
        to: 線たち.len(),
        pieces: 数,
    })
}

/// **エージェントの口から、道で指したファイルを読む**（10 MB までのふつうのファイルだけ）。返りは（名前, 中身）。
pub(crate) fn 道から読む(道: &str) -> Result<(String, Vec<u8>), String> {
    let 道 = Path::new(道);
    if !道.is_absolute() {
        return Err("道は絶対の道で渡してください".to_owned());
    }
    let 様子 = std::fs::metadata(道).map_err(|e| format!("ファイルが読めません（{e}）"))?;
    if !様子.is_file() {
        return Err("ふつうのファイルではありません（フォルダは送れません）".to_owned());
    }
    if 様子.len() == 0 || 様子.len() > file_piece::FILE_MAX {
        return Err(format!(
            "ファイルは 1 本 {} MB までです（空のファイルも送れません）",
            file_piece::FILE_MAX / 1024 / 1024
        ));
    }
    let 名前 = 道
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "ファイルの名前が読めません".to_owned())?
        .to_owned();
    let 中身 = std::fs::read(道).map_err(|e| format!("ファイルが読めません（{e}）"))?;
    Ok((名前, 中身))
}

/// エージェントの口へ返す、届いたファイルの行たち。
pub(crate) fn 届いた行たち() -> Vec<warifu_desk::届いたファイルの行> {
    received_files()
        .into_iter()
        .map(|r| warifu_desk::届いたファイルの行 {
            番号: r.id,
            送り手: if r.seat.is_empty() {
                crate::短く(&r.from)
            } else {
                format!("{}（{}）", crate::短く(&r.from), r.seat)
            },
            名前: r.name,
            大きさ: r.size,
            指紋: r.fingerprint,
            実行できる: r.executable,
        })
        .collect()
}

/// 送る線。名指しなら、宛ての機械への直接の線（無ければ主催への線）だけ。部屋ぜんたいなら面々への線。
async fn 送る線(
    bridge: &Bridge,
    meeting: MeetingId,
    宛: Option<PublicKey>,
) -> Vec<tokio::sync::mpsc::Sender<Notice>> {
    let 自分 = bridge.device.public_key();
    let 面々 = crate::そのルームの面々(&bridge.conferences, &bridge.outbound, meeting, 自分).await;
    let Some(宛) = 宛 else {
        return 面々.into_iter().filter_map(|(_, 線)| 線).collect();
    };
    if let Some(線) = 面々.iter().find(|(k, _)| *k == 宛).and_then(|(_, 線)| 線.clone()) {
        return vec![線];
    }
    let 主催 = bridge.主催たち.lock().await.get(&meeting).copied();
    主催
        .and_then(|h| 面々.into_iter().find(|(k, _)| *k == h).and_then(|(_, 線)| 線))
        .into_iter()
        .collect()
}

/// **部屋ぜんたいへ送る前に見る、外の人**（この機械の連絡先で呼び名を付けていない人）の鍵（全文）。
/// 画面が、名乗りか鍵の頭に直して出す。
#[tauri::command]
pub async fn file_outsiders(bridge: State<'_, Bridge>, room: Option<String>) -> Answer<Vec<String>> {
    let Ok(meeting) = 部屋を決める(&bridge, room.as_deref()).await else {
        return Ok(Vec::new());
    };
    let 自分 = bridge.device.public_key();
    let 面々 = crate::そのルームの面々(&bridge.conferences, &bridge.outbound, meeting, 自分).await;
    let 帳 = crate::desk::連絡先の組();
    Ok(外の人(面々.iter().map(|(k, _)| crate::key_to_string(*k)), &帳))
}

/// 連絡先に無い鍵だけを残す（純粋な部分・試験する）。
fn 外の人(鍵たち: impl Iterator<Item = String>, 帳: &[(String, String)]) -> Vec<String> {
    鍵たち.filter(|k| !帳.iter().any(|(鍵, _)| 鍵 == k)).collect()
}

/// 画面を読み直したときに、届いているファイルを並べ直す。
#[tauri::command]
pub fn received_files() -> Vec<届いたファイルの行> {
    let 棚 = 届いた.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    棚.1.iter().map(行にする).collect()
}

/// **人が［保存］を押した。**~/Downloads へ、上書きせずに書く。返りは書いた道。
#[tauri::command]
pub fn save_received_file(id: u64) -> Answer<String> {
    let (名前, 中身) = {
        let 棚 = 届いた.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let c = 棚.1.iter().find(|c| c.番号 == id).ok_or_else(|| Failure {
            message: "そのファイルはもうありません（割符を閉じると消えます）".into(),
            code: Some("file.gone".into()),
        })?;
        (c.ファイル.名前.clone(), c.ファイル.中身.clone())
    };
    let 家 = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| Failure {
            message: "家のフォルダが分かりません".into(),
            code: None,
        })?;
    let 道 = 上書きせずに書く(&家.join("Downloads"), &名前, &中身).map_err(|message| Failure {
        message,
        code: Some("file.write".into()),
    })?;
    記録!("保存: 届いたファイル（{} バイト）を Downloads に置きました", 中身.len());
    Ok(道.display().to_string())
}

/// **フォルダの直下へ、上書きせずに書く。**点で始まる名前は頭に `_` を足す（隠しファイルにしない）。
fn 上書きせずに書く(フォルダ: &Path, 名前: &str, 中身: &[u8]) -> Result<PathBuf, String> {
    file_piece::名前を検める(名前).map_err(|_| "この名前では置けません".to_owned())?;
    let 名前 = if 名前.starts_with('.') {
        format!("_{名前}")
    } else {
        名前.to_owned()
    };
    std::fs::create_dir_all(フォルダ).map_err(|e| format!("置き場所を作れません（{e}）"))?;
    for 番号 in 1..=番号の上限 {
        let 名 = if 番号 == 1 {
            名前.clone()
        } else {
            match 名前.rsplit_once('.') {
                Some((幹, 後ろ)) if !幹.is_empty() => format!("{幹} ({番号}).{後ろ}"),
                _ => format!("{名前} ({番号})"),
            }
        };
        let 道 = フォルダ.join(&名);
        if 道.parent() != Some(フォルダ) {
            return Err("この名前では置けません".to_owned());
        }
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&道) {
            Ok(mut f) => {
                f.write_all(中身).map_err(|e| format!("書けません（{e}）"))?;
                return Ok(道);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("書けません（{e}）")),
        }
    }
    Err(format!("「{名前}」は番号を {番号の上限} まで足しても空きがありません"))
}

#[cfg(test)]
mod 試験 {
    use super::*;

    #[test]
    fn 置くときは上書きせず_番号を足し_点で始まる名前は隠さない() {
        let 場所 = std::env::temp_dir().join(format!("warifu-file-pass-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&場所);
        let 一 = 上書きせずに書く(&場所, "見積.md", b"1").expect("書ける");
        let 二 = 上書きせずに書く(&場所, "見積.md", b"2").expect("書ける");
        assert_eq!(一.file_name().unwrap(), "見積.md");
        assert_eq!(二.file_name().unwrap(), "見積 (2).md");
        assert_eq!(std::fs::read(&一).unwrap(), b"1");
        let 隠し = 上書きせずに書く(&場所, ".env", b"x").expect("書ける");
        assert_eq!(隠し.file_name().unwrap(), "_.env");
        assert!(上書きせずに書く(&場所, "../外.txt", b"x").is_err());
        let _ = std::fs::remove_dir_all(&場所);
    }

    #[test]
    fn 外の人は_連絡先に無い鍵だけ() {
        let 帳 = vec![("AAAAAAAAAAAAAAAA".to_owned(), "経理の人".to_owned())];
        let 外 = 外の人(
            ["AAAAAAAAAAAAAAAA".to_owned(), "BBBBBBBBBBBBBBBBBBBB".to_owned()].into_iter(),
            &帳,
        );
        assert_eq!(外, vec!["BBBBBBBBBBBBBBBBBBBB".to_owned()]);
    }
}
