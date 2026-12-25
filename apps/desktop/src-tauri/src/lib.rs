//! warifu Desktop の橋（M5-c2）。
//!
//! **ここに規則を書かない**（baseline §9）。進行は `warifu-app`、封筒は `warifu-meeting`、
//! 経路は `warifu-net` が持っている。この crate がやるのは
//! 「画面から呼べる形に直す」ことと「届いたものを画面へ流す」ことだけである。
//!
//! # 身元
//!
//! **鍵をこの端末に置く**（`warifu-vault` / **D42**）。閉じても同じ人でいられる。
//! **CLI（`warifu id`）と同じ身元**を使うので、画面と端末で別人にならない。
//!
//! 全端末を失ったときの復旧モデル（**D2**）は依然として未決である。
//! だが**平常時の置き場所と、全部失ったときの戻し方は別の話**で、
//! D2 がどれを選んでもこの端末が持っていること自体は変わらない（D42 に根拠）。

mod menu;

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::{Mutex, mpsc};

use warifu_app::{Conference, format_invite, introductions_for, parse_invite};
use warifu_core::{Acceptance, Device, PublicKey, Revocations, Tally};
use warifu_door::{Answer as DoorAnswer, Door, Knock, Subject};
use warifu_intent::Channel;
use warifu_meeting::{MeetingId, Notice, Signal, Step};
use warifu_net::{Address, Node};

/// 画面へ流す出来事。**名前は画面側の `events.ts` と揃える。**
const EVENT_JOINED: &str = "warifu://joined";
const EVENT_LEFT: &str = "warifu://left";
const EVENT_SIGNAL: &str = "warifu://signal";
const EVENT_CLOSED: &str = "warifu://closed";
/// **見るルームが変わった**（0.1.33）。画面は読み直す。見張りが戻ったあと、前のルームへ戻したとき
pub(crate) const EVENT_LOOK: &str = "warifu://look";
/// 誰かの住所を教わった（**D41**）。画面はこれを見て、自分から呼びに行く。
const EVENT_INTRODUCED: &str = "warifu://introduced";
/// 文字が届いた。`[誰から, 中身]` で渡す。
const EVENT_TEXT: &str = "warifu://text";
/// 画像が届いた（`[名, 型, 中身]`）。
const EVENT_IMAGE: &str = "warifu://image";
/// **この PC のこの機械から出た発言。**`[公開鍵, 中身, 時刻]` で渡す。
///
/// 相手から届いた文字（[`EVENT_TEXT`]）と分けるのは、
/// **同じエージェントの AI の発言だと人に分かる必要がある**ため。
/// 混ぜると、誰が言ったのか画面から読めなくなる。
const EVENT_DESK: &str = "warifu://desk";
/// **この機械に何人つながっているか**が変わった。人数だけを渡す。
///
/// 会議に人が居なくても、**同じエージェントの AI が居るなら人は話しかけられる。**
/// これが無いと、AI が居るのに「入ってきたら送れます」と出たままになる。
const EVENT_DESK_SEATS: &str = "warifu://desk-seats";
/// **この機械の席が会話へ流した画像**（0.1.56・`chat_image_send`）。`(名札, 型, 中身, 部屋, 時刻)`
const EVENT_DESK_IMAGE: &str = "warifu://desk-image";

/// **札の頼みが来た**（**D119**）。
///
/// **部屋の会話とは別の口である**（**#26** —— 許可を聞く言葉を部屋へ流さない）。
const EVENT_PASS: &str = "warifu://pass";
/// **メニューからテーマを選んだ。**`auto` / `light` / `dark` のどれかを渡す。
///
/// **覚えるのも当てるのも画面側**（`localStorage` は Rust から読めない）。
/// ここは「押された」ことだけを伝える。
const EVENT_THEME: &str = "warifu://theme";
/// **更新を確かめてほしい**（メニューから・**D81**）。確かめるのは画面の側。
const EVENT_CHECK_UPDATE: &str = "warifu://check-update";
/// **プロフィールが変わった。**画面は読み直す。
///
/// この機械につながったエージェントが自分で書くことがあるので、
/// **画面が書いたときだけ**読み直す形にはできない。
const EVENT_PROFILES: &str = "warifu://profiles";
/// **相手が名乗った**（**D75**）。`[公開鍵, 名前, 紹介]` で渡す。
///
/// **本人が名乗ったものであって、本人確認ではない。**
/// こちらが付けた呼び名があれば、**そちらが勝つ**（**D46**）。
const EVENT_CLAIMED: &str = "warifu://claimed";

/// 経路の要所を書き出す。
///
/// **繋がらなかったときに「どこまで進んだか」が分かる**ようにするためだけのもの。
/// ターミナルから起動したときだけ人の目に入る（`open` では消える）。
///
/// **秘密情報を書かない**（baseline §14）。割符の中身・SDP の中身・
/// 公開鍵の全桁は出さない。**長さと種類だけ**を出す。
macro_rules! 記録 {
    ($($arg:tt)*) => {{
        // **crate:: で書く。**別のモジュールから呼ばれても同じ所を指す
        let 行 = format!("[warifu +{:.3}s] {}", $crate::起動からの秒(), format!($($arg)*));
        $crate::標準エラーへ(&mut ::std::io::stderr(), &行);
        $crate::書き置く(&行);
    }};
}

// 記録! を使うので、**この宣言はマクロの後ろに置く**（マクロは書いた順にしか見えない）
mod absence;
mod away;
mod agent_cursor;
mod ack;
mod kick;
mod bundle;
mod call;
mod chat_keep;
mod cli;
mod come_back;
mod contacts;
mod delegate;
mod desk;
mod far_read;
mod key_give;
mod link;
mod mail_send;
mod mail_rule;
mod mail_view;
mod mail_watch;
mod media_path;
mod mention_room;
mod notify;
mod open_link;
mod postbox;
mod file_pass;
mod peer_face;
mod ink;
/// 届いた画像を手元に残す（0.1.63）。
mod image_keep;
mod presence;
mod profile;
mod react;
mod mouth_keep;
mod recent_keep;
mod redial;
mod reply;
mod claimed;
mod seen_seats;
mod sent_at;
// **リンクの札**（0.1.75）。発言の URL の先の題と絵を、送った機械だけが読んで配る
mod link_card;
mod screen_control;
mod screen_share;
mod urgent;
mod room_group;
mod login_book;
mod login_give;
mod login_use;
mod room_secret;
mod room_secret_ask;
mod room_secret_net;
mod room_look;
mod room_name;
mod room_purpose;
mod room_rule;
mod room_seats;
mod speaker_place;
#[cfg(test)]
mod room_sim;
mod roster_sync;
mod catch_up;
mod save_image;
mod schedule;
mod self_check;
mod resident;
mod snapshot;
mod voice;
mod window_place;

/// **標準エラーへ 1 行書く。書けなくても止めない**（0.1.46）。
///
/// `eprintln!` は書けないと panic する。ターミナルから立ち上げて、そのターミナルが先に閉じていると
/// 標準エラーの先が無く、起動の直後に panic した。panic の係も記録を書くので、二重の panic で落ちた。
/// 記録のために画面を落とさない。
pub(crate) fn 標準エラーへ(先: &mut impl std::io::Write, 行: &str) {
    // 書けないのは先が閉じているときだけ。記録は warifu.log にも書くので、ここは捨ててよい
    let _ = writeln!(先, "{行}");
}

/// **決まった場所へ書き置く。**
///
/// `eprintln!` だけだと、**人がアイコンから起動したときログがどこにも残らない。**
/// こちらが `> warifu.log` を付けて起動していたから読めていただけである
/// （2026-09-07 に気づいた）。
///
/// **人が普通に使って不具合を踏んだとき、エージェントが見に行ける記録が要る。**
/// GUI はエージェントが操作できない（端末から動かせない）ので、
/// **人が触り、AI が記録を読む**という分担になる。**記録が無ければ、その分担が成立しない。**
///
/// 置き場所は身元と同じ所（`WARIFU_HOME` で移せる）。**中身は要所だけ**で、
/// **会議の文字も鍵も住所も書かない**（`話の記録` と同じ構え）。
fn 書き置く(行: &str) {
    use std::io::Write as _;
    static 置き場: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> =
        std::sync::OnceLock::new();
    let 口 = 置き場.get_or_init(|| {
        let vault = warifu_vault::Vault::default_location().ok()?;
        let path = vault.dir().join("warifu.log");
        // **前の分を消さない。**追記で足す。前回落ちた理由が消えると、追えなくなる
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(std::sync::Mutex::new)
    });
    // **書けなくても止めない。**ログのために会議を落とさない
    if let Some(f) = 口
        && let Ok(mut f) = f.lock()
    {
        let _ = writeln!(f, "{行}");
    }
}

/// 網の知らせを出す先（画面のアプリ）。網は画面より先に建つことがあるので、建ったときに置く。
static 網の知らせ先: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();

/// **中継に届いているかを見張る**（0.1.74）。届いていなければ 1 度だけ言い、届いたらまた 1 度だけ言う。
async fn 中継に届いているかを見張る(app: AppHandle, つながっている: Arc<std::sync::atomic::AtomicBool>) {
    let mut 言った = false;
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        let いま = つながっている.load(std::sync::atomic::Ordering::SeqCst);
        let 届いていない =
            warifu_net::中継に届いていないか(true, いま, 起動からの秒() as u64);
        if 届いていない && !言った {
            言った = true;
            let 文 = format!(
                "中継に届いていません（起動から {} 秒、一度もつながっていません）。別の網に居る相手とは、この機械はつながれません。中継のサーバが動いているかを、中継を立てた人に確かめてください",
                起動からの秒() as u64
            );
            記録!("中継: {文}");
            crate::desk::配る(&app.state::<Bridge>(), crate::desk::聞いた("割符", &文));
            notify::中継に届いていないと知らせる(&app);
        } else if いま && 言った {
            言った = false;
            let 文 = "中継に届きました。別の網に居る相手とも、またつながれます";
            記録!("中継: {文}");
            crate::desk::配る(&app.state::<Bridge>(), crate::desk::聞いた("割符", 文));
        }
    }
}

/// 起動してから何秒経ったか。
///
/// **時刻ではなく経過秒にする。**知りたいのは「何時か」ではなく
/// **「押してから何秒で映ったか」**であり、経過秒ならその場で引き算せずに読める。
/// 時差も夏時間も関係しない。
fn 起動からの秒() -> f64 {
    static 起動: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    起動
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
}

/// 1 分ごとの「生きています」の 1 行。**分で数える**（秒だと読む人が割り算する）。
///
/// **プロセスの番号を添える**（0.1.76）。同じ記録に 2 つの書き手が「ルーム 4」「ルーム 2」と
/// 交互に書き、どちらがどのプロセスかを記録から見分けられなかった（12-21）。
fn 生きている行(経った秒: f64, 部屋: usize, プロセス: u32) -> String {
    // 経った秒は負にならない。小数は切り捨てて分にする
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let 分 = (経った秒 / 60.0) as u64;
    format!("生きています（起動から {分} 分・ルーム {部屋}・プロセス {プロセス}）")
}

/// 鍵や住所を、追える範囲で短く。**全桁は出さない。**
/// **文字の通り道（直接か中継か）を記録に書き、変わったらまた書く。**
///
/// 2026-09-25、網を越えて初めてつながったとき、これがどこにも出ていなかった。
/// 画面の「経路」は映像（WebRTC）の経路なので、画面なしの相手だと必ず unknown になる。
fn 通り道を書き置く(session: &warifu_net::Session) {
    let 誰 = 短く(&key_to_string(session.peer()));
    // **最初の 1 行（いま）も見張りが言う**（取りこぼさないため）
    session.通り道を見張る(move |出来事| 記録!("{出来事}（文字・{誰}）"));
}

/// **OS の知らせに出す差出人**（12-03）。席の札・連絡先の呼び名・名乗りの順で、鍵は出さない。
fn 知らせの差出人(from: &PublicKey, 話し手: Option<&str>) -> String {
    let 鍵 = key_to_string(*from);
    notify::差出人の名(&desk::連絡先の組(), claimed::引く(&鍵).as_deref(), &鍵, 話し手)
}

pub(crate) fn 短く(s: &str) -> String {
    s.chars().take(12).collect::<String>() + "…"
}

/// 画面へ返す失敗。**下の層の理由を捨てない。**
///
/// `code` は**画面が訳すための鍵**（`messages.ts` の鍵と同じ文字列）。
/// 文言そのものをここで作ると、**Rust 側にもう 1 つ辞書ができて必ずずれる**。
/// 訳しようがないもの（下の層の生の理由）は `code` を持たず、`message` だけで出す。
#[derive(Debug, serde::Serialize)]
pub struct Failure {
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
}

impl<E: std::fmt::Display> From<E> for Failure {
    fn from(e: E) -> Self {
        Self {
            message: e.to_string(),
            code: None,
        }
    }
}

type Answer<T> = Result<T, Failure>;

/// 下ごしらえ 1 通。画面とのやり取りはこの形だけ。
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SignalPayload {
    /// `offer` / `answer` / `candidate` / `end`。
    pub step: String,
    /// SDP / ICE そのもの。**この層は読まない。**
    pub blob: String,
    /// 誰から（受け取ったときだけ入る）。base32 の公開鍵。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// 誰へ（送るときだけ入る）。**3 人以上では省けない**（M6）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

fn step_from_str(s: &str) -> Result<Step, Failure> {
    match s {
        "offer" => Ok(Step::Offer),
        "answer" => Ok(Step::Answer),
        "candidate" => Ok(Step::Candidate),
        "end" => Ok(Step::End),
        other => Err(Failure {
            message: format!("知らない段: {other}"),
            code: None,
        }),
    }
}

fn step_to_str(step: Step) -> &'static str {
    match step {
        Step::Offer => "offer",
        Step::Answer => "answer",
        Step::Candidate => "candidate",
        Step::End => "end",
    }
}

fn key_to_string(key: PublicKey) -> String {
    warifu_core::base32::encode(&key.to_bytes())
}

/// 起動中ずっと持つもの。
///
/// 会議と送り口は `Arc` で持つ。**動かしている最中も画面から触れる必要がある**ため
/// （送り出すのは画面、名簿を動かすのは受信のタスク）。片方へ持ち去ると、
/// もう片方から「まだ会議がありません」に見える。
pub struct Bridge {
    device: Device,
    node: Mutex<Option<Arc<Node>>>,
    /// 発行した割符の手元の半分。**招待 1 本につき 1 つ持つ**（**D47**）。
    ///
    /// 1 本しか持たない形にしていたため、**2 本目を出すと 1 本目が死に、
    /// 三者会議が成り立たなかった。**割符は「1 つの鍵 = 1 人」（D12）なので、
    /// **人数ぶん出すのが正しい形**である。会場鍵（何度でも使える鍵・`issues/009`）とは別の話。
    tally: Arc<Mutex<Vec<Tally>>>,
    /// **部屋ごとの合言葉**（**D118**・2026-09-17）。
    ///
    /// **主催は建てたときに作り、ゲストは戸口を通った直後に受け取る。**
    /// これを使って**証しを見せ、ゲスト同士が互いを通す**（**#28** の本線 D）。
    ///
    /// **割符は 2 人の間のもの。**主催とゲスト A、主催とゲスト B ——
    /// **A と B の間には何も無い**ので、合言葉が無いとゲスト同士は繋がらない
    /// （2026-09-17 に 3 台で実測）。
    ///
    /// **記録に書かない。**`合言葉` の `Debug` は中身を出さない（型で守ってある）。
    部屋の合言葉: Arc<Mutex<HashMap<MeetingId, warifu_core::合言葉>>>,
    /// **部屋ごとの主催**（**#37**・2026-09-16）。
    ///
    /// **ゲストの名簿は先頭が自分**なので、`members().first()` では主催が分からない
    /// （**D111 の迎えが一度も起きなかった**原因）。
    /// **主催は「入るときに呼んだ相手」**なので、そのとき覚える。
    主催たち: Arc<Mutex<HashMap<MeetingId, PublicKey>>>,
    /// 戸口。**割符が合わない相手は、ここで断る**（D31）。
    door: Arc<Mutex<Door>>,
    /// 相手ごとの住所（**D41**）。
    ///
    /// **主催者は、繋がれた相手の住所を知らない**（相手から来たので）。
    /// だから**入る側が自分で名乗る。**それをここに覚えて、次の人へ紹介する。
    addresses: Arc<Mutex<HashMap<[u8; 32], String>>>,
    /// いま居るルーム。**複数持てる**（`issues/015`）。
    ///
    /// 「相手を選ぶ ＝ その人とのルームを開く」が成り立つには、
    /// **air と 2 人で話しながら、3 人のルームにも居る**ことができなければならない。
    /// 1 つしか持てないと、ルームを移るたびに前のルームが切れる。
    ///
    /// **鍵はルームの id。**`Notice` は前からルームの id を持っているので、
    /// 届いた知らせをどのルームのものか振り分けられる。
    conferences: Arc<Mutex<HashMap<MeetingId, Conference>>>,
    /// **画面がいま見ているルーム。**打ったものはここへ流れる。
    ///
    /// ルームそのものとは別に持つ —— **見ていないルームも生きている。**
    いまのルーム: Arc<Mutex<Option<MeetingId>>>,
    /// 相手ごとの送り出し口（**M6**）。
    ///
    /// 1 本しか持たない形にすると、3 人目が来た時点で**前の相手へ届かなくなる。**
    /// 鍵をそのまま鍵にする（`PublicKey` は `Hash` を持たないのでバイト列で持つ）。
    outbound: Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    /// この機械につながっている相手へ配る口（`desk.rs`）。
    ///
    /// **人が打った行も、相手から届いた行も、ここを通す。**
    /// 通さないと、同じエージェントの AI は人の発言が見えないまま返事をすることになる。
    /// 添えている数は**出所の番号**（`desk::この機械の外` ならこの機械の外から出たもの）。
    /// **言った本人には返さない**ために持つ。
    desk: tokio::sync::broadcast::Sender<(u64, warifu_desk::FromDesk)>,
    /// **相手ごとの経路の札**（`direct` / `relayed` / `unknown`）。
    ///
    /// 経路を知っているのは画面（WebRTC の統計）だけなので、
    /// **画面が変わったときに置いていく**（`note_path`）。
    /// ここに置くのは、**エージェントからも様子を尋ねられるようにするため**（2026-09-11）。
    ///
    /// **分からないものは入れない。**入っていなければ「不明」である。
    経路: Arc<Mutex<HashMap<[u8; 32], String>>>,
    /// **いま画面に映っているもの**（**#32**・2026-09-18）。
    ///
    /// これが無いと、測るたびに人のマウスを奪って画面を撮ることになる。
    ///
    /// **知っているのは画面だけ**なので、画面が置きに来る（`経路` と同じ形）。
    /// **置きに来ていなければ `None`** ——「出ていない」ではない（原則 7）。
    画面に映っているもの: Arc<Mutex<Option<画面の映り>>>,
    /// **画面が見せているものの写し**（計画 1-D・spec 04 §2・0.1.41）。`note_view` で画面が置く
    画面の写し: Arc<Mutex<Option<self_check::画面の写し>>>,
    /// いまの食い違い（S04-8）。空なら合っている
    いまの食い違い: Arc<Mutex<Vec<String>>>,
    /// 食い違いごとに、最後に机へ言った時刻（S04-7・同じ食い違いは 10 分に 1 回）
    食い違いを言った: Arc<Mutex<HashMap<String, u64>>>,
    /// 出ている食い違いを最初に見た時刻（続いたものだけ言う・`self_check::続いたものを選ぶ`）。
    食い違いを初めて見た: Arc<Mutex<HashMap<String, u64>>>,
    /// **影 —— 本物の部屋の状態機械**（計画 A2 の段 1・0.1.41）。
    ///
    /// 受信の輪と各所の操作を、`conferences`・`主催たち`・`いまのルーム` と**同じ入り口で**流し込む。
    /// まだ決めるのは今までどおりの錠で、影は**見比べられるだけ**（`自己点検` が記録へ出す）。
    /// ずれが出なくなったら、影を本物にして錠を畳む（A2 の段 2）。
    影: Arc<Mutex<warifu_app::room::部屋たち>>,
}

/// いま居るルームたち。**複数持てる**（`issues/015`）。
pub(crate) type ルームたち = Arc<Mutex<HashMap<MeetingId, Conference>>>;
/// 画面がいま見ているルーム。
pub(crate) type 見ているルーム = Arc<Mutex<Option<MeetingId>>>;

/// ルームを足して、**見ているルームにする。**
/// **どの部屋を見るか**（**#39**・2026-09-16）。
///
/// # なぜ要るか
///
/// 起動のときに自分の部屋を建て直すが、**そこで「見ている部屋」を奪っていた。**
///
/// ```text
/// 人が［入る］を押す  → 見ている = 入った部屋
/// 起動の続きが走る    → 建て直し → **見ている = 自分の部屋**
/// ```
///
/// ［入る］を押しても、画面がそのルームへ移らなかった。
/// **押した直後は移り、すぐ戻っていた。**
///
/// **すでに見ている部屋があるなら、そのまま。**無いときだけ、建てた部屋を見る。
#[must_use]
pub(crate) const fn 見る部屋を決める(
    いま: Option<MeetingId>,
    建てた: MeetingId,
) -> MeetingId {
    match いま {
        Some(見ている) => 見ている,
        None => 建てた,
    }
}

/// **部屋を足して、そこを見る。**（人が作った・入ったときはこちら）
pub(crate) async fn ルームを足す(
    ルーム: &ルームたち,
    いま: &見ているルーム,
    c: Conference,
) -> MeetingId {
    let id = c.id();
    ルーム.lock().await.insert(id, c);
    *いま.lock().await = Some(id);
    id
}

/// **部屋を足すが、見ている部屋は奪わない**（**#39**）。
///
/// 起動の建て直しはこちら。**人が押して移った先を、あとから来た建て直しが奪わない。**
pub(crate) async fn ルームを足す_見るのは奪わない(
    ルーム: &ルームたち,
    いま: &見ているルーム,
    c: Conference,
) -> MeetingId {
    let id = c.id();
    ルーム.lock().await.insert(id, c);
    let mut 見ている = いま.lock().await;
    *見ている = Some(見る部屋を決める(*見ている, id));
    id
}

/// **建てた部屋を棚に置く。同じ id が既に在れば、そちらを残す**（足したら `true`）。
///
/// 画面を読み直すと `host_meeting` がもう一度走る（Cmd+R）。新しく建てた部屋で上書きすると、
/// 繋がっている相手が名簿から消え、画面の人数が自分だけに戻っていた（11-05）。
pub(crate) fn 建てた部屋を残す(
    棚: &mut HashMap<MeetingId, Conference>,
    c: Conference,
) -> bool {
    match 棚.entry(c.id()) {
        std::collections::hash_map::Entry::Occupied(_) => false,
        std::collections::hash_map::Entry::Vacant(v) => {
            v.insert(c);
            true
        }
    }
}

/// **人が打った文字を、どのルームへ送るか**（0.1.44）。
///
/// 画面が出しているルームを `指定` で渡す。**渡されたら、本体が見ている部屋ではなくそちらへ送る。**
/// 11-06、エージェントが口から人を呼ぶと本体だけが呼んだ先の部屋へ移り、画面は元の部屋を
/// 出したまま —— 人が全員あてに打った文字が、呼んだ相手 1 人にだけ届いていた。
///
/// 指定された部屋に居なければ、**別の部屋へ流さずに断る。**
pub(crate) fn 送る部屋を決める(
    指定: Option<&str>,
    居る部屋: &[MeetingId],
    いま: Option<MeetingId>,
) -> Result<Option<MeetingId>, Failure> {
    let Some(指定) = 指定 else {
        return Ok(いま);
    };
    let 居ない = || Failure {
        message: "そのルームにはもう居ません（画面を読み直してください）".into(),
        code: Some("chat.room_gone".into()),
    };
    let 部屋: MeetingId = 指定.parse().map_err(|_| 居ない())?;
    if 居る部屋.contains(&部屋) {
        Ok(Some(部屋))
    } else {
        Err(居ない())
    }
}

/// いま見ているルームの id。**無ければ `None`。**
pub(crate) async fn いま見ているルーム(
    いま: &見ているルーム
) -> Option<MeetingId> {
    *いま.lock().await
}

/// **そのルームに居る相手だけ**へ送る口を集める。
///
/// ルームを複数持つので、**全員へ配ると別のルームの人にも届く。**
pub(crate) async fn そのルームの相手(
    ルーム: &ルームたち,
    outbound: &Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    meeting: MeetingId,
    me: PublicKey,
) -> Vec<mpsc::Sender<Notice>> {
    let 面々: Vec<[u8; 32]> = {
        let 棚 = ルーム.lock().await;
        let Some(c) = 棚.get(&meeting) else {
            return Vec::new();
        };
        c.members()
            .iter()
            .filter(|k| **k != me)
            .map(|k| k.to_bytes())
            .collect()
    };
    let out = outbound.lock().await;
    面々.iter().filter_map(|k| out.get(k).cloned()).collect()
}

/// **そのルームの名簿の相手と、その線**（0.1.42）。線が無い相手も `None` で並べる。
///
/// [`そのルームの相手`] は線のある相手しか返さないので、**渡せていない相手が数えられなかった。**
pub(crate) async fn そのルームの面々(
    ルーム: &ルームたち,
    outbound: &Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    meeting: MeetingId,
    me: PublicKey,
) -> Vec<(PublicKey, Option<mpsc::Sender<Notice>>)> {
    let 面々: Vec<PublicKey> = {
        let 棚 = ルーム.lock().await;
        let Some(c) = 棚.get(&meeting) else {
            return Vec::new();
        };
        c.members().iter().filter(|k| **k != me).copied().collect()
    };
    let out = outbound.lock().await;
    面々
        .into_iter()
        .map(|k| {
            let 線 = out.get(&k.to_bytes()).cloned();
            (k, 線)
        })
        .collect()
}

/// **その相手が居るルーム**を探す。居なければ `None`。
///
/// ルームを複数持つので（`issues/015`）、「その人へ言う」には
/// **どのルームの話か**を決めないと `Notice` が組めない。
pub(crate) async fn 相手が居るルーム(
    ルーム: &ルームたち,
    相手: PublicKey,
) -> Option<MeetingId> {
    let 棚 = ルーム.lock().await;
    棚.iter()
        .find(|(_, c)| c.members().contains(&相手))
        .map(|(id, _)| *id)
}

/// この端末の人の名乗り（名前・紹介）。**書いていなければ空。**
///
/// # Errors
/// 置き場所を開けないとき。
pub(crate) fn 自分の名乗り() -> Result<(String, String), warifu_vault::Error> {
    let 面々 = warifu_vault::Vault::default_location()?.profiles()?;
    Ok(profile::この機械の名乗り(&面々, profile::機械の名().as_deref()))
}

/// この端末の身元。**CLI と同じものを使う。**
///
/// 画面と端末で別の身元になると、`warifu id` で見せた鍵と、
/// 画面が名乗る鍵が食い違う。**同じ人が 2 人居るように見える。**
/// 置き場所。**開けなくても止めない** —— 口の控えは、無くても動ける。
fn 置き場() -> Option<warifu_vault::Vault> {
    warifu_vault::Vault::default_location().ok()
}

fn 身元() -> Result<Device, warifu_vault::Error> {
    let vault = warifu_vault::Vault::default_location()?;
    Ok(vault.open_seed()?.profile("Personal").device("この端末"))
}

impl Bridge {
    fn new() -> Self {
        // **この端末に置いたシードから導く**（D42）。閉じても同じ人でいられる。
        //
        // ここで落とすのは、**別人として動き出すよりましだから**である。
        // 身元が毎回変われば相手は「同じ人」だと分からず、覚えた相手が全部無駄になる。
        // 落ちる理由（権限が緩い・中身が壊れている）は `warifu-vault` が文言で言う。
        let device = 身元().unwrap_or_else(|e| panic!("身元を開けません: {e}"));
        let mut 影 = warifu_app::room::部屋たち::new(device.public_key());
        // **持っている印を戻す**（0.1.42）。上がり直しても、主催へ「ここまで持っている」と言える
        for (部屋, 印) in 持っている印を読む() {
            影.印を思い出す(部屋, 印);
        }
        // **残した会話から、部屋ごとの控えを組み直す**（0.1.60）。主催が立ち上げ直しても、
        // 留守だった客が戻ったときに、その印のあとの発言を渡せるように
        残した会話を控えへ戻す(&mut 影, &device);
        Self {
            device,
            影: Arc::new(Mutex::new(影)),
            node: Mutex::new(None),
            // **出した割符を控えから戻す**（**#38**）——
            // これが無いと、**上げ直した瞬間に配った鍵が全部死ぬ**
            tally: Arc::new(Mutex::new(控えた割符())),
            // **控えた合言葉を戻す**（**D118**）——
            // 戻さないと、**主催が落ちて建て直した瞬間に、渡した合言葉が全部死ぬ**
            // （**#38** で踏んだのと同じ形）
            部屋の合言葉: Arc::new(Mutex::new(控えた合言葉())),
            主催たち: Arc::new(Mutex::new(HashMap::new())),
            // **置いてある知り合いを連れて開く。**
            // 2026-09-07 まで毎起動で空になっており、「一度開けた相手は
            // 次から割符なしで開ける」（D31）が再起動をまたいで効かなかった
            door: Arc::new(Mutex::new(contacts::戸口を開く())),
            addresses: Arc::new(Mutex::new(HashMap::new())),
            conferences: Arc::new(Mutex::new(HashMap::new())),
            いまのルーム: Arc::new(Mutex::new(None)),
            outbound: Arc::new(Mutex::new(HashMap::new())),
            desk: tokio::sync::broadcast::Sender::new(desk::配る溜め),
            経路: Arc::new(Mutex::new(HashMap::new())),
            画面に映っているもの: Arc::new(Mutex::new(None)),
            画面の写し: Arc::new(Mutex::new(None)),
            いまの食い違い: Arc::new(Mutex::new(Vec::new())),
            食い違いを言った: Arc::new(Mutex::new(HashMap::new())),
            食い違いを初めて見た: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    async fn node(&self) -> Answer<Arc<Node>> {
        let mut slot = self.node.lock().await;
        if let Some(node) = slot.as_ref() {
            return Ok(Arc::clone(node));
        }
        // **既定は中継を使わない**（**D13**）。
        // 付けたときだけ通す —— 中継を通すと「誰がいつ誰に繋いだか」が
        // 中継の運用者に見える（**D10**）。**画面でも同じ形にする**（D78 は CLI だけだった）
        // **環境変数が勝つ。**次に控え（画面の設定）を見る（**#5**・2026-09-18）。
        //
        // **画面から入れる道が、環境変数しか無かった** ——
        // `WARIFU_RELAY=1` を付けて `.app` を立ち上げるのは、人の手順ではない。
        // **だから「網を越えた実測がまだ 0 件」のままだった。**
        //
        // **既定は使わない**（**D13**）。中継を使うと、
        // **繋いだことが中継の運用者に見える**ので、**入れるのは人が決めること**である。
        // **自前の中継を控えていれば、経路の層へ渡し、使う**（0.1.31）。
        // 直接つながれないときだけ通る予備の道なので、控えてあれば入れる。
        // **URL とトークンは記録に出さない**（出すのは「控えてある・トークンあり」だけ）
        let 自前の中継 = warifu_vault::Vault::default_location()
            .ok()
            .and_then(|v| v.relay_server().ok().flatten());
        if let Some((_, トークン)) = &自前の中継 {
            記録!(
                "中継: 自前の中継を控えています（トークン{}）",
                if トークン.is_some() {
                    "あり"
                } else {
                    "なし"
                }
            );
        }
        let 自前の中継がある = 自前の中継.is_some();
        warifu_net::自前の中継を置く(自前の中継);
        let 使う = match std::env::var("WARIFU_RELAY").ok() {
            Some(言葉) => 中継を使うか(Some(&言葉)),
            None => {
                自前の中継がある
                    || warifu_vault::Vault::default_location()
                        .ok()
                        .and_then(|v| v.relay().ok().flatten())
                        .unwrap_or(false)
            }
        };
        // **どこで決まったかまで言う**（2026-09-21）。
        //
        // **v0.1.12 で画面に設定を付けたのに、この行は環境変数だけを案内していた** ——
        // **読んだ人は「環境変数しか道が無い」と思う。**それが #5 が実測 0 件だった理由である。
        // **自分が直した所で、自分が案内を古いままにしていた。**
        let どこで = if std::env::var_os("WARIFU_RELAY").is_some() {
            "WARIFU_RELAY で決まりました"
        } else {
            "画面の「網を越えてつなぐ」で切り替えます（次の起動から効きます）"
        };
        記録!(
            "中継: {}（{どこで}）",
            if 使う {
                "**使います**"
            } else {
                "使いません"
            }
        );
        let 中継 = if 使う {
            warifu_net::中継の使い方::使う
        } else {
            warifu_net::中継の使い方::使わない
        };

        // **前と同じ口を取りに行く**（**#38 の残り半分**）。
        // 鍵は「出したときの口」を焼き込むので、**口が変われば配った鍵は死ぬ**
        let 控えた口 = 置き場().and_then(|v| v.port().ok()).flatten();
        let 決め方 = 控えた口.map_or(
            warifu_net::口の決め方::まかせる,
            warifu_net::口の決め方::同じ口,
        );

        let node = Arc::new(Node::bind_at(&self.device, 中継, 決め方).await?);
        self.口を言う(node.口の様子());
        // **番地が変わっていないかを言う**（2026-09-24）。
        //
        // **番地は口より遅れて出る**ので、待たずに別で見る ——
        // ここで待つと、画面が立ち上がるのが遅れる。
        //
        // **落ち着くまで待つ**（2026-09-25 に誤報を出した）——
        // `address()` は**1 つでも出れば返る**ので、**外向きの番地はまだ載っていない。**
        // そこで見比べると「番地が変わりました」と嘘を言う ——
        //
        // ```text
        // 前: 192.168.24.16:55698・**203.0.113.81:39756** ／ いま: 192.168.24.16:55698
        // ```
        //
        // **減ったのではなく、まだ出ていないだけ**である。
        let 写し = Arc::clone(&node);
        let 使う中継 = 使う;
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(番地が落ち着くまで)).await;
            ルーターの口開けを言う(&写し).await;
            // **網の調べを 1 行出す**（0.1.44）。自前の中継に QAD を入れたとき、
            // 効いたか（UDP が通る・外から見た番地が見えた）がどこにも出ていなかった
            // **中継に断られたら、記録に 1 行**（0.1.44）。0.1.40 は断られても何も書かず、
            // 許可リストから漏れた機械が中継を使えていないことに誰も気づけなかった（ZenBook で実測）
            if 使う中継 {
                let 見張る = Arc::clone(&写し);
                let つながっている = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let 写しの印 = Arc::clone(&つながっている);
                tauri::async_runtime::spawn(async move {
                    見張る
                        .中継の様子を見張る(|様子| {
                            写しの印.store(
                                matches!(様子, warifu_net::中継の様子::つながった),
                                std::sync::atomic::Ordering::SeqCst,
                            );
                            if let Some(文) = 様子.記録の文() {
                                記録!("中継: {文}");
                            }
                        })
                        .await;
                });
                // **待ってもつながらなければ、人とエージェントに言う**（0.1.74）。
                // 中継の入口が落ちていると様子が「まだ」のまま変わらず、9 日間だれも気づけなかった（12-16）
                if let Some(app) = 網の知らせ先.get().cloned() {
                    tauri::async_runtime::spawn(中継に届いているかを見張る(app, つながっている));
                }
            }
            match 写し.網の調べ(std::time::Duration::from_secs(5)).await {
                Some(調べ) => 記録!("網の調べ: {調べ}"),
                None => 記録!("網の調べ: まだ出ていません（中継を使わないときは調べません）"),
            }
            if let Ok(宛先) = 写し.address().await {
                let いまの番地: Vec<String> = 宛先.ip_addrs().map(|a| a.to_string()).collect();
                配った鍵の宛先を見比べる(&いまの番地);
            }
            // **外への口が変わったら言う**（0.1.41）。10-28 13:07 に外の相手だけ戻れなくなったとき、
            // 外への口がいつ・何に変わったかが記録に無く、切り分けられなかった
            let mut 前 = 写し.外への口(std::time::Duration::ZERO).await;
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(300)).await;
                let いま = 写し.外への口(std::time::Duration::ZERO).await;
                if いま != 前 {
                    記録!(
                        "ルーター: 外への口が変わりました（前 {} ／ いま {}）",
                        前.map_or("なし".to_owned(), |a| a.port().to_string()),
                        いま.map_or("なし".to_owned(), |a| a.port().to_string())
                    );
                    前 = いま;
                }
            }
        });
        *slot = Some(Arc::clone(&node));
        Ok(node)
    }

    /// **口がどう決まったかを、記録と画面へ出す**（**#38** の案 C）。
    ///
    /// **黙って空きへ落ちない。**落ちたことを言えなければ、
    /// **人は鍵が死んだことを知らないまま待つ**
    /// （2026-09-16 に 6 時間待つことになった）。
    fn 口を言う(&self, 様子: warifu_net::口の様子) {
        match 様子 {
            warifu_net::口の様子::取り直せた(口) => {
                // **「そのまま使えます」と書いていた。嘘だった**（2026-09-24）。
                //
                // **鍵は口と番地の両方を焼き込む。**この行は口しか見ていない ——
                // 番地が `192.168.24.17` から `.16` へ変わった日、
                // **配った鍵は全部死んだのに、この行は「使えます」と言った。**
                // 渡した相手は「宛先に届きませんでした」で入れず、原因を探した。
                //
                // **番地の話は `配った鍵の宛先を見比べる` が別に言う**（番地が出てから）。
                記録!("口 {口} を取り直しました（**口は前と同じです**）");
            }
            warifu_net::口の様子::まかせた(口) => {
                記録!("口 {口} で待ちます（初めてなので、この口を控えます）");
            }
            warifu_net::口の様子::取れなかった {
                望んだ, 代わり
            } => {
                記録!(
                    "**前の口 {望んだ} が取れませんでした。**{代わり} で待ちます —— \
                     **前に配った鍵は、もう使えません。出し直してください**"
                );
            }
        }
        // **取れなかったときは控えを書き換えない。**
        //
        // 取れない理由は 2 つあり、**こちらからは見分けられない。**
        //
        // 1. **別の warifu がその口を持っている** …… 控えはその子にとって正しい。
        //    上書きすると、**動いているほうの鍵を殺すことになる**
        // 2. 関係の無いものが取った …… 控えは古い
        //
        // **見分けられないなら、消さないほうを選ぶ。**
        // 毎回「取れませんでした」と言い続けるが、**言い続けるのは黙るより良い。**
        if matches!(様子, warifu_net::口の様子::取れなかった { .. }) {
            return;
        }
        match 置き場().map(|v| v.save_port(様子.口())) {
            Some(Ok(())) => {}
            Some(Err(e)) => 記録!("口を控えられませんでした: {e}（次の起動で口が変わります）"),
            None => {
                記録!("置き場所を開けないので、口を控えられません（次の起動で口が変わります）")
            }
        }
    }
}

/// **鍵の窓について、人に分かる言い方をする**（2026-09-18）。
///
/// **これまでは、期限切れが「宛先に届きませんでした」として出ていた。**
/// **2026-09-17、その文言のまま 6 時間待つことになった** ——
/// 相手を疑い、網を疑い、口を疑った。**鍵を疑う材料が、どこにも無かった。**
///
/// **鍵には `いつまで` が入っている。**繋ぐ前に読めば言える。
///
/// # 「どうすれば通るか」は言う
///
/// **D31 の「断る理由を相手に返さない」とは別である。**
/// あれは**叩かれた側が叩いた相手へ**返さない話で、
/// こちらは**自分の画面が、自分に**言う話である ——**隠す理由が無い。**
fn 鍵の窓を言う(e: warifu_core::Error) -> Failure {
    use warifu_core::Error;
    match e {
        Error::Expired => Failure {
            message: "この会議キーは期限が切れています。新しいものをもらってください".into(),
            code: Some("meeting.key.expired".into()),
        },
        Error::TooEarly => Failure {
            message: "この会議キーは、まだ始まっていません".into(),
            code: Some("meeting.key.tooearly".into()),
        },
        他 => Failure::from(他),
    }
}

/// **中継を使うか**（環境変数の言葉から決める）。
///
/// **既定は使わない**（**D13**）。`1` / `true` / `yes` / `on` のときだけ使う。
///
/// 環境変数を読むのは呼ぶ側。**ここは渡された言葉だけを見る**（試験できるように）。
fn 中継を使うか(言葉: Option<&str>) -> bool {
    matches!(
        言葉.map(str::trim).map(str::to_ascii_lowercase).as_deref(),
        Some("1" | "true" | "yes" | "on")
    )
}

/// **中継を使う設定を読む**（**#5**）。**いま効いている値**ではなく、**控えてある値**。
#[tauri::command]
fn relay_setting() -> Answer<bool> {
    let vault = warifu_vault::Vault::default_location()?;
    Ok(vault.relay()?.unwrap_or(false))
}

/// **中継を使うかを控える**（**#5**・2026-09-18）。
///
/// **いますぐには変わらない** —— 結び目は起動のときに建てるので、
/// **次の起動から効く。**画面はそう言う（黙って効かないのが、いちばん悪い）。
#[tauri::command]
fn set_relay(on: bool) -> Answer<()> {
    let vault = warifu_vault::Vault::default_location()?;
    vault.save_relay(on)?;
    記録!(
        "中継: 次の起動から {}",
        if on {
            "使います"
        } else {
            "使いません"
        }
    );
    Ok(())
}

/// 自分の宛先。**これを相手へ渡す**（QR・紙・口頭でも成立する・M1）。
#[tauri::command]
async fn my_address(bridge: State<'_, Bridge>) -> Answer<String> {
    let node = bridge.node().await?;
    Ok(node.address().await?.to_string())
}

/// **招待を出す。**宛先と割符を 1 本の文字列にして返す。
///
/// 宛先だけを渡す形にはしない。**それでは受け取った側が誰でも繋げてしまう**（D31）。
/// 割符は人が渡すものであり、渡した時点で人はもう判断している。
///
/// 出すたびに前の割符は無効になる（手元の半分を入れ替えるため）。
/// **一度に有効な招待は 1 つ** — 配った先が分からなくなる状態を作らない。
/// 会議キーを作る。
///
/// `starts_at` を渡すと、**その時刻までは誰も入れない**（**D43**）。
/// 予定に紐づく鍵（週次 MTG など）を前もって配れるようにするための口で、
/// これが無いと**渡した瞬間から期限までずっと入れる。**
/// 画面にまだ予定の UI が無いので、渡さなければ今までどおり「いまから」になる。
/// **控えから割符を戻す**（**#38**・2026-09-16）。
///
/// 保存しておけば、試験のたびに鍵を出し直さずに使い回せる。
///
/// **期限の切れたものは戻さない**（上げ直しで復活させない）。
/// **使い切ったものは戻す** —— 戻さないと**1 本＝1 人が壊れて、同じ鍵で 2 人入れる。**
fn 控えた割符() -> Vec<Tally> {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return Vec::new();
    };
    let 控え = match vault.issued() {
        Ok(控え) => 控え,
        Err(e) => {
            記録!("出した割符の控えを読めませんでした: {e}");
            return Vec::new();
        }
    };
    let いま = now_secs();
    let 戻した: Vec<Tally> = 控え
        .iter()
        .filter_map(|(_, bytes)| Tally::控えから戻す(bytes).ok())
        .filter(|t| t.not_after() >= いま)
        .collect();
    if !戻した.is_empty() {
        記録!(
            "出した割符を {} 本戻しました（控え {} 本のうち、期限内）",
            戻した.len(),
            控え.len()
        );
    }
    // **切れた分を、黙って落とさない**（2026-09-18）。
    //
    // **出した側には、何も出ていなかった。**切れたことは、相手に言われるまで分からなかった。
    //
    // **落ちたことは分かるが、落ちた理由は分からない**——
    // だから**「期限で」と書く。**版の入れ替えや消去と見分けられるように
    let 切れた = 控え.len() - 戻した.len();
    if 切れた > 0 {
        記録!(
            "**配った鍵が {切れた} 本、期限で切れました**（残り {} 本）",
            戻した.len()
        );
    }
    戻した
}

/// **配った鍵の宛先が、いまの番地と合っているか**（2026-09-24）。
///
/// # なぜ要るのか
///
/// **2026-09-24、この機械の番地が `192.168.24.17` から `.16` へ変わった。**
/// **配った鍵は全部死んだ**のに、起動の記録はこう言っていた ——
///
/// ```text
/// 口 55698 を取り直しました（**前に配った鍵は、そのまま使えます**）
/// ```
///
/// **口は同じだったので、そう書いていた。**渡した相手は
/// 「呼ぶ途中で落ちました: 宛先に届きませんでした」で入れず、
/// **ping と TCP を試して原因を探した**（warifu は UDP なので、どちらも決め手にならない）。
///
/// **この機械は知っていた。**番地を控えていなかっただけである。
///
/// **鍵を 1 本も出していなければ黙る** —— 出していない人に警告を出すと、
/// **消せない警告**になる（`cli_state` と同じ構え）。
fn 配った鍵の宛先を見比べる(いまの番地: &[String]) {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    // **期限内の鍵が 1 本も無ければ、言うことは無い**
    if 控えた割符().is_empty() {
        return;
    }
    let 控えた番地 = match vault.issued_addrs() {
        Ok(番地) => 番地,
        Err(e) => {
            記録!("鍵に焼いた番地を読めませんでした: {e}");
            return;
        }
    };
    // **控えが無いのは、古い版で出した鍵**（番地を控え始める前）。
    // **「変わった」と決めつけない** —— いまの番地を控えて、次から見る
    if 控えた番地.is_empty() {
        if let Err(e) = vault.save_issued_addrs(いまの番地) {
            記録!("鍵に焼いた番地を控えられませんでした: {e}");
        }
        return;
    }
    if !番地が変わったか(&控えた番地, いまの番地) {
        return;
    }
    // **控えは書き換えない。**新しい鍵を出すまで、古い鍵は死んだままである ——
    // 書き換えると、この知らせが 1 回しか出ない
    記録!(
        "**番地が変わりました。前に配った鍵は、もう届きません**（出し直してください）。\
         前: {} ／ いま: {}",
        控えた番地.join("・"),
        いまの番地.join("・")
    );
}

/// **番地が変わったか。**（2026-09-24）
///
/// **並びの違いは「変わった」ではない** —— `#34` の並べ替えで
/// **順だけが入れ替わることがある**（同じ番地の束なら、鍵は届く）。
/// だから**集合で比べる。**
///
/// **いまの番地が空のときは「変わった」と言わない** ——
/// 番地が 1 つも出ていないのは、**まだ出ていないだけ**のことがある
/// （立ち上げ直した直後・中継だけの回線）。**言うと、直っていないのに直せと言うことになる。**
fn 番地が変わったか(控えた: &[String], いまの: &[String]) -> bool {
    if いまの.is_empty() {
        return false;
    }
    let 前: std::collections::BTreeSet<&str> = 控えた.iter().map(String::as_str).collect();
    let 今: std::collections::BTreeSet<&str> = いまの.iter().map(String::as_str).collect();
    // **増えただけなら、鍵は死んでいない**（2026-09-25 に誤報を出した）。
    //
    // 相手は**鍵に焼かれた番地へ当てにいく**ので、**その番地が残っていれば届く。**
    // 新しい番地が増えても、相手はそれを知らないだけで、**損はしていない。**
    // **消えたときだけ言う。**
    !前.is_subset(&今)
}

/// **ルーターが外への口を開けてくれたかを、記録に出す**（2026-09-29）。
///
/// ある機械で、doctor は「UPnP ○」と言うのに、**鍵には外の IPv4 が 1 本も載っていなかった。**
/// 「○」は**ルーターが応じる仕組みを持つ**であって、**口を渡してくれた**ではない。
/// 画面版の記録には口開けの行が 0 件で、**どこで落ちたのかを誰も見られなかった。**
///
/// **番地は出さない。口の番号だけ**（外側の番地は人が Issue に貼る）。
async fn ルーターの口開けを言う(node: &Node) {
    if let Some(外) = node.外への口(std::time::Duration::ZERO).await {
        記録!(
            "ルーター: 外への口を開けてもらえました（外側の口 {}）",
            外.port()
        );
        return;
    }
    let 印 = |b: bool| if b { "○" } else { "×" };
    match node.口開けを調べる().await {
        None => 記録!("ルーター: 口は頼んでいません（中継を使う設定）"),
        Some(Ok(調べ)) => 記録!(
            "ルーター: 外への口を開けてもらえていません（応じる仕組み UPnP {} ／ PCP {} ／ NAT-PMP {}）",
            印(調べ.upnp),
            印(調べ.pcp),
            印(調べ.nat_pmp)
        ),
        Some(Err(e)) => {
            記録!("ルーター: 外への口を開けてもらえていません（調べられませんでした: {e}）")
        }
    }
}

/// **番地が落ち着くまで待つ秒**（2026-09-25）。
///
/// `Node::address()` は**1 つでも番地が出れば返る。**
/// 外向きの番地（NAT の外から見える所）は、そのあと数秒かけて出る ——
/// **待たずに見比べると「番地が変わりました」と嘘を言う。**
const 番地が落ち着くまで: u64 = 15;

/// 時刻を、人が読める形にする（`MM-DD HH:MM`）。
///
/// **秒までは出さない。**鍵の期限は分の粒度で足りる。
fn 時刻の言い方(秒: u64) -> String {
    let Ok(時) = std::time::UNIX_EPOCH
        .checked_add(std::time::Duration::from_secs(秒))
        .ok_or(())
    else {
        return "（読めません）".to_owned();
    };
    let 経過 = 時
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // **手で組む。**時刻の箱をこのために足さない（`chrono` を入れない）
    let 日 = 経過 / 86400;
    let 秒内 = 経過 % 86400;
    let (時間, 分) = (秒内 / 3600, (秒内 % 3600) / 60);
    // 1970-01-01 からの日数を年月日へ（グレゴリオ暦・**協定世界時**）
    let mut 年 = 1970u64;
    let mut 残 = 日;
    loop {
        let 閏 = (年 % 4 == 0 && 年 % 100 != 0) || 年 % 400 == 0;
        let 年の日 = if 閏 { 366 } else { 365 };
        if 残 < 年の日 {
            break;
        }
        残 -= 年の日;
        年 += 1;
    }
    let 閏 = (年 % 4 == 0 && 年 % 100 != 0) || 年 % 400 == 0;
    let 月の日 = [
        31,
        if 閏 { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut 月 = 1usize;
    for 日数 in 月の日 {
        if 残 < 日数 {
            break;
        }
        残 -= 日数;
        月 += 1;
    }
    // **UTC であることを書く。**書かないと、人が自分の時計と比べて混乱する
    format!("{月:02}-{:02} {時間:02}:{分:02} UTC", 残 + 1)
}

/// **控えを、いま持っている姿に揃える**（**#38**）。
///
/// - **期限の切れたものを落とす**
/// - **使った印を書き直す**（`match_half` が付けた `used_by` を残す）
///
/// **書けなくても会話は止めない** —— 控えが古いほうが、止まるより良い。
async fn 割符の控えを揃える(bridge: &Bridge) {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    let Ok(控え) = vault.issued() else { return };
    let いま持っている = bridge.tally.lock().await;
    let なう = now_secs();
    let 新しい: Vec<(String, Vec<u8>)> = 控え
        .into_iter()
        .filter_map(|(ルーム, bytes)| {
            let 古い = Tally::控えから戻す(&bytes).ok()?;
            if 古い.not_after() < なう {
                return None;
            }
            // **いま持っているほうが新しい**（使った印が付いている）
            let 今 = いま持っている.iter().find(|t| t.id() == 古い.id());
            Some((ルーム, 今.map_or(bytes, Tally::控えるバイト列)))
        })
        .collect();
    if let Err(e) = vault.replace_issued(&新しい) {
        記録!("出した割符の控えを書き直せませんでした: {e}");
    }
}

#[tauri::command]
async fn invite(
    bridge: State<'_, Bridge>,
    ttl_secs: u64,
    starts_at: Option<u64>,
) -> Answer<String> {
    鍵を出す(&bridge, ttl_secs, starts_at, None).await
}

/// **ルームキーを 1 本出す。**
///
/// # なぜ画面の外から呼べる形にしたのか（**#32 の段 2**・2026-09-21）
///
/// 鍵を出すのに人を介す意味は無かった。人が押しても、判断していない（数字の `1` とボタンがあるだけ）。
/// **そしてプロダクトの主張と矛盾していた** ——
/// シート 24 の合格条件は「**最初の 1 回だけ人が許し、以後は人抜きで往復する**」なのに、
/// **招くたびに人が押していた。**
///
/// **人の 1 回は「札」に置く**（`room.invite`・**D119**）。**鍵はエージェントが出す。**
pub(crate) async fn 鍵を出す(
    bridge: &Bridge,
    ttl_secs: u64,
    starts_at: Option<u64>,
    部屋: Option<MeetingId>,
) -> Answer<String> {
    let node = bridge.node().await?;
    let address = node.address().await?.to_string();
    // **会議 id を鍵に載せる。**載せないと入る側が別の id を名乗り、
    // こちらが「別の会議あて」として捨てる（2026-09-04 に実機で踏んだ）
    //
    // **自分が主催している部屋の鍵だけを出す**（0.1.37）。主催している部屋が無ければ建てる。
    // 前は「いま見ている部屋」の鍵を出していたので、ゲストとして他人の部屋を見ているときに出すと、
    // 鍵で入った人は**主催の知らない所で、同じ id の部屋の 2 つめの中心**につながった
    // （鍵なしの呼び出しで 0.1.35 に直したのと同じ割れ方・10-22 に 2 台で確かめた）
    //
    // **部屋を指されたら、その部屋の鍵を出す**（0.1.53）。主催していなければ断る（呼ぶ側が先に確かめる）
    let meeting = match 部屋 {
        Some(m) if 主催している部屋たち(bridge).await.contains(&m) => m,
        Some(m) => {
            return Err(Failure {
                message: format!(
                    "この機械は部屋 {} の主催ではないので、その部屋の鍵は出せません",
                    短く(&m.to_string())
                ),
                code: None,
            });
        }
        None => 招く部屋を用意する(bridge).await.ok_or_else(|| Failure {
            message: "鍵を出す部屋を建てられませんでした".into(),
            code: None,
        })?,
    };
    // **鍵を出す前に合言葉を用意する**（**D118**）。
    // 鍵で入ってきた人へ、戸口を通った直後に渡す
    部屋の合言葉を用意する(bridge, meeting).await;
    let 開始 = starts_at.unwrap_or_else(now_secs);
    let (tally, token) = bridge
        .device
        .issue_tally_between(開始, 開始.saturating_add(ttl_secs))?;
    // **前の招待を殺さない。**足していく（D47）
    //
    // **控えにも置く**（**#38**）—— これが無いと、
    // **アプリを落とした瞬間に、配った鍵が全部死ぬ。**
    // 版を上げるたびに再起動が要るので、開発中は毎回起きていた
    if let Ok(vault) = warifu_vault::Vault::default_location() {
        if let Err(e) = vault.save_issued(&meeting.to_string(), &tally.控えるバイト列()) {
            記録!("出した割符を控えられませんでした: {e}");
        }
        // **番地も控える**（2026-09-24）。口だけでは足りなかった ——
        // **この機械の番地が変わると、配った鍵は全部死ぬ。**
        // 控えておけば、次の起動で**変わったことを言える**
        let 番地たち: Vec<String> = node
            .address()
            .await
            .map(|a| a.ip_addrs().map(|x| x.to_string()).collect())
            .unwrap_or_default();
        if let Err(e) = vault.save_issued_addrs(&番地たち) {
            記録!("鍵に焼いた番地を控えられませんでした: {e}");
        }
    }
    bridge.tally.lock().await.push(tally);
    // **いつまで使えるかを、そのまま言う**（2026-09-18）。
    //
    // **これまでは「開始と秒数」だけだった。**渡す人は、そこから期限を計算できない ——
    // **鍵を復号しないと分からなかった。**それは渡された側がやる作業ではない。
    //
    // **2026-09-18、鍵が時間で切れて 1 往復した。**
    // 出した側は「切れた」を、相手に言われるまで知らなかった。
    記録!(
        "会議キーを作った（会議 {} / {} から {} 秒・**{} まで使えます**）",
        短く(&meeting.to_string()),
        開始,
        ttl_secs,
        時刻の言い方(開始.saturating_add(ttl_secs))
    );
    Ok(format_invite(&address, &token, meeting))
}

/// **OS のメニューを、画面と同じ言語にする**（D35）。
///
/// 画面側が `navigator.languages` から決めた答えをそのまま渡す。
/// ここで OS へ聞き直すと、**2 か所が別の答えを出しうる。**
/// **束の中の CLI**（内部の Issue 021）。macOS の配布物にだけ入っている（`tauri.cli.conf.json`）。
///
/// `WARIFU_CLI_BUNDLE` は試験用（dev には束が無いので、入れ替えの押し所を出して確かめるため）。
fn 束の中のcli(app: &AppHandle) -> Option<std::path::PathBuf> {
    if let Some(場所) = std::env::var_os("WARIFU_CLI_BUNDLE") {
        return Some(std::path::PathBuf::from(場所)).filter(|p| p.is_file());
    }
    // **Windows は束の `cli\` に置く**（0.1.46・`tauri.cli.windows.conf.json`）。束の頭に置くと、インストーラーが
    // `%LOCALAPPDATA%\warifu\warifu.exe` へ直に書き、席の口が使っていると更新ごと止まりうる。
    // 入れ替えは画面が `cli::置く`（名前を変えて退けてから置く）で行う
    let 名 = if cfg!(windows) {
        "cli/warifu.exe"
    } else {
        "warifu"
    };
    app.path()
        .resource_dir()
        .ok()
        .map(|d| d.join(名))
        .filter(|p| p.is_file())
}

/// **この画面が、warifu コマンドを入れ替えられるか**（束の中に CLI があるか・内部の Issue 021）。
#[tauri::command]
fn cli_bundled(app: AppHandle) -> bool {
    束の中のcli(&app).is_some()
}

/// **warifu コマンドを、画面と同じ版に入れ替える**（内部の Issue 021）。**人が押したときだけ。**
///
/// 見つかった場所の CLI が画面より古いときだけ、束の中の CLI を置く（消してから置く）。
/// 置いたら版を聞き直して返す。**置けなければ、場所を名指しで言う。**
#[tauri::command]
fn cli_replace(app: AppHandle) -> Answer<cli::CLIの様子> {
    let いま = cli_state(app.clone());
    if let cli::CLIの様子::束が古い { 場所, 版 } = &いま {
        return Err(format!(
            "画面の中の warifu コマンド（{場所}）が {版} のままなので、入れ替えられません。席を閉じてから、この版をもう一度入れてください"
        )
        .into());
    }
    let Some(場所) = cli::置き換える場所(&いま) else {
        return Err("warifu コマンドは古くないので、入れ替えません".into());
    };
    let Some(束) = 束の中のcli(&app) else {
        return Err("この画面には warifu コマンドが入っていません".into());
    };
    cli::置く(&束, 場所).map_err(|e| format!("{} に置けませんでした: {e}", 場所.display()))?;
    let 後 = cli_state(app);
    記録!(
        "warifu コマンドを入れ替えました: {} → {後:?}",
        場所.display()
    );
    Ok(後)
}

/// **同じ機械の CLI が、画面と同じ版か。**
///
/// 画面だけ上げた人は「直ったつもりで直っていない」（内部の Issue 017）——
/// **繋がらないという症状だけが残り、CLI が古いせいだと気づけない。**
///
/// **見つからないのは不具合ではない**（CLI を入れていない人が普通）。
///
/// **先に束の中を見る**（0.1.49・Windows）。更新のとき席が束の中のコマンドを使っていると、
/// そこだけ古いまま残る。外の場所が無い機械では、外だけ見ていると何も言えなかった。
#[tauri::command]
fn cli_state(app: AppHandle) -> cli::CLIの様子 {
    let 画面の版 = env!("CARGO_PKG_VERSION");
    if let Some(束) = 束の中のcli(&app) {
        if let Some(様子) = cliの版を聞く(&束).and_then(|文| cli::束を見比べる(&束, 画面の版, &文)) {
            return 様子;
        }
    }
    // **先に、端末で打つと動くものを見る**（0.1.60）。人が `~/bin` などに手で置いた古い `warifu` が
    // PATH の前にあると、決まった場所だけ見ていては「同じ」と言い、打つと古いほうが動いていた。
    // 束の中そのものなら、上で見たので飛ばす
    if let Some(打つと) = warifu_desk::on_path::打つと動く() {
        let 束と同じ = 束の中のcli(&app)
            .is_some_and(|束| warifu_desk::on_path::同じファイルか(&束, &打つと));
        if !束と同じ {
            if let Some(文) = cliの版を聞く(&打つと) {
                return cli::見比べる(&打つと, 画面の版, &文);
            }
        }
    }
    let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) else {
        return cli::CLIの様子::無い;
    };
    for 場所 in cli::探す場所(std::path::Path::new(&home)) {
        if !場所.is_file() {
            continue;
        }
        let Some(文) = cliの版を聞く(&場所) else {
            continue;
        };
        return cli::見比べる(&場所, 画面の版, &文);
    }
    cli::CLIの様子::無い
}

/// コマンドに版を聞く。**版を聞くだけ。**他の口は叩かない。動かせなければ `None`。
fn cliの版を聞く(場所: &std::path::Path) -> Option<String> {
    let 出た = std::process::Command::new(場所).arg("version").output().ok()?;
    Some(String::from_utf8_lossy(&出た.stdout).to_string() + &String::from_utf8_lossy(&出た.stderr))
}

#[tauri::command]
fn set_menu_locale(app: AppHandle, locale: String, theme: Option<String>) -> Answer<()> {
    // **メニューはメインスレッドでしか触れない。**macOS では別スレッドから差し替えると
    // 黙って何も起きない（例外も出ない）。1 回それで「英語のまま」を踏んだ。
    if !menu::LOCALES.contains(&locale.as_str()) {
        // 落とす先は英語だが、**黙って落とさない。**画面側と綴りがずれたときに
        // 「なぜか英語のまま」になるのを、ここで読めるようにしておく
        記録!("知らないロケール '{locale}' が来たので英語にします");
    }
    // **いま選んでいるテーマに印を付ける。**画面側が持っている値をそのまま受ける
    // （Rust からは `localStorage` を読めない）
    let theme = theme.unwrap_or_else(|| "auto".to_owned());
    let handle = app.clone();
    app.run_on_main_thread(move || {
        match menu::build(&handle, &locale, &theme) {
            Ok(m) => {
                if let Err(e) = handle.set_menu(m) {
                    // **握り潰さない。**差し替えに失敗したこと自体が読めないと、原因を追えない
                    記録!("メニューを差し替えられませんでした: {e}");
                }
            }
            Err(e) => 記録!("メニューを組めませんでした: {e}"),
        }
        resident::帯の言葉を替える(&handle, &locale);
    })?;
    Ok(())
}

/// 自分の公開鍵。画面が「自分かどうか」を見分けるのに使う。
#[tauri::command]
fn my_key(bridge: State<'_, Bridge>) -> String {
    key_to_string(bridge.device.public_key())
}

/// **この画面**に、外から届く口が開いているか。
///
/// 経路が付かないとき、画面は「ファイアウォールかもしれません」と言う。
/// **言う前に見る**ための口である。判定は `warifu-guard` が持つ。
///
/// `state` は 3 つある。**`unknown` を `blocked` に倒さない** —— 調べる手段が
/// 失敗しただけで「足してください」と言うと、**足りている人を止める**（線 7）。
///
/// 2026-09-12 に Windows でそうなった。規則を 3 つ足したあとも同じ文言が出続け、
/// 足した人が「足したのに直らない」で止まった。
#[derive(serde::Serialize)]
pub struct FirewallState {
    /// `"open"` / `"blocked"` / `"unknown"`
    state: &'static str,
    /// 規則の件数。`open` のときだけ入る
    rules: Option<usize>,
    /// 調べられなかった理由。`unknown` のときだけ入る
    detail: Option<String>,
    /// 見た実行ファイル。**人にそのまま見せてよい**（直し方に要る）
    program: Option<String>,
}

#[tauri::command]
fn firewall_state() -> FirewallState {
    // **いま動いているこの実行ファイル**を見る。名前で当てない ——
    // `*warifu*` だと CLI の規則まで数え、画面が塞がっていることを隠す
    let Ok(道) = std::env::current_exe() else {
        return FirewallState {
            state: "unknown",
            rules: None,
            detail: Some("自分の在り処が読めませんでした".to_owned()),
            program: None,
        };
    };
    let 道の文字 = Some(道.display().to_string());
    match warifu_guard::調べる(&道) {
        warifu_guard::遮り::開いている(n) => FirewallState {
            state: "open",
            rules: Some(n),
            detail: None,
            program: 道の文字,
        },
        warifu_guard::遮り::塞がっている => FirewallState {
            state: "blocked",
            rules: None,
            detail: None,
            program: 道の文字,
        },
        warifu_guard::遮り::分からない(理由) => FirewallState {
            state: "unknown",
            rules: None,
            detail: Some(理由),
            program: 道の文字,
        },
    }
}

/// 会議を作る。定員は `2..=16`（**D27**）。
#[tauri::command]
async fn host_meeting(bridge: State<'_, Bridge>, capacity: usize) -> Answer<String> {
    let 私 = bridge.device.public_key();
    // **前に主催していたルームがあれば、同じ id で建て直す**（2026-09-11）——
    // id が起動ごとに変わると、付けた名前も、渡した鍵の指す先も持ち越せない
    // （ルーム名を付けても、起動し直すと消えていた）。
    // **一回性は崩れない**（D12。割符は鍵ごとに 1 回）。
    let 覚えていた = warifu_vault::Vault::default_location()
        .and_then(|v| v.my_room())
        .ok()
        .flatten()
        .and_then(|(id, _)| id.parse::<MeetingId>().ok());
    let conference = match 覚えていた {
        Some(id) => Conference::host_with_id(私, capacity, id)?,
        None => Conference::host(私, capacity)?,
    };
    let id = conference.id();
    // **画面の読み直しで、在る部屋を建て直さない**（名簿が自分だけに戻る・11-05）
    if !建てた部屋を残す(&mut *bridge.conferences.lock().await, conference) {
        記録!(
            "ルーム: 画面の読み直し。建ててある部屋をそのまま使います（名簿は {} 人）",
            {
                bridge
                    .conferences
                    .lock()
                    .await
                    .get(&id)
                    .map_or(0, |c| c.members().len())
            }
        );
        return Ok(id.to_string());
    }
    // **起動の建て直しは、見ている部屋を奪わない**（**#39**）——
    // 人が［入る］を押した直後に、これが走って**自分の部屋へ戻していた**
    {
        let mut 見ている = bridge.いまのルーム.lock().await;
        *見ている = Some(見る部屋を決める(*見ている, id));
    }
    // **自分が建てた部屋の主催は自分**（**#37**）
    bridge.主催たち.lock().await.insert(id, 私);
    影へ(
        &bridge,
        warifu_app::room::入り口::建てた {
            id: Some(id),
            定員: capacity,
        },
    )
    .await;
    // **合言葉もここで用意する**（**D118**）——
    // 入った人へ渡すものなので、**渡す前に在る**必要がある
    部屋の合言葉を用意する(&bridge, id).await;
    // **ほかに主催していた部屋も、同じ id で建て直す**（0.1.49）。自分の部屋も控えに載せる
    主催した部屋を控える(id);
    控えた主催の部屋を建て直す(&bridge).await;
    // **建てた id を書き置く。**名前は画面から付けるので、ここでは触らない
    if let Ok(vault) = warifu_vault::Vault::default_location() {
        let 名前 = vault
            .my_room()
            .ok()
            .flatten()
            .map_or_else(String::new, |(_, n)| n);
        if let Err(e) = vault.save_my_room(&id.to_string(), &名前) {
            記録!("ルームを書き置けませんでした: {e}");
        }
    }
    Ok(id.to_string())
}

/// **ルームに名前を付ける。**置き場所に書くので、閉じても消えない。
///
/// 2026-09-11。それまで名前は画面の中だけで、**閉じると消えていた。**
#[tauri::command]
async fn name_room(bridge: State<'_, Bridge>, id: String, name: String) -> Answer<()> {
    // **居る人みんなへ渡す**（0.1.28）。`room.tsv` へは主催しているルームのときだけ書く
    room_name::付ける(&bridge, &id, &name).await
}

/// **ルームの印を決める**（0.1.76）。居る人みんなに同じ印で見える。3 つとも空なら外す。
#[tauri::command]
async fn set_room_look(
    bridge: State<'_, Bridge>,
    id: String,
    icon: String,
    color: String,
    number: String,
) -> Answer<()> {
    room_look::決める(
        &bridge,
        &id,
        warifu_vault::ルームの印 {
            アイコン: icon,
            色: color,
            番号: number,
        },
    )
    .await
}

/// **まだ人が答えていないリンクの鍵**（画面が起き上がったときに取りに来る）。
///
/// **`app.emit` は聞き手が居なければ落ちる**（**#25**・2026-09-15、実機で見つかった）——
/// **リンクでアプリが起動した回は、画面がまだ出来ていない。**
/// 数だけ増えて鍵は消え、**人には押すものが画面のどこにも出なかった。**
///
/// **D102 と同じ構え** ——「読む側が、どこから読むかを言う」。
#[tauri::command]
fn pending_links() -> Vec<String> {
    link::待っている鍵たち()
}

/// 画面の WebRTC に渡す、機械の中の TURN（**D125**）。**建てられていなければ `null`。**
#[tauri::command]
fn media_turn() -> Option<media_path::TURNの在り処> {
    media_path::在り処()
}

/// 主催しているルームの名前。**無ければ空。**
#[tauri::command]
async fn room_name() -> Answer<String> {
    let vault = warifu_vault::Vault::default_location()?;
    Ok(vault.my_room()?.map_or_else(String::new, |(_, n)| n))
}

/// 相手の宛先へ繋ぎ、会議に入ると告げる。
///
/// **繋がった後は、届いたものを画面へ流し続ける。**
#[tauri::command]
async fn connect(app: AppHandle, bridge: State<'_, Bridge>, invite: String) -> Answer<()> {
    会議キーで入る(app.clone(), &bridge, invite, 誰が入れるか::人).await?;
    Ok(())
}

/// **誰の頼みで入るか**（0.1.30）。人が［入る］を押したのか、札を持つエージェントか。
/// いま入っているか、帰り道に控えてあるルームか。そういうルームは前と同じく全部の席のまま
async fn 前から入っていたルームか(bridge: &Bridge, meeting: MeetingId) -> bool {
    if bridge.conferences.lock().await.contains_key(&meeting) {
        return true;
    }
    let id = meeting.to_string();
    warifu_vault::Vault::default_location()
        .and_then(|v| v.rejoins())
        .is_ok_and(|並び| 並び.iter().any(|(部屋, _)| *部屋 == id))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum 誰が入れるか {
    /// 人が画面で押した。**入った先を見る・主催を知り合いにする・帰り道を残す。**
    人,
    /// 札（`room.join`）を持つエージェント。**鍵は流れてきたものかもしれない**ので、
    /// 入る以上のことをしない —— **見ているルームを奪わない**（ほかの発言が相手へ流れないように）、
    /// **主催を戸口に載せない**（鍵なしで入ってこられる裏口にしない）、**帰り道を残さない**
    /// （起動のたびに入り直さない）。2026-10-21 のセキュリティ審査で決めた。
    ///
    /// **人がまだどのルームも見ていない機械では、入った先が見ているルームになる**
    /// （`見る部屋を決める(None, id)`）。遠隔で新しい機械を入れるのが、この口の用途なので、
    /// そう決めた。人がどこかを見ていれば、そちらは変えない。
    エージェント,
}

/// 会議キーで入る。入った会議の id を返す。
pub(crate) async fn 会議キーで入る(
    app: AppHandle,
    bridge: &Bridge,
    invite: String,
    誰が: 誰が入れるか,
) -> Answer<MeetingId> {
    // **宛先だけでは繋がない。**会議キーに割符が付いていなければここで止まる（D31）
    let (address, token, meeting) = parse_invite(&invite)?;
    // **自分の会議キーを貼ったときは、ここで気づく。**
    // 下の層（iroh）は "Connecting to ourself is not supported" としか言わない。
    // 画面が訳せるように、文言そのものではなく**鍵**を返す
    if warifu_app::is_own_invite(bridge.device.public_key(), &token) {
        return Err(Failure {
            message: "自分の会議キーです".into(),
            code: Some("meeting.key.own".into()),
        });
    }
    記録!("入室: 会議キーを読んだ（宛先 {}）", 短く(&address));
    // 名乗りや顔を送るより前に決める。入ってから決めると、その間に席の顔が相手へ出る
    if !前から入っていたルームか(bridge, meeting).await {
        room_seats::新しく入った(&meeting.to_string());
    }

    // **呼ぶ前に窓を見る**（2026-09-18）。
    //
    // **これまでは、繋いでから窓を見ていた。**だから期限切れの鍵で押すと、
    // **「宛先に届きませんでした」と出ていた** ——
    // **期限が切れたことは、どこにも出なかった。**
    //
    // **2026-09-17、その文言のまま 6 時間待つことになった。**
    // **割符には `いつまで` が入っているので、繋ぐ前に読めば言える。**
    //
    // CLI（`warifu join`）は前からこうしてある ——
    // 「**呼ぶ前に窓を見る。始まっていない・切れている鍵で相手を叩かない**」。
    // **画面だけが揃っていなかった。**
    let acceptance = bridge
        .device
        .accept(&token, now_secs())
        .map_err(鍵の窓を言う)?;

    let node = bridge.node().await?;
    let to = Address::from_str(&address)?;
    let mut session = node.connect(&to, &Revocations::new()).await?;
    let peer = session.peer();
    記録!(
        "入室: 経路がつながった（相手 {}）",
        短く(&key_to_string(peer))
    );
    通り道を書き置く(&session);

    // **応じるものは、もう作ってある**（上で窓を見たときに作った）。
    // ここは Intent の下（生のバイト列）で済ませる。「何を話すか」ではなく
    // 「そもそも話してよいか」の段なので、口の語彙を増やさない（D11）
    session.send(&acceptance.to_bytes()).await?;
    記録!("入室: 割符に応じた");

    // **映像の道を足す**（**D125**）。会話に渡す前に口を取り出す
    media_path::足す(session.包みの口());
    let mut channel = Channel::new(session);

    // **会議キーに書かれた会議へ入る。**自分で id を作らない。
    // 作ると相手の会議と別物になり、送った知らせが「別の会議あて」として捨てられる
    let events = {
        let mut roster = warifu_meeting::Roster::with_capacity(
            bridge.device.public_key(),
            warifu_app::DEFAULT_CAPACITY,
        )
        .map_err(|e| Failure {
            message: e.to_string(),
            code: None,
        })?;
        roster.add(peer).map_err(|e| Failure {
            message: e.to_string(),
            code: None,
        })?;
        let 部屋 = Conference::joined(bridge.device.public_key(), meeting, roster);
        if 誰が == 誰が入れるか::人 {
            ルームを足す(&bridge.conferences, &bridge.いまのルーム, 部屋).await;
        } else {
            ルームを足す_見るのは奪わない(
                &bridge.conferences,
                &bridge.いまのルーム,
                部屋,
            )
            .await;
        }
        // **呼んだ相手が、この部屋の主催**（**#37**）。
        // **ゲストの名簿は先頭が自分**なので、名簿からは主催が分からない ——
        // 覚えないと **D111 の迎えが一度も起きない**（Mac Air の実測で 08 が落ちた）
        bridge.主催たち.lock().await.insert(meeting, peer);
        影へ(
            bridge,
            warifu_app::room::入り口::入った {
                部屋: meeting,
                主催: peer,
                名簿: vec![peer],
                定員: warifu_app::DEFAULT_CAPACITY,
                見る: 誰が == 誰が入れるか::人,
            },
        )
        .await;
        vec![warifu_app::Event::Joined(peer)]
    };
    // **入った先の主催を、こちらの戸口にも迎える**（0.1.28）。
    //
    // 戸口の知り合いは**通した側にしか残らない**ので、ゲストから主催へは割符なしで戻れるが、
    // **主催からゲストを呼ぶと無言で断っていた**（片方向）。
    // **鍵を受け取って入るのは「この相手と話す」という意思表示である**（呼んだときと同じ）
    if 誰が == 誰が入れるか::人 {
        let mut door = bridge.door.lock().await;
        contacts::迎える(&mut door, peer);
    }
    let meeting_id = meeting;
    記録!("入室: 会議 {} に入る", 短く(&meeting.to_string()));
    // **主催の名簿を待ち始める**（0.1.60）。鍵で入った名簿は「自分と主催」だけなので、
    // 名簿の届く前に主催ごしに来た発言を「名簿に居ない」と言わずに控え、待ちが明けたら照らし直す
    roster_sync::待ちで(|w| w.入った(meeting, std::time::Instant::now()));
    {
        let app = app.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(roster_sync::名簿を待つ秒)).await;
            let 控え = roster_sync::待ちで(|w| w.待ちが明けた(meeting));
            控えた食い違いを照らす(&app, meeting, 控え, "待っても主催の名簿が届かず、").await;
        });
    }
    // **呼んだ側にも「入った」を流す。**
    // ここを落としていたので、**呼んだ側は通話を作らず、相手の映像が来なかった**
    // （2026-09-04 に実機で判明）。受けた側だけが Call を持っている状態になる
    記録!("入室: 名簿に入れた（{} 件の出来事を画面へ）", events.len());

    // **帰り道を控える**（`gh issue 13`）。
    //
    // アプリの更新は再起動を伴う。控えが無いと更新のたびに鍵を貼り直すことになり、
    // 鍵は 1 本 = 1 人なので、毎回出し直してもらう手間がかかる。
    //
    // **`room.tsv` には書かない。**あれは**主催しているルーム**の id で、
    // 他人の id を書くと**次の起動で他人の id で建ててしまう。**
    //
    // **ここには割符の片割れが入る。**0600 で置き、画面には出さず、抜けたら消す。
    // 再入場は **D44** で通る（同じ人が同じ割符で戻るのは `rematch`）。
    if 誰が == 誰が入れるか::人
        && let Ok(vault) = warifu_vault::Vault::default_location()
        && let Err(e) = vault.save_rejoin(&meeting.to_string(), &invite)
    {
        記録!("帰り道を書き置けませんでした: {e}");
    }

    // 持っている所を先に言い、入ると告げる
    持っている所を言う(bridge, &mut channel, meeting_id).await;
    channel
        .send(
            &Notice::Join {
                meeting: meeting_id,
            }
            .to_intent()?,
        )
        .await?;

    // **名乗りも渡す**（**D75**）。相手の画面に、こちらの名前と紹介が出る。
    // **相手が呼び名を付けていれば、そちらが勝つ**（D46）ので、上書きにはならない
    if let Ok(名乗り) = 自分の名乗り() {
        let _ = channel
            .send(
                &Notice::Profile {
                    meeting: meeting_id,
                    from: bridge.device.public_key(),
                    名前: 名乗り.0,
                    紹介: 名乗り.1,
                }
                .to_intent()?,
            )
            .await;
    }
    // **顔も渡す**（0.1.53・`peer_face`）。古い版は知らない知らせとして読み飛ばす
    for 顔 in peer_face::入るときの顔(meeting_id, bridge.device.public_key()) {
        let _ = channel.send(&顔).await;
    }

    // **自分の住所を名乗る。**相手は経路からこちらの住所を知れない（D41 と同じ理由）。
    // これが無いと、主催側は相手を「呼び返す」ことが永遠にできない
    if let Ok(自分の住所) = node.address().await {
        let _ = channel
            .send(
                &Notice::Introduce {
                    meeting: meeting_id,
                    who: bridge.device.public_key(),
                    address: 自分の住所.to_string(),
                }
                .to_intent()?,
            )
            .await;
    }

    // **繋がったいま覚える。**この住所はたったいま届いたことが分かっている。
    // 切れた時に覚えると、証明が古くなるうえ、落ちたら書けない
    contacts::書き留める(peer, &address);
    // **あとで名前を付けたときにも書けるよう、手元にも控える**（2026-10-16）。
    // 書き留めるのは覚えている相手だけなので、入ってから主催に名前を付けたゲストには
    // 主催の住所が残らず、連絡先から主催を呼べなかった（「居場所をまだ知りません」）
    bridge
        .addresses
        .lock()
        .await
        .insert(peer.to_bytes(), address.clone());

    始める(&app, bridge, channel, peer).await;
    // **送り口ができてから「入った」を画面へ流す**（2026-09-29）。
    //
    // 前は名乗りと住所を送る**前**に流していた。住所はルーターの口を最長 2 秒待つので、
    // **その間に画面が offer と候補を送り、「まだ繋がっていません」で全部落ちた**
    // （別の網にある 2 台の間。27 通のうち届いたのは 40 秒後の終わりの印だけ）。
    emit_events(&app, meeting_id, &events);
    Ok(meeting_id)
}

/// **覚えた相手を、割符なしで呼ぶ。**
///
/// 名前を押して繋ぐ道（`issues/010` 段 3）。会議キーを手で渡さない。
/// 住所を知らなければ、**繋ぎに行かずにすぐ返す**（押した人を待たせない・D49）。
#[tauri::command]
async fn call_contact(app: AppHandle, bridge: State<'_, Bridge>, key: String) -> Answer<()> {
    let 相手: PublicKey = key.parse().map_err(|_| Failure {
        message: "公開鍵として読めません".into(),
        code: None,
    })?;
    call::呼ぶ(&app, &bridge, 相手, call::見る部屋::移す).await
}

/// **貼られた鍵が、いつまで使えるか。**繋がずに読む（**#18**・2026-09-18）。
///
/// 2026-09-15。［入らない］を押したら、その鍵ではもう入れないのか。
///
/// **答えは「割符は減らない」である**（戸口は使った割符を控えていない）。
/// **困るのは、画面がその鍵を忘れること**だった ——
/// **「永遠に入れなくなるかも」と思えば、人は断れない。断る自由が無いのと同じである。**
///
/// **「24 時間」と決め打ちしない。**鍵に `いつまで` が入っているので、そのまま読む
/// （他所が出した鍵の窓は 24 時間とは限らない）。
#[tauri::command]
fn invite_window(invite: String) -> Answer<String> {
    let (_住所, token, _部屋) = parse_invite(&invite)?;
    Ok(時刻の言い方(token.not_after()))
}

/// **前に通してもらった部屋へ戻る**（**#21** / **#13**・2026-09-18）。
///
/// # なぜ `connect` では戻れないのか
///
/// **割符は 24 時間で切れる。戸口の「知り合い」は消えない**（`known.tsv`）。
///
/// ```text
/// 通した側   known.tsv に残る          → **期限が無い**
/// 通された側 帰り道の鍵（割符入り）    → **24 時間で切れる**
/// ```
///
/// **つまり、相手はまだ通してくれるのに、こちらのアプリが先に断っていた** ——
/// `connect` は繋ぐ前に窓を見るので（2026-09-18 に足した）、
/// **期限が切れた鍵はそこで止まる。**
///
/// 戸口は `if 知り合い { Answer::Open }` である（`warifu-door`）——
/// **割符が無くても、知り合いなら開く。**だから**割符なしで叩けば戻れる。**
///
/// **通すかどうかは、相手の戸口が決める。**こちらでは決めない ——
/// 断られたら、そのとき初めて「鍵をもらってください」と言う。
///
/// **見張り（[`come_back`]）も、ここを通る**（0.1.28）。人が押さなくても戻る。
#[tauri::command]
async fn rejoin_room(app: AppHandle) -> Answer<()> {
    let vault = warifu_vault::Vault::default_location()?;
    let Some((部屋, 鍵)) = vault.rejoin()? else {
        return Err(Failure {
            message: "戻る先を覚えていません".into(),
            code: Some("room.back.none".into()),
        });
    };
    come_back::戻る(app, 部屋.parse().ok(), 鍵).await
}

/// 帰り道から戻る中身。**直に呼ばない** —— [`come_back::戻る`] が重ねて叩かないよう見張っている。
pub(crate) async fn 前のルームへ戻る(
    app: AppHandle,
    bridge: State<'_, Bridge>,
    部屋: Option<MeetingId>,
    鍵: String,
) -> Answer<()> {
    // **鍵なしで入った部屋の帰り道は、住所だけである**（0.1.35）。
    // 住所は**いま覚えているものを先に使う** —— 入ったあとに主催が名乗り直した住所の方が新しい
    if let Some(宛先) = contacts::住所だけの帰り道(&鍵) {
        let 相手 = 宛先.public_key();
        let 住所 = contacts::住所を引く(相手).unwrap_or(鍵);
        記録!("戻る: 鍵なしで入った部屋なので、住所へ割符なしで叩きます");
        return call::住所へ呼ぶ(&app, &bridge, 相手, &住所, 部屋).await;
    }
    let (address, token, _meeting) = parse_invite(&鍵)?;
    // **窓の中なら、いつもの道。**割符を持っているほうが強い（名簿にも載る）
    if bridge.device.accept(&token, now_secs()).is_ok() {
        return connect(app, bridge, 鍵).await;
    }
    // **窓の外。**割符なしで叩く —— 通すかは相手の戸口が決める
    記録!("戻る: 鍵の窓は過ぎている。割符なしで叩きます");
    let 宛先 = Address::from_str(&address)?;
    call::住所へ呼ぶ(&app, &bridge, 宛先.public_key(), &address, 部屋).await
}

/// **同じ部屋のゲストを、部屋の合言葉の証しで呼ぶ**（**D118** / **#28**）。
///
/// 紹介で教わった住所へ繋ぐ道。**`connect` は使えない** ——
/// あちらは会議キー（`宛先#割符#部屋`）を待っており、
/// **住所だけ渡すと「割符が付いていません」で止まる**
/// （2026-09-17 に 3 台で実測した、まさにその行）。
#[tauri::command]
async fn connect_in_room(
    app: AppHandle,
    bridge: State<'_, Bridge>,
    key: String,
    address: String,
    meeting: String,
) -> Answer<()> {
    let 相手: PublicKey = key.parse().map_err(|_| Failure {
        message: "公開鍵として読めません".into(),
        code: None,
    })?;
    let 部屋: MeetingId = meeting.parse().map_err(|_| Failure {
        message: "部屋 id として読めません".into(),
        code: None,
    })?;
    call::部屋の合言葉で呼ぶ(&app, &bridge, 相手, &address, 部屋).await
}

/// **人の答えを待っている札**を並べる（**D119**）。
///
/// **部屋の会話とは別の口である**（**#26**）。
#[tauri::command]
fn pending_passes() -> Vec<desk::待ち> {
    desk::待っている札()
}

/// **人が札に答えた**（**D119**）。
///
/// **ここが札を出す唯一の所である**（**D56** ——「札を出すのは人である」）。
/// **エージェントはこの口を呼べない** —— 机（`desk.sock`）には無い。
#[tauri::command]
fn answer_pass(動作: String, 許す: bool, 持続: Option<bool>) -> Answer<()> {
    // **［24 時間聞かない］**（0.1.41・D129）。期限つきで控え、期限内は消さずに通す
    let まで = (許す && 持続.unwrap_or(false)).then(|| now_secs() + 持続の札の秒);
    desk::人が答えた(&動作, 許す, まで).map_err(|message| Failure {
        message,
        code: None,
    })
}

/// **人が前もって出している札の効き目**（秒・24 時間・D129）。
const 持続の札の秒: u64 = 24 * 60 * 60;

/// **「取り消すまで聞かない」札を出せる動作**（0.1.41）。ここに無い動作は、この口では出せない。
///
/// **メールの要点と本文を足した**（11-20）。運用の窓口の席は、届いた通を読んで返信案を作るのが仕事で、
/// 読むたびに人が画面で押す形では、人が画面の前に居ない夜と朝に止まった。［24 時間聞かない］も毎日押す要があった。
/// 送る（`mail.send`）は入れない —— 送るのは今までどおり人が確かめる。
const 取り消すまで出せる札: [&str; 3] = ["room.autojoin", "inbox.open.structured", "inbox.open.raw"];

/// **人が「今後は聞かない」を押した**（0.1.41）。取り消すまで効く札を控える。
#[tauri::command]
fn allow_until_revoked(動作: String) -> Answer<()> {
    if !取り消すまで出せる札.contains(&動作.as_str()) {
        return Err(Failure {
            message: format!("{動作} は取り消すまでの札にできません"),
            code: None,
        });
    }
    let まで = now_secs().saturating_add(key_give::取り消すまでの秒);
    desk::人が答えた(&動作, true, Some(まで)).map_err(|message| Failure {
        message,
        code: None,
    })
}

/// **任せる相手の人から届いた「札を通す」を、この機械の人の答えとして控える**（11-20）。
fn 外から札を通す(app: &AppHandle, 誰: &str, 動作: &str, 取り消すまで: bool) {
    let 出どころ = format!("任せる相手（{}）から", 短く(誰));
    let _ = 札を控えて知らせる(app, &出どころ, 動作, 取り消すまで);
}

/// **任せる相手の人の一言（［送る］・入れ替え）を果たし、この機械のエージェントに 1 行で知らせる**（0.1.55）。
fn 外からの一言を果たす(app: &AppHandle, 誰: &str, 一言: delegate::外からの一言) {
    let app = app.clone();
    let 誰 = format!("任せる相手（{}）", 短く(誰));
    tauri::async_runtime::spawn(async move {
        let 文 = match 一言 {
            delegate::外からの一言::メールを送る(番号) => mail_send::外から送る(&app, 番号).await,
            delegate::外からの一言::入れ替える => {
                let 返り = away::入れ替える(&app, &誰).await;
                format!("{誰}の一言で：{}", away::入れ替えの言い方(&返り))
            }
        };
        記録!("{文}");
        desk::配る(&app.state::<Bridge>(), desk::聞いた("割符", &文));
    });
}

/// **人の承認として札を控え、この機械のエージェントと画面に知らせる**（11-20・0.1.55）。
///
/// 取り消すまでにできるのは `取り消すまで出せる札` だけ。ほかは 24 時間。
/// 動作の名として読めないものは控えない。返りは知らせた 1 行（書けなければ誤り）。
fn 札を控えて知らせる(
    app: &AppHandle, 出どころ: &str, 動作: &str, 取り消すまで: bool
) -> Result<String, String> {
    if warifu_capability::Action::new(動作).is_err() {
        return Err(format!("{動作} は動作の名として読めません"));
    }
    let 取り消すまで = 取り消すまで && 取り消すまで出せる札.contains(&動作);
    let 秒 = if 取り消すまで { key_give::取り消すまでの秒 } else { 持続の札の秒 };
    let 結果 = desk::人が答えた(動作, true, Some(now_secs().saturating_add(秒)))
        .map(|()| {
            format!(
                "{出どころ}、札 {動作} を通しました（{}）",
                if 取り消すまで { "取り消すまで" } else { "24 時間" }
            )
        })
        .map_err(|e| format!("{出どころ}札 {動作} を通そうとしましたが、控えに書けませんでした（{e}）"));
    let 文 = match &結果 {
        Ok(文) | Err(文) => 文.clone(),
    };
    記録!("{文}");
    desk::配る(&app.state::<Bridge>(), desk::聞いた("割符", &文));
    // 画面の帯を出し直す（答えの出た頼みは消える）
    let _ = app.emit(EVENT_PASS, desk::待っている札());
    結果
}

/// **道具の許可で札を出す**（0.1.55・`ToDesk::札を取る`）。人が画面で「画面の前に居ないときは、
/// 道具の許可で通す」を入れた機械だけ。入れていなければ断る（帯は出さない）。
pub(crate) fn 道具の許可で札を出す(
    app: &AppHandle, 名乗り: &str, 動作: &str, 取り消すまで: bool
) -> warifu_desk::FromDesk {
    use warifu_desk::{FromDesk, 頼みの返り};
    if !away::通すか() {
        return FromDesk::Denied {
            why: away::入れていない訳.to_owned(),
        };
    }
    let 出どころ = format!("道具の許可で（頼んだのは {名乗り}）");
    let 答え = match 札を控えて知らせる(app, &出どころ, 動作, 取り消すまで) {
        Ok(_) => 頼みの返り::許した,
        Err(訳) => 頼みの返り::受け付けない { 訳 },
    };
    FromDesk::Asked {
        動作: 動作.to_owned(),
        答え,
    }
}

/// **人が前もって出している札**（動作と期限）。画面が並べ、取り消せる（0.1.41）。
#[tauri::command]
fn standing_passes() -> Vec<(String, u64)> {
    desk::持続の札()
}

/// **人が札を取り消す**（0.1.41）。
#[tauri::command]
fn revoke_pass(動作: String) -> Answer<()> {
    desk::札を取り消す(&動作).map_err(|message| Failure {
        message,
        code: None,
    })
}

/// **いま画面に映っているもの**（**#32**）。**画面だけが知っている。**
#[derive(Debug, Clone)]
pub(crate) struct 画面の映り {
    pub 送っている: bool,
    pub 受けている: bool,
    /// **カメラかマイクを掴んでいるか。**「送っていない」と別のこと（**D116**）
    pub 掴んでいる: bool,
    /// **出ている題字そのもの**（訳したあとの文字）。札ではなく文字を渡す
    pub 題字: String,
}

/// **画面に映っているものを置く**（**#32**・2026-09-18）。
///
/// 要るのは次の 3 つである（#32）。
///
/// - **自分の枠に映像が出ているか**
/// - **相手の枠に映像が出ているか**
/// - `経路` は在るが、**画面の文言と一致する保証が無い**
///
/// **これが無いので、測るたびに人のマウスを奪って画面を撮っていた。**
/// **押す口ではない** —— **読むだけ。**カメラを点ける口はここに作らない。
#[tauri::command]
async fn note_screen(
    bridge: State<'_, Bridge>,
    sending: bool,
    receiving: bool,
    holding: bool,
    title: String,
) -> Answer<()> {
    *bridge.画面に映っているもの.lock().await = Some(画面の映り {
        送っている: sending,
        受けている: receiving,
        掴んでいる: holding,
        題字: title,
    });
    Ok(())
}

/// **画面が見せているものを、構造のある形で置く**（計画 1-D・spec 04 §2・0.1.41）。
///
/// 10-22 に届いた文字が別のルームの欄に積まれ、10-23 に網を越えた相手が見出しにも届く先にも出なかった。
/// **人が見てすぐ分かるおかしさを、エージェントは見られなかった。**置かれたら 2 秒後に見比べる
/// （続けて置かれたら最後の 1 回だけ）。30 秒ごとにも見比べる（`setup`）。
#[tauri::command]
async fn note_view(
    app: AppHandle,
    bridge: State<'_, Bridge>,
    view: self_check::画面の写し,
) -> Answer<()> {
    *bridge.画面の写し.lock().await = Some(view);
    let 番 = 写しの番.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        if 写しの番.load(std::sync::atomic::Ordering::SeqCst) == 番 {
            自己点検(&app).await;
        }
    });
    Ok(())
}

/// 名簿が動いてから見比べ直すまでの秒。画面が写しを置き直す（2 秒）より後にする。
const 名簿のあと見比べる秒: u64 = 4;

/// 置かれた写しの通し番号。**最後に置かれた分だけ見比べる**（S04-6「まとめて 2 秒以内」）
static 写しの番: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// **自己点検** —— 画面の写しと本体を見比べ、食い違いを机と記録へ出す（S04-6〜S04-8）。
///
/// 同じ食い違いは 10 分に 1 回だけ言う（S04-7）。`room_status` はいまの食い違いを返す（S04-8）。
pub(crate) async fn 自己点検(app: &AppHandle) {
    let bridge = app.state::<Bridge>();
    let Some(画面) = bridge.画面の写し.lock().await.clone() else {
        return;
    };
    let 並び = ルームの並び(&bridge).await;
    let 本体 = self_check::本体の写し {
        自分: key_to_string(bridge.device.public_key()),
        見ている: いま見ているルーム(&bridge.いまのルーム)
            .await
            .map(|m| m.to_string()),
        部屋ごと: 並び
            .into_iter()
            .map(|r| self_check::本体の部屋 {
                id: r.id,
                面々: r.member_keys,
                主催か: r.host,
            })
            .collect(),
    };
    let 出 = self_check::見比べる(&本体, &画面);
    *bridge.いまの食い違い.lock().await = 出.clone();
    // **影との見比べは記録だけ**（A2 の段 1）。ずれが出なくなったら影を本物にする
    let (影のずれ, 名簿が違うゲストの部屋) = 影を見比べる(
        &bridge,
        &ルームの並び(&bridge).await,
        本体.見ている.as_deref(),
    )
    .await;
    for 文 in 影のずれ {
        記録!("影: {文}");
    }
    // **ゲストの部屋の名簿が食い違い続けたら、入り直す**（0.1.61）。記録するだけでは戻らなかった（11-25・17 分）
    let 入り直す = 名簿の食い違い
        .lock()
        .await
        .見る(&名簿が違うゲストの部屋, std::time::Instant::now());
    for id in 入り直す {
        主催を外して入り直させる(app, &id).await;
    }
    let 今 = now_secs();
    // **初めて見た食い違いなら、画面にルームの並びを読み直させる**（0.1.76）。
    // 画面が出入りの出来事を取りこぼして古い顔ぶれのままでも、言う前に揃う
    if self_check::画面に読み直させるか(&*bridge.食い違いを初めて見た.lock().await, &出) {
        記録!("食い違いを見た。画面にルームを読み直させる（{}）", 出.join("／"));
        let _ = app.emit(EVENT_LOOK, ());
    }
    // **入り直しの直後に消える食い違いは言わない**（画面の届く先は名簿より数秒遅れて追いつく）
    let 続いた = self_check::続いたものを選ぶ(
        &mut *bridge.食い違いを初めて見た.lock().await,
        &出,
        今,
        self_check::続いてから言う秒,
    );
    let mut 控え = bridge.食い違いを言った.lock().await;
    for 文 in 続いた {
        let 言う = 控え.get(&文).is_none_or(|前| 今.saturating_sub(*前) >= 600);
        if 言う {
            控え.insert(文.clone(), 今);
            記録!("食い違い: {文}");
            desk::配る(&bridge, desk::聞いた("割符", &format!("食い違い: {文}")));
        }
    }
    // 消えた食い違いの控えは、1 時間で忘れる（また出たら言う）
    控え.retain(|_, 前| 今.saturating_sub(*前) < 3600);
}

/// **影へ同じ出来事を流す**（計画 A2 の段 1）。決めるのはまだ今までどおりの錠。
/// 返る手配は、**預かった分を渡す所だけ**本体が使う（`汲む`・Issue #1）。
pub(crate) async fn 影へ(
    bridge: &Bridge,
    入り: warifu_app::room::入り口,
) -> Vec<warifu_app::room::手配> {
    let 手配 = bridge.影.lock().await.受ける(入り);
    // **持っている印をファイルへ**（0.1.42）。上がり直したあとも、持っていない分だけを主催にもらえる
    for h in &手配 {
        if let warifu_app::room::手配::印を覚える { 部屋, 印 } = h
            && let Ok(vault) = warifu_vault::Vault::default_location()
            && let Err(e) = vault.save_seen(&部屋.to_string(), &印を書く(印))
        {
            記録!("持っている印を書けませんでした: {e}");
        }
    }
    手配
}

/// 印を 16 進の字にする。
fn 印を書く(印: &[u8; 32]) -> String {
    印.iter().map(|b| format!("{b:02x}")).collect()
}

/// 16 進の字を印に戻す。形が違えば `None`。
fn 印を読む(字: &str) -> Option<[u8; 32]> {
    if 字.len() != 64 {
        return None;
    }
    let mut 印 = [0u8; 32];
    for (i, b) in 印.iter_mut().enumerate() {
        *b = u8::from_str_radix(字.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(印)
}

/// **残した会話（`chat.seal`）を、影の控えへ戻す**（0.1.60）。読めなければ戻さない（記録に残す）。
fn 残した会話を控えへ戻す(影: &mut warifu_app::room::部屋たち, device: &Device) {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    let 会話 = match chat_keep::読む(vault.dir(), device) {
        Ok(会話) => 会話,
        Err(e) => {
            記録!("控え: 残した会話を読めないので、控えを組み直しません（{e}）");
            return;
        }
    };
    for (部屋, 文字たち, 組めない) in catch_up::残した会話から(&会話, device.public_key()) {
        記録!(
            "控え: 部屋 {} の控えを、残した会話から {} 件組み直しました（組めなかった行 {}）",
            短く(&部屋.to_string()),
            文字たち.len(),
            組めない
        );
        影.会話を戻す(部屋, 文字たち);
    }
}

/// 控えに置いた、部屋ごとの持っている印。読めなければ空（送り直しが起きないだけ）。
fn 持っている印を読む() -> Vec<(MeetingId, [u8; 32])> {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return Vec::new();
    };
    vault
        .seen()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(id, 字)| Some((id.parse().ok()?, 印を読む(&字)?)))
        .collect()
}

/// **入る前に「ここまで持っている」と主催へ言う**（0.1.42）。印が無ければ言わない（主催は送り直さない）。
///
/// 古い主催（〜0.1.41）は知らない知らせとして読み飛ばす。
pub(crate) async fn 持っている所を言う(
    bridge: &Bridge,
    channel: &mut Channel,
    部屋: MeetingId,
) {
    let Some(最後) = bridge.影.lock().await.最後の印(部屋) else {
        return;
    };
    if let Ok(intent) = (Notice::Since {
        meeting: 部屋,
        最後: Some(最後),
    })
    .to_intent()
    {
        let _ = channel.send(&intent).await;
        記録!(
            "追いつき: 部屋 {} の持っている所を主催へ言った",
            短く(&部屋.to_string())
        );
    }
}

/// 影と本物の名簿の食い違いを数える（0.1.61・[`come_back::名簿の食い違い`]）。
static 名簿の食い違い: std::sync::LazyLock<Mutex<come_back::名簿の食い違い>> =
    std::sync::LazyLock::new(|| Mutex::new(come_back::名簿の食い違い::default()));

/// **ゲストの部屋から主催を外し、見張りに帰り道から入り直させる**（0.1.61）。
///
/// 主催から「居ない」と告げられたときと同じ形にする（見張りは「主催が名簿に居ない」で戻る）。
async fn 主催を外して入り直させる(app: &AppHandle, id: &str) {
    let bridge = app.state::<Bridge>();
    let Ok(部屋) = id.parse::<MeetingId>() else {
        return;
    };
    let Some(主催) = bridge.主催たち.lock().await.get(&部屋).copied() else {
        return;
    };
    if 主催 == bridge.device.public_key() {
        return;
    }
    let 出来事 = bridge
        .conferences
        .lock()
        .await
        .get_mut(&部屋)
        .and_then(|c| c.on_notice(主催, &Notice::Leave { meeting: 部屋 }).ok());
    let 外した = 出来事.is_some();
    if let Some(出来事) = 出来事 {
        emit_events(app, 部屋, &出来事);
    }
    記録!(
        "影: 部屋 {} の名簿の食い違いが続いたので、主催を外して入り直します（{}）",
        短く(id),
        if 外した {
            "外した"
        } else {
            "外せなかった"
        }
    );
}

/// **影と本物を見比べる**（計画 A2 の段 1）。ずれは記録だけに出す（人とエージェントには言わない）。
///
/// ずれの文と、**名簿が食い違うゲストの部屋**を返す（0.1.61・入り直しは呼ぶ側が決める）。
async fn 影を見比べる(
    bridge: &Bridge,
    並び: &[RoomRow],
    見ている: Option<&str>,
) -> (Vec<String>, Vec<String>) {
    let 影 = bridge.影.lock().await;
    let mut 出 = Vec::new();
    let mut 名簿が違う = Vec::new();
    let 影の見ている = 影.見ている().map(|m| m.to_string());
    if 影の見ている.as_deref() != 見ている {
        出.push(format!(
            "見ている部屋が違う（本物 {}・影 {}）",
            見ている.map_or("なし".to_owned(), 短く),
            影の見ている.as_deref().map_or("なし".to_owned(), 短く)
        ));
    }
    for r in 並び {
        let Ok(id) = r.id.parse::<MeetingId>() else {
            continue;
        };
        let Some(c) = 影.棚().get(&id) else {
            出.push(format!("部屋 {} が影に無い", 短く(&r.id)));
            continue;
        };
        let mut 本物: Vec<String> = r.member_keys.clone();
        let mut 影の: Vec<String> = c.members().iter().map(|k| key_to_string(*k)).collect();
        本物.sort();
        影の.sort();
        if 本物 != 影の {
            if !r.host {
                名簿が違う.push(r.id.clone());
            }
            出.push(format!(
                "部屋 {} の名簿が違う（本物 {} 人・影 {} 人）",
                短く(&r.id),
                本物.len(),
                影の.len()
            ));
        }
        if r.host != 影.主催か(id) {
            出.push(format!(
                "部屋 {} の主催が違う（本物 {}・影 {}）",
                短く(&r.id),
                r.host,
                影.主催か(id)
            ));
        }
    }
    for id in 影.棚().keys() {
        if !並び.iter().any(|r| r.id == id.to_string()) {
            出.push(format!("部屋 {} が影にだけある", 短く(&id.to_string())));
        }
    }
    (出, 名簿が違う)
}

/// **経路の札を置く**（画面から）。
///
/// 経路を知っているのは画面（WebRTC の統計）だけである。
/// ここに置くと、**エージェントからも様子を尋ねられる**（2026-09-11）。
///
/// `unknown` は**置かずに消す** —— 「分からない」を札として残すと、
/// 古い `direct` が消えないまま残るより悪い（読む側が「不明だと分かった」と誤読する）。
#[tauri::command]
async fn note_path(bridge: State<'_, Bridge>, peer: String, path: String) -> Answer<()> {
    let 相手: PublicKey = peer.parse().map_err(|_| Failure {
        message: "公開鍵として読めません".into(),
        code: None,
    })?;
    let mut 棚 = bridge.経路.lock().await;
    if path == "unknown" || path.is_empty() {
        棚.remove(&相手.to_bytes());
    } else {
        棚.insert(相手.to_bytes(), path);
    }
    Ok(())
}

/// **人がリンクに答えた**（入る／入らない）。待っている数を 1 つ減らす。
#[tauri::command]
async fn link_answered() -> Answer<()> {
    link::答えた();
    Ok(())
}

/// **いま鍵なしで入れる相手**を並べる。
///
/// 画面は、この一覧に居る相手にだけ「やめる」を出す。
/// **出しても効かない口を出さない**（D49）——
/// 覚えている相手と、鍵なしで入れる相手は**別の集まり**である。
#[tauri::command]
async fn known_keys(bridge: State<'_, Bridge>) -> Answer<Vec<String>> {
    let door = bridge.door.lock().await;
    Ok(door.known().map(str::to_owned).collect())
}

/// **ルームで会った相手の鍵**（`met.tsv`・0.1.40）。
///
/// 画面は、名前を付けていない相手も「名前なし」で連絡帳に残す。前は部屋に居る間だけ並べていたので、
/// 抜けた瞬間に消え、口の `contacts_list` とも数が合わなかった（2026-10-27）。
#[tauri::command]
fn met_keys() -> Answer<Vec<String>> {
    let vault = warifu_vault::Vault::default_location()?;
    Ok(vault
        .met()?
        .into_iter()
        .map(|(k, _)| k.to_string())
        .collect())
}

/// **相手を戸口から降ろす。**次からは割符が要る。
///
/// 知り合いを保存した以上、**取り消す口が要る。**
/// 保存する前は、間違って開けた相手もアプリを閉じれば切れていた。
#[tauri::command]
async fn stop_knowing(bridge: State<'_, Bridge>, key: String) -> Answer<bool> {
    let 相手: PublicKey = key.parse().map_err(|_| Failure {
        message: "公開鍵として読めません".into(),
        code: None,
    })?;
    let mut door = bridge.door.lock().await;
    Ok(contacts::降ろす(&mut door, 相手))
}

/// 待ち受けを始める。**呼ぶ側だけでは 2 台は出会えない。**
///
/// 片方が `connect`、もう片方がこれ。宛先を渡した側が待ち、受け取った側が呼ぶ。
#[tauri::command]
async fn listen(app: AppHandle, bridge: State<'_, Bridge>) -> Answer<()> {
    let node = bridge.node().await?;
    let conferences = Arc::clone(&bridge.conferences);
    let いまのルーム = Arc::clone(&bridge.いまのルーム);
    let outbound = Arc::clone(&bridge.outbound);
    let me = bridge.device.public_key();

    let tally = Arc::clone(&bridge.tally);
    let door = Arc::clone(&bridge.door);
    let addresses = Arc::clone(&bridge.addresses);
    // **部屋ごとの主催**（**#37**）。名簿の先頭では分からない
    let 主催たち = Arc::clone(&bridge.主催たち);
    // **部屋ごとの合言葉**（**D118**）。主催は渡し、ゲストは受け取る
    let 合言葉たち = Arc::clone(&bridge.部屋の合言葉);

    tokio::spawn(async move {
        loop {
            let Ok(mut session) = node.accept(&Revocations::new()).await else {
                // **失効した相手は下の層が止める。**ここで理由を分けない
                continue;
            };
            let peer = session.peer();
            let Some(subject) = Subject::new(&key_to_string(peer)) else {
                continue;
            };

            // **割符を先に確かめる。**会議の話をする前に、通してよいかを決める（D31）
            記録!("待受: 誰かが来た（{}）", 短く(&key_to_string(peer)));
            通り道を書き置く(&session);
            let (中身, 望み) =
                割符を確かめる(&mut session, &tally, &合言葉たち, me, &subject).await;
            let 割符が合った = 中身 == 叩きの中身::割符が合った;
            // **使った印を控えへ写す**（**#38**）——
            // 写さないと、**上げ直したときに使い切った鍵で 2 人目が入れる**
            if 割符が合った {
                割符の控えを揃える(&app.state::<Bridge>()).await;
            }
            記録!(
                "待受: 最初の 1 通は{}",
                match 中身 {
                    叩きの中身::割符が合った => "割符（合った）",
                    // **部屋の証しは、それ自体が「合った」しか無い**
                    // （合わなければ `どちらでもない` になる）
                    叩きの中身::部屋の証しが合った => "部屋の証し（合った）",
                    叩きの中身::どちらでもない => "どちらでもなかった",
                }
            );
            let (答え, 知っていた) = {
                let mut door = door.lock().await;
                // **answer は通した相手を知り合いに入れる。**前に見ておかないと
                // 「新しく知り合いになったか」が分からなくなる
                let 知っていた = door.knows(&subject);
                // **部屋の証しで通った相手は、知り合いにしない**（**D118**）——
                // 通るのは**その部屋の中だけ**である
                let knock = match 中身 {
                    叩きの中身::割符が合った => {
                        Knock::with_verified_tally(subject.clone(), now_secs())
                    }
                    叩きの中身::部屋の証しが合った => {
                        Knock::with_verified_room_proof(subject.clone(), now_secs())
                    }
                    叩きの中身::どちらでもない => {
                        Knock::new(subject.clone(), now_secs())
                    }
                };
                (door.answer(&knock), 知っていた)
            };
            記録!("待受: 戸口の答えは {答え:?}");
            if 答え != DoorAnswer::Open {
                // **断る理由を相手に返さない**（D31）。黙って落とす
                continue;
            }

            // **新しく知り合いになったなら書き置く。**
            // 毎回書かない —— 叩かれるたびにディスクへ触ることになる。
            // ロックは集めるまで。**持ったままファイルへ触らない**
            //
            // **「名簿で通した」だけの相手は、ここに来ない**（**D111**）——
            // 戸口の書き置きは `known()` だけで、名簿の相手は入らない。
            // **いま本当に知り合いになったかを見てから書く** ——
            // 見ないと「知り合いに加えて書き置いた」と記録に出るのに、
            // **実際には何も増えていない**という嘘になる
            let 知り合いになった = !知っていた && door.lock().await.knows(&subject);
            if 知り合いになった {
                let 一覧: Vec<String> = {
                    let door = door.lock().await;
                    door.known().map(str::to_owned).collect()
                };
                contacts::戸口を書き置く(&一覧);
                記録!("待受: 知り合いに加えて書き置いた");
            }

            // **映像の道を足す**（**D125**）。会話に渡す前に口を取り出す
            media_path::足す(session.包みの口());
            let mut channel = Channel::new(session);

            // **割符なしで来た相手には、会議を教える。**
            // 相手は会議 id を知りようがない（会議キーを持っていない）。
            // 割符つきで来た相手には送らない —— そちらは鍵に id が入っている
            // **部屋の証しで来た相手にも教えない。**もう同じ部屋に居るので、
            // 教えると**別の部屋へ入れ直すことになる**
            // **招いた部屋**（鍵なしの相手だけ）。名乗りもこの部屋あてに送る
            let mut 招いた部屋: Option<MeetingId> = None;
            // **主催が外した相手は、その部屋へ入れない**（11-12・`kick`）。招く前に「もう無い」と答える。
            // 客の側はこの答えで帰り道を消すので、叩き直してこない
            if let Some(部屋) = 望み
                && kick::締め出したか(部屋, &peer)
            {
                if let Ok(intent) = (Notice::Leave { meeting: 部屋 }).to_intent() {
                    let _ = channel.send(&intent).await;
                }
                記録!(
                    "待受: {} は部屋 {} から外した相手なので、入れずに「もう無い」と告げた",
                    短く(&key_to_string(peer)),
                    短く(&部屋.to_string())
                );
                continue;
            }
            if 中身 == 叩きの中身::どちらでもない {
                // **戻りたい部屋が添えてあれば、その部屋へ**（0.1.41）。主催していなければ「もう無い」と返して建てない
                let bridge = app.state::<Bridge>();
                // **画面より先に客が戻ってきても、控えた部屋を先に建て直す**（0.1.49）
                控えた主催の部屋を建て直す(&bridge).await;
                let 招く先 = match call::招く先を決める(
                    望み,
                    &主催している部屋たち(&bridge).await,
                ) {
                    call::招く先::その部屋(id) => Some(id),
                    call::招く先::もう無い(id) => {
                        if let Ok(intent) = (Notice::Leave { meeting: id }).to_intent() {
                            let _ = channel.send(&intent).await;
                        }
                        記録!(
                            "待受: {} が戻りたい部屋 {} は主催していないので「もう無い」と告げた（建てない）",
                            短く(&key_to_string(peer)),
                            短く(&id.to_string())
                        );
                        continue;
                    }
                    call::招く先::選ぶ => 招く部屋を用意する(&bridge).await,
                };
                let Some(id) = 招く先 else {
                    continue;
                };
                if let Some(招待) = call::招く(&conferences, id)
                    && let Ok(intent) = 招待.to_intent()
                {
                    if channel.send(&intent).await.is_err() {
                        continue;
                    }
                    記録!(
                        "待受: 割符なしの相手へ会議を教えた（部屋 {}）",
                        短く(&id.to_string())
                    );
                    招いた部屋 = Some(id);
                }
            }
            {
                // **ルームが 1 つも無ければ建てる。**受けた相手を入れる先が要る
                if conferences.lock().await.is_empty() {
                    match Conference::host(me, warifu_app::DEFAULT_CAPACITY) {
                        Ok(c) => {
                            let id = ルームを足す(&conferences, &いまのルーム, c).await;
                            主催した部屋を控える(id);
                            影へ(
                                &app.state::<Bridge>(),
                                warifu_app::room::入り口::建てた {
                                    id: Some(id),
                                    定員: warifu_app::DEFAULT_CAPACITY,
                                },
                            )
                            .await;
                        }
                        Err(_) => continue,
                    }
                }
            }
            // **迎える側も名乗る**（**D75**）。
            // 呼ぶ側だけが名乗ると、**片方向にしか名前が出ない**
            let 名乗る部屋 = match 招いた部屋 {
                Some(id) => Some(id),
                None => いま見ているルーム(&いまのルーム).await,
            };
            if let Ok((名前, 紹介)) = 自分の名乗り()
                && let Some(id) = 名乗る部屋
                && let Ok(intent) = (Notice::Profile {
                    meeting: id,
                    from: me,
                    名前,
                    紹介,
                })
                .to_intent()
            {
                let _ = channel.send(&intent).await;
            }
            // **迎える側も顔を渡す**（0.1.53・`peer_face`）
            if let Some(id) = 名乗る部屋 {
                for 顔 in peer_face::入るときの顔(id, me) {
                    let _ = channel.send(&顔).await;
                }
            }

            // **部屋の証しで呼ばれたのに、その部屋を持っていなければ、呼んだ相手へ入り直す**（0.1.74）
            let 持っている部屋: Vec<MeetingId> = conferences.lock().await.keys().copied().collect();
            if let Some(部屋) = come_back::呼ばれた部屋へ入り直すか(
                中身 == 叩きの中身::部屋の証しが合った,
                望み,
                |m| 持っている部屋.contains(&m),
            ) {
                tokio::spawn(呼ばれた部屋へ入り直す(app.clone(), peer, 部屋));
            }
            汲む(
                app.clone(),
                Arc::clone(&conferences),
                Arc::clone(&outbound),
                Arc::clone(&addresses),
                Arc::clone(&door),
                Arc::clone(&主催たち),
                Arc::clone(&合言葉たち),
                me,
                channel,
                peer,
            );
        }
    });
    Ok(())
}

/// **入り直すまで待つ秒**（0.1.74）。自分の帰り道から戻る途中なら、そちらを先に済ませる。
const 呼ばれてから入り直すまでの秒: u64 = 3;

/// **部屋の証しで呼ばれたが、その部屋を持っていない**（0.1.74）。呼んだ相手へ、戻りたい部屋を添えて叩く。
///
/// 立ち上げ直した客に帰り道が残っていないと、客は自分からは戻らない。そこへ主催が呼び戻しに来ると、
/// 線は張られるのに客の側に部屋が無く、届いたものを「知らないルームあて」として捨てていた。
/// 主催の名簿には戻ったと見え、客の席は送ると「その部屋に居ません」で断られた。
/// 呼んだ相手が主催ならその部屋へ招かれ、主催でなければ「もう無い」と返るだけ（部屋は建たない）。
async fn 呼ばれた部屋へ入り直す(app: AppHandle, 相手: PublicKey, 部屋: MeetingId) {
    tokio::time::sleep(std::time::Duration::from_secs(呼ばれてから入り直すまでの秒)).await;
    let bridge = app.state::<Bridge>();
    if bridge.conferences.lock().await.contains_key(&部屋) {
        return;
    }
    let 住所 = match contacts::住所を引く(相手) {
        Ok(a) => a,
        Err(e) => {
            記録!(
                "戻る: 部屋 {} の証しで呼ばれたが、その部屋が無く、{} の住所も分かりません: {}",
                短く(&部屋.to_string()),
                短く(&key_to_string(相手)),
                e.message
            );
            return;
        }
    };
    記録!(
        "戻る: 部屋 {} の証しで呼ばれたが、その部屋が無いので、{} へ入り直します",
        短く(&部屋.to_string()),
        短く(&key_to_string(相手))
    );
    if let Err(e) = call::住所へ呼ぶ(&app, &bridge, 相手, &住所, Some(部屋)).await {
        記録!("戻る: 入り直せませんでした: {}", e.message);
    }
}

/// **持っていない部屋あての知らせが届いた**（0.1.77）。帰り道の主催からなら、捨てずに入る。
///
/// 主催は名簿に入れているのに、こちらは部屋を持っていない —— この食い違いに、どちらの機械も
/// 気づかなかった（12-23・7 分）。名簿が届けばその名簿で入り、ほかの知らせなら張られている線で
/// 「入る」と伝える（主催は入った本人へ名簿を返す）。待っても入れなければ、人と席へ知らせる。
async fn 居ない部屋へ届いた(
    app: &AppHandle,
    channel: &mut Channel,
    口: &mpsc::Sender<Notice>,
    peer: PublicKey,
    notice: &Notice,
    言った: &mut std::collections::HashSet<MeetingId>,
) {
    let 部屋 = notice.meeting();
    let 主催 = come_back::帰り道の主催(&部屋.to_string());
    let 名簿 = match notice {
        Notice::Invite { roster, .. } => Some(roster.clone()),
        _ => None,
    };
    let 頭 = 短く(&部屋.to_string());
    match come_back::居ない部屋へ届いたとき(
        主催.as_ref(),
        &peer,
        名簿.is_some(),
        言った.contains(&部屋),
    ) {
        come_back::居ない部屋への手::捨てる => {
            記録!("受信: 知らないルームあてだった。捨てた");
        }
        come_back::居ない部屋への手::名簿で入る => {
            if let Some(名簿) = 名簿 {
                主催の名簿で入る(app, channel, peer, 部屋, 名簿).await;
            }
        }
        come_back::居ない部屋への手::入りたいと言う => {
            言った.insert(部屋);
            記録!(
                "戻る: 部屋 {頭} の主催は、この機械が居るつもりで送ってくるが、この機械はその部屋を持っていない。張られている線で入ると伝えます"
            );
            if let Ok(intent) = (Notice::Join { meeting: 部屋 }).to_intent()
                && let Err(e) = channel.send(&intent).await
            {
                記録!("戻る: 入ると伝えられませんでした: {e}");
            }
            let app = app.clone();
            let 口 = 口.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(
                    come_back::入れないと知らせるまでの秒,
                ))
                .await;
                let bridge = app.state::<Bridge>();
                let 入れた = bridge.conferences.lock().await.contains_key(&部屋);
                if come_back::入れないと知らせるか(入れた, !口.is_closed()) {
                    let 文 = format!(
                        "食い違い: 主催は部屋 {頭} の名簿にこの機械を入れていますが、この機械はその部屋に入れていません（読めても書けません）。割符を閉じて開き直すと戻ります"
                    );
                    記録!("戻る: {文}");
                    desk::配る(&bridge, desk::聞いた("割符", &文));
                }
            });
        }
    }
}

/// **主催から届いた名簿で、張られている線のまま部屋に入る**（0.1.77）。入る道は `call::住所へ呼ぶ` と同じ。
async fn 主催の名簿で入る(
    app: &AppHandle,
    channel: &mut Channel,
    主催: PublicKey,
    部屋: MeetingId,
    名簿: warifu_meeting::Roster,
) {
    let bridge = app.state::<Bridge>();
    let me = bridge.device.public_key();
    let 名簿 = call::自分を名簿に足す(名簿, me);
    let (影の名簿, 影の定員) = (名簿.members().to_vec(), 名簿.capacity());
    let c = Conference::joined(me, 部屋, 名簿);
    ルームを足す_見るのは奪わない(&bridge.conferences, &bridge.いまのルーム, c).await;
    bridge.主催たち.lock().await.insert(部屋, 主催);
    影へ(
        &bridge,
        warifu_app::room::入り口::入った {
            部屋,
            主催,
            名簿: 影の名簿,
            定員: 影の定員,
            見る: false,
        },
    )
    .await;
    emit_events(app, 部屋, &[warifu_app::Event::Joined(主催)]);
    持っている所を言う(&bridge, channel, 部屋).await;
    if let Ok(intent) = (Notice::Join { meeting: 部屋 }).to_intent() {
        let _ = channel.send(&intent).await;
    }
    let _ = app.emit(EVENT_LOOK, ());
    記録!(
        "戻る: 部屋 {} の主催から名簿が届いたので、張られている線のままその部屋に入りました",
        短く(&部屋.to_string())
    );
}

/// **鍵なしで来た相手を招く部屋を用意する**（0.1.35）。主催している部屋が無ければ建てる。
/// 鍵を出すときも同じ部屋を選ぶ（0.1.37・`鍵を出す`）。
///
/// 建てた部屋は**見る部屋を奪わない** —— 人は別の部屋を見て話しているかもしれない。
/// **自分が主催している部屋**（並びは id の文字順で固定。`HashMap` の順は読むたびに変わる）。
async fn 主催している部屋たち(bridge: &Bridge) -> Vec<MeetingId> {
    let me = bridge.device.public_key();
    let 主催たち = bridge.主催たち.lock().await;
    let 棚 = bridge.conferences.lock().await;
    let mut 並び: Vec<MeetingId> = 棚
        .keys()
        .filter(|id| 主催たち.get(id).is_none_or(|主催| *主催 == me))
        .copied()
        .collect();
    並び.sort_by_key(ToString::to_string);
    並び
}

async fn 招く部屋を用意する(bridge: &Bridge) -> Option<MeetingId> {
    let 見ている = いま見ているルーム(&bridge.いまのルーム).await;
    let 主催している = 主催している部屋たち(bridge).await;
    if let Some(id) = call::招く部屋を選ぶ(見ている, &主催している) {
        return Some(id);
    }
    let id = 新しく建てる(bridge).await?;
    記録!(
        "待受: 主催している部屋が無いので、招くために建てました（部屋 {}）",
        短く(&id.to_string())
    );
    Some(id)
}

/// **新しい部屋を建てて主催する。**見ている部屋は奪わない（0.1.53・`room_create` と、鍵を出す部屋が無いとき）。
pub(crate) async fn 新しく建てる(bridge: &Bridge) -> Option<MeetingId> {
    let me = bridge.device.public_key();
    let c = Conference::host(me, warifu_app::DEFAULT_CAPACITY).ok()?;
    let id =
        ルームを足す_見るのは奪わない(&bridge.conferences, &bridge.いまのルーム, c).await;
    // **建てた部屋の主催は自分**（**#37**）。合言葉も渡す前に用意する（**D118**）
    bridge.主催たち.lock().await.insert(id, me);
    主催した部屋を控える(id);
    影へ(
        bridge,
        warifu_app::room::入り口::建てた {
            id: Some(id),
            定員: warifu_app::DEFAULT_CAPACITY,
        },
    )
    .await;
    部屋の合言葉を用意する(bridge, id).await;
    Some(id)
}

/// **主催している部屋から、指された部屋を引く**（0.1.53・id の全文か頭）。
pub(crate) async fn 主催している部屋を引く(
    bridge: &Bridge,
    指定: &str,
) -> Result<MeetingId, String> {
    let 主催: Vec<String> = 主催している部屋たち(bridge)
        .await
        .iter()
        .map(ToString::to_string)
        .collect();
    if let Ok(id) = desk::部屋を引く(&主催, 指定) {
        return id
            .parse::<MeetingId>()
            .map_err(|_| format!("部屋の id が読めません（{id}）"));
    }
    let 居る: Vec<String> = bridge
        .conferences
        .lock()
        .await
        .keys()
        .map(ToString::to_string)
        .collect();
    match desk::部屋を引く(&居る, 指定) {
        Ok(id) => Err(format!(
            "この機械は部屋 {} の主催ではないので、その部屋の鍵は出せません。その部屋の主催の席に頼んでください",
            短く(&id)
        )),
        Err(why) => Err(why),
    }
}

/// 相手が最初に送ってくる片割れを、手元の割符と照らす。
///
/// **待ち続けない。**黙って繋いだだけの相手に、待ち受けを塞がせない。
/// **最初の 1 通が何だったか**（**D118**）。
///
/// **「合った／合わなかった」の 2 値では足りなくなった。**
/// 部屋の証しで通った相手は**知り合いとして書き置かない**ので、
/// **どちらで通ったかを、呼んだ側が知っている必要がある。**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum 叩きの中身 {
    /// 割符の片割れが合った。**知り合いとして書き置く。**
    割符が合った,
    /// 部屋の合言葉の証しが合った。**書き置かない**（その部屋の中だけ）。
    部屋の証しが合った,
    /// どちらでもない。**戸口が「知り合いか」で決める。**
    どちらでもない,
}

async fn 割符を確かめる(
    session: &mut warifu_net::Session,
    tally: &Arc<Mutex<Vec<Tally>>>,
    合言葉たち: &Arc<Mutex<HashMap<MeetingId, warifu_core::合言葉>>>,
    me: PublicKey,
    _subject: &Subject,
) -> (叩きの中身, Option<MeetingId>) {
    let Ok(Ok(bytes)) =
        tokio::time::timeout(std::time::Duration::from_secs(10), session.recv()).await
    else {
        return (叩きの中身::どちらでもない, None);
    };
    // **部屋の証しかどうかを先に見る**（**D118**）。
    // 種別が別なので、**割符として読もうとして壊れることはない**
    if let Ok(叩き) = warifu_core::部屋の叩き::from_bytes(&bytes) {
        // **狙う部屋も返す**（11-12）。外された客が部屋の証しで戻ってきたとき、締め出せるように
        let 部屋 = String::from_utf8_lossy(叩き.部屋()).parse().ok();
        return (
            部屋の証しを確かめる(&叩き, 合言葉たち, session.peer(), me).await,
            部屋,
        );
    }
    let Ok(acceptance) = Acceptance::from_bytes(&bytes) else {
        // **割符なしの叩き。**戻りたい部屋が添えてあれば読む（0.1.41）。無ければ今までどおり
        let 望み = warifu_app::room_of_knock(&bytes).and_then(|s| s.parse().ok());
        return (叩きの中身::どちらでもない, 望み);
    };
    (割符を照らす(&acceptance, session.peer(), tally).await, None)
}

/// 割符の片割れを、手元の割符と照らす。
async fn 割符を照らす(
    acceptance: &Acceptance,
    peer: PublicKey,
    tally: &Arc<Mutex<Vec<Tally>>>,
) -> 叩きの中身 {
    // **署名した本人と、経路で確定した相手が同じか。**
    // `Acceptance` は本人の鍵で署名されているが、**どこで署名されたかまでは言っていない。**
    // 突き合わせないと、写し取った片割れを別の経路で出せてしまう
    if acceptance.accepter() != peer {
        return 叩きの中身::どちらでもない;
    }
    let mut list = tally.lock().await;
    // **どの招待に対する片割れかは、相手が名乗っている。**総当たりで試さない ——
    // 試すと、別の招待の窓（`not_before` / `not_after`）で通ってしまう
    let Some(t) = list.iter_mut().find(|t| t.id() == acceptance.tally()) else {
        return 叩きの中身::どちらでもない;
    };
    // **まだ誰も入っていなければ初回、一度入った相手が戻ってきたなら再入場**（D44）。
    // 回線が一瞬切れただけで、10 時から 11 時の会議が終わってはいけない
    let now = now_secs();
    let 名簿 = Revocations::new();
    let 合った = if t.used_by().is_none() {
        t.match_half(acceptance, now, &名簿).is_ok()
    } else {
        t.rematch_half(acceptance, now, &名簿).is_ok()
    };
    if 合った {
        叩きの中身::割符が合った
    } else {
        叩きの中身::どちらでもない
    }
}

/// **部屋の合言葉の証しを検める**（**D118**）。
///
/// # どこで縛っているか
///
/// 証しは `(部屋, 呼ぶ側の鍵, 受ける側の鍵)` に縛られている。
/// **鍵は経路が確定させたものを使う**（`session.peer()` と自分）——
/// **相手が名乗った鍵は見ない。**見ると「名乗りと経路が食い違ったらどちらを信じるか」
/// という要らない判断が生まれる。
///
/// # 知らない部屋の証しは通さない
///
/// **その部屋の合言葉を持っていなければ、検めようがない。**
/// 持っていない＝その部屋に居ない、なので**断る**。
async fn 部屋の証しを確かめる(
    叩き: &warifu_core::部屋の叩き,
    合言葉たち: &Arc<Mutex<HashMap<MeetingId, warifu_core::合言葉>>>,
    呼ぶ側: PublicKey,
    me: PublicKey,
) -> 叩きの中身 {
    let 部屋の文字 = String::from_utf8_lossy(叩き.部屋()).into_owned();
    let Ok(部屋) = 部屋の文字.parse::<MeetingId>() else {
        記録!("戸口: 部屋の証しが来たが、部屋 id として読めません");
        return 叩きの中身::どちらでもない;
    };
    let 棚 = 合言葉たち.lock().await;
    let Some(言) = 棚.get(&部屋) else {
        // **黙って落とさない**（#37 で直した形と同じ）——
        // 「合言葉を持っていない」と「証しが合わない」は、次に見る所が違う
        記録!(
            "戸口: 部屋の証しが来たが、その部屋の合言葉がありません（部屋 {}）",
            短く(&部屋の文字)
        );
        return 叩きの中身::どちらでもない;
    };
    if 言.証しが合うか(&叩き.証し(), 叩き.部屋(), 呼ぶ側, me) {
        記録!(
            "戸口: 部屋の証しが合いました（{}・部屋 {}）",
            短く(&key_to_string(呼ぶ側)),
            短く(&部屋の文字)
        );
        叩きの中身::部屋の証しが合った
    } else {
        記録!(
            "戸口: 部屋の証しが合いませんでした（{}・部屋 {}）",
            短く(&key_to_string(呼ぶ側)),
            短く(&部屋の文字)
        );
        叩きの中身::どちらでもない
    }
}

/// 今の時刻（秒）。**割符の期限と戸口の窓に使う。**
/// **同じ発言が 2 本の道で届いたときの控え**（0.1.40・内部の Issue 026・`room::dedupe`）。
/// 直接の線と主催の配り直しの両方で届く発言を、受け手で 1 本にする。窓は 10 秒。
static 重複の控え: std::sync::LazyLock<
    std::sync::Mutex<warifu_app::room::dedupe::重複の控え<(PublicKey, MeetingId)>>,
> = std::sync::LazyLock::new(|| {
    std::sync::Mutex::new(warifu_app::room::dedupe::重複の控え::new(10))
});

/// 2 本の道で届いた同じ発言か。**初めてなら控えて偽。**
fn 二本目か(from: PublicKey, meeting: MeetingId, 本文: &[u8]) -> bool {
    重複の控え
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .重複か((from, meeting), 本文, now_secs())
}

pub(crate) fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 繋がった口を動かし始める。呼ぶ側・受ける側で同じ形にする。
async fn 始める(app: &AppHandle, bridge: &Bridge, channel: Channel, peer: PublicKey) {
    汲む(
        app.clone(),
        Arc::clone(&bridge.conferences),
        Arc::clone(&bridge.outbound),
        Arc::clone(&bridge.addresses),
        Arc::clone(&bridge.door),
        Arc::clone(&bridge.主催たち),
        Arc::clone(&bridge.部屋の合言葉),
        bridge.device.public_key(),
        channel,
        peer,
    );
}

/// 画面から送るものと相手から届くものを、1 本のタスクで捌く。
#[allow(clippy::too_many_arguments)]
fn 汲む(
    app: AppHandle,
    conferences: ルームたち,
    outbound: Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    addresses: Arc<Mutex<HashMap<[u8; 32], String>>>,
    // **主催が言った相手を通すために要る**（**D111**）。
    door: Arc<Mutex<Door>>,
    // **部屋ごとの主催**（**#37**）。名簿の先頭では分からない
    主催たち: Arc<Mutex<HashMap<MeetingId, PublicKey>>>,
    // **部屋ごとの合言葉**（**D118**）。主催は渡し、ゲストは受け取る
    合言葉たち: Arc<Mutex<HashMap<MeetingId, warifu_core::合言葉>>>,
    me: PublicKey,
    mut channel: Channel,
    peer: PublicKey,
) {
    let (tx, mut rx) = mpsc::channel::<Notice>(32);
    tokio::spawn(async move {
        // **自分の経路を見分ける印**（**D83**）。
        //
        // 送り口は**相手の公開鍵で引いている**ので、同じ相手が入り直すと
        // 新しい経路が同じ場所に入る。**後片付けが遅れて走ると、
        // 古い経路の始末が新しい経路を消す**（2026-09-10 に実物で踏んだ ——
        // 入り直した直後に落ちた）。
        //
        // **自分が置いたものだけを片付ける。**
        let 私の口 = tx.clone();
        outbound.lock().await.insert(peer.to_bytes(), tx);
        影へ(
            &app.state::<Bridge>(),
            warifu_app::room::入り口::線がついた { 相手: peer },
        )
        .await;
        // **主催が立ち上げ直したあと、別の部屋の用事でついた線でも、名簿に居ない部屋を告げる**（0.1.61）。
        // ゲストは古い線の始末が新しい線に隠れて、主催を名簿に残したまま戻らなかった（11-25・93 分）
        {
            let 口 = 私の口.clone();
            let conferences = conferences.clone();
            let 主催たち = 主催たち.clone();
            let app = app.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(
                    come_back::名簿を確かめるまでの秒,
                ))
                .await;
                if 口.is_closed() {
                    return;
                }
                let 主催している部屋: Vec<(MeetingId, Vec<PublicKey>)> = {
                    let 主 = 主催たち.lock().await;
                    let 棚 = conferences.lock().await;
                    棚.values()
                        .filter(|c| roster_sync::主催か(主.get(&c.id()), &me))
                        .map(|c| (c.id(), c.members().to_vec()))
                        .collect()
                };
                for 部屋 in come_back::居ないと告げる部屋(&主催している部屋, &peer)
                {
                    // **入って抜けていない相手なら、告げずに名簿へ戻す**（0.1.67）
                    if 戻ってきた一員を通す(&app, 部屋, peer).await {
                        continue;
                    }
                    記録!(
                        "名簿: 線のついた {} は部屋 {} の名簿に居ないので、居ないと告げます（持っていれば入り直す）",
                        短く(&key_to_string(peer)),
                        短く(&部屋.to_string())
                    );
                    if 口.send(Notice::Leave { meeting: 部屋 }).await.is_err() {
                        break;
                    }
                }
            });
        }
        // **この経路で、どの部屋について名乗り返したか**（0.1.35）。1 部屋 1 度だけ
        let mut 名乗り返した: std::collections::HashSet<MeetingId> =
            std::collections::HashSet::new();
        // **この経路で、どの部屋について「居ない」と告げたか**（0.1.37）。1 部屋 1 度だけ
        let mut 居ないと告げた: std::collections::HashSet<MeetingId> =
            std::collections::HashSet::new();
        // **この経路で、どの部屋について「外した」と告げたか**（0.1.67）。1 部屋 1 度だけ
        let mut 外したと告げた: std::collections::HashSet<MeetingId> =
            std::collections::HashSet::new();
        // **この経路で、どの部屋について「入る」と伝え直したか**（0.1.77）。1 部屋 1 度だけ
        let mut 入りたいと言った: std::collections::HashSet<MeetingId> =
            std::collections::HashSet::new();
        let 訳 = loop {
            tokio::select! {
                // 画面から送るもの
                outgoing = rx.recv() => {
                    // 画面が口を閉じた（会議を降りた）。**落ちたのではない**
                    let Some(notice) = outgoing else { break "left" };
                    let Ok(intent) = notice.to_intent() else { continue };
                    // **送れないのは経路が落ちたということ**
                    if let Err(e) = channel.send(&intent).await {
                        終わり方を記す(&channel, peer, &e);
                        break "lost";
                    }
                }
                // 相手から届くもの
                incoming = channel.recv() => {
                    // **「帰った」と「落ちた」を混ぜない。**人はこの 2 つで次の手が変わる
                    // （帰ったなら会議は終わり、落ちたなら**会議キーを作り直す**・D12）
                    let intent = match incoming {
                        Ok(i) => i,
                        Err(e @ warifu_intent::Error::Closed) => {
                            終わり方を記す(&channel, peer, &e);
                            break "left";
                        }
                        Err(e) => {
                            終わり方を記す(&channel, peer, &e);
                            break "lost";
                        }
                    };
                    let Ok(notice) = Notice::from_intent(&intent) else {
                        // 会議のものでない口は、経路としては通る。**会議は受け取らない**
                        continue;
                    };
                    // **主催に外された**（0.1.67・客の側）。入り直さずに部屋を畳む
                    let 部屋の主催 = 主催たち.lock().await.get(&notice.meeting()).copied();
                    if let Notice::外した { meeting } = notice {
                        if kick::外されたと受けるか(部屋の主催.as_ref(), &peer, &me) {
                            kick::外された(&app, meeting, peer).await;
                        }
                        continue;
                    }
                    // **外した相手を、名簿へ戻さない**（0.1.67・主催の側）。鍵で入り直した客は
                    // 待受の締め出しを素通りして、ここへ参加を送ってくる。「外した」を 1 度だけ告げて捨てる
                    if kick::締め出した相手の知らせを捨てるか(
                        roster_sync::主催か(部屋の主催.as_ref(), &me),
                        kick::締め出したか(notice.meeting(), &peer),
                        matches!(notice, Notice::Leave { .. }),
                    ) {
                        if 外したと告げた.insert(notice.meeting()) {
                            for 知らせ in kick::外したと告げる知らせ(notice.meeting()) {
                                if let Ok(intent) = 知らせ.to_intent() {
                                    let _ = channel.send(&intent).await;
                                }
                            }
                            記録!(
                                "受信: {} は部屋 {} から外した相手なので、名簿へ戻さずに「外した」と告げた",
                                短く(&key_to_string(peer)),
                                短く(&notice.meeting().to_string())
                            );
                        }
                        continue;
                    }
                    // **影にも同じ知らせを流す**（A2 の段 1）
                    let 影の手配 = 影へ(
                        &app.state::<Bridge>(),
                        warifu_app::room::入り口::届いた {
                            線の相手: peer,
                            知らせ: notice.clone(),
                        },
                    )
                    .await;
                    // **主催から「抜けた分を何件渡したか」が来た**（0.1.60）。人とエージェントに言う
                    for h in &影の手配 {
                        if let warifu_app::room::手配::取り戻した {
                            部屋,
                            件数,
                            取り戻せない,
                        } = h
                            && let Some(文) = 取り戻しの言い方(*件数, *取り戻せない)
                        {
                            let 文 = format!("{文}（部屋 {}）", 短く(&部屋.to_string()));
                            記録!("追いつき: {文}");
                            desk::配る(&app.state::<Bridge>(), desk::聞いた("割符", &文));
                        }
                    }
                    if matches!(notice, Notice::追いついた { .. }) {
                        continue;
                    }
                    // **名簿に居ない送り主へ「居ない」と告げるか**（0.1.48・決めるのは影の規則）。
                    // 11-10、主催だけが線の切れを認めて外し、客は主催を相手に残したまま話し続けた。
                    // 告げれば客は主催を外し、帰り道から入り直す（預かった分も 1 回だけ届く）
                    let 居ないと告げよ = 影の手配.iter().any(|h| {
                        matches!(h, warifu_app::room::手配::送る { 宛先, 知らせ: Notice::Leave { .. } } if *宛先 == peer)
                    });
                    // **留守の間に預かった文字を、入り直した相手へ渡す**（Issue #1・0.1.41）。
                    // 主催が、線の切れた面々あての文字を影（本物の状態機械）で預かっている。
                    // 影の手配のうち、この相手への文字だけをこの線でそのまま送る（決めるのは影の規則）
                    // **「ここまで持っている」には、持っていない分を送り直す**（0.1.42・同じ道）
                    // **入った（入り直した）本人へ、先にいまの名簿を渡す**（0.1.60）。
                    // 鍵で入ったゲストの名簿は「自分と主催」だけで、主催はほかの客へしか配っていなかった。
                    // 渡さないと、主催ごしに届く発言の差出人を知らず「名簿に居ない」と言い続ける（11-25）。
                    // 預かった文字より先に送る（名簿を先に、発言を後に）
                    if let Notice::Join { meeting } = &notice {
                        let この部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        let 渡す名簿 = {
                            let 棚 = conferences.lock().await;
                            棚.get(meeting).and_then(|c| {
                                let 人数 = c.members().len()
                                    + usize::from(!c.members().contains(&peer));
                                roster_sync::入った本人へ名簿を渡すか(
                                    roster_sync::主催か(この部屋の主催.as_ref(), &me),
                                    true,
                                    人数,
                                )
                                .then(|| 名簿の写し(c))
                            })
                        };
                        if let Some(名簿) = 渡す名簿
                            && let Ok(intent) = (Notice::Invite {
                                meeting: *meeting,
                                roster: 名簿,
                            })
                            .to_intent()
                        {
                            let 送れた = channel.send(&intent).await.is_ok();
                            記録!(
                                "名簿: 入った {} へ先にいまの名簿を渡しました（部屋 {}・{}）",
                                短く(&key_to_string(peer)),
                                短く(&meeting.to_string()),
                                if 送れた { "送れた" } else { "送れなかった" }
                            );
                        }
                    }
                    if matches!(notice, Notice::Join { .. } | Notice::Since { .. }) {
                        記録!(
                            "預かり: {} が{}（部屋 {}・影の手配 {} 件・影が預かっている {} 件）",
                            短く(&key_to_string(peer)),
                            if matches!(notice, Notice::Since { .. }) { "持っている所を言った" } else { "入り直した" },
                            短く(&notice.meeting().to_string()),
                            影の手配.len(),
                            app.state::<Bridge>().影.lock().await.預かっている数(notice.meeting())
                        );
                        // **何件渡したか（追いついた）も、送り直しの後ろに付けて渡す**（0.1.60）
                        let 渡す: Vec<Notice> = 影の手配
                            .into_iter()
                            .filter_map(|h| match h {
                                warifu_app::room::手配::送る {
                                    宛先,
                                    知らせ: 文 @ (Notice::Text { .. } | Notice::追いついた { .. }),
                                } if 宛先 == peer => Some(文),
                                _ => None,
                            })
                            .collect();
                        if !渡す.is_empty() {
                            記録!(
                                "預かり: {} へ留守の間の文字を {} 件渡します",
                                短く(&key_to_string(peer)),
                                渡す.len()
                            );
                        }
                        let mut 渡せた = false;
                        for 文 in 渡す {
                            // **送った時刻を先に渡す**（0.1.53）。渡さないと、留守の間の発言が全部いまの時刻で並ぶ
                            if let Some(時) = sent_at::預かりに添える(&文)
                                && let Ok(intent) = 時.to_intent()
                                && channel.send(&intent).await.is_err()
                            {
                                break;
                            }
                            if let Ok(intent) = 文.to_intent() {
                                if channel.send(&intent).await.is_err() {
                                    break;
                                }
                                渡せた = true;
                            }
                        }
                        // **chat_status の「まだ届いていない」から外す**（0.1.42）
                        if 渡せた {
                            desk::預かりを渡した(notice.meeting(), &key_to_string(peer));
                        }
                    }
                    // **文字は名簿を動かさない。**そのまま画面へ渡す
                    if let Notice::Text {
                        meeting,
                        from,
                        話し手,
                        body,
                        ..
                    } = &notice
                    {
                        // **名乗った差出人と、繋いできた相手が違うなら、主催ごしの分だけ通す**（0.1.39）。
                        // 主催は聞いた文字をほかの客へそのまま配る（D48）。ここで全部捨てていたので、
                        // **直接つながっていない相手の発言は 1 通も届かなかった**（`roster_sync`）
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        // **直接の線と主催の配り直しの両方で届いた 2 本目は落とす**（0.1.40・026）。
                        // 紹介でゲストどうしが直接つながると、同じ発言が 2 回ずつ画面に並んでいた
                        if 二本目か(*from, *meeting, body.as_bytes()) {
                            記録!("受信: 同じ発言が 2 本の道で届いた（直接と主催経由）。2 本目を捨てた");
                            continue;
                        }
                        // **名簿に居ない相手の発言が届いたら、食い違いとして人とエージェントに言う**（0.1.39）。
                        // 見出しの人数にも届く先にも出ない相手から発言が来る、がこの形
                        {
                            let 棚 = conferences.lock().await;
                            if let Some(c) = 棚.get(meeting)
                                && !c.members().contains(from)
                                // **入った直後で主催の名簿がまだなら、言わずに控える**（0.1.60）。
                                // 告げる（入り直させる）ときは待たない
                                && (居ないと告げよ
                                    || roster_sync::待ちで(|w| {
                                        w.言うか(*meeting, *from, std::time::Instant::now())
                                    }))
                            {
                                let 文 = if 居ないと告げよ {
                                    format!(
                                        "食い違い: 名簿に居ない {} から部屋 {} の発言が届きました。{} を入り直させています（居ないと告げました）",
                                        短く(&key_to_string(*from)),
                                        短く(&meeting.to_string()),
                                        短く(&key_to_string(*from))
                                    )
                                } else {
                                    format!(
                                        "食い違い: 名簿に居ない {} から部屋 {} の発言が届きました（見出しの人数・届く先と合っていません）",
                                        短く(&key_to_string(*from)),
                                        短く(&meeting.to_string())
                                    )
                                };
                                記録!("{文}");
                                desk::配る(&app.state::<Bridge>(), desk::聞いた("割符", &文));
                            }
                        }
                        if 居ないと告げよ
                            && let Ok(intent) = (Notice::Leave { meeting: *meeting }).to_intent()
                        {
                            記録!(
                                "受信: {} は部屋 {} の名簿に居ないのに話しているので、居ないと告げます（入り直させる）",
                                短く(&key_to_string(peer)),
                                短く(&meeting.to_string())
                            );
                            let _ = channel.send(&intent).await;
                        }
                        // **札が付いていれば、そのエージェントの誰が言ったかまで画面へ渡す**
                        // （2026-09-08）。付いていなければ人が言ったもの。**名乗るのは差出人**（主催ごしでも）
                        let 名 = match 話し手 {
                            Some(札) => format!("{}（{札}）", 短く(&key_to_string(*from))),
                            None => key_to_string(*from),
                        };
                        // **どのルームの発言かも渡す**（0.1.33）。渡さないと、画面は
                        // その瞬間に見ているルームへ積み、**別のルームの発言が混ざっていた**
                        // **行の印も渡す**（D130・0.1.44）。呼ばれた行に［受けました］を出すとき、どの行かを指す
                        let 印 = notice.文字の印().unwrap_or_default();
                        // **返信なら、返信先の印も画面へ渡す**（11-11）。返信の印は発言より先に届いて控えてある
                        let 返信先 = reply::棚で(|棚| 棚.返信先(*meeting, &印));
                        // **送った時刻も画面へ渡す**（0.1.53）。古い版の相手は送らないので、そのときは画面が受けた時刻を出す
                        let 送った = sent_at::出す時刻(
                            sent_at::棚で(|棚| 棚.引く(*meeting, &印)),
                            sent_at::いま(),
                        );
                        let _ = app.emit(
                            EVENT_TEXT,
                            (
                                名.clone(),
                                body.clone(),
                                meeting.to_string(),
                                ack::印を字に(&印),
                                返信先.map(|先| ack::印を字に(&先)),
                                送った,
                            ),
                        );
                        // **窓が後ろに居ると、届いたことに気づけない。**押し出す。
                        // **`@` で呼ばれていたら、間を空けずに鳴らす**（0.1.35）
                        let 知らせの名 = 知らせの差出人(from, 話し手.as_deref());
                        let 部屋のid = meeting.to_string();
                        if warifu_desk::宛てられたか(body, &profile::人の呼ばれる名()) {
                            notify::呼ばれたと知らせる(&app, &知らせの名, Some(&部屋のid));
                        } else {
                            notify::届いたと知らせる(&app, &知らせの名, Some(&部屋のid));
                        }
                        // **同じエージェントの AI にも、同じ行を見せる。**
                        // 見せないと、人にだけ見えている話に AI が返事をすることになる
                        // **誰が言ったかは、画面と同じ名で渡す**（2026-10-16）。
                        // 鍵だけだと、相手の人と相手のエージェントが見分けられない
                        // **どの部屋で聞いたかも渡す**（0.1.40・内部の Issue 026）。口はその部屋へ返事を返す
                        // **任せた相手から直接の線で届いた発言なら、エージェントへ「任された」と渡す**（0.1.44・D5 の例外）。
                        // 主催ごしの分は差出人を確かめられないので立てない（`delegate::任された発言か`）
                        let 任された = delegate::控えを見て任されたか(from, &peer);
                        if 任された {
                            記録!("任せる相手: {} の発言を、任されたとしてエージェントへ渡します", 短く(&key_to_string(*from)));
                        }
                        // **任せる相手の人が、外から札を通す**（11-20・`delegate::札を通す一言`）。
                        // 直接の線で、人が打った（席の札が無い）発言だけ。席の発言は受けない
                        if 任された
                            && 話し手.is_none()
                            && let Some((動作, 取り消すまで)) = delegate::札を通す一言(body)
                        {
                            外から札を通す(&app, &key_to_string(*from), &動作, 取り消すまで);
                        }
                        // **任せる相手の人が、外から［送る］と入れ替えを押す**（0.1.55）。同じく人が打った行だけ
                        if 任された
                            && 話し手.is_none()
                            && let Some(一言) = delegate::外からの一言を読む(body)
                        {
                            外からの一言を果たす(&app, &key_to_string(*from), 一言);
                        }
                        // **エージェントへは、返信先をこの機械の番号で本文の頭に書く**（11-11）
                        let 先の番号 = 返信先.and_then(|先| reply::棚で(|棚| 棚.印の番号(*meeting, &先)));
                        // **返事をくれた席は、その発言を読んだ**（0.1.73）。［受けました］を返さない席
                        // （古い口・知らせの本文だけ読んで返す席）でも、呼んだ側の 10 分の知らせを止める
                        far_read::返事で読んだと控える(先の番号, 話し手.as_deref());
                        let 渡す本文 = match 返信先 {
                            Some(_) => reply::頭に書く(body, 先の番号),
                            None => body.clone(),
                        };
                        // **エージェントにも送った時刻で渡す**（0.1.53）。行の形は変えず、`at` の字に書く
                        // **人の発言には、呼び名か相手の名乗りを付けて渡す**（11-20・`claimed`）。
                        // 鍵だけだと、席の側から人の頼みか名乗っていない席の発言かを見分けられない。
                        // 画面へは鍵のまま渡す（画面は自分で名を引く）
                        let 渡す名 = claimed::渡す差出人(&名, 話し手.is_some(), &key_to_string(*from));
                        let 聞いた = desk::聞いた_送った時刻で(
                            &渡す名,
                            &渡す本文,
                            Some(meeting.to_string()),
                            任された,
                            送った,
                        );
                        // **呼んでいる行は控える**（D130）。この機械のエージェントが読んだら受けたを返す
                        if let warifu_desk::FromDesk::Heard { id, .. } = &聞いた {
                            ack::控える(*id, *meeting, 印, body);
                            // **番号と行の印を結ぶ**（11-11）。エージェントが reply_to にこの番号を書く
                            reply::番号を控える(*id, *meeting, 印);
                        }
                        desk::配る(&app.state::<Bridge>(), 聞いた);
                        // **主催は、聞いた文字をほかの人へ配る**（**D48**）。
                        //
                        // 三者会議は星形である —— 参加者どうしは繋がっていないので、
                        // **配らないと B と C はお互いの発言を 1 通も受け取らない**
                        // （2026-09-06 に実測）。**言った人はそのまま載っている**ので、
                        // 配られた側にも誰の発言かが分かる。
                        // **主催か**は覚えた主催で決める（0.1.40・`roster_sync::主催か`）。
                        // 名簿の先頭で決めるとゲストでも真になり、ゲストまで配っていた
                        let 主催 = conferences.lock().await.contains_key(&notice.meeting())
                            && roster_sync::主催か(部屋の主催.as_ref(), &me);
                        if 主催 {
                            他へ配る(&outbound, peer, &notice).await;
                        }
                        continue;
                    }
                    // **画像も文字と同じ道を通る。**差出人を確かめ、画面へ渡し、主催なら配る
                    if let Notice::Image {
                        meeting,
                        from,
                        話し手,
                        型,
                        中身,
                        ..
                    } = &notice
                    {
                        // **主催ごしの画像も通す**（0.1.39・文字と同じ規則）
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 画像の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if 二本目か(*from, *meeting, 中身) {
                            記録!("受信: 同じ画像が 2 本の道で届いた。2 本目を捨てた");
                            continue;
                        }
                        let 名 = match 話し手 {
                            Some(札) => format!("{}（{札}）", 短く(&key_to_string(*from))),
                            None => key_to_string(*from),
                        };
                        記録!("受信: 画像（{} バイト・{型}）", 中身.len());
                        // **画像の行にも印を付ける**（0.1.60）。画面とエージェントが、この画像へ返信できる
                        let 印 = notice.画像の印();
                        let _ = app.emit(
                            EVENT_IMAGE,
                            (
                                名.clone(),
                                型.clone(),
                                中身.clone(),
                                meeting.to_string(),
                                印.map(|印| ack::印を字に(&印)),
                            ),
                        );
                        notify::画像が届いたと知らせる(
                            &app,
                            &知らせの差出人(from, 話し手.as_deref()),
                            Some(&meeting.to_string()),
                        );
                        // **会話には札の 1 行だけ流し、画像は番号で覚える**（0.1.43）。
                        // エージェントは札の番号で `chat_image` を呼んで、画像そのものを見る
                        let 聞いた = desk::画像を聞いた(
                            &claimed::渡す差出人(&名, 話し手.is_some(), &key_to_string(*from)),
                            型,
                            中身,
                            Some(meeting.to_string()),
                        );
                        // **番号と画像の印を結ぶ**（0.1.60）。エージェントが reply_to にこの番号を書ける
                        if let warifu_desk::FromDesk::Heard { id, .. } = &聞いた {
                            desk::画像の番号を控える(*id, Some(&notice));
                        }
                        desk::配る(&app.state::<Bridge>(), 聞いた);
                        let 主催 = conferences.lock().await.contains_key(&notice.meeting())
                            && roster_sync::主催か(部屋の主催.as_ref(), &me);
                        if 主催 {
                            他へ配る(&outbound, peer, &notice).await;
                        }
                        continue;
                    }
                    // **同時編集の居場所**（0.1.43・内部の Issue 035）。**名簿は動かさない。**
                    // 差出人の確かめは文字と同じ（主催ごしの分だけ通す）。主催なら面々へ配る
                    if let Notice::Presence { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 居場所の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        presence::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **会議中にペンで書いた線**（0.1.62）。**名簿は動かさない。**
                    // 差出人の確かめは文字と同じ（主催ごしの分だけ通す）。主催なら面々へ順に配る
                    if let Notice::書き込み { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 書き込みの差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            記録!("受信: 居ない部屋への書き込み。捨てた");
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        ink::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **メンションされた行を受けた**（D130・0.1.44）。**名簿は動かさない。**
                    // 差出人の確かめは文字と同じ（主催ごしの分だけ通す）。主催なら面々へ配る
                    if let Notice::受けた { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 受けたの差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        ack::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **発言への反応**（0.1.63）。**名簿は動かさない。**差出人の確かめは文字と同じ。主催なら面々へ配る
                    if let Notice::反応 { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 反応の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        react::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **返信の印**（11-11）。**名簿は動かさない。**差出人の確かめは文字と同じ。主催なら面々へ配る
                    if let Notice::返信 { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 返信の印の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        reply::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **送った時刻**（0.1.53）。**名簿は動かさない。**差出人の確かめは文字と同じ。主催なら面々へ配る
                    if let Notice::送った時刻 { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 送った時刻の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        sent_at::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **画面を見る**（0.1.75）。**直接の線でだけ読む**（主催は配らない）。確かめは `screen_share` の中
                    if matches!(notice, Notice::画面 { .. }) {
                        screen_share::届いた(&app, peer, notice.clone()).await;
                        continue;
                    }
                    // **急ぎ（汽笛）**（0.1.77）。**直接の線でだけ読む**。確かめは `urgent` の中
                    if matches!(notice, Notice::急ぎ { .. }) {
                        urgent::届いた(&app, peer, notice.clone()).await;
                        continue;
                    }
                    // **リンクの札**（0.1.75）。**名簿は動かさない。**差出人の確かめは文字と同じ。主催なら面々へ配る
                    if let Notice::リンクの札 { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: リンクの札の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        link_card::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **話し手の場所**（0.1.52）。差出人の確かめは文字と同じ。主催なら面々へ配る
                    if let Notice::話し手の場所 { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 話し手の場所の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        speaker_place::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **顔**（0.1.53・`peer_face`）。差出人の確かめは文字と同じ。主催なら面々へ配る
                    if let Notice::顔 { meeting, from, .. } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 顔の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        peer_face::届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **ファイルの欠片**（M8・12-25・`file_pass`）。差出人の確かめは文字と同じ。主催なら運ぶ
                    if let Notice::ファイル { meeting, 欠片 } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if !roster_sync::配られた発言を通すか(&欠片.from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: ファイルの差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        if !conferences.lock().await.contains_key(meeting) {
                            continue;
                        }
                        let 主催 = roster_sync::主催か(部屋の主催.as_ref(), &me);
                        file_pass::欠片が届いた(&app, peer, &notice, 主催).await;
                        continue;
                    }
                    // **鍵の手渡し**（2026-10-20）。**名簿は動かさない。入るかは人が決める**
                    if let Notice::Key { from, 鍵, .. } = &notice {
                        if *from != peer {
                            記録!("受信: 鍵の差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        // **読めない鍵は人に見せない**（押しても入れないものを出さない）
                        if warifu_app::parse_invite(鍵).is_err() {
                            記録!("受信: 手渡された鍵が読めません。捨てた");
                            continue;
                        }
                        let 鍵の主 = key_to_string(peer);
                        let 帳 = desk::連絡先の組();
                        let 名 = contacts::書き出しの名(&帳, "", &鍵の主);
                        let 名 = if 名 == 鍵の主 { 短く(&鍵の主) } else { 名 };
                        key_give::受け取った(&app, 鍵, &名);
                        continue;
                    }
                    // **紹介は名簿を動かさない**（D41）
                    記録!("受信: {}", 知らせの名(&notice));
                    // **相手が名乗った**（**D75**）。**呼び名は上書きしない**（D46）——
                    // こちらが付けた呼び名があれば、そちらが勝つ
                    if let Notice::Profile {
                        from, 名前, 紹介, ..
                    } = &notice
                    {
                        // **主催ごしの名乗りも通す**（12-25）。ルームは星形で、客どうしは繋がっていない。
                        // 直接の線の分だけ受けていたので、同じ客が主催からは「〇〇 の中の人」、
                        // ほかの客からは「名無しさん」と 2 通りに見えていた。確かめは文字と同じ
                        let meeting = notice.meeting();
                        let 部屋の主催 = 主催たち.lock().await.get(&meeting).copied();
                        if !roster_sync::配られた発言を通すか(from, &peer, &me, 部屋の主催.as_ref()) {
                            記録!("受信: 名乗りの差出人が経路の相手と違う。捨てた");
                            continue;
                        }
                        記録!(
                            "受信: 名乗り（{} / 名前 {} 文字・紹介 {} 文字{}）",
                            短く(&key_to_string(*from)),
                            名前.chars().count(),
                            紹介.chars().count(),
                            if *from == peer { "" } else { "・主催ごし" }
                        );
                        // **エージェントへ渡す差出人にも使う**（11-20・`claimed`）
                        claimed::控える(&key_to_string(*from), 名前);
                        let _ = app.emit(
                            EVENT_CLAIMED,
                            (key_to_string(*from), 名前.clone(), 紹介.clone()),
                        );
                        // **主催は、ほかの面々へそのまま配る**（差出人は書き換えない・顔と同じ）
                        if conferences.lock().await.contains_key(&meeting)
                            && roster_sync::主催か(部屋の主催.as_ref(), &me)
                        {
                            他へ配る(&outbound, peer, &notice).await;
                        }
                        continue;
                    }
                    // **ルームの名前**（0.1.28）。主催なら、ほかの人へ配り直す
                    if let Notice::RoomName {
                        meeting,
                        from,
                        名前,
                    } = &notice
                    {
                        if !conferences.lock().await.contains_key(meeting) {
                            記録!("ルームの名前を捨てました（居ないルームあて）");
                            continue;
                        }
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        let 受けた =
                            room_name::届いた(&app, *meeting, *from, peer, 部屋の主催, 名前);
                        // **覚えていない部屋は、自分が建てたもの**（`rooms` と同じ読み方）
                        if 受けた && 部屋の主催.is_none_or(|主催| 主催 == me) {
                            他へ配る(&outbound, peer, &notice).await;
                        }
                        continue;
                    }
                    // **ルームの印**（0.1.76）。ルームの名前と同じく、主催なら、ほかの人へ配り直す
                    if let Notice::ルームの印 {
                        meeting,
                        from,
                        アイコン,
                        色,
                        番号,
                    } = &notice
                    {
                        if !conferences.lock().await.contains_key(meeting) {
                            記録!("ルームの印を捨てました（居ないルームあて）");
                            continue;
                        }
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        let 印 = warifu_vault::ルームの印 {
                            アイコン: アイコン.clone(),
                            色: 色.clone(),
                            番号: 番号.clone(),
                        };
                        let 受けた =
                            room_look::届いた(&app, *meeting, *from, peer, 部屋の主催, 印);
                        if 受けた && 部屋の主催.is_none_or(|主催| 主催 == me) {
                            他へ配る(&outbound, peer, &notice).await;
                        }
                        continue;
                    }
                    // **部屋の預け物の便**（0.1.68）。荷は開けない。自分宛てなら扱い、主催なら宛へ運ぶ
                    if let Notice::預け物 {
                        meeting,
                        from,
                        宛,
                        荷,
                    } = &notice
                    {
                        room_secret_net::届いた(&app, *meeting, *from, peer, *宛, 荷).await;
                        continue;
                    }
                    // **部屋の組**（0.1.67・`@男子`）。ルームの名前と同じく、主催なら、ほかの人へ配り直す
                    if let Notice::部屋の組 {
                        meeting,
                        from,
                        名前,
                        面々,
                    } = &notice
                    {
                        if !conferences.lock().await.contains_key(meeting) {
                            記録!("部屋の組を捨てました（居ないルームあて）");
                            continue;
                        }
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        let 受けた = room_group::届いた(
                            &app, *meeting, *from, peer, 部屋の主催, 名前, 面々,
                        );
                        if 受けた && 部屋の主催.is_none_or(|主催| 主催 == me) {
                            他へ配る(&outbound, peer, &notice).await;
                        }
                        continue;
                    }
                    // **ルームでのエージェントの扱い**（0.1.52）。主催からのものだけを受ける
                    if let Notice::RoomRule { meeting, 扱い } = &notice {
                        if !conferences.lock().await.contains_key(meeting) {
                            記録!("ルームの扱いを捨てました（居ないルームあて）");
                            continue;
                        }
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        room_rule::届いた(&app, *meeting, peer, 部屋の主催, *扱い);
                        continue;
                    }
                    // **部屋の使い道**（0.1.69）。扱いと同じく、主催からのものだけを受ける
                    if let Notice::部屋の使い道 { meeting, 文 } = &notice {
                        if !conferences.lock().await.contains_key(meeting) {
                            記録!("部屋の使い道を捨てました（居ないルームあて）");
                            continue;
                        }
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        room_purpose::届いた(&app, *meeting, peer, 部屋の主催, 文);
                        continue;
                    }
                    // **合言葉を受け取ってしまう**（**D118**）。
                    //
                    // **主催以外から来たものは捨てる。**合言葉は主催が決めるものであり、
                    // 誰からでも受けると**部屋を乗っ取られる**（別の合言葉に差し替えられる）
                    if let Notice::RoomSecret { meeting, 合言葉 } = &notice {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        if contacts::主催と同じか(部屋の主催, peer) {
                            合言葉たち.lock().await.insert(*meeting, 合言葉.clone());
                            記録!(
                                "部屋の合言葉を受け取りました（部屋 {}・主催から）",
                                短く(&meeting.to_string())
                            );
                            // **ゲストも控える**（**D118**）。
                            // 控えないと、**立ち上げ直した瞬間に他のゲストへ届かなくなる**
                            // —— 主催から貰い直すまで、部屋の中で孤立する
                            合言葉の控えを揃える(&app.state::<Bridge>()).await;
                        } else {
                            // **黙って捨てない。**捨てたことが記録に無いと、
                            // 「届いていない」と「捨てた」が区別できない
                            記録!(
                                "部屋の合言葉を捨てました（部屋 {}・主催でない {} から）",
                                短く(&meeting.to_string()),
                                短く(&key_to_string(peer))
                            );
                        }
                    }
                    if let Notice::Introduce { meeting, who, address } = &notice {
                        // **名乗りをそのまま連絡帳へ落とさない。**
                        // 「C さんの住所はここです」と言われるまま書くと、
                        // 次に人が C の名前を押したとき別の場所へ呼びに行く（D12 の迂回）
                        contacts::住所を覚える(peer, *who, address);
                        addresses.lock().await.insert(who.to_bytes(), address.clone());
                        // 自分が主催者なら、**入った人を既存の面々へ配り、
                        // 入った人へ既存の面々を教える**
                        // **主催は覚えてある**（**#37**）。
                        // **名簿の先頭では分からない** —— ゲストの名簿は先頭が自分で、
                        // `first() == peer` は**ゲストでは必ず false** になっていた。
                        // そのため **D111 の迎えが一度も起きなかった**
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        let 主催 = Some(contacts::主催と同じか(部屋の主催, me));
                        let 紹介者が主催か = contacts::主催と同じか(部屋の主催, peer);
                        // **主催が「この部屋に居る」と言った相手を、戸口で通す**（**D111**）。
                        //
                        // これが無いと**ルームが星形になる** —— 割符を持っているのは主催だけなので、
                        // **ゲスト同士は呼び合っても戸口で黙って落ちる**（#28・2026-09-15 に 3 台で実測）。
                        //
                        // **信じるのは主催の言い分だけ。持ち越さない**（書き置く一覧には入らない）
                        if contacts::名簿として迎えるか(紹介者が主催か, peer, *who)
                            && let Some(印) = warifu_door::Subject::new(&key_to_string(*who))
                        {
                            let 迎えた = door.lock().await.名簿で迎える(印);
                            if 迎えた {
                                記録!(
                                    "戸口: 主催が言った相手を通します（{}・名簿）",
                                    短く(&key_to_string(*who))
                                );
                            }
                        }
                        // **配るのは「新入りが自分の住所を名乗った」ときだけ**
                        // （`配ってよいか`）。第三者の紹介を受けて配り直すと、
                        // **両側が「自分が主催だ」と思っている場合に往復する** ——
                        // 2026-09-13 に実測: **66 ミリ秒で約 130 件**来て `lost` になった
                        // **主催も、新入りへ自分の住所を名乗る**（0.1.35）。
                        // 名乗らないと、新入りは入るときに使った住所しか知らない
                        if contacts::名乗り返すか(
                            主催 == Some(true),
                            peer,
                            *who,
                            名乗り返した.contains(meeting),
                        ) {
                            名乗り返した.insert(*meeting);
                            自分の住所を名乗り返す(app.clone(), 私の口.clone(), me, *meeting);
                        }
                        if contacts::配ってよいか(主催 == Some(true), peer, *who) {
                            // **合言葉を、紹介と同じ瞬間に渡す**（**D118**）。
                            //
                            // **ここでしか渡さない。**「戸口を通り、名簿に載り、
                            // 主催が紹介を配る」が揃った 1 点であり、
                            // **通る前に渡す理由が無い。**
                            部屋の合言葉を渡す(&合言葉たち, &outbound, *who, *meeting).await;
                            // **ルームの名前も渡す**（0.1.28）。入った人にも同じ名前で見える
                            room_name::新入りへ渡す(&app.state::<Bridge>(), *who, *meeting).await;
                            // **ルームの印も渡す**（0.1.76）。入った人にも同じ印で見える
                            room_look::新入りへ渡す(&app.state::<Bridge>(), *who, *meeting).await;
                            // **部屋の組も渡す**（0.1.67）。入った人の機械でも `@組` で呼ばれる
                            room_group::新入りへ渡す(&app.state::<Bridge>(), *who, *meeting).await;
                            // **エージェントの扱いも渡す**（0.1.52）。入った人の機械でも同じように止める
                            room_rule::新入りへ渡す(&app.state::<Bridge>(), *who, *meeting).await;
                            // **部屋の使い道も渡す**（0.1.69）。入った人の席も、書く前に読める
                            room_purpose::新入りへ渡す(&app.state::<Bridge>(), *who, *meeting).await;
                            // **その機械宛ての預け物の封と、預かっていた便も渡す**（0.1.68）。宛でない機械へは何も渡さない
                            room_secret_net::新入りへ渡す(&app.state::<Bridge>(), *who, *meeting).await;
                            紹介を配る(&conferences, &outbound, &addresses, me, *who, *meeting)
                                .await;
                        } else if contacts::呼びに行かせるか(peer, *who) {
                            // 主催者でなければ、教わった住所を画面へ渡して呼びに行かせる。
                            //
                            // **ただし「相手が自分の住所を名乗っただけ」は渡さない**
                            // （`gh issue 9`）—— `connect` は必ず自分の住所を名乗るので、
                            // これを渡すと画面が呼び直し、相手も名乗り返して
                            // **紹介が往復する。**Windows の機械で 177 回往復して経路が落ちた
                            // **投げたことを残す**（**#37**）——
                            // `let _ =` で投げていたので、**画面へ渡ったかどうかが記録に無かった。**
                            // 「何も起きていない」と「記録していない」が区別できなかった
                            記録!(
                                "紹介: 呼びに行かせます（{}・住所 {} 文字）",
                                短く(&key_to_string(*who)),
                                address.len()
                            );
                            // **部屋も渡す**（**D118**）。
                            // 画面は**どの部屋の合言葉で呼ぶか**を言えないと、証しを作れない
                            if let Err(e) = app.emit(
                                EVENT_INTRODUCED,
                                (
                                    key_to_string(*who),
                                    address.clone(),
                                    meeting.to_string(),
                                ),
                            ) {
                                記録!("紹介: 画面へ渡せませんでした: {e}");
                            }
                        } else {
                            記録!("受信: 紹介は自分の住所の名乗りだった。呼び直さない");
                        }
                        continue;
                    }
                    // **主催が配り直した名簿に、自分の名簿を合わせる**（0.1.39・`roster_sync`）。
                    // ゲストの名簿は直接つながった相手しか増えず、網を越えて直接つながれない相手は
                    // 発言が主催ごしに届くのに、見出しの人数にも届く先にも出なかった（10-23）
                    if let Notice::Invite { meeting, roster } = &notice
                        && conferences.lock().await.contains_key(meeting)
                    {
                        let 部屋の主催 = 主催たち.lock().await.get(meeting).copied();
                        let 足した = {
                            let mut 棚 = conferences.lock().await;
                            let Some(c) = 棚.get_mut(meeting) else { continue };
                            // **信じるのは主催の言い分だけ。**自分が主催なら、自分の名簿が正。
                            // 主催かは覚えた主催で決める（0.1.40）。名簿の先頭で決めると、ゲストは自分が先頭なので
                            // **主催が配った名簿を全部捨てていた**（0.1.39 の直しが受け取る側で死んでいた）
                            if !contacts::主催と同じか(部屋の主催, peer)
                                || roster_sync::主催か(部屋の主催.as_ref(), &me)
                            {
                                記録!(
                                    "名簿: 主催でない {} からの名簿は捨てた（部屋 {}）",
                                    短く(&key_to_string(peer)),
                                    短く(&meeting.to_string())
                                );
                                continue;
                            }
                            let (足す, 外す) =
                                roster_sync::名簿の差(c.members(), roster.members(), &me, &peer);
                            let mut events = Vec::new();
                            for k in &足す {
                                if c.admit(*k).is_ok() {
                                    events.push(warifu_app::Event::Joined(*k));
                                }
                            }
                            for k in &外す {
                                if let Ok(出た) = c.on_notice(*k, &Notice::Leave { meeting: *meeting }) {
                                    events.extend(出た);
                                }
                            }
                            if !events.is_empty() {
                                記録!(
                                    "名簿: 主催の名簿に合わせた（部屋 {}・足す {}・外す {}）",
                                    短く(&meeting.to_string()),
                                    足す.len(),
                                    外す.len()
                                );
                            }
                            emit_events(&app, *meeting, &events);
                            足す
                        };
                        // **待っていた名簿が届いた**（0.1.60）。控えた差出人を、届いた名簿で照らし直す
                        let 控え = roster_sync::待ちで(|w| w.名簿が届いた(*meeting));
                        控えた食い違いを照らす(&app, *meeting, 控え, "主催の名簿が届いたあとも").await;
                        // **主催が「居る」と言った相手を、戸口で通す**（D111 と同じ構え）
                        for k in 足した {
                            if let Some(印) = warifu_door::Subject::new(&key_to_string(k)) {
                                door.lock().await.名簿で迎える(印);
                            }
                        }
                        continue;
                    }
                    // **どのルームあてかで振り分ける。**知らないルームのものは受け取らない。
                    // 主催かは棚を取る前に読む（錠の順は 主催たち → 棚）
                    let この部屋の主催 = 主催たち.lock().await.get(&notice.meeting()).copied();
                    // **上がり直した主催へ戻ってきた一員なら、断る前に名簿へ戻す**（0.1.67）。
                    // 入る・抜けるの知らせは、名簿がそのまま扱う
                    if !matches!(notice, Notice::Join { .. } | Notice::Leave { .. })
                        && roster_sync::主催か(この部屋の主催.as_ref(), &me)
                    {
                        戻ってきた一員を通す(&app, notice.meeting(), peer).await;
                    }
                    let mut 棚 = conferences.lock().await;
                    let Some(c) = 棚.get_mut(&notice.meeting()) else {
                        // **主催が居るつもりで送ってくる部屋なら、捨てずに入る**（0.1.77・`come_back::居ない部屋へ届いたとき`）
                        drop(棚);
                        居ない部屋へ届いた(&app, &mut channel, &私の口, peer, &notice, &mut 入りたいと言った)
                            .await;
                        continue;
                    };
                    match c.on_notice(peer, &notice) {
                        Ok(events) => {
                            // **名簿に居る相手が入り直したら、画面へそう言う**（**#23**）。
                            //
                            // `Notice::Join` は冪等なので、**名簿に既に居れば何も返さない。**
                            // それは名簿としては正しいが、**画面は通話を作り直せない。**
                            //
                            // **2026-09-18、両側の記録でそろった。**
                            //
                            // ```text
                            // （受ける側）待受: 割符は合った → 戸口 Open → 合言葉 渡した
                            //             **「入った人がいる」が出ない → 通話を作らない**
                            //             下ごしらえが来た: offer（**「溜めた」が付かない**）
                            //             → **古い通話へ渡る → 何も起きない → 答えが出ない**
                            // （呼ぶ側）  6 分 23 秒、答えを待ち続けた
                            // ```
                            //
                            // **「溜めた」が付いていないこと**で突き止めた ——
                            // **在る行ではなく、無い行を探す。**
                            //
                            // **名簿は動かさない**（冪等のままでよい）——**通話だけ作り直す。**
                            if events.is_empty()
                                && matches!(notice, Notice::Join { .. })
                                && c.members().contains(&peer)
                            {
                                記録!(
                                    "受信: 参加（{}）—— **名簿に居るので入り直し。通話を作り直します**",
                                    短く(&key_to_string(peer))
                                );
                                // **戻っていない人の控えからも外す**（12-25）。入り直しは `Joined` を通らないので、
                                // 主催の画面に「戻っていない」が次の見回しまで（20〜40 秒）残っていた
                                redial::部屋で戻った(&key_to_string(peer), c.id());
                                // **新しい出来事を足さない。**
                                // **既にある入室の道を通す** —— 画面はその頭で
                                // 「もう通話があるなら閉じる」を見るので、
                                // **入り直しも普通の入室として正しく流れる。**
                                if let Err(e) = app
                                    .emit(EVENT_JOINED, (key_to_string(peer), c.id().to_string()))
                                {
                                    記録!("入り直しを画面へ渡せませんでした: {e}");
                                }
                            }
                            emit_events(&app, c.id(), &events);
                            // **名簿が動いたら、主催はいまの名簿をゲスト全員へ配る**（0.1.39）
                            let 配る = roster_sync::名簿を配るか(
                                roster_sync::主催か(この部屋の主催.as_ref(), &me),
                                &events,
                            )
                                .then(|| (c.id(), 名簿の写し(c), c.members().to_vec()));
                            // **入った人へ、先に居る人の名乗りを渡す**（12-25）。名乗りは入るときに 1 回送るだけなので、
                            // 後から入った客は、先に居る客の名を知る道が無く「名無しさん」と出していた
                            let 名乗りを渡す = (matches!(notice, Notice::Join { .. })
                                && roster_sync::主催か(この部屋の主催.as_ref(), &me))
                                .then(|| (c.id(), c.members().to_vec()));
                            drop(棚);
                            if let Some((部屋, 名簿, 面々)) = 配る {
                                名簿を配る(&outbound, peer, me, 部屋, 名簿, &面々).await;
                            }
                            if let Some((部屋, 面々)) = 名乗りを渡す {
                                先に居る人の名乗りを渡す(&mut channel, 部屋, &面々, peer, me).await;
                            }
                        }
                        Err(e) => {
                            // 相手へは理由を返さない（D31）。**手元のログには出す** —
                            // 黙って捨てると、無言の不通の原因が追えない
                            記録!("受信: 受け取らなかった（{e}）");
                            // **ただし、自分の部屋に居るつもりの相手には「居ない」と告げる**（0.1.37）。
                            // 線は通っている相手なので戸口の答え（D31）ではない。
                            // **棚を先に放す** —— 主催たちとの錠の順を、ほかの所（主催たち→棚）と逆にしない
                            drop(棚);
                            let ルーム = notice.meeting();
                            let 告げる = come_back::居ないと告げるか(
                                matches!(e, warifu_app::Error::NotAMember),
                                主催たち.lock().await.get(&ルーム),
                                &me,
                                !居ないと告げた.contains(&ルーム),
                            );
                            if 告げる
                                && let Ok(intent) = (Notice::Leave { meeting: ルーム }).to_intent()
                            {
                                居ないと告げた.insert(ルーム);
                                記録!(
                                    "受信: {} は部屋 {} の名簿に居ないので、居ないと告げます",
                                    短く(&key_to_string(peer)),
                                    短く(&ルーム.to_string())
                                );
                                let _ = channel.send(&intent).await;
                            }
                            continue;
                        }
                    }
                }
            }
        };
        // **自分の口だけを外す。**ほかの相手との経路は生きている（M6）。
        //
        // **入れ替わっていたら触らない** —— 同じ相手が入り直していれば、
        // そこに居るのは新しい経路である。消すと、繋がったばかりの相手が落ちる。
        let 私のままだった = {
            let mut 棚 = outbound.lock().await;
            match 棚.get(&peer.to_bytes()) {
                Some(いま) if いま.same_channel(&私の口) => {
                    棚.remove(&peer.to_bytes());
                    true
                }
                _ => false,
            }
        };
        if !私のままだった {
            // **画面にも言わない。**
            //
            // 名簿だけ守って知らせを出していたため、**生きている相手について
            // 「経路が切れました」と画面に出て、届く先が空になった**
            // （2026-09-10 に実物で見た）。**古い経路の始末は、誰にも影響させない。**
            記録!(
                "経路が終わった: {}（{訳}）。**入り直しているので、何も触らない**",
                短く(&key_to_string(peer))
            );
            return;
        }

        // **経路が落ちたら、その人は名簿にも居ない**（**D83**）。
        //
        // 落ちたときに外していなかったため、**同じ相手が入り直しても
        // 画面に戻らなかった**（2026-09-10 に実物で踏んだ）——
        // `Notice::Join` は冪等で、名簿に既に居れば何も返さない。
        // 結果、**相手の発言だけが届いて、画面は「誰も居ない」と思ったまま**になり、
        // 返信もできない状態になっていた。
        //
        // **知らせは画面へ渡さない。**画面には `EVENT_CLOSED` で伝わっていて、
        // ここで `Left` も出すと**退室の行が 2 本出る。**
        // 外すのは、次の入り直しを通すためである。
        let 居た部屋 = {
            let mut 棚 = conferences.lock().await;
            let mut 居た部屋 = Vec::new();
            for c in 棚.values_mut() {
                let ルーム = c.id();
                if c
                    .on_notice(peer, &Notice::Leave { meeting: ルーム })
                    .is_ok_and(|出来事| !出来事.is_empty())
                {
                    居た部屋.push(ルーム);
                }
            }
            居た部屋
        };
        let 居た = !居た部屋.is_empty();
        // **抜けたのではなく、切れた。**一員のままなので、戻るのを待つ（0.1.28）。
        // 名簿に居なかった（もう抜けていた）相手は待たない
        if 居た {
            absence::切れた(&key_to_string(peer));
            // **ゲストどうしの線なら、自分で張り直す**（0.1.49・`redial`）
            redial::切れた(
                &key_to_string(app.state::<Bridge>().device.public_key()),
                &key_to_string(peer),
                &居た部屋,
            );
        }

        影へ(
            &app.state::<Bridge>(),
            warifu_app::room::入り口::線が切れた { 相手: peer },
        )
        .await;
        記録!("経路が終わった: {}（{訳}）", 短く(&key_to_string(peer)));
        let _ = app.emit(EVENT_CLOSED, (key_to_string(peer), 訳));
    });
}

/// **線が終わった訳を、下の層の言い分のまま 1 行残す**（2026-11-06）。
///
/// left／lost だけでは、どちらの機械が閉じたのかを決められなかった（入り直した直後に 0.3 秒で
/// 終わり、両方の機械が「相手が閉じた」と記録していた）。QUIC の閉じた訳（相手がアプリとして閉じた・
/// こちらが閉じた・時間切れ・相手が消した）と、受け取り／送りの誤りをそのまま出す。番地は入らない。
fn 終わり方を記す(channel: &Channel, peer: PublicKey, e: &warifu_intent::Error) {
    記録!(
        "経路の終わり方: {}（誤り: {e}／結び目: {}）",
        短く(&key_to_string(peer)),
        channel
            .閉じた訳()
            .unwrap_or_else(|| "まだ開いている".to_owned())
    );
}

/// 下ごしらえの送り口が置かれるのを待つ回数（100 ms ずつ・最長 5 秒）。
const 送り口を待つ回数: u32 = 50;

/// 下ごしらえを 1 通送る。**中身は解釈しない。**
///
/// 宛先（`to`）は**相手が 1 人のときだけ省ける。**
/// 3 人以上で省かれたら、どこへ送るか決められないので断る —
/// **黙って全員へ配らない**（SDP は組ごとのもので、他人に配ると経路が壊れる）。
#[tauri::command]
async fn send_signal(bridge: State<'_, Bridge>, payload: SignalPayload) -> Answer<()> {
    let step = step_from_str(&payload.step)?;
    let meeting = いま見ているルーム(&bridge.いまのルーム).await;
    let Some(meeting) = meeting else {
        return Err(Failure {
            message: "まだ会議がありません".into(),
            code: None,
        });
    };
    記録!(
        "送信: 下ごしらえ {} を {} へ（{} バイト）",
        payload.step,
        payload.to.as_deref().map_or("（唯一の相手）".into(), 短く),
        payload.blob.len()
    );
    let notice = Notice::Signal(Signal::new(meeting, step, payload.blob.into_bytes()));

    // **送り口がまだ無ければ、少しだけ待つ**（2026-09-29）。
    // 「入った」を受けた画面は、すぐに offer を送ってくる。経路の側が送り口を
    // 置き終える前だと、**下ごしらえが黙って落ちる**（画面は送れたと思っている）
    for _ in 0..送り口を待つ回数 {
        let 在る = {
            let slot = bridge.outbound.lock().await;
            match payload.to.as_deref() {
                Some(to) => warifu_core::base32::decode(to)
                    .and_then(|b| <[u8; 32]>::try_from(b).ok())
                    .is_some_and(|k| slot.contains_key(&k)),
                None => !slot.is_empty(),
            }
        };
        if 在る {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let slot = bridge.outbound.lock().await;
    let tx = match payload.to.as_deref() {
        Some(to) => {
            let bytes = warifu_core::base32::decode(to).ok_or_else(|| Failure {
                message: "宛先を公開鍵として読めません".into(),
                code: None,
            })?;
            let key: [u8; 32] = bytes.try_into().map_err(|_| Failure {
                message: "公開鍵の長さが違います".into(),
                code: None,
            })?;
            slot.get(&key)
        }
        None if slot.len() == 1 => slot.values().next(),
        None => {
            return Err(Failure {
                message: "宛先が要ります（相手が複数います）".into(),
                code: None,
            });
        }
    };
    let Some(tx) = tx else {
        return Err(Failure {
            message: "まだ繋がっていません".into(),
            code: None,
        });
    };
    if desk::線へ渡す(tx, notice).await {
        Ok(())
    } else {
        Err(Failure {
            message: "経路が閉じているか、詰まっています".into(),
            code: None,
        })
    }
}

/// 主催の名簿を、送れる形に写す（先頭は主催）。
/// **控えていた「名簿に居ない相手の発言」を、いまの名簿で照らし直す**（0.1.60）。
///
/// 名簿に入っていれば何も言わない（届く順の問題だった）。それでも居なければ、そのとき食い違いとして言う。
async fn 控えた食い違いを照らす(app: &AppHandle, 部屋: MeetingId, 控え: Vec<PublicKey>, いつ: &str) {
    if 控え.is_empty() {
        return;
    }
    let bridge = app.state::<Bridge>();
    let 居ない: Vec<PublicKey> = {
        let 棚 = bridge.conferences.lock().await;
        let Some(c) = 棚.get(&部屋) else { return };
        控え.into_iter().filter(|k| !c.members().contains(k)).collect()
    };
    記録!(
        "名簿: 控えた差出人を照らし直した（部屋 {}・まだ居ない {}）",
        短く(&部屋.to_string()),
        居ない.len()
    );
    for k in 居ない {
        let 文 = format!(
            "食い違い: 名簿に居ない {} から部屋 {} の発言が届きました（{いつ}名簿に居ません）",
            短く(&key_to_string(k)),
            短く(&部屋.to_string())
        );
        記録!("{文}");
        desk::配る(&bridge, desk::聞いた("割符", &文));
    }
}

/// **取り戻した件数の言い方**（0.1.60）。0 件で取り戻せないことも無ければ、言わない。
fn 取り戻しの言い方(件数: u32, 取り戻せない: bool) -> Option<String> {
    if 取り戻せない {
        return Some(
            "主催も抜けた分を持っていなかったので、切れていたあいだの発言を取り戻せませんでした"
                .to_owned(),
        );
    }
    (件数 > 0).then(|| format!("切れていたあいだの発言を {件数} 件、主催から取り戻しました"))
}

/// **戻ってきた一員を、そのまま名簿へ戻す**（0.1.67・`come_back::戻ってきた一員か`）。
///
/// 主催が立ち上げ直したあと、名簿は空で始まる。控え（`hosted-members.tsv`）に居る相手から
/// 線や知らせが来たら、「居ない」と告げずに入ったことにして、ほかの面々へ名簿を配る。
/// 戻したら真。主催でない・もう居る・控えに無い・外した相手なら何もしない。
pub(crate) async fn 戻ってきた一員を通す(
    app: &AppHandle,
    部屋: MeetingId,
    相手: PublicKey,
) -> bool {
    let bridge = app.state::<Bridge>();
    let me = bridge.device.public_key();
    if 相手 == me {
        return false;
    }
    let 主催だ = roster_sync::主催か(bridge.主催たち.lock().await.get(&部屋), &me);
    if !主催だ {
        return false;
    }
    let 名簿に居る = match bridge.conferences.lock().await.get(&部屋) {
        Some(c) => c.members().contains(&相手),
        None => return false,
    };
    if 名簿に居る {
        return false;
    }
    let 控えに居る = warifu_vault::Vault::default_location()
        .ok()
        .and_then(|v| v.hosted_members_of(&部屋.to_string()).ok())
        .is_some_and(|面々| 面々.contains(&key_to_string(相手)));
    if !come_back::戻ってきた一員か(
        主催だ,
        名簿に居る,
        控えに居る,
        kick::締め出したか(部屋, &相手),
    ) {
        return false;
    }
    let 戻した = {
        let mut 棚 = bridge.conferences.lock().await;
        let Some(c) = 棚.get_mut(&部屋) else {
            return false;
        };
        match c.on_notice(相手, &Notice::Join { meeting: 部屋 }) {
            Ok(出来事) => Some((出来事, 名簿の写し(c), c.members().to_vec())),
            Err(e) => {
                記録!(
                    "名簿: 戻ってきた {} を部屋 {} に戻せませんでした（{e}）",
                    短く(&key_to_string(相手)),
                    短く(&部屋.to_string())
                );
                None
            }
        }
    };
    let Some((出来事, 名簿, 面々)) = 戻した else {
        return false;
    };
    影へ(
        &bridge,
        warifu_app::room::入り口::届いた {
            線の相手: 相手,
            知らせ: Notice::Join { meeting: 部屋 },
        },
    )
    .await;
    記録!(
        "名簿: 控えに居る {} が戻ってきたので、部屋 {} の名簿へそのまま戻しました（居ないとは告げない）",
        短く(&key_to_string(相手)),
        短く(&部屋.to_string())
    );
    emit_events(app, 部屋, &出来事);
    // **戻した本人にも名簿を返す**（0.1.77）。黙って戻すだけだと、上げ直した客は部屋を持たないまま、
    // 主催だけが「戻った」と思い込む（12-23・7 分）。客は届いた名簿で、張られている線のまま入る
    let 本人への口 = bridge.outbound.lock().await.get(&相手.to_bytes()).cloned();
    if let Some(口) = 本人への口 {
        let 送れた = 口
            .send(Notice::Invite {
                meeting: 部屋,
                roster: 名簿.clone(),
            })
            .await
            .is_ok();
        記録!(
            "名簿: 戻した {} へも名簿を返しました（部屋 {}・{}）",
            短く(&key_to_string(相手)),
            短く(&部屋.to_string()),
            if 送れた { "送れた" } else { "送れなかった" }
        );
    }
    名簿を配る(&bridge.outbound, 相手, me, 部屋, 名簿, &面々).await;
    true
}

/// **主催が配る名簿**（主催だけが呼ぶ）。立ち上がりの猶予の間は、落ちる前に配った名簿の相手も入れる
/// （0.1.74・`come_back::配る名簿の面々`）。戻る途中の相手を、先に戻った客へ「出た」と見せない。
/// 控え（hosted-members）ではなく配った名簿を使う —— 控えには、線が切れたまま戻らない相手も残っている。
fn 名簿の写し(c: &Conference) -> warifu_meeting::Roster {
    let me = c.me();
    let 部屋 = c.id();
    let 猶予の間 = 起動からの秒() < come_back::立ち上がりの猶予の秒 as f64;
    let 控え: Vec<PublicKey> = if 猶予の間 {
        warifu_vault::Vault::default_location()
            .ok()
            .and_then(|v| v.hosted_live_of(&部屋.to_string()).ok())
            .unwrap_or_default()
            .iter()
            .filter_map(|s| s.parse::<PublicKey>().ok())
            .collect()
    } else {
        Vec::new()
    };
    let 締め出し: Vec<PublicKey> = 控え
        .iter()
        .copied()
        .filter(|k| kick::締め出したか(部屋, k))
        .collect();
    let 面々 = come_back::配る名簿の面々(c.members(), &控え, &締め出し, 猶予の間);
    let mut 名簿 = warifu_meeting::Roster::with_capacity(me, c.capacity())
        .unwrap_or_else(|_| warifu_meeting::Roster::new(me));
    for k in &面々 {
        if *k != me {
            let _ = 名簿.add(*k);
        }
    }
    名簿
}

/// **立ち上がりの猶予が明けたら、名簿を配り直す**（0.1.74）。猶予の間は落ちる前の名簿も入れて配っていたので、
/// 戻らなかった相手が客の名簿に残っている。その相手がいる部屋だけ、いまの名簿を配る。
async fn 猶予が明けたら名簿を配り直す(app: AppHandle) {
    let 残り = (come_back::立ち上がりの猶予の秒 as f64 - 起動からの秒()).max(0.0);
    tokio::time::sleep(std::time::Duration::from_secs_f64(残り + 1.0)).await;
    let bridge = app.state::<Bridge>();
    let me = bridge.device.public_key();
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    for 部屋 in 主催している部屋たち(&bridge).await {
        // **入って抜けていないのに戻らない相手は、主催から呼び戻す**（0.1.74・`redial::戻らないまま`）。
        // 12-16、ゲストの機械が別の網から戻れず、約 20 時間、主催の側からは何もできなかった
        let 戻らない一員: Vec<PublicKey> = {
            let 一員 = vault
                .hosted_members_of(&部屋.to_string())
                .unwrap_or_default();
            let 棚 = bridge.conferences.lock().await;
            let いま = 棚.get(&部屋).map(|c| c.members().to_vec()).unwrap_or_default();
            一員
                .iter()
                .filter_map(|s| s.parse::<PublicKey>().ok())
                .filter(|k| *k != me && !いま.contains(k) && !kick::締め出したか(部屋, k))
                .collect()
        };
        for k in &戻らない一員 {
            記録!(
                "名簿: {} が部屋 {} に戻っていないので、主催から呼び戻します",
                短く(&key_to_string(*k)),
                短く(&部屋.to_string())
            );
            redial::戻らないまま(&key_to_string(*k), 部屋);
        }
        let 控え = vault
            .hosted_live_of(&部屋.to_string())
            .unwrap_or_default();
        let 配る = {
            let 棚 = bridge.conferences.lock().await;
            let Some(c) = 棚.get(&部屋) else { continue };
            let 戻らない = 控え
                .iter()
                .filter_map(|s| s.parse::<PublicKey>().ok())
                .filter(|k| !c.members().contains(k))
                .count();
            (戻らない > 0).then(|| (戻らない, 名簿の写し(c), c.members().to_vec()))
        };
        if let Some((戻らない, 名簿, 面々)) = 配る {
            記録!(
                "名簿: 立ち上がりの猶予が明けた。戻らなかった {} 人を落として配り直します（部屋 {}）",
                戻らない,
                短く(&部屋.to_string())
            );
            名簿を配る(&bridge.outbound, me, me, 部屋, 名簿, &面々).await;
        }
    }
}

/// **主催がゲストを呼び戻したあと、いまの名簿を全員へ配る**（0.1.74・`redial`）。
/// 戻った本人も含める（入る知らせを受けた所を通らないので、先に名簿を渡していない）。
pub(crate) async fn 主催が呼び戻した名簿を配る(bridge: &Bridge, 部屋: MeetingId) {
    let me = bridge.device.public_key();
    let 配る = {
        let 棚 = bridge.conferences.lock().await;
        棚.get(&部屋)
            .map(|c| (名簿の写し(c), c.members().to_vec()))
    };
    if let Some((名簿, 面々)) = 配る {
        名簿を配る(&bridge.outbound, me, me, 部屋, 名簿, &面々).await;
    }
}

/// **いまの名簿を、ゲスト全員へ配る**（0.1.39・`roster_sync`）。**主催だけが呼ぶ。**
///
/// 入った本人（`言った人`）にはここでは配らない —— 入った知らせを受けた所で、先に渡している（0.1.60）。
/// 届かない相手で止めない。
/// **入った人へ、先に居る人の名乗りを、主催から渡す**（12-25）。差出人は名乗った本人のまま
/// （受け手は「線の相手が主催」の分として通す）。控えの無い人は送らない。
async fn 先に居る人の名乗りを渡す(
    channel: &mut Channel,
    部屋: MeetingId,
    面々: &[PublicKey],
    入った人: PublicKey,
    me: PublicKey,
) {
    for 人 in 面々.iter().filter(|k| **k != me && **k != 入った人) {
        let Some(名前) = claimed::引く(&key_to_string(*人)) else {
            continue;
        };
        let 知らせ = Notice::Profile {
            meeting: 部屋,
            from: *人,
            名前,
            紹介: String::new(),
        };
        if let Ok(intent) = 知らせ.to_intent() {
            let _ = channel.send(&intent).await;
        }
    }
}

async fn 名簿を配る(
    outbound: &Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    言った人: PublicKey,
    me: PublicKey,
    部屋: MeetingId,
    名簿: warifu_meeting::Roster,
    面々: &[PublicKey],
) {
    // **錠を持ったまま待たない**（0.1.63）。詰まった線を待つあいだ送り口の錠を持っていると、
    // 送り口を見るほかの全部（席の口の発言・配り）がそこで止まる。線を写してから錠を放す
    let 線たち: Vec<mpsc::Sender<Notice>> = {
        let 送り口 = outbound.lock().await;
        面々
            .iter()
            .filter(|k| **k != me && **k != 言った人)
            .filter_map(|k| 送り口.get(&k.to_bytes()).cloned())
            .collect()
    };
    let 知らせ = Notice::Invite {
        meeting: 部屋,
        roster: 名簿.clone(),
    };
    let 配った = desk::渡せた数(&線たち, &知らせ).await;
    // **配った名簿を控える**（0.1.74）。立ち上げ直したあとの猶予の間、戻る途中の相手を名簿に残すのに使う
    let 配った面々: Vec<String> = 名簿
        .members()
        .iter()
        .filter(|k| **k != me)
        .map(|k| key_to_string(*k))
        .collect();
    if let Err(e) = warifu_vault::Vault::default_location()
        .and_then(|v| v.save_hosted_live(&部屋.to_string(), &配った面々))
    {
        記録!("名簿: 配った名簿を控えられませんでした: {e}");
    }
    記録!(
        "名簿: {} 人へ配りました（部屋 {}・{} 人）",
        配った,
        短く(&部屋.to_string()),
        名簿.members().len()
    );
}

/// 聞いた知らせを、**言った人以外の全員へ配る**（**D48**）。**主催者だけが呼ぶ。**
///
/// 三者会議は星形で、参加者どうしは繋がっていない。主催が配らないと、
/// **B と C はお互いの発言を 1 通も受け取らない**（2026-09-06 に実測）。
///
/// 配るのは**そのままの知らせ**である。差出人（`Notice::Text::from`）を書き換えない ——
/// 書き換えると、受け取った側には**全部が主催の発言に見える。**
async fn 他へ配る(
    outbound: &Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    言った人: PublicKey,
    notice: &Notice,
) {
    // **錠の中では送り口を写すだけ**（0.1.44）。錠を握ったまま送り待ちをすると、
    // 詰まった相手 1 人で棚が塞がり、机の発言が口の 5 秒を超えて「返事をしません」になっていた
    let 宛て: Vec<(mpsc::Sender<Notice>, Notice)> = outbound
        .lock()
        .await
        .iter()
        .filter(|(鍵, _)| **鍵 != 言った人.to_bytes())
        .map(|(_, tx)| (tx.clone(), notice.clone()))
        .collect();
    // **届かない相手で止めない。**1 人が落ちていても、ほかへは配る
    let _ = 時間を切って送る(宛て).await;
}

/// 相手ごとの送り待ちを切る長さ（机の `線を待てる` と同じ）。
const 送り待ちを切る: std::time::Duration = std::time::Duration::from_millis(1500);

/// **錠の外で、相手ごとに時間を切って並べて送る**（0.1.44）。返りは送れたかの並び（入れた順）。
///
/// 送り列（容量 32）が詰まった相手を待ち続けない。詰まった相手の分は落とす（線は別に見張っている）。
async fn 時間を切って送る(宛て: Vec<(mpsc::Sender<Notice>, Notice)>) -> Vec<bool> {
    let mut 組 = tokio::task::JoinSet::new();
    for (番, (tx, 知らせ)) in 宛て.into_iter().enumerate() {
        組.spawn(async move {
            let 送れた = matches!(
                tokio::time::timeout(送り待ちを切る, tx.send(知らせ)).await,
                Ok(Ok(()))
            );
            (番, 送れた)
        });
    }
    let mut 結果 = Vec::new();
    while let Some(済んだ) = 組.join_next().await {
        // 送る仕事は panic しない（send と timeout だけ）。万一落ちたら送れなかったと数える
        if let Ok(一つ) = 済んだ {
            結果.push(一つ);
        }
    }
    結果.sort_by_key(|(番, _)| *番);
    結果.into_iter().map(|(_, 送れた)| 送れた).collect()
}

/// **この部屋の合言葉を用意する**（**D118**）。**主催だけが呼ぶ。**
///
/// **同じ部屋で作り直さない。**作り直すと、**前に渡した合言葉で通れなくなる。**
/// 建てた覚えのない部屋（ゲストとして入った部屋）では呼ばない ——
/// **合言葉は主催が決めるもの**であり、両側が別々に作ると噛み合わない。
/// **主催した部屋を書き置く**（0.1.49）。起動し直したら、ここにある部屋を全部同じ id で建て直す。
///
/// 11-10、［招く］で建てた 2 つめの部屋は書き置いておらず、更新で消えた。
/// 外の客の帰り道はその id を指したままで、主催は「もう無い」と返していた。
fn 主催した部屋を控える(id: MeetingId) {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    if let Err(e) = vault.save_hosted_room(&id.to_string()) {
        記録!("主催した部屋を書き置けませんでした: {e}");
    }
}

/// **建て直す主催の部屋の id**（0.1.49）。
///
/// 控え（`hosted-rooms.tsv`）がまだ無い機械（0.1.48 以前から上げた）は、
/// **自分の部屋と、鍵を出したまま畳んでいない部屋**から作る —— 鍵は自分が主催する部屋にしか
/// 出さない（0.1.37）し、畳むと鍵の控えも合言葉も落とす。両方が残っている部屋は、主催していた部屋である。
fn 控えた主催の部屋(vault: &warifu_vault::Vault) -> Vec<MeetingId> {
    let 読めた = if vault.hosted_rooms_path().exists() {
        vault.hosted_rooms()
    } else {
        let 合言葉: Vec<String> = vault
            .room_secrets()
            .unwrap_or_default()
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let mut 並び: Vec<String> = vault
            .my_room()
            .ok()
            .flatten()
            .map(|(id, _)| id)
            .into_iter()
            .collect();
        for (id, _) in vault.issued().unwrap_or_default() {
            if 合言葉.contains(&id) && !並び.contains(&id) {
                並び.push(id);
            }
        }
        for id in &並び {
            if let Err(e) = vault.save_hosted_room(id) {
                記録!("主催した部屋を書き置けませんでした: {e}");
            }
        }
        if !並び.is_empty() {
            記録!("ルーム: 主催した部屋の控えを、自分の部屋と鍵の控えから {} 室ぶん作りました", 並び.len());
        }
        Ok(並び)
    };
    match 読めた {
        Ok(並び) => 並び.iter().filter_map(|id| id.parse().ok()).collect(),
        Err(e) => {
            記録!("主催した部屋の控えを読めませんでした: {e}");
            Vec::new()
        }
    }
}

/// **控えた主催の部屋のうち、棚に無いものを同じ id で建て直す**（0.1.49）。何度呼んでもよい。
///
/// 起動（`host_meeting`）と、叩かれて招く先を決める直前に呼ぶ ——
/// 画面より先に客が戻ってくると、建て直す前に「もう無い」と返し、客が帰り道を捨てていた。
async fn 控えた主催の部屋を建て直す(bridge: &Bridge) {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    let me = bridge.device.public_key();
    for id in 控えた主催の部屋(&vault) {
        let Ok(c) = Conference::host_with_id(me, warifu_app::DEFAULT_CAPACITY, id) else {
            continue;
        };
        if !建てた部屋を残す(&mut *bridge.conferences.lock().await, c) {
            continue;
        }
        {
            let mut 見ている = bridge.いまのルーム.lock().await;
            *見ている = Some(見る部屋を決める(*見ている, id));
        }
        bridge.主催たち.lock().await.insert(id, me);
        影へ(
            bridge,
            warifu_app::room::入り口::建てた {
                id: Some(id),
                定員: warifu_app::DEFAULT_CAPACITY,
            },
        )
        .await;
        部屋の合言葉を用意する(bridge, id).await;
        記録!("ルーム: 主催していた部屋を同じ id で建て直しました（部屋 {}）", 短く(&id.to_string()));
    }
}

async fn 部屋の合言葉を用意する(bridge: &Bridge, 部屋: MeetingId) {
    let mut 棚 = bridge.部屋の合言葉.lock().await;
    if 棚.contains_key(&部屋) {
        return;
    }
    match warifu_core::合言葉::作る() {
        Ok(言) => {
            棚.insert(部屋, 言);
            記録!(
                "部屋の合言葉を作りました（部屋 {}）",
                短く(&部屋.to_string())
            );
            // **作った瞬間に控える。**渡す前に落ちても、次の起動で同じものを使う
            drop(棚);
            合言葉の控えを揃える(bridge).await;
        }
        // **黙って進まない。**合言葉が無いと、ゲスト同士は繋がらない（#28）
        Err(e) => 記録!("部屋の合言葉を作れませんでした: {e}（ゲスト同士は繋がりません）"),
    }
}

/// **控えた合言葉を戻す**（**D118**）。
///
/// **戻さないと、主催が落ちて建て直した瞬間に、渡した合言葉が全部死ぬ。**
/// 同じ部屋 id で新しい合言葉を作ってしまうためである ——
/// **#38 で踏んだのと同じ形**（あちらは割符と口だった）。
///
/// **読めなくても止めない。**空で始めれば、新しい合言葉を作って続けられる。
fn 控えた合言葉() -> HashMap<MeetingId, warifu_core::合言葉> {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return HashMap::new();
    };
    let 控え = match vault.room_secrets() {
        Ok(控え) => 控え,
        Err(e) => {
            記録!("部屋の合言葉の控えを読めませんでした: {e}");
            return HashMap::new();
        }
    };
    let 戻した: HashMap<MeetingId, warifu_core::合言葉> = 控え
        .into_iter()
        .filter_map(|(部屋, 中身)| {
            let id = 部屋.parse::<MeetingId>().ok()?;
            Some((id, warifu_core::合言葉::から(中身)))
        })
        .collect();
    if !戻した.is_empty() {
        // **本数だけ言う。中身は言わない**
        記録!("部屋の合言葉を {} 室ぶん戻しました", 戻した.len());
    }
    戻した
}

/// **いま持っている合言葉を、そのまま控えへ写す**（**D118**）。
///
/// **書けなくても会話は止めない** —— 控えが古いほうが、止まるより良い
/// （`割符の控えを揃える` と同じ構え）。
async fn 合言葉の控えを揃える(bridge: &Bridge) {
    let Ok(vault) = warifu_vault::Vault::default_location() else {
        return;
    };
    let 一覧: Vec<(String, [u8; 32])> = {
        let 棚 = bridge.部屋の合言葉.lock().await;
        棚.iter()
            .map(|(部屋, 言)| (部屋.to_string(), 言.バイト列()))
            .collect()
    };
    if let Err(e) = vault.save_room_secrets(&一覧) {
        記録!("部屋の合言葉を控えられませんでした: {e}");
    }
}

/// **合言葉を、入った人へ渡す**（**D118**）。**主催だけが呼ぶ。**
///
/// # 渡す条件（**1 点しかない**）
///
/// 「**戸口を通り、名簿に載り、主催が紹介を配る**」が揃った瞬間だけ。
/// **通る前に渡す理由が無い。**
///
/// # 口が無ければ、黙って諦めない
///
/// 相手への口が無いのは「まだ繋がっていない」ときである。
/// **記録に残す** —— 残さないと、**合言葉が渡っていないのに
/// 「ゲスト同士が繋がらない」という別の症状として現れる。**
/// **自分の住所を、経路の相手へ名乗る**（0.1.35）。
///
/// 住所はルーターの口を最長 2 秒待つので、**受ける輪を止めないよう別に走らせる。**
fn 自分の住所を名乗り返す(
    app: AppHandle,
    口: mpsc::Sender<Notice>,
    me: PublicKey,
    meeting: MeetingId,
) {
    tokio::spawn(async move {
        let 住所 = match app.state::<Bridge>().node().await {
            Ok(node) => node.address().await,
            Err(e) => {
                記録!("紹介: 自分の住所を名乗れません（{}）", e.message);
                return;
            }
        };
        let Ok(住所) = 住所 else {
            記録!("紹介: 自分の住所が分かりません。名乗り返せません");
            return;
        };
        let 送れた = 口
            .send(Notice::Introduce {
                meeting,
                who: me,
                address: 住所.to_string(),
            })
            .await
            .is_ok();
        記録!(
            "紹介: 新入りへ自分の住所を名乗り返し{}",
            if 送れた {
                "ました"
            } else {
                "ませんでした（口が閉じていました）"
            }
        );
    });
}

async fn 部屋の合言葉を渡す(
    合言葉たち: &Arc<Mutex<HashMap<MeetingId, warifu_core::合言葉>>>,
    outbound: &Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    相手: PublicKey,
    部屋: MeetingId,
) {
    let 言 = {
        let 棚 = 合言葉たち.lock().await;
        let Some(言) = 棚.get(&部屋) else {
            記録!(
                "合言葉: この部屋の合言葉がありません（部屋 {}）。渡せません",
                短く(&部屋.to_string())
            );
            return;
        };
        言.clone()
    };
    let 口 = {
        let out = outbound.lock().await;
        out.get(&相手.to_bytes()).cloned()
    };
    let Some(tx) = 口 else {
        記録!(
            "合言葉: 渡せません（{} への口がありません）",
            短く(&key_to_string(相手))
        );
        return;
    };
    // **中身は記録しない。**渡したという事実だけ
    if tx
        .send(Notice::RoomSecret {
            meeting: 部屋,
            合言葉: 言,
        })
        .await
        .is_err()
    {
        記録!(
            "合言葉: 渡せませんでした（{} の口が閉じていました）",
            短く(&key_to_string(相手))
        );
        return;
    }
    記録!(
        "合言葉: 渡しました（{}・部屋 {}）",
        短く(&key_to_string(相手)),
        短く(&部屋.to_string())
    );
}

/// 紹介を配る（**D41**）。**主催者だけが呼ぶ。**
///
/// 既存の面々へ「入った人の住所」を、入った人へ「既存の面々の住所」を送る。
/// **住所を知らない相手は飛ばす** — まだ名乗っていないだけなので、断りではない。
async fn 紹介を配る(
    conferences: &ルームたち,
    outbound: &Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>>,
    addresses: &Arc<Mutex<HashMap<[u8; 32], String>>>,
    me: PublicKey,
    newcomer: PublicKey,
    meeting: warifu_meeting::MeetingId,
) {
    let 配り先 = {
        let 棚 = conferences.lock().await;
        let Some(c) = 棚.get(&meeting) else { return };
        let Some(plan) = introductions_for(c, newcomer, me) else {
            // **黙って戻らない**（**#37**）—— 配り先が無いのか、部屋が無いのかが読めなかった
            記録!(
                "紹介: 配り先がありません（新入り {}）",
                短く(&key_to_string(newcomer))
            );
            return;
        };
        plan
    };
    // **錠の中では送る中身を組むだけ**（0.1.44）。錠を握ったまま送り待ちをすると、
    // 詰まった相手 1 人で棚が塞がり、机の発言が口の 5 秒を超えて「返事をしません」になっていた
    let (既存への宛て, 新入りへの宛て) = {
        let book = addresses.lock().await;
        let out = outbound.lock().await;
        let 組む = |to: PublicKey, who: PublicKey| {
            let (Some(tx), Some(address)) = (out.get(&to.to_bytes()), book.get(&who.to_bytes()))
            else {
                // **黙って送らない、をやめる**（**#37**）——
                // **口が無いのか、住所を知らないのか**で、次に見る所が変わる
                記録!(
                    "紹介: 送れません（{} へ {} の話。口 {} / 住所 {}）",
                    短く(&key_to_string(to)),
                    短く(&key_to_string(who)),
                    if out.contains_key(&to.to_bytes()) {
                        "あり"
                    } else {
                        "なし"
                    },
                    if book.contains_key(&who.to_bytes()) {
                        "あり"
                    } else {
                        "なし"
                    }
                );
                return None;
            };
            Some((
                tx.clone(),
                Notice::Introduce {
                    meeting,
                    who,
                    address: address.clone(),
                },
            ))
        };
        // 既存の面々へ「入った人」を／入った人へ「既存の面々」を
        let 既存へ: Vec<_> = 配り先
            .tell_existing
            .iter()
            .filter_map(|p| 組む(*p, newcomer))
            .collect();
        let 新入りへ: Vec<_> = 配り先
            .tell_newcomer
            .iter()
            .filter_map(|p| 組む(newcomer, *p))
            .collect();
        (既存へ, 新入りへ)
    };
    let 既存へ = 時間を切って送る(既存への宛て)
        .await
        .into_iter()
        .filter(|送れた| *送れた)
        .count();
    let 新入りへ = 時間を切って送る(新入りへの宛て)
        .await
        .into_iter()
        .filter(|送れた| *送れた)
        .count();
    // **配れたことを言う**（2026-09-18）。
    //
    // **失敗だけ記録して成功を記録しないと、
    // 「呼ばれたが成功した」と「呼ばれなかった」が同じ顔になる。**
    // 主催側の 0 件が 2 通りに読めて、見分けられない。
    //
    // **2026-09-18、3 台そろった回でも `紹介:` が 0 件だった。**
    // **配れていたのに、主催側からはそれが見えなかった**
    // （ゲスト側の `紹介: 呼べました` で、初めて配れたと分かった）。
    // **予言どおりだったので、足す。**
    記録!(
        "紹介: 配りました（新入り {} → 既存 {} 人へ／既存 {} 人を新入りへ）",
        短く(&key_to_string(newcomer)),
        既存へ,
        新入りへ
    );
}

/// **画面の出来事を、同じログへ流す。**
///
/// 覚えている相手 1 人。**呼び名と鍵の組だけ**を画面へ渡す。
#[derive(Debug, serde::Serialize)]
pub struct ContactRow {
    /// 公開鍵（base32・全桁）。画面は**これで引く**。
    key: String,
    /// 人が付けた呼び名。
    label: String,
    /// **居場所を覚えているか。**覚えていれば、名前を押して呼べる。
    ///
    /// **住所そのものは画面へ渡さない。**画面に要るのは
    /// 「押せるかどうか」だけであり、中身を出しても人には読めない。
    has_address: bool,
    /// **こちらが書いた覚え書き。**空なら書いていない。
    ///
    /// 相手が名乗ったものとは別である（名乗りは相手の都合で変わる）。
    note: String,
}

/// 覚えている相手を並べる。
///
/// **CLI（`warifu contacts`）と同じ置き場所を読む。**別の機械で動いているエージェントに
/// `warifu contacts add` で名前を付けておけば、画面のチャットにもその名前で出る。
/// **鍵の頭 12 文字だけでは、人にもエージェントにも見分けが付かない。**
#[tauri::command]
fn contacts() -> Answer<Vec<ContactRow>> {
    let vault = warifu_vault::Vault::default_location()?;
    let list = vault.contacts()?;
    Ok(list
        .iter()
        .map(|c| ContactRow {
            key: c.key().to_string(),
            label: c.label().to_owned(),
            has_address: c.address().is_some(),
            note: c.note().to_owned(),
        })
        .collect())
}

/// 相手を覚える（呼び名を付ける）。**同じ鍵に付け直せる。**
///
/// 覚えるのは**呼び名と鍵だけ**で、住所（いまどこに居るか）は入らない。
/// 住所は会議キーが運ぶ（`issues/010` の会場鍵で埋める予定）。
#[tauri::command]
async fn remember(bridge: State<'_, Bridge>, key: String, label: String) -> Answer<()> {
    let who = key.parse::<PublicKey>()?;
    let vault = warifu_vault::Vault::default_location()?;
    let mut list = vault.contacts()?;
    let 名 = label.trim();
    if 名.is_empty() {
        list.remove(who);
        vault.save_contacts(&list)?;
        記録!("名簿: 忘れた（{}）", 短く(&key));
        return Ok(());
    }
    list.add(who, 名, now_secs())?;
    // **呼び名を付けるのと同時に、いま知っている住所も書く。**
    // 住所は「覚えている相手」にしか書けない（住所だけの行を作らない）ので、
    // ここで拾わないと、**呼び名を付けた相手の居場所が永遠に入らない**
    if let Some(住所) = bridge.addresses.lock().await.get(&who.to_bytes()).cloned() {
        let _ = list.note_address(who, &住所);
    }
    vault.save_contacts(&list)?;
    記録!("名簿: 覚えた（{}）", 短く(&key));
    Ok(())
}

/// **こちらが書いた覚え書き**を残す（2026-09-08）。
///
/// 「どの機械の、何をするエージェントか」を、人が自分の言葉で残す所である。
/// **相手が名乗ったものとは別に持つ** —— 名乗りは相手の都合で変わるが、
/// **これは変わらない**（こちらが書いたものだから）。
///
/// 空にすると消える。**覚えていない相手には書けない**（行を作らない）。
#[tauri::command]
async fn remember_note(key: String, note: String) -> Answer<()> {
    let who = key.parse::<PublicKey>()?;
    let vault = warifu_vault::Vault::default_location()?;
    let mut list = vault.contacts()?;
    if !list.set_note(who, &note)? {
        return Err(Failure {
            message: "先に呼び名を付けてください".into(),
            code: Some("contact.unknown".into()),
        });
    }
    vault.save_contacts(&list)?;
    記録!(
        "名簿: 覚え書きを書いた（{} / {} 文字）",
        短く(&key),
        note.chars().count()
    );
    Ok(())
}

/// WebView のコンソールはターミナルに出ない。**画面側だけで起きたことが見えないと、
/// 切り分けが「Rust までは来ていた」で止まる。**
///
/// 画面が渡すのは**短い一言だけ**にしてある。中身（SDP・鍵・住所）は渡さない。
#[tauri::command]
fn log(message: String) {
    記録!("画面: {message}");
}

/// **文字を送る**（チャット）。
///
/// **会議に入っている全員へ送る。**下ごしらえ（SDP）と違って、
/// 文字は組ごとのものではないので、宛先を指定しない。
///
/// 残すのは画面の会話（`chat_keep`・0.1.44）。ここは送るだけで、何も置かない。
#[tauri::command]
async fn send_text(
    app: AppHandle,
    bridge: State<'_, Bridge>,
    body: String,
    to: Option<String>,
    force: Option<bool>,
    room: Option<String>,
    reply_to: Option<String>,
) -> Answer<Option<String>> {
    // **返信先**（11-11）。行の印の字。読めなければ返信にせず、ふつうの発言として送る
    let 返信先 = reply_to.as_deref().and_then(ack::字を印に);
    // **秘密らしいものは、人が確かめてから送る**（0.1.42）。会話は送ったら消せない（P2P）。
    // 画面が先に見て［それでも送る］を出すが、ここでも見る（画面の見落としで素通りさせない）。
    // 種類だけを返す。値は返さない
    if !force.unwrap_or(false) {
        let 見つけた = warifu_desk::秘密らしいもの(&body);
        if !見つけた.is_empty() {
            let 種類: Vec<&str> = 見つけた
                .into_iter()
                .map(warifu_desk::秘密の種類::名前)
                .collect();
            return Err(Failure {
                message: 種類.join("・"),
                code: Some("chat.secret".into()),
            });
        }
    }
    // **人が打った行は、まずこの機械へ配る。**
    // 会議に人が 1 人も居なくても、**同じエージェントの AI には届く** ——
    // チャットは会議を前提にしない（2026-09-06）。
    // AI は画面に書けるのに人は返せない、という片側だけの経路にしない。
    //
    // **2026-09-07 に実物で踏んだ。**画面は「この機械 1 人」でボタンを押せるのに、
    // ここが会議の相手だけを見ていたので「まだ誰も居ません」と断っていた。
    // **人が打った部屋も載せる**（0.1.40）。口はそこへ返事を返す
    // **画面が出している部屋へ送る**（本体の「見ている部屋」と食い違っていても）
    let 見ている = {
        let 居る部屋: Vec<MeetingId> = bridge.conferences.lock().await.keys().copied().collect();
        送る部屋を決める(
            room.as_deref(),
            &居る部屋,
            いま見ているルーム(&bridge.いまのルーム).await,
        )?
    };
    // この機械のエージェントへは、返信先をこの機械の番号で本文の頭に書く（11-11）
    let 机へ = match (返信先, 見ている) {
        (Some(先), Some(m)) => reply::頭に書く(&body, reply::棚で(|棚| 棚.印の番号(m, &先))),
        _ => body.clone(),
    };
    let 話 = desk::聞いた_部屋で(
        &key_to_string(bridge.device.public_key()),
        &机へ,
        見ている.map(|m| m.to_string()),
    );
    let 話の番号 = match &話 {
        warifu_desk::FromDesk::Heard { id, .. } => *id,
        _ => 0,
    };

    // **宛先が決まっていれば、そのエージェントにだけ渡して終わる。**
    // 3 つも 4 つもこの機械につながっていると、1 人だけに聞きたくても全員に飛ぶ ——
    // それでは 1 対 1 が成り立たない（2026-09-08）
    if let Some(宛先) = &to {
        if !desk::エージェントへ配る(&bridge, 宛先, 話) {
            return Err(Failure {
                message: "その相手はもう居ません".into(),
                code: Some("desk.gone".into()),
            });
        }
        記録!("送信: 文字（{} バイト）を 1 エージェントへ", body.len());
        return Ok(None);
    }

    let この機械に居る = desk::エージェントの数(&bridge) > 0;
    if この機械に居る {
        desk::配る(&bridge, 話);
    }

    let Some(meeting) = 見ている else {
        // この機械に居るなら、届いている。**届いたものを失敗にしない**
        if この機械に居る {
            記録!(
                "送信: 文字（{} バイト）をこの機械へ（会議はまだ無い）",
                body.len()
            );
            return Ok(None);
        }
        return Err(Failure {
            message: "まだ会議がありません".into(),
            code: None,
        });
    };
    // **送った時刻を刻む**（0.1.53）。影が預かる前に。線の無い客にも、入り直したら時刻つきで渡す
    let 刻んだ = sent_at::刻む(&Notice::Text {
        meeting,
        from: bridge.device.public_key(),
        話し手: None,
        body: body.clone(),
    });
    // **影にも言う**（Issue #1）。主催なら、線の切れた面々の分を預かる
    影へ(
        &bridge,
        warifu_app::room::入り口::言う {
            部屋: meeting,
            本文: body.clone(),
            話し手: None,
        },
    )
    .await;
    // **そのルームに居る相手だけへ。**全員へ配ると、別のルームの人にも届く
    let 送り先 = そのルームの相手(
        &bridge.conferences,
        &bridge.outbound,
        meeting,
        bridge.device.public_key(),
    )
    .await;
    if 送り先.is_empty() {
        if この機械に居る {
            記録!(
                "送信: 文字（{} バイト）をこの機械へ（ルームに人は居ない）",
                body.len()
            );
            return Ok(None);
        }
        return Err(Failure {
            message: "まだ誰も居ません".into(),
            code: None,
        });
    }
    記録!(
        "送信: 文字（{} バイト）を {} 人へ",
        body.len(),
        送り先.len()
    );
    let 文 = Notice::Text {
        meeting,
        // **自分が言ったと載せる**（D48）。相手はこれで誰の発言かが分かる
        from: bridge.device.public_key(),
        話し手: None,
        body: body.clone(),
    };
    let 行の印 = 文.文字の印();
    if let Some(印) = 行の印 {
        reply::番号を控える(話の番号, meeting, 印);
    }
    // **返信の印を、発言より先に送る**（11-11）。受け手は控えておき、発言が届いたら結ぶ
    if let (Some(先), Some(行)) = (返信先, 行の印)
        && 先 != 行
    {
        reply::棚で(|棚| 棚.返信を控える(meeting, 行, 先));
        reply::送る(&送り先, meeting, bridge.device.public_key(), 行, 先).await;
    }
    // **送った時刻も、発言より先に送る**（0.1.53）。受け手の画面が、受け取った時刻ではなくこの時刻を出す
    if let Some(刻んだ) = 刻んだ {
        sent_at::送る(&送り先, meeting, bridge.device.public_key(), 刻んだ).await;
    }
    // 届かない相手が居ても止めない。**送る側を待たせない**（詰まった線は諦める・0.1.63）
    desk::添え物を配る(&送り先, &文).await;
    // **リンクの札**（0.1.75）。発言を配り終えてから、別の仕事で URL の先を読みに行く（待たせない）
    link_card::作って配る(&app, &文);
    // **その部屋で呼ばれていた行は、返事を書いたので受けた**（D130）
    ack::人が返事を書いた(&bridge, meeting).await;
    // **行の印を画面へ返す**（D130）。呼んだ相手から受けたが来たら、この行の横に出す
    Ok(文.文字の印().map(|印| ack::印を字に(&印)))
}

/// **人が［受けました］を押した**（D130・0.1.44）。呼ばれた行に受けたを返す。
#[tauri::command]
async fn chat_ack(bridge: State<'_, Bridge>, room: String, line: String) -> Answer<()> {
    let 部屋 = bridge
        .conferences
        .lock()
        .await
        .keys()
        .find(|m| m.to_string() == room)
        .copied()
        .ok_or_else(|| Failure {
            message: "そのルームに居ません".into(),
            code: Some("ack.room".into()),
        })?;
    let 印 = ack::字を印に(&line).ok_or_else(|| Failure {
        message: "どの行か読めません".into(),
        code: Some("ack.line".into()),
    })?;
    ack::人が押した(&bridge, 部屋, 印).await;
    Ok(())
}

/// **人が発言に反応を付けた・外した**（0.1.63）。`on` が無ければ、いま付いていれば外し、無ければ付ける。
#[tauri::command]
async fn chat_react(
    app: AppHandle,
    bridge: State<'_, Bridge>,
    room: String,
    line: String,
    kind: String,
    on: Option<bool>,
) -> Answer<bool> {
    let 部屋 = bridge
        .conferences
        .lock()
        .await
        .keys()
        .find(|m| m.to_string() == room)
        .copied()
        .ok_or_else(|| Failure {
            message: "そのルームに居ません".into(),
            code: Some("react.room".into()),
        })?;
    let 印 = ack::字を印に(&line).ok_or_else(|| Failure {
        message: "どの行か読めません".into(),
        code: Some("react.line".into()),
    })?;
    if !warifu_desk::知っている反応か(&kind) {
        return Err(Failure {
            message: format!("知らない反応です: {kind}"),
            code: Some("react.kind".into()),
        });
    }
    let 付ける = on.unwrap_or_else(|| !react::人が付けているか(&app, 部屋, &印, &kind));
    react::送る(&app, 部屋, 印, None, &kind, 付ける).await;
    Ok(付ける)
}

/// **ルームの相手へ、画像を送る**（チャット）。
///
/// 画面で縮めてから渡してくる（長い辺 1600px・JPEG）。**ここは数えて運ぶだけ。**
/// 型と頭が合わないもの・大きすぎるものは、組み立てる所（`Notice::to_intent`）で止まる。
///
/// **送り先は、いま見ているルームの相手だけ。**預かり所（相手が起動していないとき）へは
/// 預けない —— 預かり所は文字のための所である。
#[tauri::command]
async fn send_image(
    bridge: State<'_, Bridge>,
    bytes: Vec<u8>,
    kind: String,
    room: Option<String>,
) -> Answer<()> {
    if bytes.is_empty() || bytes.len() > warifu_meeting::IMAGE_MAX {
        return Err(Failure {
            message: format!(
                "画像が大きすぎます（{} KB / 上限 {} KB）",
                bytes.len().div_ceil(1024),
                warifu_meeting::IMAGE_MAX / 1024
            ),
            code: Some("image.too_large".into()),
        });
    }
    let 居る部屋: Vec<MeetingId> = bridge.conferences.lock().await.keys().copied().collect();
    let Some(meeting) = 送る部屋を決める(
        room.as_deref(),
        &居る部屋,
        いま見ているルーム(&bridge.いまのルーム).await,
    )?
    else {
        return Err(Failure {
            message: "画像はルームの中でだけ送れます".into(),
            code: Some("image.no_room".into()),
        });
    };
    let 送り先 = そのルームの相手(
        &bridge.conferences,
        &bridge.outbound,
        meeting,
        bridge.device.public_key(),
    )
    .await;
    if 送り先.is_empty() {
        return Err(Failure {
            message: "まだ誰も居ません".into(),
            code: None,
        });
    }
    let 知らせ = Notice::Image {
        meeting,
        from: bridge.device.public_key(),
        話し手: None,
        型: kind,
        中身: bytes,
    };
    // **先に組み立てて確かめる。**壊れたものを黙って配らない
    if 知らせ.to_intent().is_err() {
        return Err(Failure {
            message: "この画像は送れない形です（JPEG・PNG・WebP・GIF だけ）".into(),
            code: Some("image.malformed".into()),
        });
    }
    let Notice::Image { 中身, 型, .. } = &知らせ else {
        unreachable!("いま組み立てた");
    };
    記録!(
        "送信: 画像（{} バイト）を {} 人へ",
        中身.len(),
        送り先.len()
    );
    if desk::エージェントの数(&bridge) > 0 {
        // **自分が送った画像も、この機械のエージェントが見られるように覚える**（0.1.43）
        let 話 =
            desk::画像を聞いた(&key_to_string(bridge.device.public_key()), 型, 中身, None);
        // **番号と画像の印を結ぶ**（0.1.60）。この機械のエージェントが、人の画像へも返信できる
        if let warifu_desk::FromDesk::Heard { id, .. } = &話 {
            desk::画像の番号を控える(*id, Some(&知らせ));
        }
        desk::配る(&bridge, 話);
    }
    // 届かない相手が居ても止めない。**送る側を待たせない**（詰まった線は諦める・0.1.63）
    desk::添え物を配る(&送り先, &知らせ).await;
    Ok(())
}

/// **覚えている相手へ、1 対 1 で言う。**
///
/// 同じルームに居るならその場で渡し、**居なければ預かり所へ預ける**（D71）。
/// 預かり所を置いていなければ「いま居ません」で終わる ——
/// **黙って中央へ繋ぎに行かない**（D68）。
///
/// **この機械へは配らない。**これは 1 人へ宛てた言葉である（D66 と同じ構え）。
#[tauri::command]
async fn send_to_contact(bridge: State<'_, Bridge>, key: String, body: String) -> Answer<()> {
    let 相手: PublicKey = key.parse().map_err(|_| Failure {
        message: "相手の鍵として読めません".into(),
        code: None,
    })?;

    if let Some(meeting) = 相手が居るルーム(&bridge.conferences, 相手).await {
        let tx = bridge.outbound.lock().await.get(&相手.to_bytes()).cloned();
        if let Some(tx) = tx {
            let 送れた = tx
                .send(Notice::Text {
                    meeting,
                    // **自分が言ったと載せる**（D48）
                    from: bridge.device.public_key(),
                    話し手: None,
                    body: body.clone(),
                })
                .await
                .is_ok();
            if 送れた {
                記録!("送信: 文字（{} バイト）を 1 人へ（同じルーム）", body.len());
                return Ok(());
            }
            // 経路が死んでいた。**落としてしまわず、預かり所へ回す**
            記録!("送信: 経路が死んでいたので預かり所へ回します");
        }
    }

    postbox::預ける(&bridge, 相手, &body).await
}

/// **会議から抜けると告げる。**
///
/// 告げないと、相手の名簿からは**経路が切れたときにしか**消えない。
/// 2 人なら経路が切れれば分かるが、**3 人以上では他の人の名簿に残り続ける**
/// （その人との経路は生きているため）。
///
/// **全員へ送る。**抜けたことは、繋がっている全員に関係がある。
#[tauri::command]
async fn leave(bridge: State<'_, Bridge>) -> Answer<()> {
    let meeting = いま見ているルーム(&bridge.いまのルーム).await;
    let Some(meeting) = meeting else {
        // まだ会議が無い。**断りではない**ので黙って戻る
        return Ok(());
    };
    部屋を畳む(&bridge, meeting).await;
    // **名簿で通していた相手を降ろす**（**D111**）。
    // **持ち越さない** —— 「主催が言ったから通した」が次の部屋まで効かないように
    {
        let mut door = bridge.door.lock().await;
        let 数 = door.名簿の数();
        door.名簿を忘れる();
        if 数 > 0 {
            記録!("戸口: 名簿で通していた {数} 人を降ろしました");
        }
    }
    Ok(())
}

/// **1 つの部屋から抜けて、その部屋の物を落とす**（告げる・畳む・合言葉・控え・帰り道）。
///
/// 人の［このルームを抜ける］と、見張りが頼んでいない部屋へ招かれたとき（`come_back.rs`）が通る。
/// 戸口の名簿は落とさない —— それは人が抜けたときだけ（`leave`）。
pub(crate) async fn 部屋を畳む(bridge: &Bridge, meeting: MeetingId) {
    // **そのルームの相手だけへ。**別のルームには居続ける
    let 送り先 = そのルームの相手(
        &bridge.conferences,
        &bridge.outbound,
        meeting,
        bridge.device.public_key(),
    )
    .await;
    // 届かない相手が居ても止めない。**抜ける側を待たせない**（詰まった線は諦める・0.1.63）
    desk::添え物を配る(&送り先, &Notice::Leave { meeting }).await;
    // **抜けたルームは畳む。**居ないルームを持ち続けない
    bridge.conferences.lock().await.remove(&meeting);
    影へ(bridge, warifu_app::room::入り口::畳む { 部屋: meeting }).await;
    // **その部屋の組も消す**（0.1.67）。使わない控えを持ち続けない
    room_group::畳む(&meeting.to_string());
    room_look::畳む(&meeting.to_string());
    // **その部屋の使い道も消す**（0.1.69）
    room_purpose::畳む(&meeting.to_string());
    // **その部屋の預け物も消す**（0.1.68）。封の束・写し（OS の置き場から）・見た記録
    room_secret::畳む(&meeting.to_string());
    // **その部屋の合言葉も落とす**（**D118**）——
    // **抜けた部屋へ、証しで入り直せてしまう。**
    // 使わない秘密を持ち続けない（`issued.tsv` と同じ構え）
    bridge.部屋の合言葉.lock().await.remove(&meeting);
    合言葉の控えを揃える(bridge).await;
    let mut いま = bridge.いまのルーム.lock().await;
    if *いま == Some(meeting) {
        *いま = bridge.conferences.lock().await.keys().next().copied();
    }
    // **出した割符の控えも落とす**（**#38**）——
    // 抜けた部屋の鍵を持ち続けない。**使わない秘密を持ち続けない**（D103 と同じ構え）
    if let Ok(vault) = warifu_vault::Vault::default_location() {
        if let Ok(控え) = vault.issued() {
            let 残す: Vec<(String, Vec<u8>)> = 控え
                .into_iter()
                .filter(|(ルーム, _)| *ルーム != meeting.to_string())
                .collect();
            if let Err(e) = vault.replace_issued(&残す) {
                記録!("出した割符の控えを落とせませんでした: {e}");
            }
        }
    }
    // **帰り道を忘れる**（`gh issue 13`）。
    // **自分で抜けた人に「戻る」を出さない**し、**使わない秘密を持ち続けない**
    // （帰り道には割符の片割れが入っている）
    // **抜けたルームの分だけ忘れる**（0.1.28）。ほかのルームへは戻り続ける
    if let Ok(vault) = warifu_vault::Vault::default_location() {
        if let Err(e) = vault.forget_rejoin_room(&meeting.to_string()) {
            記録!("帰り道を消せませんでした: {e}");
        }
        // **畳んだ部屋は、次の起動で建て直さない**（0.1.49）
        if let Err(e) = vault.forget_hosted_room(&meeting.to_string()) {
            記録!("主催した部屋の控えを消せませんでした: {e}");
        }
        // **名簿の控えも消す**（0.1.67）。畳んだ部屋へ戻す相手は居ない
        if let Err(e) = vault.save_hosted_members(&meeting.to_string(), &[]) {
            記録!("主催した部屋の名簿を消せませんでした: {e}");
        }
    }
}

/// **前に入ったルームへの帰り道**（`gh issue 13`）。
///
/// 返すのは **ルーム id と、入るのに使ったルームキー**。無ければ `None`。
///
/// # 画面はルームキーを出さない
///
/// ここに入っているのは**割符の片割れ**である。画面は「**前のルームに戻る**」の
/// 押し口を出すだけで、**文字そのものを見せない**（見せると、人が別の相手へ渡せてしまう）。
#[tauri::command]
async fn rejoin_key() -> Answer<Option<(String, String)>> {
    let vault = warifu_vault::Vault::default_location()?;
    Ok(vault.rejoin()?)
}

/// **この機械につながっている顔ぶれ。**画面が一覧に出し、「送れるかどうか」も決める。
///
/// **数だけでは足りない。**1 台の PC で複数のエージェントが同じこの機械につながるので、
/// どれがつながっているのかが分からない（2026-09-08）。
#[tauri::command]
fn desk_seats() -> Vec<String> {
    desk::つながっている顔ぶれ()
}

/// ルーム 1 つ分。**画面が一覧に出す。**
#[derive(Debug, serde::Serialize)]
pub struct RoomRow {
    /// ルームの id（全桁）。**押したときに使う。**
    pub(crate) id: String,
    /// いま居る人数（自分を含む）。
    pub(crate) members: usize,
    /// 自分が主催か。
    pub(crate) host: bool,
    /// **主催の公開鍵**（全桁）。名簿の「主催」の札をここで決める（2026-10-05）。
    ///
    /// 画面は起動したときに「自分が主催」と決め打ちしていたので、
    /// 鍵で他人の部屋に入ると、ゲストの名簿で自分に「主催」が付いていた。
    pub(crate) host_key: String,
    /// **そのルームに居る人の公開鍵**（全桁・自分を含む・0.1.33）。
    ///
    /// 画面は「入ってきた相手」を、どのルームの人かを見ずに並べていた。
    /// 別のルームへ戻った相手まで「届く先」に出ていた（送るのはそのルームの人だけだった）。
    pub(crate) member_keys: Vec<String>,
    /// **主催と文字の線があるか**（0.1.48）。自分が主催なら真。
    ///
    /// 客が主催と切れたまま、ほかの客とはつながっていると、題字は「つながっています」のままだった（11-10）。
    /// 画面はこれが偽なら「主催と切れています」と言う。映像の道（ICE）ではなく文字の線で決める
    pub(crate) host_linked: bool,
}

/// **いま居るルームを並べる。**
///
/// ルームを複数持てるようになった以上（`issues/015`）、
/// **一覧が無ければ切り替えようがない。**持てても見えなければ意味がない。
#[tauri::command]
async fn rooms(bridge: State<'_, Bridge>) -> Answer<Vec<RoomRow>> {
    Ok(ルームの並び(&bridge).await)
}

/// いま居るルームの並び。**画面の一覧と、見張り（[`come_back`]）が使う。**
pub(crate) async fn ルームの並び(bridge: &Bridge) -> Vec<RoomRow> {
    let me = bridge.device.public_key();
    // **主催は覚えてある**（**#37** / **D111**）。
    //
    // **`members().first()` では主催が分からない** ——
    // **ゲストの名簿は先頭が自分**なので、**ゲストでも `first() == me` が真になる。**
    //
    // **2026-09-16 に戸口の迎えで同じ所を踏み、`主催たち` を足して直した。**
    // **ここだけ直っていなかった** ——
    // 2026-09-18、ゲストとして入った部屋が「あなたが建てた」と出ていた。
    //
    // **誰の部屋かは、招く／抜けるの判断に効く。**出所が分からなくなる。
    let 主催たち = bridge.主催たち.lock().await;
    let 棚 = bridge.conferences.lock().await;
    let mut 並び: Vec<RoomRow> = 棚
        .values()
        .map(|c| RoomRow {
            id: c.id().to_string(),
            members: c.members().len(),
            // **覚えていない部屋は、自分が建てたものである**
            // （入るときに必ず覚えるので・`connect` / `call`）。
            // **覚えていない＝誰にも入られていない自分の部屋**
            host: 主催たち.get(&c.id()).is_none_or(|主催| *主催 == me),
            host_key: key_to_string(主催たち.get(&c.id()).copied().unwrap_or(me)),
            member_keys: c.members().iter().map(|k| key_to_string(*k)).collect(),
            host_linked: true,
        })
        .collect();
    let 主催の鍵: Vec<Option<[u8; 32]>> = 棚
        .values()
        .map(|c| {
            主催たち
                .get(&c.id())
                .filter(|主催| **主催 != me)
                .map(|k| k.to_bytes())
        })
        .collect();
    // **錠は 1 つずつ。**主催たち・棚を放してから線の表を見る（ほかの所と錠の順を逆にしない）
    drop(棚);
    drop(主催たち);
    {
        let 線 = bridge.outbound.lock().await;
        for (行, 主催) in 並び.iter_mut().zip(主催の鍵) {
            行.host_linked = 主催.is_none_or(|k| 線.contains_key(&k));
        }
    }
    // **並びを固定する。**`HashMap` の順は読むたびに変わる
    並び.sort_by(|a, b| a.id.cmp(&b.id));
    並び
}

/// **見るルームを選ぶ。**
///
/// 見ていないルームも生きている —— 選び直すだけで、経路は切れない。
#[tauri::command]
async fn look_at_room(bridge: State<'_, Bridge>, id: String) -> Answer<bool> {
    Ok(部屋を見る(&bridge, &id).await)
}

/// **見る部屋を移す。**知らない部屋なら移さずに `false`（通知を押したときにも使う・12-03）。
pub(crate) async fn 部屋を見る(bridge: &Bridge, id: &str) -> bool {
    let 選ぶ = bridge
        .conferences
        .lock()
        .await
        .keys()
        .find(|k| k.to_string() == id)
        .copied();
    let Some(選ぶ) = 選ぶ else {
        // **知らないルームを見ていることにしない**
        return false;
    };
    *bridge.いまのルーム.lock().await = Some(選ぶ);
    影へ(bridge, warifu_app::room::入り口::見る { 部屋: 選ぶ }).await;
    true
}

/// **いま見ているルームの id。**画面が会話をルームごとに分けるのに使う。
///
/// ルームを複数持つので（`issues/015`）、**どのルームの会話を出すか**を
/// 画面が知っている必要がある。
#[tauri::command]
async fn current_room(bridge: State<'_, Bridge>) -> Answer<Option<String>> {
    Ok(いま見ているルーム(&bridge.いまのルーム)
        .await
        .map(|id| id.to_string()))
}

/// **同じ PC の AI に「止まれ」と言う。**
///
/// 常駐（`warifu agent`）は人が居ない間も動く。
/// **落とすしか止め方が無い状態にしない**（`issues/014`）。
#[tauri::command]
async fn stop_agent(bridge: State<'_, Bridge>, name: String) -> Answer<bool> {
    Ok(desk::エージェントを止める(&bridge, &name))
}

/// 相手が offer を出す側か（**D38**）。画面が交渉の向きを決めるのに使う。
#[tauri::command]
async fn should_offer_to(bridge: State<'_, Bridge>, peer: String) -> Answer<bool> {
    // base32 は同じバイト列に複数の表記を許さない。読めない表記はここで止める
    let bytes = warifu_core::base32::decode(&peer).ok_or_else(|| Failure {
        message: "公開鍵として読めません".into(),
        code: None,
    })?;
    let key = PublicKey::from_bytes(bytes.try_into().map_err(|_| Failure {
        message: "公開鍵の長さが違います".into(),
        code: None,
    })?)?;
    let Some(meeting) = いま見ているルーム(&bridge.いまのルーム).await else {
        return Err(Failure {
            message: "まだ会議がありません".into(),
            code: None,
        });
    };
    let 棚 = bridge.conferences.lock().await;
    let Some(conference) = 棚.get(&meeting) else {
        return Err(Failure {
            message: "まだ会議がありません".into(),
            code: None,
        });
    };
    Ok(conference.should_offer_to(&key))
}

/// 知らせの種類だけを言う。**中身は出さない。**
///
/// **`Notice` は `non_exhaustive` なので、`_` の枝は外せない。**
/// だから**足したのに名を付け忘れても、`cargo build` は通る** ——
/// 記録に「知らない知らせ」と出るだけである。
///
/// **2026-09-17 に、それで 1 往復した。**`Profile` に名が無く、
/// `受信: 知らない知らせ` と出ていた。相手の機械を疑ったが、
/// **こちらの書き漏らしだった。**
/// `知らせに名が付いているか` が、いまは見張っている。
fn 知らせの名(n: &Notice) -> &'static str {
    match n {
        Notice::Invite { .. } => "招待",
        Notice::Join { .. } => "参加",
        Notice::Leave { .. } => "退出",
        Notice::外した { .. } => "外された",
        Notice::Signal(_) => "下ごしらえ（SDP / ICE）",
        Notice::Link { .. } => "回線の報せ",
        Notice::Since { .. } => "持っている所",
        Notice::追いついた { .. } => "取り戻した数",
        Notice::Introduce { .. } => "紹介",
        Notice::Text { .. } => "文字",
        Notice::Image { .. } => "画像",
        Notice::Profile { .. } => "名乗り",
        // **中身は出さない**（鍵は割符の片割れ）。種別だけ
        Notice::Key { .. } => "鍵の手渡し",
        // **中身は出さない。**種別だけ言う —— これは合言葉を運ぶ知らせである（**D118**）
        Notice::RoomSecret { .. } => "部屋の合言葉",
        Notice::RoomName { .. } => "ルームの名前",
        Notice::部屋の組 { .. } => "部屋の組",
        Notice::ルームの印 { .. } => "ルームの印",
        Notice::RoomRule { .. } => "ルームでのエージェントの扱い",
        Notice::部屋の使い道 { .. } => "部屋の使い道",
        Notice::話し手の場所 { .. } => "話し手の場所",
        // **中身は出さない**（画像）。種別だけ
        Notice::顔 { .. } => "顔",
        Notice::Presence { .. } => "居場所",
        Notice::書き込み { .. } => "書き込み",
        Notice::受けた { .. } => "受けた",
        Notice::反応 { .. } => "反応",
        // **中身は出さない**（開けられない封）。種別だけ
        Notice::預け物 { .. } => "預け物の便",
        _ => "知らない知らせ",
    }
}

/// **どの部屋の出来事か**も画面へ渡す（0.1.38）。入退室を、見ている部屋ではなく
/// **その部屋の会話**に書くため —— 渡していなかったので、別の部屋への入り直しが
/// 見ている部屋に「入りました」と並んでいた（10-23）。
fn emit_events(app: &AppHandle, 部屋: MeetingId, events: &[warifu_app::Event]) {
    主催した部屋の名簿を控える(app, 部屋, events);
    // **名簿が動いたら、少し待って見比べ直す**（12-03）。点検は画面が写しを置いたときにしか走らず、
    // 画面が名簿の変化を映さなかったとき（外したのに届く先に残る）、room_status は前の「食い違い：なし」を返し続けた
    if !events.is_empty() {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(名簿のあと見比べる秒)).await;
            自己点検(&app).await;
        });
    }
    let 部屋id = 部屋;
    let 部屋 = 部屋.to_string();
    for event in events {
        let _ = match event {
            warifu_app::Event::Joined(key) => {
                // **入ったことを、人とエージェントへ押し出す**（2026-10-20）。
                // 連絡先から呼ばれた側は、人に聞かずにルームへ入る ——
                // 押し出さないと、**誰も気づかないまま相手だけが待つ**
                let 鍵 = key_to_string(*key);
                absence::戻った(&鍵);
                // **戻ったのはこの部屋だけ**（11-20）。ほかの部屋の張り直しは残す
                redial::部屋で戻った(&鍵, 部屋id);
                let 名 = desk::入退室を配る(&app.state::<Bridge>(), &鍵, true);
                let 名 = if 名 == 鍵 { 短く(&鍵) } else { 名 };
                notify::入ったと知らせる(app, &名);
                // **この機械のいまの居場所を、入った相手へまとめて送る**（0.1.43）
                {
                    let app = app.clone();
                    let 相手 = *key;
                    tauri::async_runtime::spawn(async move {
                        presence::入った相手へ(&app, 相手, 部屋id).await;
                    });
                }
                app.emit(EVENT_JOINED, (鍵, 部屋.clone()))
            }
            warifu_app::Event::Left(key) => {
                // 出たことはエージェントにだけ見せる。**人へは鳴らさない**（うるさい）
                let 鍵 = key_to_string(*key);
                // **ここへ来るのは、本人が抜けたときだけ**（切れたときは `Left` を出さない）
                absence::抜けた(&鍵);
                redial::抜けた(&鍵);
                desk::入退室を配る(&app.state::<Bridge>(), &鍵, false);
                // **抜けた相手の居場所を、閉じたとして流す**（0.1.43）
                presence::相手が抜けた(app, 部屋id, *key);
                app.emit(EVENT_LEFT, (鍵, 部屋.clone()))
            }
            warifu_app::Event::Signal { from, step, blob } => app.emit(
                EVENT_SIGNAL,
                SignalPayload {
                    step: step_to_str(*step).to_string(),
                    blob: String::from_utf8_lossy(blob).into_owned(),
                    from: Some(key_to_string(*from)),
                    // 受け取ったものに宛先は要らない（自分あてに決まっている）
                    to: None,
                },
            ),
        };
    }
}

/// **主催した部屋の名簿を控える**（0.1.67）。入ったら足し、抜けた・外したら消す。
///
/// 線が切れただけでは `Left` は出ない（`D83`）ので、切れた相手は控えに残る ——
/// 主催が立ち上げ直したあと、戻ってきたら名簿へそのまま戻す（`戻ってきた一員を通す`）。
/// ゲストとして居る部屋は控えない。
fn 主催した部屋の名簿を控える(app: &AppHandle, 部屋: MeetingId, events: &[warifu_app::Event]) {
    let 動き: Vec<(PublicKey, bool)> = events
        .iter()
        .filter_map(|e| match e {
            warifu_app::Event::Joined(k) => Some((*k, true)),
            warifu_app::Event::Left(k) => Some((*k, false)),
            _ => None,
        })
        .collect();
    if 動き.is_empty() {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let bridge = app.state::<Bridge>();
        let me = bridge.device.public_key();
        if !roster_sync::主催か(bridge.主催たち.lock().await.get(&部屋), &me) {
            return;
        }
        let Ok(vault) = warifu_vault::Vault::default_location() else {
            return;
        };
        let id = 部屋.to_string();
        for (k, 入った) in 動き {
            if k == me {
                continue;
            }
            let 鍵 = key_to_string(k);
            let 書けた = if 入った {
                vault.add_hosted_member(&id, &鍵)
            } else {
                vault.forget_hosted_member(&id, &鍵)
            };
            if let Err(e) = 書けた {
                記録!("主催した部屋の名簿を書けませんでした: {e}");
            }
        }
    });
}

/// ルームの鍵を、**渡せる 1 本のリンク**にする（**D79**）。
#[tauri::command]
fn room_link(key: String) -> String {
    link::ルームのリンク(&key)
}

/// そのリンクを **QR** にする（**D79**）。目の前の相手に読ませる用。
///
/// # Errors
/// QR に入らないとき。
#[tauri::command]
fn room_qr(key: String) -> Result<String, String> {
    link::qrにする(&link::ルームのリンク(&key))
}

/// **落ちたときの理由を、記録に書き残す**（2026-09-30・#43）。
///
/// Windows の画面版は標準エラーを持たないので、panic の理由がどこにも残らない。
/// 本番の建ても `overflow-checks = true` なので、桁あふれは panic になる。
/// 相手が抜けて約 100 秒後に、Windows の画面版が記録も落ちた跡も残さず消えた（2 回目）。
/// **次に消えたとき、どこで落ちたかを読めるようにする。**
fn 落ちた理由を書き残す() {
    let 前の係 = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let 場所 = info.location().map_or_else(
            || "場所不明".to_owned(),
            |l| format!("{}:{}", l.file(), l.line()),
        );
        let 糸 = std::thread::current().name().unwrap_or("名無し").to_owned();
        記録!("落ちました（panic・{場所}・糸 {糸}）: {}", 中身を言う(info));
        前の係(info);
    }));
}

/// panic の中身を文字にする。
fn 中身を言う(info: &std::panic::PanicHookInfo<'_>) -> String {
    if let Some(s) = info.payload().downcast_ref::<&str>() {
        return (*s).to_owned();
    }
    if let Some(s) = info.payload().downcast_ref::<String>() {
        return s.clone();
    }
    "（文字でない中身）".to_owned()
}

pub fn run() {
    落ちた理由を書き残す();
    let builder = tauri::Builder::default();
    // **割符は 1 つだけ**（0.1.29・Windows と Linux）。**いちばん先に登録する**（プラグインの決まり）。
    // 2 つ目が立つと、同じ身元で窓が 2 つになり、口（パイプ）も取れず、
    // 閉じたほうが帰り道まで消していた（2026-10-21・Windows で実測）。
    // 2 つ目は、持ってきたリンクを 1 つ目へ渡して閉じる。1 つ目は窓を前に出す。
    // **macOS は入れない** —— リンクは OS が動いている割符へ渡すので要らず、
    // 入れると試験で別の身元（`WARIFU_HOME`）の割符を並べて立てられなくなる
    #[cfg(any(windows, target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        記録!("2 つ目の起動を受けました。この窓を前に出します");
        if let Some(窓) = app.get_webview_window("main") {
            let _ = 窓.unminimize();
            let _ = 窓.show();
            let _ = 窓.set_focus();
        }
    }));
    builder
        // **届いたことを窓の外へ押し出すため**（`notify.rs`）。
        // 押し出せないとチャットにならない（2026-09-07）
        .plugin(tauri_plugin_notification::init())
        // **`warifu://` を受ける**（**D79**）。鍵を貼り付けさせない。
        // **押しただけでは入らない** —— 受け取ったあと、画面が人に尋ねる
        .plugin(tauri_plugin_deep_link::init())
        // **更新を確かめて入れ替える**（**D81**）。
        // 落とす前に、埋め込んだ公開鍵で `latest.json` の署名を検める ——
        // **検めないと、更新の口が「何でも実行させる口」になる**
        .plugin(tauri_plugin_updater::Builder::new().build())
        // 入れ替えたあとに立て直す（`relaunch`）
        .plugin(tauri_plugin_process::init())
        // **PC を立ち上げたら割符も起動する**（0.1.77・`resident`）。
        // mac はログイン項目ではなく LaunchAgent で入れる（アプリの束を動かしても追える）
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        // **窓を閉じても終わらない**（0.1.77・`resident`）。隠すだけにする。
        // 終わると、この機械には何も届かなくなる（エージェントの口もこのアプリに話しかけているだけ）
        .on_window_event(|窓, 出来事| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = 出来事 {
                if 窓.label() == "main" {
                    api.prevent_close();
                    let _ = 窓.hide();
                    記録!("窓を閉じる操作を、隠すだけにしました（割符は後ろで動き続けます）");
                }
            }
        })
        // **メニューから来た操作を、画面へ渡す。**
        // メニューは OS の側に居るので、画面の状態（いま何を選んでいるか）は知らない
        .on_menu_event(|app, event| {
            if let Some(選び) = event.id().0.strip_prefix(menu::THEME_PREFIX) {
                let _ = app.emit(EVENT_THEME, 選び.to_owned());
            }
            // **更新を確かめる**（**D81**）。確かめるのは画面の側
            if event.id().0 == menu::CHECK_UPDATE_ID {
                let _ = app.emit(EVENT_CHECK_UPDATE, ());
            }
        })
        .setup(|app| {
            // 最初に呼んで、起点をここに固定する
            起動からの秒();
            記録!(
                "起動しました（プロセス {}・版 {}）。ここから経路の要所を書き出します（+秒 は起動からの経過）",
                std::process::id(),
                env!("CARGO_PKG_VERSION")
            );
            // **窓が、いま無い画面の位置に開いていたら戻す**（ノートは画面が変わる）
            window_place::見える所へ(app.handle());
            // **置き場所を、起動のたびに出す**（**#22**・2026-09-15）。
            //
            // Windows で `rejoin.tsv` が見つからなかった。**書けてはいて、
            // 人が見ている所とは別**という筋がある —— `HOME` を先に見るので、
            // **端末から起動すると `USERPROFILE` とは別の所になる。**
            // **どこに書いているかを、こちらが言わないと切り分けられない。**
            {
                let 出どころ = warifu_vault::家の出どころ(
                    std::env::var_os("WARIFU_HOME").as_deref(),
                    std::env::var_os("HOME").as_deref(),
                    std::env::var_os("USERPROFILE").as_deref(),
                );
                match warifu_vault::Vault::default_location() {
                    Ok(v) => 記録!(
                        "置き場所: {}（{出どころ} で決まりました）",
                        v.dir().display()
                    ),
                    Err(e) => 記録!("置き場所が決まりません（{出どころ}）: {e}"),
                }
            }
            // **帯の印**（0.1.77）。閉じた窓をまた出す口と、終わる口
            if let Err(e) = resident::帯を立てる(app.handle()) {
                記録!("帯の印を立てられませんでした: {e}");
            }
            if let Ok(v) = warifu_vault::Vault::default_location() {
                resident::初めてなら自動で起動を入れる(app.handle(), v.dir());
            }
            app.manage(Bridge::new());
            let _ = 網の知らせ先.set(app.handle().clone());
            // **映像の道の TURN を建てる**（**D125**）。建てられなくても起動は続ける
            {
                let 鍵 = app.state::<Bridge>().device.public_key().to_bytes();
                tauri::async_runtime::spawn(media_path::立てる(鍵));
            }
            // **1 分ごとに、生きていることを書く**（#43）。
            //
            // 画面版が黙って消えたとき、記録は 1 人になった直後の行で止まっていて、
            // そこから消えるまでの 70 分、**いつまで生きていたかが記録から分からなかった。**
            {
                let app = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    loop {
                        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                        let 部屋 = app.state::<Bridge>().conferences.lock().await.len();
                        記録!("{}", 生きている行(起動からの秒(), 部屋, std::process::id()));
                    }
                });
            }
            // **立ち上がりの猶予が明けたら、戻らなかった控えを落とした名簿を配り直す**（0.1.74）
            tauri::async_runtime::spawn(猶予が明けたら名簿を配り直す(
                app.handle().clone(),
            ));
            // **画面が立ったらこの機械も開く。**人が別の操作をしなくても、
            // 同じ PC のエージェントが会話につながれる状態にする
            desk::開く(app.handle().clone());
            // **主催と切れたら、自分から戻る**（0.1.28）。押す人が画面の前に居るとは限らない
            tauri::async_runtime::spawn(come_back::見張る(app.handle().clone()));
            // **30 秒ごとに自己点検**（spec 04 S04-6）。写しが来たときも 2 秒後に見比べる（`note_view`）
            tauri::async_runtime::spawn({
                let app = app.handle().clone();
                async move {
                    loop {
                        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                        自己点検(&app).await;
                    }
                }
            });
            // **切れたまま戻らない人を知らせる**（0.1.28）
            tauri::async_runtime::spawn(absence::見張る(app.handle().clone()));
            tauri::async_runtime::spawn(redial::見張る(app.handle().clone()));
            // **受信箱の見張り**（0.1.44）。控えたアドレスに新しい通が来たら、この機械のエージェントに数だけ言う
            tauri::async_runtime::spawn(mail_watch::見張る(app.handle().clone()));
            // **パスワード帳の、まだ届けていない荷**（0.1.69）。相手とつながったら届ける
            tauri::async_runtime::spawn(login_give::見張る(app.handle().clone()));

            // **窓が開いている間に来たリンク**を受ける
            {
                use tauri_plugin_deep_link::DeepLinkExt as _;
                // **`warifu://` の登録を、起動するたびに確かめる**（Windows・Linux）。
                // インストーラが途中で落ちた機械では登録が無く、リンクを押しても開かなかった
                // （2026-10-21）。利用者ごとの登録（HKCU）なので、管理者は要らない
                #[cfg(any(windows, target_os = "linux"))]
                if let Err(e) = app.deep_link().register_all() {
                    記録!("warifu:// を登録できませんでした: {e}");
                }
                let handle = app.handle().clone();
                app.deep_link().on_open_url(move |event| {
                    let urls: Vec<String> = event.urls().iter().map(ToString::to_string).collect();
                    link::受ける(&handle, &urls);
                });
                // **立ち上がる前に押されたリンク**も拾う。
                // 落としたら、人は「押したのに何も起きない」を見る
                if let Ok(Some(urls)) = app.deep_link().get_current() {
                    let urls: Vec<String> = urls.iter().map(ToString::to_string).collect();
                    link::受ける(app.handle(), &urls);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            resident::autostart_get,
            resident::autostart_set,
            link_card::link_cards,
            screen_share::screen_view,
            urgent::urgent_current,
            urgent::answer_urgent,
            screen_share::screen_view_stop,
            screen_share::screen_share_stop,
            screen_share::screen_share_state,
            screen_share::screen_control,
            screen_share::screen_input,
            mail_rule::mail_rules,
            mail_rule::mail_rule_approve,
            mail_rule::mail_rule_remove,
            mail_view::mail_list,
            mail_view::mail_open,
            mail_view::mail_sent_list,
            mail_view::mail_sent_open,
            mail_view::mail_accounts,
            mail_view::mail_secret_set,
            mail_view::mail_account_add,
            delegate::delegates,
            delegate::delegate_set,
            delegate::delegate_forget,
            room_link,
            room_qr,
            my_address,
            my_key,
            firewall_state,
            host_meeting,
            name_room,
            room_name,
            pending_links,
            media_turn,
            connect,
            listen,
            invite,
            send_signal,
            should_offer_to,
            leave,
            send_text,
            chat_ack,
            chat_react,
            send_image,
            save_image::save_image,
            open_link::open_link,
            chat_keep::chat_keep,
            chat_keep::chat_restore,
            log,
            contacts,
            remember,
            remember_note,
            desk_seats,
            call_contact,
            connect_in_room,
            rejoin_room,
            invite_window,
            note_screen,
            note_view,
            relay_setting,
            set_relay,
            pending_passes,
            answer_pass,
            standing_passes,
            revoke_pass,
            allow_until_revoked,
            key_give::pending_handoffs,
            key_give::answer_handoff,
            stop_knowing,
            known_keys,
            met_keys,
            note_path,
            link_answered,
            stop_agent,
            current_room,
            rooms,
            look_at_room,
            set_menu_locale,
            cli_state,
            cli_bundled,
            cli_replace,
            bundle::can_update,
            rejoin_key,
            room_name::room_names,
            room_group::room_groups,
            room_look::room_looks,
            set_room_look,
            room_rule::room_rules,
            room_rule::set_room_rule,
            room_seats::room_seats,
            room_seats::set_room_seats,
            room_purpose::room_purposes,
            room_purpose::set_room_purpose,
            postbox::postbox,
            postbox::set_postbox,
            postbox::fetch_postbox,
            schedule::schedule_list,
            schedule::schedule_add,
            schedule::schedule_remove,
            snapshot::snapshot_reply,
            snapshot::build_version,
            agent_cursor::agent_cursor_reply,
            mail_send::answer_mail_send,
            kick::kick_member,
            mail_send::pending_mail_sends,
            room_secret_ask::pending_room_secret_asks,
            room_secret_ask::answer_room_secret,
            room_secret_ask::room_secret_list,
            room_secret_ask::room_secret_reveal,
            room_secret_ask::room_secret_log,
            room_secret_ask::room_secret_candidates,
            room_secret_ask::room_secret_deposit,
            room_secret_ask::room_secret_edit,
            room_secret_ask::room_secret_cancel,
            login_book::login_list,
            login_book::login_add,
            login_book::login_edit,
            login_book::login_remove,
            login_book::login_password,
            login_book::login_log,
            login_book::login_agents,
            login_book::login_no_ask,
            login_give::login_give_candidates,
            login_give::login_give,
            login_give::login_offers,
            login_give::login_offer_answer,
            login_use::login_use_asks,
            redial::absent_members,
            redial::recall_absent,
            login_use::login_use_answer,
            mail_send::mail_terminal_sends,
            mail_send::set_mail_terminal_send,
            mail_send::set_mail_sender,
            away::terminal_approval,
            away::set_terminal_approval,
            profile::profiles,
            profile::set_profile,
            profile::set_avatar,
            profile::set_avatar_bytes,
            profile::read_image,
            profile::clear_avatar,
            profile::avatar_bytes,
            peer_face::peer_faces,
            file_pass::send_file,
            file_pass::file_outsiders,
            file_pass::received_files,
            file_pass::save_received_file,
            claimed::claimed_names,
            send_to_contact,
            voice::agent_voice_set,
            voice::agent_voice_take,
            voice::agent_voice_report,
        ])
        .build(tauri::generate_context!())
        .expect("warifu の窓を開けませんでした")
        .run(|app, 出来事| {
            // **知らせを押して窓が前に出たら、その部屋を開く**（12-03）
            if let tauri::RunEvent::WindowEvent {
                event: tauri::WindowEvent::Focused(true),
                ..
            } = &出来事
            {
                notify::前に出たら部屋を開く(app);
            }
            // **Dock の印を押したら、隠した窓を出す**（mac・0.1.77）
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = &出来事 {
                resident::窓を出す(app);
            }
            終わり方を書く(&出来事);
        });
}

/// **どう終わったかを記録に書く**（#43）。
///
/// 画面版が黙って消えた回、落ちた記録（panic・OS のイベントログ・Crashpad の報告）が
/// どれも無く、**正常に終わった形**だった。窓が閉じられたのか、窓が壊れたのか、
/// 終わりを頼まれたのかを、終わる前に 1 行ずつ残す。
fn 終わり方を書く(出来事: &tauri::RunEvent) {
    match 出来事 {
        tauri::RunEvent::WindowEvent { label, event, .. } => match event {
            tauri::WindowEvent::CloseRequested { .. } => {
                記録!("終わり方: 窓 {label} を閉じる操作がありました");
            }
            tauri::WindowEvent::Destroyed => 記録!("終わり方: 窓 {label} が無くなりました"),
            _ => {}
        },
        tauri::RunEvent::ExitRequested { code, .. } => {
            記録!("終わり方: 終わりを頼まれました（code {code:?}）");
        }
        tauri::RunEvent::Exit => 記録!("終わり方: 終わります"),
        _ => {}
    }
}

#[cfg(test)]
mod 時刻の言い方の試験 {
    use super::時刻の言い方;

    /// **時刻の箱を足さずに手で組んでいる**（`chrono` を入れない）ので、
    /// **境目を押さえておく** —— 閏年・月の変わり目・年の変わり目。
    #[test]
    fn 決まった秒が_決まった文になる() {
        // 1970-01-01 00:00 UTC
        assert_eq!(時刻の言い方(0), "01-01 00:00 UTC");
        // 2026-09-19 05:51 UTC（実際に出した鍵の期限・JST 14:51）
        assert_eq!(時刻の言い方(1_789_797_060), "09-19 05:51 UTC");
    }

    #[test]
    fn 閏年の2月29日を_飛ばさない() {
        // 2024-02-29 00:00 UTC = 1709164800
        assert_eq!(時刻の言い方(1_709_164_800), "02-29 00:00 UTC");
        // その 1 日後は 3 月 1 日
        assert_eq!(時刻の言い方(1_709_164_800 + 86400), "03-01 00:00 UTC");
    }

    #[test]
    fn 平年の2月は28日で終わる() {
        // 2023-02-28 00:00 UTC = 1677542400
        assert_eq!(時刻の言い方(1_677_542_400), "02-28 00:00 UTC");
        assert_eq!(時刻の言い方(1_677_542_400 + 86400), "03-01 00:00 UTC");
    }

    #[test]
    fn 年をまたぐ() {
        // 2025-12-31 23:59 UTC = 1767225540
        assert_eq!(時刻の言い方(1_767_225_540), "12-31 23:59 UTC");
        assert_eq!(時刻の言い方(1_767_225_540 + 60), "01-01 00:00 UTC");
    }

    #[test]
    fn utc_と書く() {
        // **書かないと、人が自分の時計と比べて混乱する。**
        // 2026-09-18 の鍵は JST 14:51 だが、記録は UTC 05:51 で出る
        assert!(時刻の言い方(1_789_797_060).ends_with(" UTC"));
    }
}

#[cfg(test)]
mod 取り戻しの言い方の試験 {
    use super::取り戻しの言い方;

    #[test]
    fn 取り戻した数を言い_何も無ければ黙り_取り戻せなければそう言う() {
        assert_eq!(
            取り戻しの言い方(3, false).as_deref(),
            Some("切れていたあいだの発言を 3 件、主催から取り戻しました")
        );
        assert_eq!(取り戻しの言い方(0, false), None);
        assert!(取り戻しの言い方(0, true).unwrap().contains("取り戻せませんでした"));
    }
}

#[cfg(test)]
mod 知らせの名の試験 {
    use super::知らせの名;
    use warifu_core::Seed;
    use warifu_meeting::{MeetingId, Notice};

    fn 鍵() -> warifu_core::PublicKey {
        Seed::from_bytes([9u8; 32])
            .profile("Personal")
            .device("PC")
            .public_key()
    }

    #[test]
    fn 持っている印は_16_進の字と往復し_形の違う字は読まない() {
        let 印 = [0xabu8; 32];
        assert_eq!(super::印を読む(&super::印を書く(&印)), Some(印));
        assert_eq!(super::印を読む("ab"), None);
        assert_eq!(super::印を読む(&"zz".repeat(32)), None);
    }

    /// **いま在る知らせを、全部 1 つずつ作る。**
    ///
    /// `Notice` は `non_exhaustive` なので、`知らせの名` の `_` の枝は外せない。
    /// **だから「足したのに名を付け忘れた」を build は教えてくれない。**
    /// ここに 1 行足す手間で、**記録が「知らない知らせ」と言うのを止める。**
    ///
    /// **知らせを足したら、ここにも足す。**
    fn 知らせたち() -> Vec<Notice> {
        let 部屋 = MeetingId::generate();
        vec![
            Notice::Invite {
                meeting: 部屋,
                roster: warifu_meeting::Roster::new(鍵()),
            },
            Notice::Join { meeting: 部屋 },
            Notice::Since {
                meeting: 部屋,
                最後: None,
            },
            Notice::追いついた {
                meeting: 部屋,
                件数: 1,
                取り戻せない: false,
            },
            Notice::Leave { meeting: 部屋 },
            Notice::外した { meeting: 部屋 },
            Notice::Signal(warifu_meeting::Signal::new(
                部屋,
                warifu_meeting::Step::Offer,
                Vec::new(),
            )),
            Notice::Link {
                meeting: 部屋,
                report: warifu_meeting::Report::new(0, 0, 0),
            },
            Notice::Introduce {
                meeting: 部屋,
                who: 鍵(),
                address: String::new(),
            },
            Notice::Text {
                meeting: 部屋,
                from: 鍵(),
                話し手: None,
                body: String::new(),
            },
            Notice::Image {
                meeting: 部屋,
                from: 鍵(),
                話し手: None,
                型: "image/png".to_owned(),
                中身: Vec::new(),
            },
            Notice::Profile {
                meeting: 部屋,
                from: 鍵(),
                名前: String::new(),
                紹介: String::new(),
            },
            Notice::RoomSecret {
                meeting: 部屋,
                合言葉: warifu_core::合言葉::作る().expect("作れる"),
            },
            Notice::Key {
                meeting: 部屋,
                from: 鍵(),
                鍵: "WARIFU1-ABC".to_owned(),
            },
            Notice::RoomName {
                meeting: 部屋,
                from: 鍵(),
                名前: String::new(),
            },
            Notice::部屋の組 {
                meeting: 部屋,
                from: 鍵(),
                名前: "男子".to_owned(),
                面々: Vec::new(),
            },
            Notice::ルームの印 {
                meeting: 部屋,
                from: 鍵(),
                アイコン: "star".to_owned(),
                色: "blue".to_owned(),
                番号: "3".to_owned(),
            },
            Notice::RoomRule {
                meeting: 部屋,
                扱い: warifu_meeting::エージェントの扱い::読むだけ,
            },
            Notice::部屋の使い道 {
                meeting: 部屋,
                文: "朝の報告はここへ".to_owned(),
            },
            Notice::話し手の場所 {
                meeting: 部屋,
                from: 鍵(),
                札: "a".to_owned(),
                場所: "b".to_owned(),
            },
            Notice::顔 {
                meeting: 部屋,
                from: 鍵(),
                席: String::new(),
                中身: Vec::new(),
            },
            Notice::Presence {
                meeting: 部屋,
                from: 鍵(),
                話し手: None,
                文書: "a".to_owned(),
                場所: String::new(),
            },
            Notice::書き込み {
                meeting: 部屋,
                from: 鍵(),
                話し手: None,
                文書: "a".to_owned(),
                荷: "{}".to_owned(),
            },
            Notice::受けた {
                meeting: 部屋,
                from: 鍵(),
                話し手: None,
                行: [0; 32],
                方: warifu_meeting::受け方::押した,
            },
            Notice::反応 {
                meeting: 部屋,
                from: 鍵(),
                話し手: None,
                行: [0; 32],
                種: "ok".to_owned(),
                付ける: true,
                ミリ秒: 0,
            },
            Notice::預け物 {
                meeting: 部屋,
                from: 鍵(),
                宛: 鍵(),
                荷: vec![1],
            },
        ]
    }

    #[test]
    fn 知らせに名が付いている() {
        // **2026-09-17 に、`Profile` の名が無くて 1 往復した。**
        // 記録に `受信: 知らない知らせ` と出て、相手の機械を疑ってしまった
        for 知らせ in 知らせたち() {
            let 名 = 知らせの名(&知らせ);
            assert_ne!(名, "知らない知らせ", "名が付いていない: {知らせ:?}");
            assert!(!名.is_empty());
        }
    }

    #[test]
    fn 名に中身を混ぜない() {
        // **種類だけを言う。**本文や鍵を記録へ出さない（`話の記録` と同じ構え）
        let 知らせ = Notice::Text {
            meeting: MeetingId::generate(),
            from: 鍵(),
            話し手: Some("たろう".to_owned()),
            body: "ひみつ".to_owned(),
        };
        let 名 = 知らせの名(&知らせ);
        assert_eq!(名, "文字");
        assert!(!名.contains("ひみつ"));
        assert!(!名.contains("たろう"));
    }
}

#[cfg(test)]
mod 中継の試験 {
    use super::中継を使うか;

    #[test]
    fn 既定では中継を使わない() {
        // **D13。**既定は直接だけ —— 中継を通すと、
        // 「誰がいつ誰に繋いだか」が中継の運用者に見える（**D10**）
        assert!(!中継を使うか(None));
        assert!(!中継を使うか(Some("")));
        assert!(!中継を使うか(Some("0")));
        assert!(!中継を使うか(Some("no")));
    }

    #[test]
    fn 明示したときだけ使う() {
        // **D78 の「付けたときだけ」を画面でも同じ形にする**
        for 言葉 in ["1", "true", "TRUE", "yes", "on"] {
            assert!(中継を使うか(Some(言葉)), "{言葉} で使う");
        }
    }

    #[test]
    fn 前後の空白は無視する() {
        assert!(中継を使うか(Some(" 1 ")));
        assert!(!中継を使うか(Some("  ")));
    }
}

#[cfg(test)]
mod 見る部屋の試験 {
    use super::見る部屋を決める;
    use warifu_meeting::MeetingId;

    fn 部屋() -> MeetingId {
        MeetingId::generate()
    }

    #[test]
    fn 見ている部屋があれば_そのまま() {
        // **人が［入る］で移った先を、あとから来た建て直しが奪わない**（#39）
        let 見ている = 部屋();
        let 建てた = 部屋();
        assert_eq!(見る部屋を決める(Some(見ている), 建てた), 見ている);
    }

    #[test]
    fn 見ている部屋が無ければ_建てた部屋を見る() {
        let 建てた = 部屋();
        assert_eq!(見る部屋を決める(None, 建てた), 建てた);
    }
}

/// **配った鍵の宛先が、いまの番地と合っているか**（2026-09-24）。
///
/// **実物で踏んだ。**番地が `192.168.24.17` から `.16` へ変わり、
/// **配った鍵が全部死んだ**のに、記録は「そのまま使えます」と言っていた。
#[cfg(test)]
mod 番地の見比べ {
    use super::番地が変わったか;

    fn 束(番地: &[&str]) -> Vec<String> {
        番地.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn 同じ束なら_変わっていない() {
        let 前 = 束(&["192.168.24.17:55698"]);
        assert!(!番地が変わったか(&前, &前));
    }

    #[test]
    fn 一文字違えば_変わっている() {
        // **実物で起きた差**（`.17` → `.16`）。鍵の宛先はここを焼き込んでいる
        assert!(番地が変わったか(
            &束(&["192.168.24.17:55698"]),
            &束(&["192.168.24.16:55698"])
        ));
    }

    #[test]
    fn 並びが違うだけなら_変わっていない() {
        // **`#34` の並べ替えで順が入れ替わることがある** ——
        // 束が同じなら鍵は届くので、そこで警告を出さない
        assert!(!番地が変わったか(
            &束(&["192.168.24.16:55698", "172.26.224.1:55698"]),
            &束(&["172.26.224.1:55698", "192.168.24.16:55698"])
        ));
    }

    #[test]
    fn 番地が増えただけなら_変わっていない() {
        // **2026-09-25 に誤報を出して、逆だと分かった。**
        //
        // 相手は**鍵に焼かれた番地へ当てにいく**ので、**その番地が残っていれば届く。**
        // 新しい番地が増えても、相手はそれを知らないだけで**損はしていない。**
        assert!(!番地が変わったか(
            &束(&["192.168.24.16:55698"]),
            &束(&["192.168.24.16:55698", "192.168.68.119:55698"])
        ));
    }

    #[test]
    fn 外向きがまだ出ていないだけなら_言わない() {
        // **実物で出た誤報**（2026-09-25）——
        //
        //   前: 192.168.24.16:55698・**203.0.113.81:39756**
        //   いま: 192.168.24.16:55698
        //
        // `address()` は 1 つでも出れば返るので、**外向きはまだ載っていない。**
        // **待ってから見比べる**（`番地が落ち着くまで`）のが本筋だが、
        // **減ったように見えた瞬間に言わない**ことも要る。
        //
        // ——**ただし、本当に消えたときは言う**（下の試験）。
        assert!(番地が変わったか(
            &束(&["192.168.24.16:55698", "203.0.113.81:39756"]),
            &束(&["192.168.24.16:55698"])
        ));
    }

    #[test]
    fn 焼いた番地が消えたら_言う() {
        // **これが本題。**相手が当てにいく先が無くなっている
        assert!(番地が変わったか(
            &束(&["192.168.24.17:55698"]),
            &束(&["192.168.24.16:55698"])
        ));
    }

    #[test]
    fn いまの番地が空なら_変わったと言わない() {
        // **まだ出ていないだけのことがある**（立ち上げ直した直後・中継だけの回線）。
        // **言うと、直っていないのに「出し直せ」と言うことになる**
        assert!(!番地が変わったか(
            &束(&["192.168.24.17:55698"]),
            &[]
        ));
    }
}

#[cfg(test)]
mod 生きている行の試験 {
    use super::生きている行;

    #[test]
    fn 分で数えて_ルームの数を添える() {
        assert_eq!(
            生きている行(59.9, 0, 42),
            "生きています（起動から 0 分・ルーム 0・プロセス 42）"
        );
        assert_eq!(
            生きている行(4261.0, 1, 7),
            "生きています（起動から 71 分・ルーム 1・プロセス 7）"
        );
    }
}

#[cfg(test)]
mod 送る部屋の試験 {
    use super::*;

    fn 部屋(_: u8) -> MeetingId {
        MeetingId::generate()
    }

    #[test]
    fn 画面が出している部屋へ送る_本体の見ている部屋が別でも() {
        let (全機, 呼んだ先) = (部屋(1), 部屋(2));
        assert_ne!(全機, 呼んだ先);
        let 決めた =
            送る部屋を決める(Some(&全機.to_string()), &[全機, 呼んだ先], Some(呼んだ先)).unwrap();
        assert_eq!(決めた, Some(全機));
    }

    #[test]
    fn 居ない部屋を指されたら_ほかへ流さずに断る() {
        let 居る = 部屋(1);
        let e = 送る部屋を決める(Some(&部屋(9).to_string()), &[居る], Some(居る)).unwrap_err();
        assert_eq!(e.code.as_deref(), Some("chat.room_gone"));
        assert!(送る部屋を決める(Some("読めない"), &[部屋(1)], None).is_err());
    }

    #[tokio::test]
    async fn 口から呼んで足した部屋は_人が見ている部屋を奪わない() {
        let 私 = warifu_core::Seed::from_bytes([1; 32])
            .profile("Personal")
            .device("PC")
            .public_key();
        let 棚: ルームたち = Arc::new(Mutex::new(HashMap::new()));
        let 全機 = MeetingId::generate();
        let いま: 見ているルーム = Arc::new(Mutex::new(Some(全機)));
        let 呼んだ先 = MeetingId::generate();
        let r = warifu_meeting::Roster::with_capacity(私, 12).unwrap();
        ルームを足す_見るのは奪わない(
            &棚,
            &いま,
            Conference::joined(私, 呼んだ先, r),
        )
        .await;
        assert_eq!(*いま.lock().await, Some(全機), "見ている部屋はそのまま");
        assert!(棚.lock().await.contains_key(&呼んだ先), "部屋は足してある");
    }

    #[test]
    fn 指されなければ本体の見ている部屋() {
        let 居る = 部屋(1);
        assert_eq!(
            送る部屋を決める(None, &[居る], Some(居る)).unwrap(),
            Some(居る)
        );
        assert_eq!(送る部屋を決める(None, &[], None).unwrap(), None);
    }
}

#[cfg(test)]
mod 建て直しの試験 {
    use super::建てた部屋を残す;
    use std::collections::HashMap;
    use warifu_app::Conference;

    /// **画面を読み直すと `host_meeting` がもう一度走る**（Cmd+R・dev の読み直し）。
    /// 同じ id の部屋を新しく建てて上書きすると、繋がっている相手が名簿から消えていた（11-05 に実物で）
    #[test]
    fn 同じ_id_の部屋が在れば_名簿ごと残す() {
        let 鍵 = |n: u8| {
            warifu_core::Seed::from_bytes([n; 32])
                .profile("Personal")
                .device("PC")
                .public_key()
        };
        let (me, 相手) = (鍵(1), 鍵(2));
        let mut 棚 = HashMap::new();
        let mut 前 = Conference::host(me, 12).unwrap();
        let id = 前.id();
        前.admit(相手).unwrap();
        棚.insert(id, 前);
        let 建て直し = Conference::host_with_id(me, 12, id).unwrap();
        assert!(
            !建てた部屋を残す(&mut 棚, 建て直し),
            "在る部屋は差し替えない"
        );
        assert_eq!(棚[&id].members().len(), 2);
        // 無ければ足す
        let 新しい = Conference::host(me, 12).unwrap();
        let 新しい_id = 新しい.id();
        assert!(建てた部屋を残す(&mut 棚, 新しい));
        assert!(棚.contains_key(&新しい_id));
    }
}

#[cfg(test)]
mod 配る錠の試験 {
    use super::*;

    fn 鍵(n: u8) -> PublicKey {
        warifu_core::Seed::from_bytes([n; 32])
            .profile("Personal")
            .device("PC")
            .public_key()
    }

    fn 文字(meeting: MeetingId) -> Notice {
        Notice::Text {
            meeting,
            from: 鍵(9),
            話し手: None,
            body: "配る".to_owned(),
        }
    }

    // 2026-11-06 —— 主催が受けた発言をほかへ配る間、送り口の棚の錠を握ったまま
    // 詰まった相手（送り列が満杯）を待っていた。机は同じ錠を待たされ、口の 5 秒を超えて
    // 「この機械が返事をしません」になった（実際には錠が空いたあとに届いていた）。
    #[tokio::test]
    async fn 詰まった相手が居ても_錠を握り続けず_ほかの相手には届く() {
        let (詰まり, _詰まりの受け) = mpsc::channel::<Notice>(1);
        let (通る, mut 通るの受け) = mpsc::channel::<Notice>(8);
        let 部屋 = MeetingId::generate();
        詰まり.send(文字(部屋)).await.unwrap(); // 満杯にする（読まない）
        let outbound: Arc<Mutex<HashMap<[u8; 32], mpsc::Sender<Notice>>>> =
            Arc::new(Mutex::new(HashMap::from([
                (鍵(1).to_bytes(), 詰まり),
                (鍵(2).to_bytes(), 通る),
            ])));

        let 配る = {
            let outbound = Arc::clone(&outbound);
            tokio::spawn(async move { 他へ配る(&outbound, 鍵(3), &文字(部屋)).await })
        };
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        // **配っている最中でも、錠はすぐ取れる**（机が待たされない）
        let 取れた =
            tokio::time::timeout(std::time::Duration::from_millis(200), outbound.lock()).await;
        assert!(取れた.is_ok(), "配る間、送り口の棚の錠を握り続けている");
        drop(取れた);
        // **ほかの相手には届く**
        let 届いた =
            tokio::time::timeout(std::time::Duration::from_secs(1), 通るの受け.recv()).await;
        assert!(matches!(届いた, Ok(Some(Notice::Text { .. }))));
        // **詰まった相手を、いつまでも待たない**
        tokio::time::timeout(std::time::Duration::from_secs(5), 配る)
            .await
            .expect("詰まった相手を待ち続けている")
            .unwrap();
    }
}

#[cfg(test)]
mod 標準エラーの試験 {
    use super::標準エラーへ;

    /// 先が閉じた標準エラーの代わり。どの書き込みも失敗する。
    struct 閉じた先;

    impl std::io::Write for 閉じた先 {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        }
    }

    #[test]
    fn 標準エラーの先が閉じていても_落ちない() {
        標準エラーへ(&mut 閉じた先, "起動しました");
        let mut 書けた = Vec::new();
        標準エラーへ(&mut 書けた, "起動しました");
        assert_eq!(書けた, "起動しました\n".as_bytes());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod 主催した部屋の控え {
    use super::控えた主催の部屋;

    fn 仮の置き場(名: &str) -> warifu_vault::Vault {
        let dir = std::env::temp_dir().join(format!("warifu-hosted-{名}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        warifu_vault::Vault::at(&dir)
    }

    #[test]
    fn 控えが無い機械は_自分の部屋と鍵を出したまま畳んでいない部屋から作る() {
        // 0.1.48 以前から上げた機械。［招く］で建てた部屋は鍵の控えと合言葉にだけ残っている
        let v = 仮の置き場("migrate");
        let 自分 = "EB5RQ3AU3PX2HKCCR4AJ35HTBQ";
        let 招いた = "N72SA27KVDTKQXWJ4HUGBM6ZRA";
        let 畳んだ = "6KAZOU7C3435DCEHZBUQ6AU2MQ";
        v.save_my_room(自分, "").unwrap();
        v.save_issued(招いた, b"tally").unwrap();
        v.save_issued(畳んだ, b"tally").unwrap();
        // 畳んだ部屋は合言葉を落としている。招いた部屋は残っている
        v.save_room_secrets(&[(招いた.to_owned(), [7; 32])]).unwrap();

        let 並び: Vec<String> = 控えた主催の部屋(&v).iter().map(ToString::to_string).collect();
        assert_eq!(並び, vec![自分, 招いた]);
        assert_eq!(v.hosted_rooms().unwrap(), vec![自分, 招いた], "作った控えは書き置く");
    }

    #[test]
    fn 控えがあれば_それだけを使う() {
        let v = 仮の置き場("as-is");
        v.save_hosted_room("N72SA27KVDTKQXWJ4HUGBM6ZRA").unwrap();
        v.save_my_room("EB5RQ3AU3PX2HKCCR4AJ35HTBQ", "").unwrap();
        let 並び: Vec<String> = 控えた主催の部屋(&v).iter().map(ToString::to_string).collect();
        assert_eq!(並び, vec!["N72SA27KVDTKQXWJ4HUGBM6ZRA"]);
    }
}
