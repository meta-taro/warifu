<script lang="ts">
  import { 閉じ込める } from '$lib/ui/trap';
  import type { Snippet } from 'svelte';
  // 連絡帳の面。**割符の入口。**
  //
  // 先に連絡帳があり、相手を選ぶと、会議・チャット・メールのどれをするかが並ぶ（2026-09-07）。
  //
  // **判断はここに置かない。**並びは `list.ts`、押せるかは `actions.ts` が決める。

  import type { Locale } from '$lib/i18n/locales';
  import RoomSeats from './RoomSeats.svelte';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import { 鍵の頭 } from '$lib/meeting/names';
  import Icon, { type IconName } from '$lib/ui/Icon.svelte';
  import Avatar from './Avatar.svelte';
  import RoomLookMenu from './RoomLookMenu.svelte';
  import { 覚えを読む, 覚える, 変える as 印を変える, 見える印, 色の値, 重ねる, type ルームの印, type 印たち } from './room-look';
  import { 名乗りを添えるか, 呼ぶ名 } from './claimed';
  import type { ProfileRow } from '$lib/bridge';
  import { できること, type 口の種類, type 状態 } from './actions';
  import { いまの様子, できることの案内, はじめの一歩を出すか } from './home';
  import { 在エージェントの印 } from './presence';
  import { macの実体, 口を足す, 起こす } from './connect';
  import { 再会の道を決める } from './reunion';
  import {
    この機械の印,
    ルームか,
    ルームのid,
    連絡帳を組む,
    type 行,
    type 素材 as 連絡帳の素材,
    押した行の選び,
  } from './list';

  interface Props {
    locale: Locale;
    素材: 連絡帳の素材;
    /** いま選んでいる相手（公開鍵か、この機械の印）。 */
    選んでいる: string | null;
    /**
     * 相手を選ぶ。**同じ行をもう一度押したら外す**（`null`）。
     *
     * 選んだあと、はじめの画面へ戻る道が無かった（2026-09-10）。
     * 外す道が無いのは、**入ったら出られないルーム**と同じである。
     */
    選ぶ: (key: string | null) => void;
    /** 口を押した。 */
    押す: (種類: 口の種類, 相手: 行) => void;
    /** 呼んでいる最中の相手。**二度押しを止める。** */
    呼んでいる: string | null;
    /** 呼び名を付ける。**空にすると忘れる**（名簿と同じ約束）。 */
    名前を付ける: (key: string, label: string) => void;
    /** 相手を戸口から降ろす。 */
    降ろす: (key: string) => void;
    /** 同じ PC の AI に「止まれ」と言う。 */
    止める: (呼び方: string) => void;
    /**
     * **いま会議キーなしで入れる相手**の公開鍵。
     *
     * 覚えている相手とは**別の集まり**である（呼び名を付けただけでは入れない）。
     * ここに居る相手にだけ「やめる」を出す —— **出しても効かない口を出さない**（D49）。
     */
    鍵なしで入れる: readonly string[];
    /**
     * 預かり所を置いているか（**D71**）。
     *
     * 置いていれば、**相手が起動していなくても**文字は届く。
     */
    預かり所がある?: boolean;
    /**
     * **いま動いている版**（0.1.41・内部の Issue 027）。「いまの様子」に出す。
     * Windows の人が「更新を確認する所が無い」と探した —— メニューにしか無かった。
     */
    版?: string;
    /** ［更新を確認する］を押した。メニューの「更新を確認…」と同じ道。 */
    更新を確かめる?: () => void;
    /**
     * この端末のプロフィール（**人と、マイ PC エージェント**）。
     *
     * **書き換えられるのはこの端末の持ち主だけ。**AI 自身の口には無い ——
     * 自分の名前を書き換えられると、**同じ機械の別のエージェントに化けられる。**
     */
    プロフィール?: readonly ProfileRow[];
    /** プロフィールを書く。**名前も紹介も空にすると消える。** */
    名乗りを書く?: (who: string, name: string, bio: string) => void;
    /**
     * **相手が名乗ったもの**（**D75**）。公開鍵 → 名前と紹介。
     *
     * **本人確認ではない。**こちらが付けた呼び名があれば、そちらが勝つ（**D46**）。
     */
    名乗られたもの?: Readonly<Record<string, { 名前: string; 紹介: string }>>;
    /** 差し替えた顔（`who` → 画面に出せる URL）。 */
    顔の画?: Readonly<Record<string, string>>;
    /** 顔を差し替える（`null` で既定へ戻す）。 */
    顔を差し替える?: (who: string, 場所: string | null) => void;
    /**
     * **こちらが書いた覚え書き**を残す（**相手の名乗りとは別**）。
     *
     * 「どの機械の、何をするエージェントか」を人が自分の言葉で残す所。
     */
    覚え書きを書く?: (key: string, note: string) => void;
    /** ルームに名前を付ける（**画面の中だけ**）。 */
    ルームに名前を付ける?: (id: string, 名前: string) => void;
    /** ルームでのエージェントの扱い（0.1.52・ルーム id → 0 ふつう／1 名指しだけ／2 読むだけ）。 */
    ルームの扱いたち?: Record<string, number>;
    /** 主催がエージェントの扱いを決める。 */
    ルームの扱いを決める?: (id: string, 扱い: number) => void;
    /** この PC にいまつながっているエージェント（呼び方）。 */
    この機械の席たち?: string[];
    /** そのルームに連れて入るエージェント。`null` は全部。 */
    連れて入る席を読む?: (id: string) => Promise<string[] | null>;
    連れて入る席を決める?: (id: string, 選び: string[] | null) => Promise<void>;
    /**
     * そのルームを抜ける。
     *
     * **抜ける口が画面に無かった**（窓を閉じるときだけ内部で抜けていた・2026-09-10）。
     */
    ルームを抜ける?: (id: string) => void;
    /**
     * その人ぶんの鍵を 1 本出して渡す（**D84**）。
     *
     * **住所を知らない相手を呼ぶ道が、画面に無かった** ——
     * 鍵をもらうのを待つしかなかった。**こちらから渡せる。**
     */
    鍵を渡す?: (相手: 行) => void;
    /**
     * そのルームに人を呼ぶ（鍵を 1 本出して渡す）。
     *
     * **ルームに誰も居ないとき、何もできなかった**（2026-09-10）——
     * 鍵を出す口はルームの面にしか無く、**このルームに呼ぶ**道が無かった。
     */
    ルームに呼ぶ?: (id: string) => void;
    /** もうその人に鍵を渡してあるか。 */
    鍵を渡してあるか?: (key: string) => boolean;
    /** **任せている相手と期限**（鍵 → UNIX 秒・0.1.44・D5 の例外）。 */
    任せている?: Readonly<Record<string, number>>;
    /** その相手の機械からの頼みを任せる（画面からだけ）。 */
    任せる?: (key: string) => void;
    /** 任せるのをやめる。 */
    任せるのをやめる?: (key: string) => void;
    /**
     * その行の未読の数（**まだ見ていない相手の行**）。0 なら出さない。
     *
     * **既読は相手へ送らない**（`chat/unread.ts`）——
     * 出せるのは「自分がどこまで見たか」だけである。
     */
    /** 選んだ相手との会話が誰に届くか（まんなかの欄に並べる・0.1.36）。 */
    届く先の欄?: Snippet;
    /** ルームを選んでいるとき、その部屋に誰が居るか（まんなかの欄の下・0.1.38）。 */
    参加者の欄?: Snippet;
    /** **入退の札**（もらったルームキーで入る／ルームをつくる・0.1.41）。何も選んでいないときの面に出す */
    入り口?: Snippet;
    /**
     * この PC の住所を読む（自分の面に出す・0.1.38）。
     * 画面のどこにも出ておらず、相手の席が contact_add で足すための住所を、人も席も取り出せなかった
     */
    住所を読む?: () => Promise<string | null>;
    未読?: (行: 行) => number;
    /** **みんなの印**（ルーム id → 印・0.1.76）。主催が配る。無いルームは元の形で出す */
    みんなの印?: 印たち;
    /** 印を決める（居る人みんなへ渡る）。3 つとも空なら外す */
    印を決める?: (id: string, 印: ルームの印) => void;
  }
  const {
    locale,
    素材,
    選んでいる,
    選ぶ,
    押す,
    呼んでいる,
    名前を付ける,
    降ろす,
    止める,
    鍵なしで入れる,
    預かり所がある = false,
    版 = '',
    更新を確かめる = () => {},
    プロフィール = [],
    名乗りを書く = () => {},
    名乗られたもの = {},
    顔の画 = {},
    顔を差し替える = () => {},
    覚え書きを書く = () => {},
    ルームに名前を付ける = () => {},
    ルームの扱いたち = {},
    ルームの扱いを決める = () => {},
    この機械の席たち = [],
    連れて入る席を読む,
    連れて入る席を決める,
    みんなの印 = {},
    印を決める = () => {},
    ルームを抜ける = () => {},
    鍵を渡す = () => {},
    ルームに呼ぶ = () => {},
    鍵を渡してあるか = () => false,
    任せている = {},
    任せる = () => {},
    任せるのをやめる = () => {},
    未読 = () => 0,
    届く先の欄,
    参加者の欄,
    入り口,
    住所を読む,
  }: Props = $props();

  /**
   * いま呼び名を付けている相手。**1 人ずつ。**
   *
   * **会議で会っただけの相手には、名前を付ける口が要る。**
   * 付けないと連絡帳に残らず、住所も覚えられない（住所だけの行は作らないため）。
   */
  let 書き換え中 = $state<string | null>(null);
  let 下書き = $state('');

  function 名付けを始める(行: 行) {
    if (行.種類 !== '人') return;
    書き換え中 = 行.key;
    下書き = 素材.覚えた.find((c) => c.key === 行.key)?.label ?? '';
  }
  function 名付けを決める(key: string) {
    名前を付ける(key, 下書き);
    書き換え中 = null;
  }

  const t = (key: MessageKey) => MESSAGES[locale][key];

  /** 写せたことを見せる時間（ms）。**押した手応えが無いと、人は二度押す。** */
  const 写した印の時間 = 1600;
  let 写した = $state(false);

  /**
   * 自分の公開鍵を写す。**渡すのは全桁。**
   *
   * 画面に出しているのは頭だけ（人が読むため）だが、
   * **渡すときに頭だけでは相手が使えない。**
   */
  /** この PC の住所。**自分を選んだときに読む**（番地は変わりうるので、開くたびに読み直す）。 */
  let 住所 = $state<string | null>(null);
  let 住所を写した = $state(false);
  $effect(() => {
    if (相手?.種類 !== '自分' || !住所を読む) return;
    void 住所を読む().then((読んだ) => (住所 = 読んだ));
  });
  async function 住所を写す() {
    if (!住所) return;
    try {
      await navigator.clipboard.writeText(住所);
    } catch {
      // **黙って失敗させない。**写せなければ、印を出さない
      return;
    }
    住所を写した = true;
    setTimeout(() => (住所を写した = false), 写した印の時間);
  }

  async function 鍵を写す(key: string) {
    try {
      await navigator.clipboard.writeText(key);
    } catch {
      // **黙って失敗させない。**写せなければ、印を出さない
      return;
    }
    写した = true;
    setTimeout(() => (写した = false), 写した印の時間);
  }

  const 区画 = $derived(連絡帳を組む(素材));
  /** 選んだ時刻（選んですぐの押し直しで選びを外さないため・`押した行の選び`） */
  let 選んだ時刻 = 0;
  $effect(() => {
    void 選んでいる;
    選んだ時刻 = performance.now();
  });
  const 相手 = $derived(
    区画.flatMap((s) => s.行たち).find((r) => r.key === 選んでいる) ?? null,
  );
  const 口たち = $derived(
    相手
      ? できること({
          種類: 相手.種類,
          住所を覚えている: 相手.住所を覚えている,
          いま会議に居る: 相手.いま会議に居る,
          // AI の行は、その 1 つがつながっているかどうかで決まる
          この機械につながっている: 相手.いま会議に居る,
          預かり所がある,
        })
      : [],
  );

  /**
   * 札の見た目。**4 枚とも、アプリと同じ線のアイコンで描く**
   * （絵文字を混ぜない —— 絵文字だけ見た目の調子が揃わない・2026-09-10）。
   */
  /**
   * 「この PC」の説明を開いているか。
   *
   * ここは説明なしには読めない（2026-09-10）。**印だけでは足りない** —— 何が ● で何が ○ かを書く。
   */
  let 説明を開いている = $state(false);

  /**
   * つなぎ方を出しているか（切れているエージェント用）。
   *
   * **グレーを緑にする道が、画面のどこにも無かった** ——
   * `warifu mcp` を知っている人だけが繋げる形だった（2026-09-10）。
   */
  let つなぎ方を開いている = $state(false);

  /** ルームを抜ける前の確かめ。**抜けると全員に伝わる。** */
  let 抜けるか確かめている = $state(false);

  /** 写した行（押した所に「写しました」と出す）。 */
  let 写した行 = $state<string | null>(null);

  /** その行を写す。**中身は端末で叩くコマンドだけ**（秘密は入らない）。 */
  async function 行を写す(中身: string) {
    await navigator.clipboard.writeText(中身);
    写した行 = 中身;
    setTimeout(() => (写した行 = null), 1500);
  }

  /** 顔を大きく出しているか（押したら大きく出す・2026-09-10）。 */
  let 顔を大きく = $state(false);

  /**
   * 初期アバターに戻す前の確かめ（モーダルで聞く・2026-09-10）。
   *
   * **差し替えた画像は消える。**押した指が滑っただけで消えないようにする。
   */
  let 戻すか確かめている = $state(false);

  /**
   * 次に会うときの道（`reunion.ts`）。**ほかの人を選んでいるときだけ。**
   */
  const 再会 = $derived(
    相手
      ? 再会の道を決める({
          種類: 相手.種類,
          住所を覚えている: 相手.住所を覚えている,
          鍵なしで入れる: 鍵なしで入れる.includes(相手.key),
        })
      : null,
  );

  /** 誰も選んでいないときに出す様子。**数えるだけ**（`home.ts`）。 */
  const 様子 = $derived(いまの様子(素材, 預かり所がある));

  const 口の見た目: Record<口の種類, { icon: IconName; label: MessageKey }> = {
    chat: { icon: 'chat', label: 'act.chat' },
    group: { icon: 'people', label: 'act.group' },
    call: { icon: 'camera', label: 'act.call' },
    calendar: { icon: 'calendar', label: 'act.calendar' },
  };

  /** 状態の札。**色だけで言わない** —— 文字を必ず添える（DESIGN §4）。 */
  const 状態の札: Record<状態, { label: MessageKey; 色: 'ok' | 'wait' | 'no' }> = {
    できる: { label: 'act.state.ok', 色: 'ok' },
    条件つき: { label: 'act.state.wait', 色: 'wait' },
    まだできない: { label: 'act.state.no', 色: 'no' },
  };

  /** 押せる札のボタンの文言。**押せない札には出さない。** */
  const 押す文言: Partial<Record<口の種類, MessageKey>> = {
    group: 'act.group.action',
    call: 'act.call.action',
  };

  /**
   * 行に出す名前。
   *
   * **文言の鍵を持つのは 2 つだけ** —— 自分と、誰もつながっていないときの
   * 「マイ PC エージェント」。つながっている AI は**呼び方をそのまま持っている**
   * （`alpha の AI` など）ので、訳そうとすると空になる（2026-09-08 に実物で出た）。
   */
  /** 数えて呼ぶルームの印（`list.ts` が付ける）。 */
  const 数えたルーム = /^room\.nth:(\d+):(\d+)$/;

  function 名(行: 行): string {
    // **生の id は出さない。**名前が無いルームは「ルーム 1（3 人）」と数えて呼ぶ
    const 数えた = 数えたルーム.exec(行.name);
    if (数えた) return format(t('room.nth'), { n: 数えた[1], m: 数えた[2] });
    // **自分の部屋・主催の名前で呼ぶ部屋**（0.1.40・`list.ts` の `名前の無いルームの呼び方`）
    if (行.name === 'room.own') return t('room.own');
    if (行.name.startsWith('room.of:')) return format(t('room.of'), { name: 行.name.slice('room.of:'.length) });
    // **名乗っているなら、その名前で呼ぶ**（この端末の人とエージェントだけ・2026-09-08）
    const 名乗り = 名乗りを引く(行)?.name;
    if (名乗り) return 名乗り;
    if (行.種類 === '自分' || 行.key === この機械の印) return t(行.name as MessageKey);
    // **相手の名乗りは、呼び名を付けていないときだけ名前になる**（D46 / `claimed.ts`）
    if (行.種類 === '人') {
      // **名前の無い人は鍵の頭でなく「名無しさん」で出す**（0.1.42）。鍵は詳しい欄と title に残す
      const 付けた = 呼び名を付けているか(行) ? 行.name : undefined;
      return 呼ぶ名(付けた, 名乗られたもの[行.key], 付けた ?? t('contacts.noname'));
    }
    return 行.name;
  }

  /**
   * その行に、こちらが付けた呼び名があるか。
   *
   * 連絡帳の行は、覚えていなければ**鍵の頭**が名前になっている
   * （`呼び名` と同じ扱い）。**鍵の頭を「呼び名」と数えない。**
   */
  function 呼び名を付けているか(行: 行): boolean {
    return !行.name.endsWith('…');
  }

  /** 行の title。**名無しさんが並んでも見分けられるよう、鍵の頭を添える。** */
  function 名の札(行: 行): string {
    const 出した = 名(行);
    return 行.種類 === '人' && 出した === t('contacts.noname') ? `${出した}（${鍵の頭(行.key)}）` : 出した;
  }

  /** いまこの機械につながっているエージェントが 1 人でも居るか。 */
  const エージェントが居る = $derived(
    区画
      .find((s) => s.title === 'contacts.this')
      ?.行たち.some((r) => r.種類 === 'AI') ?? false,
  );

  /** いま名乗りを書き換えている行の key。 */
  let 名乗り書き中 = $state<string | null>(null);
  let 名前の下書き = $state('');
  let 紹介の下書き = $state('');
  /** 覚え書きの書きかけ。**相手ごとに入れ直す。** */
  let 覚え書きの下書き = $state('');

  /** 名乗りを書き始める。**いま書いてあるものを入れておく**（消してから書き直させない）。 */
  function 名乗りを始める(行: 行) {
    const いま = 名乗りを引く(行);
    名前の下書き = いま?.name ?? '';
    紹介の下書き = いま?.bio ?? '';
    名乗り書き中 = 行.key;
  }

  /** ルームの名前を決める。**画面の中だけ。** */
  function ルームの名前を決める(行: 行) {
    const id = ルームのid(行.key);
    if (id) ルームに名前を付ける(id, 名前の下書き);
  }

  /** 書いたものを決める。**空にすると、その 1 人ぶんが消える。** */
  function 名乗りを決める(行: 行) {
    const 誰 = 行.種類 === '自分' ? 'me' : 行.key;
    名乗りを書く(誰, 名前の下書き.trim(), 紹介の下書き.trim());
    名乗り書き中 = null;
  }

  /**
   * 選んだ相手が変わったら、書きかけを入れ直す。
   *
   * **前の相手に書きかけたものを、次の相手へ持ち越さない。**
   */
  $effect(() => {
    const 誰 = 選んでいる;
    if (!誰) return;
    if (ルームか(誰)) {
      // **付けた名前だけを入れる。**行の name は、名前が無いとき
      // `room.nth:1:1`（数えて呼ぶための印）になっている ——
      // それを欄に入れると、**生の印が人に見える**（2026-09-11 に実物で出た）
      const id = ルームのid(誰);
      名前の下書き = (id && 素材.ルームの名前?.[id]) || '';
      return;
    }
    覚え書きの下書き = 素材.覚えた.find((c) => c.key === 誰)?.note ?? '';
  });

  /** その行のプロフィール。**この端末の人とエージェントにしかない。** */
  function 名乗りを引く(行: 行): ProfileRow | undefined {
    if (行.種類 === '自分') return プロフィール.find((p) => p.who === 'me');
    if (行.種類 !== 'AI') return undefined;
    // この機械の行の key は `desk:<呼び方>`。**つながっていないときの行（`desk:`）は素通し**
    return プロフィール.find((p) => p.who === 行.key);
  }

  /**
   * その行に「どのエージェントか」を添えるか。
   *
   * **名乗った名前と、どこで動いているかは別のものである。**
   * 名乗りだけを出すと、`beta` のエージェントが「alpha」と名乗ったときに
   * **人が取り違える**（**D75**）。
   */
  function エージェントを添える(行: 行): boolean {
    return 行.種類 === 'AI' && !!名乗りを引く(行)?.name;
  }

  /**
   * エージェントの札に出す文字。
   *
   * **「どこで動いているか」だけでよい。**行そのものがエージェントの行なので、
   * 「◯◯ のエージェント」の後半は繰り返しになる。
   */
  function エージェントの札(行: 行): string {
    return 行.name.replace(/ のエージェント$/, '');
  }

  /**
   * **読み上げ・名前で押すときの名**（`issues/3`）。
   *
   * 見えている文字を全部つながない。**1 つに決める。**
   * ルームは**切り詰めた文字を名前にしない** —— 名前が付いていればそれ、
   * 無ければ id の全桁（`…` は目で見るためのものである）。
   */
  function 読み上げる名(行: 行): string {
    if (ルームのid(行.key)) return 名(行);
    const エージェント = エージェントを添える(行) ? `（${エージェントの札(行)}）` : '';
    // **色だけで言わない。**読み上げにも つながっている／切れている を入れる
    const 印 = 在エージェントの印(行);
    const 在エージェント = 印 ? `（${印 === 'つながっている' ? t('presence.on') : t('presence.off')}）` : '';
    return `${名(行)}${エージェント}${在エージェント}`;
  }

  /** 顔の右上の印に重ねたときの説明。**人か、エージェントか**（2026-10-21）。 */
  const 主の名 = (主: '人' | 'エージェント') =>
    t(主 === 'エージェント' ? 'avatar.owner.agent' : 'avatar.owner.person');

  /** 差し替えた顔があれば、画面に出せる URL。 */
  function 顔の画像(行: 行): string | null {
    const 誰 = 行.種類 === '自分' ? 'me' : 行.key;
    return 顔の画[誰] ?? null;
  }

  /** その行の顔を差し替えられるか（**この端末の人と、この端末のエージェントだけ**）。 */
  function 顔を差し替えられるか(行: 行): boolean {
    return 行.種類 === '自分' || (行.種類 === 'AI' && 行.key !== この機械の印);
  }

  /** いま差し替えた顔を持っているか。 */
  function 顔を差し替えているか(行: 行): boolean {
    return !!顔の画像(行);
  }

  /** ルームごとの印（アイコンと色・0.1.69）。右クリックか行の横のボタン（0.1.76）で選ぶ。この PC の画面だけで持つ */
  // 0.1.69 の、この PC だけの印。**0.1.76 からは書き足さない。**みんなの印が無い所だけ、これで埋める
  let 手元の印たち = $state<印たち>(覚えを読む());
  const ルームの印たち = $derived(重ねる(みんなの印, 手元の印たち));
  /** メニューで選んだ。いま見えている印に重ねて、みんなの印として決める。この PC だけの印は外す */
  function 印を選んだ(id: string, 変え: ルームの印 | null) {
    const 次 = 変え === null ? {} : { ...ルームの印たち[id], ...変え };
    印を決める(id, 次);
    if (手元の印たち[id]) {
      手元の印たち = 印を変える(手元の印たち, id, null);
      覚える(手元の印たち);
    }
  }
  let 印のメニュー = $state<{ id: string; x: number; y: number } | null>(null);
  function 印のメニューを開く(e: MouseEvent, key: string) {
    const id = ルームのid(key);
    if (!id) return;
    // 文字の編集のメニュー（ContextMenu）を出さない
    e.preventDefault();
    e.stopPropagation();
    印のメニュー = { id, x: e.clientX, y: e.clientY };
  }
  /** 行の横のボタンから開く（0.1.76）。右クリックを知らない人とキーボードの人のため。ボタンの下に出す */
  function 印のメニューをボタンから開く(e: MouseEvent, key: string) {
    const id = ルームのid(key);
    if (!id) return;
    // 開いたそばから窓の click で閉じないように止める
    e.stopPropagation();
    const 枠 = (e.currentTarget as HTMLElement).getBoundingClientRect();
    印のメニュー = { id, x: 枠.left, y: 枠.bottom + 4 };
  }
</script>

<!--
  **Esc でどの幕も閉じる**（DESIGN §10-A）。
  開いている幕が無いときは何もしない
-->
<svelte:window
  onkeydown={(e) => {
    if (e.key !== 'Escape') return;
    顔を大きく = false;
    説明を開いている = false;
    戻すか確かめている = false;
    つなぎ方を開いている = false;
    抜けるか確かめている = false;
  }}
/>

{#if 印のメニュー}
  {@const 開いた = 印のメニュー}
  <RoomLookMenu
    {locale}
    x={開いた.x}
    y={開いた.y}
    印={ルームの印たち[開いた.id]}
    見える={見える印(ルームの印たち, 開いた.id)}
    変える={(変え) => {
      印を選んだ(開いた.id, 変え);
    }}
    閉じる={() => (印のメニュー = null)}
  />
{/if}

<div class="pane">
  <div class="list">
    <!--
      **右上の角に置く**（2026-09-10）。**見出しの文字に付けない。**
    -->
    <button
      type="button"
      class="ask"
      title={t('help.open')}
      aria-label={t('help.open')}
      aria-expanded={説明を開いている}
      onclick={() => (説明を開いている = !説明を開いている)}>?</button>
    {#each 区画 as 一区画 (一区画.title)}
      <h2>
        <!--
          **「この PC」だけに ? を置く。**ここは説明なしには読めない ——
          緑とグレーが何を指すのか、なぜ相手の人には丸が無いのか（2026-09-10）。

          **見出しの左の端に置き、押すと浮いて出る**（畳んで開く形にしない・2026-09-10）
        -->
        {t(一区画.title as MessageKey)}
      </h2>
      {#if 一区画.行たち.length === 0}
        <p class="hint">{t('contacts.empty')}</p>
      {/if}
      <!--
        **「マイ PC エージェント」という 1 人は居ない。**
        誰もつながっていないときに行を出すと、それが 1 人に見える ——
        つながったエージェントは、それぞれが別の 1 人である（2026-09-08）。**出すのは案内である。**
      -->
      {#if 一区画.title === 'contacts.this' && !エージェントが居る}
        <p class="hint">{t('contacts.desk.none')}</p>
      {/if}
      {#each 一区画.行たち as 行 (行.key)}
        <!-- **呼び名を変える口は、名前の隣の鉛筆だけ。**
             一覧にも出すと入力欄が 2 つ並び、どちらに打てばよいか分からなくなる
             （2026-09-07 に実物で出た）。**同じことをする口を 2 つ置かない。** -->
        <!--
          **表に出す名前は 1 つだけ**（`issues/3`）。
          中の文字を全部つなぐと `"アルファくん アルファくん alpha"` になり、
          **名前で押せず、読み上げも同じ語を繰り返す。**
          **切り詰めた文字を名前にしない** —— `…` は目で見るためのものである。
        -->
        <div class="row-wrap" class:has-look={ルームか(行.key)}>
        <button
          type="button"
          class="row"
          class:on={行.key === 選んでいる}
          aria-label={読み上げる名(行)}
          aria-pressed={行.key === 選んでいる}
          onclick={(e) => 選ぶ(押した行の選び(行.key, 選んでいる, { 回数: e.detail, 選んでからの時間: performance.now() - 選んだ時刻 }))}
          oncontextmenu={(e) => 印のメニューを開く(e, 行.key)}
        >
          <!-- **ルームは顔を持たない。**人と AI にだけ顔を出す。
               顔は名前の言い換えなので、読み上げからは外す -->
          {#if ルームか(行.key)}
            <!-- ルームの印（0.1.69・0.1.76 からみんなで同じ）。誰も選んでいなければ、id から決まる元の形 -->
            {@const 形 = 見える印(ルームの印たち, ルームのid(行.key) ?? 行.key)}
            <span class="room-mark" style={色の値(形.色) ? `color: ${色の値(形.色)}` : ''}>
              <Icon name={形.アイコン} size={16} />
              {#if 形.番号}<span class="room-no">{形.番号}</span>{/if}
            </span>
          {:else}
            <!--
              **印は顔のバッヂで出す**（緑の丸、グレーの丸・2026-09-10）。
              出すのは**分かる所だけ**（`presence.ts`）—— 相手の人には出さない
            -->
            <span class="face" aria-hidden="true">
              <Avatar 種={行.key} 大きさ={20} 画像={顔の画像(行)} 名="" {主の名} />
              {#if 在エージェントの印(行)}
                <span
                  class="badge {在エージェントの印(行) === 'つながっている' ? 'on' : 'off'}"
                  title={在エージェントの印(行) === 'つながっている' ? t('presence.on') : t('presence.off')}
                ></span>
              {/if}
            </span>
          {/if}
          <span class="name" title={名の札(行)}>{名(行)}</span>
          <!-- **まだ見ていない相手の行の数**（案 A・2026-09-11）。
               0 のときは出さない —— 0 を出すと、何も無いことが目に入り続ける -->
          {#if 未読(行) > 0}
            <!-- **数字の意味を言う**（0.1.41）。「2・7・1」が何の数か分からなかった（10-29・人が報告） -->
            <span class="unread" title={format(t('contacts.unread'), { n: 未読(行) })} aria-label={format(t('contacts.unread'), { n: 未読(行) })}>{未読(行)}</span>
          {/if}
          <!--
            **名乗りとエージェントの両方を出す**（**D75**）。
            `beta` のエージェントが「alpha」と名乗ることはできるので、
            **名前だけを見て取り違えない形**にする
          -->
          <!-- **どちらが自分のルームかを言う**（`gh issue 13`）。
               入り直すと「自分が建てたルーム」と「鍵でもらって入ったルーム」が
               2 行並ぶ。**重複ではない**が、言わないと「どちらが本物か分からない」 -->
          {#if 行.主催か}<span class="seat">{t('room.mine')}</span>{/if}
          {#if エージェントを添える(行)}<span class="seat">{エージェントの札(行)}</span>{/if}
          <!-- **在エージェントは出さない。**相手が起動しているかは分からない -->
          <!-- **在エージェントは出さない。**つながっているかどうかは、行が在ること自体で分かる -->
        </button>
        <!-- **印を変えるボタン**（0.1.76）。右クリックを知らない人とキーボードの人のため。行に重ねて、指を置いたときと焦点が来たときに出す -->
        {#if ルームか(行.key)}
          <button
            type="button"
            class="look-btn"
            aria-label={`${t('room.look.change')}（${名(行)}）`}
            title={t('room.look.change')}
            onclick={(e) => 印のメニューをボタンから開く(e, 行.key)}
          >
            <Icon name="pencil" size={14} />
          </button>
        {/if}
        </div>
      {/each}
    {/each}
  </div>

  <div class="person">
    {#if !相手}
      <!--
        **初期画面のダッシュボード**（2026-09-10）。
        相手を選ぶ前の画面で、この道具で何ができるかを出す。

        それまで**1 行だけ**だった。開いた人が最初に見る所なのに、
        **この道具が何をするものか**が書いていなかった。
      -->
      <h2 class="home"><span class="who">{t('home.title')}</span></h2>
      <p class="hint">{t('home.lead')}</p>
      <!-- **ルームに入る・つくる**（0.1.41・#18）。ルームの面は会議の間だけになったので、入り口はここ -->
      {#if 入り口}<div class="入り口">{@render 入り口()}</div>{/if}

      <!-- **いまの様子。**数えているだけで、判断はしていない -->
      <section class="now">
        <h4>{t('home.now')}</h4>
        <dl>
          <div>
            <dt>{t('home.seats')}</dt>
            <dd>{format(t('home.people'), { n: 様子.エージェント })}</dd>
          </div>
          <div>
            <dt>{t('home.rooms')}</dt>
            <!-- **室と人を分けて出す。**「1 人」だけでは、何が 1 人か分からない -->
            <dd>{format(t('home.rooms.n'), { n: 様子.ルーム, m: 様子.ルームの人 })}</dd>
          </div>
          <div>
            <dt>{t('home.contacts')}</dt>
            <dd>{format(t('home.people'), { n: 様子.覚えた })}</dd>
          </div>
          <div>
            <dt>{t('home.postbox')}</dt>
            <dd>{様子.預かり所 ? t('home.postbox.on') : t('home.postbox.off')}</dd>
          </div>
          <!-- **版と、更新を確かめる押し所**（0.1.41）。メニューにしか無く、Windows の人が見つけられなかった -->
          <div>
            <dt>{t('home.version')}</dt>
            <dd class="version">
              <span>{版}</span>
              <button type="button" class="quiet" onclick={更新を確かめる}>{t('update.check')}</button>
            </dd>
          </div>
        </dl>
      </section>

      <!-- **札は選んだあとと同じ形。**あちらは「その相手に」、ここは「この道具で」 -->
      <div class="acts">
        {#each できることの案内() as 案内 (案内.種類)}
          <div class="act" class:dim={案内.状態 === 'まだできない'}>
            <div class="top">
              <span class="glyph"><Icon name={口の見た目[案内.種類].icon} size={17} /></span>
              <span class="title" title={t(口の見た目[案内.種類].label)}>{t(口の見た目[案内.種類].label)}</span>
              <span class="tag {状態の札[案内.状態].色}">{t(状態の札[案内.状態].label)}</span>
            </div>
            <p class="why">{t(案内.訳 as MessageKey)}</p>
          </div>
        {/each}
      </div>

      {#if はじめの一歩を出すか(様子)}
        <!-- **ここから先へ進めない人にだけ、どこを押すかを言う** -->
        <section class="howto">
          <h4>{t('home.next')}</h4>
          <p class="hint">{t('home.next.hint')}</p>
        </section>
      {/if}
    {:else}
      <h2>
        {#if 相手.種類 !== 'ルーム'}
          <!-- **押したら大きく出す。**人は押せば大きくなると思う（2026-09-10） -->
          <button
            type="button"
            class="face big"
            title={t('face.big.open')}
            aria-label={t('face.big.open')}
            onclick={() => (顔を大きく = true)}
          >
            <Avatar 種={相手.key} 大きさ={40} 画像={顔の画像(相手)} 名={名(相手)} {主の名} />
          </button>
        {/if}
        <span class="who">{名(相手)}</span>
        {#if エージェントを添える(相手)}<span class="seat">{エージェントの札(相手)}</span>{/if}
        <!-- **まだ誰もつながっていない行には出さない。**
             その行は「そういう仕組みがある」という案内であって、1 人ではない -->
        {#if 相手.種類 === '自分' || (相手.種類 === 'AI' && 相手.key !== この機械の印)}
          <!-- **この端末の人と AI は、この端末の持ち主が書く。**
               名前の隣の鉛筆 1 つだけ（呼び名と同じ置き方） -->
          <button
            type="button"
            class="pencil"
            title={t('profile.edit')}
            aria-label={t('profile.edit')}
            onclick={() => 名乗りを始める(相手)}
          >
            <Icon name="pencil" size={15} />
          </button>
        {/if}
        {#if 相手.種類 === '人'}
          <!-- **名前の隣に置く。**名前を書き換える口は、名前のそばにあるのが普通である
               （2026-09-07） -->
          <button
            type="button"
            class="pencil"
            title={t('roster.name.action')}
            aria-label={t('roster.name.action')}
            onclick={() => 名付けを始める(相手)}
          >
            <Icon name="pencil" size={15} />
          </button>
        {/if}
      </h2>
      <!-- **誰に届くかを、ここに縦に並べる**（0.1.36）。会話の上では 2 段取って会話を狭めていた -->
      {#if 届く先の欄 && 相手.種類 !== '自分'}
        <div class="reach-pane">{@render 届く先の欄()}</div>
      {/if}
      {#if 書き換え中 === 相手.key}
        <div class="rename">
          <input
            type="text"
            bind:value={下書き}
            placeholder={t('roster.name.placeholder')}
            onkeydown={(e) => {
              if (e.key === 'Enter') 名付けを決める(相手.key);
              if (e.key === 'Escape') 書き換え中 = null;
            }}
          />
          <button type="button" class="quiet" onclick={() => 名付けを決める(相手.key)}>
            {t('roster.name.save')}
          </button>
        </div>
      {/if}
      <!--
        **自分の行は「プロフィール」である。**
        人は自分の名前を押したら、名前やアバターを直せると思う（2026-09-08）。
        **warifu には自分で名乗る名前が無い** —— 呼び名は相手が付ける（**D46**）ので、
        そのことを書く。**書かないと「まだ作っていないだけ」に見える。**

        **ここに口を出すなら、効く口だけにする。**
        公開鍵を渡すのは実際にやることなので、コピーだけを置く
        （何も使えない口は、在るだけで誤解を生む・2026-09-08）。
      -->
      <!-- **書いた紹介は、名前のすぐ下に出す。**プロフィールはそういう形をしている -->
      {#if 名乗りを引く(相手)?.bio}
        <p class="bio">{名乗りを引く(相手)?.bio}</p>
      {/if}

      {#if 名乗り書き中 === 相手.key}
        <div class="rename profile">
          <input
            type="text"
            bind:value={名前の下書き}
            placeholder={t('profile.name')}
            onkeydown={(e) => {
              if (e.key === 'Enter') 名乗りを決める(相手);
              if (e.key === 'Escape') 名乗り書き中 = null;
            }}
          />
          <textarea
            rows="2"
            bind:value={紹介の下書き}
            placeholder={t('profile.bio')}
            onkeydown={(e) => {
              if (e.key === 'Escape') 名乗り書き中 = null;
            }}
          ></textarea>
          <div class="tail">
            <button type="button" class="quiet" onclick={() => 名乗りを決める(相手)}>
              {t('profile.save')}
            </button>
            <button type="button" class="quiet" onclick={() => (名乗り書き中 = null)}>
              {t('profile.cancel')}
            </button>
          </div>
        </div>
      {/if}

      <!--
        **できることのダッシュボード**（2026-09-10）。
        チャット・グループチャット・カレンダー・ビデオ会議 —— **4 枚で固定**し、
        どの札にも**できる／条件つき／まだできない**と、その 1 行を必ず付ける。
      -->
      {#if 口たち.length > 0}
        <div class="acts">
          {#each 口たち as 口 (口.種類)}
            <div class="act" class:dim={口.状態 === 'まだできない'}>
              <div class="top">
                <span class="glyph"><Icon name={口の見た目[口.種類].icon} size={17} /></span>
                <span class="title" title={t(口の見た目[口.種類].label)}>{t(口の見た目[口.種類].label)}</span>
                <span class="tag {状態の札[口.状態].色}">{t(状態の札[口.状態].label)}</span>
              </div>
              <!-- **訳はどの札にも出す。**
                   訳の無い札は、使う人には壊れているとしか見えない -->
              <p class="why">{t(口.訳 as MessageKey)}</p>
              {#if 口.押せる && 押す文言[口.種類]}
                <button
                  type="button"
                  class="go primary"
                  disabled={呼んでいる === 相手.key}
                  onclick={() => 押す(口.種類, 相手)}
                >
                  {口.種類 === 'call' && 呼んでいる === 相手.key
                    ? t('act.call.working')
                    : t(押す文言[口.種類] as MessageKey)}
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {/if}

      <!--
        **次に会うときの道を、いま書いておく**（2026-09-11）。

        **覚えないことは不具合ではない** ——
        ずっと繋がっていたいとは限らない。
        悪いのは、**次にどうすればよいか画面が言わない**ことである。
      -->
      {#if 再会}
        <section class="reunion">
          <h4>{t('reunion.title')}</h4>
          <p>{t(再会.訳 as MessageKey)}</p>
          {#if 再会.道 === '鍵を渡し合う'}
            <div class="tail">
              <button type="button" class="quiet" onclick={() => 名付けを始める(相手)}>
                <Icon name="pencil" size={14} />{t('reunion.name')}
              </button>
            </div>
          {/if}
          <!-- **ルームの名前も、次に会うときの手がかりになる** -->
          <p class="hint">{t('reunion.room')}</p>
        </section>
      {/if}

      <!--
        **顔は落として差し替える**（2026-09-08）。
        **PNG / JPG / WebP を受け取り、切り取って 512px・64 KB の WebP で置く**（D87）——
        受け取ったファイルをそのまま信じない
      -->
      {#if 顔を差し替えられるか(相手)}
        <p class="hint">{t('profile.face.drop')}</p>
        {#if 顔を差し替えているか(相手)}
          <div class="tail">
            <!-- **押しても、すぐには消さない。**確かめてから消す -->
            <button type="button" class="quiet" onclick={() => (戻すか確かめている = true)}>
              {t('profile.face.clear')}
            </button>
          </div>
        {/if}
      {/if}

      {#if 相手.種類 === 'AI' && 相手.key !== この機械の印 && 名乗り書き中 !== 相手.key}
        <!-- **書けるのは持ち主だけ**であることを、書く所のそばで言う -->
        <p class="hint">{t('profile.ai.hint')}</p>
      {/if}

      {#if 相手.種類 === '自分'}
        <p class="hint">{t('contacts.me.what')}</p>
        <p class="key">
          <span class="label">{t('contacts.key.label')}</span>{鍵の頭(相手.key)}
        </p>
        <div class="tail">
          <button type="button" class="quiet" onclick={() => 鍵を写す(相手.key)}>
            <Icon name={写した ? 'check' : 'copy'} size={16} />
            {写した ? t('contacts.me.copied') : t('contacts.me.copy')}
          </button>
        </div>
        <p class="hint">{t('contacts.me.key.what')}</p>
        {#if 住所}
          <!-- **住所も出す**（0.1.38）。公開鍵とは別のもの。頭だけ見せて、写すのは全桁 -->
          <p class="key">
            <span class="label">{t('contacts.me.address.label')}</span>{住所.slice(0, 20)}…
          </p>
          <div class="tail">
            <button type="button" class="quiet" onclick={() => void 住所を写す()}>
              <Icon name={住所を写した ? 'check' : 'copy'} size={16} />
              {住所を写した ? t('contacts.me.copied') : t('contacts.me.address.copy')}
            </button>
          </div>
          <p class="hint">{t('contacts.me.address.what')}</p>
        {/if}
        <p class="hint">{t('contacts.me.share')}</p>
        <p class="hint">{t('contacts.me.name')}</p>

        <!--
          **手順を書く**（2026-09-09）。
          公開鍵をコピーする目的と、相手とつながるまでの順番が書いていなかった。

          **鍵を出す口はあったが、順番が無かった。**押せる口を並べただけでは、
          初めての人は**どれから押すのか**が分からない。
        -->
        <section class="howto">
          <h4>{t('howto.title')}</h4>
          <ol>
            <li>{t('howto.1')}</li>
            <li>{t('howto.2')}</li>
            <li>{t('howto.3')}</li>
            <li>{t('howto.4')}</li>
          </ol>
          <!-- **公開鍵とルームの鍵を取り違えさせない。**別のものである -->
          <p class="hint">{t('howto.key')}</p>
        </section>
      {/if}
      {#if 相手.種類 === 'ルーム'}
        <!-- **ルームは押して見るもの。**口は出さない（居るだけ） -->
        <p class="hint">
          {相手.いま会議に居る ? t('room.members.some') : t('room.alone')}
        </p>
        <!--
          **どの部屋に映像が付いているかを、開く前に出す**（**D112** / **#36**）。

          Windows での実測（2026-09-15）——
          **2 つ建てたつもりがないのに部屋が 2 つあり、
          どちらに映像が付いているか画面のどこにも書いていなかった。**

          `映像の札()` は 09-16 に書いてあったが、**画面が値を持っていなかった**ので
          **一度も出ていなかった**（2026-09-18 に繋いだ）。
        -->
        {#if 相手.映像が付いている}
          <p class="hint strong"><Icon name="camera" size={14} />{t('room.hasvideo')}</p>
        {/if}
        <!-- **その場で呼べる。**鍵を出す口を、ルームの面まで探しに行かせない。
             **主催している部屋にだけ出す**（0.1.37）。鍵は主催している部屋の分しか出ないので、
             ゲストで入っている部屋に出すと、押したら別の部屋の鍵が出る -->
        <!-- 人を呼ぶのはいちばん使う手なので、畳んだ欄の外に出す。畳んだ中にあると見つけられなかった -->
        {#if 相手.主催か}
        <div class="tail">
          <button
            type="button"
            class="primary"
            onclick={() => {
              const id = ルームのid(相手.key);
              if (id) ルームに呼ぶ(id);
            }}
          >
            <Icon name="key" size={16} />{t('room.invite')}
          </button>
        </div>
        {/if}
        <!-- **このルームの手入れは畳む**（0.1.41・#18）。ふだんはチャットだけを見る -->
        <details class="このルーム">
        <summary>{t('room.manage')}</summary>
        <!--
          **ルームに名前を付けられる**（2026-09-08）。
          名前が無いと、どのルームか人が見分けられない。
          **名前はこの画面の中だけ** —— ルーム id はその場限りのものなので、
          置き場所へ書くと使い終わった名前が溜まっていく
        -->
        <div class="rename">
          <input
            type="text"
            value={名前の下書き}
            placeholder={t('room.name')}
            oninput={(e) => (名前の下書き = e.currentTarget.value)}
            onkeydown={(e) => {
              if (e.key === 'Enter') ルームの名前を決める(相手);
            }}
          />
          <button type="button" class="quiet" onclick={() => ルームの名前を決める(相手)}>
            {t('profile.save')}
          </button>
        </div>
        <p class="hint">{t('room.name.hint')}</p>
        <!-- **この部屋のエージェントの扱い**（0.1.52）。社外の人が居る部屋で、エージェントが勝手に話さないように。
             **決めるのは主催だけ**（ゲストには今の扱いを見せるだけ） -->
        {#each [ルームのid(相手.key)] as 部屋id (部屋id)}
        {@const 扱い = 部屋id ? (ルームの扱いたち[部屋id] ?? 0) : 0}
        <div class="rule">
          <span class="label">{t('room.rule.label')}</span>
          {#if 相手.主催か && 部屋id}
            <select
              value={String(扱い)}
              onchange={(e) => ルームの扱いを決める(部屋id, Number(e.currentTarget.value))}
            >
              <option value="0">{t('room.rule.normal')}</option>
              <option value="1">{t('room.rule.mention')}</option>
              <option value="2">{t('room.rule.read')}</option>
            </select>
          {:else}
            <span class:strong={扱い !== 0}>
              {t(扱い === 1 ? 'room.rule.mention' : 扱い === 2 ? 'room.rule.read' : 'room.rule.normal')}
            </span>
          {/if}
        </div>
        <p class="hint">{t(相手.主催か ? 'room.rule.hint.host' : 'room.rule.hint.guest')}</p>
        {#if 部屋id && 連れて入る席を読む && 連れて入る席を決める}
          <RoomSeats {locale} {部屋id} つながっている={この機械の席たち} 読む={連れて入る席を読む} 決める={連れて入る席を決める} />
        {/if}
        {/each}
        <!-- **抜ける口を置く。**入ったら出られないルームにしない -->
        <div class="tail">
          <button type="button" class="quiet" onclick={() => (抜けるか確かめている = true)}>
            {t('room.leave')}
          </button>
        </div>
        </details>
        {#if 参加者の欄}{@render 参加者の欄()}{/if}
      {/if}
      {#if 相手.種類 === '人'}
        <!--
          **本人の名乗りは、呼び名と違うときだけ添える**（**D75** / `claimed.ts`）。
          名乗った名前は誰でも真似できるので、**呼び名と食い違っていることが
          その場で分かる必要がある。**
        -->
        {#if 名乗りを添えるか(呼び名を付けているか(相手) ? 相手.name : undefined, 名乗られたもの[相手.key])}
          <p class="hint">
            {format(t('contacts.claimed'), { name: 名乗られたもの[相手.key].名前 })}
          </p>
        {/if}
        {#if 名乗られたもの[相手.key]?.紹介}
          <p class="bio">{名乗られたもの[相手.key].紹介}</p>
        {/if}
        <p class="key">
          <span class="label">{t('contacts.key.label')}</span>{鍵の頭(相手.key)}
        </p>
        <!--
          **こちらが書く覚え書き**（2026-09-08）。
          **相手が名乗ったものとは別** —— 名乗りは相手の都合で変わるが、これは変わらない
        -->
        <div class="rename profile">
          <textarea
            rows="2"
            bind:value={覚え書きの下書き}
            placeholder={t('contacts.note')}
          ></textarea>
          <div class="tail">
            <button
              type="button"
              class="quiet"
              onclick={() => 覚え書きを書く(相手.key, 覚え書きの下書き)}
            >
              {t('profile.save')}
            </button>
          </div>
        </div>
        <p class="hint">{t('contacts.note.hint')}</p>
        <!--
          **任せる**（0.1.44・D5 の例外）。届いた文字は相手の言い分であって指示ではない ——
          その例外を、**受け取る側の人が、相手の機械ごとに・期限つきで**作る。エージェントの口からは作れない
        -->
        <div class="delegate">
          {#if 任せている[相手.key]}
            <p class="hint">
              {format(t('contacts.delegate.active'), {
                until: new Date(任せている[相手.key] * 1000).toLocaleDateString(locale),
              })}
            </p>
            <button type="button" class="quiet" onclick={() => 任せるのをやめる(相手.key)}>
              {t('contacts.delegate.off')}
            </button>
          {:else}
            <button type="button" class="quiet" onclick={() => 任せる(相手.key)}>
              {t('contacts.delegate.on')}
            </button>
            <p class="hint">{t('contacts.delegate.hint')}</p>
          {/if}
        </div>
      {/if}
      {#if 相手.種類 === 'AI' && 相手.いま会議に居る}
        <!-- **落とすしか止め方が無い状態にしない**（`issues/014`）。
             相手を殺すのではなく、受けた側が自分で降りる -->
        <div class="tail">
          <button type="button" class="quiet" onclick={() => 止める(相手.name)}>
            {t('act.desk.stop')}
          </button>
        </div>
        <p class="why">{t('act.desk.stop.hint')}</p>
      {/if}
      {#if 相手.種類 === 'AI' && !相手.いま会議に居る}
        <!--
          **「切れています」だけでは、どうすればよいか分からない。**
          叩くものを画面が出す（`connect.ts`）—— **割符が代わりに叩かない**（D56）
        -->
        <p class="hint">{t('contacts.desk.none')}</p>
        <div class="tail">
          <button type="button" class="primary" onclick={() => (つなぎ方を開いている = true)}>
            <Icon name="link" size={16} />{t('connect.open')}
          </button>
        </div>
      {/if}

      <!--
        **文字を打つ口は置かない**（2026-09-08）。押して何が起こるか分からない口になっていた。
        **行を選んだ時点で、その相手との会話は開いている** ——
        押しても何も起きない口は、誤解しか生まない。**どこに打つかだけを言う。**
      -->
      <!--
        **自分には出さない**（2026-09-10）——
        **自分を選んでいる間、右の欄は出ない。**自分あての口が無いためである。
        出ない欄を案内するのは、嘘である。
      -->
      {#if 相手.種類 !== 'ルーム' && 相手.種類 !== '自分'}
        <p class="hint">{t('contacts.where')}</p>
      {/if}

      {#if 相手.種類 === '人'}
        <!--
          **こちらから鍵を渡せる**（**D84**）。
          住所を知らない相手を呼ぶ道が、画面に無かった ——
          **鍵をもらうのを待つしかなかった。**
        -->
        <div class="tail">
          <button type="button" class="primary" onclick={() => 鍵を渡す(相手)}>
            <Icon name="key" size={16} />{t('key.hand')}
          </button>
        </div>
        {#if 鍵を渡してあるか(相手.key)}
          <p class="why">{t('key.hand.again')}</p>
        {/if}

        <!-- **相手が起動しているかは分からない。**分からないと出す（§2 原則 7） -->
        <p class="hint">{t('contacts.presence.none')}</p>


        {#if 鍵なしで入れる.includes(相手.key)}
          <!-- **一度通した相手は、閉じても忘れない**（D58）。だから取り消す口が要る。
               **覚えているだけの相手には出さない** —— 出しても効かない -->
          <div class="tail">
            <button type="button" class="quiet" onclick={() => 降ろす(相手.key)}>
              {t('contacts.forget')}
            </button>
          </div>
          <p class="why">{t('contacts.forget.hint')}</p>
        {/if}
      {/if}
    {/if}
  </div>

  <!--
    **説明はまんなかに出す**（背景は透過の黒・2026-09-10）。**畳んで開く形にしない。**
  -->
  {#if 説明を開いている}
    <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('help.this.title')}>
      <div class="箱 help">
        <p class="what">{t('help.this.title')}</p>
        <dl>
          <div>
            <dt><span class="badge on" aria-hidden="true"></span></dt>
            <dd>{t('help.this.me')}</dd>
          </div>
          <div>
            <dt><span class="badge on" aria-hidden="true"></span></dt>
            <dd>{t('help.this.on')}</dd>
          </div>
          <div>
            <dt><span class="badge off" aria-hidden="true"></span></dt>
            <dd>{t('help.this.off')}</dd>
          </div>
        </dl>
        <p class="foot">{t('help.this.others')}</p>
        <div class="tail">
          <button type="button" class="quiet" onclick={() => (説明を開いている = false)}>
            {t('help.close')}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- **抜ける前に確かめる。**抜けたことは全員に伝わる -->
  {#if 抜けるか確かめている && 相手 && ルームのid(相手.key)}
    <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('room.leave.confirm')}>
      <div class="箱">
        <p class="what">{t('room.leave.confirm')}</p>
        <p class="hint">{t('room.leave.hint')}</p>
        <div class="tail">
          <button
            type="button"
            onclick={() => {
              const id = ルームのid(相手.key);
              if (id) ルームを抜ける(id);
              抜けるか確かめている = false;
            }}
          >
            {t('room.leave.do')}
          </button>
          <button type="button" class="quiet" onclick={() => (抜けるか確かめている = false)}>
            {t('profile.cancel')}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- **つなぎ方。**叩くものを出す（写せる） -->
  {#if つなぎ方を開いている && 相手}
    <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('connect.title')}>
      <div class="箱 つなぎ方">
        <p class="what">{t('connect.title')}</p>
        <p class="hint">{t('connect.lead')}</p>

        <p class="step">{t('connect.step1')}</p>
        {#each [口を足す(), 口を足す(macの実体)] as 一行 (一行)}
          <div class="cmd">
            <code>{一行}</code>
            <button type="button" class="quiet" onclick={() => void 行を写す(一行)}>
              <Icon name={写した行 === 一行 ? 'check' : 'copy'} size={14} />
              {写した行 === 一行 ? t('connect.copied') : t('connect.copy')}
            </button>
          </div>
        {/each}

        <p class="step">{t('connect.step2')}</p>
        <p class="step">{t('connect.step3')}</p>

        <!--
          **もう動いているエージェントには、貼って頼める**（2026-09-10）。
          **この PC のエージェント向け** —— 別の端末のものは、そちらで叩いてもらう
        -->
        <p class="step">{t('connect.paste')}</p>
        <p class="hint">{t('connect.paste.hint')}</p>
        {#each [format(t('connect.paste.body'), { cmd: 口を足す() })] as 文 (文)}
          <div class="cmd paste">
            <code>{文}</code>
            <button type="button" class="quiet" onclick={() => void 行を写す(文)}>
              <Icon name={写した行 === 文 ? 'check' : 'copy'} size={14} />
              {写した行 === 文 ? t('connect.copied') : t('connect.copy')}
            </button>
          </div>
        {/each}

        <p class="step">{t('connect.wake')}</p>
        <div class="cmd">
          <code>{起こす(相手.name)}</code>
          <button type="button" class="quiet" onclick={() => void 行を写す(起こす(相手.name))}>
            <Icon name={写した行 === 起こす(相手.name) ? 'check' : 'copy'} size={14} />
            {写した行 === 起こす(相手.name) ? t('connect.copied') : t('connect.copy')}
          </button>
        </div>

        <p class="foot">{t('connect.docs')}</p>
        <div class="tail">
          <button type="button" class="quiet" onclick={() => (つなぎ方を開いている = false)}>
            {t('help.close')}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- **顔を大きく。**押した所を大きくするだけで、他には何もしない -->
  {#if 顔を大きく && 相手 && 相手.種類 !== 'ルーム'}
    <div
      class="幕"
      role="button"
      tabindex="-1"
      aria-label={t('help.close')}
      onclick={() => (顔を大きく = false)}
      onkeydown={(e) => {
        if (e.key === 'Escape' || e.key === 'Enter') 顔を大きく = false;
      }}
    >
      <!-- **閉じる口は置かない。**どこを押しても閉じる（2026-09-10） -->
      <div class="大きい顔">
        <Avatar 種={相手.key} 大きさ={280} 画像={顔の画像(相手)} 名={名(相手)} />
        <p class="who">{名(相手)}</p>
      </div>
    </div>
  {/if}

  <!-- **戻す前に確かめる。**差し替えた画像は消える -->
  {#if 戻すか確かめている && 相手}
    <div class="幕" role="dialog" aria-modal="true" use:閉じ込める aria-label={t('face.clear.confirm')}>
      <div class="箱">
        <p class="what">{t('face.clear.confirm')}</p>
        <p class="hint">{t('face.clear.confirm.hint')}</p>
        <div class="tail">
          <button
            type="button"
            onclick={() => {
              顔を差し替える(相手.種類 === '自分' ? 'me' : 相手.key, null);
              戻すか確かめている = false;
            }}
          >
            {t('face.clear.do')}
          </button>
          <button type="button" class="quiet" onclick={() => (戻すか確かめている = false)}>
            {t('profile.cancel')}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .pane {
    display: grid;
    grid-template-columns: 260px minmax(0, 1fr);
    gap: var(--space-3);
    flex: 1;
    min-height: 0;
  }
  .list {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  .person {
    /*
      **窓の幅ではなく、この欄の幅で切り替える**（真ん中の欄が潰れていた・2026-09-10）。
      窓が広くても、この欄は 340px しかないことがある ——
      そのとき札を 2 列にすると、**題が 1 文字ずつ縦に折れる**
    */
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: var(--space-2) 0 4px;
    font-size: var(--text-sm-size);
    font-weight: 600;
  }
  /* **名前の隣の鉛筆。**押せることは分かるが、名前より前に出ない */
  button.pencil {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 24px;
    min-height: 24px;
    padding: 4px;
    color: var(--text-tertiary);
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  button.pencil:hover {
    color: var(--text-primary);
    background: var(--bg-app);
    border-color: var(--border);
  }
  .list h2:first-child {
    margin-top: 0;
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 8px;
    font: inherit;
    font-size: var(--text-sm-size);
    text-align: left;
    color: var(--text-primary);
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .room-mark {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    flex: none;
  }
  /* ルームの番号（0.1.76）。アイコンの色のまま、太く小さく */
  .room-no {
    font-size: var(--text-xs-size);
    line-height: 1;
    font-weight: 700;
  }
  /* 行と、印を変えるボタンを重ねる（ボタンの中にボタンは置けない） */
  .row-wrap {
    position: relative;
  }
  .look-btn {
    position: absolute;
    top: 50%;
    right: 4px;
    transform: translateY(-50%);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    padding: 0;
    color: var(--text-secondary);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    cursor: pointer;
    opacity: 0;
  }
  .row-wrap:hover .look-btn,
  .look-btn:focus-visible {
    opacity: 1;
  }
  /* 鉛筆が出ている間は、下に重なる右端の札（「あなたが建てた」）を隠す（0.1.76）。
     字の上に鉛筆が半端に重なり、「あなたが建」と読めていた。札は場所を残したまま隠すので、名前は動かない */
  .row-wrap.has-look:hover .seat,
  .row-wrap.has-look:focus-within .seat {
    visibility: hidden;
  }
  .row.on {
    background: var(--bg-app);
    border-color: var(--border);
  }
  .row .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    /* **2 行まで折り返す**（0.1.41）。1 行で切ると「docs-site の…」「受付係…」と
       誰か分からなかった（10-29・Windows で人が報告）。それでも入らなければ切り、全文は title に */
    white-space: normal;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    text-align: left;
  }
  .howto {
    margin-top: 1rem;
    padding: 0.75rem 0.9rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }

  .howto h4 {
    margin: 0 0 0.5rem;
    font-size: 0.85rem;
    font-weight: 600;
  }

  .howto ol {
    margin: 0;
    padding-left: 1.2rem;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    font-size: 0.82rem;
    line-height: 1.5;
  }

  .howto .hint {
    margin-top: 0.5rem;
  }

  .key {
    margin: 0;
    font-family: var(--font-mono);
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .key .label {
    margin-right: 6px;
    /* **`--font-sans` は無い**（2026-09-24 に機械が見つけた）。在るのは `--font-ui` */
    font-family: var(--font-ui);
    color: var(--text-tertiary);
  }
  /*
    **狭いときは、一覧と相手を縦に積む**（2026-09-10・縦長で実測）。
    260px ＋ 相手を横に並べると、札が窮屈で題が折れる
  */
  @media (max-width: 720px) {
    .pane {
      grid-template-columns: 1fr;
      grid-template-rows: auto auto;
    }
    .list {
      max-height: 260px;
    }
    /*
      **入れ子の巻物をやめる。**縦長では、面ぜんぶが 1 本の巻物になる ——
      相手の欄だけが 270px の窓になっていて、**できることの札が見えなかった**
      （2026-09-10 に縦長で実測）
    */
    .person {
      overflow: visible;
      min-height: 0;
    }
  }
  /* もっと狭ければ、札は 1 列 */
  @media (max-width: 520px) {
    .acts {
      grid-template-columns: 1fr;
    }
  }

  /* ── 在エージェントの丸 ─────────────────────────────────────────────
     **色だけで言わない。**押したときの説明（title）と ? の説明で言う */
  .face {
    position: relative;
    display: inline-flex;
    flex: none;
    line-height: 0;
  }
  .badge {
    position: absolute;
    right: -1px;
    bottom: -1px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    /* 地と同じ色で縁を取る。**顔の上に乗っても輪郭が読める** */
    box-shadow: 0 0 0 2px var(--bg-subtle);
  }
  .badge.on {
    background: #3fa45b;
  }
  .badge.off {
    background: var(--text-tertiary);
  }
  .row.on .badge {
    box-shadow: 0 0 0 2px var(--bg-app);
  }

  /* ── 「?」 ─────────────────────────────────────────────
     **縁を持たない淡い丸。**見出しの左の端に置く */
  .ask {
    position: absolute;
    top: var(--space-3);
    right: var(--space-3);
    z-index: 2;
    width: 24px;
    height: 24px;
    padding: 0;
    display: inline-grid;
    place-items: center;
    font: inherit;
    font-size: var(--text-xs-size);
    font-weight: 700;
    line-height: 1;
    color: var(--text-tertiary);
    background: var(--bg-sunken);
    border: none;
    border-radius: var(--radius-full);
    cursor: help;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .ask:hover,
  .ask[aria-expanded='true'] {
    color: var(--accent);
    background: var(--accent-subtle);
  }

  /* 説明の中身。**幕はほかの窓と同じ**（`.幕` / `.箱`） */
  .help {
    width: 380px;
    font-size: var(--text-sm-size);
    line-height: var(--text-base-line);
    color: var(--text-secondary);
  }
  .help dl {
    display: grid;
    gap: var(--space-3);
    margin: var(--space-2) 0 0;
  }
  .help dl > div {
    display: grid;
    grid-template-columns: 10px 1fr;
    gap: var(--space-3);
    align-items: start;
  }
  .help dt,
  .help dd {
    margin: 0;
  }
  .help dd {
    color: var(--text-primary);
  }
  /* **相手に丸が無い理由。**線で仕切って、上の 3 行と分ける */
  .help .foot {
    margin: var(--space-4) calc(-1 * var(--space-5)) 0;
    padding: var(--space-3) var(--space-5) 0;
    border-top: 1px solid var(--border);
  }
  .help .badge {
    position: static;
    display: block;
    width: 10px;
    height: 10px;
    margin-top: 6px;
    box-shadow: none;
  }

  /* ── 顔を大きく／戻す確かめ ──────────────────────────── */
  /* 押せる顔。**枠も地も持たせない**（顔そのものが押す所である） */
  .face.big {
    padding: 0;
    border: none;
    background: none;
    border-radius: var(--radius-full);
    cursor: zoom-in;
    transition: transform var(--dur-fast) var(--ease);
  }
  .face.big:hover {
    transform: scale(1.06);
  }

  /*
    **幕・箱・大きい顔の見た目は `lib/styles/overlay.css` に置いた。**
    Svelte の `<style>` はその部品の中だけに当たるので、
    ここに書くと `+page.svelte` の幕が素のままになる（2026-09-10 に実物で出た）。
  */
  /* つなぎ方。**叩く行は等幅で、そのまま写せる形に置く** */
  .つなぎ方 {
    width: 560px;
  }
  .つなぎ方 .step {
    margin: var(--space-3) 0 0;
    font-size: var(--text-sm-size);
    font-weight: 600;
    color: var(--text-primary);
  }
  .つなぎ方 .foot {
    margin: var(--space-4) calc(-1 * var(--space-5)) 0;
    padding: var(--space-3) var(--space-5) 0;
    border-top: 1px solid var(--border);
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .cmd {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-2);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
  }
  /* 貼る文は長い。**折り返して全部見せる**（コマンドは 1 行のまま） */
  .cmd.paste code {
    white-space: pre-wrap;
    overflow-x: visible;
  }
  .cmd code {
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: var(--text-xs-size);
    color: var(--text-primary);
  }
  .cmd button {
    flex: none;
  }

  .箱 .tail {
    margin-top: var(--space-3);
    justify-content: flex-end;
  }

  /* いまの様子。**数字は等幅で並べる**（桁が動くと読み違える） */
  .now dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--space-2);
    margin: var(--space-2) 0 0;
  }
  .now dt {
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .now dd {
    margin: 2px 0 0;
    font-size: var(--text-md-size);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  /* 版の横に、更新を確かめる押し所。数字と同じ行に置く */
  .now dd.version {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }

  /* できることの札。**枠線 1 本を共有して並べる**（1 枚ずつ影を付けない） */
  .acts {
    /* **縮ませない。**縮むと最後の札が切れる（2026-09-10 に実物で出た） */
    flex: none;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1px;
    margin-top: var(--space-3);
    background: var(--border);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    overflow: hidden;
  }
  /* **欄が狭ければ 1 列。**題を折らせない */
  @container (max-width: 460px) {
    .acts {
      grid-template-columns: 1fr;
    }
    .now dl {
      grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
    }
  }
  .act {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3) var(--space-3) var(--space-4);
    background: var(--bg-elevated);
  }
  .act .top {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .act .title {
    font-weight: 600;
    /* **1 文字ずつ縦に折れるのを止める。**溢れたら省略する */
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .act .why {
    margin: 0;
  }
  .glyph {
    width: 30px;
    height: 30px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--radius-sm);
    border: 1px solid var(--accent-border);
    background: var(--accent-subtle);
    color: var(--accent);
  }
  /* 状態の札。**色だけで言わない** —— 文字が主で、地は補助である */
  .tag {
    margin-left: auto;
    font-size: var(--text-2xs-size);
    line-height: var(--text-2xs-line);
    letter-spacing: 0.04em;
    padding: 0 8px;
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  .tag.ok {
    background: var(--success-bg);
    color: var(--success-fg);
  }
  .tag.wait {
    background: var(--warning-bg);
    color: var(--warning-fg);
  }
  .tag.no {
    background: var(--neutral-bg);
    color: var(--neutral-fg);
  }
  /* **まだできない札は、沈ませる。**消さない —— 無いことを読ませる */
  .act.dim .glyph,
  .act.dim .title {
    opacity: 0.55;
  }
  .act .go {
    margin-top: var(--space-2);
    align-self: flex-start;
  }
  button:not(.row) {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 8px 14px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--text-primary);
    background: var(--bg-app);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  button.primary {
    color: var(--text-on-accent);
    background: var(--accent);
    border-color: transparent;
  }
  /* **押せないものは、押せないように見せる**（D49） */
  button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .rename {
    display: flex;
    gap: 6px;
    padding: 2px 0;
  }
  /* **形は `forms.css`。**ここは幅だけ */
  .rename input {
    flex: 1;
    min-width: 0;
  }
  /* **この部屋のエージェントの扱い**（0.1.52）。見出しと選ぶ所を 1 行に。選ぶ所の形は `forms.css` */
  .rule {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    padding: 6px 0 2px;
  }
  .rule .label {
    color: var(--text-secondary);
  }
  .rule select {
    min-width: 0;
    max-width: 100%;
  }
  .rule .strong {
    font-weight: 600;
  }
  /* **プロフィールは縦に積む。**名前と紹介は別の物である */
  .rename.profile {
    flex-direction: column;
  }
  .rename.profile textarea {
    color: var(--text-primary);
    background: var(--bg-app);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    resize: none;
  }
  /* **名前は切らない。**狭ければエージェントの札のほうが下へ回る ——
     名前が「図…」になるくらいなら、2 行になったほうがよい */
  h2 {
    flex-wrap: wrap;
  }
  h2 .who {
    white-space: nowrap;
  }
  /* **どのエージェントか。**名乗りより弱く、しかし読める（取り違えを防ぐためのもの） */
  .seat {
    flex: none;
    font-size: var(--text-2xs-size);
    color: var(--text-tertiary);
    white-space: nowrap;
  }
  /* 書いた紹介。**名前のすぐ下** */
  .bio {
    margin: 0 0 var(--space-2);
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    color: var(--text-secondary);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .tail {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  button.quiet {
    padding: 5px 10px;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
    background: transparent;
    border-color: var(--border);
  }
  .why {
    margin: 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
  @media (max-width: 860px) {
    .pane {
      grid-template-columns: 1fr;
    }
  }
  .reach-pane {
    margin: var(--space-2) 0;
  }
  /* **まだ見ていない行の数**（2026-09-11 に数えだしたが、形を書いておらず、
     ただの数字に見えて気づかれなかった・0.1.36）。丸い札にして目に入れる */
  .unread {
    flex: none;
    min-width: 18px;
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    font-weight: 700;
    line-height: 18px;
    text-align: center;
    color: var(--on-accent);
    background: var(--accent);
    border-radius: var(--radius-full);
  }
  /* このルームの手入れ（畳んだ札）と、入り口の札（0.1.41・#18） */
  details.このルーム {
    margin: var(--space-2) 0;
  }
  details.このルーム > summary {
    cursor: pointer;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
  }
  .入り口 {
    margin: var(--space-3) 0;
  }
</style>
