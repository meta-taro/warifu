//! 会議の知らせ。[`Intent`] との行き来だけを持つ。

use warifu_core::PublicKey;
use warifu_intent::{Intent, Kind};

use warifu_link::Report;

use crate::{Error, MeetingId, Roster, Signal};

/// 招集。
const INVITE: &str = "meeting.invite";
/// 参加。
const JOIN: &str = "meeting.join";
/// 退出。
const LEAVE: &str = "meeting.leave";
/// 下ごしらえ。
const SIGNAL: &str = "meeting.signal";
/// 測った回線。
const LINK: &str = "meeting.link";
/// 紹介（**D41**）。3 人目が既存の面々の住所を知るための知らせ。
const INTRODUCE: &str = "meeting.introduce";
/// 会議の中で文字を送る（チャット）。
const TEXT: &str = "meeting.text";
/// ここまで持っている（入り直す客が主催へ・0.1.42）。
const SINCE: &str = "meeting.since";
/// 抜けた分を何件渡したか（主催が入り直した客へ・0.1.60）。
const CAUGHT_UP: &str = "meeting.caughtup";
/// 主催がその客を部屋から外した（主催から外した客へ・0.1.67）。
const KICKED: &str = "meeting.kicked";
/// 会議の中で画像を送る（チャット）。
const IMAGE: &str = "meeting.image";
/// **同時編集の居場所**（0.1.43）。誰がどの文書のどこに居るか。
const PRESENCE: &str = "meeting.presence";
/// **会議中にペンで書いた線**（0.1.62）。まとめず・捨てず・順に運ぶ。
const INK: &str = "meeting.ink";
/// **メンションされた行を受けた**（D130・0.1.44）。
const ACK: &str = "meeting.ack";
/// **返信の印**（11-11）。どの行が、どの行への返信か。
const REPLY: &str = "meeting.reply";
/// **発言への反応**（0.1.63）。どの行に、誰が、どの種を付けたか外したか。
const REACT: &str = "meeting.react";
/// 反応の種（`ok` など）の長さの上限（バイト）。**受け取る側でも数える**（D15）。
pub const REACT_KIND_MAX: usize = 32;
/// 居場所の文書の名前と場所の、それぞれの長さの上限（バイト）。**受け取る側でも数える**（D15）。
///
/// 文書の名前は `<remote>#<相対パス>`、場所は小さな JSON（行・列・ブランチ）で、どちらも数百バイトに収まる。
pub const PRESENCE_MAX: usize = 512;
/// 書き込みの荷の長さの上限（バイト）。**受け取る側でも数える**（D15）。
///
/// 机の線の 1 行（1 KB）に、文書の名前と飾りごと収まる長さ。
pub const INK_MAX: usize = 900;
/// **本人の名乗り**（プロフィール・**D75**）。
const PROFILE: &str = "meeting.profile";
/// **ルームキーを、その相手にだけ手渡す**（2026-10-20）。
const KEY: &str = "meeting.key";

/// 手渡すルームキーの長さの上限（バイト）。**受け取る側でも数える**（D15）。
/// いまの鍵は 400 バイトほど。宛先が長くなっても 4 KiB には収まる。
pub const KEY_MAX: usize = 4 * 1024;

/// ルームキーの頭。**これで始まらないものは鍵として運ばない。**
const KEY_PREFIX: &str = "WARIFU1-";

/// **部屋の合言葉を渡す口**（**D118**）。
///
/// **主催だけが送る。**戸口を通った直後の相手へ、その経路で渡す。
/// **鍵（`WARIFU1-…`）には載せない** —— 鍵は public な所に貼られる。
/// **口の名前に `-` は入れられない**（`warifu-intent` の `Kind` が
/// 小文字と数字だけを通す）。2026-09-17 に `meeting.room-secret` で落ちた。
const ROOM_SECRET: &str = "meeting.roomsecret";
/// **ルームの名前**（0.1.28）。居る人みんなで同じ名前を持つ。
const ROOM_NAME: &str = "meeting.roomname";
/// ルームの名前の長さ（バイト）。**画面の 1 行に収まる長さ**（名乗りの名前と同じ）。
pub const ROOM_NAME_MAX: usize = 128;
/// **部屋の組**（0.1.67・`@男子` のような組での呼び）。誰が決めてもよく、主催が配る。
const ROOM_GROUP: &str = "meeting.group";
/// 組の名前の長さ（バイト）。`@` のあとに打つ名前なので短く。
pub const GROUP_NAME_MAX: usize = 64;
/// 組に入れられる名前の数。**部屋の定員の上限より多くは要らない**（席の名で入れるので少し多めに）。
pub const GROUP_MEMBERS_MAX: usize = 64;
/// **ルームの印**（0.1.76）。アイコン・色・番号。誰が決めてもよく、主催が配る（ルームの名前と同じ）。
const ROOM_LOOK: &str = "meeting.roomlook";
/// ルームの印のアイコンと色の名の長さ（バイト）。英小文字とハイフンだけ。
pub const ROOM_LOOK_WORD_MAX: usize = 24;
/// ルームの印の番号の長さ（**文字**）。「3」「A」「12」のような、口で呼べる短いもの。
pub const ROOM_LOOK_NUMBER_MAX: usize = 4;
/// **ルームでのエージェントの扱い**（0.1.52）。主催が決め、居る人みんなで同じ扱いを持つ。
const ROOM_RULE: &str = "meeting.roomrule";
/// **部屋の使い道**（0.1.69）。主催が書き、居る人みんなで同じ文を持つ（掲示板の 1 番目の書き込みのように）。
const ROOM_PURPOSE: &str = "meeting.roompurpose";
/// 部屋の使い道の長さ（**文字**）。何を話すか・誰が何の役か・報告の出し先が収まる長さ。
pub const ROOM_PURPOSE_MAX: usize = 1000;
/// **話し手の場所**（0.1.52）。エージェントの名札と、起動した場所（机に名乗った名）を結ぶ。
const SPEAKER_PLACE: &str = "meeting.speakerplace";
/// **送った時刻**（0.1.53）。その発言を、送った側の時計でいつ出したか。
const SENT_AT: &str = "meeting.sentat";
/// **顔**（0.1.53）。その機械の人か席の顔（画像）。
const FACE: &str = "meeting.face";
/// **部屋の預け物の便**（0.1.68）。開けられない封を、決めた相手の機械へ運ぶ。
const VAULT: &str = "meeting.vault";
/// **リンクの札**（0.1.75）。発言に書いた URL の先の題・説明・サイト名・小さな絵。
const LINK_CARD: &str = "meeting.linkcard";
/// リンクの札の URL の長さ（バイト）。
pub const LINK_CARD_URL_MAX: usize = 2048;
/// リンクの札の題の長さ（バイト）。
pub const LINK_CARD_TITLE_MAX: usize = 300;
/// リンクの札の説明の長さ（バイト）。
pub const LINK_CARD_DESC_MAX: usize = 1000;
/// リンクの札のサイト名の長さ（バイト）。1 バイトの長さで運ぶ。
pub const LINK_CARD_SITE_MAX: usize = 255;
/// リンクの札の絵の大きさ（バイト）。顔と同じ 64 KiB。**送る側でも受ける側でも数える。**
pub const LINK_CARD_IMAGE_MAX: usize = 64 * 1024;
/// **画面を見る**（0.1.75）。任せた相手の機械の画面を、割符の窓で見る。
const SCREEN: &str = "meeting.screen";
/// 画面の 1 枚の大きさの上限（バイト）。JPEG だけ。**送る側でも受ける側でも数える。**
pub const SCREEN_FRAME_MAX: usize = 400 * 1024;
/// 断るときの訳の長さ（バイト）。
pub const SCREEN_REASON_MAX: usize = 300;
/// 操作で送るキーの名の長さ（バイト・ASCII）。`Enter`・`ArrowLeft`・`F12`・`a` など。
pub const SCREEN_KEY_MAX: usize = 32;
/// 操作で一度に送る文字の長さ（バイト）。日本語の変換を確定した 1 回分が収まる長さ。
pub const SCREEN_TEXT_MAX: usize = 1000;
/// **急ぎ（汽笛）**（0.1.77）。相手の機械の人を、全画面と音で呼ぶ。
const URGENT: &str = "meeting.urgent";
/// ファイルの欠片（M8・12-25）。古い版は知らない知らせとして読み飛ばす。
const FILE: &str = "meeting.file";
/// 急ぎの 1 つの欄の長さ（バイト）。2 バイトの長さで運ぶ。
pub const URGENT_FIELD_MAX: usize = 512;
/// 預け物の便の荷の上限（バイト）。宛先 32 人分の封が収まる大きさ（画像と同じ）。
pub const VAULT_MAX: usize = 512 * 1024;
/// 顔の大きさの上限（バイト）。**送る側でも受ける側でも数える**（D15）。
///
/// 置ける顔の上限（`warifu-vault` の `AVATAR_MAX_BYTES`）と同じ 64 KiB。
pub const FACE_MAX: usize = 64 * 1024;

/// **ルームでのエージェントの扱い**（0.1.52）。
///
/// 社外の人が居るルームで、エージェントが勝手に話さないようにする。**決めるのはルームの主催（人）。**
/// 各機械の割符が、自分の機械のエージェントの発言をこの扱いで止める（古い版の機械には効かない）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum エージェントの扱い {
    /// これまでどおり。
    #[default]
    ふつう,
    /// `@名前` で呼ばれた発言への返信だけ流せる（`@all` は名指しに数えない）。
    名指しだけ,
    /// 読むだけ。何も流せない。
    読むだけ,
}

impl エージェントの扱い {
    /// 網と控えに書く 1 バイト。
    #[must_use]
    pub fn 数(self) -> u8 {
        match self {
            Self::ふつう => 0,
            Self::名指しだけ => 1,
            Self::読むだけ => 2,
        }
    }

    /// [`Self::数`] の逆。知らない数は `None`（**知らないものを知っているふりはしない**）。
    #[must_use]
    pub fn 数から(n: u8) -> Option<Self> {
        match n {
            0 => Some(Self::ふつう),
            1 => Some(Self::名指しだけ),
            2 => Some(Self::読むだけ),
            _ => None,
        }
    }
}

/// 測定値の塊の長さ。`[上り 8][下り 8][経過秒 4]`。
const LINK_LEN: usize = 20;
/// 住所の長さの上限。**受け取る側でも数える**（D15）。
/// `WARIFU1-` + base32 の宛先は数百バイトに収まる。1 KiB あれば足りる。
const ADDRESS_MAX: usize = 1024;
/// 文字の長さの上限（バイト）。**受け取る側でも数える**（D15）。
/// 会議の中の一言に 16 KiB は十分で、これを超えるなら別の手段で渡すべきものである。
const TEXT_MAX: usize = 16 * 1024;

/// 画像の大きさの上限（バイト）。**受け取る側でも数える**（D15）。
///
/// 画面で縮めてから送る（長い辺 1600px・JPEG）。読める写真やスクリーンショットは
/// これに収まる。**原寸を渡す口ではない** —— 原寸が要るなら別の手段で渡す。
pub const IMAGE_MAX: usize = 512 * 1024;

/// 運べる画像の型。**描く側が安全に描けるものだけ。**
///
/// SVG は入れない —— 中に script を持てる。
const IMAGE_TYPES: [&str; 4] = ["image/jpeg", "image/png", "image/webp", "image/gif"];

/// 名乗りの名前の長さ（バイト）。**画面の 1 行に収まる長さ**
/// （`warifu-vault` の 32 文字を、日本語 1 文字 4 バイトで見込む）。
const PROFILE_NAME_MAX: usize = 128;
/// 名乗りの紹介の長さ（バイト）。**140 文字を同じ見込みで。**
const PROFILE_BIO_MAX: usize = 560;

/// 話し手の札の長さ（バイト）。
///
/// **画面の 1 行に収まる長さに切る。**`warifu-desk` が 32 文字で切っているのに合わせ、
/// 日本語 1 文字 4 バイトを見込んで 128 バイトにする。
const SPEAKER_MAX: usize = 128;

/// 会議まわりで相手に渡すもの。
///
/// **これを受け取っても、何も起きない。**読める形にして返すだけで、
/// 入るか・断るか・映像を張るかは呼ぶ側が決める（`decisions.md` **D5**）。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Notice {
    /// 会議に呼ぶ。名簿も一緒に渡す。
    ///
    /// フルメッシュでは、**入る側は他の参加者が誰かを知らないと繋ぎに行けない。**
    Invite {
        /// どの会議か。
        meeting: MeetingId,
        /// 今いる人。
        roster: Roster,
    },
    /// 入る。
    Join {
        /// どの会議か。
        meeting: MeetingId,
    },
    /// 出る。
    Leave {
        /// どの会議か。
        meeting: MeetingId,
    },
    /// **主催が、その客を部屋から外した**（0.1.67）。主催から、外した客へだけ送る。
    ///
    /// [`Notice::Leave`] は「主催が居なくなった・名簿に居ない」とも読めるので、客は入り直しに回る。
    /// これを受けた客は、入り直さずに部屋を畳み、帰り道を忘れる。主催は続けて `Leave` も送る ——
    /// 古い版（〜0.1.66）はこれを知らない知らせとして読み飛ばし、`Leave` だけを読む（今までどおり）。
    外した {
        /// どの会議か。
        meeting: MeetingId,
    },
    /// 映像を張るための下ごしらえ。
    Signal(Signal),
    /// **誰かの住所を紹介する**（**D41**）。
    ///
    /// 3 人目が入ったとき、**既に居る人の住所を知る手段が無い**（名簿は公開鍵しか運ばない）。
    /// 主催者がこれを配る。
    ///
    /// **住所の中身は解釈しない。**この層は経路（`warifu-net`）を知らないので、
    /// そのまま渡す文字列として持つ（SDP を読まないのと同じ構え）。
    ///
    /// **これは中継ではない。**流れるのは住所だけで、
    /// 繋がった後の映像は当人どうしを直接流れる（D7 に触れない・D41）。
    Introduce {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰の住所か。
        who: PublicKey,
        /// 住所そのもの。**読まない。**
        address: String,
    },
    /// **会議の中で文字を送る**（チャット）。
    ///
    /// **中身を検めない。**warifu は文字の意味を知らない（SDP を読まないのと同じ）。
    /// 改行も絵文字もそのまま通る。
    ///
    /// **空は送れない。**中身の無い通知で相手の注意を消費できてはいけない
    /// （D31 が「通知を出せること自体が資源」と書いた筋）。
    Text {
        /// どの会議か。
        meeting: MeetingId,
        /// **誰が言ったか**（**D48**）。
        ///
        /// 三者会議は星形である —— 参加者どうしは繋がっておらず、
        /// **主催だけが全員と繋がっている。**主催が聞いた文字をほかの人へ配るとき、
        /// **これが載っていないと、配られた側には全部が主催の発言に見える。**
        ///
        /// **直接届いた文字では、経路で確定した相手と一致するはず**である。
        /// 一致しないものを通すかは、受け取る側が決める（この層は運ぶだけ）。
        from: PublicKey,
        /// **そのエージェントの誰が言ったか**（人なら `None`）。
        ///
        /// この機械（**D55**）で同じ PC の AI が喋れるようになったが、
        /// 2026-09-08 まで**その発言は `from` に人の公開鍵を載せて飛んでいた。**
        /// こちらの画面では「docs の AI」と出るのに、
        /// **相手の画面では人が打ったのと区別が付かなかった。**
        ///
        /// この機械の中では「**繋いできた側は差出人を名乗れない。誰が言ったかはこの機械が刻む**」を
        /// 守っている。**線の向こうでも同じにする**ための札である。
        ///
        /// **`from` を置き換えるものではない。**エージェントの持ち主は `from` のまま ——
        /// 混ぜると、AI が別人のエージェントから喋れることになる。
        話し手: Option<String>,
        /// 中身。
        body: String,
    },
    /// **会議の中で画像を送る**（チャット）。
    ///
    /// 差出人と札の扱いは [`Notice::Text`] と同じ。**絵は読まない** ——
    /// ただし**頭のバイトが `型` と合うか**だけは見る。受け取った画面は、
    /// 名乗った型で描くからである。
    Image {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が送ったか（[`Notice::Text`] の `from` と同じ）。
        from: PublicKey,
        /// そのエージェントの誰が送ったか（人なら `None`）。
        話し手: Option<String>,
        /// 型（`image/jpeg` など）。[`IMAGE_TYPES`] のどれか。
        型: String,
        /// 中身。空は送れない。[`IMAGE_MAX`] まで。
        中身: Vec<u8>,
    },
    /// **ルームキーを、その相手にだけ手渡す**（2026-10-20）。
    ///
    /// 人が別の道（メール・チャットのアプリ）で渡すと、**鍵が外の網に出る。**
    /// 割符の線は暗号化されていて、相手の機械に直接届くので、ここで渡す。
    ///
    /// **送る側は、人が画面で承認してから送る。**受け取った側も、
    /// **入るかは人が画面で決める**（届いただけでは入らない・**D79** と同じ）。
    /// `meeting` は**この線で共にしている会議**であり、鍵の行き先とは限らない。
    Key {
        /// この線で共にしている会議（経路の宛先として使う）。
        meeting: MeetingId,
        /// 誰が渡したか。**受け取った側は、経路の相手と同じかを確かめる。**
        from: PublicKey,
        /// ルームキー（`WARIFU1-…`）。[`KEY_MAX`] まで。
        鍵: String,
    },
    /// **本人の名乗り**（**D75**）。名前と短い紹介を相手へ渡す。
    ///
    /// **これは本人確認ではない。**名乗った名前は誰でも真似できるので、
    /// **受け取った側が付けた呼び名があれば、そちらが勝つ**（**D46**）。
    /// 確かめるのは鍵である。
    ///
    /// **空にすると「名乗りを取り消す」意味になる**（消したことも伝わる必要がある）。
    Profile {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰の名乗りか。**経路で確定した相手と一致するはず**である。
        from: PublicKey,
        /// 表に出す名前。
        名前: String,
        /// 短い紹介。
        紹介: String,
    },
    /// 測った回線を渡す。
    ///
    /// **これは申告ではなく観測**（`warifu-link` の `Meter`）。
    /// 受け取った側では、**送る量を下げる方向にしか効かない**（`decisions.md` **D28**）。
    /// 相手が「下り 1 Gbps」と言っても、出せるのは自分の上りまでである。
    Link {
        /// どの会議か。
        meeting: MeetingId,
        /// 測定値。**絶対時刻ではなく経過秒で運ぶ**（時計のずれで壊れないため）。
        report: Report,
    },
    /// **部屋の合言葉を渡す**（**D118** / **#28** の本線 D）。
    ///
    /// # なぜ要るか
    ///
    /// **割符は 2 人の間のもの。**主催とゲスト A、主催とゲスト B ——
    /// **A と B の間には何も無い。**だから A が B を呼んでも、
    /// **B の戸口が黙って落とす**（**D31** の正しい拒否）。
    ///
    /// **合言葉を渡せば、A は B へ「この部屋の者だ」と示せる。**
    ///
    /// # これは秘密である
    ///
    /// **これを持っている人は、その部屋へ誰でも入れられる。**
    ///
    /// - **主催だけが送る。**受けた側が、さらに配り直さない
    /// - **戸口を通った相手にだけ送る。**通る前に渡す理由が無い
    /// - **記録に書かない。**`知らせの名` は種別だけを言う
    ///
    /// # 型で守っている
    ///
    /// **`[u8; 32]` を直に持たない。**`Notice` は `#[derive(Debug)]` なので、
    /// **生のバイト列を持たせると `{:?}` 1 つで合言葉が記録へ落ちる。**
    /// [`warifu_core::合言葉`] は `Debug` が「合言葉(出しません)」としか言わない ——
    /// **忘れても漏れない形**にしてある。
    RoomSecret {
        /// どの会議か。
        meeting: MeetingId,
        /// 合言葉。**`Debug` では中身が出ない。**
        合言葉: warifu_core::合言葉,
    },
    /// **ルームの名前**（0.1.28）。
    ///
    /// 名前を付けられるのは誰でもよい。**主催が配り、いちばん新しいものが勝つ。**
    /// 前は付けた人の画面にしか出ず、同じルームが機械ごとに別の名前で見えていた。
    ///
    /// **空にすると「名前を外す」意味になる**（外したことも伝わる必要がある）。
    RoomName {
        /// どのルームの名前か。
        meeting: MeetingId,
        /// 誰が付けたか。**主催が配り直すので、経路の相手とは限らない。**
        from: PublicKey,
        /// 名前。[`ROOM_NAME_MAX`] まで。
        名前: String,
    },
    /// **部屋の組**（0.1.67）。`@男子` と書けば、組に入れた名前の人と席が呼ばれる（メーリングリストの宛名のように）。
    ///
    /// 名前を付けるのと同じく、**誰が決めてもよい。主催が配り、いちばん新しいものが勝つ。**
    /// 入れるのは**呼び名**（`@` のあとに打つ名前・席の名札・人の名乗り）で、機械の鍵ではない ——
    /// 1 台の機械に席が何人も居るので、鍵では席を分けられない。呼ばれたかの見分けは `@名前` と同じ規則で、
    /// 呼ばれる側の機械が自分の名で照らす。
    ///
    /// **面々が空なら、その組を消す**（消したことも伝わる必要がある）。
    /// 古い版（〜0.1.66）は知らない知らせとして読み飛ばす（その機械では組で呼ばれない）。
    部屋の組 {
        /// どの部屋の組か。
        meeting: MeetingId,
        /// 誰が決めたか。**主催が配り直すので、経路の相手とは限らない。**
        from: PublicKey,
        /// 組の名前（`@` のあとに打つ）。[`GROUP_NAME_MAX`] まで。
        名前: String,
        /// 組に入れた呼び名。[`GROUP_MEMBERS_MAX`] まで。空なら組を消す。
        面々: Vec<String>,
    },
    /// **ルームの印**（0.1.76）。左の一覧と見出しに出すアイコン・色・番号。
    ///
    /// ルームが多いと、どれも同じ形で見分けられなかった。印を居る人みんなで同じにすれば、
    /// 「青の 3 番」と口で指せる。**誰が決めてもよい。主催が配り、いちばん新しいものが勝つ**（[`Notice::RoomName`] と同じ）。
    /// **3 つとも空なら外す**（ルームの id から決まる元の形に戻る）。
    /// 古い版（〜0.1.75）は知らない知らせとして読み飛ばす（その機械では元の形のまま）。
    ルームの印 {
        /// どのルームの印か。
        meeting: MeetingId,
        /// 誰が決めたか。**主催が配り直すので、経路の相手とは限らない。**
        from: PublicKey,
        /// アイコンの名（`star` など）。空なら決めていない。[`ROOM_LOOK_WORD_MAX`] まで。
        アイコン: String,
        /// 色の名（`blue` など・`none` は色なし）。空なら決めていない。[`ROOM_LOOK_WORD_MAX`] まで。
        色: String,
        /// 番号。空なら無し。[`ROOM_LOOK_NUMBER_MAX`] 文字まで。
        番号: String,
    },
    /// **ルームでのエージェントの扱い**（0.1.52）。
    ///
    /// **主催だけが決める。**主催が配り、新しく入った人へも渡す。受け取る側は、主催からのものだけを受ける。
    /// 古い版（〜0.1.51）は知らない知らせとして読み飛ばす（その機械のエージェントには効かない）。
    RoomRule {
        /// どのルームか。
        meeting: MeetingId,
        /// 扱い。
        扱い: エージェントの扱い,
    },
    /// **部屋の使い道**（0.1.69）。この部屋で何を話すか・話さないか、誰が何の役で居るか、報告はどこへ出すか。
    ///
    /// **主催だけが書く。**主催が配り、新しく入った人へも渡す。受け取る側は、主催からのものだけを受ける
    /// （ゲストが書き換えて、ほかの人のエージェントの振る舞いを変えられないように）。
    /// **空なら、使い道を外す**（外したことも伝わる必要がある）。改行は通し、ほかの制御文字は通さない。
    /// 古い版（〜0.1.68）は知らない知らせとして読み飛ばす（その機械には使い道が出ない）。
    部屋の使い道 {
        /// どのルームか。
        meeting: MeetingId,
        /// 使い道の文。[`ROOM_PURPOSE_MAX`] 文字まで。
        文: String,
    },
    /// **その部屋の文字を、ここまで持っている**（0.1.42）。入り直す客が、参加より先に主催へ送る。
    ///
    /// 線が黙って切れると、主催が気づくまで（およそ 30 秒）に配った文字は、どこにも届かず消える。
    /// 主催はこの印より後の文字を、その客へ送り直す（客が部屋に居た間の分だけ）。
    ///
    /// **印が無い（`None`）なら、送り直さない。**何を持っているか分からない相手へ送り直すと、
    /// 見たことのある発言が新しい発言として 2 度届く（エージェントが 2 度動く）。
    ///
    /// 古い主催（〜0.1.41）は知らない知らせとして読み飛ばす。
    Since {
        /// どの会議か。
        meeting: MeetingId,
        /// 最後に持っている文字の印（[`Notice::文字の印`]）。
        最後: Option<[u8; 32]>,
    },
    /// **抜けた分を何件渡したか**（0.1.60）。主催が [`Notice::Since`] に答えて、送り直したあとに言う。
    ///
    /// 戻った側はこれで「抜けた分を N 件取り戻した」と人とエージェントに言える。
    /// `取り戻せない` は、主催も客の印を持っておらず（控えより古い・主催が交代した）、抜けた分を渡せなかったこと。
    ///
    /// 古い版（〜0.1.59）は知らない知らせとして読み飛ばす。
    追いついた {
        /// どの会議か。
        meeting: MeetingId,
        /// 送り直した文字の数。
        件数: u32,
        /// 抜けた分を渡せなかったと分かったか。
        取り戻せない: bool,
    },
    /// **同時編集の居場所**（0.1.43・内部の Issue 035）。誰がどの文書のどこを見ているか。
    ///
    /// **文書も場所も読まない。**中身（パス・行・列・ブランチ）は文書を扱う側が決める。
    /// 長さと、行を壊す字だけを見る。**場所が空 ＝ その文書を閉じた。**
    /// 差出人と札の扱いは [`Notice::Text`] と同じ。
    ///
    /// 古い版（〜0.1.42）は知らない知らせとして読み飛ばす。
    Presence {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰の居場所か（[`Notice::Text`] の `from` と同じ）。
        from: PublicKey,
        /// その機械の誰か（エージェントや文書の道具。人なら `None`）。
        話し手: Option<String>,
        /// どの文書か（空にしない）。
        文書: String,
        /// 文書の中のどこか（空なら閉じた）。
        場所: String,
    },
    /// **会議中にペンで書いた線**（0.1.62・書き込み）。
    ///
    /// [`Notice::Presence`] と違い、**まとめない・捨てない・送った順に運ぶ**（途中の点が 1 つ落ちると形が崩れる）。
    /// **荷は読まない**（中身は文書を扱う側が決める）。長さと、行を壊す字だけを見る。
    /// 差出人と札の扱いは [`Notice::Text`] と同じ。
    ///
    /// 古い版（〜0.1.61）は知らない知らせとして読み飛ばす。
    書き込み {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が書いたか（[`Notice::Text`] の `from` と同じ）。
        from: PublicKey,
        /// その機械の誰か（文書の道具。人なら `None`）。
        話し手: Option<String>,
        /// どの文書か（空にしない）。
        文書: String,
        /// 線の中身（空にしない・[`INK_MAX`] バイトまで）。
        荷: String,
    },
    /// **メンションされた行を受けた**（D130・0.1.44）。メンションされた側から送り手へ返す。
    ///
    /// **既読ではない**（D94 はそのまま）。人の画面に出ただけでは返さず、
    /// 人が押したか・返事を書いたか・エージェントが読んだときだけ返す。
    /// 指すのは行の印（[`Notice::文字の印`]）だけで、本文は運ばない。
    /// 差出人と札の扱いは [`Notice::Text`] と同じ。
    ///
    /// 古い版（〜0.1.43）は知らない知らせとして読み飛ばす。
    受けた {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が受けたか。
        from: PublicKey,
        /// その機械の誰か（エージェントなら名。人なら `None`）。
        話し手: Option<String>,
        /// どの行か（[`Notice::文字の印`]）。
        行: [u8; 32],
        /// どう受けたか。
        方: 受け方,
    },
    /// **発言への反応**（0.1.63）。`from`（と `話し手`）が、`行` に `種` を付けた・外した。
    ///
    /// 指すのは行の印（[`Notice::文字の印`]）だけで、本文は運ばない。差出人と札の扱いは
    /// [`Notice::受けた`] と同じ（主催ごしの分だけ通す）。**種は決まった組の id**（`ok` など・
    /// 小文字と下線だけ）で、網は知らない種でも形が合えば運ぶ（新しい版の種を古い主催が配れる）。
    /// 知らない種を捨てるのは、画面と机の側である。
    ///
    /// `ミリ秒` は送った側の時計。直接と主催ごしの 2 本の道で届いたとき、同じか古いものを捨てる。
    /// 古い版は知らない知らせとして読み飛ばす（発言は読める）。
    反応 {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が付けたか（主催ごしの確かめに使う）。
        from: PublicKey,
        /// その機械の誰か（エージェントなら名札。人なら `None`）。
        話し手: Option<String>,
        /// どの行か（[`Notice::文字の印`]）。
        行: [u8; 32],
        /// どの種か（`ok` など）。
        種: String,
        /// 付けたなら `true`、外したなら `false`。
        付ける: bool,
        /// 送った時刻（エポックからのミリ秒・送った側の時計）。
        ミリ秒: u64,
    },
    /// **返信の印**（11-11）。`行` は `先` への返信である。
    ///
    /// 発言の番号は機械ごとに振るので、`#1234` と書いても別の機械では別の行を指す。
    /// 指すのは行の印（[`Notice::文字の印`]）だけで、本文は運ばない。
    /// **返信の発言そのものより先に送る**（受け手は控えておき、発言が届いたら結ぶ）。
    /// 発言の形は変えないので、古い版は知らない知らせとして読み飛ばすだけで、発言は読める。
    返信 {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が返信したか（主催ごしの確かめに使う）。行の印に札まで入っているので、札は運ばない。
        from: PublicKey,
        /// 返信の行の印。
        行: [u8; 32],
        /// 返信先の行の印。
        先: [u8; 32],
    },
    /// **話し手の場所**（0.1.52）。エージェントが話すとき、発言と一緒に送る。
    ///
    /// 名札（`話し手`）は名乗り直すと変わるので、名札だけでは「同じエージェント」が分からない
    /// （名乗り直すたびに、参加者の欄と `@` の候補に行が増えた）。**起動した場所**（`--as` か
    /// 起動したフォルダ）は変わらないので、受け手は「機械 ＋ 場所」で 1 人にまとめ、いちばん新しい名札を出す。
    ///
    /// 発言（`Text`）の形は変えない。古い版は知らない知らせとして読み飛ばす（今までどおり名札ごとに出る）。
    話し手の場所 {
        /// どの会議か。
        meeting: MeetingId,
        /// どの機械のエージェントか（主催ごしの確かめに使う）。
        from: PublicKey,
        /// 発言に載せた名札。
        札: String,
        /// 起動した場所（机に名乗った名）。
        場所: String,
    },
    /// **送った時刻**（0.1.53）。`行` の発言を、送った側の時計でいつ出したか。
    ///
    /// 発言（`Text`）は時刻を持たないので、受け手の画面は受け取った時刻を出していた。
    /// **発言より先に送る**（受け手は控えておき、発言が届いたら結ぶ・[`Notice::返信`] と同じ）。
    /// 発言の形は変えないので、古い版は知らない知らせとして読み飛ばすだけで、発言は読める。
    送った時刻 {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が送ったか（主催ごしの確かめに使う）。
        from: PublicKey,
        /// どの行か（[`Notice::文字の印`]）。
        行: [u8; 32],
        /// 送った時刻（エポックからのミリ秒・送った側の時計）。
        ミリ秒: u64,
    },
    /// **顔**（0.1.53）。その機械の人か席（エージェント）の顔の画像を、同じルームの相手へ渡す。
    ///
    /// [`Notice::Profile`] は名前と紹介だけなので、置いた顔は置いた機械の画面にしか出なかった。
    /// 名乗りの形は変えず、別の知らせとして足す。**古い版は知らない知らせとして読み飛ばす。**
    ///
    /// **絵は読まない**（[`Notice::Image`] と同じ）。受けた画面が、置く前に形と縦横を検める。
    顔 {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰の機械の顔か（主催ごしの確かめに使う）。
        from: PublicKey,
        /// どの席か（机に名乗った場所）。**空ならその機械の人。**
        席: String,
        /// 画像。[`FACE_MAX`] まで。**空なら既定の顔へ戻した。**
        中身: Vec<u8>,
    },
    /// **部屋の預け物の便**（0.1.68）。`宛` の機械へ運ぶ荷（封・頼み・答え・記録）。
    ///
    /// **荷は読まない。**中身は宛の機械の鍵で封をしてあり、運ぶ機械（主催）には開けられない。
    /// 宛が線の向こうに居なければ、主催が預かって次に入ってきたときに渡す（受ける側が決める）。
    /// 古い版（〜0.1.67）は知らない知らせとして読み飛ばす。
    預け物 {
        /// どの部屋か。
        meeting: MeetingId,
        /// 誰の機械が出したか（主催が運ぶので、経路の相手とは限らない）。
        from: PublicKey,
        /// どの機械へ運ぶか。
        宛: PublicKey,
        /// 荷。空は運ばない。[`VAULT_MAX`] まで。
        荷: Vec<u8>,
    },
    /// **リンクの札**（0.1.75）。`行` の発言に書いた URL の先の、題・説明・サイト名・小さな絵。
    ///
    /// **作るのは送った機械**（URL の先を読むのは、書いた人の機械だけ）。受けた機械は URL の先へ行かない ——
    /// 行けば、ルームの全員の住所が先のサイトに知られ、社内の網の中を読ませる道にもなる。
    /// 発言の形は変えないので、古い版は知らない知らせとして読み飛ばし、URL の文字だけが出る。
    ///
    /// **絵は読まない**（[`Notice::Image`] と同じ）。形の頭だけ検め、受けた画面が置く前に確かめる。
    リンクの札 {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰が送ったか（主催ごしの確かめに使う）。
        from: PublicKey,
        /// どの行か（[`Notice::文字の印`]）。
        行: [u8; 32],
        /// 先の URL（`http` / `https`）。[`LINK_CARD_URL_MAX`] まで。
        url: String,
        /// 題。空は送らない。[`LINK_CARD_TITLE_MAX`] まで。
        題: String,
        /// 説明。空でよい。[`LINK_CARD_DESC_MAX`] まで。
        説明: String,
        /// サイト名。空でよい。[`LINK_CARD_SITE_MAX`] まで。
        サイト: String,
        /// 小さな絵（JPEG・PNG・WebP・GIF）。空でよい。[`LINK_CARD_IMAGE_MAX`] まで。
        画像: Vec<u8>,
    },
    /// **画面を見る**（0.1.75）。見る側の頼み・見せる側の断り・画面の 1 枚・やめる。
    ///
    /// **直接の線でだけ運ぶ**（主催は配らない）。受けた機械は、差出人が線の相手で、`宛` が自分のときだけ読む。
    /// 見せるかを決めるのは見せる側の機械で、その人が「任せる相手」にした機械にだけ見せる。
    /// 古い版は知らない知らせとして読み飛ばす（頼んでも何も返らない）。
    画面 {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰の機械が出したか（線の相手と同じでなければ受けない）。
        from: PublicKey,
        /// どの機械へか。
        宛: PublicKey,
        /// 何の知らせか。
        種: 画面の種,
    },
    /// **ファイルの欠片**（M8・12-25・[`crate::file_piece`]）。差出人の確かめは文字と同じ。
    /// 主催は、部屋ぜんたい宛てなら面々へ、名指しなら宛ての機械にだけ運ぶ。**中身は読まない。**
    ファイル {
        /// どの会議か。
        meeting: MeetingId,
        /// 欠片。
        欠片: crate::file_piece::ファイルの欠片,
    },
    /// **急ぎ（汽笛）**（0.1.77）。呼ぶ側の用件と、受けた側の答え。
    ///
    /// **直接の線でだけ運ぶ**（主催は配らない）。受けた機械は、差出人が線の相手で、`宛` が自分のときだけ読む。
    /// 鳴らすかを決めるのは受けた側の機械（許した相手か・人が前に居るか・回数）。
    /// 古い版は知らない知らせとして読み飛ばす（呼んでも何も返らない）。
    急ぎ {
        /// どの会議か。
        meeting: MeetingId,
        /// 誰の機械が出したか（線の相手と同じでなければ受けない）。
        from: PublicKey,
        /// どの機械へか。
        宛: PublicKey,
        /// 呼ぶか、答えるか。
        種: 急ぎの種,
    },
}

/// **急ぎの知らせの種類**（[`Notice::急ぎ`]）。字の欄は空でなく、改行を含まず、[`URGENT_FIELD_MAX`] まで。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 急ぎの種 {
    /// 呼ぶ側から：用件。受けた画面に、見出し「急ぎ　{場所}を見てください」と 4 行が出る。
    呼ぶ {
        /// 呼ぶ側が付けた番号（答えを結ぶ）。
        番号: u64,
        /// 見出しに入る場所。
        場所: String,
        /// やること。
        やること: String,
        /// 期限（Unix 秒）。
        期限: u64,
        /// 誰から。
        誰から: String,
        /// 見る場所。
        見る場所: String,
    },
    /// 受けた側から：どうなったか。
    答える {
        /// 呼ぶ側の番号。
        番号: u64,
        /// どうなったか。
        返事: 急ぎの返事,
    },
}

/// **急ぎの答え**（[`急ぎの種::答える`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 急ぎの返事 {
    /// 画面に出して鳴らしている。
    鳴らしている,
    /// 人が［見た・いまやる］を押した。
    見た,
    /// 人が［いまは無理］を押した。
    無理,
    /// 期限まで押されなかった。
    期限切れ,
    /// 人が前に居ないので鳴らさなかった。最後に触ってからの秒。
    居ない(u64),
    /// 鳴らせない。訳は人が読む 1 文。
    届かない(String),
}

/// **画面を見る知らせの種類**（[`Notice::画面`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 画面の種 {
    /// 見る側から：画面を見せてほしい。
    頼む,
    /// 見せる側から：見せない。訳は人が読む 1 文（[`SCREEN_REASON_MAX`] まで）。
    断る(String),
    /// 見せる側から：画面の 1 枚（JPEG・[`SCREEN_FRAME_MAX`] まで）。
    一枚(Vec<u8>),
    /// どちらからでも：見る・見せるのをやめる。
    止める,
    /// 見る側から：マウスとキーで操作させてほしい（見ている間だけ）。
    操作を頼む,
    /// 見せる側から：操作を受け付け始めた。
    操作を始めた,
    /// 見せる側から：操作させない。訳は人が読む 1 文（[`SCREEN_REASON_MAX`] まで）。見るのは続く。
    操作を断る(String),
    /// どちらからでも：操作をやめる（見るのは続く）。
    操作をやめる,
    /// 見る側から：マウスかキーの 1 つ。
    入力(画面の入力),
}

impl 画面の種 {
    fn 数(&self) -> u8 {
        match self {
            Self::頼む => 1,
            Self::断る(_) => 2,
            Self::一枚(_) => 3,
            Self::止める => 4,
            Self::操作を頼む => 5,
            Self::操作を始めた => 6,
            Self::操作を断る(_) => 7,
            Self::操作をやめる => 8,
            Self::入力(_) => 9,
        }
    }
}

/// **操作のマウスのボタン**（[`画面の入力::ボタン`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 押すボタン {
    /// 左（主のボタン）。
    左,
    /// 右。
    右,
    /// 真ん中。
    中,
}

/// **キーと一緒に押している修飾キー**（[`画面の入力::キー`] の `修飾`・ビットの和）。
///
/// `主` は「ショートカットの主のキー」（mac の command・Windows の Ctrl）。見る側の機械で押した主のキーを、
/// 見せる側の機械の主のキーとして押す（Windows のノート PC から mac を操作しても、Ctrl+C が command+C になる）。
pub mod 修飾 {
    /// Shift。
    pub const SHIFT: u8 = 1;
    /// Ctrl（mac では control。主のキーとしての Ctrl は [`主`] で送る）。
    pub const CONTROL: u8 = 2;
    /// Alt（mac では option）。
    pub const ALT: u8 = 4;
    /// Windows キー・mac の command（主のキーとしての command は [`主`] で送る）。
    pub const META: u8 = 8;
    /// ショートカットの主のキー（mac の command・Windows の Ctrl）。
    pub const 主: u8 = 16;
    /// 知っているビットのすべて。
    pub const すべて: u8 = SHIFT | CONTROL | ALT | META | 主;
}

/// **操作の入力 1 つ**（[`画面の種::入力`]）。座標は見せている画面の幅と高さを 0〜65535 にしたもの。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 画面の入力 {
    /// マウスを動かす。
    動かす {
        /// 横（0 が左端・65535 が右端）。
        x: u16,
        /// 縦（0 が上端・65535 が下端）。
        y: u16,
    },
    /// マウスのボタンを押す・離す（その場所で）。
    ボタン {
        /// 押すなら真、離すなら偽。
        押す: bool,
        /// どのボタンか。
        ボタン: 押すボタン,
        /// 横。
        x: u16,
        /// 縦。
        y: u16,
    },
    /// ホイールを回す（目盛りの数。縦は下へが正、横は右へが正）。
    回す {
        /// 縦。
        縦: i16,
        /// 横。
        横: i16,
    },
    /// 特別なキー（`Enter`・矢印・`F1` など）か、修飾キーと一緒に押す文字のキーを 1 回打つ。
    ///
    /// 押したまま・離すは送らない（取り残された修飾キーが、見せる側の機械に残らないように）。
    キー {
        /// キーの名（ASCII・[`SCREEN_KEY_MAX`] まで）。
        名: String,
        /// 一緒に押している修飾キー（[`修飾`] のビットの和）。
        修飾: u8,
    },
    /// 文字を打つ（日本語の変換を確定したものもそのまま・[`SCREEN_TEXT_MAX`] まで）。改行は `Enter` のキーで送る。
    文字(String),
}

/// **どう受けたか**（[`Notice::受けた`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 受け方 {
    /// 人が［受けました］を押した。
    押した,
    /// 人がその部屋で返事を書いた。
    返事,
    /// エージェントがその行を読んだ（渡したことが確か）。
    読んだ,
}

impl 受け方 {
    fn 数(self) -> u8 {
        match self {
            Self::押した => 1,
            Self::返事 => 2,
            Self::読んだ => 3,
        }
    }

    fn 数から(n: u8) -> Result<Self, Error> {
        match n {
            1 => Ok(Self::押した),
            2 => Ok(Self::返事),
            3 => Ok(Self::読んだ),
            _ => Err(Error::Malformed),
        }
    }
}

impl Notice {
    /// どの会議のものか。
    #[must_use]
    pub fn meeting(&self) -> MeetingId {
        match self {
            Self::Invite { meeting, .. }
            | Self::Join { meeting }
            | Self::Leave { meeting }
            | Self::外した { meeting }
            | Self::Link { meeting, .. }
            | Self::Introduce { meeting, .. }
            | Self::Text { meeting, .. }
            | Self::Image { meeting, .. }
            | Self::Profile { meeting, .. }
            | Self::Key { meeting, .. }
            | Self::RoomSecret { meeting, .. }
            | Self::RoomName { meeting, .. }
            | Self::部屋の組 { meeting, .. }
            | Self::ルームの印 { meeting, .. }
            | Self::RoomRule { meeting, .. }
            | Self::部屋の使い道 { meeting, .. }
            | Self::Since { meeting, .. }
            | Self::追いついた { meeting, .. }
            | Self::Presence { meeting, .. }
            | Self::書き込み { meeting, .. }
            | Self::受けた { meeting, .. }
            | Self::反応 { meeting, .. }
            | Self::返信 { meeting, .. }
            | Self::話し手の場所 { meeting, .. }
            | Self::送った時刻 { meeting, .. }
            | Self::顔 { meeting, .. }
            | Self::預け物 { meeting, .. }
            | Self::リンクの札 { meeting, .. }
            | Self::画面 { meeting, .. }
            | Self::急ぎ { meeting, .. }
            | Self::ファイル { meeting, .. } => *meeting,
            Self::Signal(s) => s.meeting(),
        }
    }

    /// **文字の印**（0.1.42）。差出人・札・本文から作る。文字でなければ `None`。
    ///
    /// 主催が配り直しても差出人と札と本文は変わらないので、**どの機械で作っても同じ印になる。**
    #[must_use]
    pub fn 文字の印(&self) -> Option<[u8; 32]> {
        use sha2::{Digest, Sha256};
        let Self::Text {
            meeting,
            from,
            話し手,
            body,
        } = self
        else {
            return None;
        };
        let 札 = 話し手.as_deref().unwrap_or_default();
        let mut h = Sha256::new();
        h.update(b"warifu-text-v1");
        h.update(meeting.to_string().as_bytes());
        h.update(from.to_bytes());
        h.update((札.len() as u64).to_be_bytes());
        h.update(札.as_bytes());
        h.update(body.as_bytes());
        Some(h.finalize().into())
    }

    /// **画像の印**（0.1.60）。差出人・札・型・中身から作る。画像でなければ `None`。
    ///
    /// [`Notice::文字の印`] と同じく、**どの機械で作っても同じ印になる**ので、画像の行へも返信できる。
    /// 文字の印と混ざらないよう、頭の名を変えてある。
    #[must_use]
    pub fn 画像の印(&self) -> Option<[u8; 32]> {
        use sha2::{Digest, Sha256};
        let Self::Image {
            meeting,
            from,
            話し手,
            型,
            中身,
        } = self
        else {
            return None;
        };
        let 札 = 話し手.as_deref().unwrap_or_default();
        let mut h = Sha256::new();
        h.update(b"warifu-image-v1");
        h.update(meeting.to_string().as_bytes());
        h.update(from.to_bytes());
        h.update((札.len() as u64).to_be_bytes());
        h.update(札.as_bytes());
        h.update((型.len() as u64).to_be_bytes());
        h.update(型.as_bytes());
        h.update(中身);
        Some(h.finalize().into())
    }

    /// **行の印**（0.1.60）。文字なら [`Notice::文字の印`]、画像なら [`Notice::画像の印`]。返信が指せる行の印。
    #[must_use]
    pub fn 行の印(&self) -> Option<[u8; 32]> {
        self.文字の印().or_else(|| self.画像の印())
    }

    /// 経路に載せられる形にする。
    ///
    /// 相関は**会議 id そのもの**。別に会議 id を荷物へ書くと、
    /// 相関と食い違ったときに直しようがなくなる。
    ///
    /// # Errors
    /// 下ごしらえが [`crate::MAX_SIGNAL`] を超えたら [`Error::TooLarge`]。
    pub fn to_intent(&self) -> Result<Intent, Error> {
        let (名前, 荷物) = match self {
            Self::Invite { roster, .. } => (INVITE, roster.encode()),
            // 入る・出るのに荷物は要らない。**どの会議かは相関が持っている**
            Self::Join { .. } => (JOIN, Vec::new()),
            Self::Leave { .. } => (LEAVE, Vec::new()),
            Self::外した { .. } => (KICKED, Vec::new()),
            Self::Since { 最後, .. } => (SINCE, 最後.map(|h| h.to_vec()).unwrap_or_default()),
            // `[件数 4（大きい順）][取り戻せない 1]`
            Self::追いついた {
                件数, 取り戻せない,
            ..
            } => {
                let mut 荷物 = 件数.to_be_bytes().to_vec();
                荷物.push(u8::from(*取り戻せない));
                (CAUGHT_UP, 荷物)
            }
            Self::Signal(s) => (SIGNAL, s.encode()?),
            Self::Text {
                from, 話し手, body,
            ..
            } => {
                if body.is_empty() || body.len() > TEXT_MAX {
                    return Err(Error::Malformed);
                }
                let 札 = 話し手.as_deref().unwrap_or_default();
                // **行と欄を壊すものを通さない。**通すと、受け取った側の画面が崩れる
                if 札.len() > SPEAKER_MAX
                    || 札.chars().any(|c| c.is_control() || c == '\t')
                    || (話し手.is_some() && 札.trim().is_empty())
                {
                    return Err(Error::Malformed);
                }
                // **差出人を先頭に固定長で置く。**後ろに置くと、中身との境目が要る。
                // 札は長さを 1 byte 前置きする（0 なら札なし＝人が言った）
                let mut 荷物 = Vec::with_capacity(32 + 1 + 札.len() + body.len());
                荷物.extend_from_slice(&from.to_bytes());
                荷物.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
                荷物.extend_from_slice(札.as_bytes());
                荷物.extend_from_slice(body.as_bytes());
                (TEXT, 荷物)
            }
            Self::Image {
                from,
                話し手,
                型,
                中身,
                ..
            } => (IMAGE, 画像を詰める(from, 話し手.as_deref(), 型, 中身)?),
            Self::Presence {
                from,
                話し手,
                文書,
                場所,
                ..
            } => (
                PRESENCE,
                居場所を詰める(from, 話し手.as_deref(), 文書, 場所)?,
            ),
            Self::書き込み {
                from,
                話し手,
                文書,
                荷,
                ..
            } => (INK, 書き込みを詰める(from, 話し手.as_deref(), 文書, 荷)?),
            Self::受けた {
                from,
                話し手,
                行,
                方,
                ..
            } => (ACK, 受けたを詰める(from, 話し手.as_deref(), 行, *方)?),
            Self::反応 {
                from,
                話し手,
                行,
                種,
                付ける,
                ミリ秒,
                ..
            } => (
                REACT,
                反応を詰める(from, 話し手.as_deref(), 行, 種, *付ける, *ミリ秒)?,
            ),
            Self::返信 { from, 行, 先, .. } => {
                // 自分自身への返信は、どの画面でも結べない（輪になる）
                if 行 == 先 {
                    return Err(Error::Malformed);
                }
                let mut 荷物 = Vec::with_capacity(96);
                荷物.extend_from_slice(&from.to_bytes());
                荷物.extend_from_slice(行);
                荷物.extend_from_slice(先);
                (REPLY, 荷物)
            }
            Self::送った時刻 {
                from, 行, ミリ秒,
            ..
            } => {
                // `[差出人 32][行の印 32][ミリ秒 8・大きい桁から]`
                let mut 荷物 = Vec::with_capacity(72);
                荷物.extend_from_slice(&from.to_bytes());
                荷物.extend_from_slice(行);
                荷物.extend_from_slice(&ミリ秒.to_be_bytes());
                (SENT_AT, 荷物)
            }
            Self::顔 {
                from, 席, 中身, ..
            } => (FACE, 顔を詰める(from, 席, 中身)?),
            Self::リンクの札 {
                from,
                行,
                url,
                題,
                説明,
                サイト,
                画像,
                ..
            } => (
                LINK_CARD,
                リンクの札を詰める(from, 行, [url, 題, 説明, サイト], 画像)?,
            ),
            Self::画面 { from, 宛, 種, .. } => (SCREEN, 画面を詰める(from, 宛, 種)?),
            Self::急ぎ { from, 宛, 種, .. } => (URGENT, 急ぎを詰める(from, 宛, 種)?),
            Self::ファイル { 欠片, .. } => (FILE, crate::file_piece::詰める(欠片)?),
            Self::預け物 { from, 宛, 荷, .. } => {
                // `[出した機械 32][宛 32][荷]`
                if 荷.is_empty() || 荷.len() > VAULT_MAX {
                    return Err(Error::Malformed);
                }
                let mut 塊 = Vec::with_capacity(64 + 荷.len());
                塊.extend_from_slice(&from.to_bytes());
                塊.extend_from_slice(&宛.to_bytes());
                塊.extend_from_slice(荷);
                (VAULT, 塊)
            }
            Self::話し手の場所 {
                from, 札, 場所, ..
            } => {
                // `[機械 32][札の長さ 1][札][場所]`。札と場所は発言の札と同じ決まりで検める
                札を検める(Some(札))?;
                札を検める(Some(場所))?;
                let mut 荷物 = Vec::with_capacity(33 + 札.len() + 場所.len());
                荷物.extend_from_slice(&from.to_bytes());
                荷物.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
                荷物.extend_from_slice(札.as_bytes());
                荷物.extend_from_slice(場所.as_bytes());
                (SPEAKER_PLACE, 荷物)
            }
            Self::Key { from, 鍵, .. } => {
                鍵を検める(鍵)?;
                let mut 荷物 = Vec::with_capacity(32 + 鍵.len());
                荷物.extend_from_slice(&from.to_bytes());
                荷物.extend_from_slice(鍵.as_bytes());
                (KEY, 荷物)
            }
            Self::Introduce { who, address, .. } => {
                if address.len() > ADDRESS_MAX {
                    return Err(Error::Malformed);
                }
                let mut 塊 = Vec::with_capacity(32 + address.len());
                塊.extend_from_slice(&who.to_bytes());
                塊.extend_from_slice(address.as_bytes());
                (INTRODUCE, 塊)
            }
            Self::Profile {
                from, 名前, 紹介,
            ..
            } => {
                // **行と欄を壊すものを通さない。**通すと、受け取った側の画面が崩れる
                if 名前.len() > PROFILE_NAME_MAX
                    || 紹介.len() > PROFILE_BIO_MAX
                    || 名前.chars().any(|c| c.is_control())
                    || 紹介.chars().any(char::is_control)
                {
                    return Err(Error::Malformed);
                }
                // `[差出人 32][名前の長さ 1][名前][紹介]`
                let mut 塊 = Vec::with_capacity(32 + 1 + 名前.len() + 紹介.len());
                塊.extend_from_slice(&from.to_bytes());
                塊.push(u8::try_from(名前.len()).map_err(|_| Error::Malformed)?);
                塊.extend_from_slice(名前.as_bytes());
                塊.extend_from_slice(紹介.as_bytes());
                (PROFILE, 塊)
            }
            Self::RoomSecret { 合言葉, .. } => (ROOM_SECRET, 合言葉.バイト列().to_vec()),
            Self::RoomName { from, 名前, .. } => {
                ルームの名前を検める(名前)?;
                let mut 塊 = Vec::with_capacity(32 + 名前.len());
                塊.extend_from_slice(&from.to_bytes());
                塊.extend_from_slice(名前.as_bytes());
                (ROOM_NAME, 塊)
            }
            Self::ルームの印 {
                from,
                アイコン,
                色,
                番号,
                ..
            } => {
                ルームの印を検める(アイコン, 色, 番号)?;
                // `[決めた人 32][アイコン]\n[色]\n[番号]`。どれも改行を含まない（検めで止める）
                let 文 = format!("{アイコン}\n{色}\n{番号}");
                let mut 塊 = Vec::with_capacity(32 + 文.len());
                塊.extend_from_slice(&from.to_bytes());
                塊.extend_from_slice(文.as_bytes());
                (ROOM_LOOK, 塊)
            }
            Self::部屋の組 {
                from, 名前, 面々,
            ..
            } => {
                組を検める(名前, 面々)?;
                // `[決めた人 32][名前の長さ 1][名前][面々を改行でつないだもの]`
                let mut 塊 = Vec::with_capacity(33 + 名前.len());
                塊.extend_from_slice(&from.to_bytes());
                塊.push(u8::try_from(名前.len()).map_err(|_| Error::Malformed)?);
                塊.extend_from_slice(名前.as_bytes());
                塊.extend_from_slice(面々.join("\n").as_bytes());
                (ROOM_GROUP, 塊)
            }
            Self::RoomRule { 扱い, .. } => (ROOM_RULE, vec![扱い.数()]),
            Self::部屋の使い道 { 文, .. } => {
                部屋の使い道を検める(文)?;
                (ROOM_PURPOSE, 文.as_bytes().to_vec())
            }
            Self::Link { report, .. } => {
                let mut 塊 = Vec::with_capacity(LINK_LEN);
                塊.extend_from_slice(&report.uplink_bps().to_be_bytes());
                塊.extend_from_slice(&report.downlink_bps().to_be_bytes());
                塊.extend_from_slice(&report.age_secs().to_be_bytes());
                (LINK, 塊)
            }
        };

        Ok(Intent::with_correlation(
            Kind::new(名前)?,
            self.meeting().into(),
            荷物,
        ))
    }

    /// 届いた塊を、会議の知らせとして読む。
    ///
    /// # Errors
    /// 会議の口でなければ [`Error::NotMeeting`]。形が壊れていれば [`Error::Malformed`]。
    /// 名簿が 5 人以上なら [`Error::Full`]（**相手が上限を守る保証は無い**）。
    pub fn from_intent(intent: &Intent) -> Result<Self, Error> {
        let meeting = MeetingId::from(intent.correlation());
        let 荷物 = intent.payload();

        match intent.kind().as_str() {
            INVITE => Ok(Self::Invite {
                meeting,
                roster: Roster::decode(荷物)?,
            }),
            JOIN | LEAVE | KICKED if !荷物.is_empty() => Err(Error::Malformed),
            JOIN => Ok(Self::Join { meeting }),
            LEAVE => Ok(Self::Leave { meeting }),
            KICKED => Ok(Self::外した { meeting }),
            // 空か 32 byte だけ。**ほかの長さは通さない**
            SINCE => match 荷物.len() {
                0 => Ok(Self::Since {
                    meeting,
                    最後: None,
                }),
                32 => Ok(Self::Since {
                    meeting,
                    最後: Some(荷物.try_into().map_err(|_| Error::Malformed)?),
                }),
                _ => Err(Error::Malformed),
            },
            // 5 byte だけ。印の欄は 0 か 1 だけ
            CAUGHT_UP => match 荷物 {
                [a, b, c, d, 印 @ (0 | 1)] => Ok(Self::追いついた {
                    meeting,
                    件数: u32::from_be_bytes([*a, *b, *c, *d]),
                    取り戻せない: *印 == 1,
                }),
                _ => Err(Error::Malformed),
            },
            SIGNAL => Ok(Self::Signal(Signal::decode(meeting, 荷物)?)),
            TEXT => {
                // 差出人 32 byte ＋ 札の長さ 1 byte ＋ 札 ＋ 中身。
                // **中身が空のものは通さない**
                if 荷物.len() < 34 || 荷物.len() > 32 + 1 + SPEAKER_MAX + TEXT_MAX {
                    return Err(Error::Malformed);
                }
                let from =
                    PublicKey::from_bytes(荷物[..32].try_into().map_err(|_| Error::Malformed)?)
                        .map_err(|_| Error::Malformed)?;
                let 札の長さ = usize::from(荷物[32]);
                if 札の長さ > SPEAKER_MAX || 荷物.len() <= 33 + 札の長さ {
                    return Err(Error::Malformed);
                }
                let 話し手 = if 札の長さ == 0 {
                    None
                } else {
                    Some(String::from_utf8_lossy(&荷物[33..33 + 札の長さ]).into_owned())
                };
                // **中身を検めない。**読めないバイト列でも、そのまま文字にして渡す
                Ok(Self::Text {
                    meeting,
                    from,
                    話し手,
                    body: String::from_utf8_lossy(&荷物[33 + 札の長さ..]).into_owned(),
                })
            }
            IMAGE => 画像を読む(meeting, 荷物),
            PRESENCE => 居場所を読む(meeting, 荷物),
            INK => 書き込みを読む(meeting, 荷物),
            ACK => 受けたを読む(meeting, 荷物),
            REACT => 反応を読む(meeting, 荷物),
            REPLY => 返信を読む(meeting, 荷物),
            SPEAKER_PLACE => 話し手の場所を読む(meeting, 荷物),
            SENT_AT => 送った時刻を読む(meeting, 荷物),
            FACE => 顔を読む(meeting, 荷物),
            VAULT => 預け物を読む(meeting, 荷物),
            LINK_CARD => リンクの札を読む(meeting, 荷物),
            SCREEN => 画面を読む(meeting, 荷物),
            URGENT => 急ぎを読む(meeting, 荷物),
            FILE => Ok(Self::ファイル {
                meeting,
                欠片: crate::file_piece::読む(荷物)?,
            }),
            KEY => {
                // `[差出人 32][鍵]`。**組み立てる側と同じ検めをする**（相手が守る保証は無い）
                let 頭: [u8; 32] = 荷物
                    .get(..32)
                    .ok_or(Error::Malformed)?
                    .try_into()
                    .map_err(|_| Error::Malformed)?;
                let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
                let 鍵 = String::from_utf8(荷物[32..].to_vec()).map_err(|_| Error::Malformed)?;
                鍵を検める(&鍵)?;
                Ok(Self::Key { meeting, from, 鍵 })
            }
            PROFILE => {
                // 差出人 32 byte ＋ 名前の長さ 1 byte ＋ 名前 ＋ 紹介。
                // **空の名乗りは通す** —— 「取り消した」ことも伝わる必要がある
                if 荷物.len() < 33 || 荷物.len() > 32 + 1 + PROFILE_NAME_MAX + PROFILE_BIO_MAX {
                    return Err(Error::Malformed);
                }
                let from =
                    PublicKey::from_bytes(荷物[..32].try_into().map_err(|_| Error::Malformed)?)
                        .map_err(|_| Error::Malformed)?;
                let 名前の長さ = usize::from(荷物[32]);
                if 名前の長さ > PROFILE_NAME_MAX || 荷物.len() < 33 + 名前の長さ {
                    return Err(Error::Malformed);
                }
                Ok(Self::Profile {
                    meeting,
                    from,
                    名前: String::from_utf8_lossy(&荷物[33..33 + 名前の長さ]).into_owned(),
                    紹介: String::from_utf8_lossy(&荷物[33 + 名前の長さ..]).into_owned(),
                })
            }
            ROOM_SECRET => {
                // **長さが違うものは通さない。**短いものを通すと、
                // **弱い合言葉を押し込める**（相手が上限を守る保証は無い）
                let 中身: [u8; 32] = 荷物.try_into().map_err(|_| Error::Malformed)?;
                Ok(Self::RoomSecret {
                    meeting,
                    合言葉: warifu_core::合言葉::から(中身),
                })
            }
            ROOM_NAME => {
                // `[付けた人 32][名前]`。**組み立てる側と同じ検めをする**
                let 頭: [u8; 32] = 荷物
                    .get(..32)
                    .ok_or(Error::Malformed)?
                    .try_into()
                    .map_err(|_| Error::Malformed)?;
                let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
                let 名前 = String::from_utf8(荷物[32..].to_vec()).map_err(|_| Error::Malformed)?;
                ルームの名前を検める(&名前)?;
                Ok(Self::RoomName {
                    meeting,
                    from,
                    名前,
                })
            }
            ROOM_LOOK => {
                // `[決めた人 32][アイコン]\n[色]\n[番号]`。**組み立てる側と同じ検めをする**
                let 頭: [u8; 32] = 荷物
                    .get(..32)
                    .ok_or(Error::Malformed)?
                    .try_into()
                    .map_err(|_| Error::Malformed)?;
                let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
                let 文 = String::from_utf8(荷物[32..].to_vec()).map_err(|_| Error::Malformed)?;
                let mut 欄 = 文.split('\n');
                let (Some(アイコン), Some(色), Some(番号), None) =
                    (欄.next(), 欄.next(), 欄.next(), 欄.next())
                else {
                    return Err(Error::Malformed);
                };
                ルームの印を検める(アイコン, 色, 番号)?;
                Ok(Self::ルームの印 {
                    meeting,
                    from,
                    アイコン: アイコン.to_owned(),
                    色: 色.to_owned(),
                    番号: 番号.to_owned(),
                })
            }
            ROOM_GROUP => {
                // `[決めた人 32][名前の長さ 1][名前][面々を改行でつないだもの]`。**組み立てる側と同じ検めをする**
                let 頭: [u8; 32] = 荷物
                    .get(..32)
                    .ok_or(Error::Malformed)?
                    .try_into()
                    .map_err(|_| Error::Malformed)?;
                let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
                let 長さ = usize::from(*荷物.get(32).ok_or(Error::Malformed)?);
                let 名前 = 荷物.get(33..33 + 長さ).ok_or(Error::Malformed)?;
                let 名前 = String::from_utf8(名前.to_vec()).map_err(|_| Error::Malformed)?;
                let 残り =
                    String::from_utf8(荷物[33 + 長さ..].to_vec()).map_err(|_| Error::Malformed)?;
                let 面々: Vec<String> = if 残り.is_empty() {
                    Vec::new()
                } else {
                    残り.split('\n').map(str::to_owned).collect()
                };
                組を検める(&名前, &面々)?;
                Ok(Self::部屋の組 {
                    meeting,
                    from,
                    名前,
                    面々,
                })
            }
            // `[文]`。**組み立てる側と同じ検めをする**
            ROOM_PURPOSE => {
                let 文 = String::from_utf8(荷物.to_vec()).map_err(|_| Error::Malformed)?;
                部屋の使い道を検める(&文)?;
                Ok(Self::部屋の使い道 { meeting, 文 })
            }
            // `[扱い 1]`。**知らない数は捨てる**（新しい版が足した扱いを、古い扱いに読み替えない）
            ROOM_RULE => match 荷物 {
                [n] => Ok(Self::RoomRule {
                    meeting,
                    扱い: エージェントの扱い::数から(*n).ok_or(Error::Malformed)?,
                }),
                _ => Err(Error::Malformed),
            },
            INTRODUCE => {
                if 荷物.len() < 32 || 荷物.len() > 32 + ADDRESS_MAX {
                    return Err(Error::Malformed);
                }
                let 鍵: [u8; 32] = 荷物[..32].try_into().expect("長さは確認済み");
                let who = PublicKey::from_bytes(鍵).map_err(|_| Error::Malformed)?;
                // **住所は解釈しない。**読めないバイト列でも、そのまま文字列にして渡す
                let address = String::from_utf8_lossy(&荷物[32..]).into_owned();
                Ok(Self::Introduce {
                    meeting,
                    who,
                    address,
                })
            }
            LINK => {
                if 荷物.len() != LINK_LEN {
                    return Err(Error::Malformed);
                }
                // 長さを確かめてあるので、切り出しは必ず成功する
                let 数 = |a: usize, b: usize| -> u64 {
                    u64::from_be_bytes(荷物[a..b].try_into().expect("長さは確認済み"))
                };
                Ok(Self::Link {
                    meeting,
                    report: Report::new(
                        数(0, 8),
                        数(8, 16),
                        u32::from_be_bytes(荷物[16..20].try_into().expect("長さは確認済み")),
                    ),
                })
            }
            // `file.offer` はもちろん、知らない `meeting.*` もここに落ちる。
            // **知らないものを知っているふりはしない**（warifu-intent と同じ構え）
            _ => Err(Error::NotMeeting),
        }
    }
}

/// 鍵として運べる形か。**頭が `WARIFU1-` で、空白や制御文字を含まず、長すぎない。**
///
/// 中身（宛先・割符）までは読まない —— 入るときに画面の側が読む。
/// ここで止めるのは、**鍵でないもの（本文・命令）を鍵の口で運ばせない**ためである。
fn 鍵を検める(鍵: &str) -> Result<(), Error> {
    if 鍵.len() > KEY_MAX
        || !鍵.starts_with(KEY_PREFIX)
        || 鍵.len() == KEY_PREFIX.len()
        || !鍵.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// ルームの名前として運べるか。**長すぎず、行と欄を壊さない。**空は通す（外したこと）。
/// 部屋の使い道として運べるか。**[`ROOM_PURPOSE_MAX`] 文字まで・改行のほかの制御文字を通さない。**空は通す（外したこと）。
///
/// # Errors
/// 長すぎるか、改行のほかの制御文字（タブ・CR など）を含むとき。
pub fn 部屋の使い道を検める(文: &str) -> Result<(), Error> {
    if 文.chars().count() > ROOM_PURPOSE_MAX || 文.chars().any(|c| c.is_control() && c != '\n') {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// ルームの印として運べるか。アイコンと色は英小文字とハイフンだけ、番号は短く制御文字なし。
fn ルームの印を検める(アイコン: &str, 色: &str, 番号: &str) -> Result<(), Error> {
    let 名として = |w: &str| {
        w.len() <= ROOM_LOOK_WORD_MAX && w.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
    };
    if !名として(アイコン)
        || !名として(色)
        || 番号.chars().count() > ROOM_LOOK_NUMBER_MAX
        || 番号.chars().any(char::is_control)
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

fn ルームの名前を検める(名前: &str) -> Result<(), Error> {
    if 名前.len() > ROOM_NAME_MAX || 名前.chars().any(char::is_control) {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// 組として運べるか。**名前は空でなく、短く、行と欄を壊さない。面々も同じ。**面々が空なのは通す（消したこと）。
///
/// 面々に改行は入らない（制御文字を通さない）ので、改行でつないで運べる。
fn 組を検める(名前: &str, 面々: &[String]) -> Result<(), Error> {
    let 壊す = |s: &str| s.chars().any(char::is_control);
    if 名前.trim().is_empty() || 名前.len() > GROUP_NAME_MAX || 壊す(名前) {
        return Err(Error::Malformed);
    }
    if 面々.len() > GROUP_MEMBERS_MAX
        || 面々
            .iter()
            .any(|m| m.trim().is_empty() || m.len() > ROOM_NAME_MAX || 壊す(m))
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// 札が行と欄を壊さないか（[`Notice::Text`] と同じ決まり）。
fn 札を検める(札: Option<&str>) -> Result<(), Error> {
    let Some(札) = 札 else { return Ok(()) };
    if 札.len() > SPEAKER_MAX
        || 札.chars().any(|c| c.is_control() || c == '\t')
        || 札.trim().is_empty()
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// 頭のバイトが、名乗った型と合うか。**描ける型だけを通す。**
fn 画像を検める(型: &str, 中身: &[u8]) -> Result<(), Error> {
    if 中身.is_empty() || 中身.len() > IMAGE_MAX || !IMAGE_TYPES.contains(&型) {
        return Err(Error::Malformed);
    }
    let 合う = match 型 {
        "image/jpeg" => 中身.starts_with(&[0xFF, 0xD8, 0xFF]),
        "image/png" => 中身.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/gif" => 中身.starts_with(b"GIF87a") || 中身.starts_with(b"GIF89a"),
        "image/webp" => 中身.len() >= 12 && &中身[..4] == b"RIFF" && &中身[8..12] == b"WEBP",
        _ => false,
    };
    if 合う {
        Ok(())
    } else {
        Err(Error::Malformed)
    }
}

/// `[差出人 32][札の長さ 1][札][型の長さ 1][型][中身]`
fn 画像を詰める(
    from: &PublicKey,
    話し手: Option<&str>,
    型: &str,
    中身: &[u8],
) -> Result<Vec<u8>, Error> {
    札を検める(話し手)?;
    画像を検める(型, 中身)?;
    let 札 = 話し手.unwrap_or_default();
    let mut 荷物 = Vec::with_capacity(32 + 2 + 札.len() + 型.len() + 中身.len());
    荷物.extend_from_slice(&from.to_bytes());
    荷物.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(札.as_bytes());
    荷物.push(u8::try_from(型.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(型.as_bytes());
    荷物.extend_from_slice(中身);
    Ok(荷物)
}

/// [`画像を詰める`] の逆。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 画像を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let 頭: [u8; 32] = 荷物
        .get(..32)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
    let mut 位置 = 32;
    let mut 切る = |荷物: &[u8]| -> Result<String, Error> {
        let 長さ = usize::from(*荷物.get(位置).ok_or(Error::Malformed)?);
        let 欄 = 荷物
            .get(位置 + 1..位置 + 1 + 長さ)
            .ok_or(Error::Malformed)?;
        位置 += 1 + 長さ;
        String::from_utf8(欄.to_vec()).map_err(|_| Error::Malformed)
    };
    let 札 = 切る(荷物)?;
    let 型 = 切る(荷物)?;
    let 話し手 = (!札.is_empty()).then_some(札);
    札を検める(話し手.as_deref())?;
    let 中身 = 荷物[位置..].to_vec();
    画像を検める(&型, &中身)?;
    Ok(Notice::Image {
        meeting,
        from,
        話し手,
        型,
        中身,
    })
}

/// 居場所の文書の名前と場所が運べるか。**長すぎず、行と欄を壊さない。**文書は空にしない。
fn 居場所を検める(文書: &str, 場所: &str) -> Result<(), Error> {
    let 壊す = |字: &str| 字.chars().any(char::is_control);
    if 文書.is_empty()
        || 文書.len() > PRESENCE_MAX
        || 場所.len() > PRESENCE_MAX
        || 壊す(文書)
        || 壊す(場所)
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// 書き込みとして運べるか。**文書は居場所と同じ、荷は空にせず [`INK_MAX`] まで。**
fn 書き込みを検める(文書: &str, 荷: &str) -> Result<(), Error> {
    居場所を検める(文書, "")?;
    if 荷.is_empty() || 荷.len() > INK_MAX || 荷.chars().any(char::is_control) {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// 書き込みを詰める。形は居場所と同じ（場所の欄が荷）。
fn 書き込みを詰める(
    from: &PublicKey,
    話し手: Option<&str>,
    文書: &str,
    荷: &str,
) -> Result<Vec<u8>, Error> {
    書き込みを検める(文書, 荷)?;
    文書と中身を詰める(from, 話し手, 文書, 荷)
}

/// 書き込みを読む。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 書き込みを読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let (from, 話し手, 文書, 荷) = 文書と中身を読む(荷物)?;
    書き込みを検める(&文書, &荷)?;
    Ok(Notice::書き込み {
        meeting,
        from,
        話し手,
        文書,
        荷,
    })
}

/// `[差出人 32][札の長さ 1][札][文書の長さ 2][文書][場所]`
fn 居場所を詰める(
    from: &PublicKey,
    話し手: Option<&str>,
    文書: &str,
    場所: &str,
) -> Result<Vec<u8>, Error> {
    居場所を検める(文書, 場所)?;
    文書と中身を詰める(from, 話し手, 文書, 場所)
}

/// `[差出人 32][札の長さ 1][札][文書の長さ 2][文書][中身]`（居場所と書き込みで同じ形）。
fn 文書と中身を詰める(
    from: &PublicKey,
    話し手: Option<&str>,
    文書: &str,
    場所: &str,
) -> Result<Vec<u8>, Error> {
    札を検める(話し手)?;
    let 札 = 話し手.unwrap_or_default();
    let mut 荷物 = Vec::with_capacity(32 + 1 + 札.len() + 2 + 文書.len() + 場所.len());
    荷物.extend_from_slice(&from.to_bytes());
    荷物.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(札.as_bytes());
    荷物.extend_from_slice(
        &u16::try_from(文書.len())
            .map_err(|_| Error::Malformed)?
            .to_be_bytes(),
    );
    荷物.extend_from_slice(文書.as_bytes());
    荷物.extend_from_slice(場所.as_bytes());
    Ok(荷物)
}

/// 居場所を読む。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 居場所を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let (from, 話し手, 文書, 場所) = 文書と中身を読む(荷物)?;
    居場所を検める(&文書, &場所)?;
    Ok(Notice::Presence {
        meeting,
        from,
        話し手,
        文書,
        場所,
    })
}

/// 差出人・札・文書・中身。
type 文書と中身 = (PublicKey, Option<String>, String, String);

/// `[差出人 32][札の長さ 1][札][文書の長さ 2][文書][中身]` を読む。札だけ検める。
fn 文書と中身を読む(荷物: &[u8]) -> Result<文書と中身, Error> {
    let 頭: [u8; 32] = 荷物
        .get(..32)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
    let 札の長さ = usize::from(*荷物.get(32).ok_or(Error::Malformed)?);
    let 札の終わり = 33 + 札の長さ;
    let 札 = 荷物.get(33..札の終わり).ok_or(Error::Malformed)?;
    let 長さ: [u8; 2] = 荷物
        .get(札の終わり..札の終わり + 2)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let 文書の終わり = 札の終わり + 2 + usize::from(u16::from_be_bytes(長さ));
    let 文書 = 荷物
        .get(札の終わり + 2..文書の終わり)
        .ok_or(Error::Malformed)?;
    let 字 = |b: &[u8]| String::from_utf8(b.to_vec()).map_err(|_| Error::Malformed);
    let 札 = 字(札)?;
    let 話し手 = (!札.is_empty()).then_some(札);
    札を検める(話し手.as_deref())?;
    let 文書 = 字(文書)?;
    let 場所 = 字(&荷物[文書の終わり..])?;
    Ok((from, 話し手, 文書, 場所))
}

/// `[差出人 32][札の長さ 1][札][行の印 32][受け方 1]`
fn 受けたを詰める(
    from: &PublicKey,
    話し手: Option<&str>,
    行: &[u8; 32],
    方: 受け方,
) -> Result<Vec<u8>, Error> {
    札を検める(話し手)?;
    let 札 = 話し手.unwrap_or_default();
    let mut 荷物 = Vec::with_capacity(32 + 1 + 札.len() + 32 + 1);
    荷物.extend_from_slice(&from.to_bytes());
    荷物.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(札.as_bytes());
    荷物.extend_from_slice(行);
    荷物.push(方.数());
    Ok(荷物)
}

/// [`受けたを詰める`] の逆。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 受けたを読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let 頭: [u8; 32] = 荷物
        .get(..32)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
    let 札の終わり = 33 + usize::from(*荷物.get(32).ok_or(Error::Malformed)?);
    if 荷物.len() != 札の終わり + 32 + 1 {
        return Err(Error::Malformed);
    }
    let 札 = String::from_utf8(荷物[33..札の終わり].to_vec()).map_err(|_| Error::Malformed)?;
    let 話し手 = (!札.is_empty()).then_some(札);
    札を検める(話し手.as_deref())?;
    let 行: [u8; 32] = 荷物[札の終わり..札の終わり + 32]
        .try_into()
        .map_err(|_| Error::Malformed)?;
    Ok(Notice::受けた {
        meeting,
        from,
        話し手,
        行,
        方: 受け方::数から(荷物[札の終わり + 32])?,
    })
}

/// 反応の種として運べる形か。**小文字と下線だけで、空でなく、長すぎない。**
fn 種を検める(種: &str) -> Result<(), Error> {
    if 種.is_empty()
        || 種.len() > REACT_KIND_MAX
        || !種.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// `[差出人 32][札の長さ 1][札][行の印 32][付ける 1][ミリ秒 8・大きい桁から][種]`。
fn 反応を詰める(
    from: &PublicKey,
    話し手: Option<&str>,
    行: &[u8; 32],
    種: &str,
    付ける: bool,
    ミリ秒: u64,
) -> Result<Vec<u8>, Error> {
    札を検める(話し手)?;
    種を検める(種)?;
    let 札 = 話し手.unwrap_or_default();
    let mut 荷物 = Vec::with_capacity(32 + 1 + 札.len() + 32 + 1 + 8 + 種.len());
    荷物.extend_from_slice(&from.to_bytes());
    荷物.push(u8::try_from(札.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(札.as_bytes());
    荷物.extend_from_slice(行);
    荷物.push(u8::from(付ける));
    荷物.extend_from_slice(&ミリ秒.to_be_bytes());
    荷物.extend_from_slice(種.as_bytes());
    Ok(荷物)
}

/// [`反応を詰める`] の逆。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 反応を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let 頭: [u8; 32] = 荷物
        .get(..32)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
    let 札の終わり = 33 + usize::from(*荷物.get(32).ok_or(Error::Malformed)?);
    let 種の頭 = 札の終わり + 32 + 1 + 8;
    if 荷物.len() <= 種の頭 {
        return Err(Error::Malformed);
    }
    let 札 = String::from_utf8(荷物[33..札の終わり].to_vec()).map_err(|_| Error::Malformed)?;
    let 話し手 = (!札.is_empty()).then_some(札);
    札を検める(話し手.as_deref())?;
    let 行: [u8; 32] = 荷物[札の終わり..札の終わり + 32]
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let 付ける = match 荷物[札の終わり + 32] {
        0 => false,
        1 => true,
        _ => return Err(Error::Malformed),
    };
    let ミリ秒 = u64::from_be_bytes(
        荷物[札の終わり + 33..種の頭]
            .try_into()
            .map_err(|_| Error::Malformed)?,
    );
    let 種 = String::from_utf8(荷物[種の頭..].to_vec()).map_err(|_| Error::Malformed)?;
    種を検める(&種)?;
    Ok(Notice::反応 {
        meeting,
        from,
        話し手,
        行,
        種,
        付ける,
        ミリ秒,
    })
}

/// `[機械 32][札の長さ 1][札][場所]` を読む。**組み立てる側と同じ検めをする。**
fn 話し手の場所を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    if 荷物.len() < 33 || 荷物.len() > 33 + SPEAKER_MAX * 2 {
        return Err(Error::Malformed);
    }
    let 頭: [u8; 32] = 荷物[..32].try_into().map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)?;
    let 札の長さ = usize::from(荷物[32]);
    let 札 = 荷物.get(33..33 + 札の長さ).ok_or(Error::Malformed)?;
    let 場所 = &荷物[33 + 札の長さ..];
    let 札 = String::from_utf8(札.to_vec()).map_err(|_| Error::Malformed)?;
    let 場所 = String::from_utf8(場所.to_vec()).map_err(|_| Error::Malformed)?;
    札を検める(Some(&札))?;
    札を検める(Some(&場所))?;
    Ok(Notice::話し手の場所 {
        meeting,
        from,
        札,
        場所,
    })
}

/// `[差出人 32][行の印 32][ミリ秒 8]` を読む。**長さがちょうどでなければ受けない。**
fn 送った時刻を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    if 荷物.len() != 72 {
        return Err(Error::Malformed);
    }
    let 鍵: [u8; 32] = 荷物[..32].try_into().map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(鍵).map_err(|_| Error::Malformed)?;
    let 行: [u8; 32] = 荷物[32..64].try_into().map_err(|_| Error::Malformed)?;
    let ミリ秒 = u64::from_be_bytes(荷物[64..].try_into().map_err(|_| Error::Malformed)?);
    Ok(Notice::送った時刻 {
        meeting,
        from,
        行,
        ミリ秒,
    })
}

/// リンクの札の欄が運べるか。**URL は http(s)・題は空にしない・どの欄も行を壊さない。**
fn リンクの札を検める(
    [url, 題, 説明, サイト]: [&str; 4],
    画像: &[u8],
) -> Result<(), Error> {
    let 壊す = |字: &str| 字.chars().any(char::is_control);
    let 正しい = (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() <= LINK_CARD_URL_MAX
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
        && !題.trim().is_empty()
        && 題.len() <= LINK_CARD_TITLE_MAX
        && 説明.len() <= LINK_CARD_DESC_MAX
        && サイト.len() <= LINK_CARD_SITE_MAX
        && !壊す(題)
        && !壊す(サイト)
        && !説明.chars().any(|c| c.is_control() && c != '\n')
        && 画像.len() <= LINK_CARD_IMAGE_MAX;
    if !正しい {
        return Err(Error::Malformed);
    }
    if 画像.is_empty() {
        return Ok(());
    }
    let 型 = [
        ("image/jpeg", &[0xFF, 0xD8, 0xFF][..]),
        ("image/png", b"\x89PNG"),
        ("image/gif", b"GIF8"),
        ("image/webp", b"RIFF"),
    ]
    .into_iter()
    .find(|(_, 頭)| 画像.starts_with(頭))
    .map(|(型, _)| 型)
    .ok_or(Error::Malformed)?;
    画像を検める(型, 画像)
}

/// `[差出人 32][行の印 32][URL の長さ 2][URL][題の長さ 2][題][説明の長さ 2][説明][サイトの長さ 1][サイト][絵]`
fn リンクの札を詰める(
    from: &PublicKey,
    行: &[u8; 32],
    欄: [&String; 4],
    画像: &[u8],
) -> Result<Vec<u8>, Error> {
    let [url, 題, 説明, サイト] = 欄.map(String::as_str);
    リンクの札を検める([url, 題, 説明, サイト], 画像)?;
    let mut 荷物 =
        Vec::with_capacity(71 + url.len() + 題.len() + 説明.len() + サイト.len() + 画像.len());
    荷物.extend_from_slice(&from.to_bytes());
    荷物.extend_from_slice(行);
    for 字 in [url, 題, 説明] {
        荷物.extend_from_slice(
            &u16::try_from(字.len())
                .map_err(|_| Error::Malformed)?
                .to_be_bytes(),
        );
        荷物.extend_from_slice(字.as_bytes());
    }
    荷物.push(u8::try_from(サイト.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(サイト.as_bytes());
    荷物.extend_from_slice(画像);
    Ok(荷物)
}

/// 画面の知らせの中身が運べるか。**1 枚は JPEG だけ・訳は空にせず行を壊さない。**
fn 画面の種を検める(種: &画面の種) -> Result<(), Error> {
    match 種 {
        画面の種::頼む
        | 画面の種::止める
        | 画面の種::操作を頼む
        | 画面の種::操作を始めた
        | 画面の種::操作をやめる => Ok(()),
        画面の種::入力(入力) => 入力を検める(入力),
        画面の種::断る(訳) | 画面の種::操作を断る(訳) => {
            if 訳.is_empty() || 訳.len() > SCREEN_REASON_MAX || 訳.chars().any(char::is_control)
            {
                return Err(Error::Malformed);
            }
            Ok(())
        }
        画面の種::一枚(中身) => {
            if 中身.len() > SCREEN_FRAME_MAX || !中身.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return Err(Error::Malformed);
            }
            Ok(())
        }
    }
}

/// 操作の入力が運べるか。**キーの名は ASCII の見える字だけ・文字は空にせず行を壊さない。**
fn 入力を検める(入力: &画面の入力) -> Result<(), Error> {
    match 入力 {
        画面の入力::動かす { .. } | 画面の入力::ボタン { .. } | 画面の入力::回す { .. } => {
            Ok(())
        }
        画面の入力::キー { 名, 修飾 } => {
            if 名.is_empty()
                || 名.len() > SCREEN_KEY_MAX
                || !名.bytes().all(|b| b.is_ascii_graphic())
                || *修飾 & !修飾::すべて != 0
            {
                return Err(Error::Malformed);
            }
            Ok(())
        }
        画面の入力::文字(字) => {
            if 字.is_empty() || 字.len() > SCREEN_TEXT_MAX || 字.chars().any(char::is_control) {
                return Err(Error::Malformed);
            }
            Ok(())
        }
    }
}

fn ボタンの数(ボタン: 押すボタン) -> u8 {
    match ボタン {
        押すボタン::左 => 0,
        押すボタン::右 => 1,
        押すボタン::中 => 2,
    }
}

/// `[入力の種 1][中身]`。動かす `[x 2][y 2]`・ボタン `[押す 1][ボタン 1][x 2][y 2]`・回す `[縦 2][横 2]`・
/// キー `[修飾 1][名]`・文字 `[字]`（数はどれも大きい桁から）。
fn 入力を詰める(入力: &画面の入力) -> Vec<u8> {
    let mut 塊 = Vec::new();
    match 入力 {
        画面の入力::動かす { x, y } => {
            塊.push(1);
            塊.extend_from_slice(&x.to_be_bytes());
            塊.extend_from_slice(&y.to_be_bytes());
        }
        画面の入力::ボタン {
            押す, ボタン, x, y
        } => {
            塊.push(2);
            塊.push(u8::from(*押す));
            塊.push(ボタンの数(*ボタン));
            塊.extend_from_slice(&x.to_be_bytes());
            塊.extend_from_slice(&y.to_be_bytes());
        }
        画面の入力::回す { 縦, 横 } => {
            塊.push(3);
            塊.extend_from_slice(&縦.to_be_bytes());
            塊.extend_from_slice(&横.to_be_bytes());
        }
        画面の入力::キー { 名, 修飾 } => {
            塊.push(4);
            塊.push(*修飾);
            塊.extend_from_slice(名.as_bytes());
        }
        画面の入力::文字(字) => {
            塊.push(5);
            塊.extend_from_slice(字.as_bytes());
        }
    }
    塊
}

/// [`入力を詰める`] の逆。**長さが合わない・知らない種は受けない。**
fn 入力を読む(塊: &[u8]) -> Result<画面の入力, Error> {
    let (&種, 中) = 塊.split_first().ok_or(Error::Malformed)?;
    let 二つ = |i: usize| -> Result<[u8; 2], Error> {
        中.get(i..i + 2)
            .ok_or(Error::Malformed)?
            .try_into()
            .map_err(|_| Error::Malformed)
    };
    let 入力 = match (種, 中.len()) {
        (1, 4) => 画面の入力::動かす {
            x: u16::from_be_bytes(二つ(0)?),
            y: u16::from_be_bytes(二つ(2)?),
        },
        (2, 6) => 画面の入力::ボタン {
            押す: match 中[0] {
                0 => false,
                1 => true,
                _ => return Err(Error::Malformed),
            },
            ボタン: match 中[1] {
                0 => 押すボタン::左,
                1 => 押すボタン::右,
                2 => 押すボタン::中,
                _ => return Err(Error::Malformed),
            },
            x: u16::from_be_bytes(二つ(2)?),
            y: u16::from_be_bytes(二つ(4)?),
        },
        (3, 4) => 画面の入力::回す {
            縦: i16::from_be_bytes(二つ(0)?),
            横: i16::from_be_bytes(二つ(2)?),
        },
        (4, n) if n >= 1 => 画面の入力::キー {
            修飾: 中[0],
            名: String::from_utf8(中[1..].to_vec()).map_err(|_| Error::Malformed)?,
        },
        (5, _) => {
            画面の入力::文字(String::from_utf8(中.to_vec()).map_err(|_| Error::Malformed)?)
        }
        _ => return Err(Error::Malformed),
    };
    入力を検める(&入力)?;
    Ok(入力)
}

/// `[出した機械 32][宛 32][種 1][中身]`。中身は、断るなら訳、1 枚なら JPEG、入力なら [`入力を詰める`]、ほかは空。
fn 画面を詰める(
    from: &PublicKey, 宛: &PublicKey, 種: &画面の種
) -> Result<Vec<u8>, Error> {
    画面の種を検める(種)?;
    let 入力の塊;
    let 中身: &[u8] = match 種 {
        画面の種::断る(訳) | 画面の種::操作を断る(訳) => 訳.as_bytes(),
        画面の種::一枚(絵) => 絵,
        画面の種::入力(入力) => {
            入力の塊 = 入力を詰める(入力);
            &入力の塊
        }
        画面の種::頼む
        | 画面の種::止める
        | 画面の種::操作を頼む
        | 画面の種::操作を始めた
        | 画面の種::操作をやめる => &[],
    };
    let mut 荷物 = Vec::with_capacity(65 + 中身.len());
    荷物.extend_from_slice(&from.to_bytes());
    荷物.extend_from_slice(&宛.to_bytes());
    荷物.push(種.数());
    荷物.extend_from_slice(中身);
    Ok(荷物)
}

/// [`画面を詰める`] の逆。**組み立てる側と同じ検めをする。**知らない種は受けない。
fn 画面を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let 鍵を読む = |範囲: std::ops::Range<usize>| -> Result<PublicKey, Error> {
        let 頭: [u8; 32] = 荷物
            .get(範囲)
            .ok_or(Error::Malformed)?
            .try_into()
            .map_err(|_| Error::Malformed)?;
        PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)
    };
    let from = 鍵を読む(0..32)?;
    let 宛 = 鍵を読む(32..64)?;
    let 数 = *荷物.get(64).ok_or(Error::Malformed)?;
    let 中身 = &荷物[65..];
    let 種 = match 数 {
        1 | 4 | 5 | 6 | 8 if !中身.is_empty() => return Err(Error::Malformed),
        1 => 画面の種::頼む,
        4 => 画面の種::止める,
        5 => 画面の種::操作を頼む,
        6 => 画面の種::操作を始めた,
        8 => 画面の種::操作をやめる,
        2 => 画面の種::断る(String::from_utf8(中身.to_vec()).map_err(|_| Error::Malformed)?),
        7 => 画面の種::操作を断る(
            String::from_utf8(中身.to_vec()).map_err(|_| Error::Malformed)?,
        ),
        3 => 画面の種::一枚(中身.to_vec()),
        9 => 画面の種::入力(入力を読む(中身)?),
        _ => return Err(Error::Malformed),
    };
    画面の種を検める(&種)?;
    Ok(Notice::画面 {
        meeting,
        from,
        宛,
        種,
    })
}

/// 急ぎの字の欄を検める。空・長すぎ・制御文字は運ばない。
fn 急ぎの欄を検める(欄: &str) -> Result<(), Error> {
    if 欄.trim().is_empty() || 欄.len() > URGENT_FIELD_MAX || 欄.chars().any(char::is_control) {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// `[from 32][宛 32][種 1][番号 8]` の後ろに、呼ぶなら `[期限 8]` と 4 つの欄（`[長さ 2][字]`）、
/// 答えるなら `[返事 1]` と中身（居ない＝秒 8・届かない＝字）。
fn 急ぎを詰める(
    from: &PublicKey, 宛: &PublicKey, 種: &急ぎの種
) -> Result<Vec<u8>, Error> {
    let mut 荷物 = Vec::with_capacity(128);
    荷物.extend_from_slice(&from.to_bytes());
    荷物.extend_from_slice(&宛.to_bytes());
    match 種 {
        急ぎの種::呼ぶ {
            番号,
            場所,
            やること,
            期限,
            誰から,
            見る場所,
        } => {
            荷物.push(1);
            荷物.extend_from_slice(&番号.to_be_bytes());
            荷物.extend_from_slice(&期限.to_be_bytes());
            for 欄 in [場所, やること, 誰から, 見る場所] {
                急ぎの欄を検める(欄)?;
                let 長さ = u16::try_from(欄.len()).map_err(|_| Error::Malformed)?;
                荷物.extend_from_slice(&長さ.to_be_bytes());
                荷物.extend_from_slice(欄.as_bytes());
            }
        }
        急ぎの種::答える { 番号, 返事 } => {
            荷物.push(2);
            荷物.extend_from_slice(&番号.to_be_bytes());
            match 返事 {
                急ぎの返事::鳴らしている => 荷物.push(1),
                急ぎの返事::見た => 荷物.push(2),
                急ぎの返事::無理 => 荷物.push(3),
                急ぎの返事::期限切れ => 荷物.push(4),
                急ぎの返事::居ない(秒) => {
                    荷物.push(5);
                    荷物.extend_from_slice(&秒.to_be_bytes());
                }
                急ぎの返事::届かない(訳) => {
                    急ぎの欄を検める(訳)?;
                    荷物.push(6);
                    荷物.extend_from_slice(訳.as_bytes());
                }
            }
        }
    }
    Ok(荷物)
}

/// [`急ぎを詰める`] の逆。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 急ぎを読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let 鍵を読む = |範囲: std::ops::Range<usize>| -> Result<PublicKey, Error> {
        let 頭: [u8; 32] = 荷物
            .get(範囲)
            .ok_or(Error::Malformed)?
            .try_into()
            .map_err(|_| Error::Malformed)?;
        PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)
    };
    let 数を読む = |位置: usize| -> Result<u64, Error> {
        let 塊: [u8; 8] = 荷物
            .get(位置..位置 + 8)
            .ok_or(Error::Malformed)?
            .try_into()
            .map_err(|_| Error::Malformed)?;
        Ok(u64::from_be_bytes(塊))
    };
    let from = 鍵を読む(0..32)?;
    let 宛 = 鍵を読む(32..64)?;
    let 種の数 = *荷物.get(64).ok_or(Error::Malformed)?;
    let 番号 = 数を読む(65)?;
    let 種 = match 種の数 {
        1 => {
            let 期限 = 数を読む(73)?;
            let mut 位置 = 81;
            let mut 欄たち = Vec::with_capacity(4);
            for _ in 0..4 {
                let 長さ: [u8; 2] = 荷物
                    .get(位置..位置 + 2)
                    .ok_or(Error::Malformed)?
                    .try_into()
                    .map_err(|_| Error::Malformed)?;
                let 長さ = usize::from(u16::from_be_bytes(長さ));
                let 字 = 荷物
                    .get(位置 + 2..位置 + 2 + 長さ)
                    .ok_or(Error::Malformed)?;
                let 欄 = String::from_utf8(字.to_vec()).map_err(|_| Error::Malformed)?;
                急ぎの欄を検める(&欄)?;
                欄たち.push(欄);
                位置 += 2 + 長さ;
            }
            if 位置 != 荷物.len() {
                return Err(Error::Malformed);
            }
            let [場所, やること, 誰から, 見る場所]: [String; 4] =
                欄たち.try_into().map_err(|_| Error::Malformed)?;
            急ぎの種::呼ぶ {
                番号,
                場所,
                やること,
                期限,
                誰から,
                見る場所,
            }
        }
        2 => {
            let 返事の数 = *荷物.get(73).ok_or(Error::Malformed)?;
            let 中身 = &荷物[74..];
            let 返事 = match 返事の数 {
                1..=4 if !中身.is_empty() => return Err(Error::Malformed),
                1 => 急ぎの返事::鳴らしている,
                2 => 急ぎの返事::見た,
                3 => 急ぎの返事::無理,
                4 => 急ぎの返事::期限切れ,
                5 if 中身.len() == 8 => 急ぎの返事::居ない(数を読む(74)?),
                6 => {
                    let 訳 = String::from_utf8(中身.to_vec()).map_err(|_| Error::Malformed)?;
                    急ぎの欄を検める(&訳)?;
                    急ぎの返事::届かない(訳)
                }
                _ => return Err(Error::Malformed),
            };
            急ぎの種::答える { 番号, 返事 }
        }
        _ => return Err(Error::Malformed),
    };
    Ok(Notice::急ぎ {
        meeting,
        from,
        宛,
        種,
    })
}

/// [`リンクの札を詰める`] の逆。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn リンクの札を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    let 鍵: [u8; 32] = 荷物
        .get(..32)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(鍵).map_err(|_| Error::Malformed)?;
    let 行: [u8; 32] = 荷物
        .get(32..64)
        .ok_or(Error::Malformed)?
        .try_into()
        .map_err(|_| Error::Malformed)?;
    let mut 位置 = 64;
    let mut 切る = |幅: usize| -> Result<String, Error> {
        let 長さ = match 幅 {
            2 => usize::from(u16::from_be_bytes(
                荷物
                    .get(位置..位置 + 2)
                    .ok_or(Error::Malformed)?
                    .try_into()
                    .map_err(|_| Error::Malformed)?,
            )),
            _ => usize::from(*荷物.get(位置).ok_or(Error::Malformed)?),
        };
        let 欄 = 荷物
            .get(位置 + 幅..位置 + 幅 + 長さ)
            .ok_or(Error::Malformed)?;
        位置 += 幅 + 長さ;
        String::from_utf8(欄.to_vec()).map_err(|_| Error::Malformed)
    };
    let (url, 題, 説明, サイト) = (切る(2)?, 切る(2)?, 切る(2)?, 切る(1)?);
    let 画像 = 荷物[位置..].to_vec();
    リンクの札を検める(
        [url.as_str(), 題.as_str(), 説明.as_str(), サイト.as_str()],
        &画像,
    )?;
    Ok(Notice::リンクの札 {
        meeting,
        from,
        行,
        url,
        題,
        説明,
        サイト,
        画像,
    })
}

/// `[差出人 32][行の印 32][返信先の印 32]` を読む。**長さがちょうどでなければ受けない。**
fn 返信を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    if 荷物.len() != 96 {
        return Err(Error::Malformed);
    }
    let 切る = |i: usize| -> Result<[u8; 32], Error> {
        荷物[i..i + 32].try_into().map_err(|_| Error::Malformed)
    };
    let from = PublicKey::from_bytes(切る(0)?).map_err(|_| Error::Malformed)?;
    let (行, 先) = (切る(32)?, 切る(64)?);
    if 行 == 先 {
        return Err(Error::Malformed);
    }
    Ok(Notice::返信 {
        meeting,
        from,
        行,
        先,
    })
}

/// 顔の席の名を検める。**空（人）は通す。**行と欄を壊すもの・長すぎるもの・空白だけは通さない。
fn 顔の席を検める(席: &str) -> Result<(), Error> {
    if 席.len() > SPEAKER_MAX
        || 席.chars().any(|c| c.is_control() || c == '\t')
        || (!席.is_empty() && 席.trim().is_empty())
    {
        return Err(Error::Malformed);
    }
    Ok(())
}

/// `[出した機械 32][宛 32][荷]` を読む。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 預け物を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    if 荷物.len() <= 64 || 荷物.len() > 64 + VAULT_MAX {
        return Err(Error::Malformed);
    }
    let 鍵 = |i: usize| -> Result<PublicKey, Error> {
        let 頭: [u8; 32] = 荷物[i..i + 32].try_into().map_err(|_| Error::Malformed)?;
        PublicKey::from_bytes(頭).map_err(|_| Error::Malformed)
    };
    Ok(Notice::預け物 {
        meeting,
        from: 鍵(0)?,
        宛: 鍵(32)?,
        荷: 荷物[64..].to_vec(),
    })
}

/// `[差出人 32][席の長さ 1][席][画像]` に詰める。
fn 顔を詰める(from: &PublicKey, 席: &str, 中身: &[u8]) -> Result<Vec<u8>, Error> {
    顔の席を検める(席)?;
    if 中身.len() > FACE_MAX {
        return Err(Error::Malformed);
    }
    let mut 荷物 = Vec::with_capacity(33 + 席.len() + 中身.len());
    荷物.extend_from_slice(&from.to_bytes());
    荷物.push(u8::try_from(席.len()).map_err(|_| Error::Malformed)?);
    荷物.extend_from_slice(席.as_bytes());
    荷物.extend_from_slice(中身);
    Ok(荷物)
}

/// `[差出人 32][席の長さ 1][席][画像]` を読む。**組み立てる側と同じ検めをする**（相手が守る保証は無い）。
fn 顔を読む(meeting: MeetingId, 荷物: &[u8]) -> Result<Notice, Error> {
    if 荷物.len() < 33 || 荷物.len() > 33 + SPEAKER_MAX + FACE_MAX {
        return Err(Error::Malformed);
    }
    let 鍵: [u8; 32] = 荷物[..32].try_into().map_err(|_| Error::Malformed)?;
    let from = PublicKey::from_bytes(鍵).map_err(|_| Error::Malformed)?;
    let 席の長さ = usize::from(荷物[32]);
    let 席 = 荷物.get(33..33 + 席の長さ).ok_or(Error::Malformed)?;
    let 席 = String::from_utf8(席.to_vec()).map_err(|_| Error::Malformed)?;
    顔の席を検める(&席)?;
    let 中身 = 荷物[33 + 席の長さ..].to_vec();
    if 中身.len() > FACE_MAX {
        return Err(Error::Malformed);
    }
    Ok(Notice::顔 {
        meeting,
        from,
        席,
        中身,
    })
}
