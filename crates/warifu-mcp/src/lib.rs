//! 受信箱を MCP の口として出す。**すべての呼び出しが関所を通る。**
//!
//! ```text
//!   AI（MCP クライアント）
//!         │  tools/call
//!         ▼
//!   warifu-mcp（この層）
//!         │  **必ず** warifu-capability::Gate に尋ねる
//!         ▼
//!   Allow のときだけ warifu-read を読む ──▶ 返す
//! ```
//!
//! # 「人のように操作できる」ことと、「人の代わりに決められる」ことは別
//!
//! AI が受信箱を人のように扱えることが、この口の目的である。
//! **だが、何をしてよいかを AI が決めてよいわけではない。**
//!
//! だから **tool から関所を迂回する経路を 1 本も置いていない。**
//! 呼べば必ず [`warifu_capability::Gate::decide`] を通り、通らなければ何も返らない。
//! これが PRD §12-2 の「**モデルから直接 tool を呼ばせない / policy engine 経由**」にあたる。
//!
//! # 承認の口を出さない
//!
//! 規則の承認（`RuleStore::approve`）も札の発行（`Gate::issue`）も、**tool にしていない。**
//!
//! **待てる口を並べているのは意図である**（`chat_wait`）。
//! 覗きに行く口しか無いと、**エージェントは自分から気づけない** ——
//! 人が打っても黙ったままになる（2026-09-07 に実物で起きた）。
//! **道具として並んでいれば、エージェントは待つ。**
//!
//! 出した時点で、**AI が自分に許可を出せる。**
//! 生成と適用を分けた意味（`decisions.md` **D19** / **D24**）が、そこで消える。
//!
//! # 予定表は「空いているか」しか出さない
//!
//! `calendar_slots` が返すのは区間だけで、**予定の題名も場所も入らない**
//! （`warifu-calendar`）。何件返すかも**こちらが決める** — 相手に決めさせない。
//!
//! # 段ごとに札が要る
//!
//! 本文を読む（Level 3）札と、metadata を見る（Level 0）札は**別**である。
//! 関所の照合は完全一致なので、`inbox.open.raw` の札で `inbox.list` は通らない。

/// メールの添付をファイルに書き出す（`inbox_save`）。
pub mod attachment_save;
mod channel_mark;
mod chat;
pub mod dup_send;
mod followup;
mod handshake;
mod heard;
/// 届いた画像をファイルに書き出す（0.1.63・`chat_image` の `save_to`）。
pub mod image_save;
mod inflight;
pub mod mail_judge;
mod mail_reply;
mod owed;
mod purpose;
pub mod push;
mod read_budget;
mod reading;
mod seat_name;
mod server;
mod stale;
mod tools;

pub use chat::{Chat, 部屋の一覧の言い方};

/// **画面の前に居ないときの承認を、席が読める 1 行にする**（0.1.57）。`about` と `room_status` で同じ言い方。
#[must_use]
pub fn 離席中の承認の行(入っている: bool) -> String {
    if 入っている {
        "離席中の承認: 入っている（「離れていても通す」の札が出ている。人が Claude Code の確認で許せば、札と入れ替えが通る。メールの送信は、Claude Code に出る問い合わせで人が全文を見て選んだときだけ通る）".to_owned()
    } else {
        "離席中の承認: 切っている（札とメールの送信は、この PC の割符の画面で人が押す）".to_owned()
    }
}
pub use handshake::{握手へ戻す, 握手を待つ口};
pub use inflight::{呼びの札, 呼び中, 待つ上限, 閉じを待つ入力};
pub use server::{
    Warifu, subject, メールの口, メールの控え, 二重送信を見る手, 受信箱を汲む手, 建てた版,
    汲んだ送信済み, 規則を読む手, 送った時刻の言い方, 送信済みの通, 送信済みを汲む手,
    送信済みを開く手,
};
pub use tools::{
    AskArgs, AvatarArgs, CallArgs, ChangesArgs, ContactAddArgs, ContactNameArgs, ExportArgs,
    FileSaveArgs, FileSendArgs, ImageArgs, ImageSendArgs, InviteArgs, JoinArgs, JudgeArgs,
    KeyGiveArgs, LoginListArgs, LoginUseArgs, MailAccountAddArgs, MailAccountRemoveArgs,
    MailSendArgs, OpenArgs, OwedDismissArgs, ProfileArgs, ReactArgs, ReadArgs, RoomCreateArgs,
    RoomDescribeArgs, RoomGroupDeleteArgs, RoomGroupListArgs, RoomGroupSetArgs, RoomKickArgs,
    RoomLeaveArgs, RoomLookArgs, RoomRenameArgs, SaveArgs, SayArgs, ScreenArgs, SecretGetArgs,
    SecretListArgs, SecretWaitArgs, SentOpenArgs, SlotsArgs, StatusArgs, TakePassArgs, ToolError,
    UrgentArgs, VoiceArgs, WaitArgs, WaitPassArgs, 会話の画像を読む, 顔の画像を読む,
};

#[cfg(test)]
mod 離席中の承認の試験 {
    use super::離席中の承認の行;

    #[test]
    fn 入っているか切っているかを_1_行で言う() {
        assert!(離席中の承認の行(true).starts_with("離席中の承認: 入っている"));
        assert!(離席中の承認の行(false).starts_with("離席中の承認: 切っている"));
        assert!(!離席中の承認の行(true).contains('\n'));
    }
}
