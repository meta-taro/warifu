//! この端末に置いておくもの。**シードと、覚えた相手。**
//!
//! # なぜここが要るか
//!
//! これが無いと、**閉じるたびに別人になる。**自分の身元が毎回変われば、
//! 相手は「同じ人」だと分からない。**連絡先が成立しない**（`issues/010`）。
//!
//! # D2 との関係
//!
//! `decisions.md` **D2**（全端末を失った人間の Identity）は未決である。
//! だが**「この端末に置く」ことと「全部失ったときどう戻すか」は別の話**である。
//!
//! a（復旧しない）/ b（復旧フレーズ）/ c（分割して他人へ）/ d（別端末へ複製）/
//! e（預け先）—— **どれを既定に選んでも、この端末がシードを持っていること自体は変わらない。**
//! 持っていなければ動かないからである。D2 が決めるのは**失ったときの戻し方**であって、
//! **平常時の置き場所ではない。**
//!
//! したがってここは D2 の先取りではない。**扱う対象（32 byte）も D2 の追記どおり変えていない。**
//!
//! # 置き方
//!
//! ```text
//! <置き場所>/            0700
//!   seed                 0600  warifu-seed-v1 ＋ base32 52 文字
//!   contacts.tsv         0600  warifu-contacts-v2 ＋ 1 行 1 人（v1 も読める）
//!   known.tsv            0600  warifu-known-v1 ＋ 1 行 1 公開鍵
//! ```
//!
//! **名簿と知り合いは別のファイルにする。**
//! 名簿（`contacts.tsv`）は**表示のため**の呼び名で、
//! 知り合い（`known.tsv`）は**戸口が通してよいかを決めるため**である。
//! 同じにすると、呼び名を消した瞬間に相手が入れなくなる（`issues/010`）。
//!
//! 版を先頭に書いてあるのは、**別のファイルを間違って読まない**ため、
//! そして形を変えるときに**古いものを黙って壊さない**ためである。

#![forbid(unsafe_code)]

mod avatar;
mod contacts;
mod delegate;
mod error;
mod login_use;
pub use login_use::{
    LOGIN_LOG_MAX, LOGIN_QUEUE_MAX, LoginAgentMark, LoginLog, LoginMark, LoginParcel,
};
mod mail_judgments;
pub use mail_judgments::{JUDGE_REASON_MAX, MailJudgment};
mod mail_folders;
pub use mail_folders::{MAIL_FOLDERS_MAX, MailFolders};
mod mail_plan;
pub use mail_plan::{MAIL_IMAP_PORT, MailPlan, plan_mail_account};
mod mail_senders;
pub use mail_senders::MAIL_SENDERS_MAX;
mod profile;
mod room_looks;
pub use room_looks::ルームの印;
mod room_secret;
pub use room_secret::{ROOM_SECRET_LOG_MAX, RoomSecretBundle, RoomSecretCopy, RoomSecretLog};
mod schedule;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use warifu_core::{PublicKey, Seed, base32};
use zeroize::Zeroize as _;

pub use avatar::{
    AVATAR_MAX_BYTES, AVATAR_MAX_SIDE, BadImage, 相手の顔のファイル名, 相手の顔のファイル名を読む,
    顔として読む, 顔のファイル名,
};
pub use contacts::{Contact, Contacts, NOTE_MAX};
pub use delegate::{DELEGATE_DEFAULT_SECS, DELEGATE_MAX, Delegate, 任せているか};
pub use error::Error;
pub use profile::{BIO_MAX, Bad, NAME_MAX, Profile, Profiles, Who};
pub use schedule::{Appointment, SCHEDULE_NOTE_MAX, TITLE_MAX};

/// 環境変数でこの場所を差し替えられる。**別の身元で試すときに使う。**
pub const HOME_ENV: &str = "WARIFU_HOME";

/// **家はどこか。**`HOME` が無ければ `USERPROFILE` を見る。
///
/// **Windows の画面には `HOME` が無い。**
///
/// 2026-09-12、Windows で踏んだ —— **画面からルームに入れなかった。**
/// 押した直後に題が変わるので押下は拾われているのに、**相手には 1 件も届いていない**
/// （主催側のログに `待受: 誰かが来た` が出ない）。同じ鍵を `warifu.exe` に渡すと
/// **1 秒で繋がる。**シェル（Git Bash など）は `HOME` を立てるが、
/// **エクスプローラから開いた画面には無い。**
///
/// **`HOME` を先に見る** —— すでに入っている人の身元を動かさないため。
#[must_use]
pub fn 家を決める(home: Option<&OsStr>, userprofile: Option<&OsStr>) -> Option<PathBuf> {
    let 使える = |値: Option<&OsStr>| 値.filter(|v| !v.is_empty()).map(PathBuf::from);
    使える(home).or_else(|| 使える(userprofile))
}

/// **どれで家が決まったか。**記録に出すためだけのもの（**#22**・2026-09-15）。
///
/// Windows で `rejoin.tsv` が見つからなかった。
/// **書けてはいて、人が見ている所とは別だった**という筋がありうる ——
/// `HOME` を先に見るので、**端末から起動すると `USERPROFILE` とは別の所になる**
/// （すぐ上の注釈のとおり）。**どちらで決まったかを、記録に出せば迷わない。**
#[must_use]
pub fn 家の出どころ(
    warifu_home: Option<&OsStr>,
    home: Option<&OsStr>,
    userprofile: Option<&OsStr>,
) -> &'static str {
    let 使える = |値: Option<&OsStr>| 値.is_some_and(|v| !v.is_empty());
    if 使える(warifu_home) {
        "WARIFU_HOME"
    } else if 使える(home) {
        "HOME"
    } else if 使える(userprofile) {
        "USERPROFILE"
    } else {
        "どれも無い"
    }
}

/// **画面が使う置き場所**を、家から決める。`WARIFU_HOME` は見ない。
#[must_use]
pub fn 画面の置き場所(home: &Path) -> PathBuf {
    // **区切りを 1 つずつ足す。**"a/b/c" を丸ごと渡すと、Windows で
    // **`C:\Users\x\.local/share/warifu` のように混ざる**（2026-09-16・実測）——
    // **動きはするが、人が見て「壊れている？」と思う。**記録に出す値なので揃える
    if cfg!(target_os = "macos") {
        home.join("Library")
            .join("Application Support")
            .join("warifu")
    } else {
        home.join(".local").join("share").join("warifu")
    }
}

/// **改行を含む文を、TSV の 1 欄に収める**（`\` → `\\`・改行 → `\n`・タブ → 空白）。
fn 一行にする(文: &str) -> String {
    let mut out = String::with_capacity(文.len());
    for c in 文.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' | '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// [`一行にする`] を戻す。知らない `\x` はそのまま残す。
fn 一行から戻す(欄: &str) -> String {
    let mut out = String::with_capacity(欄.len());
    let mut 字 = 欄.chars();
    while let Some(c) = 字.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match 字.next() {
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(x) => {
                out.push('\\');
                out.push(x);
            }
            None => out.push('\\'),
        }
    }
    out
}

const SEED_HEADER: &str = "warifu-seed-v1";
/// 3 欄（鍵・呼び名・覚えた日）。**読めるが、もう書かない。**
const CONTACTS_HEADER_V1: &str = "warifu-contacts-v1";
/// 4 欄（＋ 最後に繋がった住所）。**書くのは必ずこちら。**
///
/// v1 のまま欄を足すと、**古い実行ファイルが新しいファイルを読んだとき、
/// 見出しは合っているのに全行が捨てられる**（連絡先が 0 件になった理由が読めない）。
/// 版を上げれば、古い実行ファイルは「見出しが違います」で**止まる。**
/// **止まるほうがよい。**版を先頭に書いてあるのは、まさにこのためである。
const CONTACTS_HEADER_V2: &str = "warifu-contacts-v2";
/// 5 欄目に**こちらが書いた覚え書き**を足した版（2026-09-08）。
///
/// 「どの機械の、何をするエージェントか」を人が自分の言葉で残せるようにした
/// （2026-09-08）。**v1 / v2 も読める。**書くときは必ずこれ。
const CONTACTS_HEADER_V3: &str = "warifu-contacts-v3";
const KNOWN_HEADER: &str = "warifu-known-v1";
/// 会った相手の住所の見出し（0.1.32）。**呼び名の無い相手**を、鍵の頭で呼び直すため。
const MET_HEADER: &str = "warifu-met-v1";

/// 予定の見出し。**中身は 4 欄**（始まり・終わり・題・覚え書き）。
const SCHEDULE_HEADER: &str = "warifu-schedule-v1";

/// 主催しているルームの見出し。**中身は 2 欄**（id・名前）。
const MY_ROOM_HEADER: &str = "warifu-room-v1";
/// **主催した部屋**の見出し（0.1.49）。中身は 1 欄（ルーム id）。
const HOSTED_ROOMS_HEADER: &str = "warifu-hosted-rooms-v1";
/// **主催した部屋の名簿**の見出し（0.1.67）。中身は 2 欄（ルーム id・入っている相手の鍵）。
const HOSTED_MEMBERS_HEADER: &str = "warifu-hosted-members-v1";
const HOSTED_LIVE_HEADER: &str = "warifu-hosted-live-v1";
/// **部屋の組**の見出し（0.1.67）。中身は 3 欄以上（ルーム id・組の名前・入れた呼び名を 1 欄ずつ）。
const ROOM_GROUPS_HEADER: &str = "warifu-room-groups-v1";
/// **帰り道**の見出し。**中身は 2 欄**（ルーム id・入るのに使ったルームキー）。
const REJOIN_HEADER: &str = "warifu-rejoin-v1";
/// **ルームの名前**の見出し（0.1.28）。中身は 2 欄（ルーム id・名前）。
const ROOM_NAMES_HEADER: &str = "warifu-room-names-v1";
/// **名前を持つルームの上限。**古いものから落とす（使い終わった名前を溜めない）。
pub const ROOM_NAMES_MAX: usize = 64;
/// ルームでのエージェントの扱いのファイルの見出し（0.1.52）。
const ROOM_RULES_HEADER: &str = "warifu-room-rules-v1";
/// ルームごとに連れて入る席。1 欄目がルーム id、2 欄目から先が席の呼び方（席が無ければ 1 欄だけ）。
const ROOM_SEATS_HEADER: &str = "warifu-room-seats-v1";
/// 部屋の使い道（0.1.69）。2 欄（部屋の id・文）。文の改行と `\` は `\n`・`\\` に書き換えて 1 行に収める。
const ROOM_PURPOSES_HEADER: &str = "warifu-room-purposes-v1";
/// 端末の許可で送るメールの口の見出し（0.1.53）。
const MAIL_TERMINAL_SEND_HEADER: &str = "warifu-mail-terminal-send-v1";
/// 画面の前に居ないとき、道具の許可で通すかの見出し（0.1.55）。
const TERMINAL_APPROVAL_HEADER: &str = "warifu-terminal-approval-v1";
/// **帰り道を持つ上限。**鍵は秘密なので、際限なく溜めない（古いものから落とす）。
///
/// 1 つの機械が入るルームの数としては十分に大きい。
pub const REJOIN_MAX: usize = 16;

/// 持っている印のファイルの見出し。
const SEEN_HEADER: &str = "warifu-seen-v1";

/// 印を覚えておく部屋の数。超えたら古い部屋から落とす。
pub const SEEN_MAX: usize = 32;
/// **主催が出した割符の控え**（**#38**・2026-09-16）。
///
/// 1 行に `<ルーム id>\t<base32 の割符>`。**割符には secret が入っている**ので 0600。
const ISSUED_HEADER: &str = "warifu-issued-v1";

/// 待っていた口の控えの見出し（**#38 の残り半分**）。
const PORT_HEADER: &str = "warifu-port-v1";

/// **出した鍵に焼いた番地**の見出し（2026-09-24）。
const ISSUED_ADDRS_HEADER: &str = "warifu-issued-addrs-v1";

/// 中継を使うかの控えの見出し（**#5**・2026-09-18）。
const RELAY_HEADER: &str = "warifu-relay-v1";
const RELAY_SERVER_HEADER: &str = "warifu-relay-server-v1";
const MAIL_HEADER: &str = "warifu-mail-v3";
/// 0.1.44 の控え（種類の欄が無い）。読めるが、書くときは v3 にする。
const MAIL_HEADER_V2: &str = "warifu-mail-v2";

/// メールの口の種類（0.1.45）。**読むか・送るか**が違う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailKind {
    /// IMAP で読み、SMTP で送る（送るのは 0.1.75 から）。送る先は IMAP のホストから決める（[`smtp_host_for`]）。
    Imap,
    /// Gmail（Google Workspace を含む）。IMAP で読み、SMTP で送る。同じアプリパスワード 1 つ。
    Gmail,
    /// Resend。API で送るだけ（受信箱は無い）。
    Resend,
}

impl MailKind {
    /// 控えに書く名前。
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Imap => "imap",
            Self::Gmail => "gmail",
            Self::Resend => "resend",
        }
    }

    /// 名前から。知らない名前は `None`。
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "imap" => Some(Self::Imap),
            "gmail" => Some(Self::Gmail),
            "resend" => Some(Self::Resend),
            _ => None,
        }
    }

    /// 受信箱を読めるか。
    #[must_use]
    pub const fn reads(self) -> bool {
        matches!(self, Self::Imap | Self::Gmail)
    }

    /// 送れるか（送る口そのものは 0.1.46 以降・imap は 0.1.75 から）。
    #[must_use]
    pub const fn sends(self) -> bool {
        true
    }

    /// 秘密（パスワード・API キー）を置くキーチェーンのサービスの名。受信箱と送る口を混ぜない。
    #[must_use]
    pub const fn secret_service(self) -> &'static str {
        match self {
            Self::Imap | Self::Gmail => "warifu-mail",
            Self::Resend => "warifu-resend",
        }
    }

    /// v2 の控え（種類が無い）を読むときの決め方。Gmail の繋ぎ先なら Gmail、ほかは IMAP。
    fn from_host(host: &str) -> Self {
        let h = host.trim().to_ascii_lowercase();
        if h == "imap.gmail.com" || h == "imap.googlemail.com" {
            Self::Gmail
        } else {
            Self::Imap
        }
    }
}

/// **新しい通が来たとき、この機械のエージェントへどう知らせるか**（0.1.46）。
///
/// 控えの 5 つ目の欄。欄が無い控え（0.1.45 まで）は [`MailNotify::Important`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MailNotify {
    /// 新しい通はすべて知らせる。
    All,
    /// 人が見るべき札（受注・問い合わせ・請求・未分類・なりすまし疑い）だけ知らせる。
    #[default]
    Important,
    /// 見張らない（知らせない）。
    Off,
}

impl MailNotify {
    /// 控えに書く名前。
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Important => "important",
            Self::Off => "none",
        }
    }

    /// 名前から。知らない名前は `None`。
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "all" => Some(Self::All),
            "important" => Some(Self::Important),
            "none" => Some(Self::Off),
            _ => None,
        }
    }
}

/// 控えたメールの繋ぎ先 1 つ（0.1.44）。**パスワードは入らない**（キーチェーンにある）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailAccount {
    /// IMAP のホスト。
    pub host: String,
    /// ポート。
    pub port: u16,
    /// 利用者（メールアドレス）。
    pub user: String,
    /// 種類（0.1.45）。
    pub kind: MailKind,
    /// 新しい通の知らせ方（0.1.46）。
    pub notify: MailNotify,
    /// どの箱を読むか（0.1.69）。欄の無い控えは受信箱だけ（今までと同じ）。
    pub folders: MailFolders,
}

/// SMTP のポート（はじめから TLS）。Gmail も imap の口もこれで送る。
pub const MAIL_SMTP_PORT: u16 = 465;

/// **IMAP のホストから、SMTP で送る先のホストを決める**（純粋・0.1.75）。
///
/// 頭が `imap.` なら `smtp.` に替え、ほかは同じホスト（受信と送信が同じホストのメール）。
/// 控えに送る先の欄を足さない —— 控えの形を変えると、古い版の割符が控えを読めなくなる。
#[must_use]
pub fn smtp_host_for(imap_host: &str) -> String {
    let h = imap_host.trim();
    match h.get(..5) {
        Some(頭) if 頭.eq_ignore_ascii_case("imap.") => format!("smtp.{}", &h[5..]),
        _ => h.to_owned(),
    }
}

impl MailAccount {
    /// **SMTP で送る先**（ホスト・ポート）。Gmail は `smtp.gmail.com`、imap は [`smtp_host_for`]、
    /// resend は SMTP を使わないので `None`（0.1.75）。
    #[must_use]
    pub fn smtp_target(&self) -> Option<(String, u16)> {
        match self.kind {
            MailKind::Gmail => Some(("smtp.gmail.com".to_owned(), MAIL_SMTP_PORT)),
            MailKind::Imap => Some((smtp_host_for(&self.host), MAIL_SMTP_PORT)),
            MailKind::Resend => None,
        }
    }
}

/// 部屋の合言葉の控えの見出し（**D118**）。
const ROOM_SECRET_HEADER: &str = "warifu-room-secret-v1";

/// 人が答えた札の控えの見出し（**D119**）。
const PASS_HEADER: &str = "warifu-pass-v1";
/// プロフィール。**この端末の人と、この端末の AI が名乗るもの。**
const PROFILES_HEADER: &str = "warifu-profiles-v1";
/// 預かり所の宛先。**1 つだけ。**人が書き、割符が拾ってこない。
const POSTBOX_HEADER: &str = "warifu-postbox-v1";
/// base32 にした 32 byte の長さ。
const SEED_TEXT_LEN: usize = 52;

/// 置き場所。
#[derive(Debug, Clone)]
pub struct Vault {
    dir: PathBuf,
}

impl Vault {
    /// 場所を指して開く。**この時点では何も作らない。**
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// 既定の置き場所。`WARIFU_HOME` があればそちらを使う。
    ///
    /// # Errors
    /// 置き場所を決められないとき [`Error::Io`]。
    pub fn default_location() -> Result<Self, Error> {
        if let Some(custom) = std::env::var_os(HOME_ENV) {
            return Ok(Self::at(PathBuf::from(custom)));
        }
        let home = 家を決める(
            std::env::var_os("HOME").as_deref(),
            std::env::var_os("USERPROFILE").as_deref(),
        )
        .ok_or_else(|| Error::Io {
            path: PathBuf::from("$HOME"),
            doing: "置き場所を決める",
            source: std::io::Error::other("HOME も USERPROFILE も設定されていません"),
        })?;
        Ok(Self::at(画面の置き場所(&home)))
    }

    /// 置き場所そのもの。
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// **画面（GUI）が使う置き場所。**`WARIFU_HOME` を見ない。
    ///
    /// `warifu id` が「**いま自分が名乗る鍵は、画面と同じか**」を自分で確かめるために要る。
    /// 2026-09-12。52 文字の base32 を目で突き合わせるのは、人が間違える所である。
    /// 頭と尻だけ見て「同じ」と判断してしまう。
    ///
    /// # Errors
    /// `HOME` が無いとき。
    pub fn screen_location() -> Result<Self, Error> {
        let home = 家を決める(
            std::env::var_os("HOME").as_deref(),
            std::env::var_os("USERPROFILE").as_deref(),
        )
        .ok_or_else(|| Error::Io {
            path: PathBuf::from("$HOME"),
            doing: "置き場所を決める",
            source: std::io::Error::other("HOME も USERPROFILE も設定されていません"),
        })?;
        Ok(Self::at(画面の置き場所(&home)))
    }

    /// シードのある場所。
    #[must_use]
    pub fn seed_path(&self) -> PathBuf {
        self.dir.join("seed")
    }

    /// 名簿のある場所。
    #[must_use]
    pub fn contacts_path(&self) -> PathBuf {
        self.dir.join("contacts.tsv")
    }

    /// 戸口の知り合いのある場所。
    #[must_use]
    pub fn known_path(&self) -> PathBuf {
        self.dir.join("known.tsv")
    }

    /// 預かり所の宛先のある場所。
    #[must_use]
    pub fn postbox_path(&self) -> PathBuf {
        self.dir.join("postbox.txt")
    }

    /// プロフィールのある場所。
    #[must_use]
    pub fn profiles_path(&self) -> PathBuf {
        self.dir.join("profiles.tsv")
    }

    /// 差し替えた顔を置く所。
    ///
    /// **画像はここにしか置かない。**外の場所を指させると、
    /// 消えた・入れ替わったファイルを指したまま配ることになる。
    #[must_use]
    pub fn avatars_dir(&self) -> PathBuf {
        self.dir.join("avatars")
    }

    /// 身元がもうあるか。
    #[must_use]
    pub fn has_seed(&self) -> bool {
        self.seed_path().exists()
    }

    /// シードを取り出す。**無ければ作って置く。**
    ///
    /// # Errors
    /// 他人にも読める置き方なら [`Error::Exposed`]、
    /// 中身が読めなければ [`Error::Malformed`]（**黙って作り直さない**）。
    pub fn open_seed(&self) -> Result<Seed, Error> {
        let path = self.seed_path();
        if !path.exists() {
            let seed = Seed::generate().map_err(|_| Error::Rng)?;
            self.write_seed(&seed)?;
            return Ok(seed);
        }
        ensure_private(&path)?;
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "シードを読む"))?;
        parse_seed(&path, &text)
    }

    /// 復旧フレーズ（base32 52 文字）。
    ///
    /// **これを渡せば、渡した相手がこの身元になれる。**
    /// 画面に出す・ログへ書く・通信へ載せることをしない。
    ///
    /// # Errors
    /// シードを取り出せないとき。
    pub fn recovery_phrase(&self) -> Result<String, Error> {
        let seed = self.open_seed()?;
        let mut bytes = seed.to_bytes();
        let text = base32::encode(&bytes);
        bytes.zeroize();
        Ok(text)
    }

    /// 復旧フレーズから身元を戻す。
    ///
    /// # Errors
    /// もう身元があるとき [`Error::AlreadyExists`]（**上書きしない**）、
    /// フレーズが読めないとき [`Error::Malformed`]。
    pub fn restore(&self, phrase: &str) -> Result<(), Error> {
        let path = self.seed_path();
        if path.exists() {
            return Err(Error::AlreadyExists { path });
        }
        let seed = parse_phrase(&path, phrase)?;
        self.write_seed(&seed)
    }

    /// 覚えた相手を読む。**まだ無ければ空の名簿。**
    ///
    /// 読めない行は捨てて、[`Contacts::skipped`] に数を残す —— 1 行の破損で
    /// **覚えた相手を全部失う**のは代償が大きすぎる。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn contacts(&self) -> Result<Contacts, Error> {
        let path = self.contacts_path();
        if !path.exists() {
            return Ok(Contacts::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "名簿を読む"))?;
        parse_contacts(&path, &text)
    }

    /// 覚えた相手を書き出す。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    /// 覚えた相手を書き出す。**書くのは必ず新しい版。**
    ///
    /// 移行のための別の命令を作らない。**次に何か書き換えたときに上がる。**
    /// 読むだけのつもりの呼び出しがファイルへ触るのは筋が悪い
    /// （`contacts()` が読み取りに徹している形も壊れる）。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_contacts(&self, contacts: &Contacts) -> Result<(), Error> {
        let mut out = String::from(CONTACTS_HEADER_V3);
        out.push('\n');
        for c in contacts.iter() {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\n",
                c.key(),
                c.label(),
                c.added_at(),
                c.address().unwrap_or_default(),
                c.note()
            ));
        }
        self.write_private(&self.contacts_path(), &out, "名簿を書く")
    }

    /// 主催しているルームのファイル。
    #[must_use]
    pub fn my_room_path(&self) -> PathBuf {
        self.dir.join("room.tsv")
    }

    /// 主催しているルーム（id と名前）。**まだ無ければ [`None`]。**
    ///
    /// **ルーム id を持ち越すために置く**（2026-09-11）——
    /// 起動ごとに id が変わると、付けた名前も、渡した鍵の指す先も持ち越せない。
    /// **一回性は崩れない**（D12。割符は鍵ごとに 1 回）。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn my_room(&self) -> Result<Option<(String, String)>, Error> {
        let path = self.my_room_path();
        if !path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "ルームを読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != MY_ROOM_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{MY_ROOM_HEADER} を待っていました）"),
            ));
        }
        let Some(行) = lines.find(|l| !l.trim().is_empty()) else {
            return Ok(None);
        };
        let mut 欄 = 行.split('\t');
        let id = 欄.next().unwrap_or_default().trim().to_owned();
        if id.is_empty() {
            return Ok(None);
        }
        let 名前 = 欄.next().unwrap_or_default().trim().to_owned();
        Ok(Some((id, 名前)))
    }

    /// 主催しているルームを書き置く。**名前は空でもよい**（あとから付けられる）。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_my_room(&self, id: &str, 名前: &str) -> Result<(), Error> {
        // **人が書いた名前を、そのままファイルへ流さない**（TSV が崩れる）
        let 安全: String = 名前
            .chars()
            .map(|c| {
                if c == '\t' || c == '\n' || c == '\r' {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        let out = format!("{MY_ROOM_HEADER}\n{}\t{}\n", id.trim(), 安全.trim());
        self.write_private(&self.my_room_path(), &out, "ルームを書く")
    }

    /// **主催した部屋**のファイル（0.1.49）。
    #[must_use]
    pub fn hosted_rooms_path(&self) -> PathBuf {
        self.dir.join("hosted-rooms.tsv")
    }

    /// **主催した部屋の id を、建てた順に**（0.1.49）。無ければ空。
    ///
    /// `room.tsv` は「自分の部屋」1 つしか持たない。［招く］で建てた 2 つめ以降の部屋は
    /// 起動し直すと消え、外の客の帰り道が指す先が無くなった（11-10）。
    /// **起動したら、ここにある部屋を全部同じ id で建て直す。**
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn hosted_rooms(&self) -> Result<Vec<String>, Error> {
        let path = self.hosted_rooms_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "主催した部屋を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != HOSTED_ROOMS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{HOSTED_ROOMS_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .map(|行| 行.split('\t').next().unwrap_or_default().trim().to_owned())
            .filter(|id| !id.is_empty())
            .collect())
    }

    /// 主催した部屋を書き置く。**既にあれば何もしない**（並びは建てた順のまま）。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_hosted_room(&self, id: &str) -> Result<(), Error> {
        let id: String = id.chars().filter(|c| !c.is_whitespace()).collect();
        if id.is_empty() {
            return Ok(());
        }
        let mut 並び = self.hosted_rooms()?;
        if 並び.contains(&id) {
            return Ok(());
        }
        並び.push(id);
        self.主催した部屋を書く(&並び)
    }

    /// **畳んだ部屋を忘れる**（0.1.49）。最後の 1 つを忘れたらファイルごと消す。
    ///
    /// # Errors
    /// 読めない・書けない・消せないとき。**無いのは失敗ではない。**
    pub fn forget_hosted_room(&self, id: &str) -> Result<(), Error> {
        let mut 並び = self.hosted_rooms()?;
        並び.retain(|部屋| 部屋 != id.trim());
        if 並び.is_empty() {
            let path = self.hosted_rooms_path();
            return match fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(Error::io(&path, "主催した部屋を消す")(e)),
            };
        }
        self.主催した部屋を書く(&並び)
    }

    fn 主催した部屋を書く(&self, 並び: &[String]) -> Result<(), Error> {
        let mut out = format!("{HOSTED_ROOMS_HEADER}\n");
        for id in 並び {
            out.push_str(&format!("{id}\n"));
        }
        self.write_private(&self.hosted_rooms_path(), &out, "主催した部屋を書く")
    }

    /// **主催した部屋の名簿**のファイル（0.1.67）。
    #[must_use]
    pub fn hosted_members_path(&self) -> PathBuf {
        self.dir.join("hosted-members.tsv")
    }

    /// **主催した部屋の名簿**（ルーム id と、入っている相手の鍵）。無ければ空。
    ///
    /// 主催が立ち上げ直すと、部屋は同じ id で建て直すが名簿は空で始まっていた。
    /// 戻ってきた客を「名簿に居ない」と断り、客が入り直すまで 2 分ほど戻れなかった（12-02）。
    /// **建て直すときに、ここにある相手を名簿へ戻す。**外した相手はここから消えているので戻らない。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn hosted_members(&self) -> Result<Vec<(String, String)>, Error> {
        let path = self.hosted_members_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text =
            fs::read_to_string(&path).map_err(Error::io(&path, "主催した部屋の名簿を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != HOSTED_MEMBERS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{HOSTED_MEMBERS_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let 部屋 = 欄.next()?.trim();
                let 鍵 = 欄.next()?.trim();
                (!部屋.is_empty() && !鍵.is_empty()).then(|| (部屋.to_owned(), 鍵.to_owned()))
            })
            .collect())
    }

    /// その部屋の名簿を、**いまの面々で置き換える**。空なら、その部屋の行を消す。
    /// 最後の部屋の行が消えたらファイルごと消す。
    ///
    /// # Errors
    /// 読めない・書けない・消せないとき。
    pub fn save_hosted_members(&self, 部屋: &str, 面々: &[String]) -> Result<(), Error> {
        let 部屋 = 部屋.trim();
        let mut 行たち: Vec<(String, String)> = self
            .hosted_members()?
            .into_iter()
            .filter(|(id, _)| id != 部屋)
            .collect();
        for 鍵 in 面々 {
            let 鍵: String = 鍵.chars().filter(|c| !c.is_whitespace()).collect();
            if !鍵.is_empty() && !行たち.iter().any(|(id, k)| id == 部屋 && *k == 鍵) {
                行たち.push((部屋.to_owned(), 鍵));
            }
        }
        let path = self.hosted_members_path();
        if 行たち.is_empty() {
            return match fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(Error::io(&path, "主催した部屋の名簿を消す")(e)),
            };
        }
        let mut out = format!("{HOSTED_MEMBERS_HEADER}\n");
        for (id, 鍵) in &行たち {
            out.push_str(&format!("{id}\t{鍵}\n"));
        }
        self.write_private(&path, &out, "主催した部屋の名簿を書く")
    }

    /// その部屋の名簿に 1 人足す（入った・0.1.67）。既に居れば何もしない。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn add_hosted_member(&self, 部屋: &str, 鍵: &str) -> Result<(), Error> {
        let mut 面々 = self.hosted_members_of(部屋)?;
        if 面々.iter().any(|k| k == 鍵.trim()) {
            return Ok(());
        }
        面々.push(鍵.trim().to_owned());
        self.save_hosted_members(部屋, &面々)
    }

    /// その部屋の名簿から 1 人外す（抜けた・外した・0.1.67）。居なければ何もしない。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn forget_hosted_member(&self, 部屋: &str, 鍵: &str) -> Result<(), Error> {
        let 面々 = self.hosted_members_of(部屋)?;
        if !面々.iter().any(|k| k == 鍵.trim()) {
            return Ok(());
        }
        let 残す: Vec<String> = 面々.into_iter().filter(|k| k != 鍵.trim()).collect();
        self.save_hosted_members(部屋, &残す)
    }

    /// その部屋の名簿（入った順）。
    ///
    /// # Errors
    /// 読めないとき。
    pub fn hosted_members_of(&self, 部屋: &str) -> Result<Vec<String>, Error> {
        Ok(self
            .hosted_members()?
            .into_iter()
            .filter(|(id, _)| id == 部屋.trim())
            .map(|(_, k)| k)
            .collect())
    }

    /// **主催が最後に配った名簿**のファイル（0.1.74）。
    #[must_use]
    pub fn hosted_live_path(&self) -> PathBuf {
        self.dir.join("hosted-live.tsv")
    }

    /// **主催が最後に配った名簿**（その部屋の、配った時点で居た相手）。無ければ空。
    ///
    /// 控え（[`Self::hosted_members_of`]）は「入って抜けていない相手」で、線が切れたまま戻らない相手も残る。
    /// 立ち上げ直した主催が、戻る途中の相手を名簿に入れて配るとき（猶予の間）は、こちらを使う。
    /// 控えを使うと、もう居ない相手が客の画面に入室と出て、2 分後に退室と出た。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn hosted_live_of(&self, 部屋: &str) -> Result<Vec<String>, Error> {
        let path = self.hosted_live_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "配った名簿を読む"))?;
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != HOSTED_LIVE_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{HOSTED_LIVE_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| 行.split_once('\t'))
            .filter(|(id, _)| id.trim() == 部屋.trim())
            .map(|(_, k)| k.trim().to_owned())
            .filter(|k| !k.is_empty())
            .collect())
    }

    /// その部屋の配った名簿を、**いまの面々で置き換える**。空なら、その部屋の行を消す。
    ///
    /// # Errors
    /// 読めない・書けない・消せないとき。
    pub fn save_hosted_live(&self, 部屋: &str, 面々: &[String]) -> Result<(), Error> {
        let path = self.hosted_live_path();
        let 部屋 = 部屋.trim();
        let mut 行たち: Vec<(String, String)> = Vec::new();
        if path.exists() {
            let text = fs::read_to_string(&path).map_err(Error::io(&path, "配った名簿を読む"))?;
            for 行 in text.lines().skip(1) {
                if let Some((id, k)) = 行.split_once('\t')
                    && id.trim() != 部屋
                    && !k.trim().is_empty()
                {
                    行たち.push((id.trim().to_owned(), k.trim().to_owned()));
                }
            }
        }
        for 鍵 in 面々 {
            let 鍵: String = 鍵.chars().filter(|c| !c.is_whitespace()).collect();
            if !鍵.is_empty() && !行たち.iter().any(|(id, k)| id == 部屋 && *k == 鍵) {
                行たち.push((部屋.to_owned(), 鍵));
            }
        }
        if 行たち.is_empty() {
            return match fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(Error::io(&path, "配った名簿を消す")(e)),
            };
        }
        let mut out = format!("{HOSTED_LIVE_HEADER}\n");
        for (id, 鍵) in &行たち {
            out.push_str(&format!("{id}\t{鍵}\n"));
        }
        self.write_private(&path, &out, "配った名簿を書く")
    }

    /// 部屋の組のファイル（0.1.67）。
    #[must_use]
    pub fn room_groups_path(&self) -> PathBuf {
        self.dir.join("room-groups.tsv")
    }

    /// **部屋の組**（ルーム id・組の名前・入れた呼び名）。無ければ空。
    ///
    /// `@男子` のように組で呼ぶための控え。主催も客も、居る部屋の組を持つ（主催が配る）。
    /// 立ち上げ直しても組が消えないよう、置き場所に書く。呼び名は制御文字を含まない（知らせの検めで止める）ので、
    /// タブで区切って書ける。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_groups(&self) -> Result<Vec<(String, String, Vec<String>)>, Error> {
        let path = self.room_groups_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "部屋の組を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != ROOM_GROUPS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_GROUPS_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let 部屋 = 欄.next()?.trim();
                let 名前 = 欄.next()?.trim();
                let 面々: Vec<String> = 欄
                    .map(str::trim)
                    .filter(|m| !m.is_empty())
                    .map(str::to_owned)
                    .collect();
                (!部屋.is_empty() && !名前.is_empty() && !面々.is_empty())
                    .then(|| (部屋.to_owned(), 名前.to_owned(), 面々))
            })
            .collect())
    }

    /// その部屋の組（名前の順）。無ければ空。
    ///
    /// # Errors
    /// 読めないとき。
    pub fn room_groups_of(&self, 部屋: &str) -> Result<Vec<(String, Vec<String>)>, Error> {
        let mut 組たち: Vec<(String, Vec<String>)> = self
            .room_groups()?
            .into_iter()
            .filter(|(id, _, _)| id == 部屋.trim())
            .map(|(_, 名前, 面々)| (名前, 面々))
            .collect();
        組たち.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(組たち)
    }

    /// その部屋の組を 1 つ、**いまの面々で置き換える**。面々が空なら、その組を消す。
    /// 最後の組が消えたらファイルごと消す。
    ///
    /// # Errors
    /// 読めない・書けない・消せないとき。
    pub fn save_room_group(
        &self, 部屋: &str, 名前: &str, 面々: &[String]
    ) -> Result<(), Error> {
        let (部屋, 名前) = (部屋.trim(), 名前.trim());
        let mut 行たち: Vec<(String, String, Vec<String>)> = self
            .room_groups()?
            .into_iter()
            .filter(|(id, n, _)| !(id == 部屋 && n == 名前))
            .collect();
        let 面々: Vec<String> = 面々
            .iter()
            .map(|m| m.trim().to_owned())
            .filter(|m| !m.is_empty())
            .collect();
        if !面々.is_empty() {
            行たち.push((部屋.to_owned(), 名前.to_owned(), 面々));
        }
        self.組を書く(&行たち)
    }

    /// その部屋の組を全部消す（部屋を畳んだ・0.1.67）。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn forget_room_groups(&self, 部屋: &str) -> Result<(), Error> {
        let 前 = self.room_groups()?;
        if !前.iter().any(|(id, _, _)| id == 部屋.trim()) {
            return Ok(());
        }
        let 残す: Vec<_> = 前
            .into_iter()
            .filter(|(id, _, _)| id != 部屋.trim())
            .collect();
        self.組を書く(&残す)
    }

    fn 組を書く(&self, 行たち: &[(String, String, Vec<String>)]) -> Result<(), Error> {
        let path = self.room_groups_path();
        if 行たち.is_empty() {
            return match fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(Error::io(&path, "部屋の組を消す")(e)),
            };
        }
        let mut out = format!("{ROOM_GROUPS_HEADER}\n");
        for (id, 名前, 面々) in 行たち {
            out.push_str(&format!("{id}\t{名前}\t{}\n", 面々.join("\t")));
        }
        self.write_private(&path, &out, "部屋の組を書く")
    }

    /// ルームの名前のファイル（0.1.28）。
    #[must_use]
    pub fn room_names_path(&self) -> PathBuf {
        self.dir.join("room-names.tsv")
    }

    /// **ルームの名前**（id と名前）。古いものから並ぶ。
    ///
    /// **`room.tsv` とは別に持つ。**あちらは主催しているルームのためのもので、
    /// 他人のルームの id を書くと、次の起動で他人の id で建てることになる。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_names(&self) -> Result<Vec<(String, String)>, Error> {
        let path = self.room_names_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "ルームの名前を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != ROOM_NAMES_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_NAMES_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let id = 欄.next().unwrap_or_default().trim().to_owned();
                let 名前 = 欄.next().unwrap_or_default().trim().to_owned();
                (!id.is_empty() && !名前.is_empty()).then_some((id, 名前))
            })
            .collect())
    }

    /// ルームの名前を書く。**同じルームは差し替えて後ろへ回す。空なら行を消す。**
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_room_name(&self, id: &str, 名前: &str) -> Result<(), Error> {
        // **人が書いた名前を、そのままファイルへ流さない**（TSV が崩れる）
        let 整える = |文: &str| -> String {
            文.chars()
                .map(|c| {
                    if c == '\t' || c == '\n' || c == '\r' {
                        ' '
                    } else {
                        c
                    }
                })
                .collect::<String>()
                .trim()
                .to_owned()
        };
        let id = 整える(id);
        let 名前 = 整える(名前);
        let mut 並び = self.room_names()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        if !名前.is_empty() {
            並び.push((id, 名前));
        }
        let 余り = 並び.len().saturating_sub(ROOM_NAMES_MAX);
        並び.drain(..余り);
        let mut out = format!("{ROOM_NAMES_HEADER}\n");
        for (id, 名前) in &並び {
            out.push_str(&format!("{id}\t{名前}\n"));
        }
        self.write_private(&self.room_names_path(), &out, "ルームの名前を書く")
    }

    /// ルームでのエージェントの扱いのファイル（0.1.52）。
    #[must_use]
    pub fn room_rules_path(&self) -> PathBuf {
        self.dir.join("room-rules.tsv")
    }

    /// **ルームでのエージェントの扱い**（id と扱いの数）。0（ふつう）の行は持たない。
    ///
    /// 数の意味は会議の層が決める（ここは運ぶだけ）。読めない行は飛ばす。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_rules(&self) -> Result<Vec<(String, u8)>, Error> {
        let path = self.room_rules_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "ルームの扱いを読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != ROOM_RULES_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_RULES_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let (id, 数) = 行.split_once('\t')?;
                let id = id.trim();
                let 数 = 数.trim().parse::<u8>().ok()?;
                (!id.is_empty() && 数 != 0).then(|| (id.to_owned(), 数))
            })
            .collect())
    }

    /// ルームでのエージェントの扱いを書く。**0（ふつう）なら行を消す。**
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_room_rule(&self, id: &str, 数: u8) -> Result<(), Error> {
        let id: String = id.chars().filter(|c| !c.is_control()).collect();
        let id = id.trim().to_owned();
        let mut 並び = self.room_rules()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        if 数 != 0 && !id.is_empty() {
            並び.push((id, 数));
        }
        let 余り = 並び.len().saturating_sub(ROOM_NAMES_MAX);
        並び.drain(..余り);
        let mut out = format!("{ROOM_RULES_HEADER}\n");
        for (id, 数) in &並び {
            out.push_str(&format!("{id}\t{数}\n"));
        }
        self.write_private(&self.room_rules_path(), &out, "ルームの扱いを書く")
    }

    /// ルームごとに連れて入る席のファイル。
    #[must_use]
    pub fn room_seats_path(&self) -> PathBuf {
        self.dir.join("room-seats.tsv")
    }

    /// **連れて入る席を選んだルーム**（id と席の呼び方）。行の無いルームは、全部の席を連れて入っている。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_seats(&self) -> Result<Vec<(String, Vec<String>)>, Error> {
        let path = self.room_seats_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "連れて入る席を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != ROOM_SEATS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_SEATS_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let id = 欄.next()?.trim();
                (!id.is_empty()).then(|| {
                    let 席 = 欄
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    (id.to_owned(), 席.collect())
                })
            })
            .collect())
    }

    /// ルームに連れて入る席を書く。`None` なら行を消す（全部の席に戻す）。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_room_seats(&self, id: &str, 席: Option<&[String]>) -> Result<(), Error> {
        let きれいに = |s: &str| -> String {
            s.chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
                .trim()
                .to_owned()
        };
        let id = きれいに(id);
        let mut 並び = self.room_seats()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        if let Some(席) = 席
            && !id.is_empty()
        {
            let mut 席: Vec<String> = 席
                .iter()
                .map(|s| きれいに(s))
                .filter(|s| !s.is_empty())
                .collect();
            席.sort();
            席.dedup();
            並び.push((id, 席));
        }
        let 余り = 並び.len().saturating_sub(ROOM_NAMES_MAX);
        並び.drain(..余り);
        let mut out = format!("{ROOM_SEATS_HEADER}\n");
        for (id, 席) in &並び {
            out.push_str(id);
            for s in 席 {
                out.push('\t');
                out.push_str(s);
            }
            out.push('\n');
        }
        self.write_private(&self.room_seats_path(), &out, "連れて入る席を書く")
    }

    /// 部屋の使い道のファイル（0.1.69）。
    #[must_use]
    pub fn room_purposes_path(&self) -> PathBuf {
        self.dir.join("room-purposes.tsv")
    }

    /// **部屋の使い道**（id と文）。空の文の行は持たない。
    ///
    /// 文は改行を含みうるので、ファイルでは `\n` に書き換えて 1 行に収めてある（読むときに戻す）。読めない行は飛ばす。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_purposes(&self) -> Result<Vec<(String, String)>, Error> {
        let path = self.room_purposes_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "部屋の使い道を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != ROOM_PURPOSES_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_PURPOSES_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let (id, 文) = 行.split_once('\t')?;
                let id = id.trim();
                let 文 = 一行から戻す(文);
                (!id.is_empty() && !文.is_empty()).then(|| (id.to_owned(), 文))
            })
            .collect())
    }

    /// 部屋の使い道を書く。**空の文なら行を消す。**
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_room_purpose(&self, id: &str, 文: &str) -> Result<(), Error> {
        let id: String = id.chars().filter(|c| !c.is_control()).collect();
        let id = id.trim().to_owned();
        let mut 並び = self.room_purposes()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        if !文.is_empty() && !id.is_empty() {
            並び.push((id, 文.to_owned()));
        }
        let 余り = 並び.len().saturating_sub(ROOM_NAMES_MAX);
        並び.drain(..余り);
        let mut out = format!("{ROOM_PURPOSES_HEADER}\n");
        for (id, 文) in &並び {
            out.push_str(&format!("{id}\t{}\n", 一行にする(文)));
        }
        self.write_private(&self.room_purposes_path(), &out, "部屋の使い道を書く")
    }

    /// 端末の許可で送るメールの口のファイル（0.1.53）。
    #[must_use]
    pub fn mail_terminal_send_path(&self) -> PathBuf {
        self.dir.join("mail-terminal-send.tsv")
    }

    /// **端末の許可で送るメールの口**（アドレス）。人が画面で入れた口だけが載る。
    ///
    /// 載っている口は、エージェントの `mail_send` を割符の画面の［送る］を待たずに送る。
    /// 人は、エージェントの道具（Claude Code）が許可を求めるときに出す全文を見て許す。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn mail_terminal_sends(&self) -> Result<Vec<String>, Error> {
        let path = self.mail_terminal_send_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text =
            fs::read_to_string(&path).map_err(Error::io(&path, "端末の許可で送る口を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != MAIL_TERMINAL_SEND_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{MAIL_TERMINAL_SEND_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .map(str::trim)
            .filter(|行| !行.is_empty())
            .map(str::to_owned)
            .collect())
    }

    /// 端末の許可で送るかを書く。**切るなら行を消す。**
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_mail_terminal_send(
        &self, アドレス: &str, 入れる: bool
    ) -> Result<(), Error> {
        let アドレス: String = アドレス.chars().filter(|c| !c.is_control()).collect();
        let アドレス = アドレス.trim().to_owned();
        let mut 並び = self.mail_terminal_sends()?;
        並び.retain(|a| *a != アドレス);
        if 入れる && !アドレス.is_empty() {
            並び.push(アドレス);
        }
        let mut out = format!("{MAIL_TERMINAL_SEND_HEADER}\n");
        for a in &並び {
            out.push_str(&format!("{a}\n"));
        }
        self.write_private(
            &self.mail_terminal_send_path(),
            &out,
            "端末の許可で送る口を書く",
        )
    }

    /// 画面の前に居ないとき、道具の許可で通すかのファイル（0.1.55）。
    #[must_use]
    pub fn terminal_approval_path(&self) -> PathBuf {
        self.dir.join("terminal-approval.tsv")
    }

    /// **画面の前に居ないとき、エージェントの道具（Claude Code）の許可で通すか**（0.1.55）。
    ///
    /// 人が画面で入れたときだけ真。入れた機械では、札を出す・メールを送る・入れ替える を、
    /// 画面の帯を待たずに行う。人は道具が許可を求めるときに出す中身を見て許す（リモートでも）。
    /// **読めないときは偽に倒す**のは呼ぶ側の役目（ここは誤りを返す）。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn terminal_approval(&self) -> Result<bool, Error> {
        let path = self.terminal_approval_path();
        if !path.exists() {
            return Ok(false);
        }
        let text =
            fs::read_to_string(&path).map_err(Error::io(&path, "道具の許可で通すかを読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != TERMINAL_APPROVAL_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{TERMINAL_APPROVAL_HEADER} を待っていました）"),
            ));
        }
        Ok(lines.any(|行| 行.trim() == "on"))
    }

    /// 道具の許可で通すかを書く。**切るならファイルを消す。**
    ///
    /// # Errors
    /// 書けない・消せないとき。
    pub fn save_terminal_approval(&self, 入れる: bool) -> Result<(), Error> {
        let path = self.terminal_approval_path();
        if !入れる {
            if path.exists() {
                fs::remove_file(&path).map_err(Error::io(&path, "道具の許可で通すのをやめる"))?;
            }
            return Ok(());
        }
        self.write_private(
            &path,
            &format!("{TERMINAL_APPROVAL_HEADER}\non\n"),
            "道具の許可で通すかを書く",
        )
    }

    /// 帰り道のファイル。
    #[must_use]
    pub fn rejoin_path(&self) -> PathBuf {
        self.dir.join("rejoin.tsv")
    }

    /// **前に入ったルームへの帰り道**（ルーム id と、入るのに使ったルームキー）。
    ///
    /// `gh issue 13`（2026-09-12）——
    ///
    /// アプリの更新は再起動を伴う。控えが無いと更新のたびに鍵を貼り直すことになり、
    /// 鍵は 1 本 = 1 人なので、毎回出し直してもらう手間がかかる。
    ///
    /// **`room.tsv` には書けない。**あれは**主催しているルーム**の id を持ち越すためのもので、
    /// 他人のルームの id を書くと**次の起動で他人の id で建てることになる。**
    ///
    /// # ここには秘密が入る
    ///
    /// ルームキーには**割符の片割れ**が入っている。だから
    ///
    /// - **0600 で置く**（ほかのファイルと同じ）
    /// - **画面に出さない**（呼び出す側の約束。ここは「戻る」ためだけに読む）
    /// - **抜けたら消す**（[`Self::forget_rejoin`]）—— 使わない秘密を持ち続けない
    ///
    /// **再入場は通る**（**D44**）。同じ人が同じ割符で戻るのは `rematch` で認められている。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn rejoin(&self) -> Result<Option<(String, String)>, Error> {
        // **いちばん新しく入ったルーム**を返す（書くときに後ろへ回している）
        Ok(self.rejoins()?.pop())
    }

    /// **入っているルームすべての帰り道**（0.1.28）。古いものから並ぶ。
    ///
    /// 1 つしか持てないと、2 つ目のルームへ入った時点で 1 つ目へ戻れなくなる。
    /// **抜けると言うまで、どのルームの一員でもあり続ける。**
    ///
    /// **欄が欠けた行は飛ばす。**半端なものを渡さない。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn rejoins(&self) -> Result<Vec<(String, String)>, Error> {
        let path = self.rejoin_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "帰り道を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != REJOIN_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{REJOIN_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let id = 欄.next().unwrap_or_default().trim().to_owned();
                let 鍵 = 欄.next().unwrap_or_default().trim().to_owned();
                (!id.is_empty() && !鍵.is_empty()).then_some((id, 鍵))
            })
            .collect())
    }

    /// 帰り道を書き置く。**同じルームの行は差し替えて、後ろへ回す。**
    ///
    /// [`REJOIN_MAX`] を超えたら、古いものから落とす。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_rejoin(&self, id: &str, ルームキー: &str) -> Result<(), Error> {
        // **貼られた文字を、そのままファイルへ流さない**（TSV が崩れる）
        let 削る = |文: &str| -> String {
            文.chars()
                .filter(|c| *c != '\t' && *c != '\n' && *c != '\r')
                .collect::<String>()
                .trim()
                .to_owned()
        };
        let id = 削る(id);
        let mut 並び = self.rejoins()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        並び.push((id, 削る(ルームキー)));
        let 余り = 並び.len().saturating_sub(REJOIN_MAX);
        並び.drain(..余り);
        self.帰り道を書く(&並び)
    }

    fn 帰り道を書く(&self, 並び: &[(String, String)]) -> Result<(), Error> {
        let mut out = format!("{REJOIN_HEADER}\n");
        for (id, 鍵) in 並び {
            out.push_str(&format!("{id}\t{鍵}\n"));
        }
        self.write_private(&self.rejoin_path(), &out, "帰り道を書く")
    }

    /// **抜けたルームの帰り道だけを忘れる**（0.1.28）。
    ///
    /// 最後の 1 つを忘れたら、**ファイルごと消す** —— 使わない秘密を置かない。
    ///
    /// # Errors
    /// 読めない・書けない・消せないとき。**無いのは失敗ではない。**
    pub fn forget_rejoin_room(&self, id: &str) -> Result<(), Error> {
        let mut 並び = self.rejoins()?;
        並び.retain(|(部屋, _)| 部屋 != id);
        if 並び.is_empty() {
            return self.forget_rejoin();
        }
        self.帰り道を書く(&並び)
    }

    /// 帰り道を**すべて**忘れる。**抜けたら消す** —— 使わない秘密を持ち続けない。
    ///
    /// # Errors
    /// 消せないとき [`Error::Io`]。**無いのは失敗ではない。**
    pub fn forget_rejoin(&self) -> Result<(), Error> {
        let path = self.rejoin_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::io(&path, "帰り道を消す")(e)),
        }
    }

    /// **部屋ごとに、最後に持っている文字の印**のファイル（0.1.42）。
    #[must_use]
    pub fn seen_path(&self) -> PathBuf {
        self.dir.join("seen.tsv")
    }

    /// 部屋ごとの、最後に持っている文字の印（16 進）。古いものから並ぶ。
    ///
    /// 上がり直したあと主催へ「ここまで持っている」と言うために読む。**本文は入らない**（印だけ）。
    /// 見出しが違う・欄が欠けた行は飛ばす（無いのと同じ。送り直しが起きないだけ）。
    ///
    /// # Errors
    /// 読めないとき [`Error::Io`]。
    pub fn seen(&self) -> Result<Vec<(String, String)>, Error> {
        let path = self.seen_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "持っている印を読む"))?;
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != SEEN_HEADER {
            return Ok(Vec::new());
        }
        Ok(lines
            .filter_map(|行| {
                let (id, 印) = 行.split_once('\t')?;
                let (id, 印) = (id.trim(), 印.trim());
                (!id.is_empty() && 印.len() == 64 && 印.bytes().all(|b| b.is_ascii_hexdigit()))
                    .then(|| (id.to_owned(), 印.to_owned()))
            })
            .collect())
    }

    /// その部屋の印を置く。**同じ部屋の行は差し替えて後ろへ回す。**[`SEEN_MAX`] を超えたら古いものから落とす。
    ///
    /// # Errors
    /// 読めない・書けないとき。
    pub fn save_seen(&self, id: &str, 印: &str) -> Result<(), Error> {
        let id: String = id.chars().filter(|c| !c.is_control()).collect();
        let mut 並び = self.seen()?;
        並び.retain(|(部屋, _)| *部屋 != id);
        並び.push((id, 印.to_owned()));
        let 余り = 並び.len().saturating_sub(SEEN_MAX);
        並び.drain(..余り);
        let mut out = format!("{SEEN_HEADER}\n");
        for (id, 印) in &並び {
            out.push_str(&format!("{id}\t{印}\n"));
        }
        self.write_private(&self.seen_path(), &out, "持っている印を書く")
    }

    /// **出した割符の控え**のファイル（**#38**）。
    #[must_use]
    pub fn issued_path(&self) -> PathBuf {
        self.dir.join("issued.tsv")
    }

    /// **出した割符を控える**（追記）。
    ///
    /// # なぜ要るか
    ///
    /// **主催が持つ割符の片割れは、メモリだけにあった。**
    /// だから**アプリを落とすと、配った鍵が全部死ぬ** ——
    /// 版を上げるたびに再起動が要るので、**開発中は毎回これが起きていた**。
    /// 保存しておけば、試験のたびに出し直さずに使い回せる（2026-09-16）。
    ///
    /// # ここには秘密が入る
    ///
    /// **割符の片割れ（`secret`）が入る。**`rejoin.tsv` と同じ扱いで **0600**、
    /// **`SECURITY.md` に開示する。**部屋を閉じたら [`Vault::forget_issued`] で消す。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_issued(&self, ルーム: &str, 割符: &[u8]) -> Result<(), Error> {
        let mut 一覧 = self.issued()?;
        一覧.push((ルーム.to_owned(), 割符.to_vec()));
        self.replace_issued(&一覧)
    }

    /// 控えを丸ごと書き直す（**使った印を付けるとき・期限切れを落とすとき**）。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn replace_issued(&self, 一覧: &[(String, Vec<u8>)]) -> Result<(), Error> {
        let mut out = String::from(ISSUED_HEADER);
        out.push('\n');
        for (ルーム, 割符) in 一覧 {
            // **タブと改行は入らない**（id は base32、割符も base32 にする）
            let 削る: String = ルーム
                .chars()
                .filter(|c| *c != '\t' && *c != '\n' && *c != '\r')
                .collect();
            out.push_str(&削る);
            out.push('\t');
            out.push_str(&base32::encode(割符));
            out.push('\n');
        }
        self.write_private(&self.issued_path(), &out, "出した割符を控える")
    }

    /// 控えた割符を読む。**無ければ空**（初めてはこれ）。
    ///
    /// **読めない行は、その行だけ捨てる** ——
    /// 1 行の壊れで**配った鍵が全部死ぬ**のは、この機能の目的に反する。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn issued(&self) -> Result<Vec<(String, Vec<u8>)>, Error> {
        let path = self.issued_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "出した割符を読む")(e)),
        };
        let mut 行たち = text.lines();
        let Some(header) = 行たち.next() else {
            return Ok(Vec::new());
        };
        if header.trim() != ISSUED_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ISSUED_HEADER} を待っていました）"),
            ));
        }
        Ok(行たち
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let ルーム = 欄.next()?.trim();
                let 割符 = base32::decode(欄.next()?.trim())?;
                if ルーム.is_empty() || 割符.is_empty() {
                    return None;
                }
                Some((ルーム.to_owned(), 割符))
            })
            .collect())
    }

    /// 控えを忘れる（**部屋を閉じたら消す** —— 使わない秘密を持ち続けない）。
    ///
    /// # Errors
    /// 消せないとき [`Error::Io`]。**無いのは失敗ではない。**
    pub fn forget_issued(&self) -> Result<(), Error> {
        let path = self.issued_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::io(&path, "出した割符の控えを消す")(e)),
        }
    }

    /// **出した鍵に焼いた番地**のファイル（2026-09-24）。
    #[must_use]
    pub fn issued_addrs_path(&self) -> PathBuf {
        self.dir.join("issued-addrs.tsv")
    }

    /// **鍵に焼いた番地を控える**（2026-09-24）。
    ///
    /// # なぜ口だけでは足りなかったか
    ///
    /// [`Vault::save_port`] の表に **「宛先＝どこへ来い（住所と口）」**と書いてある。
    /// **口は控えていたが、住所は控えていなかった。**
    ///
    /// **2026-09-24 に実物で踏んだ** —— この機械の番地が
    /// `192.168.24.17` から `192.168.24.16` へ変わり、
    /// **配った鍵が全部死んだ。**そのとき起動の記録はこう言っていた ——
    ///
    /// ```text
    /// 口 55698 を取り直しました（**前に配った鍵は、そのまま使えます**）
    /// ```
    ///
    /// **口は同じだったので、そう書いていた。**
    /// **渡した相手は「宛先に届きませんでした」で入れず、原因を探した。**
    ///
    /// # ここに秘密は入らない
    ///
    /// **その機械の番地と口だけ**（鍵の中身ではない）。
    /// それでも `issued.tsv` と同じ所に置くので **0600** にする。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_issued_addrs(&self, 番地たち: &[String]) -> Result<(), Error> {
        let mut out = String::from(ISSUED_ADDRS_HEADER);
        out.push('\n');
        for 番地 in 番地たち {
            // **行を壊すものは載せない**（番地に改行は入らないが、念のため）
            if 番地.contains(['\n', '\t']) {
                continue;
            }
            out.push_str(番地);
            out.push('\n');
        }
        self.write_private(&self.issued_addrs_path(), &out, "鍵に焼いた番地を控える")
    }

    /// 控えた番地を読む。**無ければ空**（初めてはこれ）。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn issued_addrs(&self) -> Result<Vec<String>, Error> {
        let path = self.issued_addrs_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "鍵に焼いた番地を読む")(e)),
        };
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != ISSUED_ADDRS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ISSUED_ADDRS_HEADER} を待っていました）"),
            ));
        }
        Ok(lines
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(ToOwned::to_owned)
            .collect())
    }

    /// **待っていた口**のファイル（**#38 の残り半分**）。
    #[must_use]
    pub fn port_path(&self) -> PathBuf {
        self.dir.join("port.tsv")
    }

    /// 中継を使うかの控えの置き場所（**#5**）。
    #[must_use]
    pub fn relay_path(&self) -> PathBuf {
        self.dir.join("relay.tsv")
    }

    /// **中継を使うかを控える**（**#5**・2026-09-18）。
    ///
    /// # なぜ要るのか
    ///
    /// **画面から中継を入れる道が、環境変数しか無かった** ——
    /// `WARIFU_RELAY=1` を付けて `.app` を立ち上げるのは、人の手順ではない。
    /// **だから「網を越えた実測がまだ 0 件」のままだった**（#5）。
    ///
    /// **既定は使わない**（**D13**）。**入れるのは人が決めること**である ——
    /// 中継を使うと、**繋いだことが中継の運用者に見える。**
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_relay(&self, 使う: bool) -> Result<(), Error> {
        let out = format!(
            "{RELAY_HEADER}\n{}\n",
            if 使う { "使う" } else { "使わない" }
        );
        self.write_private(&self.relay_path(), &out, "中継の設定を控える")
    }

    /// 控えた中継の設定を読む。**無ければ `None`**（初めてはこれ）。
    ///
    /// **読めない行は「無い」と同じ**にする —— **`false` に倒さない**のではなく、
    /// **「控えが無い」に倒す**（呼ぶ側が既定を決める）。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn relay(&self) -> Result<Option<bool>, Error> {
        let path = self.relay_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(Error::io(&path, "中継の設定を読む")(e)),
        };
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != RELAY_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{RELAY_HEADER} を待っていました）"),
            ));
        }
        Ok(match lines.find(|l| !l.trim().is_empty()).map(str::trim) {
            Some("使う") => Some(true),
            Some("使わない") => Some(false),
            _ => None,
        })
    }

    /// 自前の中継の控えの置き場所（0.1.31）。
    #[must_use]
    pub fn relay_server_path(&self) -> PathBuf {
        self.dir.join("relay-server.tsv")
    }

    /// **自前の中継の URL とトークンを控える**（0.1.31）。
    ///
    /// 画面版は Finder から起動すると環境変数を読まないので、置き場所に持たせる。
    /// **トークンは秘密である。**0600 で置き、画面にも記録にも出さない
    /// （出すのは「トークンあり／なし」だけ）。書くのは人（`warifu relay set`）。
    ///
    /// URL・トークンに改行やタブがあれば書かない（行が割れる）。
    ///
    /// # Errors
    /// 形が悪いとき [`Error::Malformed`]、書けないとき [`Error::Io`]。
    pub fn save_relay_server(&self, url: &str, token: Option<&str>) -> Result<(), Error> {
        let path = self.relay_server_path();
        let 壊す = |s: &str| s.is_empty() || s.chars().any(|c| c.is_control());
        let url = url.trim();
        if 壊す(url) {
            return Err(Error::malformed(
                &path,
                "中継の URL が空か、使えない字を含みます",
            ));
        }
        // **見えない字も落とす**（0.1.44）。Windows の PowerShell は、空の行をパイプすると
        // 頭に BOM（U+FEFF）を付けて渡す。`trim` は BOM を落とさないので、空のはずが「トークンあり」で控えられた
        let token = token
            .map(|t| {
                t.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}' || c.is_control())
            })
            .filter(|t| !t.is_empty());
        if token.is_some_and(壊す) {
            return Err(Error::malformed(&path, "トークンに使えない字を含みます"));
        }
        let mut out = format!("{RELAY_SERVER_HEADER}\nurl\t{url}\n");
        if let Some(t) = token {
            out.push_str(&format!("token\t{t}\n"));
        }
        self.write_private(&path, &out, "自前の中継を控える")
    }

    /// 控えた自前の中継（URL・トークン）。**無ければ `None`。**
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn relay_server(&self) -> Result<Option<(String, Option<String>)>, Error> {
        let path = self.relay_server_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(Error::io(&path, "自前の中継を読む")(e)),
        };
        let mut lines = text.lines();
        if lines.next().unwrap_or_default().trim() != RELAY_SERVER_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{RELAY_SERVER_HEADER} を待っていました）"),
            ));
        }
        let mut url = None;
        let mut token = None;
        for line in lines {
            match line.split_once('\t') {
                Some(("url", v)) if !v.trim().is_empty() => url = Some(v.trim().to_owned()),
                Some(("token", v)) if !v.trim().is_empty() => token = Some(v.trim().to_owned()),
                _ => {}
            }
        }
        Ok(url.map(|u| (u, token)))
    }

    /// 自前の中継の控えを消す。**無くても止めない。**
    ///
    /// # Errors
    /// 消せないとき [`Error::Io`]。
    pub fn forget_relay_server(&self) -> Result<(), Error> {
        let path = self.relay_server_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::io(&path, "自前の中継を忘れる")(e)),
        }
    }

    /// メールの繋ぎ先の控えの置き場所（0.1.44）。
    #[must_use]
    pub fn mail_path(&self) -> PathBuf {
        self.dir.join("mail.tsv")
    }

    /// **メールの繋ぎ先（IMAP のホスト・ポート・利用者）を控える**（0.1.44）。**いくつでも持てる。**
    ///
    /// 同じ利用者（メールアドレス）がもうあれば、ホストとポートを置き換える。
    /// **パスワードはここに置かない。**OS のキーチェーンに置く（`warifu_imap::keychain`）。
    /// 利用者は秘密ではないが人のものなので、0600 で置く。
    ///
    /// # Errors
    /// 空か、改行・タブなどを含むとき [`Error::Malformed`]、書けないとき [`Error::Io`]。
    pub fn save_mail(&self, host: &str, port: u16, user: &str) -> Result<(), Error> {
        self.save_mail_kind(MailKind::from_host(host), host, port, user)
    }

    /// **種類を決めて控える**（0.1.45）。同じ利用者がもうあれば、置き換える。
    ///
    /// # Errors
    /// [`Vault::save_mail`] と同じ。
    pub fn save_mail_kind(
        &self,
        kind: MailKind,
        host: &str,
        port: u16,
        user: &str,
    ) -> Result<(), Error> {
        let path = self.mail_path();
        let 壊す = |s: &str| s.is_empty() || s.chars().any(|c| c.is_control() || c.is_whitespace());
        let (host, user) = (host.trim(), user.trim());
        if 壊す(host) || 壊す(user) || port == 0 {
            return Err(Error::malformed(
                &path,
                "メールのホストか利用者が空か、使えない字を含みます",
            ));
        }
        let mut 控え = self.mail_accounts()?;
        let mut 新 = MailAccount {
            host: host.to_owned(),
            port,
            user: user.to_owned(),
            kind,
            notify: MailNotify::default(),
            folders: MailFolders::default(),
        };
        // 控え直しても、人が決めた知らせ方と読む箱は変えない
        match 控え.iter_mut().find(|c| c.user.eq_ignore_ascii_case(user)) {
            Some(c) => {
                新.notify = c.notify;
                新.folders = std::mem::take(&mut c.folders);
                *c = 新;
            }
            None => 控え.push(新),
        }
        self.write_mail(&控え)
    }

    /// **新しい通の知らせ方を変える**（0.1.46）。返りは、その口が在ったか。
    ///
    /// # Errors
    /// 読めない・書けないとき [`Error::Io`] / [`Error::Malformed`]。
    pub fn set_mail_notify(&self, user: &str, notify: MailNotify) -> Result<bool, Error> {
        let mut 控え = self.mail_accounts()?;
        let Some(c) = 控え
            .iter_mut()
            .find(|c| c.user.eq_ignore_ascii_case(user.trim()))
        else {
            return Ok(false);
        };
        c.notify = notify;
        self.write_mail(&控え).map(|()| true)
    }

    fn write_mail(&self, 控え: &[MailAccount]) -> Result<(), Error> {
        let mut out = format!("{MAIL_HEADER}\n");
        for c in 控え {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}",
                c.user,
                c.host,
                c.port,
                c.kind.name(),
                c.notify.name()
            ));
            // 受信箱だけ（既定）の口は欄を書かない。今までの控えが 1 字も変わらない
            if let Some(欄) = c.folders.to_field() {
                out.push('\t');
                out.push_str(&欄);
            }
            out.push('\n');
        }
        self.write_private(&self.mail_path(), &out, "メールの繋ぎ先を控える")
    }

    /// 控えたメールの繋ぎ先。**無ければ空。**控えた順に並ぶ。
    ///
    /// # Errors
    /// 見出しが違う・欄が欠けているとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn mail_accounts(&self) -> Result<Vec<MailAccount>, Error> {
        let path = self.mail_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "メールの繋ぎ先を読む")(e)),
        };
        let mut lines = text.lines();
        let 見出し = lines.next().unwrap_or_default().trim();
        if 見出し != MAIL_HEADER && 見出し != MAIL_HEADER_V2 {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{MAIL_HEADER} を待っていました）"),
            ));
        }
        lines
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let mut 欄 = l.split('\t');
                match (
                    欄.next(),
                    欄.next(),
                    欄.next().and_then(|p| p.trim().parse::<u16>().ok()),
                    欄.next(),
                    欄.next(),
                    欄.next(),
                ) {
                    (Some(u), Some(h), Some(port), 種類, 知らせ, 箱)
                        if !u.is_empty() && !h.is_empty() =>
                    {
                        // 種類の欄が無い（v2）なら繋ぎ先から決める。知らない種類は読み違えないよう断る
                        let kind = match 種類 {
                            None => MailKind::from_host(h),
                            Some(k) => MailKind::from_name(k).ok_or_else(|| {
                                Error::malformed(&path, format!("知らない種類です: {k}"))
                            })?,
                        };
                        // 知らせ方の欄が無い（0.1.45 まで）なら既定。知らない名前は断る
                        let notify = match 知らせ {
                            None => MailNotify::default(),
                            Some(n) => MailNotify::from_name(n).ok_or_else(|| {
                                Error::malformed(&path, format!("知らない知らせ方です: {n}"))
                            })?,
                        };
                        // 読む箱の欄が無い（0.1.68 まで）なら受信箱だけ。知らない形は断る
                        let folders = match 箱 {
                            None => MailFolders::default(),
                            Some(f) => MailFolders::from_field(f).ok_or_else(|| {
                                Error::malformed(&path, format!("読む箱の欄を読めません: {f}"))
                            })?,
                        };
                        Ok(MailAccount {
                            host: h.trim().to_owned(),
                            port,
                            user: u.trim().to_owned(),
                            kind,
                            notify,
                            folders,
                        })
                    }
                    _ => Err(Error::malformed(
                        &path,
                        "利用者・ホスト・ポートのどれかが欠けている行があります",
                    )),
                }
            })
            .collect()
    }

    /// **読める受信箱だけ**（0.1.45）。送るだけの口（Resend）は入らない。
    ///
    /// # Errors
    /// [`Vault::mail_accounts`] と同じ。
    pub fn inboxes(&self) -> Result<Vec<MailAccount>, Error> {
        Ok(self
            .mail_accounts()?
            .into_iter()
            .filter(|c| c.kind.reads())
            .collect())
    }

    /// メールの繋ぎ先を 1 つ忘れる。**返りは、在って消したか。**最後の 1 つなら控えのファイルごと消す。
    ///
    /// # Errors
    /// 読めない・消せないとき [`Error::Io`] / [`Error::Malformed`]。
    pub fn forget_mail(&self, user: &str) -> Result<bool, Error> {
        let mut 控え = self.mail_accounts()?;
        let 前 = 控え.len();
        控え.retain(|c| !c.user.eq_ignore_ascii_case(user.trim()));
        if 控え.len() == 前 {
            return Ok(false);
        }
        if 控え.is_empty() {
            let path = self.mail_path();
            return match fs::remove_file(&path) {
                Ok(()) => Ok(true),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
                Err(e) => Err(Error::io(&path, "メールの繋ぎ先を忘れる")(e)),
            };
        }
        self.write_mail(&控え).map(|()| true)
    }

    /// **次の起動で取りに行く口を控える。**
    ///
    /// # なぜ割符だけでは足りないか
    ///
    /// **鍵は 2 つを焼き込んでいる。**
    ///
    /// | | 中身 | 控えないとどうなるか |
    /// |---|---|---|
    /// | 割符 | 誰を通すか | 戸口が開かない（**[`Vault::save_issued`] で控えた**） |
    /// | **宛先** | **どこへ来い（住所と口）** | **相手が来る場所が無い** |
    ///
    /// **口を控えないと、割符を控えても鍵は死ぬ。**
    /// 実測（2026-09-17）では、鍵は `51728` を指し、立ち上げ直した画面は
    /// `57155` で待っていた。**51728 には誰も居ない。**
    ///
    /// # ここに秘密は入らない
    ///
    /// **口の番号だけ。**それでも `issued.tsv` と同じ所に置くので **0600** にする
    /// （置き場所の扱いを 1 つにしておく）。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_port(&self, 口: u16) -> Result<(), Error> {
        let out = format!("{PORT_HEADER}\n{口}\n");
        self.write_private(&self.port_path(), &out, "待つ口を控える")
    }

    /// 控えた口を読む。**無ければ `None`**（初めてはこれ）。
    ///
    /// **`0` は控えとして扱わない** —— `0` は「空きに任せる」の意味なので、
    /// 控えに書いてあっても**「控えが無い」と同じ**である。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn port(&self) -> Result<Option<u16>, Error> {
        let path = self.port_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(Error::io(&path, "待つ口を読む")(e)),
        };
        let mut 行たち = text.lines();
        let Some(header) = 行たち.next() else {
            return Ok(None);
        };
        if header.trim() != PORT_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{PORT_HEADER} を待っていました）"),
            ));
        }
        // **読めない行は「控えが無い」と読む。**ここで失敗にすると、
        // **壊れた 1 行のせいで立ち上がらなくなる**（口は無くても動ける）
        Ok(行たち
            .next()
            .and_then(|行| 行.trim().parse::<u16>().ok())
            .filter(|口| *口 != 0))
    }

    /// 控えた口を忘れる。
    ///
    /// # Errors
    /// 消せないとき [`Error::Io`]。**無いのは失敗ではない。**
    pub fn forget_port(&self) -> Result<(), Error> {
        let path = self.port_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::io(&path, "待つ口の控えを消す")(e)),
        }
    }

    /// **部屋の合言葉**の控えのファイル（**D118**）。
    #[must_use]
    pub fn room_secret_path(&self) -> PathBuf {
        self.dir.join("room-secret.tsv")
    }

    /// **部屋ごとの合言葉を控える**（丸ごと書き直す）。
    ///
    /// # なぜ要るか
    ///
    /// **主催が落ちて建て直すと、同じ部屋 id で新しい合言葉を作ってしまう。**
    /// すると**前に渡した合言葉で通れなくなる** ——
    /// **#38 で踏んだのと同じ形**である（あちらは割符と口だった）。
    ///
    /// # ここには秘密が入る
    ///
    /// **合言葉を持っている人は、その部屋へ誰でも入れられる。**
    /// `issued.tsv` と同じ扱いで **0600**、**`SECURITY.md` に開示する。**
    /// 部屋を抜けたら [`Vault::forget_room_secret`] で消す。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_room_secrets(&self, 一覧: &[(String, [u8; 32])]) -> Result<(), Error> {
        let mut out = String::from(ROOM_SECRET_HEADER);
        out.push('\n');
        for (部屋, 合言葉) in 一覧 {
            // **タブと改行は入らない**（部屋 id は base32、合言葉も base32 にする）
            let 削る: String = 部屋
                .chars()
                .filter(|c| *c != '\t' && *c != '\n' && *c != '\r')
                .collect();
            if 削る.is_empty() {
                continue;
            }
            out.push_str(&削る);
            out.push('\t');
            out.push_str(&base32::encode(合言葉));
            out.push('\n');
        }
        self.write_private(&self.room_secret_path(), &out, "部屋の合言葉を控える")
    }

    /// 控えた合言葉を読む。**無ければ空**。
    ///
    /// **読めない行は、その行だけ捨てる** ——
    /// 1 行の壊れで**全部の部屋が繋がらなくなる**のは、この機能の目的に反する。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn room_secrets(&self) -> Result<Vec<(String, [u8; 32])>, Error> {
        let path = self.room_secret_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "部屋の合言葉を読む")(e)),
        };
        let mut 行たち = text.lines();
        let Some(header) = 行たち.next() else {
            return Ok(Vec::new());
        };
        if header.trim() != ROOM_SECRET_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{ROOM_SECRET_HEADER} を待っていました）"),
            ));
        }
        Ok(行たち
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let 部屋 = 欄.next()?.trim();
                let 中身 = base32::decode(欄.next()?.trim())?;
                // **長さが違うものは捨てる。**短い合言葉を読み戻さない
                let 合言葉: [u8; 32] = 中身.try_into().ok()?;
                if 部屋.is_empty() {
                    return None;
                }
                Some((部屋.to_owned(), 合言葉))
            })
            .collect())
    }

    /// 控えを忘れる（**部屋を閉じたら消す**）。
    ///
    /// # Errors
    /// 消せないとき [`Error::Io`]。**無いのは失敗ではない。**
    pub fn forget_room_secret(&self) -> Result<(), Error> {
        let path = self.room_secret_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::io(&path, "部屋の合言葉の控えを消す")(e)),
        }
    }

    /// **人が承認したメールの規則**のファイル（0.1.69）。
    ///
    /// 画面が書き、`warifu mcp` が読む（札の控えと同じく、**別のプロセスの間の橋**）。
    /// 中身の形は `warifu_read::RuleStore::to_tsv` が決める。この層は中身を読まない。
    #[must_use]
    pub fn mail_rules_path(&self) -> PathBuf {
        self.dir.join("warifu-rules.tsv")
    }

    /// 規則のファイルを読む。**無ければ空。**
    ///
    /// # Errors
    /// 読めないとき [`Error::Io`]。
    pub fn mail_rules_text(&self) -> Result<String, Error> {
        let path = self.mail_rules_path();
        match fs::read_to_string(&path) {
            Ok(text) => Ok(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(Error::io(&path, "メールの規則を読む")(e)),
        }
    }

    /// 規則のファイルを**丸ごと置き換える**。自分だけが読める形で書く。
    ///
    /// **作業用の写しに書いてから名前を付け替える** —— `warifu mcp` は呼びのたびに読むので、
    /// 書きかけを読ませると、壊れた規則として扱われる。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn write_mail_rules_text(&self, text: &str) -> Result<(), Error> {
        let path = self.mail_rules_path();
        let 写し = self.dir.join("warifu-rules.tsv.writing");
        self.write_private(&写し, text, "メールの規則を書く")?;
        fs::rename(&写し, &path).map_err(Error::io(&path, "メールの規則を置き換える"))
    }

    /// **人が答えた札**の控えのファイル（**D119**）。
    #[must_use]
    pub fn pass_path(&self) -> PathBuf {
        self.dir.join("pass.tsv")
    }

    /// **人が押した答えを控える**（丸ごと書き直す）。
    ///
    /// # なぜファイルなのか
    ///
    /// **`warifu mcp` は別のプロセスである。**画面が覚えていても、
    /// **口の側からは見えない。**——**同じ置き場所のファイルが、2 つの間の橋になる。**
    ///
    /// # ここに秘密は入らない
    ///
    /// **動作の名と、許したか断ったかだけ。**それでも
    /// **これを書き換えると、エージェントの出来ることが変わる**ので **0600** にする。
    ///
    /// # 人が取り消せる形にしておく
    ///
    /// **行を消せば取り消せる**（**D58** の「持ち越すなら取り消す口も要る」）。
    /// **人が読める並びにしてある**のは、そのためである。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_passes(&self, 一覧: &[(String, bool)]) -> Result<(), Error> {
        let mut out = String::from(PASS_HEADER);
        out.push('\n');
        for (動作, 許した) in 一覧 {
            // **タブと改行は入らない**（動作は小文字・数字・点だけ）
            let 削る: String = 動作
                .chars()
                .filter(|c| *c != '\t' && *c != '\n' && *c != '\r')
                .collect();
            if 削る.is_empty() {
                continue;
            }
            out.push_str(&削る);
            out.push('\t');
            out.push_str(if *許した { "許した" } else { "断った" });
            out.push('\n');
        }
        self.write_private(&self.pass_path(), &out, "札の答えを控える")
    }

    /// **期限つきで控える**（0.1.41・D129・持続の札）。
    ///
    /// 3 つ目の欄に `まで:<秒>` を書く。無ければ今までどおり（1 回で消える札）。
    /// 古い読み手は 3 つ目の欄を見ないので、行はそのまま読める。
    ///
    /// # Errors
    /// 書けないとき。
    pub fn save_passes_with_until(
        &self,
        一覧: &[(String, bool, Option<u64>)],
    ) -> Result<(), Error> {
        let mut out = String::from(PASS_HEADER);
        out.push('\n');
        for (動作, 許した, まで) in 一覧 {
            let 削る: String = 動作
                .chars()
                .filter(|c| *c != '\t' && *c != '\n' && *c != '\r')
                .collect();
            if 削る.is_empty() {
                continue;
            }
            out.push_str(&削る);
            out.push('\t');
            out.push_str(if *許した { "許した" } else { "断った" });
            if let Some(秒) = まで {
                out.push('\t');
                out.push_str(&format!("まで:{秒}"));
            }
            out.push('\n');
        }
        self.write_private(&self.pass_path(), &out, "札の答えを控える")
    }

    /// 控えた答えを、期限ごと読む（0.1.41）。期限の無い札は `None`。
    ///
    /// # Errors
    /// [`Vault::passes`] と同じ。
    pub fn passes_with_until(&self) -> Result<Vec<(String, bool, Option<u64>)>, Error> {
        let path = self.pass_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "札の答えを読む")(e)),
        };
        let mut 行たち = text.lines();
        let Some(header) = 行たち.next() else {
            return Ok(Vec::new());
        };
        if header.trim() != PASS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{PASS_HEADER} を待っていました）"),
            ));
        }
        Ok(行たち
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let 動作 = 欄.next()?.trim();
                let 許した = match 欄.next()?.trim() {
                    "許した" => true,
                    "断った" => false,
                    _ => return None,
                };
                if 動作.is_empty() {
                    return None;
                }
                // **読めない期限は「期限なし」ではなく、その行を捨てる**（長く効く札を取り違えない）
                let まで = match 欄.next().map(str::trim) {
                    None | Some("") => None,
                    Some(残り) => Some(残り.strip_prefix("まで:")?.parse::<u64>().ok()?),
                };
                Some((動作.to_owned(), 許した, まで))
            })
            .collect())
    }

    /// 控えた答えを読む。**無ければ空**。
    ///
    /// **読めない行は、その行だけ捨てる** ——
    /// 1 行の壊れで**全部の札が消える**のは、この機能の目的に反する。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn passes(&self) -> Result<Vec<(String, bool)>, Error> {
        let path = self.pass_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(Error::io(&path, "札の答えを読む")(e)),
        };
        let mut 行たち = text.lines();
        let Some(header) = 行たち.next() else {
            return Ok(Vec::new());
        };
        if header.trim() != PASS_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{PASS_HEADER} を待っていました）"),
            ));
        }
        Ok(行たち
            .filter_map(|行| {
                let mut 欄 = 行.split('\t');
                let 動作 = 欄.next()?.trim();
                // **知らない言葉は捨てる。**「許した」以外を許しに読まない
                let 許した = match 欄.next()?.trim() {
                    "許した" => true,
                    "断った" => false,
                    _ => return None,
                };
                if 動作.is_empty() {
                    return None;
                }
                Some((動作.to_owned(), 許した))
            })
            .collect())
    }

    /// 予定のファイル。
    #[must_use]
    pub fn schedule_path(&self) -> PathBuf {
        self.dir.join("schedule.tsv")
    }

    /// 予定を読む。**始まりの早い順に並べて返す。**
    ///
    /// 無ければ空を返す（**無いことと壊れていることを混ぜない**）。
    /// 読めない行は**その行だけ捨てる** —— 1 行の壊れで予定ごと消えるのは事故である。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn schedule(&self) -> Result<Vec<Appointment>, Error> {
        let path = self.schedule_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "予定を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != SCHEDULE_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{SCHEDULE_HEADER} を待っていました）"),
            ));
        }
        let mut 一覧: Vec<Appointment> = lines
            .filter(|line| !line.trim().is_empty())
            .filter_map(Appointment::from_line)
            .collect();
        // **人は時間順に読む。**入れた順ではない
        一覧.sort_by_key(Appointment::start);
        Ok(一覧)
    }

    /// 予定を書き出す。**自分だけが読める形で置く**（0600）。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_schedule(&self, 予定: &[Appointment]) -> Result<(), Error> {
        let mut out = String::from(SCHEDULE_HEADER);
        out.push('\n');
        let mut 並べ替え = 予定.to_vec();
        並べ替え.sort_by_key(Appointment::start);
        for 一つ in &並べ替え {
            out.push_str(&一つ.to_line());
            out.push('\n');
        }
        self.write_private(&self.schedule_path(), &out, "予定を書く")
    }

    /// 会った相手の住所を何人まで覚えるか。**古い方から忘れる。**
    pub const MET_MAX: usize = 64;

    /// 会った相手の住所のファイル。
    #[must_use]
    pub fn met_path(&self) -> PathBuf {
        self.dir.join("met.tsv")
    }

    /// **ルームで会った相手の、最後の住所**を読む（0.1.32）。
    ///
    /// 連絡帳（`contacts.tsv`）は**人が呼び名を付けた相手**だけを持つ。
    /// そのため、名前を付けていない相手は、鍵を運ばないと二度と呼べなかった。
    /// ここは呼び名を持たない。**表示に使わず、呼ぶときの宛先だけに使う**
    /// （知らない相手を、知っているように見せない・D46）。
    ///
    /// 無ければ空。古い順に並ぶ。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn met(&self) -> Result<Vec<(PublicKey, String)>, Error> {
        let path = self.met_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "会った相手を読む"))?;
        let mut lines = text.lines();
        let header = lines.next().unwrap_or_default().trim();
        if header != MET_HEADER {
            return Err(Error::malformed(
                &path,
                format!("見出しが違います（{MET_HEADER} を待っていました）"),
            ));
        }
        let mut 一覧: Vec<(PublicKey, String)> = Vec::new();
        for line in lines {
            let mut 欄 = line.split('\t');
            let (Some(鍵), Some(住所)) = (欄.next(), 欄.next()) else {
                continue;
            };
            // **読めない行は捨てる。**捨てたことを理由に全体を落とさない
            let Ok(鍵) = 鍵.trim().parse::<PublicKey>() else {
                continue;
            };
            let 住所 = 住所.trim();
            if 住所.is_empty() {
                continue;
            }
            一覧.retain(|(k, _)| *k != 鍵);
            一覧.push((鍵, 住所.to_owned()));
        }
        Ok(一覧)
    }

    /// 会った相手の住所を書き留める。**同じ相手は新しい住所で書き換える。**
    ///
    /// 住所が相手のものかは、呼ぶ側（経路で確定した相手と、住所の中の鍵の一致）が確かめる。
    ///
    /// # Errors
    /// 住所が置けない形のとき [`Error::BadAddress`]、書けないとき [`Error::Io`]。
    pub fn save_met(&self, key: PublicKey, address: &str) -> Result<(), Error> {
        let address = contacts::check_address(address)?;
        let mut 一覧 = self.met()?;
        一覧.retain(|(k, _)| *k != key);
        一覧.push((key, address));
        let 余り = 一覧.len().saturating_sub(Self::MET_MAX);
        一覧.drain(..余り);
        let mut out = format!("{MET_HEADER}\n");
        for (鍵, 住所) in &一覧 {
            out.push_str(&format!("{鍵}\t{住所}\n"));
        }
        self.write_private(&self.met_path(), &out, "会った相手を書く")
    }

    /// 戸口の知り合いを読む。
    ///
    /// 2026-09-07 まで、知り合いは戸口の `HashSet` にしか無かった。
    /// **「一度開けた相手は、次から割符なしで開ける」が、
    /// アプリを閉じた瞬間に効かなくなっていた**（不具合）。
    ///
    /// 無ければ空を返す。**無いことと壊れていることを混ぜない。**
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn known(&self) -> Result<Vec<PublicKey>, Error> {
        let path = self.known_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "知り合いを読む"))?;
        parse_known(&path, &text)
    }

    /// 戸口の知り合いを書き出す。**同じ相手は 1 度だけ書く。**
    ///
    /// 一覧であって履歴ではないので、順序にも重複にも意味を持たせない。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_known(&self, known: &[PublicKey]) -> Result<(), Error> {
        let mut 済み = std::collections::HashSet::new();
        let mut out = String::from(KNOWN_HEADER);
        out.push('\n');
        for key in known {
            if 済み.insert(key.to_string()) {
                out.push_str(&format!("{key}\n"));
            }
        }
        self.write_private(&self.known_path(), &out, "知り合いを書く")
    }

    /// 預かり所の宛先を読む。**置いていなければ [`None`]。**
    ///
    /// 預かり所は**任意**である（`docs/relay.md`）。
    /// 置かなければ、相手が起動している間だけ届く形になる。
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn postbox(&self) -> Result<Option<String>, Error> {
        let path = self.postbox_path();
        if !path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "預かり所を読む"))?;
        let mut lines = text.lines();
        if lines.next() != Some(POSTBOX_HEADER) {
            return Err(Error::Malformed {
                path,
                why: format!("見出しが {POSTBOX_HEADER} ではありません"),
            });
        }
        Ok(lines
            .next()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned))
    }

    /// 預かり所の宛先を置く。[`None`] で外す。
    ///
    /// **1 行に 1 つ。**改行やタブが入った物は受け取らない ——
    /// 入ると、次の行が別の意味を持ってしまう。
    ///
    /// # Errors
    /// 改行やタブが入っているとき [`Error::Malformed`]、書けないとき [`Error::Io`]。
    pub fn save_postbox(&self, 宛先: Option<&str>) -> Result<(), Error> {
        let 宛先 = 宛先.map(str::trim).filter(|a| !a.is_empty());
        if let Some(a) = 宛先 {
            if a.contains(['\n', '\r', '\t']) {
                return Err(Error::Malformed {
                    path: self.postbox_path(),
                    why: "宛先に改行やタブは入れられません".into(),
                });
            }
        }
        let out = format!("{POSTBOX_HEADER}\n{}\n", 宛先.unwrap_or_default());
        self.write_private(&self.postbox_path(), &out, "預かり所を書く")
    }

    /// プロフィールを読む。**無ければ空。**
    ///
    /// # Errors
    /// 見出しが違うとき [`Error::Malformed`]、読めないとき [`Error::Io`]。
    pub fn profiles(&self) -> Result<Profiles, Error> {
        let path = self.profiles_path();
        if !path.exists() {
            return Ok(Profiles::new());
        }
        let text = fs::read_to_string(&path).map_err(Error::io(&path, "プロフィールを読む"))?;
        parse_profiles(&path, &text)
    }

    /// プロフィールを書き出す。
    ///
    /// # Errors
    /// 書けないとき [`Error::Io`]。
    pub fn save_profiles(&self, profiles: &Profiles) -> Result<(), Error> {
        let mut out = String::from(PROFILES_HEADER);
        out.push('\n');
        for p in profiles.iter() {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                p.who().to_field(),
                p.name(),
                p.bio(),
                p.avatar().unwrap_or_default()
            ));
        }
        self.write_private(&self.profiles_path(), &out, "プロフィールを書く")
    }

    fn write_seed(&self, seed: &Seed) -> Result<(), Error> {
        let mut bytes = seed.to_bytes();
        let mut text = format!("{SEED_HEADER}\n{}\n", base32::encode(&bytes));
        bytes.zeroize();
        let result = self.write_private(&self.seed_path(), &text, "シードを書く");
        text.zeroize();
        result
    }

    /// **自分だけが読める形で**置く。
    ///
    /// 先に権限を絞ってから中身を書く。逆にすると、絞るまでの一瞬だけ他人に読める。
    fn write_private(&self, path: &Path, text: &str, doing: &'static str) -> Result<(), Error> {
        fs::create_dir_all(&self.dir).map_err(Error::io(&self.dir, "置き場所を作る"))?;
        set_mode(&self.dir, 0o700)?;

        // 中身を入れる前に作って、権限を絞る
        if !path.exists() {
            fs::write(path, "").map_err(Error::io(path, doing))?;
        }
        set_mode(path, 0o600)?;
        fs::write(path, text).map_err(Error::io(path, doing))
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> Result<(), Error> {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .map_err(Error::io(path, "権限を絞る"))
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) -> Result<(), Error> {
    // Windows の ACL は unix の mode とは別物。**ここで嘘を書かない。**
    // `warifu-vault` を Windows で使う前に、ACL を絞る形を書き足すこと。
    Ok(())
}

/// 他人にも読める置き方になっていないか。
#[cfg(unix)]
fn ensure_private(path: &Path) -> Result<(), Error> {
    use std::os::unix::fs::PermissionsExt as _;
    let mode = fs::metadata(path)
        .map_err(Error::io(path, "権限を見る"))?
        .permissions()
        .mode()
        & 0o777;
    if mode & 0o077 != 0 {
        return Err(Error::Exposed {
            path: path.to_path_buf(),
            mode,
        });
    }
    Ok(())
}

#[cfg(not(unix))]
fn ensure_private(_path: &Path) -> Result<(), Error> {
    Ok(())
}

fn parse_seed(path: &Path, text: &str) -> Result<Seed, Error> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default().trim();
    if header != SEED_HEADER {
        return Err(Error::malformed(
            path,
            format!("見出しが違います（{SEED_HEADER} を待っていました）"),
        ));
    }
    let body = lines.next().unwrap_or_default().trim();
    parse_phrase(path, body)
}

fn parse_phrase(path: &Path, phrase: &str) -> Result<Seed, Error> {
    let trimmed = phrase.trim();
    if trimmed.len() != SEED_TEXT_LEN {
        return Err(Error::malformed(
            path,
            format!(
                "{SEED_TEXT_LEN} 文字でなければなりません（{} 文字でした）",
                trimmed.len()
            ),
        ));
    }
    let mut raw =
        base32::decode(trimmed).ok_or_else(|| Error::malformed(path, "base32 として読めません"))?;
    let bytes: [u8; 32] = raw.as_slice().try_into().map_err(|_| {
        Error::malformed(path, format!("32 byte になりません（{} byte）", raw.len()))
    })?;
    raw.zeroize();
    Ok(Seed::from_bytes(bytes))
}

/// 知り合いの一覧を読む。
///
/// **1 行壊れただけで全員が入れなくなるのは、代償が大きすぎる**（名簿と同じ構え）。
/// 読めない行は捨てて先へ進む。
/// プロフィールを読む。**壊れた行は捨てて先へ進む**（名簿と同じ構え）。
fn parse_profiles(path: &Path, text: &str) -> Result<Profiles, Error> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default().trim();
    if header != PROFILES_HEADER {
        return Err(Error::malformed(
            path,
            format!("見出しが違います（{PROFILES_HEADER} を待っていました）"),
        ));
    }

    let mut 面々 = Profiles::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let mut 欄 = line.split('\t');
        let (Some(誰), Some(名), Some(一言)) = (欄.next(), 欄.next(), 欄.next()) else {
            continue;
        };
        let Some(who) = Who::from_field(誰.trim()) else {
            continue;
        };
        // **上限を超えた行は捨てる。**書けない値を読み戻さない
        let Ok(mut p) = Profile::new(who, 名, 一言) else {
            continue;
        };
        // 顔は欄が無くてもよい（古い行・置いていない人）
        let _ = p.set_avatar(欄.next());
        面々.put(p);
    }
    Ok(面々)
}

fn parse_known(path: &Path, text: &str) -> Result<Vec<PublicKey>, Error> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default().trim();
    if header != KNOWN_HEADER {
        return Err(Error::malformed(
            path,
            format!("見出しが違います（{KNOWN_HEADER} を待っていました）"),
        ));
    }

    let mut 一覧 = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // **後ろに欄が増えても読めるようにしておく。**
        // いま書くのは 1 欄だけだが、あとで「いつ開けたか」を足したくなったとき、
        // 版を上げずに済む（`contacts.tsv` で払った授業料を二度払わない）
        let 先頭 = line.split('\t').next().unwrap_or_default().trim();
        // **読めない行は捨てる。**捨てたことを理由に全体を落とさない
        if let Ok(key) = 先頭.parse::<PublicKey>()
            && !一覧.contains(&key)
        {
            一覧.push(key);
        }
    }
    Ok(一覧)
}

fn parse_contacts(path: &Path, text: &str) -> Result<Contacts, Error> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default().trim();
    // **古いものを黙って壊さない。**手元にある v1 はそのまま読める
    let 欄の数 = match header {
        CONTACTS_HEADER_V1 => 3,
        CONTACTS_HEADER_V2 => 4,
        CONTACTS_HEADER_V3 => 5,
        _ => {
            return Err(Error::malformed(
                path,
                format!("見出しが違います（{CONTACTS_HEADER_V3} を待っていました）"),
            ));
        }
    };

    let mut contacts = Contacts::new();
    let mut skipped = 0usize;
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        match parse_contact_line(line, 欄の数) {
            Some((key, label, added_at, address, note)) => {
                contacts.push_raw(key, label, added_at, address, note);
            }
            None => skipped += 1,
        }
    }
    contacts.note_skipped(skipped);
    Ok(contacts)
}

/// 名簿の 1 行を読む。**欄の数は版が決める。**
///
/// 欄が多い行も少ない行も受け取らない ——
/// **半端に読むと、住所の欄に呼び名が入るような形で通ってしまう。**
fn parse_contact_line(
    line: &str,
    欄の数: usize,
) -> Option<(PublicKey, String, u64, Option<String>, String)> {
    let cells: Vec<&str> = line.split('\t').collect();
    if cells.len() != 欄の数 {
        return None;
    }
    let key: PublicKey = cells[0].trim().parse().ok()?;
    let label = cells[1].trim();
    let added_at: u64 = cells[2].trim().parse().ok()?;
    if label.is_empty() {
        return None;
    }
    // **空の欄は「まだ知らない」。**行を捨てる理由にしない
    let address = cells
        .get(3)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    // **覚え書きは無くてもよい**（v1 / v2 の行にはそもそも欄が無い）
    let note = cells
        .get(4)
        .map(|s| s.trim())
        .unwrap_or_default()
        .to_owned();
    Some((key, label.to_owned(), added_at, address, note))
}

#[cfg(test)]
mod 家の試験 {
    use super::*;

    // 2026-09-12、Windows で踏んだ —— **画面からルームに入れなかった。**
    // 主催側のログに `待受: 誰かが来た` が 1 件も出ず、同じ鍵を `warifu.exe` に
    // 渡すと 1 秒で繋がった。**シェルは HOME を立てるが、画面には無い。**

    #[test]
    fn home_があればそれを使う() {
        assert_eq!(
            家を決める(Some(OsStr::new("/home/x")), Some(OsStr::new("C:/Users/x"))),
            Some(PathBuf::from("/home/x"))
        );
    }

    #[test]
    fn home_が無ければ_userprofile_を使う() {
        // **これが無いと、Windows の画面は身元の置き場所を開けない**
        assert_eq!(
            家を決める(None, Some(OsStr::new("C:/Users/x"))),
            Some(PathBuf::from("C:/Users/x"))
        );
    }

    #[test]
    fn 空の_home_は_無いものとして扱う() {
        // 空文字で設定済みにされていることがある。**空を家にすると、根に書く**
        assert_eq!(
            家を決める(Some(OsStr::new("")), Some(OsStr::new("C:/Users/x"))),
            Some(PathBuf::from("C:/Users/x"))
        );
    }

    #[test]
    fn どちらも無ければ_決めない() {
        // **勝手に決めない。**どこかに書き始めるより、言って止まるほうがよい
        assert_eq!(家を決める(None, None), None);
    }

    #[test]
    fn 空が両方なら_決めない() {
        assert_eq!(家を決める(Some(OsStr::new("")), Some(OsStr::new(""))), None);
    }
}

#[cfg(test)]
mod 札の期限の試験 {
    use super::*;

    fn 仮の置き場() -> Vault {
        let dir = std::env::temp_dir().join(format!(
            "warifu-vault-pass-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("作れる");
        Vault::at(dir)
    }

    #[test]
    fn 連れて入る席は_部屋ごとに置き換え_誰も選ばない行も残り_外すと全部に戻る() {
        let v = 仮の置き場();
        assert!(v.room_seats().expect("無くても読める").is_empty());
        v.save_room_seats(
            "A",
            Some(&[
                "見積 のエージェント".to_owned(),
                "docs のエージェント".to_owned(),
            ]),
        )
        .expect("書ける");
        v.save_room_seats("B", Some(&[]))
            .expect("誰も選ばなくても書ける");
        v.save_room_seats(
            "A",
            Some(&[
                "見積 のエージェント".to_owned(),
                "見積 のエージェント".to_owned(),
            ]),
        )
        .expect("置き換えられる");
        assert_eq!(
            v.room_seats().expect("読める"),
            vec![
                ("B".to_owned(), Vec::<String>::new()),
                ("A".to_owned(), vec!["見積 のエージェント".to_owned()]),
            ]
        );
        v.save_room_seats("B", None).expect("消せる");
        assert_eq!(v.room_seats().expect("読める").len(), 1);
    }

    #[test]
    fn 部屋の組は_部屋と名前ごとに置き換え_空なら消え_畳めば部屋ごと消える() {
        let v = 仮の置き場();
        assert!(v.room_groups().expect("無くても読める").is_empty());
        v.save_room_group("A", "男子", &["たろう".to_owned(), "mac mini".to_owned()])
            .expect("書ける");
        v.save_room_group("A", "女子", &["はなこ".to_owned()])
            .expect("書ける");
        v.save_room_group("B", "男子", &["じろう".to_owned()])
            .expect("書ける");
        // 同じ名前は置き換える（いちばん新しいものが勝つ）
        v.save_room_group("A", "男子", &["たろう".to_owned()])
            .expect("書ける");
        assert_eq!(
            v.room_groups_of("A").expect("読める"),
            vec![
                ("女子".to_owned(), vec!["はなこ".to_owned()]),
                ("男子".to_owned(), vec!["たろう".to_owned()]),
            ]
        );
        // 空の面々は、その組を消す
        v.save_room_group("A", "女子", &[]).expect("消せる");
        assert_eq!(v.room_groups_of("A").expect("読める").len(), 1);
        // 部屋を畳めば、その部屋の組は全部消える。ほかの部屋は残る
        v.forget_room_groups("A").expect("消せる");
        assert!(v.room_groups_of("A").expect("読める").is_empty());
        assert_eq!(v.room_groups_of("B").expect("読める").len(), 1);
        v.forget_room_groups("B").expect("消せる");
        assert!(
            !v.room_groups_path().exists(),
            "最後の組が消えたらファイルごと消す"
        );
    }

    #[test]
    fn 配った名簿は_部屋ごとに置き換え_空なら消える() {
        let v = 仮の置き場();
        assert!(v.hosted_live_of("A").expect("無くても読める").is_empty());
        v.save_hosted_live("A", &["k1".to_owned(), "k2".to_owned()])
            .expect("書ける");
        v.save_hosted_live("B", &["k3".to_owned()]).expect("書ける");
        v.save_hosted_live("A", &["k2".to_owned()]).expect("書ける");
        assert_eq!(v.hosted_live_of("A").expect("読める"), vec!["k2"]);
        assert_eq!(v.hosted_live_of("B").expect("読める"), vec!["k3"]);
        v.save_hosted_live("A", &[]).expect("書ける");
        v.save_hosted_live("B", &[]).expect("書ける");
        assert!(
            !v.hosted_live_path().exists(),
            "最後の部屋が消えたらファイルごと消す"
        );
    }

    #[test]
    fn 主催した部屋の名簿は_部屋ごとに置き換え_空なら消える() {
        let v = 仮の置き場();
        assert!(v.hosted_members().expect("無くても読める").is_empty());
        v.save_hosted_members("A", &["k1".to_owned(), "k2".to_owned()])
            .expect("書ける");
        v.save_hosted_members("B", &["k3".to_owned()])
            .expect("書ける");
        // 外した相手（k2）は、置き換えで消える
        v.save_hosted_members("A", &["k1".to_owned()])
            .expect("書ける");
        let mut 行 = v.hosted_members().expect("読める");
        行.sort();
        assert_eq!(
            行,
            vec![
                ("A".to_owned(), "k1".to_owned()),
                ("B".to_owned(), "k3".to_owned())
            ]
        );
        // 1 人ずつ足す・外す（入った・抜けた）
        v.add_hosted_member("A", "k4").expect("足せる");
        v.add_hosted_member("A", "k4").expect("二度目は何もしない");
        assert_eq!(v.hosted_members_of("A").expect("読める"), vec!["k1", "k4"]);
        v.forget_hosted_member("A", "k1").expect("外せる");
        v.forget_hosted_member("A", "居ない")
            .expect("居なくても失敗しない");
        assert_eq!(v.hosted_members_of("A").expect("読める"), vec!["k4"]);
        v.save_hosted_members("A", &[]).expect("消せる");
        v.save_hosted_members("B", &[]).expect("消せる");
        assert!(
            !v.hosted_members_path().exists(),
            "最後の部屋が空ならファイルごと消す"
        );
    }

    #[test]
    fn 道具の許可で通すかは_入れて切れる_無ければ偽() {
        let v = 仮の置き場();
        assert!(!v.terminal_approval().expect("無くても読める"));
        v.save_terminal_approval(true).expect("書ける");
        assert!(v.terminal_approval().expect("読める"));
        v.save_terminal_approval(false).expect("消せる");
        assert!(!v.terminal_approval().expect("読める"));
        v.save_terminal_approval(false).expect("無くても消せる");
    }

    #[test]
    fn 端末の許可で送る口は_入れた口だけ載り_切ると消える() {
        let v = 仮の置き場();
        assert!(v.mail_terminal_sends().expect("無くても読める").is_empty());
        v.save_mail_terminal_send("a@example.com", true)
            .expect("書ける");
        v.save_mail_terminal_send("b@example.com", true)
            .expect("書ける");
        v.save_mail_terminal_send("a@example.com", true)
            .expect("2 回入れても 1 行");
        assert_eq!(
            v.mail_terminal_sends().expect("読める"),
            vec!["b@example.com".to_owned(), "a@example.com".to_owned()]
        );
        v.save_mail_terminal_send("b@example.com", false)
            .expect("書ける");
        assert_eq!(
            v.mail_terminal_sends().expect("読める"),
            vec!["a@example.com".to_owned()]
        );
    }

    #[test]
    fn 期限つきの札が往復し_期限の無い札は今までどおり読める() {
        // 0.1.41・D129 —— 人が前もって「24 時間聞かない」を出せる
        let v = 仮の置き場();
        v.save_passes_with_until(&[
            ("contacts.add".to_owned(), true, Some(1_800_000_000)),
            ("room.join".to_owned(), true, None),
            ("voice.say".to_owned(), false, None),
        ])
        .expect("書ける");
        assert_eq!(
            v.passes_with_until().expect("読める"),
            vec![
                ("contacts.add".to_owned(), true, Some(1_800_000_000)),
                ("room.join".to_owned(), true, None),
                ("voice.say".to_owned(), false, None),
            ]
        );
        // **古い読み手（期限を知らない）も同じ行を読める**
        assert_eq!(
            v.passes().expect("読める"),
            vec![
                ("contacts.add".to_owned(), true),
                ("room.join".to_owned(), true),
                ("voice.say".to_owned(), false),
            ]
        );
    }

    #[test]
    fn 読めない期限の行は_その行だけ捨てる() {
        let v = 仮の置き場();
        fs::write(
            v.pass_path(),
            "warifu-pass-v1\ncontacts.add\t許した\tまで:いつか\nroom.join\t許した\n",
        )
        .expect("書ける");
        assert_eq!(
            v.passes_with_until().expect("読める"),
            vec![("room.join".to_owned(), true, None)]
        );
    }
}
