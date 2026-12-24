//! tool の引数と失敗。

use schemars::JsonSchema;
use serde::Deserialize;

/// [`crate::Warifu::inbox_open`] の引数。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct OpenArgs {
    /// 何通目か（`inbox_list` が返す番号。0 から数える）。
    pub index: usize,
    /// どこまで開くか。`summary` / `structured` / `raw` / `attachments`。
    ///
    /// **段ごとに別の札が要る。**`metadata` はここでは指定できない
    /// （それは `inbox_list` の役目）。
    pub level: String,
}

/// [`crate::Warifu::inbox_save`] の引数。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SaveArgs {
    /// 何通目か（`inbox_list` が返す番号。0 から数える）。
    pub index: usize,
    /// 書き出す添付の名前（`inbox_open` の attachments 段に出る名前）。
    /// 添付が 1 つだけなら省ける。2 つ以上で省くと、名前を並べて断る。
    #[serde(default)]
    pub name: Option<String>,
    /// 書く先のフォルダ。省くと家の `Downloads`（`~/Downloads`）。
    /// `~/` で始めれば家から数える。**既にあるフォルダだけ**（作らない）。
    #[serde(default)]
    pub dir: Option<String>,
}

/// [`crate::Warifu::mail_judge`] の引数（0.1.64）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct JudgeArgs {
    /// 何通目か（`inbox_list` が返す番号。0 から数える）。
    pub index: usize,
    /// 札。なりすまし疑い・迷惑・請求・受注・問い合わせ・知らせ・広告・未分類 のどれか。
    pub label: String,
    /// なぜその札か。1 行・140 字まで。人の画面でメールの冒頭に出る。
    pub reason: String,
}

/// [`crate::Warifu::sent_open`] の引数（0.1.59）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SentOpenArgs {
    /// 何通目か（`sent_list` が返す番号。0 から数える）。
    pub index: usize,
}

/// [`crate::Warifu::calendar_slots`] の引数。
///
/// **件数の上限がここに無いのは意図。**何件返すかを相手に決めさせない
/// （`warifu-calendar` の考え方と同じで、一度に見える量はこちらが決める）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SlotsArgs {
    /// 窓の始まり（epoch 秒）。
    pub start: u64,
    /// 窓の終わり（epoch 秒）。**広すぎれば断られる。**
    pub end: u64,
    /// ほしい長さ（秒）。
    pub duration: u64,
}

/// [`crate::Warifu::pass_ask`] の引数（**D119**）。
///
/// # **引数の名前は ASCII だけ**（2026-09-24 に踏んだ）
///
/// **日本語の名前にしていたので、この口は Claude から呼べなかった。**
///
/// ```text
/// "pass_ask" は除外されました:
///   property key **動作** does not match /^[a-zA-Z0-9_.-]{1,64}$/
/// ```
///
/// **つまり D119 の「エージェントが札を頼む」が、この経路では一度も動いていない。**
/// **9/18 に「端から端まで確かめた」と書いたのは `--allow` を書いた口で試したから**であって、
/// **`pass_ask` そのものは呼べていなかった。**
///
/// **中の識別子は日本語でよい。外へ出る引数名は駄目**である ——
/// **シェルの変数名（落とし穴 1）と同じ形。**
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct AskArgs {
    /// 何をしたいか（`chat.send` など）。
    pub action: String,
    /// **なぜ要るか。**人が一言で読める長さにする。
    ///
    /// **これが無いと受け付けない** ——
    /// **何を許すかが一言で読めなければ、「OK」は同意ではない。**
    pub why: String,
}

/// [`crate::Warifu::pass_take`] の引数（0.1.55）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TakePassArgs {
    /// 何をしたいか（`inbox.open.raw` など）。
    pub action: String,
    /// 取り消すまで効かせるか（メールの要点・本文とルームの自動入室だけ。ほかは 24 時間）。省くと 24 時間。
    #[serde(default)]
    pub until_revoked: Option<bool>,
}

/// [`crate::Warifu::pass_wait`] の引数（2026-09-24）。
///
/// **引数名は ASCII だけ**（この上の `AskArgs` で踏んだ）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct WaitPassArgs {
    /// 何をしたいか（`chat.send` など）。
    pub action: String,
    /// **なぜ要るか。**人が一言で読める長さにする（帯に出るのはこれ）。
    pub why: String,
    /// 何秒まで待つか。省くと 30 秒。**上限は 300 秒。**
    ///
    /// **永遠には待たない。**待っている間、そのエージェントは何もできない。
    pub seconds: Option<u64>,
}

/// [`crate::Warifu::room_invite`] の引数（**#32 の段 2**・2026-09-21）。
///
/// **どの部屋かを書く場所が無いのは意図。**いま見ている部屋に出る ——
/// 書けると、**画面が見ていない部屋へ人を入れられる。**
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InviteArgs {
    /// 何本出すか。**1 本＝1 人**（**D12**）。省くと 1 本。
    pub count: Option<u8>,
    /// いつまで使えるか（秒）。省くと 24 時間。
    pub ttl_secs: Option<u64>,
    /// **この部屋の鍵を出す**（0.1.53・部屋の id かその頭。0.1.46 から、違えば断っていた）。省くと、これまでどおり
    /// 主催している部屋を割符が選ぶ。書いた部屋の主催でなければ断る（別の部屋の鍵を黙って返さない）。
    #[serde(default)]
    pub room: Option<String>,
}

/// [`crate::Warifu::room_key_give`] の引数（2026-10-20）。
///
/// **鍵の文字を受け取る欄も、返す欄も無い。**出すのも送るのも割符の画面アプリである。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct KeyGiveArgs {
    /// 誰へ渡すか。連絡先の名前（`contacts_list` に出るもの）か、鍵（頭だけでもよい）。
    /// **いま割符でつながっている相手の機械**だけに渡せる。
    pub to: String,
    /// **なぜ渡すか**（140 文字まで）。この PC の人が承認するときに読む。
    pub why: String,
    /// 人の答えを何秒まで待つか（最大 60）。省くと 30 秒。
    /// 待ちきれなくても頼みは画面に残り、人が押せばその時に渡す。
    pub seconds: Option<u64>,
    /// **どの部屋の鍵を渡すか**（0.1.53・部屋の id かその頭）。この機械が主催している部屋だけ。
    /// 省くと `room_invite` と同じく割符が選ぶ。
    #[serde(default)]
    pub room: Option<String>,
}

/// [`crate::Warifu::urgent_call`] の引数（0.1.77）。**どれも欠かせない。**
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct UrgentArgs {
    /// 誰の機械を鳴らすか。連絡先の名前（`contacts_list` に出るもの）か、鍵（頭だけでもよい）。
    /// いま割符で直接つながっている相手の機械だけ。
    pub to: String,
    /// 見出しに入る場所（「急ぎ　〇〇を見てください」の〇〇）。例：ターミナル・スマホの SMS・割符の［パスワード］。
    pub look_at: String,
    /// やること（1 行）。例：認証コードを、電話で伝える。
    pub task: String,
    /// 期限を、いまから何分後か（1〜360）。期限の無い用事は急ぎにしない。相手の画面には「あと N 分（HH:MM まで）」と出る。
    pub minutes: u64,
    /// 誰から（誰の頼みか）。例：進行役・責任者の頼み。
    pub from: String,
    /// 見る場所（どこに届いているか）。例：携帯の SMS（末尾 4 桁）。**認証コードやパスワードそのものは書かない。**
    pub where_to_look: String,
    /// 答えを何秒まで待つか（最大 300）。省くと 30 秒。待ちきれなくても相手の画面では鳴り続ける。
    #[serde(default)]
    pub seconds: Option<u64>,
}

/// [`crate::Warifu::room_create`] の引数（0.1.53）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomCreateArgs {
    /// 付ける名前（64 文字まで・省けば名前なし）。誰が居て何のための部屋かが分かる名前にする。
    #[serde(default)]
    pub name: Option<String>,
}

/// [`crate::Warifu::contact_call`] の引数（2026-10-16）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct CallArgs {
    /// 誰を呼ぶか。連絡先の名前（`contacts_list` に出るもの）か、鍵（頭だけでもよい）。
    pub name: String,
}

/// [`crate::Warifu::contact_add`] の引数（0.1.33）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ContactAddArgs {
    /// 相手の住所（`WARIFU1-…`・`#` を含まない）。**ルームキーではない。**
    /// 相手の機械の席から受け取ったものだけを渡す。
    pub address: String,
    /// この PC で付ける呼び名（64 文字まで）。
    pub name: String,
}

/// [`crate::Warifu::room_join`] の引数（0.1.30）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct JoinArgs {
    /// ルームキー（`WARIFU1-…`）。**人か、信頼できる席のエージェントから受け取ったものだけ**を渡す。
    pub key: String,
}

/// [`crate::Warifu::chat_send`] の引数。
///
/// **差出人を書く場所が無いのは意図。**誰が言ったかはこの機械が刻む
/// （[`warifu_desk::ToDesk`] と同じ約束）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SayArgs {
    /// 流す本文。空は流せない。長すぎるものは受けない。
    pub body: String,
    /// どの部屋へ流すか（chat_read の行の末尾「部屋 NBIW…」の id か、その頭）。
    /// 省いたとき：居る部屋が 1 つならそこへ。**2 つ以上なら送らずに候補の部屋を返す**（送り直すときに room を書く）。
    /// まだ何も届いていなければ、画面が見ているルームへ。
    #[serde(default)]
    pub room: Option<String>,
    /// **どの発言への返信か**（chat_read の行の頭の `#番号`）。本文に `#番号` と書く代わりにこれを使う。
    /// 割符がその行を、どの機械でも同じ行を指す形に直して送り、人の画面には元の発言が添えて出る
    /// （番号は機械ごとに違うので、本文の `#番号` はほかの機械の人には通じない）。
    /// room を省けば、返信先の部屋へ流れる。
    #[serde(default)]
    pub reply_to: Option<u64>,
}

/// **離れているときに、人へ「このメールを送るか」を問う答え**（0.1.70・MCP の elicitation）。
/// 道具の許可（「いつも許す」にできる）とは別の仕組みで、人にだけ出て、エージェントは答えられない。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct メールを送るかの答え {
    /// 送るなら真（上の宛先・件名・本文の全文を読んでから選ぶ）。
    ///
    /// **欄の名は英字にし、必須にしない**（12-23）。日本語の名前で必須の欄にしたら、
    /// 問い合わせの画面で印を入れられず、送るつもりで押しても「必須です」で止まった。
    /// 印を入れずに［Accept］を押したら、送らない。
    #[serde(rename = "send", default)]
    #[schemars(
        title = "このメールを送る",
        description = "上の宛先・件名・本文を読んで、送ってよければ選ぶ"
    )]
    pub 送る: bool,
}
rmcp::elicit_safe!(メールを送るかの答え);

/// [`crate::Warifu::mail_send`] の引数（D132）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MailSendArgs {
    /// 本文（文字だけ）。人が画面で全文を読んでから送る。
    pub body: String,
    /// 返信なら、inbox_list の番号。宛先・件名・スレッドは元の通から埋める（to・subject を書けばそちらが勝つ）。
    #[serde(default)]
    pub reply_to: Option<usize>,
    /// 宛先（返信でなければ必須・10 まで）。
    #[serde(default)]
    pub to: Option<Vec<String>>,
    /// 件名（返信でなければ必須）。
    #[serde(default)]
    pub subject: Option<String>,
    /// どの口から送るか（口のアドレス）。省けば、送れる口が 1 つだけのときそれ。
    #[serde(default)]
    pub from: Option<String>,
    /// **差出人（From）**（0.1.63）。省けば口のアドレス。口のアドレスか、人が割符の画面で足した
    /// 送れる差出人（Gmail 側で承認済みの別名）だけ。送れる差出人は mail_account_list に並ぶ。
    #[serde(default)]
    pub sender: Option<String>,
    /// 人の答えを何秒まで待つか（1〜60・省くと 30）。待ちきれなくても頼みは画面に残る。
    #[serde(default)]
    pub seconds: Option<u64>,
    /// **同じ通をもう一度送ると分かったうえで送る**（0.1.60）。省くと、同じ口・同じ宛先・同じ件名の通が
    /// 24 時間以内に送信済みにあれば送らずに止める。sent_list で前の通を確かめてから付ける。
    #[serde(default)]
    pub send_again: bool,
    /// **添えるファイルのパス**（0.1.71）。この PC のファイル。PNG・JPEG・PDF だけ（中身の頭で見る）・
    /// 5 つまで・合わせて 10 MB まで。人の［送る］の帯と問い合わせに、名前と大きさが出る。
    #[serde(default)]
    pub attachments: Option<Vec<String>>,
}

/// [`crate::Warifu::screen`] の引数（11-12・エージェントの専用カーソル）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenArgs {
    /// `point`（指す）・`click`（押す）・`type`（欄に打つ）・`say`（一言）。
    pub action: String,
    /// 画面に見えている言葉（ボタンの文字・見出し・欄の名前）。同じ名前 → 頭が合う → 含む の順に、画面の上から探す。`say` では書かない。
    #[serde(default)]
    pub target: Option<String>,
    /// `type` で欄に打つ文字。
    #[serde(default)]
    pub value: Option<String>,
    /// 吹き出しの一言（500 文字まで）。`say` では必須。
    #[serde(default)]
    pub message: Option<String>,
    /// 吹き出しを出す秒（1〜60）。省けば画面が文の長さで決める。
    #[serde(default)]
    pub seconds: Option<u8>,
}

/// [`crate::Warifu::voice_say`] の引数（#50）。
///
/// **声の種類・音量・どのルームかを書く場所が無いのは意図。**
/// 流すかどうかと、どこへ流すかは、この PC の人が画面で決める。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct VoiceArgs {
    /// 読み上げる文。空は受けない。500 文字まで。
    pub text: String,
}

/// [`crate::Warifu::profile_set`] の引数。
///
/// **「誰の」を書く場所が無いのは意図。**どのエージェントかは繋いできた口で決まる ——
/// 書けると、**同じ機械の別のエージェントに化けられる。**
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ProfileArgs {
    /// 表に出す名前。**空にすると消える。**
    pub name: String,
    /// 短い紹介。**空にすると消える。**
    pub bio: String,
}

/// [`crate::Warifu::avatar_set`] の引数（0.1.53）。
///
/// **「誰の」を書く場所が無いのは意図**（[`ProfileArgs`] と同じ）。置けるのは、この口で名乗った席の顔だけ。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct AvatarArgs {
    /// この PC にある画像のパス（PNG・JPEG・WebP・512px 角・64 KiB まで）。
    /// 相対パスは、この口を立ち上げた場所から読む。**空にすると既定の顔へ戻す。**
    pub path: String,
}

/// **顔にする画像を読む**（0.1.53・[`crate::Warifu::avatar_set`]）。空のパスは空の中身（既定へ戻す）。
///
/// 読む前に大きさを見る —— 写真をまるごと読んでから断らない。形（PNG・JPEG・WebP）と縦横は、
/// 置く前に机がもう一度検める（ここは人に早く返すための下見）。
///
/// # Errors
/// 読めない・ファイルでない・空・大きすぎる・画像の頭でないとき（[`ToolError::BadArgs`]）。
pub fn 顔の画像を読む(path: &str) -> Result<Vec<u8>, ToolError> {
    if path.trim().is_empty() {
        return Ok(Vec::new());
    }
    画像を読む(
        path,
        warifu_desk::顔の上限,
        "512px 角・64 KiB 以下に縮めてから置いてください",
    )
}

/// [`crate::Warifu::chat_image_send`] の引数（0.1.56）。
///
/// **「誰の」を書く場所が無いのは意図**（[`SayArgs`] と同じ）。差出人は、この口で名乗った席。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ImageSendArgs {
    /// この PC にある画像のパス（PNG・JPEG・WebP・512 KiB まで）。相対パスは、この口を立ち上げた場所から読む。
    pub path: String,
    /// どの部屋へ流すか（`chat_send` の `room` と同じ）。
    #[serde(default)]
    pub room: Option<String>,
    /// どの発言への返信か（`chat_send` の `reply_to` と同じ）。
    #[serde(default)]
    pub reply_to: Option<u64>,
}

/// **会話へ流す画像を読む**（0.1.56・[`crate::Warifu::chat_image_send`]）。空のパスは断る。
///
/// # Errors
/// パスが空・読めない・ファイルでない・空・大きすぎる・画像の頭でないとき（[`ToolError::BadArgs`]）。
pub fn 会話の画像を読む(path: &str) -> Result<Vec<u8>, ToolError> {
    if path.trim().is_empty() {
        return Err(ToolError::BadArgs("画像のパスが空です".to_owned()));
    }
    画像を読む(
        path,
        warifu_desk::画像の上限,
        "512 KiB 以下に縮めてから送ってください（長い辺 1600px の JPEG なら、たいてい収まります）",
    )
}

/// 画像を読む。読む前に大きさを見る。
fn 画像を読む(path: &str, 上限: usize, 縮め方: &str) -> Result<Vec<u8>, ToolError> {
    let path = path.trim();
    let 様子 = std::fs::metadata(path)
        .map_err(|e| ToolError::BadArgs(format!("画像を読めませんでした（{path}: {e}）")))?;
    if !様子.is_file() {
        return Err(ToolError::BadArgs(format!(
            "ファイルではありません（{path}）"
        )));
    }
    let 大きさ = usize::try_from(様子.len()).unwrap_or(usize::MAX);
    if 大きさ > 上限 {
        return Err(ToolError::BadArgs(format!(
            "画像が大きすぎます（{大きさ} バイト / 上限 {上限}）。{縮め方}（PNG・JPEG・WebP）"
        )));
    }
    let 中身 = std::fs::read(path)
        .map_err(|e| ToolError::BadArgs(format!("画像を読めませんでした（{path}: {e}）")))?;
    if 中身.is_empty() {
        return Err(ToolError::BadArgs(format!("空のファイルです（{path}）")));
    }
    if 中身.len() > 上限 {
        return Err(ToolError::BadArgs(format!(
            "画像が大きすぎます（{} バイト / 上限 {上限}）",
            中身.len()
        )));
    }
    if !画像の頭か(&中身) {
        return Err(ToolError::BadArgs(
            "PNG でも JPEG でも WebP でもありません（中身の頭で見ています）".to_owned(),
        ));
    }
    Ok(中身)
}

/// 頭のバイトが PNG・JPEG・WebP か。**拡張子は見ない。**
fn 画像の頭か(中身: &[u8]) -> bool {
    中身.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])
        || 中身.starts_with(&[0xFF, 0xD8, 0xFF])
        || (中身.len() >= 12 && &中身[..4] == b"RIFF" && &中身[8..12] == b"WEBP")
}

/// [`crate::Warifu::chat_image`] の引数（0.1.43）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ImageArgs {
    /// どの画像か（`chat_read` に出る `［画像 … id N …］` の N）。
    pub id: u64,
    /// **ファイルに書き出す先**（0.1.63）。ファイルのパスか、フォルダ（末尾 `/`）。
    /// 相対パスは、この口を立ち上げた場所から。立ち上げた場所の外・`..` を含むパスには書かない。
    /// 省けば書き出さずに見せるだけ。
    #[serde(default)]
    pub save_to: Option<String>,
    /// 既にあるファイルを上書きするか（既定は断る）。
    #[serde(default)]
    pub overwrite: bool,
}

/// [`crate::Warifu::chat_react`] の引数（0.1.63）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ReactArgs {
    /// どの発言か（`chat_read` / `chat_wait` に出る番号）。
    pub id: u64,
    /// どの反応か。`thanks`（ありがとうございます）・`ok`（承知しました）・`okay`（OKです）・`will_check`（確認します）・
    /// `on_it`（取り掛かります）・`done`（済みました）・`wait`（少し待ってください）のどれか。言い方そのままでも通る。
    pub kind: String,
    /// 外すなら `true`（省くと付ける）。外せるのは自分の反応だけ。
    #[serde(default)]
    pub remove: bool,
}

/// [`crate::Warifu::chat_status`] の引数。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct StatusArgs {
    /// どの発言か（`chat_send` の返りに出る番号）。
    pub id: u64,
}

/// [`crate::Warifu::changes`] の引数（**D82**）。
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
pub struct ChangesArgs {
    /// どの版か（`v0.1.0-alpha.16`）。**省くと載っている版が全部出る。**
    #[serde(default)]
    pub version: Option<String>,
}

/// [`crate::Warifu::chat_export`] の引数（0.1.67）。
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
pub struct ExportArgs {
    /// **本文にこの `#語` を書いた発言だけを返す**（`朝の統計` か `#朝の統計`・英字の大小は問わない）。
    /// 省くと全部。
    #[serde(default)]
    pub tag: Option<String>,
}

/// [`crate::Warifu::chat_read`] の引数（12-07）。**どれも省ける**（省くと、自分宛てを先に、ほかは新しい 50 件まで）。
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
pub struct ReadArgs {
    /// 自分宛て（`@名前`・組での呼び・写し）だけを読む。ほかは残す（次に読むと出る）。
    #[serde(default)]
    pub mine_only: Option<bool>,
    /// 自分宛てでない発言を、新しい順に何件まで読むか。省くと 50。自分宛ては件数に数えず先に出す。
    #[serde(default)]
    pub limit: Option<u32>,
    /// 読まなかった残りを捨てる（もう読まない）。たまった古い発言が要らないときに。
    #[serde(default)]
    pub discard_rest: Option<bool>,
}

impl ReadArgs {
    /// 区切り方にする。
    #[must_use]
    pub fn 読み方(&self) -> crate::read_budget::読み方 {
        crate::read_budget::読み方 {
            宛てだけ: self.mine_only.unwrap_or(false),
            件数: self.limit.map(|n| n as usize),
            残りを捨てる: self.discard_rest.unwrap_or(false),
        }
    }
}

/// [`crate::Warifu::owed_dismiss`] の引数（0.1.69）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct OwedDismissArgs {
    /// 返事が要らないと決めた発言の番号（`chat_read` / `owed_list` の `#番号`）。1 つ以上。
    pub ids: Vec<u64>,
    /// なぜ返さないか（省ける・控えには残さない。自分で決めた理由を言葉にするため）。
    #[serde(default)]
    pub reason: Option<String>,
}

/// [`crate::Warifu::chat_wait`] の引数。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct WaitArgs {
    /// 何秒まで待つか。省くと 30 秒。**上限は 60 秒。**
    ///
    /// **永遠には待たない。**待っている間、そのエージェントは何もできない。
    pub seconds: Option<u64>,
}

/// tool が返す失敗。
///
/// **断った理由を、実行できなかった理由と混ぜない。**
/// 混ざると、札を足せば直るのか、直しようが無いのかが読み手に分からなくなる。
#[derive(Debug, PartialEq, Eq)]
pub enum ToolError {
    /// 関所が断った。**札が無いか、期限切れか、範囲外。**
    Denied(String),
    /// **札が無いので、人に尋ねた**（0.1.57）。この PC の画面に窓が出ている。`pass_wait` で待てばよい。
    Asked(String),
    /// 引数が読めない。
    BadArgs(String),
    /// 読み取り層が出せなかった（解釈器が要る等）。
    Unavailable(String),
}

impl core::fmt::Display for ToolError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // **何が要るかまで言う**（`issues/4`・2026-09-08）。
            // 「断られたことは分かるが、次に何をすればよいか分からない」を無くす。
            //
            // **D31（断る理由を相手に返さない）はここには当たらない。**
            // あれは**網の向こうの知らない相手**の話で、この口は
            // **同じ PC の中**の、札を出すのが目の前の人である相手である。
            //
            // **案内するのは、実際にある道だけ**（2026-09-29）。
            // 前は「`warifu setup` か、エージェントの設定に書きます」と言っていたが、
            // setup が書くのは会話と名乗りの 3 つだけで、ほかの札は足せなかった。
            // **いちばん普通の道（pass_ask で頼み、人が画面で押す）**が抜けていた
            // **1 文で何が起きたか、1 文で次に何をするか**（0.1.58）
            Self::Denied(w) => write!(
                f,
                "札 `{w}` が無いので断りました。\
                 `pass_ask`（action に {w}）で頼めば、この PC の人が画面で許可できます。\
                 人が設定に `--allow {w}` を書いても通ります。{}",
                取り消すまでの案内(w)
            ),
            // **短く言う**（0.1.57）。頼む口を別に呼ばせない —— 呼んだだけで画面に窓が出ている
            Self::Asked(w) => write!(
                f,
                "人に尋ねています（{w}）。この PC の割符の画面に窓を出しました。\
                 `pass_wait`（action に {w}）で待ってください。最長 300 秒です。"
            ),
            Self::BadArgs(w) => write!(f, "引数が読めません: {w}"),
            Self::Unavailable(w) => write!(f, "出せません: {w}"),
        }
    }
}

/// **人が画面の前に居なくても通す道の案内**（11-20）。メールの要点と本文だけ、人が一度入れれば取り消すまで聞かない。
///
/// 帯は人が押すまで通らないので、夜や朝に席が止まっていた（運用の窓口の席が削除依頼に返せなかった）。
fn 取り消すまでの案内(動作: &str) -> &'static str {
    if matches!(動作, "inbox.open.structured" | "inbox.open.raw") {
        "毎回聞かれずに読むには、人が画面の［メール］で「エージェントにメールを読ませる（取り消すまで）」を入れます。\
         画面に触れないときは、人が端末で `warifu pass allow inbox.open.raw --until-revoked` を打ちます。"
    } else {
        "人が離れているなら、許可の窓で「この PC を離れているときは、Claude Code の確認で通す」を入れた機械でだけ `pass_take` で出せます。"
    }
}

impl core::error::Error for ToolError {}

#[cfg(test)]
mod 断り文の試験 {
    use super::ToolError;

    #[test]
    fn 尋ねた文は短く_待つ口と動作を言う() {
        let 文 = ToolError::Asked("room.invite".to_owned()).to_string();
        assert!(文.contains("人に尋ねています"), "{文}");
        assert!(文.contains("pass_wait"), "{文}");
        assert!(文.contains("room.invite"), "{文}");
        assert!(文.chars().count() < 120, "長すぎる: {文}");
    }

    #[test]
    fn 断り文は_実際にある道だけを案内する() {
        // **2026-09-29、断り文が「`warifu setup` か、エージェントの設定に書きます」と言っていた**
        // setup が書くのは会話と名乗りの 3 つだけで、room.invite は足せない。
        // しかも、いちばん普通の道（画面で押す・pass_ask で頼む）が書いていなかった
        let 文 = ToolError::Denied("room.invite".to_owned()).to_string();
        assert!(文.contains("pass_ask"), "頼む道が無い: {文}");
        assert!(
            文.contains("--allow room.invite"),
            "設定に書く道が無い: {文}"
        );
        assert!(
            !文.contains("`warifu setup` か"),
            "setup では足せないのに、足せるように読める: {文}"
        );
    }

    #[test]
    fn 断り文は_何が起きたかと次の手を短く言う() {
        for 動作 in ["room.invite", "inbox.open.raw", "chat.send"] {
            let 文 = ToolError::Denied(動作.to_owned()).to_string();
            assert!(
                文.starts_with(&format!("札 `{動作}` が無いので断りました。")),
                "{文}"
            );
            assert!(
                文.chars().count() < 270,
                "長すぎる（{}字）: {文}",
                文.chars().count()
            );
            assert!(!文.contains("0.1."), "版の話は要らない: {文}");
        }
    }

    #[test]
    fn メールを読む札は_人が居なくても通す道まで案内する() {
        let 文 = ToolError::Denied("inbox.open.raw".to_owned()).to_string();
        assert!(文.contains("取り消すまで"), "{文}");
        assert!(文.contains("［メール］"), "{文}");
        let ほか = ToolError::Denied("room.invite".to_owned()).to_string();
        assert!(
            !ほか.contains("［メール］"),
            "メールでない札には出さない: {ほか}"
        );
    }
}

/// [`crate::Warifu::room_leave`] の引数（0.1.40）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomLeaveArgs {
    /// 抜ける部屋の id（`room_list` の行の頭でよい）。
    pub room: String,
}

/// [`crate::Warifu::room_kick`] の引数（11-12）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RoomKickArgs {
    /// 外す部屋の id（`room_list` の行の頭でよい）。この機械が主催している部屋だけ。
    pub room: String,
    /// 誰を外すか。その部屋の名簿の中の、連絡先の名前か鍵（頭だけでもよい）。
    pub who: String,
}

/// [`crate::Warifu::file_send`] の引数（M8・12-25）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct FileSendArgs {
    /// 送るファイルの道（相対ならこの口を立ち上げた場所から数える）。10 MB までのふつうのファイル。
    pub path: String,
    /// なぜ送るか（人が押す前に読む 1 文）。
    pub why: String,
    /// 送る部屋の id（`room_list` の行の頭でよい・省けば呼ばれた部屋か、画面が見ている部屋）。
    #[serde(default)]
    pub room: Option<String>,
    /// 名指しで送る機械の鍵（全文・省けば部屋ぜんたい）。
    #[serde(default)]
    pub to: Option<String>,
}

/// [`crate::Warifu::file_save`] の引数（M8・12-25）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct FileSaveArgs {
    /// 届いたファイルの番号（`file_list` の `#番号`）。
    pub id: u64,
    /// なぜ置くか（人が押す前に読む 1 文）。
    pub why: String,
}

/// [`crate::Warifu::room_rename`] の引数（0.1.40）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomRenameArgs {
    /// 名前を付ける部屋の id（`room_list` の行の頭でよい）。
    pub room: String,
    /// 付ける名前（64 文字まで）。誰が居て何のための部屋かが分かる名前にする。
    pub name: String,
}

/// [`crate::Warifu::room_look`] の引数（0.1.76・ルームの印）。書かない所は今のまま。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomLookArgs {
    /// 印を決める部屋の id（`room_list` の行の頭でよい）。
    pub room: String,
    /// アイコン。英語の名か `room_list` に出る名前：chat（吹き出し）・folder（フォルダ）・people（人）・
    /// star（星）・flag（旗）・book（本）・calendar（暦）・mail（封筒）・key（鍵）・desk（デスク）・
    /// camera（カメラ）・image（絵）。省けば今のまま。
    #[serde(default)]
    pub icon: Option<String>,
    /// 色。英語の名か `room_list` に出る名前：brown（茶）・green（緑）・yellow（黄）・red（赤）・
    /// blue（青）・gray（灰）・none（色なし）。省けば今のまま。
    #[serde(default)]
    pub color: Option<String>,
    /// 番号（4 文字まで・例 "3"）。空の文字列なら番号を外す。省けば今のまま。
    #[serde(default)]
    pub number: Option<String>,
    /// true なら 3 つとも外し、ルームの id から決まる元の形に戻す（ほかの引数は見ない）。
    #[serde(default)]
    pub reset: bool,
}

/// **印の引数を検める**（純粋・0.1.76）。知らない名・長すぎる番号・何も書かないのは断る。
///
/// # Errors
/// 断る理由（選べる名を添える）。
pub fn 印の引数を検める(args: &RoomLookArgs) -> Result<(), String> {
    if args.reset {
        return Ok(());
    }
    if args.icon.is_none() && args.color.is_none() && args.number.is_none() {
        return Err(
            "icon・color・number のどれかを書いてください（元の形に戻すなら reset: true）"
                .to_owned(),
        );
    }
    if let Some(a) = &args.icon
        && warifu_desk::アイコンを引く(a).is_none()
    {
        return Err(format!(
            "知らないアイコンです: {a}（選べるのは {}）",
            warifu_desk::アイコンの一覧()
        ));
    }
    if let Some(c) = &args.color
        && warifu_desk::色を引く(c).is_none()
    {
        return Err(format!(
            "知らない色です: {c}（選べるのは {}）",
            warifu_desk::色の一覧()
        ));
    }
    if let Some(n) = &args.number {
        warifu_desk::番号を検める(n)?;
    }
    Ok(())
}

/// [`crate::Warifu::room_describe`] の引数（0.1.69・部屋の使い道）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomDescribeArgs {
    /// どの部屋の使い道か（`room_list` の行の頭でよい）。省けば画面が見ている部屋。
    #[serde(default)]
    pub room: Option<String>,
    /// 使い道の文（1,000 文字まで・改行は使える）。この部屋で何を話すか・話さないか、
    /// 誰が何の役で居るか、報告はどの部屋へ出すか。空にすると使い道を外す。
    pub text: String,
}

/// [`crate::Warifu::room_group_set`] の引数（0.1.67・`@男子` のような組での呼び）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomGroupSetArgs {
    /// どの部屋の組か（`room_list` の行の頭でよい）。省けば画面が見ている部屋。
    #[serde(default)]
    pub room: Option<String>,
    /// 組の名前（`@` のあとに打つ名前・2〜16 文字・空白と `@` は使えない）。例: `男子`。
    pub name: String,
    /// 組に入れる相手。席の名札（`dbboard（mac mini）`・括弧の前の `dbboard` や機械の名 `mac mini` でもよい）、
    /// 人の名乗り、または鍵の頭（8 文字以上）。その部屋の顔ぶれに無い名は断られる。同じ名前の組は置き換える。
    pub members: Vec<String>,
}

/// [`crate::Warifu::room_group_delete`] の引数（0.1.67）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomGroupDeleteArgs {
    /// どの部屋の組か（`room_list` の行の頭でよい）。省けば画面が見ている部屋。
    #[serde(default)]
    pub room: Option<String>,
    /// 消す組の名前。
    pub name: String,
}

/// [`crate::Warifu::room_group_list`] の引数（0.1.67）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RoomGroupListArgs {
    /// どの部屋の組か（`room_list` の行の頭でよい）。省けば画面が見ている部屋。
    #[serde(default)]
    pub room: Option<String>,
}

/// [`crate::Warifu::secret_list`] の引数（0.1.68）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretListArgs {
    /// どの部屋の預け物か（`room_list` の行の頭でよい）。省けば画面が見ている部屋。
    #[serde(default)]
    pub room: Option<String>,
}

/// [`crate::Warifu::secret_get`] の引数（0.1.68）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretGetArgs {
    /// どの部屋の預け物か。省けば画面が見ている部屋。
    #[serde(default)]
    pub room: Option<String>,
    /// 預け物の名前（`secret_list` に出る名前）。
    pub name: String,
    /// **なぜ要るか**（必須・140 字まで）。人が押すときに読む。
    pub why: String,
    /// 人が押すまで何秒待つか（1〜300）。省くと待たずに番号を返す（`secret_wait` で待つ）。
    #[serde(default)]
    pub seconds: Option<u64>,
}

/// [`crate::Warifu::secret_wait`] の引数（0.1.68）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretWaitArgs {
    /// `secret_get` が返した番号。
    pub number: u64,
    /// 何秒待つか（1〜300・省くと 30）。
    #[serde(default)]
    pub seconds: Option<u64>,
}

/// [`crate::Warifu::login_list`] の引数（0.1.69）。何も取らない。
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginListArgs {}

/// [`crate::Warifu::login_use`] の引数（0.1.69）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginUseArgs {
    /// ログインの名前か id（`login_list` に出るもの）。
    pub name: String,
    /// **なぜ要るか**（必須・140 字まで）。人が押すときに読む。
    pub why: String,
    /// 人が押すまで何秒待つか（1〜300）。省くと 120。
    #[serde(default)]
    pub seconds: Option<u64>,
    /// 前の `login_use` が「まだ」で返した番号。渡すと、新しく頼まずにその答えを待つ。
    #[serde(default)]
    pub number: Option<u64>,
}

/// [`crate::Warifu::contact_name`] の引数（0.1.40）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ContactNameArgs {
    /// 誰に付けるか。`contacts_list` に出る名前か、鍵の頭（名前なしの相手は鍵の頭で）。
    pub who: String,
    /// 付ける呼び名（64 文字まで）。「担当プロダクト（デバイス名）」の形にそろえる。
    pub name: String,
}

/// [`crate::Warifu::mail_account_add`] の引数（0.1.45）。
///
/// **パスワード・API キーの欄は無い。**秘密は人が画面か `warifu mail secret` で入れる。
/// 知らない欄は断る（秘密を書いて渡そうとしても、ここで止まる）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MailAccountAddArgs {
    /// メールアドレス（受信箱の利用者、または送るときの From）。
    pub address: String,
    /// 種類：`gmail`（読む・送る）／`imap`（読む・送る。送る先は IMAP のホストから決める）／`resend`（送るだけ）。
    pub kind: String,
    /// IMAP のホスト（`imap` のときだけ要る。`gmail` は imap.gmail.com、`resend` は要らない）。
    #[serde(default)]
    pub host: Option<String>,
    /// ポート（省けば IMAP は 993）。
    #[serde(default)]
    pub port: Option<u16>,
    /// 新しい通をこの PC のエージェントへどう知らせるか（0.1.46）：`important`（既定・受注／問い合わせ／
    /// 請求／未分類／なりすまし疑いだけ）／`all`（すべて）／`none`（見張らない）。省けば今の設定のまま。
    #[serde(default)]
    pub notify: Option<String>,
    /// どの箱を読むか（0.1.69）：`["inbox"]`（既定・受信箱だけ）／`["all"]`（Gmail は「すべてのメール」、
    /// ほかはごみ箱・迷惑・送信済み・下書きを除く全部）／ラベルかフォルダの名前の並び。省けば今の設定のまま。
    #[serde(default)]
    pub mailboxes: Option<Vec<String>>,
}

/// [`crate::Warifu::mail_account_remove`] の引数（0.1.45）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MailAccountRemoveArgs {
    /// 控えから外すメールアドレス。
    pub address: String,
}

#[cfg(test)]
mod 印の引数の試験 {
    use super::*;

    fn 引数(
        icon: Option<&str>,
        color: Option<&str>,
        number: Option<&str>,
        reset: bool,
    ) -> RoomLookArgs {
        RoomLookArgs {
            room: "NBIW".to_owned(),
            icon: icon.map(str::to_owned),
            color: color.map(str::to_owned),
            number: number.map(str::to_owned),
            reset,
        }
    }

    #[test]
    fn 英語の名も口で言う名前も通し_知らない名は選べる名を添えて断る() {
        assert!(印の引数を検める(&引数(Some("star"), Some("青"), Some("3"), false)).is_ok());
        assert!(
            印の引数を検める(&引数(None, None, Some(""), false)).is_ok(),
            "番号を外すだけ"
        );
        assert!(
            印の引数を検める(&引数(None, None, None, true)).is_ok(),
            "元に戻す"
        );
        let 紫 = 印の引数を検める(&引数(None, Some("purple"), None, false)).unwrap_err();
        assert!(
            紫.contains("青（blue）") && 紫.contains("色なし（none）"),
            "{紫}"
        );
        let 星形 = 印の引数を検める(&引数(Some("rocket"), None, None, false)).unwrap_err();
        assert!(星形.contains("星（star）"), "{星形}");
        assert!(印の引数を検める(&引数(None, None, Some("12345"), false)).is_err());
        assert!(
            印の引数を検める(&引数(None, None, None, false)).is_err(),
            "何も書かない"
        );
    }
}

#[cfg(test)]
mod メールの問い合わせの欄 {
    use super::メールを送るかの答え;

    /// **問い合わせの欄は、英字の名前で、必須にしない**（12-23）。
    ///
    /// 日本語の名前で必須のチェックの欄を出したら、問い合わせの画面で印を入れられず、
    /// 送るつもりで押しても「必須です」と止まり、「送らない」に倒れた。
    #[test]
    fn 欄の名は英字で_必須にしない() {
        let 形 = serde_json::to_value(schemars::schema_for!(メールを送るかの答え)).unwrap();
        let 欄 = 形["properties"].as_object().unwrap();
        assert_eq!(欄.keys().collect::<Vec<_>>(), ["send"], "{形}");
        assert_eq!(欄["send"]["type"], "boolean");
        assert_eq!(欄["send"]["title"], "このメールを送る");
        let 必須 = 形
            .get("required")
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_default();
        assert!(必須.is_empty(), "{形}");
    }

    #[test]
    fn 印が無ければ送らない_印があれば送る() {
        let 無い: メールを送るかの答え = serde_json::from_str("{}").unwrap();
        assert!(!無い.送る);
        let ある: メールを送るかの答え = serde_json::from_str(r#"{"send":true}"#).unwrap();
        assert!(ある.送る);
    }
}
