<script lang="ts">
  import { 閉じ込める } from '$lib/ui/trap';
  import { 空いていれば当たる } from '$lib/ui/idle-focus';
  import { 話し手の場所, 場所を控える } from '$lib/chat/speaker-place.svelte';
  import { 相手の顔の鍵 } from '$lib/chat/peer-face';
  import { tick, untrack } from 'svelte';
  // 会議の画面（M5）。**判断はここに置かない** — 規則は lib 側の純ロジックが持つ。
  //
  // 画面の文言は**すべて辞書から取る**（D35）。ここに日本語を直接書かない。
  import TitleBar from '$lib/window/TitleBar.svelte';
  import Roster, { type Member } from '$lib/meeting/Roster.svelte';
  import RoomPurpose from '$lib/room/RoomPurpose.svelte';
  import LinkBadge from '$lib/link/LinkBadge.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Divider from '$lib/ui/Divider.svelte';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import { resolveLocale, type Locale } from '$lib/i18n/locales';
  import { DEFAULT_CAPACITY, 主催の札を付ける, 相手を入れる } from '$lib/meeting/roster';
  import type { LinkPath } from '$lib/link/path';
  import type { 待っている札, 手渡しの頼み } from '$lib/bridge';
  import {
    入退室の知らせ,
    話の記録,
    送ってよい,
    いま時刻,
    type 会話行,
    type 出来事,
  } from '$lib/meeting/announce';
  import {
    支度の口を出す as 支度を出すか,
    鍵の口の置き方,
    画面の状態を決める,
    映像を出すか,
    届く先がある as 送れるか,
    抜けたら畳む,
    つながりの言い方,
  } from '$lib/meeting/stage';
  import PaneRail from '$lib/shell/PaneRail.svelte';
  import MailPane from '$lib/mail/MailPane.svelte';
  import { メールの映り } from '$lib/mail/seen.svelte';
  import { 差出人を見せる } from '$lib/mail/sender';
  import { 大きさを言う } from '$lib/mail/size';
  import { 既定の面, 押した後の面, 会話が見えているか, type 面 as 面の型 } from '$lib/shell/panes';
  import ContactsPane from '$lib/contacts/ContactsPane.svelte';
  import CropDialog from '$lib/contacts/CropDialog.svelte';
  import { この機械の印, ルームのid, 名前の無いルームの呼び方, type 行 as 連絡帳の行 } from '$lib/contacts/list';
  import { 届いた印を読む, 送る形, 見える印, 重ねる, 覚えを読む, type ルームの印, type 印たち, type 見える形 } from '$lib/contacts/room-look';
  import { CLIの知らせ } from '$lib/update/cli';
  import { 溜める, 取り出す, 忘れる, type 溜め } from '$lib/webrtc/pending';
  import { 戻る口を出すか } from '$lib/contacts/rejoin';
  import { 宛先を据え置くか } from '$lib/chat/keep';
  import {
    中継の候補が無いと言うか,
    画面なしで入っているか,
    経路が付かないと言うか,
    黙っている秒,
  } from '$lib/link/blocked';
  import { 初めの入退の面, type 入退の面 } from '$lib/shell/並び';
  import { ふさがりの直し方 } from '$lib/link/fix';
  import { ふさがりの言い方 } from '$lib/link/firewall';
  import { 拾うリンク } from '$lib/link/invite';
  import { 切れた知らせの文, 戻ったら消すか, type 切れた知らせ } from '$lib/link/lost';
  import { 機械の中のTURNを覚える, 機械の中のTURNがあるか } from '$lib/webrtc/media';
  import type { 口の種類 } from '$lib/contacts/actions';
  import ChatPanel from '$lib/chat/ChatPanel.svelte';
  import Reach from '$lib/chat/Reach.svelte';
  import Participants from '$lib/chat/Participants.svelte';
  import ScreenShare from '$lib/screen/ScreenShare.svelte';
  import UrgentOverlay from '$lib/urgent/UrgentOverlay.svelte';
  import { 参加者を並べる } from '$lib/chat/participants';
  import { 出すか, 記録に足す, 閉じる, 閉じたから外す, type 知らせの行 } from '$lib/ui/notices';
  import { 画面の写しを書く } from '$lib/chat/snapshot';
  import { カーソルを作る, type 指示 } from '$lib/agent/cursor';
  import { 通話を置く } from '$lib/webrtc/shelf';
  import { 届く先の顔を並べる, 届く先を並べる, 宛先を決める, 見ているルームの相手だけ, ルームに居る相手 } from '$lib/chat/reach';
  import { 画像を縮める } from '$lib/chat/image';
  import { エージェントの名札 } from '$lib/contacts/seat';
  import { getVersion } from '@tauri-apps/api/app';
  import { 入れ替える, 確かめる, 立て直す } from '$lib/update/check';
  import { 進み具合, type 新しい版 } from '$lib/update/notice';
  import { 当てる色, 覚える鍵, 読み取る, type テーマ } from '$lib/window/theme';
  import {
    そのルームの会話,
    人のルーム,
    この機械とルームへ足す,
    エージェントへ足す,
    この機械のルーム,
    見るルーム,
    押し直しか,
    行の未読を数える部屋,
    足す as 会話に足す,
    入退室を書く部屋,
    持つ数まで刈る,
    type ルームの会話,
  } from '$lib/chat/rooms';
  import { どう送るか, 留守中の行 } from '$lib/chat/postbox';
  import { 受けたことにする, 受けたを足す, 返事で受けたことにする } from '$lib/chat/ack';
  import { 反応を当てる } from '$lib/chat/react';
  import { 札の形, 札を当てる, 当たる行があるか, type 届いた札 } from '$lib/chat/link-card';
  import { 宛先の見出し } from '$lib/chat/destination';
  import { 残す形, 戻す, 送った時刻の欄 } from '$lib/chat/history';
  import { 映像を始めてよいか } from '$lib/meeting/stage-one';
  import {
    未読の数,
    見た印を置く,
    戻した分を見たことにする,
    type 見た印 as 見た印の型,
  } from '$lib/chat/unread';
  import {
    いま進んでいる,
    これから,
    終わったもの,
    時刻にする,
    日にする,
    秒にする,
    長さの分,
  } from '$lib/schedule/schedule';
  import { 届きを見る, 打てない訳 } from '$lib/chat/delivery';
  import { 出す名, 呼び名 } from '$lib/meeting/names';
  import { 動作の言葉 } from '$lib/pass/action';
  import PassDialog from '$lib/pass/PassDialog.svelte';
  import LoginsPane from '$lib/logins/LoginsPane.svelte';
  import LoginDialogs from '$lib/logins/LoginDialogs.svelte';
  import { 秘密を言う } from '$lib/chat/secret';
  import { エージェントの名を言い換える, 受けた人の名 } from '$lib/chat/name';
  import { 渡してあるか, 足す as 鍵を足す, type 出した鍵 } from '$lib/meeting/handout';
  import { 呼ぶ名 } from '$lib/contacts/claimed';
  import { 入室の音, 退室の音, 鳴らす } from '$lib/meeting/chime';
  import {
    describeMediaFailure,
    nextAttempt,
    sendModeFor,
    送るものを言う,
    type SendMode,
  } from '$lib/webrtc/media';
  import {
    DEFAULT_PREFS,
    constraintsFor,
    readBackgroundImage,
    readStored,
    toOptions,
    writeBackgroundImage,
    writeStored,
    機器が無いと言うか,
    機器をどうするか,
    機器を放すまでの秒,
    type DeviceOptions,
    type Prefs,
  } from '$lib/webrtc/devices';
  import {
    BLUR_STRENGTHS,
    effectiveMode,
    videoPlan,
    type BackgroundMode,
    type BlurStrength,
  } from '$lib/webrtc/background';
  import {
    hideBackground,
    prepareBackgroundImage,
    type HiddenVideo,
  } from '$lib/webrtc/backgroundPipeline';
  import { Call } from '$lib/webrtc/session';
  import {
    初めの同意,
    同意を置く,
    いま入っているか,
    ルームが変わったら,
    声をどうするか,
    type 声の同意,
  } from '$lib/meeting/agentVoice';
  import { 声の場を作る, 声を鳴らす } from '$lib/webrtc/agentVoicePlayer';
  import {
    type ClosedReason,
    EVENT_CLOSED,
    EVENT_INTRODUCED,
    EVENT_JOINED,
    EVENT_LEFT,
    EVENT_SIGNAL,
    EVENT_TEXT,
    EVENT_ACK,
    chatAck,
    EVENT_REACT,
    chatReact,
    EVENT_LINK_CARD,
    linkCards,
    EVENT_DESK,
    EVENT_IMAGE,
    EVENT_FILE,
    EVENT_DESK_SEATS,
    EVENT_DESK_IMAGE,
    EVENT_THEME,
    EVENT_LINK,
    EVENT_HANDOFF,
    EVENT_KEY_GIFT,
    EVENT_CHECK_UPDATE,
    EVENT_AGENT_VOICE,
    setAgentVoice,
    takeAgentVoice,
    reportAgentVoice,
    roomLink,
    answerPass,
    terminalApproval,
    setTerminalApproval,
    standingPasses,
    revokePass,
    allowUntilRevoked,
    answerHandoff,
    pendingHandoffs,
    EVENT_MAIL_SEND,
    pendingMailSends,
    answerMailSend,
    EVENT_ROOM_SECRET_ASK,
    pendingRoomSecretAsks,
    answerRoomSecret,
    type 預け物の頼み,
    EVENT_LOGIN_OFFERS,
    EVENT_LOGIN_USE_ASK,
    EVENT_LOGIN_NOTICE,
    loginOffers,
    loginOfferAnswer,
    loginUseAsks,
    loginUseAnswer,
    loginNoAsk,
    absentMembers,
    recallAbsent,
    type 戻っていない人,
    type 届いたログイン,
    type ログインの頼み,
    kickMember,
    type メールの頼み,
    linkAnswered,
    pendingLinks,
    mediaTurn,
    pendingPasses,
    nameRoom,
    notePath,
    noteScreen,
    noteView,
    relaySetting,
    setRelay,
    autostartGet,
    autostartSet,
    roomNames,
    roomGroups,
    EVENT_ROOM_GROUPS,
    type RoomGroup,
    roomLooks,
    setRoomLook,
    EVENT_ROOM_LOOK,
    type RoomLook,
    roomRules,
    setRoomRule,
    roomSeats,
    setRoomSeats,
    EVENT_ROOM_RULE,
    roomPurposes,
    setRoomPurpose,
    EVENT_ROOM_PURPOSE,
    EVENT_SPEAKER_PLACE,
    EVENT_PEER_FACE,
    peerFaces,
    claimedNames,
    EVENT_ROOM_NAME,
    EVENT_LOOK,
    EVENT_SNAPSHOT_ASK,
    snapshotReply,
    buildVersion,
    EVENT_AGENT_CURSOR,
    agentCursorReply,
    scheduleAdd,
    scheduleList,
    scheduleRemove,
    roomQr,
    EVENT_PROFILES,
    EVENT_CLAIMED,
    deskSeats,
    connect,
    connectInRoom,
    contacts,
    callContact,
    stopKnowing,
    knownKeys,
    metKeys,
    stopAgent,
    currentRoom,
    myAddress,
    delegates,
    delegateSet,
    delegateForget,
    rooms as ルームを読む,
    lookAtRoom,
    type RoomRow,
    type ContactRow,
    hostMeeting,
    inTauri,
    invite,
    leave,
    listen,
    log,
    myKey,
    onEvent,
    remember,
    sendText,
    sendImage,
    sendFile,
    fileOutsiders,
    saveReceivedFile,
    type 届いたファイルの行,
    saveImage,
    chatKeep,
    chatRestore,
    sendToContact,
    postbox,
    cliState,
    cliBundled,
    cliReplace,
    canUpdate,
    firewallState,
    rejoinKey,
    rejoinRoom,
    inviteWindow,
    setPostbox,
    profiles,
    setProfile,
    rememberNote,
    setAvatarBytes,
    readImage,
    clearAvatar,
    avatarBytes,
    type ProfileRow,
    fetchPostbox,
    setMenuLocale,
    shouldOfferTo,
    type SignalPayload,
  } from '$lib/bridge';

  const locale: Locale = resolveLocale(
    typeof navigator === 'undefined' ? [] : [...navigator.languages],
  );
  const t = (key: MessageKey) => MESSAGES[locale][key];

  /** 出した鍵 1 本ぶん（**D84**）。**渡す口ごと**に持つ。 */

  /**
   * **出した鍵ぜんぶ**（**D84**・2026-09-10）。
   * 鍵は 1 本＝1 人なので、10 人呼ぶには 10 本要る。
   *
   * **1 本ずつ上書きしていた。**前の鍵は生きているのに画面から消えるので、
   * **写す前にもう 1 本出すと、前の鍵は二度と取り出せなかった。**
   * 出した本数ぶん並べて持つ。
   */
  let 鍵たち = $state<出した鍵[]>([]);
  /** **何人ぶん出すか。**CLI の `--keys` と同じことを画面でもできるようにする。 */
  let 何人ぶん = $state(1);
  /** どの鍵の何を写したか（`0:鍵` / `0:リンク`）。押した手応えを出すため。 */
  let 写した印 = $state('');

  /**
   * **いちばん新しい鍵。**画面の状態（会議前／待っている）の判定はこれを見る。
   *
   * 1 本でも出していれば「待っている」である。
   */
  const meetingKey = $derived(鍵たち.at(-1)?.鍵 ?? '');
  /** いま動いている版。**「最新です」と言うときに添える。** */
  let 版 = $state('');

  /**
   * **見つかった更新**（**D81**）。無ければ `null`。
   *
   * **黙って入れ替えない。**何が変わるかを見せてから、人が押す。
   */
  let 更新 = $state<新しい版 | null>(null);
  /** 更新の口の様子（確認中・落とし中・済んだ）。 */
  let 更新の様子 = $state<'休み' | '確認中' | '落とし中' | '済んだ'>('休み');
  /** 落とした割合。**分からなければ `null`**（総量を教えてこない置き場所がある）。 */
  let 落とし割合 = $state<number | null>(null);

  /**
   * **受け取ったリンクの鍵**（**D79**）。**入るかどうかはまだ決まっていない。**
   *
   * 届いた URL は他人が作れる。**押しただけでルームへ入る作りにしない。**
   */
  let 誘われた鍵 = $state('');
  /**
   * **その鍵がいつまで使えるか**（**#18**・2026-09-18）。
   *
   * 「入らない」を押したあとどうなるかが、画面から分からなかった（2026-09-15）。
   *
   * **断っても割符は減らない**（戸口は使った割符を控えていない）。
   * **それが分からないと、人は断れない** ——「永遠に入れなくなるかも」と思うからである。
   * **断る自由が無いのと同じ**なので、**押す前に言う。**
   */
  let 誘いの期限 = $state<string | null>(null);

  /**
   * **人の答えを待っている札**（**D119**）。
   *
   * **部屋の会話とは別の所に出す** —— 2026-09-15、
   * 「許可が必要です」が**部屋の発言として**届いていた（**#26**）。
   * **聞く口と流す口を分ける。**
   */
  let 待っている札たち = $state<待っている札[]>([]);
  /**
   * **ルームキーの手渡しの頼み**（2026-10-20）。人が［渡す］を押すまで鍵は出さない。
   * 札の帯と同じ所に、同じ形で出す。
   */
  let 手渡しの頼みたち = $state<手渡しの頼み[]>([]);
  /** **エージェントが送りたいメール**（D132）。人が全文を読んで押すまで送らない */
  let メールの頼みたち = $state<メールの頼み[]>([]);
  /** **席が預け物を取り出したい**（0.1.68）。押せるのは対象者の人だけ。押すまで値は席へ渡らない */
  let 預け物の頼みたち = $state<預け物の頼み[]>([]);
  /** **パスワード帳に届いたもの**（0.1.69）。受け取るかは人が決める。パスワードは画面に出さない */
  let 届いたログインたち = $state<届いたログイン[]>([]);
  /** **エージェントがパスワード帳のログインを使いたい**（0.1.69）。押すまでパスワードは渡らない */
  let ログインの頼みたち = $state<ログインの頼み[]>([]);
  /**
   * **鍵を手渡してきた相手**（2026-10-20）。リンクで誘われたときは `null`。
   * 誰から届いたかで、尋ね方を変える（リンクは誰でも作れるが、こちらは線の相手から来た）。
   */
  let 誘いの送り主 = $state<string | null>(null);
  let received = $state('');
  /** 会議キーの有効期間。既定 10 分。**長く置くほど、渡した先が分からなくなる** */
  /**
   * 会議キーの既定の有効期間（秒）。**24 時間。**CLI と揃えてある。
   *
   * **もとは 600 秒（10 分）だった。短すぎた**（2026-09-07）。
   * 席を離れたり他の作業をしている間に切れて、出し直す手間が掛かっていた。
   *
   * **守っているのは期限ではなく割符そのもの** —— 1 本 = 1 人（D12）で、
   * 一度使われたらその本人しか戻れない（D44）。
   * **短い窓が要るのは予定に紐づく会議（D43）だけで、既定ではない。**
   */
  const KEY_TTL_SECS = 60 * 60 * 24;

  let prefs = $state<Prefs>(DEFAULT_PREFS);
  let devices = $state<DeviceOptions>({ cameras: [], microphones: [] });
  let localStream: MediaStream | null = $state(null);
  /** 背景に敷く画像（data URL）。**この機械の中にだけ置く**（D126）。 */
  let 背景の画像 = $state<string | null>(null);
  /** 選んだ画像を整えている間（読み込みに時間がかかっても「選んでいません」と言わない）。 */
  let 背景の画像を整えている = $state(false);
  /** 背景を隠す模型を読んでいる間（その間は自分の枠が空なので、そう言う）。 */
  let 背景を準備している = $state(false);
  /** **背景を隠せなかったので、カメラを送っていない**（素のカメラへ落とさない・D126）。 */
  let 背景を隠せない = $state(false);
  /** いま背景を隠している流れ（隠し方を変えるとき、掴み直さずに済ませる）。 */
  let 隠している: HiddenVideo | null = null;
  let 背景の画像の口: HTMLInputElement | undefined = $state();
  /** いま何を送れる状態か（**機器が無くても入れる**）。 */
  let sendMode = $state<SendMode>('none');
  /** 支度を一度でも試したか。**まだなら「受け取るだけ」と言わない。** */
  let 支度した = $state(false);
  /** 出した「経路が切れました／退室しました」と、その相手（戻ってきたら消すため）。 */
  let 出した切れた知らせ: 切れた知らせ | null = null;
  /** **カメラ・マイクの許可を待っている間**（その間は機器の一覧が空なので、「無い」と言わない）。 */
  let 許可を待っている = $state(false);
  /**
   * **ビデオ会議を使うか**（**グループチャットと分ける**・2026-09-10）。
   *
   * 仕組みは 1 つ（ルームは映像も文字も同じ経路で運ぶ）。違うのは
   * **人が何をしに来たか**である ——
   * グループチャットは文字だけ、ビデオ会議は同じルームに映像と音を足す。
   *
   * **既定は文字だけ。**開いた人のカメラを、頼まれてもいないのに点けない。
   */
  let 映像を使う = $state(false);
  /**
   * **押したボタンが描き変わっても、焦点を次のボタンへ渡す**（2026-09-29 に実測）。
   * ［やめる］を押すと同じ場所が［足す］に描き変わり、焦点が外れて、
   * キーボードだけの人は Tab で探し直しになっていた。
   */
  let 映像の切り替え: HTMLButtonElement | undefined = $state();
  async function 切り替えに焦点を戻す() {
    await tick();
    映像の切り替え?.focus();
  }
  /**
   * **映像がどちらへ流れているか**（**#39**・**D113**）。
   *
   * 「つながっています」しか出していなかったので、
   * **片方だけ流れていても人に分からなかった** —— 人は「壊れている」と読んだ。
   */
  let 映像の流れ = $state({ 送っている: false, 受けている: false });


  /**
   * **いま画面に映っているものを、机へ置く**（**#32**・2026-09-18）。
   *
   * 試験で要るのは「自分の枠に映像が出ているか」「相手の枠に映像が出ているか」。
   * 机に無いと、**測るたびに人のマウスを奪って画面を撮る**ことになる。
   *
   * **知っているのは画面だけ**なので、変わるたびに置きに行く（`notePath` と同じ形）。
   * **題字は札ではなく、出ている文字そのもの**を渡す ——
   * `経路` だけでは、画面の文言と一致する保証が無いからである。
   */
  /** いま題字に出ている文字。**画面の写し（0.1.34）でも同じものを使う** */
  function いまの題字(): string {
    // **相手が居るかは、見ているルームの名簿で決める**（0.1.40）。線のある相手ぜんぶで決めると、
    // 誰も居ない部屋を見ているのに「つながっています」と出た（10-27 に mac air で実測）
    const 見ている部屋 = ルームたち.find((r) => r.id === いまのルーム);
    const 見ている部屋の人数 = 見ている部屋?.members ?? 0;
    // **主催と切れているなら、そう言う**（0.1.48）。11-10、客は主催と切れたまま、ほかの客とつながっていたので
    // 「つながっています」と出ていた。主催ごしの発言は届かないので、つながっているとは言えない
    if (見ている部屋 && !見ている部屋.host && !見ている部屋.host_linked && 見ている部屋の人数 > 1) {
      return t('meeting.status.hostLost');
    }
    // 部屋は在るが誰も居ない（起動直後の自分の部屋）なら「相手を待っています」。部屋が無いときだけ「まだ部屋に居ません」
    if (状態 !== '会議中' && 状態 !== '待っている') {
      return ルームたち.length > 0 ? t('meeting.status.waiting') : t('meeting.status.none');
    }
    return 状態 === '会議中'
      ? t(
          つながりの言い方({
            相手が居る: 見ている部屋の人数 > 1,
            受けている: 映像の流れ.受けている,
            送っている: 映像の流れ.送っている,
            掴んでいる: localStream !== null,
          }) as MessageKey,
        )
      : t('meeting.status.waiting');
  }

  /**
   * **画面が見せているものを本体へ置く**（計画 1-D・spec 04 §2・0.1.41）。
   *
   * 届く先は、名簿の欄に出している顔ぶれ（`名簿の人`）。画面が読み直しそこねて古い顔ぶれのままなら、
   * 本体が「食い違い」として机へ出す。部屋を区別しない `members` を使うと、別の部屋の相手が混ざって
   * 食い違いと誤って言った（10-29 に dev で踏んだ）。
   */
  $effect(() => {
    const 見ている部屋 = いまのルーム ?? null;
    // 届く先は、見ているルームの名簿の欄と同じ顔ぶれ（部屋を区別しない `members` だと、別の部屋の相手が混ざる）
    const 面々 = 名簿の人.map((m) => m.key).filter((k) => k !== 自分の鍵);
    const 部屋ごと = ルームたち.map((r) => ({
      id: r.id,
      届く先: r.id === 見ている部屋 ? 面々 : null,
      建てたと出している: r.host,
    }));
    void noteView({ 見ている: 見ている部屋, 部屋ごと }).catch(() => {});
  });

  $effect(() => {
    const 題字 = いまの題字();
    void noteScreen(
      映像の流れ.送っている,
      映像の流れ.受けている,
      localStream !== null,
      題字,
    ).catch(() => {});
  });

  /**
   * **ハウリングの恐れが在るか**（2026-09-17）。
   *
   * エコー除去（`AUDIO_PROCESSING`）は**自分の出力しか知らない。**
   * **同じ網に居る相手と音が往復している**とき、机の隣で鳴っている恐れがある。
   *
   * **支度のときだけ案内していた。**それでは遅い ——
   * **危なくなるのは「2 人目が音を出した時」**である。
   */
  let ハウリングの恐れ = $state(false);
  /** 危ない相手の鍵。**1 人でも居れば案内を出す。** */
  const 危ない相手 = new Set<string>();
  /**
   * 入室の最中か。
   *
   * **押した手応えが無いと、人は二度押す。**二度押すと 2 本目の経路が
   * 1 本目を置き換え、1 本目が閉じて「経路が閉じました」になる
   * （2026-09-04 に実機で踏んだ）。**押せなくするだけでなく、動いていると見せる。**
   */
  let 入室中 = $state(false);

  let members = $state<Member[]>([]);
  let notice = $state('');
  /** **もう呼びに行った相手**（`gh issue 9`・紹介の往復を止める）。 */
  const 呼びに行った = new Set<string>();
  /**
   * **通話ができる前に着いた下ごしらえ**（`gh issue 9` の後半）。
   *
   * 捨てていたので、**握手の最初の玉を落として経路が永久に `unknown`** になっていた。
   */
  const 待たせた下ごしらえ: 溜め = new Map();
  /** **ふさがりの直し方**（**D104**）。渡すものが無ければ `null`。 */
  let 直し方 = $state<string | null>(null);
  let 直し方を写した = $state(false);
  /** 同じ PC の warifu コマンドについての知らせ。**言うことが無ければ `null`。** */
  let cliの知らせ = $state<ReturnType<typeof CLIの知らせ>>(null);
  /** **この画面の束に warifu コマンドが入っているか**（入れ替えられるか・内部の Issue 021）。 */
  let cliを置ける = $state(false);
  /** 入れ替えている最中（押し所を 2 度押させない）。 */
  let cliを置いている = $state(false);
  /**
   * **上の帯の知らせを閉じられるようにする**（0.1.36）。消す口が無く、2 段取ったまま画面を狭めていた。
   * 閉じた分も、左の「知らせ」からあとで見られる（`$lib/ui/notices`）
   */
  let 知らせの記録 = $state<知らせの行[]>([]);
  let 閉じた知らせ = $state<Set<string>>(new Set());
  let 知らせを見ている = $state(false);
  /**
   * **warifu コマンドを、画面と同じ版に入れ替える**（内部の Issue 021）。**人が押したときだけ。**
   * PATH の中の実行ファイルを黙って差し替えない（baseline §13）。
   */
  async function コマンドを入れ替える() {
    if (cliを置いている) return;
    cliを置いている = true;
    try {
      const 後 = (await cliReplace()) ?? '無い';
      cliの知らせ = CLIの知らせ(後, cliを置ける);
      if (typeof 後 === 'object' && '同じ' in 後) {
        notice = format(t('cli.replaced'), { ver: 後.同じ.版, path: 後.同じ.場所 });
      }
    } catch (e) {
      notice = format(t('cli.replaceFailed'), { why: 読める(e) });
    } finally {
      cliを置いている = false;
    }
  }
  const cliの文 = $derived(
    cliの知らせ ? format(t(cliの知らせ.鍵), { ver: cliの知らせ.版, path: cliの知らせ.場所 }) : '',
  );
  /** **新しく起きた知らせは記録に足し、閉じていても帯にまた出す。** */
  function 知らせが起きた(文: string) {
    if (!文) return;
    untrack(() => {
      知らせの記録 = 記録に足す(知らせの記録, 文, いま時刻());
      閉じた知らせ = 閉じたから外す(閉じた知らせ, 文);
    });
  }
  // **出所ごとに見張る。**1 つにまとめると、片方が変わっただけで
  // もう片方の閉じた帯までまた出ていた（0.1.36 の試しで踏んだ）
  $effect(() => 知らせが起きた(notice));
  $effect(() => 知らせが起きた(cliの文));
  /** 相手ごとの通話（**M6**）。1 本しか持たないと、3 人目で前の相手が切れる。 */
  const calls = new Map<string, Call>();
  /** 相手ごとの映像と経路。名簿の並びで出す。 */
  let remotes = $state<Array<{ key: string; stream: MediaStream | null; path: LinkPath }>>([]);
  /**
   * 会議が始まっているか。
   *
   * **始まったら、会議キーの発行と入室の欄は出さない。**出したままだと、
   * 入っているのに「会議をはじめる」を押せてしまい、**二重に主催になる**
   * （2026-09-04 に実機で踏んだ）。
   */
  const 会議中 = $derived(remotes.length > 0);
  /**
   * **機器を掴んでいる間は、止める手を必ず出す**（2026-09-30・#49）。
   *
   * 相手が抜けて 1 人になると、［カメラ］［マイク］も［映像と音をやめる］も消え、
   * **カメラは部屋を写し続けたまま、止めるには窓を閉じるしかなかった。**
   */
  const 機器を持っている = $derived(映像を使う || localStream !== null);
  /**
   * この機械につながっている人数（同じ PC の AI）。
   *
   * **「相手が居ない」と「話し相手が 1 人も居ない」は違う。**
   * チャットは会議の付属ではない（2026-09-06）。
   */
  let この機械のAIたち = $state<string[]>([]);
  const この機械の人数 = $derived(この機械のAIたち.length);
  /** 見ているルームに連れて入るエージェント（`null` は全部）。名簿と届く先は、この分だけを出す */
  let 見ている部屋の連れて入る席 = $state<string[] | null>(null);
  async function 連れて入る席を読み直す(id: string | null) {
    const 読んだ = id ? await roomSeats(id) : null;
    if (id === 見ている) 見ている部屋の連れて入る席 = 読んだ;
  }
  $effect(() => {
    void 連れて入る席を読み直す(見ている ?? null);
  });
  const この部屋のAIたち = $derived(
    見ている部屋の連れて入る席 === null
      ? この機械のAIたち
      : この機械のAIたち.filter((名) => 見ている部屋の連れて入る席?.includes(名)),
  );
  /**
   * いま見ている面。**入口は連絡帳**（会議ではない）。
   *
   * **相手の操作で動かさない**（`面へ移ってよい` / D31）。移すのは人が押したときだけ。
   */
  let 面 = $state<面の型>(既定の面);
  // 右の列（会話）の幅。**人が仕切りで広げる**（会話の欄が細くて読みにくい）。
  // null は初めの幅（CSS の既定）
  let 会議の右の幅 = $state<number | null>(null);
  let 連絡帳の右の幅 = $state<number | null>(null);
  /** 連絡帳で選んでいる相手（公開鍵か、この機械の印）。 */
  let 選んだ相手 = $state<string | null>(null);
  /** **押したが、まだ会話を描き替えていない相手**（0.1.76・一覧の行だけ先に光らせる）。無ければ undefined */
  let 押した相手 = $state<string | null | undefined>(undefined);
  /** いま呼んでいる相手。**二度押しを止める。** */
  let 呼んでいる = $state<string | null>(null);
  /** 覚えている相手（住所を知っているかを含む）。 */
  let 覚えた = $state<ContactRow[]>([]);
  /** ルームで会った相手の鍵（名前を付けていない相手も連絡帳に残す・0.1.40）。 */
  let 会った = $state<string[]>([]);
  /** 自分の公開鍵。**連絡帳の「この PC」に出す。** */
  let 自分の鍵 = $state('');
  /**
   * いま選んでいるテーマ（**OS に合わせる / ライト / ダーク**）。
   *
   * **描く前に当てるのは `app.html` の頭のスクリプト。**ここが持つのは
   * 「メニューで選び直したあと」だけである。
   */
  let テーマの選び = $state<テーマ>('auto');

  /** いま会議キーなしで入れる相手。**覚えている相手とは別の集まり。** */
  let 鍵なしで入れる = $state<string[]>([]);
  /**
   * 置いてある預かり所の宛先（**D71**）。**置いていなければ空。**
   *
   * 預かり所は任意である。置かなければ、これまでどおり
   * **相手が起動している間だけ**届く（`docs/relay.md`）。
   */
  let 預かり所 = $state<string | null>(null);
  /** 預かり所の入力欄。**置いてある宛先とは別に持つ**（打ちかけを消さない） */
  let 預かり所の下書き = $state('');
  /**
   * **留守中に言葉を置いていった相手**（**D71** / **D72**）。
   *
   * 覚えていない相手からも届く。**行が無いと、開く所が無い** ——
   * 受け取っておいて出さないのは、黙って捨てるのと同じに見える。
   */
  let 留守中に届いた = $state<string[]>([]);
  /**
   * この端末のプロフィール（**人と、マイ PC エージェント**）。
   *
   * **書き換えられるのはこの端末の持ち主だけ**（`profile.rs`）。
   */
  let 名乗りたち = $state<ProfileRow[]>([]);
  /** **この端末の人が `@` で呼ばれる名前**（0.1.35・メンション）。人の名乗りだけ */
  const 自分の呼ばれる名 = $derived(
    名乗りたち.filter((p) => p.who === 'me' && p.name.trim() !== '').map((p) => p.name.trim())
  );
  /** 差し替えた顔（`who` → 画面に出せる URL）。**閉じれば消える。** */
  let この端末の顔の画 = $state<Record<string, string>>({});
  /**
   * **相手の人と席の顔**（0.1.53・`peer_face.rs`）。人は鍵、席は「鍵 ＋ 場所」で引く（`chat/peer-face.ts`）。
   * 置き場所に残っているので、立ち上げ直しても読み直せる。
   */
  let 相手の顔の画 = $state<Record<string, string>>({});
  /** 画面へ渡す顔の画。**この端末の分が勝つ**（鍵と `me` / `desk:` は重ならないが、念のため後ろに置く） */
  const 顔の画たち = $derived<Record<string, string>>({ ...相手の顔の画, ...この端末の顔の画 });
  /**
   * ルームに付けた名前（ルーム id → 名前）。**閉じれば消える。**
   *
   * ルーム id はその場限りのものなので、置き場所へ書くと
   * **使い終わった名前が溜まっていく。**
   */
  let ルームの名前たち = $state<Record<string, string>>({});
  /** **部屋の組**（0.1.67・ルーム id → 組）。`@男子` と書くと、組に入れた人と席が呼ばれる。 */
  let ルームの組たち = $state<Record<string, RoomGroup[]>>({});
  /** **ルームの印**（0.1.76・居る人みんなで同じ）。左の一覧と、まんなかの見出しに出す */
  let みんなの印 = $state<印たち>({});
  function 届いた印を置く(id: string, 行: RoomLook) {
    const 次 = { ...みんなの印 } as Record<string, ルームの印>;
    const 印 = 届いた印を読む(行);
    if (印) 次[id] = 印;
    else delete 次[id];
    みんなの印 = 次;
  }
  /** ルームでのエージェントの扱い（0.1.52・ルーム id → 0/1/2）。ふつうの部屋は載らない。 */
  let ルームの扱いたち = $state<Record<string, number>>({});
  /** **ルームごとの使い道**（0.1.69）。主催が書き、入っている人みんなで同じ文を持つ。 */
  let ルームの使い道たち = $state<Record<string, string>>({});
  /**
   * **一度でも人がルームに入ったか。**
   *
   * **チャットの行数で数えない**（2026-09-09 に実物で踏んだ）——
   * この機械のエージェントと 1 行話しただけで「待っている」になり、
   * **`ルームをつくる` が消えて、以後だれも呼べなくなっていた。**
   */
  let 人が入った = $state(false);
  /**
   * **相手が名乗ったもの**（**D75**）。公開鍵 → 名前と紹介。
   *
   * **本人確認ではない。**こちらが付けた呼び名があれば、そちらが勝つ（D46）。
   * 閉じれば消える（覚えるのは呼び名だけ —— 名乗りは相手の都合で変わる）。
   */
  let 相手の名乗り = $state<Record<string, { 名前: string; 紹介: string }>>({});

  /**
   * いま打ったものが届く先。**1 対 1 か 1 対 N かは、これを見れば分かる。**
   */
  /**
   * いまの宛先（同じ PC の AI 1 つ）。**連絡帳で AI を選んでいるときだけ決まる。**
   *
   * 決まっていれば、打ったものは**そのエージェントにだけ**届く。
   */
  const 宛先 = $derived(宛先を決める(選んだ相手, この機械のAIたち));

  /**
   * いま選んでいるエージェント（`desk:<エージェント>`）。エージェントの行でなければ `null`。
   *
   * **切れているエージェントは宛先が決まらない**ので、`送り方` はルームあてになる ——
   * それだけを見ると「ルームに誰も入っていません」と出てしまう
   * （2026-09-10 に実物で出た）。**選んでいる行を見て、エージェントの話をする。**
   */
  const 選んだエージェント = $derived(
    選んだ相手 && 選んだ相手.startsWith(この機械の印) && 選んだ相手 !== この機械の印
      ? 選んだ相手.slice(この機械の印.length)
      : null,
  );
  const 選んだエージェントがつながっているか = $derived(!!選んだエージェント && この機械のAIたち.includes(選んだエージェント));

  /**
   * 公開鍵 → 呼び名。**CLI（`warifu contacts`）と同じ置き場所を読む。**
   *
   * 鍵の頭 12 文字だけでは、人にもエージェントにも見分けが付かない ——
   * 2026-09-06 に画面のチャットで実際に困った（`67R54JO7ND6P…` が誰なのか分からない）。
   */
  let 名簿 = $state<Record<string, string>>({});

  /** 選んだ相手が、いま同じルームに居るか。 */
  const 選んだ人はルームに居る = $derived(
    // **自分自身を選んでも、ルームの会話のまま。**自分との会話は作らない
    !!選んだ相手 && (選んだ相手 === 自分の鍵 || remotes.some((r) => r.key === 選んだ相手)),
  );

  /**
   * 打ったものの行き先（`$lib/chat/postbox`）。
   *
   * **相手が居ないことと、預かり所が無いことを混ぜない。**
   * 預かり所があれば預けられるし、無ければ「いま居ません」で終わる。
   */
  const 生の送り方 = $derived(
    どう送るか({
      宛先,
      選んでいる: 選んだ相手,
      その人はルームに居る: 選んだ人はルームに居る,
      預かり所がある: !!預かり所,
    }),
  );

  /**
   * **打ちかけているあいだ、据え置いた宛先**（`lib/chat/keep.ts`）。
   *
   * 2026-09-14 に設計を検証して見つけた **privacy の穴** ——
   * 封（留守中の受け取り）で打ちかけている最中に相手がルームへ入ると、
   * 宛先が黙って `ルーム` に変わり、**送信で全員へ出てしまう。**
   *
   * **見出しで告げるだけでは防げない**（人は打っている途中に読み直さない）。
   * だから**据え置いて、据え置いたことを言い、選び直せるようにする。**
   */
  let 据え置き = $state<ReturnType<typeof どう送るか> | null>(null);
  /** 打ち込み欄に文字があるか（`ChatPanel` から教わる）。 */
  let 下書きがある = $state(false);
  const 送り方 = $derived(据え置き ?? 生の送り方);

  /**
   * **1 つ前の宛先。**
   *
   * 効果が走る時点で `生の送り方` は**もう新しい値**なので、
   * これが無いと**新しい宛先を凍らせてしまい、守れない。**
   */
  let 前の送り方: ReturnType<typeof どう送るか> | null = null;

  /** 1 つ前に見ていた部屋。**人が自分で部屋を替えたか**を見分けるのに要る（2026-10-23）。 */
  let 前の見ている: string | null = null;

  $effect(() => {
    const 新しい = 生の送り方;
    const 前 = 前の送り方;
    前の送り方 = 新しい;
    // **部屋を替えたのが人なら、据え置かない。**下書きは `ChatPanel` が部屋ごとに控える
    const 部屋を替えた = 見ている !== 前の見ている;
    前の見ている = 見ている;
    if (!前) return;
    // **読みながら書くので `untrack` が要る**（未読で踏んだ深さの尽き・2026-09-11）
    untrack(() => {
      if (据え置き) return;
      if (宛先を据え置くか({ 下書きがある, いまの送り方: 前, 新しい送り方: 新しい, 部屋を替えた })) {
        // **1 つ前の宛先を凍らせる。**打ちかけていた相手のまま留める
        据え置き = 前;
      }
    });
  });

  // **下書きが空になったら、据え置きを解く**（送った・消した）
  $effect(() => {
    if (下書きがある) return;
    untrack(() => {
      if (据え置き) 据え置き = null;
    });
  });

  /**
   * エージェントの名乗り（`alpha のエージェント`）→ そのエージェントが書いた名前。
   *
   * **識別は名乗りのまま、表示だけ名札にする**（**D77**）——
   * 名札で識別すると、名前を書き換えた瞬間に宛先が外れる。
   */
  const エージェントの名前たち = $derived(
    Object.fromEntries(
      名乗りたち
        .filter((p) => p.who.startsWith(この機械の印) && p.name)
        .map((p) => [p.who.slice(この機械の印.length), p.name]),
    ),
  );

  const 届く先 = $derived(
    送り方.種類 === '預ける'
      ? // **預ける先は 1 人。**1 対 1 がその場で分かる
        [呼び名(名簿, 送り方.key)]
      : 届く先を並べる({
          // **会話の欄と同じ引き方**（11-12）。呼び名だけで引いていたので、名乗った相手まで鍵の頭で出ていた
          会議の相手: この部屋の相手を見る().map((r) => 画面での名(r.key)),
          この機械のAIたち: この部屋のAIたち,
          宛先,
        // **会話に出る名前と揃える。**連絡帳では「かくにん係」、
        // 届く先では「kakunin のエージェント」だと、**2 人に見える**（D77）
        }).map((名) => エージェントの名札(名, エージェントの名前たち[名])),
  );
  /** 届く先の顔（`届く先` と同じ順）。**名前だけだと、誰が居るかに気づきにくい** */
  const 届く先の顔 = $derived(
    送り方.種類 === '預ける'
      ? [送り方.key]
      : 届く先の顔を並べる({
          会議の相手の鍵: この部屋の相手を見る().map((r) => r.key),
          この機械のAIたち,
          宛先,
        }),
  );

  /**
   * **いま打つと誰に届くのか**（**D107**・計画 段 A）。
   *
   * 連絡帳での対話とルームが並んでいると、**いま打つ文字がビデオ会議へ行くのか、
   * グループチャットへ行くのかが分からない**（2026-09-14）。
   *
   * **判断（`どう送るか`）は変えない。**`destination.ts` は 09-14 に書いて
   * 試験も 8 本通っていたが、**どこからも呼んでいなかった** ——
   * **書いてあるのに繋いでいなければ、人には何も変わっていない。**
   */
  const 会話の宛先 = $derived.by(() => {
    const 番 = ルームたち.findIndex((r) => r.id === 見ている);
    const 部屋 = 番 >= 0 ? ルームたち[番] : null;
    return 宛先の見出し(送り方, {
      ルーム名: 見ている ? (ルームの名前たち[見ている] ?? null) : null,
      // **人数は Rust が数えた値をそのまま使う**（画面で数え直すと食い違う）。
      // 部屋が引けないときだけ、いま繋がっている相手＋自分で代える
      人数: 部屋 ? 部屋.members : この部屋の相手を見る().length + 1,
      相手の呼び名:
        送り方.種類 === '預ける'
          ? 呼び名(名簿, 送り方.key)
          : 送り方.種類 === 'この機械'
            ? (エージェントの名前たち[送り方.宛先] ?? 送り方.宛先)
            : null,
      何番目: 番 >= 0 ? 番 + 1 : 1,
      // **左の一覧と同じ呼び方にする**（0.1.77）。一覧は「あなたのルーム」、見出しは「ルーム 1」と食い違っていた
      一覧の呼び方: 部屋
        ? 名前の無いルームの呼び方(
            部屋,
            番,
            Object.fromEntries(連絡帳の素材.覚えた.map((c) => [c.key, c.label])),
          )
        : undefined,
    });
  });

  /** 打ったものが誰かに届くか。**会議の人でも、同じエージェントのエージェント でもよい。** */
  const 届く先がある = $derived(
    // **預けられるなら、相手が起動していなくても打てる**（D71）
    送り方.種類 === '預ける' || 送れるか({ 相手: この部屋の相手を見る().length, この機械の人数 }),
  );

  /**
   * **ルームごとの会話。**混ぜない。閉じれば消える（履歴は `issues/010`）。
   *
   * 会話が 1 本しか無いと、**相手ごとの会話に見えない** ——
   * 「1 対 1 と 1 対 N がはっきりしない」（2026-09-08）の本体である。
   */
  let ルームの会話たち = $state.raw<ルームの会話>({});
  /**
   * **残した会話を読み終えたか**（0.1.44）。読み終える前に書くと、空の会話で控えを潰す。
   * 控えを読めなかった（鍵が違う等で脇へ退けた）ときも、読み終えたことにして書き始める
   */
  let 会話を戻した = $state(false);
  /** いま居るルームの id（Rust 側が持っている）。 */
  let いまのルーム = $state<string | null>(null);
  /** **画面を見る**（0.1.75）。見る窓と見せている帯 */
  let 画面の窓: ReturnType<typeof ScreenShare> | undefined = $state();
  /** **このルームで戻っていない人**（0.1.74）。30 秒ごとに読み直す */
  let 戻っていない人たち = $state<戻っていない人[]>([]);
  async function 戻っていない人を読む() {
    const 部屋 = いまのルーム;
    戻っていない人たち = 部屋 ? ((await absentMembers(部屋).catch(() => null)) ?? []) : [];
  }
  async function 戻っていない人を呼び戻す() {
    await recallAbsent().catch(() => null);
    // 叩くのは見張り（15 秒以内）。少し待ってから読み直す
    setTimeout(() => void 戻っていない人を読む(), 20_000);
  }
  $effect(() => {
    void いまのルーム;
    void 戻っていない人を読む();
    const 札 = setInterval(() => void 戻っていない人を読む(), 30_000);
    return () => clearInterval(札);
  });
  /** いま居るルームたち。**持てても見えなければ切り替えようがない。** */
  let ルームたち: RoomRow[] = $state([]);
  /**
   * **見ているルームに居る相手だけ**（0.1.33）。`remotes` には別のルームの相手も入る
   * （入ってきた相手を、どのルームの人かを見ずに足していた）。届く先・タイル・数はこちらで数える
   */
  function この部屋の相手を見る() {
    // **顔ぶれは機械が数えたものを正とする**（0.1.36）。読み込み直しても届く先を失わない
    return 見ているルームの相手だけ(
      remotes,
      ルームたち.find((r) => r.id === 見ている)?.member_keys ?? null,
      自分の鍵,
      (key) => ({ key, stream: null, path: 'unknown' as LinkPath }),
    );
  }
  /**
   * **見ているルームに相手が居るか**（会話の枠の案内に使う・0.1.36）。
   * `会議中`（`remotes`）は読み込み直すと 0 に戻り、相手が居るのに「入ってきたら送れます」と出ていた
   */
  const 部屋に相手が居る = $derived(この部屋の相手を見る().length > 0);
  /**
   * **見ているルームに誰が居るか**（まんなかの欄に並べる・0.1.38）。
   * 見出しの「（2 人）」が誰なのか、画面のどこにも無かった
   */
  /**
   * **入退室の行を、その部屋の会話に積む**（0.1.38・`入退室を書く部屋`）。
   * この機械の会話へは 1 度だけ（部屋が複数でも重ねない）
   */
  function 入退室を積む(key: string, 部屋: string | undefined, 行: 会話行) {
    const 先 = 入退室を書く部屋(ルームたち, key, 部屋, いまのルーム);
    if (先.length === 0) {
      ルームの会話たち = この機械とルームへ足す(ルームの会話たち, null, 行);
      return;
    }
    ルームの会話たち = 先.reduce(
      (会話, 行き先, i) =>
        i === 0 ? この機械とルームへ足す(会話, 行き先, 行) : 会話に足す(会話, 行き先, 行),
      ルームの会話たち,
    );
  }
  const この部屋の参加者 = $derived.by(() => {
    const 部屋 = ルームたち.find((r) => r.id === 見ている);
    if (!部屋) return [];
    return 参加者を並べる(
      部屋.member_keys,
      部屋.host_key,
      自分の鍵,
      この部屋のAIたち,
      ルームの会話たち[部屋.id] ?? [],
      話し手の場所.帳,
    );
  });
  /** **名簿の「主催」の札は、部屋の主催の鍵で付ける**（起動時の決め打ちを使わない）。 */
  const 名簿の人 = $derived.by(() => {
    // **名簿の欄も、本体が数えた見ているルームの顔ぶれで並べる**（0.1.41）。
    // 画面が入退室の出来事で数えた `members` は部屋を区別しないので、部屋が複数あると
    // 名簿は「4 / 12」・見出しは「5 人」と食い違った（10-29・Windows で人が報告）
    const 部屋 = ルームたち.find((r) => r.id === 見ている);
    if (!部屋) return 主催の札を付ける(members, null);
    const 経路 = new Map(members.map((m) => [m.key, m.path]));
    const 並び = [...部屋.member_keys].sort((a, b) => Number(b === 自分の鍵) - Number(a === 自分の鍵));
    return 並び.map((key) => ({
      key,
      me: key === 自分の鍵,
      host: key === 部屋.host_key,
      path: 経路.get(key) ?? ('unknown' as LinkPath),
    }));
  });

  /**
   * **前に入ったルームへの帰り道**（`gh issue 13`）。`[ルーム id, ルームキー]`。
   *
   * **鍵の文字は画面に出さない** —— 入っているのは割符の片割れである。
   */
  let 帰り道 = $state<[string, string] | null>(null);
  const 戻れる = $derived(
    戻る口を出すか({
      帰り道のルーム: 帰り道?.[0] ?? null,
      持っているルーム: ルームたち,
    })
  );
  let 戻っている = $state(false);

  /**
   * **いま映像と音が付いている部屋**（**D112** / **#36**）。
   *
   * カメラ付きの音声は人が居てこそなので、同時に 2 つの会議には出られない（2026-09-16）。
   *
   * **顔は 1 つ・マイクは 1 つ・目は 1 組。**——**映像の部屋は常に 1 つだけ。**
   *
   * **`stage-one.ts` は 09-16 に書いて試験も 6 本通っていたが、
   * 画面がこの値を持っていなかったので、札も規則も動いていなかった**
   * （2026-09-18 に気づいた。`destination.ts` と同じ形である）。
   */
  /** **中継を使う設定**（**#5**）。**いま効いている値ではなく、控えてある値。** */
  let 中継を使う = $state(false);
  /** **PC を立ち上げたら割符も起動するか**（0.1.77）。読めなかったら null（札を出さない）。 */
  let 自動で起動する = $state<boolean | null>(null);
  let 映像がある部屋 = $state<string | null>(null);
  /** **別の部屋へ映像を移すか**、人に尋ねている最中（**D112**）。 */
  let 映像を移すか = $state<string | null>(null);

  /**
   * 前のルームへ入り直す。**鍵はもらい直さない**（同じ割符で戻れる・D44）。
   *
   * **期限が切れていても戻る**（**#21**・2026-09-18）——
   * **通した側の記録（`known.tsv`）に期限は無いのに、通された側の鍵は 24 時間で切れる。**
   * **相手はまだ通してくれるのに、こちらのアプリが先に断っていた。**
   * 切れていれば**割符なしで叩く** —— 通すかは相手の戸口が決める。
   */
  async function 前のルームに戻る() {
    if (!帰り道 || 戻っている) return;
    戻っている = true;
    notice = '';
    try {
      await rejoinRoom();
      await ルームを読み直す();
    } catch (e) {
      notice = 読める(e);
    } finally {
      戻っている = false;
    }
  }

  const 連絡帳の素材 = $derived({
    自分: 自分の鍵,
    この機械のAIたち,
    // **立ち上げていないエージェントも並べる。**エージェントはそれぞれが 1 人であり、
    // 消えると、その 1 人ぶんの名乗りが編集できなくなる（2026-09-08）
    名乗りのあるエージェント: 名乗りたち
      .filter((p) => p.who.startsWith(この機械の印))
      .map((p) => p.who.slice(この機械の印.length)),
    ルームたち,
    映像がある部屋,
    ルームの名前: ルームの名前たち,
    // **機械が数えた顔ぶれも合わせる**（読み直すと `remotes` は空に戻る・0.1.44）
    会議の相手: ルームに居る相手(
      remotes.map((r) => r.key),
      ルームたち,
      自分の鍵,
    ),
    覚えた,
    会った,
    留守中に届いた,
  });
  /**
   * 画面に出す相手の名前。
   *
   * **こちらが付けた呼び名が最優先**（**D46**）。無ければ**本人の名乗り**、
   * それも無ければ鍵の頭。**会話の行も、連絡帳と同じ呼び方にする** ——
   * 揃っていないと、同じ人が 2 つの名前で出る（2026-09-09 に実物で見た）。
   */
  /**
   * 名簿（画面に出す名前）。**本人の名乗りも混ぜたもの。**
   *
   * **呼ぶ名の決め方を 2 か所に置かない** —— 置くと、同じ人が
   * 会話と名簿で別の名前で出る（2026-09-09 に実物で見た）。
   */
  const 画面での名簿 = $derived(
    Object.fromEntries(
      members
        .map((m) => m.key)
        .concat(Object.keys(相手の名乗り))
        .map((key) => [key, 画面での名(key)]),
    ),
  );

  /**
   * **名簿に出す名前。**自分の行も、名乗っていれば名乗りで出す（0.1.35）。
   * 鍵の頭（`6L7Q…（自分）`）だけでは、人が自分とエージェントを見分けにくかった。
   * 会話と届く先の名簿（`画面での名簿`）には足さない —— 自分の発言は「自分」で出している
   */
  const 名簿に出す名 = $derived(
    自分の鍵 && 自分の呼ばれる名[0]
      ? { ...画面での名簿, [自分の鍵]: 自分の呼ばれる名[0] }
      : 画面での名簿,
  );

  function 画面での名(key: string): string {
    const 既定 = 呼び名(名簿, key);
    // `呼び名` は覚えていなければ鍵の頭（末尾が `…`）を返す
    const 呼んでいる名 = 既定.endsWith('…') ? undefined : 既定;
    // **名乗りも無ければ「名無しさん」**（0.1.42）。鍵の頭は人には読めない
    return 呼ぶ名(呼んでいる名, 相手の名乗り[key], 呼んでいる名 ?? t('contacts.noname'));
  }

  /** いま見ているルーム。**同じ PC の AI を選んでいればこの機械のルーム。** */
  const 見ている = $derived(見るルーム(選んだ相手, いまのルーム, 選んだ人はルームに居る));
  /**
   * **見ているルームの印**（0.1.76）。会話の見出しにも、左の一覧と同じアイコン・色・番号を出す。
   * 一覧と見出しで違う形だと、「青の 3 番」と呼ばれたルームを開いても、開いた先で確かめられない
   */
  const 見ている部屋の形 = $derived<見える形 | null>(
    見ている && ルームたち.some((r) => r.id === 見ている)
      ? 見える印(重ねる(みんなの印, 覚えを読む()), 見ている)
      : null,
  );
  /** 見ている部屋の組（0.1.67・無ければ空）。 */
  const 見ている部屋の組 = $derived(見ている ? (ルームの組たち[見ている] ?? []) : []);
  /**
   * **この機械のエージェントの声を流すか**（#50）。人がルームごとに入れる。**既定は切。**
   *
   * ルームを移る・抜けると切に戻る（ほかのルームへ持ち越さない）。
   */
  let 声の入切 = $state<声の同意>(初めの同意);
  /** **いまエージェントの声を鳴らしているか**（自分の枠に印を出す）。 */
  let 声で話している = $state(false);
  /** 鳴らす場。**人が入れたとき（押したとき）に作る。** */
  let 声の場: AudioContext | null = null;
  const 声が入っている = $derived(いま入っているか(声の入切, 見ている));

  /** 人が声を入切した。**机にも伝える**（机は切なら読み上げを作りもしない）。 */
  function 声を入切する(入: boolean) {
    声の入切 = 同意を置く(見ている, 入);
    if (声の入切.入) 声の場 ??= 声の場を作る();
    void setAgentVoice(声の入切.入).catch((e: unknown) => {
      log(`声: 机へ伝えられませんでした（${String(e)}）`);
    });
  }

  // **ルームを移ったら切に戻す**（入れたルームの外で鳴らさない）
  $effect(() => {
    const 次 = ルームが変わったら(untrack(() => 声の入切), 見ている);
    if (次 !== untrack(() => 声の入切)) {
      声の入切 = 次;
      void setAgentVoice(false).catch(() => {});
    }
  });

  /**
   * **机から声が届いた**（#50）。流すかを決め、流すなら鳴らして、結果を机へ返す。
   *
   * 返さないと、エージェントの呼びは時間切れまで戻らない。
   */
  async function 声が届いた(id: number) {
    const 決め = 声をどうするか({
      同意: 声の入切,
      見ている,
      映像を使う,
      映像がある部屋,
      相手の数: calls.size,
    });
    if (決め !== 'play' || !声の場) {
      await reportAgentVoice(id, 決め === 'play' ? 'not_allowed' : 決め);
      return;
    }
    try {
      const wav = await takeAgentVoice(id);
      if (!wav) throw new Error('音を受け取れませんでした');
      await 声を鳴らす(声の場, wav, {
        重ねる: async (声) => {
          await Promise.all([...calls.values()].map((c) => c.声を重ねる(声)));
        },
        始めた: () => {
          声で話している = true;
          // 印を出したことを残す（印が見えないとき、値が立ったかを記録で切り分ける）
          log('声: 鳴らし始めました（自分の枠に印を出します）');
          void reportAgentVoice(id, 'started');
        },
      });
      await reportAgentVoice(id, 'spoken');
    } catch (e) {
      await reportAgentVoice(id, 'failed', e instanceof Error ? e.message : String(e));
    } finally {
      声で話している = false;
    }
  }
  /** 画面に出す会話。**選んだルームのものだけ。** */
  const 会話 = $derived(そのルームの会話(ルームの会話たち, 見ている));

  /**
   * どこまで見たか（**この機械の中だけ**・2026-09-11 案 A）。
   *
   * **相手へ既読は送らない。**送るには「読んだ」を相手の機械へ届ける経路が要り、
   * 相手に何も押し付けないという線（D12 / D31）に触る。
   */
  let 見た印 = $state<見た印の型>({});

  /**
   * いま見ている会話は、見たことにする（開いている間は数を出さない）。
   *
   * **読みながら書かない。**同じ state を読んで書くと更新が発散して、
   * **画面がまるごと止まる**（2026-09-11 に実物で踏んだ ——
   * 連絡先もルームも空のまま出ていた）。`untrack` で読む。
   */
  $effect(() => {
    const 部屋 = 見ている;
    const ここまで = 会話.length;
    if (!部屋) return;
    // **画面に出ていない会話を、見たことにしない**（連絡帳で誰も選んでいない間など）
    if (!会話が見えているか(面, 選んだ相手, 自分の鍵)) return;
    見た印 = 見た印を置く(untrack(() => 見た印), 部屋, ここまで);
  });

  /** 連絡帳の行ごとの未読（`会話` は部屋ごとに分かれている）。 */
  const 未読たち = $derived.by(() => {
    const 表: Record<string, number> = {};
    for (const [部屋, 会話] of Object.entries(ルームの会話たち)) {
      const 数 = 未読の数(会話, 見た印[部屋] ?? 0);
      if (数 > 0) 表[部屋] = 数;
    }
    return 表;
  });

  /**
   * 画面の状態（`$lib/meeting/stage`）。**会議中かどうかだけでは足りない。**
   *
   * 鍵を出して待っている間と、相手が落ちた直後は `会議中` が false になる。
   * そこで準備の口を丸ごと出し直していたため、**チャットと名簿が窓の外
   * （下へ 442px）へ押し出されていた**（2026-09-06 に実測）。
   * 落ちた知らせがチャットに出るのは、まさにその瞬間である。
   */
  const 状態 = $derived(
    画面の状態を決める({ 相手: remotes.length, 会議キー: !!meetingKey, 人が入った }),
  );
  // **鍵の口と支度の口は別もの**（2026-09-12 に実物で踏んだ）。
  // 包んでいた `映像を使う` のせいで、**文字だけの人は入る口を持てなかった**
  const 支度の口を出す = $derived(支度を出すか(状態, 映像を使う));
  /**
   * **入る／つくるの、どちらを出しているか**（2026-09-24）。
   *
   * **1 枚の札の中で切り替える。**両方を縦に積まない ——
   * 縦一列に並べるだけでは、使い勝手は変わらなかった。
   */
  let 入退 = $state<入退の面>(初めの入退の面);
  /**
   * **下ごしらえ（SDP / ICE）を 1 本でも返してきた相手**（2026-09-25）。
   *
   * **画面なしで入った相手は、1 本も返さない**（`warifu join` に WebRTC は無い）。
   * **文字は通っているので不具合ではない** —— ふさがりの案内と分けるために控える。
   */
  const 返してきた相手 = new Set<string>();
  /**
   * **入る口を、会話より先に出すか**（2026-09-24）。
   *
   * **会議前は、入る口が主役**（招かれた側は今日初めて開く人）。
   * **人が入ったあとは、会話が主役に変わる**（2026-09-07 の「チャットが 3 枚の札の下」）。
   * そのときも入る口は消さず、畳んで下へ置く（**#45**）。
   */
  const 入る口が先 = $derived(鍵の口の置き方(状態) === '上');
  /** 映像の枠を出すか（`stage.ts` が決める）。 */
  const 映像を出す = $derived(
    映像を出すか({ 映像を使う, 支度した, 相手が居る: remotes.length > 0 }),
  );
  /**
   * **1 人でカメラと背景を確かめている**（2026-10-02）。
   *
   * 背景の設定は支度の札の中にあり、支度の札は「会議前 かつ 映像を使う」でしか出なかった。
   * 映像を使うのは相手が居るときなので、**背景の設定に辿り着く状態が無かった。**
   * 入る前に、自分だけで映り方を確かめられるようにする。**誰にも送らない**（映像を使うは入れない）。
   */
  let 一人で確かめる = $state(false);
  const 映像の場を出す = $derived(映像を出す || (一人で確かめる && 支度した));

  /** 1 人で確かめるのをやめる。**掴んだ機器を放す**（会議で使っていなければ）。 */
  function 一人で確かめるのをやめる() {
    一人で確かめる = false;
    if (映像を使う) return;
    localStream?.getTracks().forEach((tr) => tr.stop());
    localStream = null;
    if (previewVideo) previewVideo.srcObject = null;
    支度した = false;
  }

  /**
   * いま居るルームを読み直す。
   *
   * **ルームが増える／減るのは Rust 側の出来事**なので、
   * 節目（建てた・入った・呼んだ・誰か入ってきた）で読み直す。
   */
  /** 見るルームを移す。**見ていないルームも生きている。** */
  let 移る番 = 0;
  async function ルームへ移る(id: string) {
    // **続けて押したら、最後に押したルームを勝たせる。**前に押した分の返りが後から着いても上書きしない
    const 番 = ++移る番;
    try {
      await lookAtRoom(id);
      const いま = (await currentRoom()) ?? null;
      if (番 !== 移る番) return;
      いまのルーム = いま;
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** **画面の写し**（0.1.34）。開いているルームと、ほかのルームの欄をそのまま字にする */
  function 画面の写しをつくる(): string {
    const 部屋の名 = (id: string) => ルームの名前たち[id] ?? `ルーム ${id.slice(0, 8)}…`;
    const 人数 = (id: string) => ルームたち.find((r) => r.id === id)?.members ?? null;
    const 宛 = 会話の宛先;
    const 見出し = 宛 ? (宛.値 ? format(t(宛.鍵 as MessageKey), 宛.値) : t(宛.鍵 as MessageKey)) : '';
    return 画面の写しを書く({
      版,
      題字: いまの題字(),
      知らせ: notice || null,
      選んでいる: 選んだ相手,
      見ている: 見ている
        ? {
            名前: 部屋の名(見ている),
            人数: 人数(見ている),
            見出し,
            届く先,
            届く先の絵: 届く先の顔.length === 届く先.length ? 届く先の顔.map((種) => 種 in 顔の画たち) : undefined,
            行たち: そのルームの会話(ルームの会話たち, 見ている),
          }
        : null,
      ほか: ルームたち
        .filter((r) => r.id !== 見ている)
        .map((r) => ({ 名前: 部屋の名(r.id), 人数: r.members, 行たち: そのルームの会話(ルームの会話たち, r.id) })),
      メール: メールの映り.いま,
      名簿: 画面での名簿,
      名無し: t('contacts.noname'),
      打つ欄: 打つ欄を写す(),
      通話: { 数: calls.size, 相手の数: new Set(ルームたち.flatMap((r) => r.member_keys).filter((k) => k !== 自分の鍵)).size },
    });
  }

  /**
   * **打つ欄の名前と字数**（11-12）。中身は写さない（人の下書きに秘密が入りうる）。
   * 名前はカーソルが探すときと同じく aria-label か placeholder
   */
  function 打つ欄を写す(): { 名: string; 字数: number } | null {
    const 欄 = document.querySelector<HTMLTextAreaElement>('.say textarea');
    if (!欄) return null;
    const 名 = 欄.getAttribute('aria-label') || 欄.placeholder || '';
    return { 名, 字数: [...欄.value].length };
  }

  async function ルームを読み直す() {
    if (!inTauri()) return;
    try {
      いまのルーム = (await currentRoom()) ?? null;
      ルームたち = (await ルームを読む()) ?? [];
    } catch (e) {
      notice = 読める(e);
    }
  }

  async function 名簿を読む() {
    if (!inTauri()) return;
    try {
      // ブラウザで開いたときは null が返る（Tauri の外）。**そこで落ちない**
      const rows = (await contacts()) ?? [];
      名簿 = Object.fromEntries(rows.map((r) => [r.key, r.label]));
      覚えた = rows;
      鍵なしで入れる = (await knownKeys()) ?? [];
      会った = (await metKeys().catch(() => [])) ?? [];
      await 持続の札を読む();
    } catch (e) {
      // **握り潰さない。**名前が出ないだけで会議は続けられる
      log(`名簿を読めなかった（${読める(e)}）`);
    }
  }
  async function 名前を付ける(key: string, label: string) {
    try {
      await remember(key, label);
      await 名簿を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 相手を戸口から降ろす。**次からは割符が要る。**
   *
   * 知り合いを保存した以上、取り消す口が要る（**D58**）——
   * 保存する前は、間違って開けた相手もアプリを閉じれば切れていた。
   */
  async function 戸口から降ろす(key: string) {
    try {
      await stopKnowing(key);
      await 名簿を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 同じ PC の AI に「止まれ」と言う。
   *
   * **落とすしか止め方が無い状態にしない**（`issues/014`）。
   * 相手を殺すのではなく、**受けた側が自分で降りる。**
   */
  async function AIを止める(呼び方: string) {
    try {
      await stopAgent(呼び方);
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** 確かめた結果、その機器が実際にあるか。**無いものに入を出さない** */
  const カメラあり = $derived(devices.cameras.length > 0);
  const マイクあり = $derived(devices.microphones.length > 0);
  // **許可を待っている間は「見つかりません」と言わない**（2026-09-28・Windows の WebView2）
  const カメラが無いと言う = $derived(
    機器が無いと言うか({ 支度した, 許可を待っている, 本数: devices.cameras.length }),
  );
  const マイクが無いと言う = $derived(
    機器が無いと言うか({ 支度した, 許可を待っている, 本数: devices.microphones.length }),
  );
  /** 知らせ音を出す口。**要るときだけ作る**（作った時点で音の許可を使う環境がある）。 */
  let 音の口: AudioContext | null = null;
  function 音を出す(chime: Parameters<typeof 鳴らす>[1]) {
    try {
      音の口 ??= new AudioContext();
      鳴らす(音の口, chime);
    } catch {
      // 握り潰す理由: 音が鳴らないことを会議の失敗にしない
    }
  }
  let previewVideo: HTMLVideoElement | undefined = $state();

  const CAMERA_MESSAGE = {
    'camera-denied': 'camera.denied',
    'camera-missing': 'camera.missing',
    'camera-busy': 'camera.busy',
    'camera-unknown': 'camera.unknown',
  } as const;

  // ── 支度（入室前の確認） ───────────────────────────────
  // **入ってから慌てるのが一番困る。**入る前に、自分が何で映って何で喋るかを見せる。
  async function 支度する() {
    notice = '';
    支度した = true;
    // **止めるのは、入れ替えたあと。**先に止めると、通話中の相手には
    // 静止画のあと真っ黒が映る（2026-09-04 に実機で踏んだ）
    const 前のもの = localStream;
    localStream = null;

    // **段を下げながら試す。**映像と音声 → 音声だけ → 何も送らない。
    // 1 段目で止めると、カメラの無い機械が会議に入れない
    let 試す = nextAttempt(null);
    let 最後の失敗 = '';
    許可を待っている = true;
    while (試す) {
      let 取れたもの: MediaStream | null = null;
      try {
        const c = { ...試す, ...機器の指定(試す) };
        取れたもの = await navigator.mediaDevices.getUserMedia(c);
        // **掴んだことを言う**（2026-09-18）。
        //
        // **外から音量計で測らせていた** —— `msedgewebview2` の録音の最大
        // （0.0852）を測って「掴んでいる」を確かめていた。**道具が自分で言えるほうがよい。**
        //
        // **中身は言わない。**機器の名前は人の環境を表すので、**本数と種別だけ。**
        log(
          `支度: 掴みました（映像 ${取れたもの.getVideoTracks().length} 本 / 音 ${取れたもの.getAudioTracks().length} 本）`,
        );
        // **背景を隠してから、枠と経路へ渡す**（D126）。素のカメラはどこにも渡さない
        取れたもの = await 背景を掛ける(取れたもの);
        localStream = 取れたもの;
        // **支度をやり直したら、放した印も消す**（新しくつかんだので）
        放してある = { audio: false, video: false };
        sendMode =
          背景を隠せない && 取れたもの.getAudioTracks().length > 0 ? 'audio' : sendModeFor(試す);
        適用する();
        // **会議中なら、いま流れている経路の中身を入れ替える。**張り直さない
        for (const call of calls.values()) await call.replaceTracks(localStream);
        前のもの?.getTracks().forEach((tr) => tr.stop());
        if (previewVideo) previewVideo.srcObject = localStream;
        devices = toOptions(await navigator.mediaDevices.enumerateDevices());
        許可を待っている = false;
        return;
      } catch (e) {
        // **取れたのに、その後で落ちたときは、取れたものを放す**（2026-09-17）。
        //
        // ここで放さないと、**次の段で取り直した分だけが `localStream` に入り、
        // 前の段で掴んだカメラとマイクは誰も持っていないまま点き続ける。**
        // **画面のどこにも出ないので、気づけない** ——
        // 「支度を通していないのにマイクが点いている」と測れたのがこの形。
        取れたもの?.getTracks().forEach((tr) => tr.stop());
        if (localStream === 取れたもの) localStream = null;
        最後の失敗 = t(CAMERA_MESSAGE[describeMediaFailure(e)]);
        試す = nextAttempt(試す);
      }
    }
    // **待ち終わった。**一覧も読み直す —— 読み直さないと、断られたときにも
    // 空の一覧から「見つかりません」と言う（理由は下の notice で言う）
    許可を待っている = false;
    devices = toOptions(await navigator.mediaDevices.enumerateDevices().catch(() => []));
    // **何も取れなくても入れる。**ただし理由は伏せない
    for (const call of calls.values()) await call.replaceTracks(null);
    前のもの?.getTracks().forEach((tr) => tr.stop());
    sendMode = 'none';
    // **掴めなかったことも言う。**「掴んだ」だけ出すと、**出ないことが 2 つの意味を持つ**
    // （まだ支度していない／支度したが取れなかった）
    log(`支度: 掴めませんでした（${最後の失敗 || '訳なし'}）`);
    notice = 最後の失敗;
  }

  /**
   * ビデオ会議を始める。**いまのルームに映像と音を足すだけ。**
   *
   * ルームを作り直さない —— 文字のやりとりはそのまま続く。
   */
  async function ビデオ会議を始める(移すと決めた = false) {
    // **黙って 2 つ目を始めない**（**D112** / **#36**）——
    // 測る側が気をつけて避けるものではなく、機械が起こさせないもの。
    if (!移すと決めた) {
      const 答え = 映像を始めてよいか({ 映像がある部屋, 始めたい部屋: 見ている });
      if (答え.どうする === '移すか尋ねる') {
        映像を移すか = 答え.いまの部屋;
        return;
      }
      if (答え.どうする === '部屋がない') {
        notice = t('video.noroom');
        return;
      }
    }
    映像を移すか = null;
    映像を使う = true;
    映像がある部屋 = 見ている;
    面 = '会議';
    if (!支度した) await 支度する();
    // **ここまで来て初めて、音と映像が流れる**（**D113**）。
    // 2026-09-17 まで、これが無くても音だけ流れていた（画面は「使っていません」と言っていた）
    for (const c of calls.values()) c.映像と音を足す(true);
    void 切り替えに焦点を戻す();
  }

  /**
   * ビデオ会議をやめる。**ルームは抜けない。**
   *
   * **機器を放す**（カメラの明かりを消す）。文字のやりとりは続く。
   */
  async function ビデオ会議をやめる() {
    映像を使う = false;
    // **映像の経路の知らせは、映像をやめたら畳む**（0.1.41）。文字だけに戻っても
    // 「経路が付きません…中継の口から候補が…」が残り続けていた（10-29・Windows で人が報告）
    if (経路の知らせか(notice)) notice = '';
    映像がある部屋 = null;
    if (localStream) log('支度: 放します（やめるを押した）');
    // **先に黙らせる。**機器を放す前に止めないと、放すまでの間だけ流れ続ける
    for (const c of calls.values()) c.映像と音を足す(false);
    void 切り替えに焦点を戻す();
    // **音を止めたら、ハウリングの案内も畳む**（残ると嘘になる）
    危ない相手.clear();
    ハウリングの恐れ = false;
    for (const call of calls.values()) await call.replaceTracks(null);
    localStream?.getTracks().forEach((tr) => tr.stop());
    localStream = null;
    // **待っている放しも止める**（やめたあとに、つかみ直さない）
    放す段を止める();
    放してある = { audio: false, video: false };
    if (previewVideo) previewVideo.srcObject = null;
    支度した = false;
    sendMode = 'none';
  }

  /**
   * **人が札に答えた**（**D119**）。
   *
   * **ここが札を出す唯一の所である**（**D56** ——「札を出すのは人である」）。
   * **押したあとは帯を畳む** —— 残ると、同じことを二度聞かれたように見える。
   */
  /** エージェントの名札を、この画面の言葉で出す（元の名札は変えない） */
  function エージェントの名(名札: string): string {
    return エージェントの名を言い換える(名札, (n) => format(t('chat.agentOf'), { name: n }));
  }

  /** **人が前もって出している札**（動作, 期限の秒）。期限内は聞かずに通す（0.1.41・D129）。 */
  let 持続の札たち = $state<[string, number][]>([]);
  // ×で隠した時点の札の並び。**札の顔ぶれが変わったら、また出す**（増えたことは見せる）
  let 隠した札の並び = $state('');
  const 札の並び = $derived(持続の札たち.map(([動作]) => 動作).sort().join(','));
  async function 持続の札を読む() {
    if (!inTauri()) return;
    持続の札たち = (await standingPasses().catch(() => [])) ?? [];
  }
  /** 期限までの残り時間（時間・切り上げ）。 */
  // 切り上げだと出した直後に「25 時間」と出る（時計は 1 分おき）。四捨五入で「24 時間」
  const 残り時間 = (まで: number) => Math.max(1, Math.round((まで - いま秒) / 3600));
  async function 札を取り消す(動作: string) {
    try {
      await revokePass(動作);
      await 持続の札を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * **離れていても Claude Code の確認で通すか**（0.1.55 の切り替え・0.1.57 で［メール］の奥から窓と題字の帯へ移した）。
   * 機械ごと。入っているときだけ題字の帯に印を出し、押せば切れる。
   */
  let 離れていても通す = $state(false);
  async function 離れていても通すを読む() {
    if (!inTauri()) return;
    離れていても通す = (await terminalApproval().catch(() => false)) ?? false;
  }
  async function 離れていても通すを決める(on: boolean) {
    try {
      await setTerminalApproval(on);
    } catch (e) {
      notice = 読める(e);
    }
    await 離れていても通すを読む();
  }

  /** **取り消すまで聞かずに通せる札**（11-20・本体の `取り消すまで出せる札` と同じ。ルームの自動入室は帯からは出さない）。 */
  const 取り消すまで出せる札 = ['inbox.open.structured', 'inbox.open.raw'];

  /** **取り消すまで通す**（11-20）。帯の頼みにも答えたことになる（本体が答えを控える）。 */
  async function 取り消すまで通す(動作: string) {
    const 相手 = エージェントの名(待っている札たち.find((待ち) => 待ち.動作 === 動作)?.頼んだ人 ?? '');
    try {
      await allowUntilRevoked(動作);
      待っている札たち = 待っている札たち.filter((待ち) => 待ち.動作 !== 動作);
      await 持続の札を読む();
      notice = format(t('pass.allowed.untilRevoked'), { who: 相手, what: 動作の言葉(動作, t) });
    } catch (e) {
      notice = 読める(e);
    }
  }

  async function 札に答える(動作: string, 許す: boolean, 持続 = false) {
    // **誰に答えたのかを、消す前に取っておく**（消したあとでは言えない）
    const 相手 = エージェントの名(待っている札たち.find((待ち) => 待ち.動作 === 動作)?.頼んだ人 ?? '');
    try {
      await answerPass(動作, 許す, 持続);
      待っている札たち = 待っている札たち.filter((待ち) => 待ち.動作 !== 動作);
      if (持続) await 持続の札を読む();
      // **押した人に、何が起きたかを返す**（2026-09-24）。
      //
      // 帯が消えるだけでは、押したあと何が起きたのかが人に分からない。
      //
      // **押すと帯が消えるだけだった。**——**通ったのか、届いたのか、何も出なかった。**
      // **同意を求めておいて、同意した結果を見せないのは、押させただけである。**
      notice = format(t(持続 ? 'pass.allowed.standing' : 許す ? 'pass.allowed' : 'pass.refused'), {
        who: 相手,
        what: 動作の言葉(動作, t),
      });
    } catch (e) {
      // **黙って畳まない。**畳むと「押したのに効いていない」が見えなくなる
      notice = 読める(e);
    }
  }

  /**
   * **人が鍵の手渡しに答えた**（2026-10-20）。渡すなら、ここで初めて鍵を出して送る。
   * **押したあとは帯を畳み、何が起きたかを返す**（札と同じ —— 畳むだけでは結果が分からない）。
   */
  async function 手渡しに答える(番号: number, 渡す: boolean, 今後も = false) {
    try {
      const 言い方 = await answerHandoff(番号, 渡す, 今後も);
      notice = 言い方 ?? '';
      if (今後も) void 持続の札を読む();
    } catch (e) {
      notice = 読める(e);
    } finally {
      手渡しの頼みたち = 手渡しの頼みたち.filter((頼み) => 頼み.番号 !== 番号);
    }
  }

  /** **主催が客を外す**（11-12）。外したら名簿を読み直す。外せなければ理由を上に出す */
  async function 客を外す(key: string) {
    if (!見ている) return;
    try {
      await kickMember(見ている, key);
      notice = format(t('roster.kicked'), { who: 画面での名(key) });
      await ルームを読み直す();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** **人が預け物の頼みに答えた**（0.1.68）。渡すなら、ここで初めて席へ値が渡る（その 1 回だけ） */
  async function 預け物に答える(番号: number, 渡す: boolean) {
    try {
      await answerRoomSecret(番号, 渡す);
    } catch (e) {
      notice = 読める(e);
    } finally {
      預け物の頼みたち = 預け物の頼みたち.filter((頼み) => 頼み.番号 !== 番号);
    }
  }

  /** **届いたパスワードを受け取るか**（0.1.69）。受け取るなら、ここで初めてこの PC のパスワード帳に入る */
  async function ログインを受け取る(番号: string, 受ける: boolean) {
    try {
      await loginOfferAnswer(番号, 受ける);
    } catch (e) {
      notice = 読める(e);
    } finally {
      届いたログインたち = 届いたログインたち.filter((x) => x.番号 !== 番号);
    }
  }

  /** **エージェントの頼みに答えた**（0.1.69）。渡すなら、ここで初めてエージェントへパスワードが渡る（その 1 回だけ） */
  async function ログインの頼みに答える(番号: number, 渡す: boolean, ずっと = false) {
    try {
      // **［このエージェントにはずっと渡す］**（0.1.74）。先に「聞かずに渡す」を入れてから、この 1 回を渡す
      const 頼み = ログインの頼みたち.find((x) => x.番号 === 番号);
      if (渡す && ずっと && 頼み) await loginNoAsk(頼み.id, 頼み.エージェント, true);
      await loginUseAnswer(番号, 渡す);
    } catch (e) {
      notice = 読める(e);
    } finally {
      ログインの頼みたち = ログインの頼みたち.filter((x) => x.番号 !== 番号);
    }
  }

  /** **人がメールの頼みに答えた**（D132）。送るなら、ここで初めて送る。結果は上の知らせに出す */
  async function メールに答える(番号: number, 送る: boolean) {
    try {
      notice = (await answerMailSend(番号, 送る)) ?? '';
    } catch (e) {
      notice = 読める(e);
    } finally {
      メールの頼みたち = メールの頼みたち.filter((頼み) => 頼み.番号 !== 番号);
    }
  }

  /** 映像の経路についての知らせか（映像をやめたら畳むもの）。 */
  function 経路の知らせか(文: string): boolean {
    if (!文) return false;
    const 鍵たち: MessageKey[] = ['link.relay.missing', 'link.blocked', 'link.blocked.notit', 'link.blocked.unknown'];
    return 鍵たち.some((k) => 文.startsWith(t(k).slice(0, 12)));
  }

  /** 選んだ機器を、その段の制約へ重ねる。 */
  function 機器の指定(attempt: MediaStreamConstraints): MediaStreamConstraints {
    const base = constraintsFor(prefs);
    return {
      audio: attempt.audio === false ? false : base.audio,
      video: attempt.video === false ? false : base.video,
    };
  }

  // ── 機器の行儀（**#44**） ───────────────────────────
  // **切ったまま（ミュートしたまま）しばらく経ったら、機器を放す**（明かり・使用中の表示を消す）。
  // 一瞬切ってすぐ入れ直す人は待たせない（2026-09-28）。
  // 使っていない機器を掴み続けないための行儀である。**マイクも同じ**
  type 機器の種 = 'audio' | 'video';
  const 機器の名: Record<機器の種, string> = { audio: 'マイク', video: 'カメラ' };
  const 放す段 = new Map<機器の種, ReturnType<typeof setTimeout>>();
  /** 切ったままで放した印。**カメラを放しても「切ってあります」は出し続ける**（枠が黒いままなので）。 */
  let 放してある = $state<Record<機器の種, boolean>>({ audio: false, video: false });
  const つかみ直している = new Set<機器の種>();

  const 入か = (種: 機器の種) => (種 === 'video' ? prefs.cameraOn : prefs.micOn);
  const 持ち玉 = (種: 機器の種) =>
    (種 === 'video' ? localStream?.getVideoTracks() : localStream?.getAudioTracks()) ?? [];

  function 放す段を止める(種?: 機器の種) {
    for (const 一つ of 種 ? [種] : (['audio', 'video'] as const)) {
      const 段 = 放す段.get(一つ);
      if (段) clearTimeout(段);
      放す段.delete(一つ);
    }
  }

  function 機器の行儀() {
    for (const 種 of ['audio', 'video'] as const) {
      const 掴んでいる = 持ち玉(種).some((tr) => tr.readyState === 'live');
      const する = 機器をどうするか({ 入: 入か(種), 掴んでいる, 放してある: 放してある[種] });
      if (する !== '待って放す') 放す段を止める(種);
      if (する === '待って放す' && !放す段.has(種)) {
        放す段.set(
          種,
          setTimeout(() => {
            放す段.delete(種);
            void 機器を放す(種);
          }, 機器を放すまでの秒 * 1000),
        );
      }
      if (する === 'つかみ直す') void 機器をつかみ直す(種);
    }
  }

  /** 1 種だけ差し替えた入れ物を作って、自分の枠と経路へ渡す。 */
  async function 入れ物を差し替える(新: MediaStream) {
    localStream = 新;
    if (previewVideo) previewVideo.srcObject = 新;
    for (const call of calls.values()) await call.replaceTracks(新);
  }

  async function 機器を放す(種: 機器の種) {
    // **待っている間に入れ直されていたら、放さない**
    if (入か(種) || !localStream) return;
    const 放すもの = 持ち玉(種);
    if (放すもの.length === 0) return;
    放すもの.forEach((tr) => tr.stop());
    const 残す = 種 === 'video' ? localStream.getAudioTracks() : localStream.getVideoTracks();
    放してある = { ...放してある, [種]: true };
    await 入れ物を差し替える(new MediaStream(残す));
    log(
      `支度: ${機器の名[種]}を ${機器を放すまでの秒} 秒切ったままだったので、放しました（入れれば、つかみ直します）`,
    );
  }

  async function 機器をつかみ直す(種: 機器の種) {
    if (つかみ直している.has(種)) return;
    つかみ直している.add(種);
    const 始め = performance.now();
    try {
      const 指定 = 種 === 'video'
        ? { audio: false, video: 機器の指定({ audio: false, video: true }).video }
        : { audio: 機器の指定({ audio: true, video: false }).audio, video: false };
      // **つかみ直したカメラにも背景を掛ける**（D126）。隠せなければ映像は足さない
      const 取れた = 種 === 'video'
        ? await 背景を掛ける(await navigator.mediaDevices.getUserMedia(指定))
        : await navigator.mediaDevices.getUserMedia(指定);
      const 新しい玉 = 種 === 'video' ? 取れた.getVideoTracks() : 取れた.getAudioTracks();
      for (const tr of 新しい玉) tr.enabled = 入か(種);
      const 残す = 種 === 'video' ? (localStream?.getAudioTracks() ?? []) : (localStream?.getVideoTracks() ?? []);
      放してある = { ...放してある, [種]: false };
      await 入れ物を差し替える(new MediaStream([...残す, ...新しい玉]));
      // **何秒かかったかを残す**（マイクは話し出しが欠けないかを測るため）
      log(`支度: ${機器の名[種]}をつかみ直しました（${Math.round(performance.now() - 始め)} ミリ秒）`);
    } catch (e) {
      notice = t(CAMERA_MESSAGE[describeMediaFailure(e)]);
      log(`支度: ${機器の名[種]}をつかみ直せませんでした（${notice}）`);
    } finally {
      つかみ直している.delete(種);
    }
  }

  // ── カメラの背景（**D126**・**#40**・DESIGN.md §10-C） ─────────────
  // **既定は隠す。**掴んだ時点で掛け、相手へ渡す前に済ませる（最初のコマにも背景を出さない）。

  const 背景の隠し方 = () => effectiveMode(prefs.background, 背景の画像 !== null);

  /**
   * **掴んだカメラに背景の扱いを掛ける。**返るまで、素のカメラをどこにも渡さない。
   *
   * 模型が読めなければ、**カメラを送らない**（`videoPlan`）。素のまま送るのは、
   * 人が「隠さない」を選んだときだけ。
   */
  async function 背景を掛ける(取れた: MediaStream): Promise<MediaStream> {
    const 映像 = 取れた.getVideoTracks();
    const 音 = 取れた.getAudioTracks();
    隠している = null;
    if (映像.length === 0) return 取れた;
    const 隠し方 = 背景の隠し方();
    if (隠し方 === 'off') {
      背景を隠せない = false;
      log('背景: 隠していません（「隠さない」を選んでいる）');
      return 取れた;
    }
    let 理由 = '';
    背景を準備している = true;
    try {
      隠している = await hideBackground(
        映像[0],
        { mode: 隠し方, strength: prefs.blurStrength, image: 背景の画像 },
        (段, fps) =>
          log(`背景: ${fps} fps（${段 === 'ok' ? '足りている' : '15 fps を下回っている'}）`),
        背景が止まった,
      );
    } catch (e) {
      理由 = e instanceof Error ? e.message : String(e);
    } finally {
      背景を準備している = false;
    }
    if (videoPlan(隠し方, 隠している ? 'ready' : 'failed') === 'withhold' || !隠している) {
      映像.forEach((tr) => tr.stop());
      背景を隠せない = true;
      notice = t('setup.bg.failed');
      log(`背景: 隠せないので、カメラを送りません（${理由 || '訳なし'}）`);
      return new MediaStream(音);
    }
    背景を隠せない = false;
    log(
      `背景: 隠し始めました（${隠し方 === 'image' ? '画像' : `ぼかし ${prefs.blurStrength}`} / ${隠している.delegate}）`,
    );
    return new MediaStream([...音, 隠している.track]);
  }

  /** 塗り分けが途中で止まった。**素の映像へ切り替えず、映像を外す。** */
  function 背景が止まった(理由: string) {
    log(`背景: 塗り分けが止まったので、カメラを送るのをやめます（${理由}）`);
    背景を隠せない = true;
    notice = t('setup.bg.failed');
    const 止める = 隠している?.track;
    隠している = null;
    if (!止める || !localStream) return;
    止める.stop();
    void 入れ物を差し替える(new MediaStream(localStream.getAudioTracks()));
  }

  /**
   * 隠し方を変えた。**隠したまま変えられるなら、掴み直さない。**
   * 隠す⇔隠さないの切り替えと、隠せなかったあとの選び直しは、支度をやり直す。
   */
  async function 背景を変えた() {
    writeStored(prefs);
    const 隠し方 = 背景の隠し方();
    const 生きている = 隠している?.track.readyState === 'live';
    if (隠し方 !== 'off' && 隠している && 生きている) {
      隠している.update({ mode: 隠し方, strength: prefs.blurStrength, image: 背景の画像 });
      log(`背景: 隠し方を変えました（${隠し方 === 'image' ? '画像' : `ぼかし ${prefs.blurStrength}`}）`);
      return;
    }
    const カメラを持っている = (localStream?.getVideoTracks().length ?? 0) > 0;
    if (支度した && (カメラを持っている || 背景を隠せない)) await 支度する();
  }

  function 背景の扱いを選ぶ(mode: BackgroundMode) {
    prefs.background = mode;
    void 背景を変えた();
  }

  function ぼかしを選ぶ(strength: BlurStrength) {
    prefs.blurStrength = strength;
    void 背景を変えた();
  }

  /** 手元の画像を選んだ。**画像は外へ出さない**（縮めて、この機械の保存場所に置く）。 */
  async function 背景の画像を選ぶ(file: File | undefined) {
    if (!file) return;
    // **受け取った時刻と、整え終わった時刻を残す**（2026-10-02）。
    // 選んでから効くまで 33 秒かかった回があり、どこで待っていたのかが分からなかった
    const 始め = performance.now();
    log(`背景: 画像を受け取りました（${Math.round(file.size / 1024)} KB）`);
    背景の画像を整えている = true;
    try {
      背景の画像 = await prepareBackgroundImage(file);
      log(`背景: 画像を整えました（${Math.round(performance.now() - 始め)} ミリ秒）`);
    } catch (e) {
      notice = t('setup.bg.image.bad');
      log(`背景: 画像を読めませんでした（${e instanceof Error ? e.message : String(e)}）`);
      return;
    } finally {
      背景の画像を整えている = false;
    }
    // 置けなくても、この起動の間は使う。**置けなかったことは言う**
    if (!writeBackgroundImage(背景の画像)) notice = t('setup.bg.image.unsaved');
    背景の扱いを選ぶ('image');
  }

  /** 支度の値を、いま持っている映像へ反映する。 */
  function 適用する() {
    // **支度の自分の枠は、支度の入切がそのまま効く**（自分にしか見えないので）。
    // **相手へ流すかどうかは `Call` が決める** —— ここで直に入にすると関門を跨ぐ
    for (const tr of localStream?.getAudioTracks() ?? []) tr.enabled = prefs.micOn;
    for (const tr of localStream?.getVideoTracks() ?? []) tr.enabled = prefs.cameraOn;
    writeStored(prefs);
    for (const c of calls.values()) c.setPrefs(prefs);
    機器の行儀();
  }

  $effect(() => {
    prefs = readStored();
    背景の画像 = readBackgroundImage();
    if (!inTauri()) {
      notice = t('browser.only');
      return;
    }
    void (async () => {
      // **残した会話を先に戻す**（0.1.44）。受け始めてから届いた分は、残した分の後ろに並ぶ。
      // **追わない**（中で会話を読む。追うと会話が変わるたびに、この起動が丸ごと走り直す）
      await untrack(() => 残した会話を戻す());
      void 任せるを読み直す();
      try {
        // **メニューには、いま選んでいるテーマの印も付ける。**
        // 覚えているのは画面側なので、こちらから渡す
        await setMenuLocale(locale, テーマの選び);
      } catch {
        // メニューが訳せなくても会議はできる。**止めない**
      }
      await hostMeeting(DEFAULT_CAPACITY);
      await listen();
      const me = (await myKey()) ?? '';
      自分の鍵 = me;
      await ルームを読み直す();
      members = [{ key: me, me: true, host: true, path: 'unknown' }];
      void 名簿を読む();
      名乗りたち = (await profiles()) ?? [];
      await 顔を読み直す();
      await 相手の顔を読み直す();
      await 相手の名乗りを読み直す();
      // **覚えているテーマを、画面の状態にも持つ**（当てるのは app.html が済ませている）
      テーマの選び = 読み取る(localStorage.getItem(覚える鍵));
      // **置いてある預かり所を、画面にも出す。**
      // 留守中の分は Rust 側が起動時に取りに行く（`postbox.rs`）ので、
      // ここで取りに行くと二重になる
      預かり所 = (await postbox()) ?? null;
      預かり所の下書き = 預かり所 ?? '';
      // **構えてから取りに行く。**渡されたものを落とさない
      await 留守中の分を取りに行く();
      // **いま動いている版**（画面の帯にも出している）
      // **建てた commit まで出す**（11-12）。席の口の about と同じ `0.1.48+a9645af` の形。古い本体なら番号だけ
      版 = (await buildVersion().catch(() => null)) || (await getVersion().catch(() => ''));
      // **起動時に一度だけ、黙って確かめる**（**D81**）。
      // 無かったことは言わない —— 毎回「最新です」と出るのはうるさい。
      // **繋がらなくても起動を止めない**
      void 更新を確かめる(true);
      // **同じ PC の warifu コマンドも見る**（内部の Issue 017）。
      // 画面だけ上げても、コマンドは上がらない —— 症状は「繋がらない」だけなので、
      // **言われなければ気づけない。**繋がらなくても起動を止めない
      cliを置ける = (await cliBundled().catch(() => false)) ?? false;
      cliの知らせ = CLIの知らせ((await cliState().catch(() => '無い' as const)) ?? '無い', cliを置ける);
      // **前に入ったルームへの帰り道**（`gh issue 13`）。
      // 更新は再起動を伴うので、**鍵をもらい直さずに戻れる**ようにする
      帰り道 = (await rejoinKey().catch(() => null)) ?? null;
      中継を使う = (await relaySetting().catch(() => false)) ?? false;
      自動で起動する = (await autostartGet().catch(() => null)) ?? null;
    })();
  });

  $effect(() => {
    const unsubs: Array<() => void> = [];
    void (async () => {
      // **窓より先に AI がつながっていることがある。**知らせを待つだけだと、
      // その 1 人を数え損ねて「入ってきたら送れます」が出たままになる
      この機械のAIたち = (await deskSeats()) ?? [];
      unsubs.push(
        await onEvent<[string, string?]>(EVENT_JOINED, async ([key, 部屋]) => {
          // **同じ相手が戻ったら、「経路が切れました」を消す**（2026-09-29）
          if (戻ったら消すか(notice, 出した切れた知らせ, key)) {
            notice = '';
            出した切れた知らせ = null;
            log(`相手が戻ったので、「経路が切れました」を消しました（${短く(key)}）`);
          }
          // **すでに通話があるなら、それは入り直しである**（**#23**）。
          //
          // **閉じずに作ると、新しい offer が古い通話へ吸われて黙って消える。**
          // 2026-09-18、記録に**「溜めた」が付いていないこと**から
          // 突き止めた —— **在る行ではなく、無い行を探した。**
          //
          // ```text
          // 下ごしらえが来た: offer（…）              ← **「溜めた」が付かない＝通話が在る**
          // → 古い通話へ渡る → 何も起きない → 答えが出ない
          // → 呼んだ側は 6 分 23 秒 待ち続けた
          // ```
          //
          // **溜めていた下ごしらえも捨てる** ——
          // 古い握手の途中の玉が混ざると、新しい握手が壊れる。
          const 古い通話 = calls.get(key);
          if (古い通話) {
            log(`入り直し: 古い通話を閉じます（${短く(key)}）`);
            古い通話.close();
            calls.delete(key);
            忘れる(待たせた下ごしらえ, key);
          }
          log(`入った人がいる（${短く(key)}）。通話を作る`);
          // **経路が付かないまま黙らない**（`gh issue 9` / `gh issue 11`）。
          // 「コマンドは動くのに画面だけ繋がらない」は、いちばん切り分けにくい形である。
          // **握手の途中で脅かさない**ので、しばらく待ってから見る
          const 入った時刻 = Date.now();
          setTimeout(async () => {
            const 相手 = remotes.find((r) => r.key === key);
            const 場 = {
              相手が居る: !!相手,
              経路: 相手?.path ?? 'unknown',
              入ってからの秒: Math.round((Date.now() - 入った時刻) / 1000),
              // **下ごしらえが 1 本でも返ってきたか**（2026-09-25 に実測で分かった）。
              // **`warifu join`（画面なし）の相手は 1 本も返さない** ——
              // それを「ふさがっているかもしれません」と案内していた。**誤案内である。**
              返してきた: 返してきた相手.has(key),
              // **文字だけの部屋では言わない**（0.1.36）。文字は映像の経路を通らない
              映像を使う,
            } as const;
            if (画面なしで入っているか(場)) {
              log(`相手は画面なしで入っています（${短く(key)}）。下ごしらえが 1 本も返っていません`);
              notice = t('link.screenless');
              直し方 = null;
              return;
            }
            if (経路が付かないと言うか(場)) {
              // **ファイアウォールの前に、この PC の中の中継の口を見る**（2026-09-29）。
              // relay が 1 本も出ていないのに「ファイアウォール」と言うと、人は規則を見に行く
              const 通話 = calls.get(key);
              if (
                通話 &&
                中継の候補が無いと言うか({
                  機械の中のTURNがある: 機械の中のTURNがあるか(),
                  送った種類: 通話.送った種類(),
                })
              ) {
                log(
                  `経路が付かないまま ${黙っている秒} 秒（${短く(key)}）。この PC の中の中継の口から relay が出ていません（送った種類: ${[...通話.送った種類()].join(' ') || 'なし'}）`,
                );
                notice = t('link.relay.missing');
                直し方 = null;
                return;
              }
              // **規則の有無を見てから言う**（PR #16）。
              // 規則があるのに「ファイアウォールが止めています」と言うのは嘘に近い ——
              // 実機で**足した人が「足したのに直らない」で 3 時間止まった**
              // **Tauri の外（ブラウザ）では `null` が返る。**そこで落ちない
              const 様子 = (await firewallState().catch(() => null)) ?? {
                state: 'unknown' as const,
                rules: null,
                detail: '調べる口が返りませんでした',
              };
              const 言い方 = ふさがりの言い方(様子);
              log(
                `経路が付かないまま ${黙っている秒} 秒（${短く(key)}）。遮り: ${様子.state}`,
              );
              notice = format(t(言い方.鍵), { why: 言い方.detail ?? '' });
              // **直し方を渡すのは、規則が無いときだけ**（**D104**）。
              // **分からない環境には渡さない**（当てずっぽうを打たせない）
              直し方 =
                言い方.直し方を出す && typeof navigator !== 'undefined'
                  ? ふさがりの直し方(navigator.userAgent)
                  : null;
            }
          }, 黙っている秒 * 1000);
          // **入ってきた時に読み直す。**起動時に 1 回だけだと、
          // その後 `warifu contacts add` で付けた名前が反映されない（2026-09-06 に実測）
          void 名簿を読む();
          // **戻っていない人を読み直す**（12-25）。30 秒の見回しを待つと、戻った人が「戻っていない」に残る
          void 戻っていない人を読む();
          // **入り直しでも 1 行のまま**（同じ鍵が 2 行あると描き直しが止まる・`相手を入れる`）
          members = 相手を入れる(members, { key, path: 'unknown' });
          // **人が入った印。**ここから先は会議前へ戻さない
          人が入った = true;
          // **見ていない間に誰が来たかを残す。**名簿は動くが、目を離すと分からない。
          // **この機械とルームの両方へ**（`issues/1`）—— 入退室も、どちらの入口でも読める
          // **入った部屋に積む**（0.1.38）。見ている部屋に積むと、別の部屋の出入りが混ざる
          入退室を積む(key, 部屋, {
            ...入退室の知らせ('入室', 画面での名(key), (k, v) => format(t(`chat.${k}`), v), key),
            at: いま時刻(),
          });
          音を出す(入室の音);
          remotes = 相手を入れる(remotes, { key, stream: null, path: 'unknown' });
          await ルームを読み直す();
          const offering = (await shouldOfferTo(key)) ?? false;
          const call = new Call(
            offering,
            {
              onRemoteStream: (s) => {
                log(`相手の映像が届いた（${短く(key)}）`);
                相手を更新(key, { stream: s });
              },
              on映像の向き: (向き) => {
                // **どちらへ流れているかを画面へ**（**#39**）。
                // **誰か 1 人でも流れていれば「流れている」**とする（帯は部屋ぜんたいの話）
                映像の流れ = 向き;
              },
              onHowlingRisk: (危ない) => {
                // **相手ごとに覚える。**1 人でも危ない相手が居れば案内を出す
                if (危ない) 危ない相手.add(key);
                else 危ない相手.delete(key);
                ハウリングの恐れ = 危ない相手.size > 0;
              },
              onPath: (p) => {
                log(`経路が変わった: ${p}（${短く(key)}）`);
                // **Rust へも置く。**エージェントが様子を尋ねられるようにする
                void notePath(key, p).catch(() => {});
                相手を更新(key, { path: p });
                members = members.map((m) => (m.key === key ? { ...m, path: p } : m));
              },
            },
            prefs,
            key,
          );
          // **棚に先の通話があれば閉じてから置く**（11-12）。閉じてから置くまでに待ちが挟まり、
          // 入り直しが重なると先の通話が閉じられずに残って、UDP の口が溜まっていた
          通話を置く(calls, key, call);
          // **溜めてあった下ごしらえを、着いた順に食わせる**（`gh issue 9` の後半）。
          // **`begin` より先に渡す** —— offer が先に来ている側は、これで握手が続く
          const 溜まっていた = 取り出す(待たせた下ごしらえ, key);
          if (溜まっていた.length > 0) {
            log(`溜めてあった下ごしらえ ${溜まっていた.length} 件を渡す（${短く(key)}）`);
            for (const 玉 of 溜まっていた) void call.receive(玉);
          }
          log(`offer を出す側か: ${offering}`);
          // **相手が入っただけで機器を掴まない**（2026-09-18）。
          //
          // 相手が【入る】を押した直後に、こちらの映像が相手に映っていた。
          // プライバシーの点で、出せる状態ではない。
          //
          // **ここに `支度する()` があった。**——**人は何も押していないのに、
          // 相手が入った瞬間にカメラの明かりが点いていた。**
          //
          // **測っていた「映像 0 / 音 0」は、この問題を打ち消さない**（D116 の測り方が
          // 「パケットが出ているか」だった。問いは「**なぜ点いているのか**」である）。
          //
          // **掴むのは、人が【映像と音を足す】を押したときだけ**（**D113**）。
          // `begin(null)` は枠を `sendrecv` で張るので、**あとから足せる**（再交渉も要らない）
          log(`通話を始める（掴んでいるもの: ${localStream ? sendMode : 'なし（まだ押していません）'}）`);
          await call.begin(localStream);
          // **もう［映像と音を足す］を押してある部屋なら、あとから入った人にも送る**（2026-09-29）。
          // 新しい通話は「送る」を切った状態で始まる。**押したときに居た人にだけ入が渡り**、
          // あとから入った人には送っていなかった（先に居た相手には届き、
          // あとから入った相手の inbound-rtp は 0 本だった）
          if (映像を使う && 映像がある部屋 === 見ている) {
            call.映像と音を足す(true);
            log(`あとから入った相手にも、映像と音を送ります（${短く(key)}）`);
          }
        }),
      );
      unsubs.push(
        // **教わった住所へ、自分から呼びに行く**（D41）。
        // どちらが呼ぶかは D38 と同じ規則で決まっているので、
        // 両側から呼んで 2 本張られることは無い
        await onEvent<[number, string]>(EVENT_AGENT_VOICE, ([id]) => {
          // **文は会話の行で出る**（机が流す）。ここでは音だけ扱う
          void 声が届いた(id);
        }),
      );
      unsubs.push(
        await onEvent<待っている札[]>('warifu://pass', (待ち) => {
          // **札の頼みが来た**（**D119**）。**部屋の会話には出さない**（**#26**）
          待っている札たち = 待ち;
          // 窓の切り替えは、ほかの所（端末など）で変わっていることがあるので読み直す
          void 離れていても通すを読む();
        }),
      );
      unsubs.push(
        await onEvent<手渡しの頼み[]>(EVENT_HANDOFF, (頼みたち) => {
          // **鍵の手渡しの頼みが来た**（2026-10-20）。札と同じく、部屋の会話には出さない
          手渡しの頼みたち = 頼みたち;
        }),
      );
      unsubs.push(
        // **エージェントが送りたいメール**（D132）。部屋の会話には出さない
        await onEvent<メールの頼み[]>(EVENT_MAIL_SEND, (頼みたち) => {
          メールの頼みたち = 頼みたち;
        }),
      );
      unsubs.push(
        // **席が預け物を取り出したい**（0.1.68）。部屋の会話には出さない
        // **パスワード帳**（0.1.69）。届いたもの・エージェントの頼み・渡した相手の答え
        await onEvent<届いたログイン[]>(EVENT_LOGIN_OFFERS, (並び) => {
          届いたログインたち = 並び;
        }),
      );
      unsubs.push(
        await onEvent<ログインの頼み[]>(EVENT_LOGIN_USE_ASK, (並び) => {
          ログインの頼みたち = 並び;
        }),
      );
      unsubs.push(
        await onEvent<{ 名: string; title: string; 受けた: boolean }>(EVENT_LOGIN_NOTICE, (答え) => {
          notice = format(t(答え.受けた ? 'logins.notice.accepted' : 'logins.notice.declined'), {
            who: 答え.名,
            name: 答え.title,
          });
        }),
      );
      unsubs.push(
        await onEvent<預け物の頼み[]>(EVENT_ROOM_SECRET_ASK, (頼みたち) => {
          預け物の頼みたち = 頼みたち;
        }),
      );
      unsubs.push(
        await onEvent<[string, string]>(EVENT_KEY_GIFT, ([鍵, 誰から]) => {
          // **相手の機械から鍵が届いた**（2026-10-20）。**ここでは入らない**（D79 と同じ）
          誘われた鍵 = 鍵;
          誘いの送り主 = 誰から;
          // **人が［今後は聞かずに入る］を出していれば、聞かずに入る**（0.1.41）。
          // 手渡しは線のある相手（知っている機械）からしか届かない
          if (持続の札たち.some(([動作]) => 動作 === 'room.autojoin')) {
            log(`鍵が手渡されました（${誰から}）。前もって許されているので、聞かずに入ります`);
            void 誘いに乗る();
            return;
          }
          誘いの期限 = null;
          void inviteWindow(鍵)
            .then((まで) => (誘いの期限 = まで))
            .catch(() => (誘いの期限 = null));
          log(`鍵が手渡されました（${誰から}・${鍵.length} 文字）`);
        }),
      );
      unsubs.push(
        await onEvent<[string, string, string]>(EVENT_INTRODUCED, ([key, address, 部屋]) => {
          // **同じ相手を二度呼びに行かない**（`gh issue 9`）。
          // `calls` は通話が出来てから入るので、**出来る前は何度でも呼び直せていた** ——
          // 呼ぶたびに自分の住所を名乗り、相手も名乗り返すので**紹介が往復する。**
          // Windows では 177 回往復して経路が落ちた（根は Rust 側で止めたが、ここでも止める）
          // **3 つの理由を分けて言う**（**#37**）——
          // 畳んでいたので、**どれが起きても同じ「無言」**だった。
          // **`!address` だけは異常**で、あとの 2 つは正常である
          if (!address) {
            log(`紹介: 住所が空で来た（${短く(key)}）。呼べません`);
            return;
          }
          if (calls.has(key)) {
            log(`紹介: もう通話がある（${短く(key)}）。呼びません`);
            return;
          }
          if (呼びに行った.has(key)) {
            log(`紹介: もう呼びに行った（${短く(key)}）。呼びません`);
            return;
          }
          呼びに行った.add(key);
          log(`紹介: 呼びに行きます（${短く(key)}・部屋 ${短く(部屋)}）`);
          // **部屋の合言葉の証しを見せて呼ぶ**（**D118**）。
          //
          // **`connect` は使えない。**あちらは会議キー（`宛先#割符#部屋`）を待つので、
          // **住所だけ渡すと「割符が付いていません」で止まる** ——
          // 2026-09-17 に 3 台で実測した、まさにその行である。
          void connectInRoom(key, address, 部屋)
            .then(() => log(`紹介: 呼べました（${短く(key)}）`))
            .catch((e) => {
              // **失敗したら忘れる。**忘れないと、次の紹介でも呼びに行けない
              呼びに行った.delete(key);
              log(`紹介: 呼べませんでした（${短く(key)}）: ${読める(e)}`);
              notice = 読める(e);
            });
        }),
      );
      unsubs.push(
        await onEvent<[string, string, string?, string?, (string | null)?, (number | null)?]>(EVENT_TEXT, ([key, body, ルーム, 印, 返信先, 送った]) => {
          log(話の記録('受信', 短く(key), body));
          // **この機械とルームの両方へ積む**（`issues/1`）。
          // 片方にしか積まないと、もう片方を見ている人には何も見えない。
          // **積むのは、発言が来たルーム**（0.1.33）。見ているルームへ積むと、別のルームの話が混ざる
          ルームの会話たち = この機械とルームへ足す(ルームの会話たち, ルーム ?? いまのルーム, {
            who: 画面での名(key),
            // **顔は連絡帳と同じ絵を出す。**呼び名を付けていない相手は
            // 名前が鍵の頭なので、字では誰が誰か追えない（2026-09-12）
            顔の種: key,
            body,
            mine: false,
            // **送った側の時計で出す**（0.1.53）。古い版の相手は送らないので、そのときは受け取った時刻
            ...送った時刻の欄(送った),
            // **行の印**（D130）。呼ばれた行に［受けました］を出すとき、どの行かを指す
            ...(印 ? { 印 } : {}),
            // **返信なら、返信先の行の印**（11-11）。欄が元の発言を添える
            ...(返信先 ? { 返信先 } : {}),
          });
        }),
      );
      unsubs.push(
        // **自分が呼んだ相手が受けた**（D130）。その部屋の、印の合う自分の行に足す
        await onEvent<[string, string, string, string]>(EVENT_ACK, ([ルーム, 印, 誰, 方]) => {
          const 名 = 受けた人の名(誰, 画面での名);
          log(`受けた: ${名}（${方}）`);
          let 次 = 受けたを足す(ルームの会話たち, ルーム, 印, 名, 方, Date.now());
          次 = 受けたを足す(次, この機械のルーム(), 印, 名, 方, Date.now());
          ルームの会話たち = 次;
        }),
      );
      unsubs.push(
        // **発言への反応が変わった**（0.1.63）。その部屋の、印の合う行に当てる（自分の付けた分も本体から来る）
        await onEvent<[string, string, string, string, string, boolean, boolean]>(
          EVENT_REACT,
          ([ルーム, 印, 誰, 誰の印, 種, 付ける, 自分]) => {
            const 知 = { 種, 誰: 受けた人の名(誰, 画面での名), 鍵: 誰の印, 付ける, 自分 };
            log(`反応: ${知.誰}（${種}・${付ける ? '付けた' : '外した'}）`);
            let 次 = 反応を当てる(ルームの会話たち, ルーム, 印, 知);
            次 = 反応を当てる(次, この機械のルーム(), 印, 知);
            ルームの会話たち = 次;
          },
        ),
      );
      unsubs.push(
        // **リンクの札**（0.1.75）。その部屋の、印が合い本文にその URL がある行に当てる。
        // 行より先に着くこともあるので、当たらなければ少しあとにもう一度だけ当てる
        await onEvent<届いた札>(EVENT_LINK_CARD, (届) => {
          リンクの札を当てる(届);
          if (!当たる行があるか(ルームの会話たち, 届.room, 届.mark, 届.url)) {
            setTimeout(() => リンクの札を当てる(届), 3000);
          }
        }),
      );
      // 画面を開き直したときは、本体が控えている札を当て直す
      void linkCards().then((札たち) => (札たち ?? []).forEach(リンクの札を当てる));
      unsubs.push(
        // **相手からファイルが届いた**（M8・12-25）。行に［保存］を出す。置くのは人が押したときだけ
        await onEvent<届いたファイルの行>(EVENT_FILE, (f) => {
          log(`受信: ファイル（${f.size} バイト・指紋 ${f.fingerprint}）from ${短く(f.from)}`);
          ルームの会話たち = この機械とルームへ足す(ルームの会話たち, f.room ?? いまのルーム, {
            who: f.seat ? エージェントの名札(f.seat, エージェントの名前たち[f.seat]) : 画面での名(f.from),
            顔の種: f.from,
            body: '',
            mine: false,
            at: いま時刻(),
            ファイル: {
              id: f.id,
              name: f.name,
              size: f.size,
              fingerprint: f.fingerprint,
              executable: f.executable,
            },
          });
        }),
      );
      unsubs.push(
        // **相手から画像が届いた。**文字と同じ所へ積む（閉じれば消える）
        await onEvent<[string, string, number[], string?, (string | null)?]>(EVENT_IMAGE, ([key, 型, 中身, ルーム, 印]) => {
          log(`受信: 画像（${中身.length} バイト）from ${短く(key)}`);
          const 画像 = URL.createObjectURL(new Blob([new Uint8Array(中身)], { type: 型 }));
          ルームの会話たち = この機械とルームへ足す(ルームの会話たち, ルーム ?? いまのルーム, {
            who: 画面での名(key),
            顔の種: key,
            body: '',
            画像,
            mine: false,
            at: いま時刻(),
            // **画像の行の印**（0.1.60）。この画像へ返信でき、返信の吹き出しが元の画像を指せる
            ...(印 ? { 印 } : {}),
          });
        }),
      );
      unsubs.push(
        // **同じエージェントのエージェント が言ったこと。**人の発言と見分けが付く形で出す
        // **どこで動いているエージェントかを、この機械が刻んで渡してくる。**
        // 1 台の PC で複数のエージェントが同じ機械につながるので、
        // 「マイ PC エージェント」だけでは、どれが喋ったのか分からない（2026-09-08）
        await onEvent<[string, string, string, string?, (string | null)?, (string | null)?]>(
          EVENT_DESK,
          ([呼び方, body, at, ルーム, 印, 返信先]) => {
          log(話の記録('送信', 呼び方, body));
          // **この機械とルームの両方へ積む**（`issues/1`「ルームの画面にエージェントの
          // 発言が出ない」）。**人が置き去りになったことに、人が気づけない**
          // **連絡帳の行と同じ種にする**（`list.ts` の `この機械の印` ＋ エージェント）
          // **積むのは、エージェントが流した先のルーム**（0.1.40・内部の Issue 026）。
          // 返事は声掛けの来た部屋へ戻るので、見ているルームとは限らない
          const その行 = {
            who: 呼び方,
            顔の種: `${この機械の印}${エージェントに戻す(呼び方)}`,
            body,
            mine: false,
            agent: true as const,
            at,
            // **行の印と返信先**（11-11）。この行へ返信でき、返信なら元の発言を添える
            ...(印 ? { 印 } : {}),
            ...(返信先 ? { 返信先 } : {}),
          };
          ルームの会話たち = この機械とルームへ足す(ルームの会話たち, ルーム || いまのルーム, その行);
          // **そのエージェントとの 1 対 1 にも積む**（**D86**）。
          // **エージェントの名札で来る**ので、エージェントそのもの（`alpha のエージェント`）に戻す
          ルームの会話たち = エージェントへ足す(ルームの会話たち, エージェントに戻す(呼び方), その行);
          },
        ),
      );
      unsubs.push(
        // **この機械の席が流した画像**（0.1.56・`chat_image_send`）。席の発言と同じ形で積む
        await onEvent<[string, string, number[], string, string, (string | null)?]>(
          EVENT_DESK_IMAGE,
          ([呼び方, 型, 中身, ルーム, at, 印]) => {
            log(`送信: 席の画像（${中身.length} バイト）${呼び方}`);
            const 画像 = URL.createObjectURL(new Blob([new Uint8Array(中身)], { type: 型 }));
            const その行 = {
              who: 呼び方,
              顔の種: `${この機械の印}${エージェントに戻す(呼び方)}`,
              body: '',
              画像,
              mine: false,
              agent: true as const,
              at,
              // **画像の行の印**（0.1.60）。席の画像へも返信でき、返信の吹き出しが元の画像を指せる
              ...(印 ? { 印 } : {}),
            };
            ルームの会話たち = この機械とルームへ足す(ルームの会話たち, ルーム || いまのルーム, その行);
            ルームの会話たち = エージェントへ足す(ルームの会話たち, エージェントに戻す(呼び方), その行);
          },
        ),
      );
      unsubs.push(
        await onEvent<string[]>(EVENT_DESK_SEATS, (顔ぶれ) => {
          この機械のAIたち = 顔ぶれ;
        }),
      );
      unsubs.push(
        // **メニューでテーマを選んだ。**当てて、覚えて、印を付け直す
        await onEvent<string>(EVENT_THEME, (選び) => void テーマを選ぶ(読み取る(選び))),
      );
      unsubs.push(
        // **メニューから「更新を確認」を押した**（**D81**）。
        // **無かったことも言う** —— 押して何も起きないと、押せたのか分からない
        await onEvent<void>(EVENT_CHECK_UPDATE, () => void 更新を確かめる()),
      );
      unsubs.push(
        // **`warifu://join/…` を押された**（**D79**）。
        // **ここでは入らない。**届いた URL は他人が作れるので、人に尋ねる
        await onEvent<string>(EVENT_LINK, (鍵) => {
          誘われた鍵 = 鍵;
          誘いの送り主 = null;
          // **押す前に、いつまで使えるかを読む**（**#18**）。**繋がない**
          誘いの期限 = null;
          void inviteWindow(鍵)
            .then((まで) => (誘いの期限 = まで))
            .catch(() => (誘いの期限 = null));
          log(`リンクで誘われました（${鍵.length} 文字）`);
        }),
      );
      // **聞き手が居ない間に来たリンクを、こちらから取りに行く**（**#25**）。
      // **リンクでアプリが起動した回は、上の聞き手がまだ居ない** ——
      // 知らせが落ちて、**人には押すものが画面のどこにも出なかった。**
      // **数は増えているのに答えられない**という、いちばん質の悪い形だった
      // **`誘われた鍵` は `''` で始まる。**7cc4ecb は `=== null` を見ていたので、
      // **この段は一度も走っていなかった**（2026-09-25）。判定は `拾うリンク` に寄せる
      //
      // **札の頼みも読み直す**（**D119**）——
      // **画面を入れ替えると知らせは飛ばない**ので、溜まっている分が出なくなる。
      // **リンクの有無に関わらず読む**（前はリンクの条件の中に入っていて、同じく走っていなかった）
      待っている札たち = (await pendingPasses().catch(() => null)) ?? [];
      await 離れていても通すを読む();
      // **手渡しの頼みも読み直す**（画面を入れ替えると知らせは飛ばない）
      手渡しの頼みたち = (await pendingHandoffs().catch(() => null)) ?? [];
      メールの頼みたち = (await pendingMailSends().catch(() => null)) ?? [];
      預け物の頼みたち = (await pendingRoomSecretAsks().catch(() => null)) ?? [];
      届いたログインたち = (await loginOffers().catch(() => null)) ?? [];
      ログインの頼みたち = (await loginUseAsks().catch(() => null)) ?? [];
      // **機械の中の TURN を覚える**（**D125**）。Rust 側は起動と並んで建てるので、
      // 画面が先に立つと、まだ無いことがある。**少しの間だけ取りに行き直す**
      void (async () => {
        for (let 回 = 0; 回 < 10; 回++) {
          const 在り処 = await mediaTurn().catch(() => null);
          if (在り処) {
            機械の中のTURNを覚える(在り処);
            log(`映像の道: 機械の中の TURN を使います（${在り処.url}）`);
            return;
          }
          await new Promise((r) => setTimeout(r, 1000));
        }
        log('映像の道: 機械の中の TURN がありません。映像は同じ網の中だけで繋ぎます');
      })();
      {
        const 待ち = (await pendingLinks().catch(() => null)) ?? [];
        const 先頭 = 拾うリンク(誘われた鍵, 待ち);
        if (先頭) {
          誘われた鍵 = 先頭;
          // **押す前に、いつまで使えるかを読む**（**#18**）。**繋がない**
          誘いの期限 = null;
          void inviteWindow(先頭)
            .then((まで) => (誘いの期限 = まで))
            .catch(() => (誘いの期限 = null));
          log(`起き上がって、待っていたリンクを拾いました（${先頭.length} 文字・残り ${待ち.length - 1} 本）`);
        }
      }
      unsubs.push(
        // **この機械につながったエージェントが、自分で名乗った。**画面にもすぐ出す
        await onEvent<void>(EVENT_PROFILES, () => {
          void profiles().then(async (面々) => {
            名乗りたち = 面々 ?? [];
            await 顔を読み直す();
          });
        }),
      );
      unsubs.push(
        // **相手が名乗った。**覚えはしない（呼び名だけを覚える・D46）
        await onEvent<[string, string, string]>(EVENT_CLAIMED, ([key, 名前, 紹介]) => {
          相手の名乗り = { ...相手の名乗り, [key]: { 名前, 紹介 } };
        }),
      );
      unsubs.push(
        // **エージェントの専用カーソル**（11-12）。動かして、結果の 1 文を返す。人のマウスは使わない
        await onEvent<[number, 指示]>(EVENT_AGENT_CURSOR, ([番号, 指し]) => {
          // **何が起きても結果を返す**（返さないと席の口は時間切れの文しか受け取れない）
          void カーソル
            .積む(指し)
            .catch((e: unknown) => String(e))
            .then((結果) => agentCursorReply(番号, 結果));
        }),
      );
      unsubs.push(
        // **画面の写しを頼まれた**（0.1.34）。人が見ているものを、そのまま字にして返す
        await onEvent<number>(EVENT_SNAPSHOT_ASK, (番号) => {
          void snapshotReply(番号, 画面の写しをつくる());
        }),
      );
      unsubs.push(
        // **見るルームが変わった**（0.1.33）。見張りが戻ったあと、前のルームへ戻したとき
        await onEvent<null>(EVENT_LOOK, () => {
          void ルームを読み直す();
        }),
      );
      unsubs.push(
        // **部屋の組が届いた・変わった**（0.1.67）。その部屋の組を全部置き換える
        await onEvent<[string, RoomGroup[]]>(EVENT_ROOM_GROUPS, ([id, 組]) => {
          const 次 = { ...ルームの組たち };
          if (組.length > 0) 次[id] = 組;
          else delete 次[id];
          ルームの組たち = 次;
        }),
      );
      unsubs.push(
        // **ルームの印が届いた・変わった**（0.1.76）。居る人みんなで同じ印を持つ
        await onEvent<[string, RoomLook]>(EVENT_ROOM_LOOK, ([id, 行]) => 届いた印を置く(id, 行)),
      );
      unsubs.push(
        // **ルームの名前が届いた**（0.1.28）。居る人みんなで同じ名前を持つ
        await onEvent<[string, string]>(EVENT_ROOM_NAME, ([id, 名前]) => {
          const 次 = { ...ルームの名前たち };
          if (名前.trim()) 次[id] = 名前.trim();
          else delete 次[id];
          ルームの名前たち = 次;
        }),
      );
      unsubs.push(
        // **相手の人か席の顔が届いた**（0.1.53）。中身が空なら既定へ戻した
        await onEvent<[string, string, number[]]>(EVENT_PEER_FACE, ([鍵, 席, 中身]) =>
          相手の顔を置く(鍵, 席, 中身),
        ),
      );
      unsubs.push(
        // **話し手の場所が届いた**（0.1.52・#6）。名乗り直したエージェントを 1 人にまとめるため
        await onEvent<[string, string, string]>(EVENT_SPEAKER_PLACE, ([鍵, 札, 場所]) =>
          場所を控える(鍵, 札, 場所),
        ),
      );
      unsubs.push(
        // **エージェントの扱いが届いた**（0.1.52）。主催が決め、居る人みんなで同じ扱いを持つ
        await onEvent<[string, number]>(EVENT_ROOM_RULE, ([id, 扱い]) => {
          const 次 = { ...ルームの扱いたち };
          if (扱い) 次[id] = 扱い;
          else delete 次[id];
          ルームの扱いたち = 次;
        }),
      );
      unsubs.push(
        // **使い道が届いた**（0.1.69）。主催が書き、入っている人みんなで同じ文を持つ。空なら外した
        await onEvent<[string, string]>(EVENT_ROOM_PURPOSE, ([id, 文]) => 使い道を控える(id, 文)),
      );
      unsubs.push(
        await onEvent<[string, string?]>(EVENT_LEFT, ([key, 部屋]) => 片付ける(key, '退室', 部屋)),
      );
      unsubs.push(
        await onEvent<SignalPayload>(EVENT_SIGNAL, (p) => {
          // **誰から来たかで振り分ける。**間違えると別の組の経路が壊れる
          // **誰から返ってきたかを控える**（2026-09-25）——
          // **1 本も返ってこない相手は、画面を持っていない**（`warifu join`）。
          // ふさがりの案内と分けるのに、これしか手掛かりが無い
          if (p.from) 返してきた相手.add(p.from);
          const 宛先 = p.from ? calls.get(p.from) : undefined;
          if (宛先) {
            log(`下ごしらえが来た: ${p.step}（${短く(p.from as string)}）`);
            void 宛先.receive(p);
            return;
          }
          // **通話ができる前に着いたものを捨てない**（`gh issue 9` の後半）。
          // 捨てると握手の最初の玉が落ちて、**経路が永久に `unknown`** になる ——
          // 文字は割符の経路で流れるので、**映像だけが乗らない形で黙って壊れる**
          if (!p.from) {
            log(`下ごしらえが来た: ${p.step}（差出人なし）← 捨てた`);
            return;
          }
          溜める(待たせた下ごしらえ, p.from, p);
          log(`下ごしらえが来た: ${p.step}（${短く(p.from)}）← 通話がまだ無いので溜めた`);
        }),
      );
      unsubs.push(
        await onEvent<[string, ClosedReason]>(EVENT_CLOSED, ([key, 訳]) => {
          // **落ちたのを「退出しました」と言わない。**待てば戻ると誤解させる
          // **主催が落ちたなら、ゲストには戻り方を言う**（**#48**）
          notice = t(切れた知らせの文(訳, key, ルームたち));
          // **誰についての知らせかを覚える**（戻ってきたら消すため）
          出した切れた知らせ = { 文: notice, 相手: key };
          片付ける(key, 訳 === 'lost' ? '切断' : '退室');
        }),
      );
    })();
    return () => unsubs.forEach((un) => un());
  });

  /**
   * タイルの並べ方を決めるための人数（自分 ＋ 相手）。
   *
   * **10 人以上をひとまとめにする。**`data-count` を人数ぶん書くと、
   * 外枠（16）まで CSS が伸びる。**そこまで細かく分ける意味は無い**（4 列で足りる）。
   */
  const タイルの数 = $derived.by(() => {
    const n = 1 + 映像の届いていない人.length + remotes.length + 映像の無いエージェント.length;
    return n >= 10 ? 'many' : String(n);
  });
  /**
   * **部屋に居るのに、映像の線がまだ張れていない人**（0.1.41）。
   *
   * 枠を「映像の通話が張れた相手」だけに出していたので、星形の部屋で客どうしの線が張れない相手には
   * 枠が出ず、6 台の部屋でも 4 つで止まった（10-29・人が報告）。**居る人には全員、枠を出す。**
   */
  const 映像の届いていない人 = $derived.by(() => {
    const 張れた = new Set(remotes.map((r) => r.key));
    return この部屋の参加者.filter((p) => !p.自分 && !張れた.has(p.key)).map((p) => p.key);
  });
  /**
   * **エージェントの枠**（0.1.41）。エージェントには映像が無いので、それと分かる枠にする。
   * この PC のエージェントと、相手の機械で話したエージェント。
   */
  const 映像の無いエージェント = $derived(
    この部屋の参加者.flatMap((p) =>
      p.エージェントたち.map((札) => ({ 札, 機械: p.key, 自分の機械: p.自分 })),
    ),
  );

  /**
   * 預かり所を**ときどき見に行く**間隔（ミリ秒）。
   *
   * 預かり所は**渡すだけ**で、こちらへ知らせてはこない（そのほうが預かり所は何も知らずに済む）。
   * 見に行かないと、**窓を開けている間に届いた分が、次の起動まで出ない。**
   * 短くするほど早く出るが、**その回数だけ「私は生きています」を預かり所に伝える**ことになる。
   */
  const 預かり所を見る間隔 = 5 * 60 * 1000;

  $effect(() => {
    if (!預かり所) return;
    const 札 = setInterval(() => void 留守中の分を取りに行く(), 預かり所を見る間隔);
    return () => clearInterval(札);
  });

  /**
   * **動いている間も、更新を確かめる間隔**（2026-10-23）。
   *
   * 起動時にしか確かめていなかったので、**立ち上げたままの機械は、立ち上げ直すまで
   * 新しい版に気づけなかった。**見つけても勝手には入れ替えない（入れ替えは立ち上げ直しを伴う。
   * 押すのは人）。同じ PC の warifu コマンドの版も、同じ間隔で見直す。
   */
  const 更新を見る間隔 = 60 * 60 * 1000;

  $effect(() => {
    const 札 = setInterval(() => {
      void 更新を確かめる(true);
      void (async () => {
        cliの知らせ = CLIの知らせ((await cliState().catch(() => '無い' as const)) ?? '無い', cliを置ける);
      })();
    }, 更新を見る間隔);
    return () => clearInterval(札);
  });

  // **ルームの名前を、置き場所から読む。**
  // 画面の中だけに持っていた頃は、閉じると消えていた（2026-09-11）。
  // **入ったルームの名前も読む**（0.1.28）—— 前は主催しているルームの分だけだった。
  // **部屋の並びが変わるたびに読み直す**（0.1.40・内部の Issue 023）——
  // 起動時の 1 回だけだと、置き場所に名前があるのに「ルーム 2」と番号で出たままになっていた
  // （10-27・入れ替え直後の起動で実測。名前の保存と読む順が前後したと見られる）
  $effect(() => {
    // 依存に入れる（読むだけ）。部屋が増減したら置き場所を読み直す
    void ルームたち.length;
    void (async () => {
      // **置き場所の控えだけを読む。**自分の部屋の名前も控え（room-names.tsv）に入っている。
      // 前は「主催している部屋の名前」を**見ているルーム**の id に付けていたので、
      // 他人の部屋を見ている瞬間に読み直すと、**その部屋に自分の部屋の名前が付いた**
      // （2026-10-27 に試験用の画面で実測。2 室とも同じ名前で並んだ）
      const 控え = (await roomNames().catch(() => ({}))) ?? {};
      ルームの名前たち = { ...控え, ...ルームの名前たち };
      ルームの扱いたち = (await roomRules().catch(() => ({}))) ?? {};
      // **部屋の使い道も読み直す**（0.1.69）。置き場所（room-purposes.tsv）にある
      ルームの使い道たち = (await roomPurposes().catch(() => ({}))) ?? {};
      // **部屋の組も読み直す**（0.1.67）。置き場所（room-groups.tsv）に、居る部屋の組がある
      ルームの組たち = (await roomGroups().catch(() => ({}))) ?? {};
      const 控えた印: Record<string, RoomLook> = (await roomLooks().catch(() => ({}))) ?? {};
      for (const [id, 行] of Object.entries(控えた印)) 届いた印を置く(id, 行);
    })();
  });

  // **予定を読み込み、1 分ごとに時計を進める。**
  // 「いま進んでいます」は、時計が止まっていると出ない
  $effect(() => {
    void 予定を読む();
    const 札 = setInterval(() => (いま秒 = Math.floor(Date.now() / 1000)), 60_000);
    return () => clearInterval(札);
  });

  // **窓を閉じても「抜けます」とは告げない**（0.1.29）。
  //
  // ここで `leave()` を呼んでいた。0.1.28 から「抜けた」ルームは帰り道を消すので、
  // **閉じる・Ctrl+R で読み直すたびに、見ていたルームから抜けて帰り道まで消えた**
  // （2026-10-21・Windows の機械で、2 行あった帰り道が両方消え、自分から戻らなくなった）。
  // 閉じるのは「切れた」であって「抜けた」ではない —— 抜けるのは［このルームを抜ける］だけ。

  // **画面がいま何を出しているかを、ログへ書く。**
  //
  // 画面を押せない相手（別の機械のエージェント・CI）からは、
  // **絵は見えないがログは読める。**「押して確かめる」の代わりになる。
  //
  // **落ち着いてから 1 行だけ書く。**起動直後は初期化が数段に分かれるので、
  // そのまま書くと 10 ミリ秒差で同じような行が並ぶ（2026-09-04）。
  // 会議中も、人が 1 人入るたびに何行も出ると肝心の行が埋もれる。
  let 直前の状態 = '';
  $effect(() => {
    const 状態 = [
      `名簿 ${members.length}/${DEFAULT_CAPACITY}`,
      `相手 ${この部屋の相手を見る().length} 人`,
      // **この機械に AI がつながっているかは、後から追えないと分からない。**
      // 「送れない」と言われたときに、居たのか居なかったのかが読めなくなる
      `この機械 ${この機械の人数} 人${この機械のAIたち.length ? `（${この機械のAIたち.join('・')}）` : ''}`,
      // **届く先を書く。**書かないと「誰に届くはずだったか」が後から読めない
      `ルーム ${いまのルーム ? 短く(いまのルーム) : 'なし'}／見ている ${見ている ?? 'なし'}`,
      `届く先 ${届く先.length ? 届く先.join('・') : 'なし'}`,
      `宛先 ${宛先 ?? 'なし'}`,
      `送るもの ${送るものを言う(sendMode)}`,
      `会議キー ${meetingKey ? 'あり' : 'なし'}`,
      `経路 ${この部屋の相手を見る().map((r) => r.path).join(',') || 'なし'}`,
      notice ? `知らせ「${notice}」` : '知らせなし',
    ].join(' / ');

    const 待つ = setTimeout(() => {
      // 落ちつながった結果が前と同じなら、書かない
      if (状態 === 直前の状態) return;
      直前の状態 = 状態;
      log(`いまの画面: ${状態}`);
    }, 250);
    return () => clearTimeout(待つ);
  });

  /** 1 人ぶんの表示を差し替える。 */
  function 相手を更新(key: string, patch: { stream?: MediaStream; path?: LinkPath }) {
    remotes = remotes.map((r) => (r.key === key ? { ...r, ...patch } : r));
  }

  /**
   * 抜けた相手を片付ける。**ほかの相手との経路には触らない**（M6）。
   *
   * **なぜ抜けたかで文言を変える。**退室は本人の意思、切断は事故である。
   */
  function 片付ける(key: string, 種類: 出来事 = '退室', 部屋?: string) {
    calls.get(key)?.close();
    calls.delete(key);
    // **抜けた相手の溜めは捨てる。**次に来た人へ渡さない
    忘れる(待たせた下ごしらえ, key);
    呼びに行った.delete(key);
    remotes = remotes.filter((r) => r.key !== key);
    members = members.filter((m) => m.key !== key);
    // **抜けた部屋に積む。**切れたときは部屋が分からないので、その人が居た部屋すべて（0.1.38）
    入退室を積む(key, 部屋, {
      ...入退室の知らせ(種類, 画面での名(key), (k, v) => format(t(`chat.${k}`), v), key),
      at: いま時刻(),
    });
    音を出す(退室の音);
    // **人数を読み直す** —— 入ったときだけ読み直していたので、
    // 1 人になっても会話の見出しが「（2 人）へ」のまま残っていた
    void ルームを読み直す();
  }

  /**
   * **名札からエージェントそのものへ戻す**（**D86**）。
   *
   * この機械は `名前（名乗り）` の形で渡してくる（`profile::エージェントの名札`・D77）。
   * エージェントごとの会話は**エージェントそのもの**（`alpha のエージェント`）で引いているので、戻す。
   *
   * **名乗りは括弧の中にある。**名前を書いていないエージェントは、名札がエージェントそのままである。
   */
  function エージェントに戻す(名札: string): string {
    const m = /（([^（）]+)）$/.exec(名札);
    return m ? `${m[1]} のエージェント` : 名札;
  }

  /** 鍵は長い。**先頭だけ出す**（全桁は会議キーの欄で選べる） */
  const 短く = (key: string) => (key.length > 12 ? `${key.slice(0, 12)}…` : key);

  function 読める(e: unknown): string {
    if (e && typeof e === 'object' && 'message' in e) {
      const m = String((e as { message: unknown }).message);
      // **本体が秘密らしいものを止めた**（0.1.42）。種類が「・」で並んで返る
      if ('code' in e && (e as { code: unknown }).code === 'chat.secret') {
        return format(t('chat.secret.found'), { what: 秘密を言う(m.split('・'), t) });
      }
      // Rust 側が返す既知の理由は、**画面の言語で**出す
      return m === 'meeting.key.own' ? t('meeting.key.own') : m;
    }
    return e instanceof Error ? e.message : String(e);
  }

  /**
   * **人数ぶんの鍵を出す**（**D84**）。
   *
   * **鍵は 1 人に 1 本である**（D12・2026-09-10）。だから**人数ぶん一度に出せる**ようにする。
   * CLI には `--keys` があったのに、画面には無かった（10 回押すしかなかった）。
   *
   * **1 本ずつ出すのも同じ道を通る**（`何本 = 1`）。
   */
  async function はじめる(何本 = 1) {
    notice = '';
    const 本数 = Math.max(1, Math.min(何本, 出せる本数));
    try {
      for (let i = 0; i < 本数; i += 1) {
        const 鍵 = (await invite(KEY_TTL_SECS)) ?? '';
        if (!鍵) continue;
        鍵たち = 鍵を足す(鍵たち, { 鍵, ...(await 渡す形にする(鍵)) });
      }
      // **鍵を出すとルームができる。**どのルームの会話かを画面が知る必要がある
      await ルームを読み直す();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 鍵から**渡せる形**を作る（**D79**）。
   *
   * 鍵の文字列だけでは、知り合いとどんな手順でつながればよいかが分からない（2026-09-09）。
   *
   * **鍵を貼り付けさせない。**リンク 1 本か、QR を見せるだけにする。
   */
  async function 渡す形にする(鍵: string): Promise<{ リンク: string; qr: string }> {
    try {
      return {
        リンク: (await roomLink(鍵)) ?? '',
        qr: (await roomQr(鍵)) ?? '',
      };
    } catch (e) {
      // **黙って消さない。**QR が作れなくても、鍵そのものは渡せる
      log(`リンクを作れませんでした（${読める(e)}）`);
      return { リンク: '', qr: '' };
    }
  }

  /** 写す。**押した手応えを、その 1 本の所に出す。** */
  async function 写し取る(印: string, 中身: string) {
    try {
      await navigator.clipboard.writeText(中身);
    } catch {
      notice = t('meeting.key.copy');
      return;
    }
    写した印 = 印;
    setTimeout(() => {
      if (写した印 === 印) 写した印 = '';
    }, COPIED_FOR_MS);
  }

  /**
   * **誘われたリンクで入る**（**D79**）。**人が押したときだけ。**
   */
  async function 誘いに乗る() {
    const 鍵 = 誘われた鍵;
    誘われた鍵 = '';
    誘いの送り主 = null;
    // **答えたことを Rust へ伝える。**待っている数を減らす
    void linkAnswered().catch(() => {});
    if (!鍵) return;
    received = 鍵;
    await 入室する();
  }

  /**
   * **更新を確かめる**（**D81**）。
   *
   * **無かったことも言う。**「確認する」を押して何も起きないと、
   * 押せていないのか、更新が無いのか分からない。
   */
  async function 更新を確かめる(黙って = false) {
    if (更新の様子 === '確認中' || 更新の様子 === '落とし中') return;
    更新の様子 = '確認中';
    try {
      // **`.app` の外で動いているなら、確かめない**（入れ替えると置き場所が消える・`bundle.rs`）
      const 見つけた = (await canUpdate().catch(() => false)) ? await 確かめる() : null;
      更新 = 見つけた;
      更新の様子 = '休み';
      // 起動直後の確認では、無いことをわざわざ言わない（うるさい）
      if (!見つけた && !黙って) {
        notice = format(t('update.none'), { version: 版 });
      }
    } catch (e) {
      更新の様子 = '休み';
      // **繋がらないことは、よくある。**起動を止めない・黙って捨てない
      log(`更新を確かめられませんでした（${読める(e)}）`);
      if (!黙って) notice = format(t('update.failed'), { why: 読める(e) });
    }
  }

  /** 落として入れ替える。**立て直すのは人が押したとき。** */
  async function 更新を入れる() {
    if (更新の様子 === '落とし中') return;
    更新の様子 = '落とし中';
    落とし割合 = null;
    try {
      await 入れ替える((状態) => {
        落とし割合 = 進み具合(状態.落とした, 状態.全部);
        if (状態.済んだ) 更新の様子 = '済んだ';
      });
      更新の様子 = '済んだ';
    } catch (e) {
      更新の様子 = '休み';
      notice = format(t('update.failed'), { why: 読める(e) });
    }
  }

  /** コピーできたことを見せる時間（ms）。押した手応えが無いと、人は二度押す。 */
  const COPIED_FOR_MS = 1600;

  /**
   * **出せる本数の上限。**定員から自分の 1 人を引いたぶん。
   *
   * **定員より多く出しても入れない。**出せる形にすると、
   * 「渡したのに入れない」が起きる（CLI の `--keys` と同じ上限）。
   */
  const 出せる本数 = DEFAULT_CAPACITY - 1;

  /**
   * **相手が起動していないので、預かり所へ預ける**（**D71**）。
   *
   * **届いたとは言わない。**届くのは相手が次に起動したときであり、
   * いつになるかは分からない（`postbox.kept`）。
   */
  async function 預ける(key: string, body: string) {
    notice = '';
    try {
      await sendToContact(key, body);
    } catch (e) {
      notice = 読める(e);
      return;
    }
    log(話の記録('送信', `${短く(key)}（預かり所）`, body));
    // **預けた、と行に書く。**届いたとは書かない（相手が次に起動したときに届く）
    const 札 = 届きを見る({ 種類: '預ける', key }, 0);
    ルームの会話たち = 会話に足す(ルームの会話たち, 人のルーム(key), {
      who: t('tile.me'),
      body,
      mine: true,
      at: いま時刻(),
      届き: { 札: 札.札, 訳: 札.訳 },
    });
    notice = t('postbox.kept');
  }

  /** **画像はルームの相手にだけ送れる**（預かり所・この機械だけの宛先へは送らない）。 */
  const 画像を送れる = $derived(送り方.種類 === 'ルーム' && この部屋の相手を見る().length > 0);
  /**
   * **画像の口を出すか**（2026-10-20）。ルームの会話なら、相手がいなくても出す ——
   * 消すと人には「送れない」としか見えない。押せないときは、なぜかを添える（`画像を送れる`）。
   */
  const 画像の口を出す = $derived(送り方.種類 === 'ルーム');

  /**
   * **任せている相手と期限**（鍵 → UNIX 秒・0.1.44・D5 の例外）。
   * 書くのは画面だけ。エージェントの口からは書けない（自分で自分に許しを出せない）
   */
  let 任せている = $state<Record<string, number>>({});

  async function 任せるを読み直す() {
    try {
      任せている = Object.fromEntries((await delegates() ?? []).map((d) => [d.key, d.until]));
    } catch (e) {
      log(`任せる相手を読めませんでした（${読める(e)}）`);
    }
  }

  async function 任せるを変える(key: string, 任せる: boolean) {
    try {
      if (任せる) await delegateSet(key);
      else await delegateForget(key);
    } catch (e) {
      notice = 読める(e);
    }
    await 任せるを読み直す();
  }

  /** **残した会話を読み、いまの会話の前に置く**（0.1.44）。 */
  async function 残した会話を戻す() {
    try {
      const 残した = await chatRestore();
      // **`await` の後で読む。**起動の `$effect` の中から同期で呼ばれるので、前で読むと
      // 会話が変わるたびに起動が走り直し、残した分を何度も足していた（試験の窓で 2 万行まで膨らんだ）
      const 前 = ルームの会話たち;
      ルームの会話たち = 戻す(残した, 前);
      // **戻した行は見たことにする**（起動のたびに古い会話が未読に数え直されていた・0.1.44）
      見た印 = 戻した分を見たことにする(見た印, 前, ルームの会話たち);
      会話を戻した = true;
    } catch (e) {
      // 鍵の違う控えは本体が脇へ退けてある。**空から始めて書いてよい**
      if (e && typeof e === 'object' && 'code' in e && e.code === 'chat.unreadable') {
        notice = t('chat.history.unreadable');
        会話を戻した = true;
        return;
      }
      // ほかの訳で読めないときは、**書かない**（読めなかった控えを空で潰さない）
      log(`会話: 残した分を読めませんでした（${読める(e)}）`);
    }
  }

  // **画面に持つ行は、ルームごとに 5,000 行まで**（0.1.76・`持つ数まで刈る`）。
  // 動き続けた画面で行が際限なく溜まり、メモリが膨らみ続けていた。見た印も一緒にずらす
  $effect(() => {
    const いま = ルームの会話たち;
    const 刈った = 持つ数まで刈る(いま, untrack(() => 見た印));
    if (!刈った) return;
    ルームの会話たち = 刈った.会話;
    見た印 = 刈った.見た;
  });

  // **会話が変わったら、少し待ってまとめて残す**（0.1.44）。打つたびに封をし直さない
  $effect(() => {
    if (!会話を戻した) return;
    // **形を作るのは、残すときだけ**（0.1.76）。行が続けて届くあいだ、1 行ごとに全部の写しを作っていた
    const いま = ルームの会話たち;
    const 待ち = setTimeout(() => {
      chatKeep(残す形(いま)).catch((e: unknown) => log(`会話: 残せませんでした（${読める(e)}）`));
    }, 500);
    return () => clearTimeout(待ち);
  });

  /** **届いた画像を保存する**（0.1.43）。`blob:` の URL から中身を取り出して本体へ渡す */
  async function 画像を保存する(画像: string): Promise<string> {
    const 塊 = await (await fetch(画像)).blob();
    const 道 = await saveImage(new Uint8Array(await 塊.arrayBuffer()), 塊.type);
    // 本体の外（ブラウザだけで開いた画面）では保存できない。黙って成功にしない
    if (道 === null) throw new Error('この画面からは保存できません');
    return 道;
  }

  /**
   * **画像を送る。**縮めてから（`chat/image.ts`）ルームの相手へ渡し、自分の行にも出す。
   */
  async function 画像を話す(元: Blob) {
    if (!画像を送れる) {
      // **黙って捨てない**（貼り付け・ドラッグでも、なぜ送れないかを言う）
      notice = t('chat.image.nobody');
      return;
    }
    try {
      const 縮めた = await 画像を縮める(元);
      const 部屋 = 送るルーム;
      await sendImage(縮めた.中身, 縮めた.型, 部屋);
      log(`送信: 画像（${縮めた.中身.length} バイト）を ${この部屋の相手を見る().length} 人へ`);
      const 画像 = URL.createObjectURL(new Blob([縮めた.中身 as BlobPart], { type: 縮めた.型 }));
      const 札 = 届きを見る(送り方, この部屋の相手を見る().length, この機械の人数);
      ルームの会話たち = この機械とルームへ足す(ルームの会話たち, 部屋 ?? いまのルーム, {
        who: t('tile.me'),
        body: '',
        画像,
        mine: true,
        at: いま時刻(),
        届き: { 札: 札.札, 訳: 札.訳 },
      });
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * **ファイルを送る**（M8・12-25）。選ばれたファイルを読み、本体が欠片に割って送る。
   * 送った行には、受け手の画面と同じ指紋を出す
   */
  async function ファイルを話す(ファイル: File) {
    if (!画像を送れる) {
      notice = t('chat.file.nobody');
      return;
    }
    try {
      const 中身 = new Uint8Array(await ファイル.arrayBuffer());
      const 部屋 = 送るルーム;
      const 送った = await sendFile(ファイル.name, 中身, null, 部屋);
      if (!送った) return;
      log(`送信: ファイル（${中身.length} バイト・指紋 ${送った.fingerprint}）を ${送った.to} 本の線へ`);
      ルームの会話たち = この機械とルームへ足す(ルームの会話たち, 部屋 ?? いまのルーム, {
        who: t('tile.me'),
        body: '',
        mine: true,
        at: いま時刻(),
        ファイル: {
          name: ファイル.name,
          size: 中身.length,
          fingerprint: 送った.fingerprint,
          executable: false,
          to: 送った.to,
        },
      });
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** 部屋ぜんたいへ送る前に見る、連絡先で呼び名を付けていない人（名乗りか「名無しさん」で出す）。 */
  async function 外の人を見る(): Promise<string[]> {
    return ((await fileOutsiders(送るルーム)) ?? []).map((key) => 画面での名(key));
  }

  /** **届いたファイルを保存する**（人が［保存］を押した）。 */
  async function ファイルを保存する(id: number): Promise<string> {
    const 道 = await saveReceivedFile(id);
    if (!道) throw new Error(t('chat.file.save'));
    return 道;
  }

  /** **リンクの札を行に当てる**（0.1.75）。この機械の会話（同じ PC の席の行）にも当てる */
  function リンクの札を当てる(届: 届いた札) {
    const 札 = 札の形(届);
    let 次 = 札を当てる(ルームの会話たち, 届.room, 届.mark, 札);
    次 = 札を当てる(次, この機械のルーム(), 届.mark, 札);
    ルームの会話たち = 次;
  }

  /** **発言に反応を付ける・外す**（0.1.63）。画面へは本体から変わり目が届く。付けられなかったら、そう言う */
  async function 反応を送る(部屋: string, 印: string, 種: string, 付ける: boolean) {
    try {
      await chatReact(部屋, 印, 種, 付ける);
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** **呼ばれた行に［受けました］を返す**（D130）。返せなかったら、そう言う */
  async function 受けたと返す(部屋: string, 印: string, 時?: number) {
    try {
      await chatAck(部屋, 印);
      ルームの会話たち = 受けたことにする(ルームの会話たち, 部屋, 印, 時);
      // この機械の写しは足した時刻が違うことがあるので、印だけで合わせる
      ルームの会話たち = 受けたことにする(ルームの会話たち, この機械のルーム(), 印);
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * **送る先のルーム ＝ 画面が出しているルーム**（0.1.44）。本体の「見ている部屋」は使わない。
   * 11-06、エージェントが口から人を呼ぶと本体だけが移り、全員あてに打った文字が呼んだ相手 1 人にだけ届いた。
   * ルームでない会話（この機械・1 対 1）を出しているときは `null`（本体に任せる）
   */
  /**
   * **エージェントの専用カーソル**（11-12・`lib/agent/cursor.ts`）。言葉は見ている人の言葉で渡す。
   * 見つからない・人が押すものなので押さない、は上の知らせにも出す（黙って失敗しない）
   */
  const カーソル = カーソルを作る(
    {
      札: t('agent.cursor.tag'),
      閉じる: t('agent.cursor.close'),
      見つからない: (target) => format(t('agent.cursor.notFound'), { target }),
      押さない: (target) => format(t('agent.cursor.handsOff'), { target }),
      済んだ: (action, target) => format(t(`agent.cursor.done.${action}` as MessageKey), { target }),
    },
    (文) => (notice = 文),
  );

  const 送るルーム = $derived(見ている && ルームたち.some((r) => r.id === 見ている) ? 見ている : null);

  async function 話す(body: string, 秘密を承知 = false, 返信先?: string) {
    if (!body.trim()) return;
    // **相手が居ないなら、預かり所へ。**置いていなければ、そう言って終わる（D71）
    if (送り方.種類 === '送れない') {
      notice = t('send.absent');
      return;
    }
    if (送り方.種類 === '預ける') {
      await 預ける(送り方.key, body);
      return;
    }
    try {
      const 部屋 = 送るルーム;
      const 印 = await sendText(body, 宛先, 秘密を承知, 部屋, 返信先 ?? null);
      const 積む部屋 = 部屋 ?? いまのルーム;
      // **中身は書かない。**長さと相手だけ（下ごしらえがバイト数を出しているのと釣り合う）
      log(話の記録('送信', 宛先 ?? (会議中 ? `${この部屋の相手を見る().length} 人` : 'この機械'), body));
      // **自分の言ったことも並べる。**送った側に何も残らないと、言ったか分からない
      // **どこまで行ったかを、その行に持たせる**（`chat/delivery.ts`）。
      // 既読ではない —— 渡した／預けた／届かない の 3 つだけ
      // **この機械のエージェントも届き先である**（2026-09-11 に実物で出た）
      const 札 = 届きを見る(送り方, この部屋の相手を見る().length, この機械の人数);
      const 私の行 = {
        who: t('tile.me'),
        body,
        mine: true,
        at: いま時刻(),
        届き: { 札: 札.札, 訳: 札.訳 },
        // **行の印**（D130）。呼んだ相手から受けたが届いたら、この行に足す
        ...(印 ? { 印 } : {}),
        ...(返信先 ? { 返信先 } : {}),
      };
      // **返事を書いたので、この部屋で自分が呼ばれていた行は受けた**（本体が同じものを返している）
      if (積む部屋 && 印) {
        ルームの会話たち = 返事で受けたことにする(ルームの会話たち, 積む部屋, 自分の呼ばれる名);
      }
      if (送り方.種類 === 'この機械') {
        // **そのエージェントにしか届いていない**（**D86**）。
        // ルームにもこの機械ぜんぶにも積まない —— **届いていない所に出すのは嘘である**
        ルームの会話たち = エージェントへ足す(ルームの会話たち, 送り方.宛先, 私の行);
      } else {
        // **この機械とルームの両方へ積む**（`issues/1`）。自分の行だけがルームに残り、
        // エージェントの行がこの機械にしか無い、という食い違いをなくす
        ルームの会話たち = この機械とルームへ足す(ルームの会話たち, 積む部屋, 私の行);
      }
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 連絡帳から口を押した。
   *
   * **チャットは会議へ連れて行かない**（`押した後の面('chat') === null`）。
   * チャットは会議の付属ではない（2026-09-07）。
   */
  async function 連絡帳から押す(種類: 口の種類, 相手: 連絡帳の行) {
    // **押せる札は 2 枚だけ**（`contacts/actions.ts`）。
    // チャットは行を選んだ時点で開いていて、予定はまだ作っていない
    if (種類 === 'chat' || 種類 === 'calendar') return;

    // **グループチャットは、鍵を出す所へ移るだけ。**
    // ここで勝手にルームを建てない —— 何人ぶん出すかは人が決める（D84）
    if (種類 === 'group') {
      const 次 = 押した後の面('group');
      if (次) 面 = 次;
      return;
    }

    // この機械のエージェントは同じエージェントに居る。**繋ぎに行くものが無い**
    if (相手.key === この機械の印) return;

    // すでに繋がっているなら、繋ぎ直さない
    if (!相手.いま会議に居る) {
      呼んでいる = 相手.key;
      notice = '';
      try {
        await callContact(相手.key);
        await ルームを読み直す();
        await 名簿を読む();
      } catch (e) {
        notice = 読める(e);
        return;
      } finally {
        呼んでいる = null;
      }
    }
    // **呼んだだけで、カメラは点けない**（2026-09-18・**D108**）。
    //
    // 人が何も押していないのにカメラの明かりが点くのは、プライバシーの点で出せない。
    //
    // **ここに `ビデオ会議を始める()` があった。**——**［呼ぶ］を押しただけで、
    // 自分のカメラの明かりが点いていた。**
    //
    // **札は「ルームに呼ぶ」であって「ビデオ会議」ではない**（計画 段 B）。
    // **映像を足すのは、ルームの中のスイッチ**である。
    //
    // **ルームの面へは移る** —— 呼んだのに画面が動かないのが、
    // 「入っても画面がその部屋へ移らない」（**#39**）の片側だった
    // **見るルームは `選んだ相手` から決まる**（`見るルーム()`）ので、ここでは面だけ移す
    const 次 = 押した後の面('call');
    if (次) 面 = 次;
  }

  /**
   * 予定（**割符の中に持つ**・2026-09-07）。
   *
   * **外のカレンダー API とは繋がない。**置き場所は `schedule.tsv`（0600）。
   */
  let 予定たち = $state<{ start: number; end: number; title: string; note: string }[]>([]);
  /** いまの時刻（秒）。**1 分ごとに進める** —— 「いま進んでいます」を出すため。 */
  let いま秒 = $state(Math.floor(Date.now() / 1000));
  /**
   * 書きかけの予定。
   *
   * **日と始まりは、はじめから入れておく**（2026-09-10 の実測で
   * 空欄のまま押して断られた）。人が毎回打つものではない ——
   * 既定は**今日**と、**次の 30 分の区切り**。
   */
  let 予定の下書き = $state({
    日: 日にする(Math.floor(Date.now() / 1000)),
    始まり: 次の区切り(),
    分: 60,
    題: '',
    覚え書き: '',
  });

  /**
   * **会議の面は、会議（映像と音）の間だけ出す**（0.1.41・#18・案 B）。
   * チャットは連絡帳でする。連絡帳とルームの面に同じことが並び、どこで話すのか分からなかった（10-29・人が報告）。
   */
  const 会議の面を出す = $derived(映像を使う || 一人で確かめる);
  // **会議でないのに会議の面に居たら、連絡帳の同じルームへ戻す**（入室した直後・会議を終えた直後）
  $effect(() => {
    if (面 !== '会議' || 会議の面を出す) return;
    面 = '連絡帳';
    if (見ている) 選んだ相手 = `room:${見ている}`;
  });

  // **予定の面を開いたとき、日が過ぎていれば今日に寄せる**（0.1.41）。
  // 下書きは画面を立ち上げたときに作るので、立ち上げたまま日をまたぐと初期値が昨日のままだった（10-29・人が報告）
  $effect(() => {
    if (面 !== '予定') return;
    const 今日 = 日にする(Math.floor(Date.now() / 1000));
    if (予定の下書き.日 < 今日 && !予定の下書き.題.trim()) {
      予定の下書き = { ...予定の下書き, 日: 今日, 始まり: 次の区切り() };
    }
  });

  /** 次の 30 分の区切り（`HH:MM`）。 */
  function 次の区切り(): string {
    const いま = new Date();
    const 分 = いま.getMinutes();
    いま.setMinutes(分 < 30 ? 30 : 60, 0, 0);
    return 時刻にする(Math.floor(いま.getTime() / 1000));
  }
  /** 消す前に確かめている予定。 */
  let 消す予定 = $state<{ start: number; title: string } | null>(null);

  const これからの予定 = $derived(これから(予定たち, いま秒));
  const 終わった予定 = $derived(終わったもの(予定たち, いま秒));

  async function 予定を読む() {
    try {
      // Tauri の外では `null` が返る（`invoke` の作り）。**空として扱う**
      予定たち = (await scheduleList()) ?? [];
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 予定を置く。
   *
   * **読めない日時は置かない**（`秒にする` が `null` を返す）——
   * 0 にすると 1970 年の予定が入る。
   */
  async function 予定を置く() {
    notice = '';
    const 始まり = 秒にする(予定の下書き.日, 予定の下書き.始まり);
    if (始まり === null || !予定の下書き.題.trim()) {
      notice = t('schedule.bad');
      return;
    }
    const 分 = Math.max(1, Math.min(60 * 24, Math.round(予定の下書き.分)));
    try {
      await scheduleAdd(始まり, 始まり + 分 * 60, 予定の下書き.題, 予定の下書き.覚え書き);
      // **次に書くときも空にしない。**日はそのまま、始まりは置いた予定の終わりへ
      予定の下書き = {
        日: 予定の下書き.日,
        始まり: 時刻にする(始まり + 分 * 60),
        分: 分,
        題: '',
        覚え書き: '',
      };
      await 予定を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  async function 予定を消す(start: number, title: string) {
    notice = '';
    try {
      await scheduleRemove(start, title);
      await 予定を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** いま渡そうとしている 1 本（幕に出す）。**渡し終わっても消さない。** */
  let 渡す一本 = $state<出した鍵 | null>(null);

  /**
   * **その人ぶんの鍵を 1 本出して、渡す形で見せる**（**D84** の本題）。
   *
   * 手で数えると間違える。アプリが裏側で持つべきなので、**出すときに宛先を書く。**
   * 人に「何本目を誰に渡したか」を数えさせない。
   */
  async function その人に鍵を渡す(相手: 連絡帳の行) {
    notice = '';
    try {
      const 鍵 = (await invite(KEY_TTL_SECS)) ?? '';
      if (!鍵) return;
      const 本: 出した鍵 = {
        鍵,
        ...(await 渡す形にする(鍵)),
        宛先: { key: 相手.key, 名: 画面での名(相手.key) || 相手.name },
      };
      鍵たち = 鍵を足す(鍵たち, 本);
      渡す一本 = 本;
      // **鍵を出すとルームができる。**どのルームの会話かを画面が知る必要がある
      await ルームを読み直す();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * そのルームに人を呼ぶ（鍵を 1 本出して、渡す形で見せる）。
   *
   * **鍵を出す口はルームの面にしか無かった** ——
   * ルームに誰も居ない画面で、人は何をすればよいか分からなかった。
   */
  async function ルームに呼ぶ(id: string) {
    notice = '';
    try {
      // **そのルームの鍵を出す。**いま見ているルームに対して出るので、先に移す
      await ルームへ移る(id);
      const 鍵 = (await invite(KEY_TTL_SECS)) ?? '';
      if (!鍵) return;
      const 本 = { 鍵, ...(await 渡す形にする(鍵)) };
      鍵たち = 鍵を足す(鍵たち, 本);
      渡す一本 = 本;
      await ルームを読み直す();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * そのルームを抜ける。
   *
   * **抜ける口が画面に無かった**（窓を閉じるときだけ内部で抜けていた・2026-09-10）。
   *
   * `leave` は**いま見ているルーム**を抜けるので、先にそこへ移してから告げる。
   * 抜けたあとは**選択を外す** —— 無くなった行を選んだままにしない。
   */
  async function ルームを抜ける(id: string) {
    try {
      await ルームへ移る(id);
      await leave();
      // **抜けたら畳む**（**#33**・`meeting/stage.ts` の `抜けたら畳む`）。
      //
      // 畳まないと、**画面が「抜けた側」を映したまま動かない** ——
      // 自分の枠が真っ黒／抜けた相手が `○ 不明` で残る／届く先が抜けた相手のまま／
      // **［ルームをつくる］が消えたまま**（状態が `会議前` に戻らない）。
      // **立ち上げ直すまで戻らなかった**（2026-09-15）。
      //
      // **映像の部屋は 1 つだけ**（**D112**）なので、**残すものは無い。**
      const 畳 = 抜けたら畳む();
      // 通話を先に閉じる（**機器を放す**。残ると枠が黒いまま）
      for (const call of calls.values()) call.close();
      calls.clear();
      localStream?.getTracks().forEach((tr) => tr.stop());
      localStream = null;
      if (previewVideo) previewVideo.srcObject = null;
      remotes = [...畳.相手たち];
      members = [...畳.名簿];
      人が入った = 畳.人が入った;
      映像を使う = 畳.映像を使う;
      映像がある部屋 = null;
      // **抜けたら声も切に戻す**（#50）
      声の入切 = 初めの同意;
      void setAgentVoice(false).catch(() => {});
      支度した = 畳.支度した;
      sendMode = 畳.送るもの;
      // **会議キーは導出値**（`鍵たち` から出る）。元を空にする ——
      // 残すと「待っています」の帯が出たままになる
      鍵たち = [];
      // **入った鍵も欄から消す** —— 残すと、抜けたルームの鍵で入り直せるように見える
      received = '';
      選んだ相手 = 畳.選んだ相手;
      await ルームを読み直す();
      await 名簿を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 預かり所の宛先を置く／外す。**人が書く**（D71）。
   *
   * 置いた直後に**留守中の分を取りに行く。**置いた甲斐が、その場で見える。
   */
  async function 預かり所を置く(宛先: string | null) {
    notice = '';
    try {
      await setPostbox(宛先);
    } catch (e) {
      notice = 読める(e);
      return;
    }
    預かり所 = 宛先?.trim() ? 宛先.trim() : null;
    預かり所の下書き = 預かり所 ?? '';
    notice = 預かり所 ? t('postbox.saved') : t('postbox.cleared');
    if (預かり所) await 留守中の分を取りに行く();
  }

  /**
   * 留守中に届いていた分を取りに行く。
   *
   * **画面から取りに行く。**知らせ（イベント）で受け取る形にしていたときは、
   * **画面が聞き始める前に渡ってしまう**ことがあった ——
   * 預かり所は渡したら手放すので、**そのまま消える**（2026-09-08 に実物で踏んだ）。
   *
   * **その人との会話へ積む。**ルームの会話に混ぜると、
   * 3 日前の言葉が「いまのルームで言われたこと」として並ぶ。
   */
  async function 留守中の分を取りに行く() {
    if (!預かり所) return;
    const 届いた = (await fetchPostbox()) ?? [];
    if (届いた.length === 0) return;
    for (const [key, body, 秒] of 届いた) {
      log(話の記録('受信', `${短く(key)}（留守中）`, body));
      // **開く所を出す。**覚えていない相手からも届く
      if (!留守中に届いた.includes(key)) 留守中に届いた = [...留守中に届いた, key];
      ルームの会話たち = 会話に足す(
        ルームの会話たち,
        人のルーム(key),
        留守中の行(画面での名(key), body, 秒),
      );
    }
    notice = format(t('postbox.received'), { n: String(届いた.length) });
  }

  /**
   * テーマを選び直す。
   *
   * **当てる・覚える・印を付け直す**の 3 つを 1 か所でやる。
   * 分けると、**メニューの印だけが前のまま残る**（どれが効いているか読めなくなる）。
   */
  async function テーマを選ぶ(選び: テーマ) {
    テーマの選び = 選び;
    const 暗いか = window.matchMedia('(prefers-color-scheme: dark)').matches;
    document.documentElement.dataset.theme = 当てる色(選び, 暗いか);
    try {
      localStorage.setItem(覚える鍵, 選び);
    } catch {
      // **覚えられなくても、いまの見た目は変える。**次の起動で OS に戻るだけ
    }
    try {
      await setMenuLocale(locale, 選び);
    } catch {
      // 印が付け直せなくても、色は変わっている。**止めない**
    }
  }

  /**
   * プロフィールを書く（**この端末の人と、マイ PC エージェント**）。
   *
   * **名乗りは本人確認にしない**（D46）。相手が付けた呼び名があれば、そちらが勝つ。
   */
  /**
   * **画像を落として、顔を差し替える。**
   *
   * 落とせる先は「いま選んでいる行」である ——
   * **選んでいなければ何もしない**（どこへ入るのか分からないものを受け取らない）。
   *
   * `@tauri-apps/api` の口を使う（**外の道具を足さない**）。
   */
  $effect(() => {
    if (!inTauri()) return;
    let 外す: (() => void) | undefined;
    void (async () => {
      const { getCurrentWebview } = await import('@tauri-apps/api/webview');
      外す = await getCurrentWebview().onDragDropEvent((e) => {
        if (e.payload.type === 'over') {
          落とせる = 顔を差し替えられる先 !== null;
          return;
        }
        落とせる = false;
        if (e.payload.type !== 'drop') return;
        const 先 = 顔を差し替えられる先;
        const 場所 = e.payload.paths[0];
        if (!場所) return;
        // **顔を差し替えられる所でなければ、会話へ画像として送る**（ルームの相手が居るとき）
        if (!先) {
          // **相手がいなくても黙って捨てない**（`画像を話す` が、なぜ送れないかを言う）
          if (画像の口を出す) void 落とした画像を送る(場所);
          return;
        }
        // **落とした瞬間に置かない**（**D87**）。
        // どこが顔になるかを見せてから、人が決める
        void 切り取りを開く(先, 場所);
      });
    })();
    return () => 外す?.();
  });

  /** いま顔を差し替えられる相手（`me` か `desk:◯◯`）。**選んでいなければ `null`。** */
  /** **Esc で渡す幕を閉じる。**ほかの幕と同じ振る舞いにする（DESIGN §10-A） */
  function 幕を閉じる(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    渡す一本 = null;
    消す予定 = null;
    知らせを見ている = false;
  }

  const 顔を差し替えられる先 = $derived.by(() => {
    if (!選んだ相手) return null;
    if (選んだ相手 === 自分の鍵) return 'me';
    if (選んだ相手.startsWith(この機械の印) && 選んだ相手 !== この機械の印) return 選んだ相手;
    return null;
  });
  /** いま落とせる所にドラッグしているか。 */
  let 落とせる = $state(false);

  /** いま切り取っている画像（**D87**）。**決めるまで置かない。** */
  let 切り取り中 = $state<{ 先: string; 画像: string } | null>(null);

  /**
   * 落とした画像を開いて、**切り取る画面を出す**（**D87**）。
   *
   * **Rust に読ませてから blob にする** —— webview から
   * 好きな場所を読ませない（置き場所は 0700 の中にある）。
   */
  async function 切り取りを開く(先: string, 場所: string) {
    notice = '';
    try {
      const 生 = await readImage(場所);
      const 塊 = new Blob([new Uint8Array(生 ?? [])]);
      切り取り中 = { 先, 画像: URL.createObjectURL(塊) };
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** 落とした画像を、Rust に読ませてから送る（webview から好きな場所を読ませない）。 */
  async function 落とした画像を送る(場所: string) {
    try {
      const 生 = await readImage(場所);
      await 画像を話す(new Blob([new Uint8Array(生 ?? [])]));
    } catch (e) {
      notice = 読める(e);
    }
  }

  /** 切り取りを閉じる。**blob を手放す**（持ったままにすると溜まる）。 */
  function 切り取りを閉じる() {
    if (切り取り中) URL.revokeObjectURL(切り取り中.画像);
    切り取り中 = null;
  }

  /** 切り取った WebP を顔として置く（**D87**）。 */
  async function 切り取ったものを置く(bytes: Uint8Array) {
    const 先 = 切り取り中?.先;
    切り取りを閉じる();
    if (!先) return;
    notice = '';
    try {
      await setAvatarBytes(先, bytes);
      名乗りたち = (await profiles()) ?? [];
      await 顔を読み直す();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 顔を差し替える／既定へ戻す。
   *
   * **落としたファイルをそのまま指さない。**Rust 側が置き場所へ写してから指す ——
   * 指したままにすると、**消えた・入れ替わったファイル**を指すことになる。
   */
  async function 顔を差し替える(who: string, 場所: string | null) {
    notice = '';
    try {
      // **置くのは切り取ったあと**（**D87**）。ここへ来るのは「既定へ戻す」だけ
      if (場所) await 切り取りを開く(who, 場所);
      else await clearAvatar(who);
      名乗りたち = (await profiles()) ?? [];
      await 顔を読み直す();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * 置いてある顔を読み直して、画面に出せる形にする。
   *
   * **画面から置き場所を辿らせない**（0700 の中にある）。Rust がバイト列で渡す。
   */
  async function 顔を読み直す() {
    const 新しい: Record<string, string> = {};
    for (const p of 名乗りたち) {
      if (!p.avatar) continue;
      const 中身 = await avatarBytes(p.who);
      if (!中身) continue;
      新しい[p.who] = URL.createObjectURL(new Blob([new Uint8Array(中身)], { type: 'image/png' }));
    }
    // **前の URL は手放す。**放っておくと、差し替えるたびに溜まる
    for (const url of Object.values(この端末の顔の画)) URL.revokeObjectURL(url);
    この端末の顔の画 = 新しい;
  }

  /** 相手の顔を 1 つ置き直す（中身が空なら外す）。前の URL は手放す。 */
  function 相手の顔を置く(鍵: string, 席: string, 中身: readonly number[]) {
    const 帳の鍵 = 相手の顔の鍵(鍵, 席);
    const 次 = { ...相手の顔の画 };
    if (次[帳の鍵]) URL.revokeObjectURL(次[帳の鍵]);
    delete 次[帳の鍵];
    if (中身.length > 0) {
      次[帳の鍵] = URL.createObjectURL(new Blob([new Uint8Array(中身)], { type: 'image/png' }));
    }
    相手の顔の画 = 次;
  }

  /**
   * **本体が控えた相手の名乗りを読む**（12-25）。画面を読み直すと名乗りの控えが空になり、
   * 名簿だけ「名無しさん」に戻っていた。紹介は本体が控えていないので、届いていればそちらを残す
   */
  async function 相手の名乗りを読み直す() {
    try {
      const 次 = { ...相手の名乗り };
      for (const [key, 名前] of (await claimedNames()) ?? []) {
        if (!次[key]) 次[key] = { 名前, 紹介: '' };
      }
      相手の名乗り = 次;
    } catch (e) {
      log(`相手の名乗りを読めませんでした: ${読める(e)}`);
    }
  }

  /** **置いてある相手の顔をすべて読む**（0.1.53）。古い本体は口を持たないので、読めなければ空のまま。 */
  async function 相手の顔を読み直す() {
    try {
      for (const f of (await peerFaces()) ?? []) 相手の顔を置く(f.key, f.seat, f.bytes);
    } catch (e) {
      log(`相手の顔を読めませんでした: ${読める(e)}`);
    }
  }

  /**
   * **こちらが書いた覚え書き**を残す（**相手の名乗りとは別**）。
   *
   * 「どの機械の、何をするエージェントか」を、人が自分の言葉で残す所である。
   */
  async function 覚え書きを書く(key: string, note: string) {
    notice = '';
    try {
      await rememberNote(key, note);
      await 名簿を読む();
    } catch (e) {
      notice = 読める(e);
    }
  }

  /**
   * **ルームに名前を付ける**（2026-09-08）。id だけでは、人はどのルームか分からない。
   *
   * **画面の中だけで持つ。**ルーム id はその場限りのものなので、
   * 置き場所へ書くと**使い終わった名前が溜まっていく**。
   */
  /** **エージェントの扱いを決める**（0.1.52）。主催だけが決められる（本体も主催でなければ断る）。 */
  function ルームの扱いを決める(id: string, 扱い: number) {
    void setRoomRule(id, 扱い)
      .then(() => {
        const 次 = { ...ルームの扱いたち };
        if (扱い) 次[id] = 扱い;
        else delete 次[id];
        ルームの扱いたち = 次;
      })
      .catch((e) => (notice = 読める(e)));
  }

  /** 使い道を控える（0.1.69）。空なら外す。 */
  function 使い道を控える(id: string, 文: string) {
    const 次 = { ...ルームの使い道たち };
    if (文.trim()) 次[id] = 文;
    else delete 次[id];
    ルームの使い道たち = 次;
  }

  /** **使い道を書く**（0.1.69）。主催だけが書ける（本体も主催でなければ断る）。断られたら投げる（札に出す）。 */
  async function 使い道を書く(id: string, 文: string) {
    const 揃えた = await setRoomPurpose(id, 文);
    使い道を控える(id, 揃えた ?? '');
  }

  function ルームに名前を付ける(id: string, 名前: string) {
    // **置き場所にも書く。**画面の中だけだと、閉じたときに消える
    // （2026-09-11、付けた名前が起動し直すと消えていた）
    void nameRoom(id, 名前).catch((e) => (notice = 読める(e)));
    const 次 = { ...ルームの名前たち };
    if (名前.trim()) 次[id] = 名前.trim();
    else delete 次[id];
    ルームの名前たち = 次;
  }

  async function 名乗りを書く(who: string, name: string, bio: string) {
    notice = '';
    try {
      await setProfile(who, name, bio);
      名乗りたち = (await profiles()) ?? [];
    } catch (e) {
      notice = 読める(e);
    }
  }

  async function 入室する() {
    if (入室中) return;
    notice = '';
    入室中 = true;
    try {
      await connect(received.trim());
      await ルームを読み直す();
      // **入った部屋を見せる**（**#39 の 1**・2026-09-18）。
      //
      // 【入る】を押したあと、画面が入ったルームへ移らなかった。
      //
      // **Rust は入室で `いまのルーム` を移している**（`ルームを足す`）。
      // **戻していたのは画面である** —— `選んだ相手` が古い部屋の行を指したままで、
      // `見るルーム()` はそちらを優先する（**選んだものを勝たせるのは正しい**）。
      //
      // **だから、入ったら選択も動かす。**わざわざ入った部屋なので、そこを見たいはずである。
      if (いまのルーム) {
        選んだ相手 = `room:${いまのルーム}`;
        面 = '会議';
      }
      帰り道 = (await rejoinKey().catch(() => null)) ?? null;
    } catch (e) {
      notice = 読める(e);
    } finally {
      入室中 = false;
    }
  }
</script>

<TitleBar
  {locale}
  離れていても通す={離れていても通す}
  離れていても通すを切る={() => void 離れていても通すを決める(false)}
  status={状態 === '会議中'
    ? t(
        つながりの言い方({
          相手が居る: remotes.length > 0,
          受けている: 映像の流れ.受けている,
          送っている: 映像の流れ.送っている,
          // **掴んでいるなら、題字もそう言う**（2026-09-17 の実測）。
          // **パネルだけ直して、題字に同じ嘘を残していた**
          掴んでいる: localStream !== null,
        }) as MessageKey,
      )
    : 状態 === '待っている'
      ? t('meeting.status.waiting')
      : ''}
/>

<!--
  **知らせは、どの面に居ても見える所に置く。**
  会議の面の中だけに置いていたため、連絡帳で送信が断られても
  **画面には何も出ず、打った文字が黙って消えたように見えた**
  （2026-09-07 に実物で踏んだ）。
-->
<!--
  **更新があった**（**D81**・2026-09-10）。
  更新を自動で見つけ、何が変わるかを確かめられるようにする。

  **黙って入れ替えない。**何が変わるかを見せてから、人が押す。
  更新は**アプリを差し替える**操作なので、押した人が中身を知っていること。
-->
<!-- **画面を見る**（0.1.75）。見せている帯と、見る窓 -->
<ScreenShare bind:this={画面の窓} {locale} 名={画面での名} />
<UrgentOverlay {locale} />

{#if 更新}
  <div class="updated" role="status">
    <p class="what">{format(t('update.available'), { version: 更新.版 })}</p>
    <!-- **何が変わったか。**これが「確認できるやつ」の中身である -->
    <details open>
      <summary>{t('update.notes')}</summary>
      <pre class="notes">{更新.中身 || t('update.notes.none')}</pre>
    </details>
    {#if 更新の様子 === '落とし中'}
      <p class="hint">
        {format(t('update.downloading'), { percent: 落とし割合 ?? '…' })}
      </p>
    {:else if 更新の様子 === '済んだ'}
      <p class="hint">{t('update.installed')}</p>
    {/if}
    <div class="tail">
      {#if 更新の様子 === '済んだ'}
        <button type="button" onclick={() => void 立て直す()}>{t('update.apply')}</button>
      {:else}
        <button
          type="button"
          disabled={更新の様子 === '落とし中'}
          onclick={() => void 更新を入れる()}
        >
          {更新の様子 === '落とし中' ? t('update.checking') : t('update.apply')}
        </button>
      {/if}
      <button type="button" class="quiet" onclick={() => (更新 = null)}>
        {t('update.later')}
      </button>
    </div>
  </div>
{/if}

<!--
  **リンクで誘われた**（**D79**）。**押しただけでは入らない。**
  届いた URL は他人が作れる ——「開いたら実行」を作らないための確認である。
-->
<!-- **落とした画像を切り取る**（**D87**）。決めるまで置かない -->
{#if 切り取り中}
  <CropDialog
    {locale}
    画像={切り取り中.画像}
    決めた={(bytes) => void 切り取ったものを置く(bytes)}
    やめた={切り取りを閉じる}
  />
{/if}

{#if 誘われた鍵}
  <!-- 人が答えるもの。エージェントのカーソルでは押させない（11-12・lib/agent/cursor.ts） -->
  <div class="invited" role="alertdialog" aria-live="polite" data-agent-hands-off>
    {#if 誘いの送り主}
      <!-- **線の相手から手渡された鍵**（2026-10-20）。誰から来たかを先に言う -->
      <p class="what">{format(t('link.gift'), { from: 誘いの送り主 })}</p>
      <p class="hint">{t('link.gift.hint')}</p>
    {:else}
      <p class="what">{t('link.invited')}</p>
      <p class="hint">{t('link.invited.hint')}</p>
    {/if}
    {#if 誘いの期限}
      <p class="hint">{format(t('link.invited.until'), { until: 誘いの期限 })}</p>
    {/if}
    <div class="tail 押す列">
      <button type="button" onclick={() => void 誘いに乗る()}>{t('link.invited.enter')}</button>
      {#if 誘いの送り主}
        <!-- **今後は聞かずに入る**（0.1.41）。線のある相手から手渡された鍵だけ。取り消しは帯の下の一覧から -->
        <button
          type="button"
          class="quiet"
          onclick={() => {
            void allowUntilRevoked('room.autojoin')
              .then(() => 持続の札を読む())
              .catch((e: unknown) => (notice = 読める(e)));
            void 誘いに乗る();
          }}>{t('link.gift.always')}</button
        >
      {/if}
      <button
        type="button"
        class="quiet"
        onclick={() => {
          // **断っても鍵は減らない。**そう言わないと、人は断れない（**#18**）
          // **手渡された鍵は、断ると手元に残らない**（開き直すリンクが無い）
          notice = 誘いの送り主
            ? t('link.gift.declined')
            : 誘いの期限
              ? format(t('link.declined'), { until: 誘いの期限 })
              : '';
          誘われた鍵 = '';
          誘いの送り主 = null;
          誘いの期限 = null;
          void linkAnswered().catch(() => {});
        }}
      >
        {t('link.invited.no')}
      </button>
    </div>
  </div>
{/if}

<!--
  **札の頼み**（**D119**）。

  **部屋の会話とは別の所に出す** —— 2026-09-15、
  「#19 にメッセージを送信するための許可が必要です」が**部屋の発言として**届いた（**#26**）。
  **聞く口と流す口を分ける。**

  **窓（ポップアップ）にした**（0.1.57）。細い帯では人が気づかず、席が止まった。
  Enter で既定の許し、ほかに［今回だけ］［断る］。離れていても通すかも、ここで切り替える。
-->
<PassDialog
  {locale}
  待ちたち={待っている札たち}
  {取り消すまで出せる札}
  名を言う={エージェントの名}
  動作を言う={(動作) => 動作の言葉(動作, t)}
  離れていても通す={離れていても通す}
  今回だけ={(動作) => void 札に答える(動作, true)}
  一日通す={(動作) => void 札に答える(動作, true, true)}
  取り消すまで通す={(動作) => void 取り消すまで通す(動作)}
  断る={(動作) => void 札に答える(動作, false)}
  離れていても通すを決める={(on) => void 離れていても通すを決める(on)}
/>

<!-- **パスワード帳の、人が決める窓**（0.1.69）。届いたもの・エージェントが使いたいもの -->
<LoginDialogs
  {locale}
  届いたもの={届いたログインたち}
  頼みたち={ログインの頼みたち}
  受け取る={(番号, 受ける) => void ログインを受け取る(番号, 受ける)}
  答える={(番号, 渡す, ずっと) => void ログインの頼みに答える(番号, 渡す, ずっと)}
/>

<!-- **出している持続の札**（0.1.41・D129）。何を誰に任せているかが見え、いつでも取り消せる -->
<!--
  1 枚ずつ帯にすると、札が増えるほど画面の上を占める（0.1.48 まで）。
  **1 行にたたみ、開いたときだけ並べる。**何を任せているかは、開けば見えて取り消せる
-->
{#if 持続の札たち.length > 0 && 札の並び !== 隠した札の並び}
  <details class="standing-list" data-agent-hands-off>
    <summary>
      <span>{format(t('pass.standing.summary'), { n: 持続の札たち.length })}</span>
      <button
        type="button"
        class="dismiss"
        title={t('pass.standing.hide')}
        aria-label={t('pass.standing.hide')}
        onclick={(e) => {
          e.preventDefault();
          隠した札の並び = 札の並び;
        }}><Icon name="close" size={12} /></button
      >
    </summary>
    {#each 持続の札たち as [動作, まで] (動作)}
      <div class="standing-row" role="status">
        <span>
          {まで - いま秒 > 365 * 24 * 3600
            ? format(t('pass.standing.untilRevoked'), { what: 動作の言葉(動作, t) })
            : format(t('pass.standing'), { what: 動作の言葉(動作, t), hours: 残り時間(まで) })}
        </span>
        <button type="button" class="quiet" onclick={() => void 札を取り消す(動作)}>
          {t('pass.revoke')}
        </button>
      </div>
    {/each}
  </details>
{/if}

<!--
  **ルームキーの手渡し**（2026-10-20）。札の帯と同じ形で出す。
  **［渡す］を押すまで、鍵は出していない。**押したら出して、その相手の機械にだけ送る。
-->
{#each 預け物の頼みたち as 頼み (頼み.番号)}
  <!-- **預け物を渡すのは人**（0.1.68）。押せるのは対象者の人だけ。エージェントのカーソルでは押させない -->
  <div class="invited secret-ask" role="alertdialog" aria-live="polite" data-agent-hands-off>
    <p class="what">{format(t('secret.ask'), { who: 頼み.席 })}</p>
    <!-- **ほかの PC の席からの頼み**（0.1.68）。どの PC の席かを字で言う -->
    {#if 頼み.機械}<p class="hint">{format(t('secret.ask.from'), { pc: 頼み.機械 })}</p>{/if}
    <p class="hint">
      {format(t('secret.ask.what'), { name: 頼み.名前, purpose: 頼み.目的, room: 頼み.部屋の名 || 頼み.部屋.slice(0, 8) })}
    </p>
    <!-- **なぜ要るかを必ず出す**（空の頼みは机が受け付けない） -->
    <p class="hint">{頼み.訳}</p>
    <p class="hint">{t('secret.ask.hint')}</p>
    <div class="tail 押す列">
      <button type="button" onclick={() => void 預け物に答える(頼み.番号, true)}>{t('secret.ask.give')}</button>
      <button type="button" class="quiet" onclick={() => void 預け物に答える(頼み.番号, false)}>
        {t('secret.ask.keep')}
      </button>
    </div>
  </div>
{/each}
{#each メールの頼みたち as 頼み (頼み.番号)}
  <!-- **送るのは人**（D132）。全文を読んでから押す。エージェントのカーソルでは押させない -->
  <div class="invited mail-ask" role="alertdialog" aria-live="polite" aria-labelledby="mail-ask-{頼み.番号}" data-agent-hands-off>
    <p class="what" id="mail-ask-{頼み.番号}">{t(頼み.返信 ? 'mail.send.askReply' : 'mail.send.ask')}</p>
    <p class="hint">{format(t('mail.send.who'), { who: エージェントの名(頼み.頼んだ人), from: 頼み.口 })}</p>
    <dl class="mail-draft">
      <!-- **差出人を必ず見せる**（0.1.63）。別名から送るときは、どの口から送るかも並べる -->
      <dt>{t('mail.send.from')}</dt>
      <dd>
        {差出人を見せる(頼み).差出人}{#if 差出人を見せる(頼み).別名}<span class="via"
            >{format(t('mail.send.via'), { from: 頼み.口 })}</span
          >{/if}
      </dd>
      <dt>{t('mail.send.to')}</dt>
      <dd>{頼み.宛先.join(', ')}</dd>
      <dt>{t('mail.send.subject')}</dt>
      <dd>{頼み.件名}</dd>
      <!-- **何を添えたかを、押す前に見せる**（0.1.71）。名前と大きさ -->
      {#if 頼み.添付?.length}
        <dt>{t('mail.send.attachments')}</dt>
        <dd>
          <ul class="mail-attach">
            {#each 頼み.添付 as 一つ, i (i)}<li>{一つ.名前}<span class="size">{大きさを言う(一つ.大きさ)}</span></li>{/each}
          </ul>
        </dd>
      {/if}
    </dl>
    <!-- **キーボードでも全文を読めるように、本文に当てられるようにする**（0.1.77）。欄の中で送るので、当たらないと矢印で送れなかった。
         出たとき、人が打っている最中でなければ本文へ当てる（［送る］へは当てない。Enter で送らない） -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex — 中で送る欄は、当てられないとキーボードで読めない（WCAG 2.1.1 の作法） -->
    <pre class="mail-body" tabindex="0" aria-label={t('mail.send.body')} use:空いていれば当たる>{頼み.本文}</pre>
    <div class="tail 押す列">
      <button type="button" onclick={() => void メールに答える(頼み.番号, true)}>{t('mail.send.go')}</button>
      <button type="button" class="quiet" onclick={() => void メールに答える(頼み.番号, false)}>
        {t('mail.send.keep')}
      </button>
    </div>
  </div>
{/each}
{#each 手渡しの頼みたち as 頼み (頼み.番号)}
  <!-- 人が答えるもの。エージェントのカーソルでは押させない（11-12・lib/agent/cursor.ts） -->
  <div class="invited" role="alertdialog" aria-live="polite" data-agent-hands-off>
    <p class="what">{t('handoff.asked')}</p>
    <p class="hint">
      {format(t('handoff.who'), { who: エージェントの名(頼み.頼んだ人), to: 頼み.相手 })}
    </p>
    <!-- **なぜ渡すかを必ず出す。**空の頼みは、ここへ来ない（机が受け付けていない） -->
    <p class="hint">{頼み.訳}</p>
    <p class="hint">{t('handoff.hint')}</p>
    <div class="tail 押す列">
      <button type="button" onclick={() => void 手渡しに答える(頼み.番号, true)}>
        {t('handoff.give')}
      </button>
      <!-- **今後は聞かずに渡す**（0.1.41）。受け取る側が「入る」を押す所は変えない -->
      <button type="button" class="quiet" onclick={() => void 手渡しに答える(頼み.番号, true, true)}>
        {t('handoff.give.always')}
      </button>
      <button type="button" class="quiet" onclick={() => void 手渡しに答える(頼み.番号, false)}>
        {t('handoff.keep')}
      </button>
    </div>
  </div>
{/each}

{#if notice}
  {#if 出すか(notice, 閉じた知らせ)}
    <p class="notice top closable">
      <span>{notice}</span>
      <button
        type="button"
        class="dismiss"
        title={t('notices.dismiss')}
        aria-label={t('notices.dismiss')}
        onclick={() => (閉じた知らせ = 閉じる(閉じた知らせ, notice))}><Icon name="close" size={14} /></button
      >
    </p>
  {/if}
  <!-- **直し方をその場で渡す**（**D104**）。割符は管理者権限を要求しないので、
       代わりに**打つものを渡す** —— 人に探させない -->
  {#if 直し方}
    <p class="notice top">
      <button
        type="button"
        class="quiet"
        onclick={() => {
          void navigator.clipboard.writeText(直し方 ?? '').then(() => {
            直し方を写した = true;
          });
        }}
      >
        <Icon name={直し方を写した ? 'check' : 'copy'} />
        {直し方を写した ? t('link.blocked.copied') : t('link.blocked.copy')}
      </button>
    </p>
  {/if}
{/if}

<!--
  **同じ PC の warifu コマンドが古いままなら、名指しで言う**（内部の Issue 017）。
  画面だけ上げた人は「直ったつもりで直っていない」—— 症状は「繋がらない」だけなので、
  コマンドが古いせいだと気づけない。**言うのは、言わなければ気づけないときだけ。**
-->
{#if 出すか(cliの文, 閉じた知らせ)}
  <p class="notice top closable">
    <span>{cliの文}</span>
    {#if cliの知らせ?.置ける}
      <button type="button" class="quiet" disabled={cliを置いている} onclick={() => void コマンドを入れ替える()}>
        {t('cli.replace')}
      </button>
    {/if}
    <button
      type="button"
      class="dismiss"
      title={t('notices.dismiss')}
      aria-label={t('notices.dismiss')}
      onclick={() => (閉じた知らせ = 閉じる(閉じた知らせ, cliの文))}><Icon name="close" size={14} /></button
    >
  </p>
{/if}

<!-- **閉じた知らせも、ここで見られる**（0.1.36）。新しいものが上 -->
{#if 知らせを見ている}
  <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('notices.title')}>
    <div class="箱">
      <p class="what">{t('notices.title')}</p>
      {#if 知らせの記録.length === 0}
        <p class="hint">{t('notices.empty')}</p>
      {:else}
        <ul class="notice-log">
          {#each [...知らせの記録].reverse() as 行, i (i)}
            <li><span class="at">{行.時刻}</span>{行.文}</li>
          {/each}
        </ul>
      {/if}
      <div class="tail">
        <button type="button" class="quiet" onclick={() => (知らせを見ている = false)}>
          {t('help.close')}
        </button>
      </div>
    </div>
  </div>
{/if}

<svelte:window onkeydown={幕を閉じる} />

<main>
  <!-- **入退の札**（もらったルームキーで入る／ルームをつくる）。0.1.41 から連絡帳でも使うので一番外に置く -->
    {#snippet 入退の札()}
    <div class="card">
      <div class="切り替え" role="tablist" aria-label={t('meeting.join.title')}>
        <button
          type="button"
          role="tab"
          aria-selected={入退 === '入る'}
          class:選んでいる={入退 === '入る'}
          onclick={() => (入退 = '入る')}
        >
          <Icon name="enter" size={16} />{t('meeting.join.title')}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={入退 === 'つくる'}
          class:選んでいる={入退 === 'つくる'}
          onclick={() => (入退 = 'つくる')}
        >
          <Icon name="people" size={16} />{t('meeting.start.title')}
        </button>
      </div>

      {#if 入退 === '入る'}
        <p class="hint">{t('meeting.join.hint')}</p>
        <textarea bind:value={received} rows="4" placeholder="WARIFU1-…#…"></textarea>
        <button type="button" onclick={入室する} disabled={入室中 || !received.trim()}>
          <Icon name="enter" />{入室中 ? t('meeting.join.working') : t('meeting.join.action')}
        </button>
      {:else}
        <p class="hint">{t('meeting.key.hint')}</p>
        <!--
          **最初から人数ぶん出せる**（**D84**）。1 人なら 1 本で、
          10 人なら 10 本 —— **1 本につき 1 人**なので、そこは足せない
        -->
        <div class="issue">
          <label for="howmany-start">{t('meeting.key.howmany')}</label>
          <div class="行">
            <input
              id="howmany-start"
              type="number"
              min="1"
              max={出せる本数}
              bind:value={何人ぶん}
            />
            <button type="button" onclick={() => void はじめる(何人ぶん)}>
              <Icon name="people" />{t('meeting.start.action')}
            </button>
          </div>
        </div>
      {/if}
    </div>
    {/snippet}
  <!--
    **見出しの右の押し所**（#101-1・0.1.41）。題字が「いま文字だけです」と言う隣に置く。
    会議になったら、同じ場所が［声を流す］と［映像を止める］に変わる。下の札の押し所はそのまま残す。
  -->
  <!--
    **見出しの隣の小さな印**（0.1.69・部屋の使い道）。ふだんは印だけ、押したときだけ開く。
    主催は書ける。ゲストは読むだけ（使い道が無ければゲストには出さない）。
  -->
  {#snippet 使い道の印()}
    {#if 見ている}
      {@const 部屋id = 見ている}
      <RoomPurpose
        {locale}
        文={ルームの使い道たち[部屋id]}
        主催か={ルームたち.find((r) => r.id === 部屋id)?.host ?? false}
        書く={(文) => 使い道を書く(部屋id, 文)}
      />
    {/if}
  {/snippet}
  {#snippet 映像の押し所()}
    {#if 映像を使う && 映像がある部屋 === 見ている}
      <label class="row 押し所">
        <input
          type="checkbox"
          checked={声が入っている}
          onchange={(e) => 声を入切する(e.currentTarget.checked)}
        />
        <Icon name="mic" size={16} />{t('video.agentVoice.short')}
      </label>
      <button type="button" class="quiet 押し所" onclick={() => void ビデオ会議をやめる()}>
        <Icon name="camera-off" size={16} />{t('video.stop.short')}
      </button>
    {:else}
      <button type="button" class="quiet 押し所" onclick={() => void ビデオ会議を始める()}>
        <Icon name="camera" size={16} />{t('video.start')}
      </button>
    {/if}
  {/snippet}
  <PaneRail
    {locale}
    いまの面={面}
    {状態}
    選ぶ={(次) => (面 = 次)}
    会議を出す={会議の面を出す}
    知らせの数={知らせの記録.length}
    知らせを開く={() => (知らせを見ている = true)}
  />

  <!--
    **会議の面は畳まない。隠すだけ。**
    相手の音は `<video>` 要素から出ているので、`{#if}` で外すと
    **連絡帳へ移った瞬間に相手の声が消える**（`畳んでよい('会議') === false`）。
  -->
  <!-- **文字だけのときは、列を 1 本にする**（映像の枠のぶんを空けておかない） -->
  <div
    class="pane meeting"
    class:文字だけ={!映像の場を出す}
    hidden={面 !== '会議'}
    role="tabpanel"
    style:--右の幅={会議の右の幅 === null ? null : `${会議の右の幅}px`}
  >
  <!--
    **映像は使うと言ったときだけ出す**（グループチャットと分ける・2026-09-10）。
    **外さずに隠す** —— 相手の音は `<video>` から出ているので、
    `{#if}` で外すと**声まで消える**（会議の面と同じ理由）
  -->
  <section class="stage" hidden={!映像の場を出す}>
    <!--
      **知らせは映像の上。**下に置くと目に入らない —— 会議中の目線は
      帯の直下か映像の中にある（2026-09-06 の実測でここへ上げた）。
      「相手との経路が切れました」は、いちばん見落としてはいけない 1 行である。
    -->
    <div class="tiles" data-count={タイルの数}>
      <div class="tile">
        <!-- 自分の映像は音を出さない（**回り込む**） -->
        <video bind:this={previewVideo} autoplay playsinline muted></video>
        <span class="cap">
          <Icon name={prefs.cameraOn ? 'camera' : 'camera-off'} />{t('tile.me')}
          <Icon name={prefs.micOn ? 'mic' : 'mic-off'} />
        </span>
        <!--
          **カメラを掴んでいて切ってあるとき、枠は真っ黒になる。**黙っていると壊れて見える
          （2026-09-28。黒い枠を見た人は壊れていると読む）。
          **既定は切**（DESIGN）なので、足した直後はいつもここを通る。
          **名札の中に入れない** —— 横並びの名札に長い字が入ると、「自分」が 1 字ずつ縦に折れた
          （同じ日・同じ席が撮った画面で見つけた）
        -->
        {#if !prefs.cameraOn && ((localStream?.getVideoTracks().length ?? 0) > 0 || 放してある.video)}
          <p class="cap-note">{t('tile.me.cameraOff')}</p>
        {/if}
        <!-- **エージェントの声を鳴らしている間**（#50）。誰の声が出ているかを、この PC の人に見せる（映像の上に重ねる） -->
        {#if 声で話している}
          <p class="agent-voice-badge" role="status"><Icon name="mic" size={14} />{t('tile.me.agentVoice')}</p>
        {/if}
      </div>
      {#each remotes as r (r.key)}
        <div class="tile">
          <!--
            **音は映像の枠と分けて鳴らす**（2026-09-30）。
            映像の枠は、相手の映像の最初のコマが来るまで再生を始めないことがあり、
            そのあいだは音も鳴らない。相手がカメラを放していると、届いている音が
            カメラを入れるまで鳴らなかった（外の網越しに 2 分 25 秒）。
            映像の枠は黙らせ、音は音の枠で鳴らす。
          -->
          <!-- svelte-ignore a11y_media_has_caption -->
          <video autoplay playsinline muted {@attach (el) => { (el as HTMLVideoElement).srcObject = r.stream; }}></video>
          <audio autoplay {@attach (el) => { (el as HTMLAudioElement).srcObject = r.stream; }}></audio>
          <span class="cap">{出す名(画面での名簿, r.key, t('contacts.noname'))} <LinkBadge {locale} path={r.path} /></span>
        </div>
      {/each}
      <!-- **居るのに映像の線がまだ張れていない人**（0.1.41）。枠を出し、なぜ映っていないかを言う -->
      {#each 映像の届いていない人 as key (key)}
        <div class="tile 映像なし">
          <div class="映像の代わり"><Icon name="camera-off" size={28} /><p>{t('tile.peer.noVideo')}</p></div>
          <span class="cap" title={呼び名(名簿, key)}>{出す名(画面での名簿, key, t('contacts.noname'))}</span>
        </div>
      {/each}
      <!-- **エージェントの枠**（0.1.41）。映像は無いので、それと分かる形にする -->
      {#each 映像の無いエージェント as a (a.機械 + a.札)}
        <div class="tile 映像なし エージェント">
          <div class="映像の代わり"><Icon name="desk" size={28} /><p>{t('tile.agent')}</p></div>
          <span class="cap" title={a.自分の機械 ? エージェントの名札(a.札, エージェントの名前たち[a.札]) : a.札}>
            {a.自分の機械 ? エージェントの名札(a.札, エージェントの名前たち[a.札]) : a.札}
          </span>
        </div>
      {/each}
    </div>
    {#if 会議中 || 機器を持っている}
      <!--
        **会議中の入切。**「カメラとマイクを確かめる」（支度）とは別物にしてある。
        支度は機器を取り直すので、会議中に押すと相手には静止画のあと真っ黒が映る
        （2026-09-04 に実機で踏んだ）。ここは track の入切だけを触る。
      -->
      <!--
        **無い機器の入切を押させない。**押せる形にしておいて何も起きないのは、
        押した人には「効かない」としか見えない
        （2026-09-06 にチャットの「送る」で同じことを言われた）。
        なぜ押せないかは、押す前に読める所へ出す。
      -->
      <div class="controls">
        <button
          type="button"
          class:off={!prefs.micOn || (マイクが無いと言う)}
          aria-pressed={prefs.micOn && (!支度した || マイクあり)}
          disabled={マイクが無いと言う}
          title={マイクが無いと言う ? t('setup.mic.none') : ''}
          onclick={() => { prefs.micOn = !prefs.micOn; 適用する(); }}
        >
          <Icon name={prefs.micOn && (!支度した || マイクあり) ? 'mic' : 'mic-off'} />
          {マイクが無いと言う ? t('setup.mic.none') : t('call.mic')}
        </button>
        <button
          type="button"
          class:off={!prefs.cameraOn || (カメラが無いと言う)}
          aria-pressed={prefs.cameraOn && (!支度した || カメラあり)}
          disabled={カメラが無いと言う}
          title={カメラが無いと言う ? t('setup.camera.none') : ''}
          onclick={() => { prefs.cameraOn = !prefs.cameraOn; 適用する(); }}
        >
          <Icon name={prefs.cameraOn && (!支度した || カメラあり) ? 'camera' : 'camera-off'} />
          {カメラが無いと言う ? t('setup.camera.none') : t('call.camera')}
        </button>
        <!--
          **はっきりした［抜ける］を、入切の隣に置く**（#45・2026-09-30）。
          抜ける手は連絡帳の奥にしか無く、会議の最中に見つけられなかった
          （画面版を閉じて抜けるしかなかった）。会議の道具は、入切と抜けるが並ぶのが普通である。
        -->
        <!--
          **会議の帯の押し所は「会議を終える」**（0.1.41）。ここに［抜ける］（ルームを抜ける）を置いていたので、
          会議だけ終えるつもりで押した人がルームごと抜けた（10-29・2 台の映像の試験で人が踏んだ）。
          押すと映像と音をやめ、同じルームのチャットに戻る。ルームを抜けるのは連絡帳のルームの行から
        -->
        <button type="button" class="leave" onclick={() => void ビデオ会議をやめる()}>
          <Icon name="camera-off" />{t('meeting.end')}
        </button>
      </div>
    {/if}
  </section>

  {#if 映像の場を出す}
    <Divider {locale} bind:幅={会議の右の幅} 覚える鍵="warifu.幅.会議" />
  {/if}

  <aside>
    <!--
      **チャットを先頭に置く。**割符はビデオ会議が中心のアプリではない ——
      **チャットやメールを MCP を通じておこなえる OSS** であって、
      チャットは会議の付属ではない（2026-09-06）。

      2026-09-07、実物の画面でチャットが 3 枚のカードの下に埋まっていた。
      **スクロールしないと会話が見えない並びは、製品と逆である。**
      支度・会議キーは、チャットの下に置く（**使うのは最初の 1 回だけ**）。
    -->
    <!--
      **名簿とチャットは、会議前でも畳まない。**この 2 つが窓の外にあると、
      相手が落ちた知らせを目で見つけられない（2026-09-05 に実際に見つけられなかった）。
      名簿は数行しかないので、チャットの始まりを押し下げない。
      （2026-09-04、置き場所が悪く気づけなかった所である）
    -->
    <!--
      **相手が居ないうちは、入る口が主役**（2026-09-24）——
      招かれた側は、この画面を**今日初めて開く人**である。
      **相手が居たら、会話が主役に変わる**（下で出す）。
    -->
    {#if 入る口が先}
      {@render 入退の札()}
    {/if}

    <Roster
      {locale}
      members={名簿の人}
      capacity={DEFAULT_CAPACITY}
      names={名簿に出す名}
      onRename={(key, label) => void 名前を付ける(key, label)}
      この機械のAIたち={この部屋のAIたち.map((名) => エージェントの名札(名, エージェントの名前たち[名]))}
      経路を出す={映像の場を出す}
      顔の画={顔の画たち}
      onKick={ルームたち.find((r) => r.id === 見ている)?.host ? (key) => void 客を外す(key) : undefined}
      組たち={見ている部屋の組}
    />

    <!-- 部屋の預け物は、いつもの部屋の画面（連絡帳の「参加者の欄」）にだけ置く（下）。
         会議の面は隠して置いたまま常に在るので、ここにも置くと 2 つが同時に動く -->

    <ChatPanel {画面での名簿}
      自分の呼ばれる名={自分の呼ばれる名}
      部屋の組={見ている部屋の組}
      部屋={見ている}
      隠れている={面 !== '会議'}
      受ける={見ている ? (印, 時) => void 受けたと返す(見ている, 印, 時) : undefined}
      反応する={見ている ? (印, 種, 付ける) => void 反応を送る(見ている, 印, 種, 付ける) : undefined}
      見出しの右={見ている ? 映像の押し所 : undefined}
      見出しの印={見ている ? 使い道の印 : undefined}
      見出しの形={見ている部屋の形}
      {locale}
      {会話}
      {届く先がある}
      会議中={部屋に相手が居る}
      {この機械の人数}
      送る={(body, 秘密を承知, 返信先) => 話す(body, 秘密を承知, 返信先)}
      画像を送る={画像の口を出す ? (f) => 画像を話す(f) : undefined}
      画像の届く先がある={画像を送れる}
      画像を保存={画像を保存する}
      ファイルを送る={画像の口を出す ? (f) => ファイルを話す(f) : undefined}
      外の人を見る={() => 外の人を見る()}
      ファイルを保存={(id) => ファイルを保存する(id)}
      {届く先}
      {届く先の顔}
      顔の画={顔の画たち}
      宛先={会話の宛先}
      下書きが変わった={(ある) => (下書きがある = ある)}
      据え置いている={!!据え置き}
      新しい宛先へ移る={() => (据え置き = null)}
    />

    <!--
      **ビデオ会議は、ここで足す**（グループチャットと分ける・2026-09-10）。
      **ルームは 1 つ。**映像を足すか足さないかだけが違う（**D108**）。

      **相手が居ないときは出さない**（2026-09-24）——
      **映像は「ルームの中のスイッチ」である。**相手が 0 人のルームで
      「映像と音を足す」を押しても、**誰にも送らない。**
      並べておくと、**入ろうとしている人の前に、要らない札が 1 枚立つ。**
    -->
    {#if 会議中 || 機器を持っている}
    <!--
      **会議中は畳む**（0.1.41）。開いたまま右の列に積むと、チャットに高さが残らず［送る］が会話に重なった
      （10-29・人が報告）。会議の入切と終えるは映像の下の帯とチャットの見出しにあるので、ここは設定だけ
    -->
    <details class="card 設定" open={!映像を使う}>
      <summary><Icon name="camera" size={16} />{t('video.title')}</summary>
      <!--
        **黙って 2 つ目を始めない**（**D112** / **#36**）。

        測る側が気をつけて避けるものではなく、機械が起こさせないもの。

        **顔は 1 つ・マイクは 1 つ・目は 1 組。**同時に 2 つの部屋へは出られない。
      -->
      {#if 映像を移すか}
        <p class="notice">{t('video.move.ask')}</p>
        <div class="tail">
          <button type="button" onclick={() => void ビデオ会議を始める(true)}>
            <Icon name="camera" />{t('video.move.yes')}
          </button>
          <button type="button" class="quiet" onclick={() => (映像を移すか = null)}>
            {t('video.move.no')}
          </button>
        </div>
      {:else if 映像を使う}
        <p class="hint">{t('video.hint')}</p>
        <!-- **会議中でも背景の設定を変えられる**（支度の札は会議中に出ないため） -->
        {@render 背景の札()}
        <!--
          **危なくなった時に言う**（2026-09-17）。

          エコー除去は**自分の出力しか知らない**ので、
          **机の隣で鳴っている別の端末の音は消せない。**
          支度のときだけ案内していたが、**危なくなるのは 2 人目が音を出した時**である。

          **往復していて、かつ同じ網の相手が居るときだけ出す** ——
          いつも出ている警告は読まれなくなる（#33 / #35 で踏んだ形）。
        -->
        {#if ハウリングの恐れ}
          <p class="notice howling"><Icon name="headphones" />{t('meeting.howling')}</p>
        {/if}
        <button
          type="button"
          class="quiet"
          bind:this={映像の切り替え}
          onclick={() => void ビデオ会議をやめる()}
        >
          <Icon name="camera-off" />{t('video.stop')}
        </button>
        <!--
          **この機械のエージェントの声**（#50）。**既定は切。**入れたルームでだけ効き、抜けると切に戻る。
          入れていない間は、エージェントが voice_say を呼んでも音は出ない。
        -->
        <label class="row">
          <input
            type="checkbox"
            checked={声が入っている}
            onchange={(e) => 声を入切する(e.currentTarget.checked)}
          />
          <Icon name="mic" />{t('video.agentVoice')}
        </label>
        <p class="hint">{t('video.agentVoice.hint')}</p>
      {:else}
        <!--
          **機器を掴んでいるかで、言うことを変える**（2026-09-17・#39）。

          支度を通った人は**カメラが点いている**（明かりも点く）。
          そこで「カメラもマイクも使っていません」と書くと**嘘になる** ——
          macOS ではメニューバーにカメラの緑表示が出ている。

          **点いていることは認めて、「送っていない」ほうを言う。**
        -->
        <p class="hint">{t(支度した ? 'video.off.held' : 'video.off.hint')}</p>
        <button type="button" bind:this={映像の切り替え} onclick={() => void ビデオ会議を始める()}>
          <Icon name="camera" />{t('video.start')}
        </button>
      {/if}
    </details>
    {/if}

    <!--
      **相手が居るときは、畳んで下へ置く**（2026-09-24）。

      打つ欄が見つけられなかった。

      **打つ欄は在ったし、枠も薄字も付いていた。****画面の外へ押し出されていた** ——
      見えるのは上端の線 1 本だけで、**人はそれを「入力欄」だと読めない。**

      **上に積む札を減らす。**入ったあとも招けるべきなので**消さずに畳む**
      （中継・留守番と同じ扱い）。
    -->
    {#if !入る口が先}
      <details class="card 設定">
        <summary>{t('room.entry.more')}</summary>
        {@render 入退の札()}
      </details>
    {/if}

    {#if 支度の口を出す || 一人で確かめる}
    <div class="card">
      <h2><Icon name="camera" size={18} />{t('setup.title')}</h2>
      <p class="hint">{t('setup.hint')}</p>
      <button type="button" onclick={支度する}>
        <Icon name="camera" />{t('setup.action')}
      </button>

      <!--
        **無い機器のチェックを入のままにしない。**確かめた後にカメラもマイクも
        見つからない機械で、両方に ☑ が付いたまま「カメラもマイクも無いので、
        受け取るだけで入ります」と出ていた（2026-09-05 の実測）。
        **画面が自分と食い違っている。**
        好みそのもの（`prefs`）は消さない —— 後で挿せば戻る。
      -->
      <label class="row" class:dim={マイクが無いと言う}>
        <input
          type="checkbox"
          checked={prefs.micOn && (!支度した || マイクあり)}
          disabled={マイクが無いと言う}
          onchange={(e) => { prefs.micOn = e.currentTarget.checked; void 適用する(); }}
        />
        <Icon name={prefs.micOn && (!支度した || マイクあり) ? 'mic' : 'mic-off'} />
        {マイクが無いと言う ? t('setup.mic.none') : t('setup.mic')}
      </label>
      <label class="row" class:dim={カメラが無いと言う}>
        <input
          type="checkbox"
          checked={prefs.cameraOn && (!支度した || カメラあり)}
          disabled={カメラが無いと言う}
          onchange={(e) => { prefs.cameraOn = e.currentTarget.checked; void 適用する(); }}
        />
        <Icon name={prefs.cameraOn && (!支度した || カメラあり) ? 'camera' : 'camera-off'} />
        {カメラが無いと言う ? t('setup.camera.none') : t('setup.camera')}
      </label>

      {#if devices.cameras.length}
        <!--
          **何も選んでいない（既定のまま）とき、選ぶ所が空欄に見えていた**（2026-10-02）。
          好みの既定は null で、どの項目とも合わないので、選ぶ所は何も出さない。既定の項目を先頭に置く
        -->
        <select bind:value={prefs.cameraId} onchange={支度する}>
          <option value={null}>{t('setup.camera.default')}</option>
          {#each devices.cameras as c, i (c.id)}<option value={c.id}>{c.label || `${t('setup.camera.nth')} ${i + 1}`}</option>{/each}
        </select>
      {/if}
      {#if devices.microphones.length}
        <select bind:value={prefs.micId} onchange={支度する}>
          <option value={null}>{t('setup.mic.default')}</option>
          {#each devices.microphones as m, i (m.id)}<option value={m.id}>{m.label || `${t('setup.mic.nth')} ${i + 1}`}</option>{/each}
        </select>
      {/if}

      {@render 背景の札()}

      {#if 支度した}
        <p class="hint">
          {#if 背景を隠せない}
            <Icon name="camera-off" />{t('setup.bg.failed')}
          {:else}
            <Icon name={sendMode === 'both' ? 'camera' : sendMode === 'audio' ? 'mic' : 'camera-off'} />
            {t(`setup.mode.${sendMode}`)}
          {/if}
        </p>
      {/if}
      <p class="hint"><Icon name="headphones" />{t('setup.headphones')}</p>
    </div>
    {/if}

    <!--
      **鍵の口は、映像を使うかと関係ない**（2026-09-12 に実物で踏んだ）。
      ここを `映像を使う` で包んでいたため、**既定（文字だけ・D90）のままでは
      「もらったルームキーでルームに入る」が画面に無かった。**
      入れたばかりの人が**ルームに入れない**状態である。
    -->
    <!--
      **前のルームへ戻る口**（`gh issue 13`）。
      更新は再起動を伴うので、**鍵をもらい直さずに戻れる**ようにする
      （再入場は **D44** で通る。同じ人が同じ割符で戻るのは `rematch`）。
      **鍵の文字は出さない** —— 入っているのは割符の片割れである
    -->
    {#if 戻れる}
    <div class="card">
      <h2><Icon name="enter" size={18} />{t('room.back')}</h2>
      <p class="hint">{t('room.back.hint')}</p>
      <button type="button" disabled={戻っている} onclick={() => void 前のルームに戻る()}>
        <Icon name="enter" />{t('room.back')}
      </button>
    </div>
    {/if}

    <!--
      **入る／つくるは、1 つずつ出す**（2026-09-24 に作り直した）。

      **1 度目の直しは並べ替えだった。**入る口をつくる口の上へ置いた。
      縦一列のままなので、使い勝手は変わらなかった。
      要るのは「上へ移す」ではなく「**分ける**」ことだった。

      本体は並びの重さにあった ——
      **中継と留守番は、ほとんどの人が一度も触らない設定**なのに、
      同じ大きさの札で同じ列に並び、**いちばん使う文字の欄が 2 番目**にあった。

      **「縦一列に、重さの違うものが同じ大きさで並んでいる」**——そこを直す。
      **札は 1 枚。**中で「入る」と「つくる」を切り替える（両方を積まない）。
    -->
    {#snippet 背景の札()}
      <!--
        **背景は既定で隠す**（D126・DESIGN.md §10-C）。見せたい人だけが「隠さない」を選ぶ。
        隠し方を変えても掴み直さない（隠す⇔隠さないだけ、支度をやり直す）。
      -->
      <fieldset class="bg">
        <legend class="row"><Icon name="blur" />{t('setup.bg')}</legend>
        {#each ['blur', 'image', 'off'] as const as mode (mode)}
          <label class="row">
            <input
              type="radio"
              name="background"
              value={mode}
              checked={prefs.background === mode}
              onchange={() => 背景の扱いを選ぶ(mode)}
            />
            {t(`setup.bg.${mode}`)}
          </label>
        {/each}
        {#if prefs.background === 'blur'}
          <label class="bg-sub">
            <span>{t('setup.bg.strength')}</span>
            <select
              value={prefs.blurStrength}
              onchange={(e) => ぼかしを選ぶ(e.currentTarget.value as BlurStrength)}
            >
              {#each BLUR_STRENGTHS as s (s)}
                <option value={s}>{t(`setup.bg.strength.${s}`)}</option>
              {/each}
            </select>
          </label>
        {:else if prefs.background === 'image'}
          <div class="bg-sub">
            {#if 背景の画像を整えている}
              <p class="hint">{t('setup.bg.image.loading')}</p>
            {:else if 背景の画像}
              <img class="bg-thumb" src={背景の画像} alt={t('setup.bg.image.current')} />
            {:else}
              <p class="hint">{t('setup.bg.image.none')}</p>
            {/if}
            <!-- 選ぶ窓は OS のもの。押すのはふつうのボタン（ファイル欄の見た目を機械ごとに振らない） -->
            <input
              type="file"
              accept="image/*"
              hidden
              bind:this={背景の画像の口}
              onchange={(e) => {
                void 背景の画像を選ぶ(e.currentTarget.files?.[0]);
                e.currentTarget.value = '';
              }}
            />
            <button type="button" class="quiet" onclick={() => 背景の画像の口?.click()}>
              {t('setup.bg.pick')}
            </button>
          </div>
        {/if}
        {#if 背景を準備している}
          <p class="hint">{t('setup.bg.loading')}</p>
        {/if}
      </fieldset>
    {/snippet}


    <!--
      **預かり所は任意である**（D71 / `docs/relay.md`）。
      置かなければ、これまでどおり**相手が起動している間だけ**届く。
      **割符が用意する中央ではない** —— 立てるのは導入した人である（D68）。
    -->
    <!--
      **網を越えてつなぐ**（**#5**・2026-09-18）。

      **画面から入れる道が、環境変数しか無かった** ——
      `WARIFU_RELAY=1` を付けて `.app` を立ち上げるのは、人の手順ではない。
      **だから「網を越えた実測がまだ 0 件」のままだった。**

      **既定は使わない**（**D13**）。**入れるのは人が決めること** ——
      中継を使うと、**誰といつつながったかが中継の運用者から見える。**
      **そこを隠さずに書く**（隠して入れさせるのは、いちばん悪い）。
    -->
    <!--
      **ふだん触らない設定は畳む**（2026-09-24）。

      **中継と留守番は、ほとんどの人が一度も触らない設定**なのに、
      同じ大きさの札で同じ列に並んでいた。

      **重さの違うものを、同じ大きさで同じ列に並べない。**
      **消さずに畳む** —— どちらも要る人には要る（中継は #5、留守番は D71）。
    -->
    <details class="card 設定">
      <!-- **絵は付けない。**この束に歯車が無いので、文字だけで言う -->
      <summary>{t('settings.title')}</summary>
      <p class="hint">{t('settings.hint')}</p>
      <div class="card">
        <h2><Icon name="camera" size={18} />{t('setup.solo.title')}</h2>
        <p class="hint">{t('setup.solo.hint')}</p>
        {#if 一人で確かめる}
          <button type="button" class="quiet" onclick={一人で確かめるのをやめる}>
            <Icon name="camera-off" />{t('setup.solo.stop')}
          </button>
        {:else}
          <button type="button" onclick={() => { 一人で確かめる = true; 面 = '会議'; }}>
            <Icon name="camera" />{t('setup.solo.start')}
          </button>
        {/if}
      </div>
      <div class="card">
        <h2><Icon name="link" size={18} />{t('relay.title')}</h2>
        <p class="hint">{t('relay.what')}</p>
        <label class="row">
          <input
            type="checkbox"
            checked={中継を使う}
            onchange={(e) => {
              中継を使う = e.currentTarget.checked;
              void setRelay(中継を使う).catch((err) => (notice = 読める(err)));
            }}
          />
          {t('relay.use')}
        </label>
        <!-- **黙って効かないのが、いちばん悪い。**いつから効くかを言う -->
        <p class="hint">{t('relay.next')}</p>
      </div>
      {#if 自動で起動する !== null}
        <div class="card">
          <h2><Icon name="desk" size={18} />{t('autostart.title')}</h2>
          <p class="hint">{t('autostart.what')}</p>
          <label class="row">
            <input
              type="checkbox"
              checked={自動で起動する}
              onchange={(e) => {
                const 入れる = e.currentTarget.checked;
                自動で起動する = 入れる;
                void autostartSet(入れる).catch((err) => {
                  自動で起動する = !入れる;
                  notice = 読める(err);
                });
              }}
            />
            {t('autostart.use')}
          </label>
        </div>
      {/if}

      <div class="card">
        <h2><Icon name="postbox" size={18} />{t('postbox.title')}</h2>
        <p class="hint">{t('postbox.hint')}</p>
        <textarea
          bind:value={預かり所の下書き}
          rows="2"
          placeholder={t('postbox.placeholder')}
        ></textarea>
        <div class="row">
          <button type="button" onclick={() => void 預かり所を置く(預かり所の下書き)}>
            {t('postbox.save')}
          </button>
          <!-- **外す口を、置く口と同じ所に出す。**置いたきり戻せない物を作らない -->
          <button
            type="button"
            class="quiet"
            disabled={!預かり所}
            onclick={() => void 預かり所を置く(null)}
          >
            {t('postbox.clear')}
          </button>
        </div>
      </div>
    </details>

    <!--
      **会議キーは畳んで置く。**全文は 346〜357 文字で、開いたままだと 177px を占める。
      渡した後は要らない —— ただし **消さない**（DESIGN.md §7「QR と文字列を必ず両方出す」）。
      畳んだ状態でも **コピーする** は押せる。渡すのに全文を見る必要は無い。
    -->
    <!--
      **出した鍵を、出した本数ぶん並べる**（**D84**・2026-09-10）。
      鍵は 1 本＝1 人なので、10 人呼ぶには 10 本要る。

      **1 本ずつ上書きしていた。**前の鍵は生きているのに画面から消えるので、
      **写す前にもう 1 本出すと、前の鍵は二度と取り出せなかった。**
    -->
    {#if 鍵たち.length > 0}
      <div class="card key">
        <div class="field-head">
          <span class="with-icon"><Icon name="key" />{t('meeting.key.label')}</span>
          <span class="hint">{format(t('meeting.key.count'), { n: 鍵たち.length })}</span>
        </div>
        <p class="hint">{t('meeting.key.each')}</p>

        {#each 鍵たち as 本, i (本.鍵)}
          <div class="one-key">
            <div class="field-head">
              <span class="nth">
                {format(t('meeting.key.nth'), { n: i + 1 })}
                <!-- **誰に渡したかを、その 1 本のそばに出す**（人に数えさせない・D84） -->
                {#if 本.宛先}
                  <span class="for">{format(t('key.hand.for'), { name: 本.宛先.名 })}</span>
                {/if}
              </span>
              <span class="tail">
                {#if 本.リンク}
                  <button
                    type="button"
                    class="quiet"
                    onclick={() => void 写し取る(`${i}:リンク`, 本.リンク)}
                  >
                    <Icon name={写した印 === `${i}:リンク` ? 'check' : 'link'} />
                    {写した印 === `${i}:リンク` ? t('meeting.key.copied') : t('meeting.link.copy')}
                  </button>
                {/if}
                <button
                  type="button"
                  class="quiet"
                  onclick={() => void 写し取る(`${i}:鍵`, 本.鍵)}
                >
                  <Icon name={写した印 === `${i}:鍵` ? 'check' : 'copy'} />
                  {写した印 === `${i}:鍵` ? t('meeting.key.copied') : t('meeting.key.copy')}
                </button>
              </span>
            </div>
            {#if 本.qr}
              <details>
                <summary>{t('meeting.qr.reveal')}</summary>
                <!-- **目の前の相手に読ませる用。**画像ではなく SVG（テーマに合う） -->
                <div class="qr">{@html 本.qr}</div>
              </details>
            {/if}
            <details>
              <summary>{t('meeting.key.reveal')}</summary>
              <!-- 触れた時点で全部選ぶ。**手で端から端まで引かせない** -->
              <textarea readonly rows="3" value={本.鍵} onfocus={(e) => e.currentTarget.select()}
              ></textarea>
            </details>
          </div>
        {/each}

        <p class="hint">{t('meeting.link.hint')}</p>

        <!--
          **1 本の会議キーで入れるのは 1 人だけ**（割符は「1 つの鍵 = 1 人」・D12）。
          もう 1 人呼ぶなら、**もう 1 本出して、その人に渡す**（D47）。
          前の鍵は死なない —— 出した本数だけ、別々の人が入れる。
        -->
        <div class="issue">
          <label for="howmany-more">{t('meeting.key.howmany')}</label>
          <div class="行">
            <input
              id="howmany-more"
              type="number"
              min="1"
              max={出せる本数}
              bind:value={何人ぶん}
            />
            <button type="button" class="quiet" onclick={() => void はじめる(何人ぶん)}>
              <Icon name="key" />{t('meeting.key.more')}
            </button>
          </div>
        </div>
        <p class="hint">{t('meeting.key.more.hint')}</p>
      </div>
    {/if}

  </aside>
  </div>

  <!-- 連絡帳。**起動して最初に出る面** -->
  {#if 面 === '連絡帳'}
    <div
      class="pane contacts"
      role="tabpanel"
      style:--右の幅={連絡帳の右の幅 === null ? null : `${連絡帳の右の幅}px`}
    >
      <ContactsPane
        入り口={入退の札}
        {locale}
        {みんなの印}
        印を決める={(id, 印) => {
          // 先に手元を替えて、押した人の画面はすぐ変わる。届かなければ記録に残す（元には戻さない・次に届いた印が勝つ）
          const 行 = 送る形(印);
          届いた印を置く(id, 行);
          setRoomLook(id, 行).catch((e) => console.warn('ルームの印を渡せませんでした', e));
        }}
        素材={連絡帳の素材}
        選んでいる={押した相手 === undefined ? 選んだ相手 : 押した相手}
        選ぶ={(key) => {
          // **もう見ている（押したばかりの）相手をもう一度押しても、何もしない**（替わったか分からず続けて押されても、読み直さない）
          if (押した相手 !== undefined ? key === 押した相手 : 押し直しか(key, 選んだ相手, いまのルーム)) return;
          // **押した行を先に光らせ、会話を描き替えるのは次のコマ**（0.1.76）。
          // 一度に替えると、前の会話を畳んで新しい会話を描くまで（行の多いルームで 0.3 秒ほど）押した行も光らず、
          // 替わったか分からないまま何度も押されていた
          押した相手 = key;
          requestAnimationFrame(() =>
            setTimeout(() => {
              if (押した相手 !== key) return; // その間に別の行が押された。そちらが勝つ
              押した相手 = undefined;
              選んだ相手 = key;
              if (!key) return;
              // **ルームを選んだら、Rust 側の「いま見ているルーム」も動かす。**
              // 動かさないと、打ったものが前のルームへ流れる
              const id = ルームのid(key);
              if (id) void ルームへ移る(id);
            }, 0),
          );
        }}
        押す={連絡帳から押す}
        呼んでいる={呼んでいる}
        名前を付ける={(key, label) => void 名前を付ける(key, label)}
        降ろす={(key) => void 戸口から降ろす(key)}
        止める={(呼び方) => void AIを止める(呼び方)}
        {鍵なしで入れる}
        預かり所がある={!!預かり所}
        {版}
        更新を確かめる={() => void 更新を確かめる()}
        プロフィール={名乗りたち}
        顔の画={顔の画たち}
        顔を差し替える={(who, 場所) => void 顔を差し替える(who, 場所)}
        名乗られたもの={相手の名乗り}
        名乗りを書く={(who, name, bio) => void 名乗りを書く(who, name, bio)}
        覚え書きを書く={(key, note) => void 覚え書きを書く(key, note)}
        ルームに名前を付ける={ルームに名前を付ける}
        ルームの扱いたち={ルームの扱いたち}
        ルームの扱いを決める={ルームの扱いを決める}
        この機械の席たち={この機械のAIたち}
        連れて入る席を読む={(id) => roomSeats(id)}
        連れて入る席を決める={async (id, 選び) => {
          await setRoomSeats(id, 選び);
          await 連れて入る席を読み直す(id);
        }}
        ルームを抜ける={(id) => void ルームを抜ける(id)}
        鍵を渡す={(相手) => void その人に鍵を渡す(相手)}
        ルームに呼ぶ={(id) => void ルームに呼ぶ(id)}
        住所を読む={async () => (await myAddress()) ?? null}
        鍵を渡してあるか={(key) => 渡してあるか(鍵たち, key)}
        {任せている}
        任せる={(key) => void 任せるを変える(key, true)}
        任せるのをやめる={(key) => void 任せるを変える(key, false)}
        未読={(行) => {
          // **行ごとに、その行の会話を引く**（人は人のルーム、席は席のルーム）
          const 部屋 = 行の未読を数える部屋(行, いまのルーム);
          return 部屋 ? (未読たち[部屋] ?? 0) : 0;
        }}
      >
        {#snippet 参加者の欄()}
          <Participants
            {locale}
            並び={この部屋の参加者}
            名={画面での名}
            自分の名={自分の呼ばれる名[0] ?? null}
            顔の画={顔の画たち}
            席の名札={(名) => エージェントの名札(名, エージェントの名前たち[名])}
            場所の帳={話し手の場所.帳}
            戻っていない={戻っていない人たち}
            呼び戻す={() => void 戻っていない人を呼び戻す()}
            画面を見る={いまのルーム ? (key) => 画面の窓?.見る(key, いまのルーム ?? '') : undefined}
          />
          <!--
            **部屋の預け物**（0.1.68）。対象者の人だけが見る。値は［見る］を押したときだけ。
            **人が部屋を開いたときに目に入る所に置く** —— 会議の面にだけ置いていたので、
            いつもの画面からは［預ける］が見つからなかった（試験の窓で人が探して見つけられなかった）
          -->
          <!--
            0.1.68 では出さない。「しまう → 渡す → 受け取る」の 2 段に作り直してから出す（0.1.69）。
            部屋ごとに宛先を選ぶ今の形は、工程が多すぎて説明なしでは使えなかった
          -->
        {/snippet}
        {#snippet 届く先の欄()}
          <!-- **会話の欄を出しているときだけ**（自分を選んでいる間は出ない） -->
          {#if 選んだ相手 && 選んだ相手 !== 自分の鍵}
            <Reach {locale} {届く先} {届く先の顔} 顔の画={顔の画たち} 縦 />
          {/if}
        {/snippet}
      </ContactsPane>
      <!--
        **自分を選んでいる間は、会話の枠を出さない。**
        自分から自分へ話す口は無いので、置いておくと
        「これは何だろう」で終わる（2026-09-08）。
        使えないものが在ると、誤解しか生まない。
      -->
      <!--
        **誰も選んでいないときは出さない**（2026-09-10）。
        全員あての口をここに置いていたが、**選んでいないのに打てる所**は
        「これは誰に届くのか」で終わる。全員あては「ルーム」の面にある。
      -->
      {#if 選んだ相手 && 選んだ相手 !== 自分の鍵}
        <Divider {locale} bind:幅={連絡帳の右の幅} 覚える鍵="warifu.幅.連絡帳" 残す={640} />
        <ChatPanel {画面での名簿}
          部屋={見ている}
          受ける={見ている ? (印, 時) => void 受けたと返す(見ている, 印, 時) : undefined}
      反応する={見ている ? (印, 種, 付ける) => void 反応を送る(見ている, 印, 種, 付ける) : undefined}
      自分の呼ばれる名={自分の呼ばれる名}
      部屋の組={見ている部屋の組}
          {locale}
          {会話}
          {届く先がある}
          会議中={部屋に相手が居る}
          {この機械の人数}
          送る={(body, 秘密を承知, 返信先) => 話す(body, 秘密を承知, 返信先)}
          画像を送る={画像の口を出す ? (f) => 画像を話す(f) : undefined}
      画像の届く先がある={画像を送れる}
      画像を保存={画像を保存する}
      ファイルを送る={画像の口を出す ? (f) => ファイルを話す(f) : undefined}
      外の人を見る={() => 外の人を見る()}
      ファイルを保存={(id) => ファイルを保存する(id)}
          相手ごとではない={送り方.種類 === 'ルーム'}
          打てない訳={打てない訳(送り方, {
            エージェントがつながっている: 選んだエージェントがつながっているか,
            届く先の数: この部屋の相手を見る().length,
            エージェントの数: この機械の人数,
            エージェントを選んでいる: !!選んだエージェント,
          })}
          {届く先}
          {届く先の顔}
          顔の画={顔の画たち}
          宛先={会話の宛先}
          下書きが変わった={(ある) => (下書きがある = ある)}
          据え置いている={!!据え置き}
          新しい宛先へ移る={() => (据え置き = null)}
          届く先を出す={false}
          見出しの右={送り方.種類 === 'ルーム' ? 映像の押し所 : undefined}
          見出しの印={送り方.種類 === 'ルーム' && 見ている ? 使い道の印 : undefined}
          見出しの形={送り方.種類 === 'ルーム' ? 見ている部屋の形 : null}
        />
      {/if}
    </div>
  {/if}

  <!--
    **渡す 1 本。**出したらすぐ、渡せる形（リンク・QR・文字）で見せる（**D84**）。
    幕はほかと同じ（まんなか・透過の黒）
  -->
  {#if 渡す一本}
    <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('key.hand')}>
      <div class="箱">
        <!-- **宛先を書いて出した 1 本か、ルームへ呼ぶ 1 本か**で言い方を変える -->
        <p class="what">
          {渡す一本.宛先
            ? format(t('key.hand.title'), { name: 渡す一本.宛先.名 })
            : t('room.invite.title')}
        </p>
        <p class="hint">
          {渡す一本.宛先
            ? format(t('key.hand.hint'), { name: 渡す一本.宛先.名 })
            : t('room.invite.hint')}
        </p>
        <div class="row">
          {#if 渡す一本.リンク}
            <button type="button" onclick={() => void 写し取る('渡す:リンク', 渡す一本?.リンク ?? '')}>
              <Icon name={写した印 === '渡す:リンク' ? 'check' : 'link'} />
              {写した印 === '渡す:リンク' ? t('meeting.key.copied') : t('meeting.link.copy')}
            </button>
          {/if}
          <button type="button" class="quiet" onclick={() => void 写し取る('渡す:鍵', 渡す一本?.鍵 ?? '')}>
            <Icon name={写した印 === '渡す:鍵' ? 'check' : 'copy'} />
            {写した印 === '渡す:鍵' ? t('meeting.key.copied') : t('meeting.key.copy')}
          </button>
        </div>
        <!-- **どちらを押すのか、その場で言う**（2026-09-11。
             ［コピーする］だけでは、鍵かリンクかが分からなかった） -->
        <p class="hint">{t('meeting.copy.which')}</p>
        {#if 渡す一本.qr}
          <!-- **目の前の相手に読ませる用。**畳まずに出す（渡すために開いた幕である） -->
          <div class="qr">{@html 渡す一本.qr}</div>
        {/if}
        <p class="hint">{t('meeting.link.hint')}</p>
        <div class="tail">
          <button type="button" class="quiet" onclick={() => (渡す一本 = null)}>
            {t('help.close')}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- **受信箱**（0.1.45・読むだけ・DESIGN §1） -->
  {#if 面 === 'メール'}
    <div class="pane mail" role="tabpanel"><MailPane {locale} /></div>
  {/if}

  <!-- **パスワード帳**（0.1.69）。ID とパスワードをしまい、人やエージェントに渡す -->
  {#if 面 === 'パスワード'}
    <div class="pane logins" role="tabpanel"><LoginsPane {locale} /></div>
  {/if}

  <!-- 予定。**まだ動かないことを、理由つきで出す**（§2 原則 7） -->
  {#if 面 === '予定'}
    <div class="pane schedule" role="tabpanel">
      <div class="card">
        <h2><Icon name="calendar" size={18} />{t('schedule.title')}</h2>
        <!-- **これは自分の予定表である。**相手へ渡るのは空いている枠だけ -->
        <p class="hint">{t('schedule.mine')}</p>

        {#if これからの予定.length === 0}
          <p class="hint">{t('schedule.empty')}</p>
        {:else}
          <ul class="plans">
            {#each これからの予定 as 一つ (一つ.start + 一つ.title)}
              <li class:now={いま進んでいる(一つ, いま秒)}>
                <span class="when">
                  {日にする(一つ.start)}
                  <b>{時刻にする(一つ.start)}</b>
                  <span class="len">{長さの分(一つ)} 分</span>
                </span>
                <span class="what">
                  {一つ.title}
                  {#if いま進んでいる(一つ, いま秒)}
                    <span class="tag">{t('schedule.now')}</span>
                  {/if}
                </span>
                {#if 一つ.note}<span class="memo">{一つ.note}</span>{/if}
                <button
                  type="button"
                  class="quiet"
                  onclick={() => (消す予定 = { start: 一つ.start, title: 一つ.title })}
                >
                  {t('schedule.remove')}
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>

      <div class="card">
        <h2><Icon name="pencil" size={18} />{t('schedule.add')}</h2>
        <div class="plan-form">
          <label>
            {t('schedule.date')}
            <!-- **手打ちさせない。**形の間違いが起きない口を使う -->
            <input type="date" bind:value={予定の下書き.日} />
          </label>
          <label>
            {t('schedule.time')}
            <input type="time" bind:value={予定の下書き.始まり} />
          </label>
          <label>
            {t('schedule.minutes')}
            <input type="number" min="1" max="1440" bind:value={予定の下書き.分} />
          </label>
        </div>
        <label class="wide">
          {t('schedule.what')}
          <input type="text" bind:value={予定の下書き.題} />
        </label>
        <label class="wide">
          {t('schedule.note')}
          <input type="text" bind:value={予定の下書き.覚え書き} />
        </label>
        <button type="button" onclick={() => void 予定を置く()}>
          <Icon name="calendar" />{t('schedule.save')}
        </button>
      </div>

      {#if 終わった予定.length > 0}
        <div class="card">
          <h2><Icon name="book" size={18} />{t('schedule.past')}</h2>
          <ul class="plans past">
            {#each 終わった予定 as 一つ (一つ.start + 一つ.title)}
              <li>
                <span class="when">{日にする(一つ.start)} <b>{時刻にする(一つ.start)}</b></span>
                <span class="what">{一つ.title}</span>
                <button
                  type="button"
                  class="quiet"
                  onclick={() => (消す予定 = { start: 一つ.start, title: 一つ.title })}
                >
                  {t('schedule.remove')}
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>

    <!-- **消す前に確かめる。**覚え書きも一緒に消える -->
    {#if 消す予定}
      <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('schedule.remove.confirm')}>
        <div class="箱">
          <p class="what">{t('schedule.remove.confirm')}</p>
          <p class="hint">{t('schedule.remove.hint')}</p>
          <div class="tail">
            <button
              type="button"
              onclick={() => {
                if (消す予定) void 予定を消す(消す予定.start, 消す予定.title);
                消す予定 = null;
              }}
            >
              {t('schedule.remove')}
            </button>
            <button type="button" class="quiet" onclick={() => (消す予定 = null)}>
              {t('profile.cancel')}
            </button>
          </div>
        </div>
      </div>
    {/if}
  {/if}
</main>

<style>
  /* ── 予定 ────────────────────────────────────────────────
     **時刻は等幅で縦に揃える**（桁が動くと読み違える） */
  .pane.schedule {
    flex-direction: column;
    overflow-y: auto;
    overflow-x: hidden;
  }
  .pane.schedule > :global(.card) {
    width: 100%;
    max-width: 720px;
    flex: none;
  }
  .plans {
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 1px;
    background: var(--border);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    overflow: hidden;
  }
  .plans li {
    display: grid;
    grid-template-columns: 190px 1fr auto;
    align-items: baseline;
    gap: var(--space-3);
    padding: var(--space-3);
    background: var(--bg-elevated);
  }
  /* **いま進んでいる予定は、地で示す**（色だけで言わず、札も付ける） */
  .plans li.now {
    background: var(--accent-subtle);
  }
  .plans .when {
    font-variant-numeric: tabular-nums;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
    white-space: nowrap;
  }
  .plans .when b {
    margin: 0 4px;
    font-size: var(--text-md-size);
    color: var(--text-primary);
  }
  .plans .len {
    color: var(--text-tertiary);
  }
  .plans .what {
    min-width: 0;
    font-weight: 600;
  }
  .plans .tag {
    margin-left: 6px;
    padding: 1px 8px;
    font-size: var(--text-2xs-size);
    font-weight: 400;
    color: var(--accent);
    background: var(--bg-app);
    border-radius: var(--radius-full);
  }
  .plans .memo {
    grid-column: 2;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .plans.past li {
    color: var(--text-secondary);
  }
  .plan-form {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: var(--space-3);
    margin-top: var(--space-2);
  }
  .plan-form label,
  label.wide {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  label.wide {
    margin-top: var(--space-3);
  }
  /* 狭いときは、日時と題を縦に積む */
  @media (max-width: 720px) {
    .plans li {
      grid-template-columns: 1fr auto;
    }
    .plans .memo {
      grid-column: 1;
    }
  }

  /* **誰に渡したか**の札。番号のすぐ隣に置く（D84） */
  .one-key .for {
    margin-left: 8px;
    padding: 1px 8px;
    font-size: var(--text-2xs-size);
    font-weight: 400;
    color: var(--accent);
    background: var(--accent-subtle);
    border-radius: var(--radius-full);
  }

  /* **鍵 1 本ぶんの区画**（D84）。本ごとに渡す口を持つ */
  .one-key {
    margin-top: 0.5rem;
    padding: 0.5rem 0.6rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }

  .one-key .nth {
    font-weight: 600;
    font-size: 0.85rem;
  }

  .one-key .tail {
    display: flex;
    gap: 0.35rem;
  }

  /* **何人ぶん出すか**。数と押す所を横に並べる */
  /*
    **ラベルを上に置き、打ち込み欄とボタンを 1 行にする**（`gh issue 10`）。

    前は `align-items: end` で「ラベル＋欄」の塊とボタンを下端で揃えていたが、
    **Windows の画面では揃わなかった** ——

        何人ぶん    [ ルームをつくる ]   ← ボタンがラベルの行に並ぶ
        [   1    ]                      ← 欄だけ下にはみ出す

    **揃え方を engine に委ねるのをやめる。**ラベルは上の行、
    **欄とボタンは同じ行**にすれば、どの画面でも同じ形になる。
    （v0.1.2 から続いていた崩れで、v0.1.4 で作り替えたときに一緒に移っていた）
  */
  .issue {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .issue label {
    font-size: 0.8rem;
    color: var(--text-secondary);
  }

  /** 欄とボタンの行。**同じ行なので、高さは自然に揃う。** */
  .issue .行 {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .issue input {
    width: 4.5rem;
    font-variant-numeric: tabular-nums;
  }

  /* **更新の知らせ**（D81）。誘いの確認と同じ強さで出す */
  .updated {
    margin: 0.5rem 0.75rem 0;
    padding: 0.75rem 0.9rem;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .updated .what {
    margin: 0;
    font-weight: 600;
  }

  .updated .tail {
    display: flex;
    gap: 0.5rem;
  }

  /* 更新の中身は**書かれたまま**出す（箇条書きの改行を潰さない） */
  .notes {
    margin: 0.4rem 0 0;
    max-height: 9rem;
    overflow: auto;
    white-space: pre-wrap;
    font-family: inherit;
    font-size: 0.82rem;
    line-height: 1.5;
    color: var(--text-secondary);
  }

  /*
    **リンクで誘われたときの確認**（D79）。
    知らせ（notice）より強く出す —— これは押すかどうかを決める所である。
  */
  .invited {
    margin: 0.5rem 0.75rem 0;
    padding: 0.75rem 0.9rem;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  /* 持続の札は小さな 1 行にたたむ（開いたときだけ並べる）。×で隠せる */
  .standing-list {
    margin: 0.2rem 0.75rem 0;
    padding: 0 0.4rem;
    font-size: 0.75rem;
    line-height: 1.6;
    color: var(--text-secondary);
  }

  .standing-list summary {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    cursor: pointer;
  }

  .standing-list .dismiss {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 24px;
    min-height: 24px;
    padding: 4px;
    color: inherit;
    background: transparent;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .standing-list .dismiss:hover {
    background: var(--bg-hover);
  }

  .standing-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .invited .what {
    margin: 0;
    font-weight: 600;
  }

  /* **送ってよいかのメール**（D132）。宛先と件名を見出しに、本文は全文を、長ければ欄の中で巻く */
  .mail-draft {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 8px;
    margin: 4px 0;
    font-size: var(--text-sm-size);
  }
  .mail-draft dt {
    color: var(--text-secondary);
  }
  .mail-draft dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  /* 別名から送るとき、どの口から送るかを差出人の横に小さく添える（0.1.63） */
  .mail-draft .via {
    margin-left: 8px;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  /* 添えるファイル（0.1.71）。名前は折り返し、大きさは薄く添える */
  .mail-attach {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .mail-attach li {
    overflow-wrap: anywhere;
  }
  .mail-attach .size {
    margin-left: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm-size);
  }
  .mail-body {
    max-height: 40vh;
    overflow-x: hidden;
    overflow-y: auto;
    margin: 4px 0 8px;
    padding: 8px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-family: inherit;
    font-size: var(--text-sm-size);
    background: var(--bg-subtle);
    border-radius: var(--radius-sm);
  }
  .invited .tail {
    display: flex;
    gap: 0.5rem;
  }

  /*
    QR は**紙のように**出す。**地の白は SVG の側が持っている**
    （静穏帯ごと白でないと、読み取り機が拾えない）。
    ここでは大きさだけを決める。
  */
  .qr {
    margin: 0.5rem 0;
    width: fit-content;
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .qr :global(svg) {
    display: block;
    width: 168px;
    height: 168px;
  }

  main {
    flex: 1;
    /* **レール（面の切り替え）と、面 1 つ。**面の中身は面ごとに決める */
    display: flex;
    min-height: 0;
    overflow: hidden;
  }
  .pane {
    display: flex;
    flex: 1;
    min-height: 0;
    gap: var(--space-4);
    padding: var(--space-4);
    overflow: hidden;
  }
  /* 連絡帳は「一覧 ＋ 相手」と「会話」の 2 つ */
  .pane.contacts > :global(.card) {
    /* 幅は人が仕切りで変える。**左を潰すほどは広げない**（窓を縮めたときも） */
    width: var(--右の幅, 300px);
    /* 左は一覧と相手の欄の 2 列。仕切りの `残す` と同じ数 */
    max-width: max(260px, calc(100% - 640px));
    flex: none;
  }
  /* 列の間は仕切りが埋める（仕切りの幅が隙間になる） */
  .pane.contacts {
    gap: 0;
  }
  .pane.schedule {
    align-items: flex-start;
  }
  .pane.meeting {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto min(var(--右の幅, 400px), max(260px, calc(100% - 420px)));
    column-gap: 0;
    /* **窓ごと動かさない。**動いてよいのは右の列の中だけである。
       ここを `overflow-y: auto` にしていたため、右の列が 1101px まで伸びて
       **チャットと名簿が窓の下端から 442px はみ出していた**（2026-09-06 の実測）。
       映像まで一緒に流れるので、探しに行くと相手が見えなくなる。
       min-height: 0 が無いと grid の子が縮まない */
    min-height: 0;
    overflow: hidden;
  }

  /* **隠すのであって、外すのではない。**
     `display: none` でも DOM には残るので、**相手の音は鳴り続ける。**
     `{#if}` で外すと `<video>` ごと消えて声が切れる（`畳んでよい('会議') === false`）。

     **ここが最後でなければ効かない。**`.pane[hidden]` と `.pane.meeting` は
     同じ強さなので、後に書いたほうが勝つ（2026-09-07 に実物で踏んだ ——
     会議の面が隠れず、連絡帳の横に居座っていた）。 */
  .pane[hidden] {
    display: none;
  }
  /* **映像を使わないときは隠す**（同じ理由で、外さずに隠す）。
     `.stage { display: flex }` より後に書かないと効かない ——
     2026-09-11 に実物で踏んだ（文字だけのルームに、空の映像枠が居座っていた） */
  .stage[hidden] {
    display: none;
  }
  /* **映像が無いなら、列は 1 本。**読みやすい幅で真ん中へ寄せる
     （2026-09-11 に実物で見た —— 右に大きな余白が空いていた） */
  .pane.meeting.文字だけ {
    grid-template-columns: minmax(0, 1120px);
    justify-content: center;
  }
  /*
    **会議中は、右の列の先頭にチャットを置く**（0.1.41）。映像の枠が誰が居るかを見せているので、
    名簿・入り口・設定の札はチャットの下でよい。先頭に札が積まれて、チャットに高さが残らず［送る］が会話に
    重なっていた（10-29・人が報告）。チャットは見えている高さの 6 割以上を取る
  */
  .pane.meeting:not(.文字だけ) > aside {
    container-type: size;
  }
  .pane.meeting:not(.文字だけ) > aside > :global(.card.chat) {
    order: -1;
    flex: none;
    height: max(360px, 70cqh);
  }
  /*
    **文字だけの部屋は、幅があれば 2 列にする**（0.1.40・2026-10-27・内部の Issue 023）。

    1 列（760px）に名簿・届く先・チャット・投稿欄・映像・招く・設定を縦に積んでいたので、
    1390×780 の窓では**チャットが 2 行分の高さに潰れ、名簿の札は上端で切れ、右に 250px 空いていた**
    （Windows のノートで人が実測。試験用の画面でも同じ大きさで再現）。
    **左に名簿と札、右にチャットを全高で置く。**狭い窓（860px 以下）は今までどおり 1 列。
    子の並びは変えない（グリッドの置き場所だけで決める）。
  */
  @media (min-width: 861px) {
    .pane.meeting.文字だけ > aside {
      display: grid;
      grid-template-columns: minmax(300px, 380px) minmax(0, 1fr);
      /* 左の札は中身の高さ、最後の 1fr が余りを受ける。チャットは全部の行をまたぐ */
      grid-template-rows: repeat(8, max-content) 1fr;
      align-content: start;
      column-gap: var(--space-3);
      /* **行の隙間は置かない。**空の行にも隙間が付き、8 行ぶん（約 100px）で右の列が窓から溢れていた
         （2026-10-27 に試験用の画面で実測）。左の札の間は、札の下の余白で空ける */
      row-gap: 0;
      min-height: 0;
      overflow-y: auto;
      overflow-x: hidden;
      /* **チャットの高さを「見えている高さ」で測るための容れ物**（`100cqh`）。
         高さは上の grid が決めているので、中身で伸び縮みしない */
      container-type: size;
    }
    .pane.meeting.文字だけ > aside > :global(*) {
      grid-column: 1;
      min-width: 0;
      margin-bottom: var(--space-3);
    }
    .pane.meeting.文字だけ > aside > :global(.card.chat) {
      grid-column: 2;
      grid-row: 1 / -1;
      /*
        **チャットは、見えている高さに留める**（0.1.41・内部の Issue 023・10-28）。
        左の列（名簿〜設定の 8 枚）が窓より長いと `aside` ぜんたいが巻物になり、
        全行をまたぐチャットも同じ高さに伸びて**投稿欄が窓の下へ逃げた**
        （Windows 1116×729 で 13px、人が UIA で実測）。
        `100cqh` は `aside` の見えている高さ。sticky で上に留め、巻くのは左の列だけ。
        `height: 100%` は枠（全行）の高さなので使えない。
      */
      position: sticky;
      top: 0;
      align-self: start;
      height: 100cqh;
      /* 枠線と余白も `100cqh` の中に入れる。入れないと 26px だけ溢れて、送るボタンの下が切れる（10-28 に dev で実測） */
      box-sizing: border-box;
      min-height: 0;
      margin-bottom: 0;
    }
    /* 右の列の幅を引く仕切りは、1 列（映像あり）のためのもの。ここでは出さない */
    .pane.meeting.文字だけ > aside > :global(.仕切り) {
      display: none;
    }
  }
  .stage {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    /* **映像を内容領域いっぱいに。**左に 266px 余っていた（2026-09-06 の実測）。
       会議中の主役は映像である。min-height:0 が無いと子が縮まない */
    min-height: 0;
  }
  /* 人数で列を変える。**1 対 1 は大きく、増えたら小さく**。
     auto-fit だけに任せると、3 人のときに 1 人だけ次の行で大きく残る */
  .tiles {
    display: grid;
    gap: var(--space-3);
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    /* **残りを取って、その中で縦中央に置く。**
       下に 266px 余っていた（2026-09-06 の実測）が、**映像を縦に伸ばすことはできない** ——
       幅 699px の列で 16:9 を保つと高さは 393px に決まる。伸ばせば顔が切れる。
       **余りは下に溜めず、上下へ振り分ける。**
       枠に動きは付けない（DESIGN.md §6）—— ここは置き方であって、出入りで跳ねない */
    flex: 1;
    min-height: 0;
    align-content: center;
    /* **行にも高さを配る。**行が `auto` のままだと、`video` の高さは
       幅からだけ決まる（`aspect-ratio`）ので、**窓を低くすると枠から出る** ——
       窓の大きさを変えたとき、映像の高さが固定されて崩れていた（2026-09-12）。
       `minmax(0, 1fr)` で、**行は余りを分けるが、足りなければ縮む** */
    grid-auto-rows: minmax(0, 1fr);
  }
  .tiles[data-count='3'],
  .tiles[data-count='4'] {
    grid-template-columns: repeat(2, 1fr);
  }
  .tiles[data-count='5'],
  .tiles[data-count='6'],
  .tiles[data-count='7'],
  .tiles[data-count='8'],
  .tiles[data-count='9'] {
    grid-template-columns: repeat(3, 1fr);
  }
  .tiles[data-count='many'] {
    grid-template-columns: repeat(4, 1fr);
  }
  /* **映像の無い枠**（0.1.41）。映像の枠と同じ大きさで、何も映らない理由を中に書く */
  .映像の代わり {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    aspect-ratio: 16 / 9;
    min-height: 0;
    border: 1px dashed var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-secondary);
    text-align: center;
  }
  .映像の代わり p {
    margin: 0;
    font-size: var(--text-xs-size);
  }
  .tile.エージェント .映像の代わり {
    border-style: solid;
    color: var(--accent);
  }
  .tile {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    /* **はみ出しは枠で止める。**下の名札を押し出さない */
    overflow: hidden;
    /* 声の印を映像の上に重ねる基準 */
    position: relative;
  }
  video {
    width: 100%;
    aspect-ratio: 16 / 9;
    /*
      **縮んでよい**（`flex-shrink: 1` ＋ `min-height: 0`）。
      これが無いと `aspect-ratio` で決まった高さが動かず、**窓を低くしたとき
      映像が枠からはみ出す**（2026-09-12・別マシンでカメラを回している最中に出た）。
      縮んだぶんは `object-fit: cover` が切る —— **伸ばして歪ませない**
    */
    flex: 0 1 auto;
    min-height: 0;
    background: var(--bg-sunken);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    object-fit: cover;
  }
  .cap {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  /* 名札の下の 1 行（名札とは別の行。**名札を押し縮めない**） */
  .cap-note {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  /*
    **エージェントの声を鳴らしている間の印**（#50）。**映像の上に重ねる。**
    名札の下の行に置いたら、枠の高さが映像で埋まって切れ、鳴っている間も見えなかった
    （枠は `overflow: hidden`）。重ねれば、枠の高さに依らず映像の左上に出る
  */
  .agent-voice-badge {
    position: absolute;
    top: var(--space-2);
    left: var(--space-2);
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    font-size: var(--text-xs-size);
    background: var(--info-bg);
    color: var(--info-fg);
  }
  /* **帯の直下に出す。**面をまたいで同じ場所に出る */
  .notice.top {
    margin: 0 var(--space-4);
  }
  /* **×で閉じられる帯**（0.1.36）。×は右端に小さく */
  .notice.closable {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }
  .notice.closable > span {
    flex: 1;
  }
  .notice .dismiss {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 24px;
    min-height: 24px;
    padding: 4px;
    color: inherit;
    background: transparent;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .notice .dismiss:hover {
    background: var(--bg-hover);
  }
  .notice-log {
    max-height: 50vh;
    overflow-y: auto;
    overflow-x: hidden;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
  }
  .notice-log li {
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--border);
  }
  .notice-log .at {
    margin-right: 8px;
    font-family: var(--font-mono);
    font-size: var(--text-2xs-size);
    color: var(--text-tertiary);
  }
  .notice {
    margin: 0;
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--warning-bg);
    color: var(--warning-fg);
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
  }
  aside {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    /* **窓の外へ出さない。**溢れるならここの中だけで動く（映像は動かない） */
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
  }

  /*
    **縦の flex は、既定で中身を潰す**（2026-09-24 に実物で踏んだ）。

    **`2 / 12` も、`●` の付いた行も、`あなた` の行も出ず、
    その位置には罫線しか無かった**（拡大して確かめた）。

    **名簿は在った。**`aside` が縦の flex で、子は既定で `flex-shrink: 1` である ——
    **中身が縦に溢れると、名簿が高さ 0 まで潰され、`overflow: hidden` なので
    枠線だけが残る。**「罫線 1 本」はそれである。

    **こちらの画面でも薄い線になっていた**（キャプチャに写っていたのに、
    「名簿は細い帯」と読んで見過ごした）。

    **潰さない。**溢れたら `aside` が縦に転がる（`overflow-y: auto` が在る）。
  */
  aside > :global(*) {
    flex-shrink: 0;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }

  /*
    **入る／つくるの切り替え**（2026-09-24）。
    **1 枚の札の中で切り替える** —— 両方を縦に積まない
    （縦一列のままでは、使い勝手が変わらなかった）。
  */
  /*
    **押した方が分からなかった**（2026-09-24）——
    ホバーしていないと、どちらを選んでいるのか見分けられなかった。

    **原因は、存在しないトークンを書いていたこと** ——
    `var(--bg)` も `var(--text)` も `tokens.css` に無い（在るのは
    `--bg-app` / `--bg-subtle` / `--bg-sunken` / `--bg-elevated`、
    `--text-primary` / `--text-secondary` / `--text-tertiary`）。
    **地も文字色も当たらず、選んでいる側が周りと同じ見た目になっていた。**
    残っていたのは `:hover` の見た目だけで、**触ったほうが選ばれて見えた。**
  */
  .切り替え {
    display: flex;
    gap: var(--space-1);
    padding: 3px;
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
    /* **沈んだ溝。**選んだ札が浮いて見えるように、下地を落とす */
    background: var(--bg-sunken);
  }

  .切り替え button {
    /* **幅は等分し、縮める**（0.1.41）。縮めないと 2 つ目の札が溝の外へはみ出し、
       会議中の右の列（約 320px）に横スクロールが出ていた（10-29 に dev 1116×729 で見た）。
       収まらなければ字を折り返す */
    flex: 1 1 0;
    min-width: 0;
    text-align: center;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: var(--space-2) var(--space-3);
    border: 1px solid transparent;
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--text-tertiary);
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    font-weight: 400;
    /* 収まらなければ折り返す（縮めた札から字がはみ出さないように） */
    white-space: normal;
  }
  .切り替え button > :global(svg) {
    flex-shrink: 0;
  }

  /* **触れたときは、選んだときより弱く。**同じ見た目にすると、どちらか分からない */
  .切り替え button:not(.選んでいる):hover {
    background: var(--bg-hover);
    color: var(--text-secondary);
  }

  /*
    **選んでいるほうを、色だけで言わない**（DESIGN §2 原則 6）——
    **浮いた地・濃い枠・太い字**の 3 つで言う。
  */
  .切り替え button.選んでいる {
    border-color: var(--border-strong);
    background: var(--bg-elevated);
    color: var(--text-primary);
    font-weight: 600;
    box-shadow: var(--shadow-sm);
  }

  /*
    **ふだん触らない設定**（中継・留守番）。**消さずに畳む。**
    重さの違うものが、同じ大きさの札で同じ列に並んでいた。
  */
  .設定 > summary {
    cursor: pointer;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    /* **`--text-muted` は無い**（2026-09-24 に気づいた）。在るのは tertiary まで */
    color: var(--text-tertiary);
  }

  /* 畳んである間は、地を抑える（**開いている札と同じ重さに見せない**） */
  .設定:not([open]) {
    background: transparent;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    font-weight: 600;
  }
  /* **既にある警告の色をそのまま使う**（`--warning-*`）。
     新しい色を作らない —— 見た目の方向は人が決める領域である（baseline §11） */
  .notice.howling {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
  }
  .hint {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    margin: 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
  /* **会議中の入切。**映像のすぐ下に置く（探させない） */
  .controls {
    display: flex;
    gap: var(--space-2);
    justify-content: center;
    padding: var(--space-2) 0 0;
  }
  .controls button.off {
    opacity: 0.55;
  }
  /* **押せないものは、押せないように見せる。**見た目が押せるままだと、
     押して何も起きない側に「効かない」と受け取られる */
  .controls button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  /* 抜けるは、入切と見分けがつく色にする（押し間違えない） */
  .controls button.leave {
    background: var(--danger-bg);
    color: var(--danger-fg);
    border-color: var(--danger-fg);
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm-size);
  }
  .with-icon {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  /* **会議キーは畳んで置く。**全文は 346〜357 文字で 177px を占める（DESIGN.md §7 で消せない） */
  .card.key summary {
    cursor: pointer;
    font-size: var(--text-xs-size);
    color: var(--accent);
  }
  .card.key summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
    border-radius: var(--radius-sm);
  }
  .card.key textarea {
    margin-top: var(--space-2);
  }
  /* カメラの背景（D126）。枠は付けない —— 支度の札の中の 1 まとまりとして並べる */
  fieldset.bg {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    border: 0;
    min-width: 0;
  }
  fieldset.bg legend {
    padding: 0;
    margin-bottom: var(--space-1);
    color: var(--text-secondary);
  }
  .bg-sub {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding-left: 23px; /* ◉ の幅（15px）と間（--space-2）ぶん下げて、どの選択の続きかを見せる */
    font-size: var(--text-sm-size);
  }
  .bg-thumb {
    width: 64px;
    height: 36px;
    object-fit: cover;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  /* 無い機器は、あることを示さない */
  .row.dim {
    color: var(--text-tertiary);
  }
  .field-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  /* 主要な操作は 1 画面に 1 つ。コピーは控えめな見た目にする（DESIGN.md §2） */
  button.quiet {
    background: transparent;
    color: var(--accent);
    border-color: var(--accent-border);
    min-height: 28px;
    padding: 4px var(--space-3);
    font-size: var(--text-sm-size);
  }
  button.quiet:hover:not(:disabled) {
    background: var(--accent-subtle);
  }
  /*
    **打ち込む所の形は `lib/styles/forms.css` に置いた**（2026-09-10）。
    ここに残すのは**この画面だけの事情** —— 会議キーは等幅で出す
    （1 文字の違いが意味を変える・DESIGN.md §5）。
  */
  textarea {
    font-family: var(--font-mono);
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
  }
  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    align-self: flex-start;
    padding: 5px var(--space-3);
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: var(--accent);
    color: var(--text-on-accent);
    font: inherit;
    font-size: var(--text-sm-size);
    font-weight: 500;
    transition: background var(--dur-fast) var(--ease);
  }
  button:hover:not(:disabled) {
    background: var(--accent-hover);
  }
  button:disabled {
    background: var(--neutral-bg);
    color: var(--text-tertiary);
  }
  /*
    **狭いときは縦に積む**（2026-09-10・縦長の窓で実測）。
    レールを横に寝かせても `main` が横並びのままだと、
    **タブが列の中で宙に浮く。**面の中身も、横に並べると痩せて読めない
  */
  @media (max-width: 860px) {
    main {
      flex-direction: column;
    }
    .pane {
      flex-direction: column;
      overflow-y: auto;
      overflow-x: hidden;
    }
    /* 連絡帳の会話は、狭いときは幅いっぱい（300px の柱にしない） */
    .pane.contacts > :global(.card) {
      /*
        **`width: 100%` にしない。**親の内側からはみ出して、
        **右の余白が無くなっていた**（2026-09-10・縦長で実測）。
        伸ばすのは `align-self`、幅は内容に任せる
      */
      width: auto;
      align-self: stretch;
      min-width: 0;
      flex: none;
      /* **会話は下に置く。**空でも読める高さだけ持たせて、伸ばさない */
      min-height: 300px;
    }
    /* 一覧と相手は、内容ぶんだけ縦に伸びる（面ぜんぶで 1 本の巻物） */
    .pane.contacts > :global(.pane) {
      flex: none;
    }
    .pane.meeting > :global(aside) {
      width: 100%;
    }
  }
</style>
