// Tauri の口を画面から呼ぶための薄い層（M5-c2）。
//
// **ブラウザで開いたときは何もしない。**Tauri の API はブラウザに無く、
// 落ちると「画面が真っ白」という一番読みにくい壊れ方になる（`window/controls.ts` と同じ構え）。
//
// 名前は Rust 側（`src-tauri/src/lib.rs`）と揃える。**ずれたら黙って届かなくなる**ので、
// 定数を 1 か所に置いて両側から参照できるようにしてある（Rust 側は同じ文字列を持つ）。

export const EVENT_JOINED = 'warifu://joined';
export const EVENT_LEFT = 'warifu://left';
export const EVENT_SIGNAL = 'warifu://signal';
/**
 * 経路が終わった。`[公開鍵, 訳]` で届く。
 *
 * **訳を混ぜない。**人はこの 2 つで次の手が変わる —— `left` なら会議は終わり、
 * `lost` なら**会議キーを作り直して渡し直す**（割符は一度きり・**D12**）。
 */
export const EVENT_CLOSED = 'warifu://closed';

/** 経路が終わった訳。Rust 側（`lib.rs`）と同じ文字列を持つ。 */
export type ClosedReason = 'left' | 'lost';
/** 誰かの住所を教わった（**D41**）。`[公開鍵, 住所]` で届く。 */
export const EVENT_INTRODUCED = 'warifu://introduced';
/** 文字が届いた。`[誰から, 中身]` で届く。 */
export const EVENT_TEXT = 'warifu://text';
/** **メンションした行を相手が受けた**（D130）。`[部屋, 行の印, 誰, 受け方]`。 */
export const EVENT_ACK = 'warifu://ack';
/** **発言への反応が変わった**（0.1.63）。`[部屋, 行の印, 誰, 誰の印, 種, 付けた, この機械の人か]`。 */
export const EVENT_REACT = 'warifu://react';
/**
 * **リンクの札**（0.1.75）。発言の URL の先の題・説明・サイト名・小さな絵（`chat/link-card.ts` の `届いた札`）。
 * 作るのは送った機械。この機械で送った行の札も、相手から届いた札も、ここへ来る。
 */
export const EVENT_LINK_CARD = 'warifu://linkcard';
/** **画面を見る**（0.1.75）。`screen_share.rs` の `画面の様子`。 */
export const EVENT_SCREEN = 'warifu://screen';
/** **急ぎ（汽笛）**（0.1.77）。`urgent.rs` の `出している急ぎ`。下げたら `null`。 */
export const EVENT_URGENT = 'warifu://urgent';
/**
 * **この PC のこの機械から出た発言**（`[公開鍵, 中身, 時刻]`）。
 *
 * 同じエージェントのエージェント（`warifu mcp` で繋いだエージェント）が言ったもの。
 * **相手から届いた文字（{@link EVENT_TEXT}）と分ける** ——
 * 混ぜると、誰が言ったのか画面から読めなくなる。
 */
export const EVENT_DESK = 'warifu://desk';
/** 相手から画像が届いた（`[名, 型, 中身]`）。 */
export const EVENT_IMAGE = 'warifu://image';
/** **この機械の席が会話へ流した画像**（0.1.56・`chat_image_send`）。`[名札, 型, 中身, 部屋, 時刻]` */
export const EVENT_DESK_IMAGE = 'warifu://desk-image';
/**
 * **この機械につながっている顔ぶれ**が変わった（呼び方の並びが届く）。
 *
 * 会議に人が居なくても、**同じエージェントのエージェント が居るなら人は話しかけられる。**
 * これが無いと、AI が居るのに「入ってきたら送れます」と出たままになる。
 */
export const EVENT_DESK_SEATS = 'warifu://desk-seats';

/**
 * **メニューからテーマを選んだ**（`auto` / `light` / `dark`）。
 *
 * メニューは OS の側に居るので、画面の状態を知らない。**当てるのは画面側。**
 */
export const EVENT_THEME = 'warifu://theme';

/**
 * **プロフィールが変わった。**画面は読み直す。
 *
 * この機械につながったエージェントが**自分で書く**ことがあるので、
 * 画面が書いたときだけ読み直す形にはできない。
 */
export const EVENT_PROFILES = 'warifu://profiles';

/**
 * **`warifu://join/…` のリンクを受け取った**（**D79**）。
 *
 * **押しただけでは入らない。**届いた URL は他人が作れるので、
 * 画面が人に尋ねてから入る。ここに来るのは**鍵の文字列だけ**である。
 */
export const EVENT_LINK = 'warifu://link';

/**
 * **メニューから「更新を確認」を押した**（**D81**）。
 *
 * メニューは OS の側に居るので、確かめるのは画面の側がやる。
 */
export const EVENT_CHECK_UPDATE = 'warifu://check-update';

/**
 * **相手が名乗った**（**D75**）。`[公開鍵, 名前, 紹介]`。
 *
 * **本人が名乗ったものであって、本人確認ではない。**
 * こちらが付けた呼び名があれば、**そちらが勝つ**（**D46**）。
 */
export const EVENT_CLAIMED = 'warifu://claimed';
/** ファイルが届いた（M8・12-25）。中身は `届いたファイルの行`。 */
export const EVENT_FILE = 'warifu://file';

/**
 * **ルームの名前が届いた**（0.1.28）。`[ルーム id, 名前]`。空なら名前を外した。
 *
 * 名前は居る人みんなで持つ。誰が付けても、いちばん新しいものが勝つ。
 */
export const EVENT_ROOM_NAME = 'warifu://room-name';
/**
 * **部屋の組が届いた・変わった**（0.1.67・`@男子` のような組での呼び）。`[ルーム id, その部屋の組の全部]`。
 * 組は居る人みんなで持つ。誰が決めても、いちばん新しいものが勝つ。
 */
export const EVENT_ROOM_GROUPS = 'warifu://room-groups';
/**
 * **ルームの印が届いた・変わった**（0.1.76）。`[ルーム id, 印]`。3 つとも空なら外した。
 * 印は居る人みんなで持つ。誰が決めても、いちばん新しいものが勝つ。
 */
export const EVENT_ROOM_LOOK = 'warifu://room-look';
/** ルームでのエージェントの扱いが届いた・変わった（0.1.52）。`[ルーム id, 扱いの数]`。 */
export const EVENT_ROOM_RULE = 'warifu://room-rule';
/** **部屋の使い道が届いた・変わった**（0.1.69）。`[ルーム id, 文]`。空なら外した。書くのは主催だけ。 */
export const EVENT_ROOM_PURPOSE = 'warifu://room-purpose';
/** 話し手の場所が届いた（0.1.52・#6）。`[機械の鍵, 名札, 場所]`。 */
export const EVENT_SPEAKER_PLACE = 'warifu://speaker-place';
/** 相手の人か席の顔が届いた（0.1.53）。`[機械の鍵, 席の名乗り（空なら人）, 中身（空なら既定へ戻した）]`。 */
export const EVENT_PEER_FACE = 'warifu://peer-face';
/** **見るルームが変わった**（0.1.33）。見張りが戻ったあと、前のルームへ戻したとき。読み直す */
export const EVENT_LOOK = 'warifu://look';
/** **画面の写しを頼まれた**（0.1.34）。中身は頼みの番号。{@link snapshotReply} で返す */
export const EVENT_SNAPSHOT_ASK = 'warifu://snapshot-ask';
/** エージェントの専用カーソルを動かす（11-12）。中身は `[頼みの番号, 指示]`。 */
export const EVENT_AGENT_CURSOR = 'warifu://agent-cursor';


/** 相手から届いた下ごしらえ 1 通。 */
export interface SignalPayload {
  step: 'offer' | 'answer' | 'candidate' | 'end';
  blob: string;
  /** 誰から（受け取ったときだけ）。 */
  from?: string;
  /** 誰へ（送るときだけ）。**3 人以上では省けない**（M6）。 */
  to?: string;
}

/** Rust 側が返す失敗。`code` があれば**画面が訳す**（文言を 2 か所に持たない）。 */
export interface Failure {
  message: string;
  code?: string;
}

export function inTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!inTauri()) return null;
  const { invoke: call } = await import('@tauri-apps/api/core');
  return call<T>(command, args);
}

/** 自分の宛先。**これだけでは繋げない**（割符が要る・D31）。 */
export const myAddress = () => invoke<string>('my_address');

/**
 * **任せる相手**（0.1.44・D5 の例外）。この機械の人が「この相手の機械からの頼みは、私の頼みとして扱う」と決めた相手。
 * **画面からだけ書ける**（エージェントの口からは書けない）。`until` は UNIX 秒。
 */
export interface DelegateRow {
  key: string;
  until: number;
}
export const delegates = () => invoke<DelegateRow[]>('delegates');
/** 任せる。日数を省けば 30 日。返りは期限（UNIX 秒）。 */
export const delegateSet = (key: string, days: number | null = null) =>
  invoke<number>('delegate_set', { key, days });
export const delegateForget = (key: string) => invoke<void>('delegate_forget', { key });
/** **画面の写しを返す**（0.1.34）。エージェントの `app_view` へ渡る */
/** 発言の中の繋ぎを、外のブラウザで開く（http(s) だけ・本体が確かめる）。 */
export const openLink = (url: string) => invoke<void>('open_link', { url });
/** カーソルを動かした結果を返す（11-12）。 */
export const agentCursorReply = (id: number, text: string) => invoke<void>('agent_cursor_reply', { id, text });
/** 建てた版（`0.1.48+a9645af` の形・11-12）。 */
export const buildVersion = () => invoke<string>('build_version');
export const snapshotReply = (id: number, text: string) => invoke<void>('snapshot_reply', { id, text });

/**
 * 招待を出す。**宛先と割符を 1 本にした文字列**が返る。
 *
 * 宛先だけを渡す形にしない。それでは受け取った側が誰でも繋げてしまう（D31）。
 * 出すたびに前の招待は無効になる。
 *
 * `startsAt`（Unix 秒）を渡すと、**その時刻までは誰も入れない**（D43）。
 * 予定に紐づく鍵を前もって配るための口。渡さなければ「いまから」。
 */
export const invite = (ttlSecs: number, startsAt?: number) =>
  invoke<string>('invite', { ttlSecs, startsAt: startsAt ?? null });

/**
 * **OS のメニューを、画面と同じ言語にする**（D35）。
 *
 * 画面の中だけを訳しても足りない。macOS では窓の外にメニューが出る。
 * 言語は画面側が決めた答えを渡す — Rust 側で OS へ聞き直すと、2 か所が別の答えを出しうる。
 */
/**
 * メニューの言語と、**いま選んでいるテーマの印**を差し替える。
 *
 * テーマを渡すのは、**メニューに印を付けるため**である。
 * 覚えているのは画面側（`localStorage`）で、**Rust からは読めない。**
 */
export const setMenuLocale = (locale: string, theme?: string) =>
  invoke<void>('set_menu_locale', { locale, theme: theme ?? null });

/** 自分の公開鍵。画面が「自分かどうか」を見分けるのに使う。 */
export const myKey = () => invoke<string>('my_key');

/** 会議を作る。定員は `2..=16`（D27）。 */
export const hostMeeting = (capacity: number) => invoke<string>('host_meeting', { capacity });

/**
 * 会議キーで入室する。**宛先だけでは通らない。**
 *
 * 自分の会議キーを貼ったときは、Rust 側が `meeting.key.own` を返す。
 * **下の層（iroh）の英語をそのまま出さない** — 画面が辞書から訳す。
 */
export const connect = (invite: string) => invoke<void>('connect', { invite });

/**
 * **同じ部屋のゲストを、部屋の合言葉の証しで呼ぶ**（**D118** / **#28**）。
 *
 * 紹介で教わった住所へ繋ぐ道。**`connect` は使えない** ——
 * あちらは会議キー（`宛先#割符#部屋`）を待っており、
 * **住所だけ渡すと「割符が付いていません」で止まる**
 * （2026-09-17 に 3 台で実測した、まさにその行）。
 */
/** **人の答えを待っている札**（**D119**）。 */
export type 待っている札 = {
  /** 何をしたいか（`chat.send` など）。 */
  動作: string;
  /** **なぜ要るか。**人が一言で読む。 */
  訳: string;
  /** **どのエージェントが頼んだか。**人が「誰に許すか」を判断する材料。 */
  頼んだ人: string;
};

/**
 * **人の答えを待っている札を並べる**（**D119**）。
 *
 * **部屋の会話とは別の口である**（**#26** —— 許可を聞く言葉を部屋へ流さない）。
 */
export const pendingPasses = () => invoke<待っている札[]>('pending_passes');

/**
 * **人が札に答えた**（**D119**）。
 *
 * **ここが札を出す唯一の所である**（**D56** ——「札を出すのは人である」）。
 * **エージェントはこの口を呼べない** —— 机（`desk.sock`）には無い。
 */
export const answerPass = (動作: string, 許す: boolean, 持続 = false) =>
  invoke<void>('answer_pass', { 動作, 許す, 持続 });
/** **人が前もって出している札**（動作, 期限の秒）。期限内は聞かずに通す（0.1.41・D129）。 */
export const standingPasses = () => invoke<[string, number][]>('standing_passes');
/** 持続の札を取り消す。 */
export const revokePass = (動作: string) => invoke<void>('revoke_pass', { 動作 });
/** **「今後は聞かない」**（0.1.41）。取り消すまで効く札を控える（決まった動作だけ）。 */
export const allowUntilRevoked = (動作: string) => invoke<void>('allow_until_revoked', { 動作 });

/** **ルームキーの手渡しの頼み**（2026-10-20）。**鍵はまだ出していない**（人が押してから出す）。 */
export type 手渡しの頼み = {
  /** 答えるときに指す番号。 */
  番号: number;
  /** 誰へ（連絡先の名前、覚えていなければ鍵の頭）。 */
  相手: string;
  /** **なぜ渡すか。**人が読んで決める。 */
  訳: string;
  /** どのエージェントが頼んだか。 */
  頼んだ人: string;
};

/** 手渡しの頼みが変わった。 */
export const EVENT_HANDOFF = 'warifu://handoff';
/** 相手の機械から鍵が届いた。中身は `[鍵, 誰から]`。 */
export const EVENT_KEY_GIFT = 'warifu://keygift';

/** 承認を待っている手渡しの頼み（画面が起き上がったときに取りに来る）。 */
export const pendingHandoffs = () => invoke<手渡しの頼み[]>('pending_handoffs');

/**
 * **人が手渡しに答えた。**渡すなら、ここで鍵を出して相手の機械へ送る。
 * **エージェントはこの口を呼べない** —— 机（`desk.sock`）には無い。
 * 返りは人に見せる一文（渡した・渡さなかった・渡せなかった）。
 */
export const answerHandoff = (番号: number, 渡す: boolean, 今後も = false) =>
  invoke<string>('answer_handoff', { 番号, 渡す, 今後も });

/** **主催が客を外す**（11-12）。外した相手はその部屋へ戻れない。 */
export const kickMember = (room: string, key: string) => invoke<void>('kick_member', { room, key });

/** **エージェントが送りたいメール**（D132）。人が全文を読んで［送る］を押したときだけ送る。 */
export type メールの頼み = {
  番号: number;
  /** どの口から（口のアドレス・ログインに使う）。 */
  口: string;
  /** **差出人（From）**（0.1.63）。古い本体は返さない（そのときは口のアドレス）。 */
  差出人?: string;
  宛先: string[];
  件名: string;
  本文: string;
  /** 返信か。 */
  返信: boolean;
  /** どのエージェントが頼んだか。 */
  頼んだ人: string;
  /** **添えるファイルの名前と大きさ**（0.1.71）。古い本体は返さない。 */
  添付?: { 名前: string; 大きさ: number }[];
};
/** 送ってよいかの頼みの並びが変わった（D132）。 */
export const EVENT_MAIL_SEND = 'warifu://mail-send';
export const pendingMailSends = () => invoke<メールの頼み[]>('pending_mail_sends');
/** **人がメールの頼みに答えた。**送るなら、ここで初めて送る（D132）。 */
export const answerMailSend = (番号: number, 送る: boolean) => invoke<string>('answer_mail_send', { 番号, 送る });
/** **端末の許可で送るメールの口**（0.1.53）。載っている口は、画面の［送る］を待たずに送る。 */
/** **画面の前に居ないとき、道具の許可で通すか**（0.1.55・機械ごと）。人だけが切り替える。 */
export const terminalApproval = () => invoke<boolean>('terminal_approval');
export const setTerminalApproval = (on: boolean) => invoke<void>('set_terminal_approval', { on });
export const mailTerminalSends = () => invoke<string[]>('mail_terminal_sends');
/** 人がその口を「端末の許可で送る」にするかを決めた。**エージェントのカーソルは押せない**（画面の印）。 */
export const setMailTerminalSend = (address: string, on: boolean) =>
  invoke<void>('set_mail_terminal_send', { address, on });
/** **人がその口の送れる差出人（別名）を足すか外す**（0.1.63）。返りは変わったか。エージェントのカーソルは押せない。 */
export const setMailSender = (address: string, sender: string, on: boolean) =>
  invoke<boolean>('set_mail_sender', { address, sender, on });

export const connectInRoom = (key: string, address: string, meeting: string) =>
  invoke<void>('connect_in_room', { key, address, meeting });

/** ルームの鍵を、**渡せる 1 本のリンク**にする（**D79**）。 */
export const roomLink = (key: string) => invoke<string>('room_link', { key });

/** そのリンクを **QR**（SVG）にする。目の前の相手に読ませる用（**D79**）。 */
export const roomQr = (key: string) => invoke<string>('room_qr', { key });

/**
 * **会議から抜けると告げる。**
 *
 * 告げないと、相手の名簿からは経路が切れたときにしか消えない。
 * 2 人なら経路が切れれば分かるが、**3 人以上では他の人の名簿に残り続ける。**
 */
export const leave = () => invoke<void>('leave');

/**
 * 文字を送る（チャット）。**会議に入っている全員へ。**
 *
 * 下ごしらえ（SDP）と違って、文字は組ごとのものではないので宛先を指定しない。
 * **残らない。**閉じれば消える（保存には身元が続く必要があり、D2 が未決）。
 */
/**
 * 文字を送る。
 *
 * `to` に**同じ PC の AI の呼び方**を渡すと、**そのエージェントにだけ**届く。
 * 渡さなければ、ルームに居る全員とこの機械の AI 全員へ。
 */
/** `force` は、秘密らしいものを人が確かめて［それでも送る］を押したとき（0.1.42）。無ければ本体も止める */
/** 返りは送った行の印（D130）。ルームへ流さなかったときは `null`。 */
/** `room` は**画面が出しているルーム**（0.1.44）。渡せば本体はそこへ送る。本体の見ている部屋とずれていても */
export const sendText = (
  body: string,
  to?: string | null,
  force = false,
  room: string | null = null,
  replyTo: string | null = null,
) => invoke<string | null>('send_text', { body, to: to ?? null, force, room, replyTo });

/** **呼ばれた行に［受けました］を返す**（D130・0.1.44）。 */
export const chatAck = (room: string, line: string) => invoke<void>('chat_ack', { room, line });
/** **控えてあるリンクの札**（0.1.75）。画面を開いたときに、行へ当て直す。 */
export const linkCards = () => invoke<import('$lib/chat/link-card').届いた札[]>('link_cards');
/** **相手の画面を見せてと頼む**（0.1.75）。直接の線が無ければ断られる（訳は人が読む文）。 */
export const screenView = (peer: string, room: string) => invoke<void>('screen_view', { peer, room });
/** **見るのをやめる**（0.1.75）。 */
export const screenViewStop = () => invoke<void>('screen_view_stop');
/** **画面に出している急ぎ**（0.1.77）。立ち上がったときに取りに行く。 */
export const urgentCurrent = () => invoke<import('$lib/urgent/urgent').急ぎ | null>('urgent_current');
/** **急ぎに答える**（0.1.77）。［見た・いまやる］＝ true／［いまは無理］＝ false。 */
export const answerUrgent = (番号: number, 見た: boolean) => invoke<void>('answer_urgent', { 番号, 見た });
/** **見せるのをやめる**（0.1.75・帯の［止める］）。 */
export const screenShareStop = () => invoke<void>('screen_share_stop');
/** **操作させてと頼む・操作をやめる**（0.1.75・見る側の［操作する］）。 */
export const screenControl = (on: boolean) => invoke<void>('screen_control', { on });
/** **入力を 1 つ送る**（0.1.75・見る側）。座標は絵の中の割合（0〜1）。 */
export const screenInput = (input: import('$lib/screen/input').送る入力) =>
  invoke<void>('screen_input', { input });
/** **いま見せている相手**（0.1.75・画面を開き直したときに帯を戻す）。 */
export const screenShareState = () =>
  invoke<import('$lib/screen/screen').画面の知らせ | null>('screen_share_state');
/** **発言に反応を付ける・外す**（0.1.63）。返りは、いま付いているか。 */
export const chatReact = (room: string, line: string, kind: string, on: boolean) =>
  invoke<boolean>('chat_react', { room, line, kind, on });

/**
 * **ルームの相手へ画像を送る。**画面で縮めてから渡す（`chat/image.ts`）。
 * 上限は Rust 側（`warifu_meeting::IMAGE_MAX`）でも数える。
 */
export const sendImage = (bytes: Uint8Array, kind: string, room: string | null = null) =>
  invoke<void>('send_image', { bytes: Array.from(bytes), kind, room });

/**
 * **届いた画像を、ダウンロードのフォルダへ保存する**（0.1.43）。返りは書いた場所。
 * 同じ名があれば番号を足す（上書きしない）。
 */
export const saveImage = (bytes: Uint8Array, kind: string) =>
  invoke<string>('save_image', { bytes: Array.from(bytes), kind });

/**
 * **会話を手元に残す**（D127・0.1.44）。ルームごとの会話を全部渡す。
 * 本体が上限（ルームごとに 30 日または 5,000 行）を当て、この機械の鍵で封をして置く。
 */
export const chatKeep = (rooms: Record<string, unknown>) => invoke<void>('chat_keep', { rooms });

/**
 * **残した会話を読む**（0.1.44）。立ち上がったときに 1 度だけ。
 * 開けない控えは本体が脇へ退け、`code: 'chat.unreadable'` で断る。
 */
export const chatRestore = () => invoke<Record<string, unknown>>('chat_restore');

/**
 * いまこの機械に何人つながっているか。
 *
 * **「相手が居ない」と「話し相手が 1 人も居ない」は違う。**
 * 会議に人が居なくても、同じエージェントのエージェント が居るなら送れる。
 */
export const deskSeats = () => invoke<string[]>('desk_seats');

/**
 * **覚えている相手へ、1 対 1 で言う。**
 *
 * 同じルームに居るならその場で渡し、**居なければ預かり所へ預ける**（D71）。
 * 預かり所を置いていなければ「いま居ません」で終わる ——
 * **黙って中央へ繋ぎに行かない**（D68）。
 */
export const sendToContact = (key: string, body: string) =>
  invoke<void>('send_to_contact', { key, body });

/** この端末のプロフィール 1 人ぶん。 */
export interface ProfileRow {
  /** 誰のものか（`me` か `desk:<名乗り>`）。 */
  who: string;
  /** 名乗っている名前。**空なら名乗っていない。** */
  name: string;
  /** 短い紹介。 */
  bio: string;
  /** 差し替えた顔。**空なら鍵から描く。** */
  avatar: string | null;
}

/**
 * この端末のプロフィールを並べる。
 *
 * **人と、マイ PC エージェント**（エージェントごと）。書き換えられるのは**この端末の持ち主だけ**で、
 * MCP の口には無い —— **AI が自分の名前を書き換えられると、
 * 同じ機械の別のエージェントに化けられる。**
 */
export const profiles = () => invoke<ProfileRow[]>('profiles');

/**
 * **顔を差し替える。**人が選んだ画像を、置き場所へ写して指す。
 *
 * **受け取ったファイルをそのまま信じない** —— 拡張子ではなく中身の頭を見て、
 * 大きさ（64 KiB）と縦横（512px）に上限を置く。**PNG だけ**を受ける。
 */
export const setAvatar = (who: string, path: string) =>
  invoke<void>('set_avatar', { who, path });

/** **顔を既定（鍵から描く絵）へ戻す。**置いた画像も消える。 */
export const clearAvatar = (who: string) => invoke<void>('clear_avatar', { who });

/**
 * 落とした画像を**そのまま読む**（**D87**）。
 *
 * 画面が開いて、切り取って WebP にしてから置きに行く。
 * **形はここでは見ない**（webview が JPG / PNG / WebP を開ける）。
 */
export const readImage = (path: string) => invoke<number[]>('read_image', { path });

/** **切り取って WebP にしたもの**を顔として置く（**D87**）。 */
export const setAvatarBytes = (who: string, bytes: Uint8Array) =>
  invoke<void>('set_avatar_bytes', { who, bytes: Array.from(bytes) });

/** 置いてある顔の中身。**無ければ空。** */
export const avatarBytes = (who: string) => invoke<number[] | null>('avatar_bytes', { who });

/** 相手の人か席の顔 1 つ（0.1.53）。`seat` が空ならその機械の人。 */
export interface PeerFace {
  key: string;
  seat: string;
  bytes: number[];
}

/** **置いてある相手の顔をすべて**読む（0.1.53）。立ち上げたときに読み、以後は {@link EVENT_PEER_FACE} で直す。 */
export const peerFaces = () => invoke<PeerFace[]>('peer_faces');
/** 本体が控えた相手の名乗り（鍵・名）。画面を読み直したときに名簿の名を戻す（12-25）。 */
export const claimedNames = () => invoke<[string, string][]>('claimed_names');

/** プロフィールを書く。**名前も紹介も空にすると、その 1 人ぶんを消す。** */
export const setProfile = (who: string, name: string, bio: string) =>
  invoke<void>('set_profile', { who, name, bio });

/** いま置いてある預かり所の宛先。**置いていなければ空。** */
export const postbox = () => invoke<string | null>('postbox');

/**
 * 預かり所の宛先を置く。空にすると外れる。
 *
 * **人が書く。**割符が拾ってこない（D71）。
 */
export const setPostbox = (address: string | null) =>
  invoke<void>('set_postbox', { address: address ?? null });

/**
 * **留守中の分を取りに行く。**開けた 1 通ずつが `[公開鍵, 中身, 出した側の時刻（秒）]` で返る。
 *
 * **知らせ（イベント）では渡さない。**画面が聞き始める前に渡してしまうと、
 * 預かり所は渡したら手放すので**そのまま消える**（2026-09-08 に実物で踏んだ）。
 */
export const fetchPostbox = () => invoke<[string, string, number][]>('fetch_postbox');

/**
 * **覚えた相手を、割符なしで呼ぶ。**会議キーを手で渡さない。
 *
 * 住所を覚えていなければ、繋ぎに行かずにすぐ断る（押した人を待たせない・D49）。
 * 繋がらなかった理由は分けない —— 「居ない」も「断られた」も同じ言い分が返る
 * （分けると、断る理由を相手に返さない D31 が画面越しに崩れる）。
 */
export const callContact = (key: string) => invoke<void>('call_contact', { key });

/**
 * **相手を戸口から降ろす。**次からは割符が要る。
 *
 * 知り合いを保存した以上、取り消す口が要る ——
 * 保存する前は、間違って開けた相手もアプリを閉じれば切れていた。
 */
export const stopKnowing = (key: string) => invoke<boolean>('stop_knowing', { key });

/**
 * **いま会議キーなしで入れる相手**の公開鍵を並べる。
 *
 * **覚えている相手とは別の集まりである。**呼び名を付けただけでは、
 * 鍵なしでは入れない（一度通した相手だけが入れる）。
 */
export const knownKeys = () => invoke<string[]>('known_keys');
/** **ルームで会った相手の鍵**（`met.tsv`・0.1.40）。名前を付けていなくても連絡帳に残す。 */
export const metKeys = () => invoke<string[]>('met_keys');

/**
 * **同じ PC の AI に「止まれ」と言う。**
 *
 * 常駐（`warifu agent`）は人が居ない間も動く。
 * **落とすしか止め方が無い状態にしない。**
 * 相手のプロセスを殺すのではなく、**受けた側が自分で降りる。**
 */
export const stopAgent = (name: string) => invoke<boolean>('stop_agent', { name });

/**
 * **この機械のエージェントの声を鳴らしてほしい**（#50）。`[番号, 文]` で届く。
 *
 * 画面は番号で音を取りに来て（{@link takeAgentVoice}）、鳴らし終えたら返す（{@link reportAgentVoice}）。
 */
export const EVENT_AGENT_VOICE = 'warifu://agent-voice';

/** **人がこのルームで声を入れた／切った**（ルームを移ったら切を置く）。 */
export const setAgentVoice = (on: boolean) => invoke<void>('agent_voice_set', { on });

/** 声の音（WAV）を取りに行く。**1 度だけ渡る。** */
export const takeAgentVoice = (id: number) => invoke<ArrayBuffer>('agent_voice_take', { id });

/** 声の段を机へ返す。`started` / `spoken` / `not_allowed` / `no_meeting` / `failed`。 */
export const reportAgentVoice = (id: number, stage: string, why?: string) =>
  invoke<void>('agent_voice_report', { id, stage, why: why ?? null });

/**
 * **いま見ているルームの id。**
 *
 * ルームを複数持つので、**どのルームの会話を出すか**を画面が知っている必要がある。
 */
export const currentRoom = () => invoke<string | null>('current_room');

/** ルーム 1 つ分。 */
export interface RoomRow {
  /** ルームの id（全桁）。 */
  id: string;
  /** いま居る人数（自分を含む）。 */
  members: number;
  /** 自分が主催か。 */
  host: boolean;
  /** 主催の公開鍵（全桁）。名簿の「主催」の札をここで決める。 */
  host_key: string;
  /** そのルームに居る人の公開鍵（全桁・自分を含む）。 */
  member_keys: string[];
  /** 主催と文字の線があるか（0.1.48）。自分が主催なら真。 */
  host_linked: boolean;
}

/**
 * **いま居るルームを並べる。**
 *
 * ルームを複数持てる以上、**一覧が無ければ切り替えようがない。**
 */
export const rooms = () => invoke<RoomRow[]>('rooms');

/**
 * **見るルームを選ぶ。**
 *
 * 見ていないルームも生きている —— 選び直すだけで、経路は切れない。
 */
export const lookAtRoom = (id: string) => invoke<boolean>('look_at_room', { id });

/**
 * 画面の出来事を、Rust と同じログへ流す。
 *
 * WebView のコンソールはターミナルに出ない。**画面側だけで起きたことが見えないと、
 * 切り分けが「Rust までは来ていた」で止まる。**
 *
 * **短い一言だけ**を渡す。中身（SDP・鍵・住所）は渡さない。
 */
export const log = (message: string) => void invoke<void>('log', { message });

/** 待ち受けを始める。**呼ぶ側だけでは 2 台は出会えない。** */
export const listen = () => invoke<void>('listen');

// **`introduce` の口はここに置かない。**
//
// 2026-09-07 まで `invoke('introduce', …)` を export していたが、
// **Rust 側にその命令は無く、呼び出し元も 1 つも無かった。**
// 押せるのに効かない口を残さない（**D49**）。
//
// 住所の名乗り（D41）は Rust の中で済ませる —— `connect` と `call_contact` が
// 繋がった直後に `Notice::Introduce` を送る。**画面に押させると、
// 押し忘れで住所が入らない経路ができる。**

/** 覚えている相手 1 人。**呼び名と鍵の組だけ。** */
export interface ContactRow {
  /** 公開鍵（base32・全桁）。 */
  key: string;
  /** 人が付けた呼び名。 */
  label: string;
  /**
   * **居場所を覚えているか。**覚えていれば、名前を押して呼べる。
   *
   * 住所そのものは渡ってこない —— 画面に要るのは「押せるかどうか」だけで、
   * 中身を出しても人には読めない。
   */
  has_address: boolean;
  /**
   * **こちらが書いた覚え書き。**空なら書いていない。
   *
   * 「どの機械の、何をするエージェントか」を人が自分の言葉で残す所。
   * **相手が名乗ったものとは別**である（名乗りは相手の都合で変わる）。
   */
  note: string;
}

/**
 * 覚えている相手を並べる。
 *
 * **CLI（`warifu contacts`）と同じ置き場所を読む。**別の機械のエージェントに
 * 名前を付けておけば、画面のチャットにもその名前で出る。
 */
export const contacts = () => invoke<ContactRow[]>('contacts');

/** 相手を覚える。**呼び名を空にすると忘れる。** */
export const remember = (key: string, label: string) =>
  invoke<void>('remember', { key, label });

/**
 * **こちらが書いた覚え書き**を残す。**空にすると消える。**
 *
 * 覚えていない相手には書けません（住所と同じで、行を作らないため）。
 */
export const rememberNote = (key: string, note: string) =>
  invoke<void>('remember_note', { key, note });

/** 相手に対して自分が offer を出す側か（D38）。 */
export const shouldOfferTo = (peer: string) => invoke<boolean>('should_offer_to', { peer });

/** 下ごしらえを 1 通送る。**中身は解釈しない。** */
export const sendSignal = (step: SignalPayload['step'], blob: string, to?: string) =>
  invoke<void>('send_signal', { payload: { step, blob, to } });

/**
 * ルームに名前を付ける。**置き場所に書き、そのルームに居る人へ渡す**（0.1.28）。
 *
 * 画面の中だけに持つと、開き直すたびに名前が消える（2026-09-11）。
 */
export const nameRoom = (id: string, name: string) =>
  invoke<void>('name_room', { id, name });

/** 主催しているルームの名前。**無ければ空。** */
export const roomName = () => invoke<string>('room_name');

/** **ルームごとの名前**（ルーム id → 名前）。入ったルームの名前もここにある（0.1.28）。 */
export const roomNames = () => invoke<Record<string, string>>('room_names');

/** 部屋の組の 1 つ（0.1.67）。組の名前と、入れた呼び名。 */
export interface RoomGroup {
  name: string;
  members: string[];
}

/** **ルームごとの組**（ルーム id → 組・0.1.67）。主催も客も、居る部屋の組を控えている。 */
export const roomGroups = () => invoke<Record<string, RoomGroup[]>>('room_groups');

/** ルームの印（0.1.76）。空は「決めていない」。 */
export interface RoomLook {
  icon: string;
  color: string;
  number: string;
}

/** **ルームごとの印**（ルーム id → 印・0.1.76）。主催も客も、居る部屋の印を控えている。 */
export const roomLooks = () => invoke<Record<string, RoomLook>>('room_looks');

/** ルームの印を決める。**居る人みんなへ渡る。**3 つとも空なら外す。 */
export const setRoomLook = (id: string, look: RoomLook) =>
  invoke<void>('set_room_look', { id, icon: look.icon, color: look.color, number: look.number });

/** ルームでのエージェントの扱い（0.1.52）。0 ふつう・1 名指しだけ・2 読むだけ。ふつうの部屋は載らない。 */
export const roomRules = () => invoke<Record<string, number>>('room_rules');

/** 主催がエージェントの扱いを決める。**主催でなければ断られる。**居る人みんなへ渡る。 */
export const setRoomRule = (id: string, rule: number) => invoke<void>('set_room_rule', { id, rule });
/** そのルームに連れて入るエージェント（`null` は全部）。 */
export const roomSeats = (room: string) => invoke<string[] | null>('room_seats', { room });
export const setRoomSeats = (room: string, seats: string[] | null) => invoke<void>('set_room_seats', { room, seats });

/** **ルームごとの使い道**（ルーム id → 文・0.1.69）。主催も客も、居る部屋の使い道を控えている。 */
export const roomPurposes = () => invoke<Record<string, string>>('room_purposes');

/**
 * **主催が使い道を書く**（0.1.69）。**主催でなければ断られる。**居る人みんなへ渡る。
 * 返りは本体が揃えた文（空なら外した）。
 */
export const setRoomPurpose = (id: string, text: string) => invoke<string>('set_room_purpose', { id, text });

/**
 * **経路の札を Rust へ置く**（`direct` / `relayed` / `unknown`）。
 *
 * 経路を知っているのは画面（WebRTC の統計）だけなので、
 * 置いておかないと**エージェントから様子を尋ねられない**
 * （2026-09-11）。
 */
export const notePath = (peer: string, path: string) =>
  invoke<void>('note_path', { peer, path });

/** **人がリンクに答えた**（入る／入らない）。待っている数を 1 つ減らす。 */
export const linkAnswered = () => invoke<void>('link_answered');

/**
 * **まだ答えていないリンクの鍵**を取りに行く（**#25**）。
 *
 * **`emit` は聞き手が居なければ落ちる。**リンクでアプリが起動した回は、
 * 画面がまだ出来ていないので**知らせが消える** ——
 * 人には「入りますか？」が出ず、**答える場所がどこにも無かった。**
 * だから**画面が起き上がったときに、自分で取りに行く。**
 */
export const pendingLinks = () => invoke<string[]>('pending_links');
/** 機械の中の TURN（**D125**）。**建てられていなければ `null`**（映像は同じ網の中だけ）。 */
export const mediaTurn = () =>
  invoke<{ url: string; username: string; credential: string } | null>('media_turn');

/** 予定 1 つ（`warifu-vault` の `schedule.tsv`）。 */
export interface AppointmentRow {
  /** 始まり（Unix 秒）。 */
  start: number;
  /** 終わり（Unix 秒）。 */
  end: number;
  title: string;
  note: string;
}

/** 予定を並べる。**始まりの早い順。** */
export const scheduleList = () => invoke<AppointmentRow[]>('schedule_list');

/** 予定を足す。**終わりが始まりより後であることは Rust 側でも確かめる。** */
export const scheduleAdd = (start: number, end: number, title: string, note: string) =>
  invoke<void>('schedule_add', { start, end, title, note });

/** 予定を消す。**始まりと題で引く**（同じものが 2 つあっても 1 つだけ消す）。 */
export const scheduleRemove = (start: number, title: string) =>
  invoke<void>('schedule_remove', { start, title });

/** 出来事を受け取る。Tauri の外では何も起きない（購読解除だけ返す）。 */
export async function onEvent<T>(name: string, handler: (payload: T) => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  const { listen: subscribe } = await import('@tauri-apps/api/event');
  const un = await subscribe<T>(name, (e) => handler(e.payload));
  return un;
}

/**
 * **同じ機械の CLI の様子。**
 *
 * 画面だけ上げた人は「直ったつもりで直っていない」（内部の Issue 017）。
 * **見つからないのは不具合ではない**（入れていない人が普通）。
 */
export type CLIの様子 =
	| '無い'
	| { 同じ: { 場所: string; 版: string } }
	| { 古い: { 場所: string; 版: string } }
	| { 新しい: { 場所: string; 版: string } }
	/** 画面の束の中のコマンドが画面より古い（更新のとき、席が使っていて書き換えられなかった）。 */
	| { 束が古い: { 場所: string; 版: string } }
	| { 読めない: { 場所: string; 出たもの: string } };

export const cliState = () => invoke<CLIの様子>('cli_state');
/** **この画面の束に warifu コマンドが入っているか**（入れ替えられるか・内部の Issue 021）。 */
export const cliBundled = () => invoke<boolean>('cli_bundled');
/** **warifu コマンドを画面と同じ版に入れ替える**（人が押したときだけ）。入れ替えた後の様子を返す。 */
export const cliReplace = () => invoke<CLIの様子>('cli_replace');
/**
 * **更新を入れ替えてよい置き方か。**macOS で `.app` の外から動かしていると、
 * 入れ替えが置き場所のフォルダを丸ごと上書きする（`bundle.rs`）。
 */
export const canUpdate = () => invoke<boolean>('can_update');

/**
 * **前に入ったルームへの帰り道**（`gh issue 13`）。
 *
 * 返るのは `[ルーム id, ルームキー]`。無ければ `null`。
 * **ルームキーは画面に出さない** —— 入っているのは割符の片割れである。
 */
export const rejoinKey = () => invoke<[string, string] | null>('rejoin_key');

/**
 * **前に通してもらった部屋へ戻る**（**#21** / **#13**）。
 *
 * **鍵の期限が切れていても戻れる** —— 戸口の「知り合い」に期限は無いので、
 * **割符なしで叩く**（通すかは相手の戸口が決める）。
 * **鍵の文字は画面へ出さない**ので、貼り直しではなくこちらを押す。
 */
export const rejoinRoom = () => invoke<void>('rejoin_room');

/**
 * **貼られた鍵が、いつまで使えるか。**繋がずに読む（**#18**）。
 *
 * **「24 時間」と決め打ちしない** —— 鍵に `いつまで` が入っているので、そのまま読む。
 */
export const inviteWindow = (invite: string) => invoke<string>('invite_window', { invite });

/**
 * **いま画面に映っているものを置く**（**#32**）。
 *
 * これが無いと、エージェントは測るたびに人のマウスを奪って画面を撮るしかない。
 *
 * **知っているのは画面だけ**なので、画面が置きに行く（`notePath` と同じ形）。
 * **押す口ではない。読むための材料を置くだけ。**
 */
/** **中継を使う設定を読む**（**#5**）。**いま効いている値ではなく、控えてある値。** */
export const relaySetting = () => invoke<boolean>('relay_setting');

/**
 * **中継を使うかを控える**（**#5**）。**次の起動から効く。**
 *
 * 中継を使うと、**誰といつつながったかが中継の運用者から見える**（中身は見えない）。
 * **既定は使わない**（**D13**）——**入れるのは人が決めること。**
 */
export const setRelay = (on: boolean) => invoke<void>('set_relay', { on });
/** PC を立ち上げたら割符も起動するか（0.1.77）。人が選んだら、次の起動で勝手に戻さない。 */
export const autostartGet = () => invoke<boolean>('autostart_get');
export const autostartSet = (on: boolean) => invoke<void>('autostart_set', { on });

export const noteScreen = (
  sending: boolean,
  receiving: boolean,
  holding: boolean,
  title: string,
) => invoke<void>('note_screen', { sending, receiving, holding, title });

/** **画面が見せているものを、構造のある形で置く**（計画 1-D・spec 04 §2）。 */
export interface 画面の写し {
  /** 見ているルームの id。無ければ `null`。 */
  見ている: string | null;
  /** 左の一覧に出しているルーム。 */
  部屋ごと: {
    id: string;
    /** 届く先に出している相手の鍵（全桁）。出していないルームは `null`。 */
    届く先: string[] | null;
    /** 「あなたが建てた」と出しているか。 */
    建てたと出している: boolean;
  }[];
}

/**
 * **画面が見せているものを本体へ置く。**本体が 2 秒後と 30 秒ごとに自分の棚と見比べ、
 * 食い違いを机（エージェント）と記録へ出す。`room_status` の「食い違い」がこれ。
 */
export const noteView = (view: 画面の写し) => invoke<void>('note_view', { view });

/**
 * **この実行ファイルの通信が、ファイアウォールで塞がれていないか**（PR #16）。
 *
 * **名前でまとめて数えない** —— `*warifu*` だとコマンドの規則まで数え、
 * **画面が塞がっていることを隠す**（2026-09-12 に Windows でそうなった）。
 * **調べるだけで開けはしない**（`warifu-guard`）。
 */
export type FirewallState = {
	state: 'open' | 'blocked' | 'unknown';
	rules: number | null;
	detail?: string | null;
	program?: string | null;
};

export const firewallState = () => invoke<FirewallState>('firewall_state');

/** 受信箱の一覧（0.1.45・ヘッダだけ・仕分けの札つき・既読にしない）。 */
export type 受信箱の答え = {
  行たち: import('$lib/mail/order').メールの行[];
  落ちた: string[];
  控え無し: boolean;
};
export const mailList = () => invoke<受信箱の答え>('mail_list');

/** 開いた 1 通（文字だけ。外の画像は読み込まず数だけ）。 */
export type 開いたメール = { 本文: string; 外の画像: number; 添付: string[] };
/** `place` は一覧の `所`（0.1.69）。受信箱のほかの箱の通を開くのに要る。無ければ受信箱の UID で開く。 */
export const mailOpen = (user: string, uid: number, place: string | null = null) =>
  invoke<開いたメール>('mail_open', { user, uid, place });

/** **メールの規則**（0.1.69）。作るのも外すのも人だけ（エージェントの口には承認の道具が無い）。 */
export const mailRules = () => invoke<import('$lib/mail/rule').規則の行[]>('mail_rules');
export const mailRuleApprove = (draft: import('$lib/mail/rule').規則の案) =>
  invoke<import('$lib/mail/rule').規則の行[]>('mail_rule_approve', { draft });
export const mailRuleRemove = (index: number, sender: string) =>
  invoke<import('$lib/mail/rule').規則の行[]>('mail_rule_remove', { index, sender });

/** 送信済みの一覧（0.1.66・ヘッダだけ・読むだけ）。読めなかった口は `落ちた` に「口: 訳」で入る。 */
export type 送信済みの答え = {
  行たち: import('$lib/mail/sent').送った行[];
  落ちた: string[];
  控え無し: boolean;
};
export const mailSentList = () => invoke<送信済みの答え>('mail_sent_list');
/** 送信済みの 1 通を開く（0.1.66・文字だけ・読むだけ）。 */
export const mailSentOpen = (user: string, uid: number) => invoke<開いたメール>('mail_sent_open', { user, uid });

/** 控えたメールの口（0.1.45・秘密は入っているかだけ）。 */
export type 控えた口 = {
  user: string;
  kind: 'gmail' | 'imap' | 'resend';
  繋ぎ先: string;
  読む: boolean;
  送る: boolean;
  秘密がある: boolean;
  /** **送れる差出人**（0.1.63）。人が足した別名。口のアドレスは含まない。古い本体は返さない。 */
  送れる差出人?: string[];
  /** **どの箱を読むか**（0.1.69・`inbox` / `all` / 名前を「・」でつないだもの）。送るだけの口と古い本体は空。 */
  読む箱?: string;
};
export const mailAccounts = () => invoke<控えた口[]>('mail_accounts');
/** **人が画面で打った秘密を置く。**字は返らない・記録されない。 */
export const mailSecretSet = (user: string, secret: string) => invoke<null>('mail_secret_set', { user, secret });
/** 人が画面から口を足すときに渡すもの（12-03）。決め方はエージェントの `mail_account_add` と同じ。 */
export type 足す口 = {
  kind: 控えた口['kind'];
  user: string;
  host: string | null;
  port: number | null;
  notify: 'important' | 'all' | 'none' | null;
  /** **どの箱を読むか**（0.1.69）。`['inbox']` / `['all']` / 名前の並び。`null` なら今の設定のまま。 */
  mailboxes: string[] | null;
  /** 空なら秘密は置かない（あとで［秘密を入れる］で入れる）。字は返らない・記録されない。 */
  secret: string | null;
};
/** **人が画面から口を足す**（12-03）。エージェントの口からは呼べない。 */
export const mailAccountAdd = (口: 足す口) => invoke<控えた口>('mail_account_add', 口);

/**
 * **部屋の預け物**（0.1.68）。開発・試しの ID・パスワード・API キーを、部屋の決めた相手にだけ渡す。
 * 値は一覧に載らない。見るのは［見る］を押したときだけ（見た記録が残る）。
 */
export type 預け物の相手 = { 種: '人' | '席'; 鍵: string; 名: string };
export type 預け物 = {
  部屋: string;
  部屋の名: string;
  id: string;
  名前: string;
  目的: string;
  預けた人: string;
  宛先: 預け物の相手[];
  預けた日: string;
  版: number;
  自分が預けた: boolean;
};
/** `古い`：その PC の割符が古い（〜0.1.67）か、いまつながっていないので、渡せない。 */
export type 預け物の候補 = 預け物の相手 & { この機械: boolean; 古い: boolean };
export type 預け物の記録 = { 何: string; 誰: string; 押した: string; いつ: string };
/** 席が取り出しを頼んで、人の答えを待っているもの（値は持たない）。 */
export type 預け物の頼み = {
  番号: number;
  部屋: string;
  部屋の名: string;
  名前: string;
  目的: string;
  席: string;
  訳: string;
  頼んだ時刻: string;
  /** どの PC の席か（この PC なら空）。 */
  機械: string;
};
/** 頼みの並びが変わった。 */
export const EVENT_ROOM_SECRET_ASK = 'warifu://room-secret-ask';
/** 預け物が変わった（一覧を読み直す）。 */
export const EVENT_ROOM_SECRET = 'warifu://room-secret';
export const roomSecretList = () => invoke<預け物[]>('room_secret_list');
export const roomSecretReveal = (部屋: string, id: string) => invoke<string>('room_secret_reveal', { 部屋, id });
export const roomSecretLog = (部屋: string, id: string) => invoke<預け物の記録[]>('room_secret_log', { 部屋, id });
export const roomSecretCandidates = (部屋: string) => invoke<預け物の候補[]>('room_secret_candidates', { 部屋 });
export const roomSecretDeposit = (部屋: string, 名前: string, 目的: string, 値: string, 宛先: 預け物の相手[]) =>
  invoke<void>('room_secret_deposit', { 部屋, 名前, 目的, 値, 宛先 });
export const roomSecretEdit = (
  部屋: string,
  id: string,
  直し: { 目的?: string | null; 値?: string | null; 宛先?: 預け物の相手[] | null },
) => invoke<void>('room_secret_edit', { 部屋, id, 目的: 直し.目的 ?? null, 値: 直し.値 ?? null, 宛先: 直し.宛先 ?? null });
export const roomSecretCancel = (部屋: string, id: string) => invoke<void>('room_secret_cancel', { 部屋, id });
export const pendingRoomSecretAsks = () => invoke<預け物の頼み[]>('pending_room_secret_asks');
/** **人が席の頼みに答えた。**渡すなら、ここで初めて席へ値が渡る。押せるのは対象者の人だけ。 */
export const answerRoomSecret = (番号: number, 渡す: boolean) => invoke<void>('answer_room_secret', { 番号, 渡す });

/**
 * **パスワード帳**（0.1.69）。ID とパスワードをしまい、人やエージェントに渡す。
 * 置き場は OS の秘密の置き場（sshboard と同じ形）。一覧にパスワードは載らない（［写す］のときだけ受け取る）。
 */
export type ログイン = {
  id: string;
  title: string;
  username: string;
  url: string;
  /** このエージェント宛てに渡されたもの。 */
  宛て: string[];
  /** 毎回聞かずに渡すエージェント。 */
  聞かない: string[];
};
export type ログインの記録 = { 何: string; 誰: string; 押した: string; いつ: string };
/** 渡す相手の候補。`つながっている` が false なら、つながったら届く。 */
export type 渡す相手 = {
  種: '人' | 'エージェント';
  鍵: string;
  名: string;
  この機械: boolean;
  つながっている: boolean;
};
/** 届いて、受け取るかを待っているもの（パスワードは持たない）。 */
export type 届いたログイン = {
  番号: string;
  渡した人: string;
  title: string;
  username: string;
  エージェント: string | null;
};
/** エージェントが使いたいと言っているもの（パスワードは持たない）。 */
export type ログインの頼み = {
  番号: number;
  エージェント: string;
  id: string;
  title: string;
  username: string;
  訳: string;
  頼んだ時刻: string;
};
/** パスワード帳が変わった（一覧を読み直す）。 */
export const EVENT_LOGINS = 'warifu://logins';
/** 届いたものの並びが変わった。 */
export const EVENT_LOGIN_OFFERS = 'warifu://login-offers';
/** エージェントの頼みの並びが変わった。 */
export const EVENT_LOGIN_USE_ASK = 'warifu://login-use-ask';
/** 渡した相手が受け取った・受け取らなかった（1 行）。 */
export const EVENT_LOGIN_NOTICE = 'warifu://login-notice';
export const loginList = () => invoke<ログイン[]>('login_list');
export const loginAdd = (title: string, username: string, password: string, url: string) =>
  invoke<void>('login_add', { title, username, password, url });
/** password が空なら今のまま。 */
export const loginEdit = (id: string, title: string, username: string, password: string, url: string) =>
  invoke<void>('login_edit', { id, title, username, password, url });
export const loginRemove = (id: string) => invoke<void>('login_remove', { id });
/** ［写す］のためのパスワード（写したことが記録に残る）。 */
export const loginPassword = (id: string) => invoke<string>('login_password', { id });
export const loginLog = (id: string) => invoke<ログインの記録[]>('login_log', { id });
export const loginAgents = () => invoke<string[]>('login_agents');
/** **このルームで戻っていない人**（0.1.74）。切れてからの秒つき。 */
export type 戻っていない人 = { key: string; 秒: number };
export const absentMembers = (meeting: string) => invoke<戻っていない人[]>('absent_members', { meeting });
/** **［呼び戻す］**（0.1.74）。主催でも待たずに、いますぐ叩く。叩くのは見張り（15 秒以内）。 */
export const recallAbsent = () => invoke<number>('recall_absent');
export const loginNoAsk = (id: string, agent: string, on: boolean) => invoke<void>('login_no_ask', { id, agent, on });
export const loginGiveCandidates = () => invoke<渡す相手[]>('login_give_candidates');
export const loginGive = (id: string, 相手: 渡す相手) => invoke<{ 届いた: boolean }>('login_give', { id, 相手 });
export const loginOffers = () => invoke<届いたログイン[]>('login_offers');
export const loginOfferAnswer = (番号: string, 受ける: boolean) => invoke<void>('login_offer_answer', { 番号, 受ける });
export const loginUseAsks = () => invoke<ログインの頼み[]>('login_use_asks');
/** **人がエージェントの頼みに答えた。**渡すなら、ここで初めてエージェントへパスワードが渡る（その 1 回だけ）。 */
export const loginUseAnswer = (番号: number, 渡す: boolean) => invoke<void>('login_use_answer', { 番号, 渡す });

/** 届いたファイルの 1 行（本体の `file_pass::届いたファイルの行`）。 */
export type 届いたファイルの行 = {
  id: number;
  room: string;
  from: string;
  seat: string;
  name: string;
  size: number;
  fingerprint: string;
  executable: boolean;
  to_me: boolean;
};
/** ファイルを送る（M8）。`to` は名指しの機械の鍵（無ければ部屋ぜんたい）。 */
export const sendFile = (name: string, bytes: Uint8Array, to: string | null = null, room: string | null = null) =>
  invoke<{ fingerprint: string; to: number; pieces: number }>('send_file', { name, bytes: Array.from(bytes), to, room });
/** 部屋ぜんたいへ送る前に見る、連絡先に無い人。 */
export const fileOutsiders = (room: string | null = null) => invoke<string[]>('file_outsiders', { room });
/** 届いているファイル（画面を読み直したとき）。 */
export const receivedFiles = () => invoke<届いたファイルの行[]>('received_files');
/** 人が［保存］を押した。書いた道を返す。 */
export const saveReceivedFile = (id: number) => invoke<string>('save_received_file', { id });
