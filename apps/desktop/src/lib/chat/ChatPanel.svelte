<script lang="ts">
  // 会話。**連絡帳の面でも会議の面でも、同じ 1 本を出す。**
  //
  // **相手ごとの会話があるように見せない**（DESIGN §2 原則 7）。
  // 送った文字は会議に居る全員と、マイ PC エージェント に届く ——
  // 個別に届くと誤解した人は、見られたくないものを書く。
  //
  // **判断はここに置かない。**押せるかどうかは `$lib/meeting/stage` の
  // `届く先がある` が決める。ここは出すだけ。

  import { 送り方 } from '$lib/ui/motion';
  import { 閉じ込める } from '$lib/ui/trap';
  import { 送ってよい, 差出人の顔, 入退の行を今の名で, type 会話行 } from '$lib/meeting/announce';
  import { 人の名を言い換える, エージェントの名を言い換える, エージェントの札, 行の差出人名, 今のエージェントの札 } from './name';
  import { 話し手の場所 } from './speaker-place.svelte';
  import { 行の顔の画 } from './peer-face';
  import { 返信で呼ぶ名, 返信の呼びを足す, 返信の呼びを外す } from './reply-mention';
  import type { 見出し } from './destination';
  import Avatar from '$lib/contacts/Avatar.svelte';
  import { 新しい行が来たとき, 底に着いた, 見えたときに送るか, type 位置 } from './scroll';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import Icon from '$lib/ui/Icon.svelte';
  import { 色の値, type 見える形 } from '$lib/contacts/room-look';
  import { tick, untrack, type Snippet } from 'svelte';
  import { 画像を拾う } from './image';
  import { 時刻の札 } from './history';
  import { 区切りを見る, 地の色, 帯の札, 行の時を読む, type 区切り, type 行の時 } from './time-band';
  import Markdown from './Markdown.svelte';
  import { 上限で止めたか, 欄の高さ } from './grow';
  import { 部屋を替える, type 下書きの控え as 下書きの控えの型 } from './draft';
  import { 吹き出しの形, 機械に色を振る, 機械の頭, 畳むか, 図を含むか } from './bubble';
  import Reach from './Reach.svelte';
  import FileCard from './FileCard.svelte';
  import { 秘密らしいもの, 秘密を言う, type 秘密の種類 } from './secret';
  import { 伏せる, 設定を読む } from './abuse';
  import { 写しか, 写しの名, 呼べる名に広げる, 候補を入れる, 候補を出す, 宛ての名, 宛てられたか, 頭の呼びを外す, 全員の呼び, 組の候補, 組で呼ばれる名, 当たらない呼び, 近い名, type 打ちかけ, type 部屋の組 as 組の型 } from './mention';
  import { 受けを見る, 受ける押し所を出すか } from './ack';
  import { 反応の組, 反応をまとめる } from './react';
  import { サイトの名 } from './link-card';
  import { openLink } from '$lib/bridge';
  import { 画像をまとめる } from './pic-run';
  import {
    キーの向き,
    ホイールで寄せる,
    めくる,
    引っ張る,
    払いの向き,
    等倍,
    絵を開く,
    type 寄せ,
    type 見ている絵,
  } from './gallery';
  import { 一度に描く行, 描く頭, 行が増えたときの描く数, 前を読んだ描く数, 含める描く数, 最初に描く行, 次に広げる描く数 } from './draw-window';
  import { 隠れている間は止める, type 止めた会話 } from './hidden';
  import {
    自分宛ての数,
    絞りに合う行,
    タグを数える,
    文字の段,
    文字の画素,
    文字の大きさを読む,
    type 文字の大きさ,
  } from './narrow';

  interface Props {
    locale: Locale;
    会話: readonly 会話行[];
    /** 打ったものに届く先があるか。 */
    届く先がある: boolean;
    /**
     * いま打てない訳（文言の鍵）。打てるなら `null`。
     *
     * **ルームの話を、エージェントの話にすり替えない**（`chat/delivery.ts`）——
     * 繋がっていないエージェントを選んでいるのに「鍵を渡して、入ってもらうと
     * 送れます」と出ていた（2026-09-10 に実物で出た）。
     */
    打てない訳?: string | null;
    /** 会議に人が居るか（案内の文言が変わる）。 */
    会議中: boolean;
    /** この機械につながっている人数。 */
    この機械の人数: number;
    /**
     * 送る。**中身は呼ぶ側が持つ**（下書きもここでは持たない）。
     * `秘密を承知` は、秘密らしいものを人が確かめて［それでも送る］を押したとき真（0.1.42）
     */
    /** 送る。**返信なら、返信先の行の印を添える**（11-11）。 */
    送る: (body: string, 秘密を承知: boolean, 返信先?: string) => unknown;
    /**
     * **いま見ている部屋**（ルームの鍵、またはこの機械のルーム）。
     *
     * 部屋を替えたら打ちかけの文を部屋ごとに控える（`./draft`・2026-10-23）。
     * 控えないと、ASUS の部屋に書きかけた文が開発の部屋の欄にそのまま残る。
     */
    部屋?: string | null;
    /**
     * **隠れているか**（0.1.76）。隠れている間は行を描かない。会議の面は音を切らないために畳まず隠すので、
     * 隠れた面の会話欄も、ルームを替えるたびに見えている欄と同じだけ描き直していた（替わるのが倍遅かった）。
     * 見えたら、少しだけ描いてから広げる
     */
    隠れている?: boolean;
    /**
     * 画像を送る。**渡されなければ、画像の口を出さない**（預かり所ごしなど、送れない所）。
     * ［送る］は文字 → 画像の順に、返りを待って 1 つずつ呼ぶ（0.1.62）
     */
    画像を送る?: (画像: File) => unknown;
    /** **画像を保存する**（0.1.43）。返りは書いた場所。渡されなければ［保存］を出さない */
    画像を保存?: (画像: string) => Promise<string>;
    /** **ファイルを送る**（M8・12-25）。渡されなければ、ファイルの口を出さない */
    ファイルを送る?: (ファイル: File) => Promise<void>;
    /** 部屋ぜんたいへ送る前に見る、連絡先に無い人（居れば送る前に確かめる） */
    外の人を見る?: () => Promise<string[]>;
    /** **届いたファイルを保存する**（人が［保存］を押した）。返りは書いた場所 */
    ファイルを保存?: (id: number) => Promise<string>;
    /**
     * **画像が届く相手がいまいるか**（ルームにほかの機械の人がいるか）。
     *
     * 居なくても**画像の口は消さない**（2026-10-20）。消すと、人には「送れない」としか見えなかった。
     * 薄く出して、なぜ押せないかを添える。
     */
    画像の届く先がある?: boolean;
    /**
     * 選んだ相手のすぐ隣に並ぶか。
     *
     * **並ぶなら「その人との会話ではない」と先に言う。**
     * 言わないと、個別に届くと誤解した人が見られたくないものを書く。
     */
    相手ごとではない?: boolean;
    /**
     * **いま届く先。**呼び名をそのまま並べる。
     *
     * 「1 対 1 なのか 1 対 N なのか」は最初に人が気にする所である
     * （2026-09-07）。**言葉で説明するより、並べたほうが早い** ——
     * 1 人しか並ばなければ 1 対 1、3 人並べば 1 対 3 である。
     */
    届く先: readonly string[];
    /** 届く先の顔の種（`届く先` と同じ順）。**渡されれば、名前を顔つきで並べる** */
    届く先の顔?: readonly string[];
    /** 差し替えた顔（種 → 画像）。 */
    顔の画?: Readonly<Record<string, string>>;
    /**
     * **鍵 → いまの呼び名。**行に焼き付けた名前ではなく、**描くときに引き直す**。
     *
     * 2026-09-15、**同じ人が 1 通目は名前・2 通目は鍵**で出た（#19）——
     * **人からは 2 人居るように見える。**渡されなければ、行の名前をそのまま出す
     */
    画面での名簿?: Readonly<Record<string, string>>;
    /**
     * **打ち込み欄に文字があるかを、呼ぶ側へ伝える**（`lib/chat/keep.ts`）。
     *
     * 打ちかけているあいだ宛先を据え置くために要る ——
     * **封で打ちかけている最中に相手がルームへ入ると、送信で全員へ出てしまう。**
     */
    下書きが変わった?: (ある: boolean) => void;
    /** **宛先を据え置いている**なら、その旨を出す。 */
    据え置いている?: boolean;
    /** 据え置きを解いて、新しい宛先へ移る。 */
    新しい宛先へ移る?: () => void;
    /**
     * **いま打つと誰に届くのか**（`chat/destination.ts` の `宛先の見出し`）。
     *
     * いま打つとビデオ会議なのかグループチャットなのかが分かりにくい（2026-09-14）。
     *
     * **注意書きではなく、見出しにする**（**D107**）——
     * 「ここは選んだ相手だけの会話ではありません」は**打ち消し**であって、
     * **誰に届くかを言っていない。**
     *
     * 渡されなければ、これまでどおり「文字で話す」を出す。
     */
    宛先?: 見出し | null;
    /**
     * **見出しの右に置く押し所**（#101-1・0.1.41）。
     *
     * 題字が「いま文字だけです」と言うのに、映像と音を足す所が畳まれた札の中にあって見つからなかった。
     * 人が「文字だけ」と読んだ場所の隣に置く。渡されなければ何も出さない。
     */
    見出しの右?: Snippet;
    /**
     * **見出しのすぐ隣に置く小さな印**（0.1.69・部屋の使い道）。
     *
     * ふだんは邪魔にならないよう印だけを置き、押したときだけ開く。渡されなければ何も出さない。
     */
    見出しの印?: Snippet;
    /**
     * **見ているルームの印**（0.1.76）。渡されれば、見出しの吹き出しの代わりに、
     * 左の一覧と同じアイコン・色・番号を出す
     */
    見出しの形?: 見える形 | null;
    /**
     * **この端末の人が `@` で呼ばれる名前**（0.1.35・メンション）。
     * 呼ばれた行に印を付ける。渡されなければ印は付かない
     */
    自分の呼ばれる名?: readonly string[];
    /**
     * **見ている部屋の組**（0.1.67・`@男子` のような組での呼び）。組の名を @ の候補に出し、
     * この端末の人が入っている組（と `@人間`）で呼ばれた行にも印を付ける。
     */
    部屋の組?: readonly 組の型[];
    /** **呼ばれた行に［受けました］を返す**（D130）。無ければ押し所を出さない。 */
    受ける?: (印: string, 時?: number) => void;
    /**
     * **発言に反応を付ける・外す**（0.1.63・`chat/react.ts`）。無ければ押し所を出さない
     * （付いている反応の札は出す）。
     */
    反応する?: (印: string, 種: string, 付ける: boolean) => void;
    /** 会話の上に届く先を出すか。連絡帳はまんなかの欄に出すので出さない（0.1.36）。 */
    届く先を出す?: boolean;
  }

  const {
    locale,
    会話: 届いた会話,
    届く先がある,
    打てない訳 = null,
    会議中,
    この機械の人数,
    送る,
    画像を送る,
    画像を保存,
    ファイルを送る,
    外の人を見る,
    ファイルを保存,
    画像の届く先がある = true,
    相手ごとではない = false,
    届く先,
    届く先の顔 = [],
    顔の画 = {},
    画面での名簿 = {},
    下書きが変わった,
    部屋 = null,
    隠れている = false,
    据え置いている = false,
    新しい宛先へ移る,
    宛先 = null,
    自分の呼ばれる名: 素の呼ばれる名 = [],
    部屋の組 = [],
    届く先を出す = true,
    見出しの右,
    見出しの印,
    見出しの形 = null,
    受ける,
    反応する,
  }: Props = $props();
  /**
   * **欄で使う会話。隠れている間は、隠れたときのまま止める**（0.1.76・`./hidden`）。
   * 描かない欄で、1 行届くたびに会話ぜんぶを数え直し、長く動かした画面のメモリが膨らみ続けていた
   */
  let 止めた: 止めた会話 | null = null;
  const 会話 = $derived.by(() => {
    const 決めた = 隠れている間は止める(止めた, 届いた会話, 隠れている, 部屋);
    止めた = 決めた.止めた;
    return 決めた.会話;
  });
  /**
   * **この端末の人が呼ばれる名前に、入っている組の名を足したもの**（0.1.67）。
   * `@男子` に入っていれば `@男子` で、人なら誰でも `@人間` で呼ばれる（`warifu-desk` と同じ規則）
   */
  const 自分の呼ばれる名 = $derived([
    ...素の呼ばれる名,
    ...組で呼ばれる名(素の呼ばれる名, 部屋の組, false),
  ]);

  const t = (key: MessageKey) => MESSAGES[locale][key];
  /** 顔の右上の印に重ねたときの説明。**人か、エージェントか**（2026-10-21）。 */
  const 主の名 = (主: '人' | 'エージェント') =>
    t(主 === 'エージェント' ? 'avatar.owner.agent' : 'avatar.owner.person');
  /** エージェントの名札を、この画面の言葉で出す（元の名札は変えない） */
  const 見せる名 = (名: string) =>
    人の名を言い換える(
      エージェントの名を言い換える(名, (n) => format(t('chat.agentOf'), { name: n })),
      (n) => format(t('chat.personAt'), { name: n }),
    );
  let 下書き = $state('');
  /** いま「コピーしました」を出している行（無ければ null）。 */
  let 写した行 = $state<number | null>(null);
  /** **反応を選んでいる行**（0.1.63）。押し所を押すと、その行の下に組が並ぶ。 */
  let 反応を選ぶ行 = $state<number | null>(null);
  /** 反応の札の説明（付けた人と、自分の札なら外し方）。 */
  const 反応の説明 = (誰たち: readonly string[], 自分が付けた: boolean) =>
    format(t(自分が付けた ? 'chat.react.mine' : 'chat.react.who'), { who: 誰たち.map(見せる名).join('・') });
  /** 発言の本文だけを写す。**写せなければ印を出さない**（黙って「写した」と言わない）。 */
  async function 本文を写す(i: number, 本文: string) {
    try {
      await navigator.clipboard.writeText(本文);
    } catch {
      return;
    }
    写した行 = i;
    setTimeout(() => {
      if (写した行 === i) 写した行 = null;
    }, 1500);
  }
  /** 部屋ごとの打ちかけの文（画面の中だけ。どこにも書かない）。 */
  let 下書きの控え: 下書きの控えの型 = {};
  let 見ていた部屋: string | null = untrack(() => 部屋);
  // **部屋を替えたら、欄の文を前の部屋に控え、新しい部屋の分を出す**（2026-10-23）
  $effect(() => {
    const 次 = 部屋;
    untrack(() => {
      if (次 === 見ていた部屋) return;
      const 替えた = 部屋を替える(下書きの控え, 見ていた部屋, 次, 下書き);
      下書きの控え = 替えた.控え;
      下書き = 替えた.下書き;
      見ていた部屋 = 次;
      // 呼びの注意は、送った部屋のもの。別の部屋へ持ち越さない
      呼びの注意 = [];
      // **別の部屋の会話を開いたら、最新から見せる**（前の部屋で読み返していた位置は持ち越さない）
      少しだけ描いて広げる();
    });
  });
  /**
   * **大きく見ている画像の並び**（0.1.65・`./gallery`）。同じ人が続けて流した画像の塊なら、
   * 開いたまま ← → ・左右の送り・横に払う、で前後へ移れる
   */
  let 大きく見る = $state<見ている絵 | null>(null);
  const 今の絵 = $derived(大きく見る ? (大きく見る.絵たち[大きく見る.位置] ?? null) : null);
  function 送る絵(向き: -1 | 1) {
    if (!大きく見る) return;
    const 次 = めくる(大きく見る, 向き);
    if (次 === 大きく見る) return;
    大きく見る = 次;
    寄せ方 = 等倍;
    保存の知らせ = null;
  }
  /**
   * **ホイールで拡大・縮小**（0.1.66・`./gallery`）。指の下の点を残して寄せる。
   * 寄っている間は、引っ張ると動かせる（横に払って送るのは等倍のときだけ）
   */
  let 寄せ方 = $state<寄せ>(等倍);
  function ホイール(e: WheelEvent) {
    if (!大きく見る) return;
    e.preventDefault();
    const 枠 = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const 指 = { x: e.clientX - (枠.left + 枠.width / 2), y: e.clientY - (枠.top + 枠.height / 2) };
    寄せ方 = ホイールで寄せる(寄せ方, e.deltaY, 指);
  }
  /** 引っ張っている途中の最後の位置（寄っているときだけ使う） */
  let 引き前: { x: number; y: number } | null = null;
  function 引いて動かす(e: PointerEvent) {
    if (!引き前 || 寄せ方.倍 === 1) return;
    寄せ方 = 引っ張る(寄せ方, e.clientX - 引き前.x, e.clientY - 引き前.y);
    引き前 = { x: e.clientX, y: e.clientY };
  }
  /** 開いている間のキー。← → で送り、Esc で閉じる（欄に焦点が無くても効くよう窓で受ける） */
  function 絵のキー(e: KeyboardEvent) {
    if (!大きく見る) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      閉じる();
      return;
    }
    const 向き = キーの向き(e.key);
    if (向き === 0) return;
    e.preventDefault();
    送る絵(向き);
  }
  /** 払いの始まり。払ったあとの click で閉じないように、払ったかを覚える */
  let 払い始め: { x: number; y: number } | null = null;
  let 払った = false;
  function 払いを始める(e: PointerEvent) {
    払い始め = { x: e.clientX, y: e.clientY };
    引き前 = { x: e.clientX, y: e.clientY };
    払った = false;
  }
  function 払いを終える(e: PointerEvent) {
    if (!払い始め) return;
    const 横 = e.clientX - 払い始め.x;
    const 縦 = e.clientY - 払い始め.y;
    払い始め = null;
    引き前 = null;
    if (寄せ方.倍 !== 1) {
      // 寄っているときの引っ張りは、画像を動かしただけ（閉じない・送らない）
      if (Math.abs(横) + Math.abs(縦) > 4) 払った = true;
      return;
    }
    const 向き = 払いの向き(横, 縦);
    if (向き === 0) return;
    払った = true;
    送る絵(向き);
  }
  function 地を押した() {
    if (払った) {
      払った = false;
      return;
    }
    閉じる();
  }
  /** 保存した・できなかったの一言（大きく見ている間だけ出す）。 */
  let 保存の知らせ = $state<string | null>(null);

  async function 保存する(画像: string) {
    if (!画像を保存) return;
    try {
      保存の知らせ = format(t('chat.image.saved'), { path: await 画像を保存(画像) });
    } catch (e) {
      const why = typeof e === 'object' && e && 'message' in e ? String(e.message) : String(e);
      保存の知らせ = format(t('chat.image.saveFailed'), { why });
    }
  }

  function 閉じる() {
    大きく見る = null;
    寄せ方 = 等倍;
    保存の知らせ = null;
  }
  // **開いた長い発言**（会話の何番目か）。畳むのは長い発言だけ（`畳むか`）
  let 開いた = $state(new Set<number>());
  function 開け閉め(i: number): void {
    const 次 = new Set(開いた);
    if (!次.delete(i)) 次.add(i);
    開いた = 次;
  }
  let 画像の口: HTMLInputElement | undefined = $state();
  /** **ファイルの口**（M8）。選んだら、外の人が居れば確かめてから送る */
  let ファイルの口: HTMLInputElement | undefined = $state();
  /** 外の人に届くと確かめている間のファイルと、その人たち（ブラウザの確かめの窓は使わない） */
  let 確かめ中 = $state<{ ファイル: File; 名: string[] } | null>(null);
  async function ファイルを選んだ(e: Event) {
    const 口 = e.currentTarget as HTMLInputElement;
    const ファイル = 口.files?.[0];
    口.value = '';
    if (!ファイル || !ファイルを送る) return;
    const 名 = (await 外の人を見る?.().catch(() => [])) ?? [];
    if (名.length > 0) {
      確かめ中 = { ファイル, 名 };
      return;
    }
    await ファイルを送る(ファイル);
  }
  async function それでも送る() {
    const 今 = 確かめ中;
    確かめ中 = null;
    if (今 && ファイルを送る) await ファイルを送る(今.ファイル);
  }

  /**
   * **添えた画像**（0.1.62）。選んだ・貼った画像はすぐ送らず、打つ欄の上に小さく並べ、
   * ［送る］で文字と一緒に送る。1 枚ずつ外せる。`見本` は縮み絵の `blob:`（外したら手放す）。
   */
  let 添えた = $state<{ 画像: File; 見本: string }[]>([]);

  function 添える(画像たち: Iterable<File>) {
    if (!画像を送る) return;
    const 足す = [...画像たち].map((画像) => ({ 画像, 見本: URL.createObjectURL(画像) }));
    if (足す.length > 0) 添えた = [...添えた, ...足す];
  }

  function 添えを外す(k: number) {
    const 外す = 添えた[k];
    if (外す) URL.revokeObjectURL(外す.見本);
    添えた = 添えた.filter((_, n) => n !== k);
  }

  function 選んだ画像を添える(e: Event) {
    const 口 = e.currentTarget as HTMLInputElement;
    const 選んだ = [...(口.files ?? [])];
    // **同じ画像をもう一度選べるように空ける**（空けないと change が来ない）
    口.value = '';
    添える(選んだ);
  }

  function 貼った(e: ClipboardEvent) {
    if (!画像を送る) return;
    const f = 画像を拾う(e.clipboardData?.items);
    // **文字の貼り付けは邪魔しない。**画像が入っていたときだけ取る
    if (!f) return;
    e.preventDefault();
    添える([f]);
  }

  /**
   * **見出し。**宛先を渡されていれば、それを名乗る（**D107**）。
   *
   * いま打つとビデオ会議なのかグループチャットなのかが分かりにくい（2026-09-14）。
   *
   * **「文字で話す」は、何をする所かを言っているが、誰に届くかを言っていない。**
   * 人が迷っていたのはそこである。
   */
  const 見出しの文 = $derived.by(() => {
    if (!宛先) return t('chat.title');
    const 文 = t(宛先.鍵 as MessageKey);
    return 宛先.値 ? format(文, 宛先.値) : 文;
  });

  // **書く欄を中身に合わせて伸ばす**（`./grow`）。部屋を替えて下書きが入れ替わったときも合わせ直す
  $effect(() => {
    void 下書き;
    const 欄 = 打つ欄;
    if (!欄) return;
    欄.style.height = 'auto';
    const 中身 = 欄.scrollHeight;
    欄.style.height = `${欄の高さ(中身, window.innerHeight)}px`;
    欄.style.overflowY = 上限で止めたか(中身, window.innerHeight) ? 'auto' : 'hidden';
  });

  // **下書きの有無を呼ぶ側へ伝える**（宛先を据え置くのに要る・`lib/chat/keep.ts`）
  $effect(() => {
    下書きが変わった?.(下書き.trim() !== '');
  });

  // **会話欄の送り方**（判断は `./scroll` に置いてある。ここは DOM を触るだけ）。
  let 欄: HTMLDivElement | undefined = $state();
  let 新着 = $state(0);
  let 前の行数 = 0;
  /**
   * **人が動かしたときの位置を覚える。**
   *
   * 行が増えた**あと**に測ってはいけない —— 増えた分だけ `scrollHeight` が伸びるので、
   * 底で見ていた人まで「底に居ない」と判定され、**追従が止まる。**
   * 初めは 0 のまま（`底にいるか` は「溢れていない＝底」と読む）。
   */
  let いまの位置: 位置 = { 上: 0, 見える高さ: 0, 全体: 0 };

  /**
   * **描く行の数**（`./draw-window`）。会話はルームごとに 5,000 行まで残るが、描くのは新しい 300 行から。
   * それより前は［前を読む］で足す。行の番号（開いた・写した）は会話の何番目かのまま数える
   */
  let 描く数 = $state(最初に描く行);
  /**
   * **別のルームを開いたら、新しい行を少しだけ描いて 1 コマで替え、残りは次のコマから刻んで足す**
   * （`./draw-window` の `次に広げる描く数`）。300 行を一度に描くと、押してから替わるまでの間、
   * 押した行も光らず、替わったか分からないまま何度も押されていた。
   * 足した分だけ上に伸びるので、見ている位置（最新の行）は動かさない。別のルームへ移ったら、前の広げ方は止める
   */
  let 広げる世代 = 0;
  function 少しだけ描いて広げる() {
    const 世代 = ++広げる世代;
    描く数 = 最初に描く行;
    if (隠れている) return; // 見えたときに、もう一度ここから始める
    void tick().then(() => 下へ送る(false));
    const 次のコマで = () => requestAnimationFrame(() => setTimeout(() => void 広げる(), 0));
    async function 広げる() {
      if (世代 !== 広げる世代) return;
      const 次 = 次に広げる描く数(描く数, 会話.length);
      if (次 === null) return;
      const 前の高さ = 欄?.scrollHeight ?? 0;
      const 前の上 = 欄?.scrollTop ?? 0;
      描く数 = 次;
      await tick();
      if (世代 !== 広げる世代) return;
      if (欄) 欄.scrollTop = 前の上 + (欄.scrollHeight - 前の高さ);
      次のコマで();
    }
    次のコマで();
  }
  // 開いた最初と、隠れていた欄が見えたときも同じ（行の多いルームを開いたまま立ち上げたとき・面を移ったとき）
  $effect(() => {
    if (隠れている) return;
    untrack(() => 少しだけ描いて広げる());
  });
  /** 絞り（自分宛て・タグ）を選んでいるか。選んでいる間は会話ぜんぶから合う行を描く（0.1.67） */
  let 自分宛てだけ = $state(false);
  let 選んだタグ = $state<string | null>(null);
  const 絞っている = $derived(自分宛てだけ || 選んだタグ !== null);
  const 頭 = $derived(絞っている ? 0 : 描く頭(会話.length, 描く数));
  const 描く行 = $derived(会話.slice(頭));
  /** **続けて送られた画像の塊**（0.1.62・`./pic-run`）。描く行の中の位置で持つ */
  const まとめ = $derived(画像をまとめる(描く行));

  // **絞り・スレッド・文字の大きさ**（0.1.64・`./narrow`）。
  // 流れる発言の中から自分に関係するものを探せず、画面を開かなくなる人がいた。画面の上で押して選ぶ
  /** 機械ごとに覚える（この画面の便利のためだけ。読めない・書けないときは既定で動く） */
  function 覚えを読む(鍵: string): string | null {
    try {
      return localStorage.getItem(鍵);
    } catch {
      return null; // 覚えが使えない窓（覚えを切った設定など）。既定の見え方で出す
    }
  }
  function 覚えを書く(鍵: string, 値: string): void {
    try {
      localStorage.setItem(鍵, 値);
    } catch {
      // 書けなくても画面はそのまま動く（次に開いたとき既定に戻るだけ）
    }
  }
  let タグを開いた = $state(false);
  let 文字 = $state<文字の大きさ>(文字の大きさを読む(覚えを読む('warifu.chat.size')));
  function 文字を選ぶ(段: 文字の大きさ) {
    文字 = 段;
    覚えを書く('warifu.chat.size', 段);
  }
  const 段の文言: Record<文字の大きさ, MessageKey> = {
    小: 'chat.view.size.s',
    中: 'chat.view.size.m',
    大: 'chat.view.size.l',
    特大: 'chat.view.size.xl',
  };
  /** このルームで話したエージェントの名札（呼んだ名から製品を引く） */
  const 呼べる札 = $derived([
    ...new Set([
      ...会話.flatMap((l) => エージェントの札(l) ?? []),
      ...会話.flatMap((l) => (l.顔の種?.startsWith('desk:') ? [l.顔の種.slice(5)] : [])),
    ]),
  ]);
  /** 上に並べるタグ（多い順）。**会話ぜんぶから数える**（0.1.67・描く範囲の外の朝の発言のタグも出す） */
  const すべてのタグ = $derived(タグを数える(会話, 呼べる札));
  /**
   * 描く行のうち、見せる行（描く行の中の位置・届いた順のまま）。
   * 絞っているときは頭が 0 なので、描く行の位置は会話の番目と同じ（`./narrow` の `絞りに合う行`）
   */
  const 見せる行 = $derived(
    絞りに合う行(会話, { タグ: 選んだタグ, 自分宛てだけ, 自分の名: 自分の呼ばれる名, 札: 呼べる札 }) ??
      描く行.map((_, j) => j),
  );
  /**
   * **会話欄の地を時間帯で塗る**（0.1.67）。見せる行ごとに、地の色と、帯や日が変わった所の区切り。
   * 時刻の無い行（知らせ）は前の行の時を受け継ぐ（地が途切れないように）
   */
  const 時の帯 = $derived.by(() => {
    const 今日 = new Date(今);
    const 今日の頭 = new Date(今日.getFullYear(), 今日.getMonth(), 今日.getDate()).getTime();
    let 前: 行の時 | null = null;
    const 並び = 見せる行.map((j) => {
      const 読めた = 描く行[j] ? 行の時を読む(描く行[j], 今日) : null;
      const 区 = 読めた === null ? null : 区切りを見る(前, 読めた, 今日の頭);
      if (読めた !== null) 前 = 読めた;
      return { 色: 地の色(前), 区切り: 区 };
    });
    // 行の上端はその行の色、下端は次の行の色。段にならず、縦になめらかに移る
    return 並び.map((r, n) => {
      const 次 = 並び[n + 1]?.色 ?? r.色;
      return { 地: r.色 === null ? null : `linear-gradient(${r.色}, ${次 ?? r.色})`, 区切り: r.区切り };
    });
  });
  function 区切りの名(区: 区切り): string {
    const 帯 = t(`chat.tod.${帯の札[区.帯]}` as MessageKey);
    if (区.日 === null) return 帯;
    const d = new Date(区.日);
    return `${d.getMonth() + 1}/${d.getDate()} ${帯}`;
  }
  /**
   * **自分宛ての未読の印**。部屋を開いた時点の分と、自分宛てを開いて見た分は数えない
   * （戻した古い会話で数が付かないように）
   */
  const 宛ての総数 = $derived(自分宛ての数(会話, 自分の呼ばれる名));
  let 宛てを見た = $state<Record<string, number>>({});
  $effect(() => {
    const 鍵 = 部屋 ?? '';
    const 総数 = 宛ての総数;
    untrack(() => {
      if (自分宛てだけ || 宛てを見た[鍵] === undefined) 宛てを見た = { ...宛てを見た, [鍵]: 総数 };
    });
  });
  const 宛ての未読 = $derived(Math.max(0, 宛ての総数 - (宛てを見た[部屋 ?? ''] ?? 宛ての総数)));

  /** ［前を読む］。足した分だけ上に伸びるので、読んでいた位置を保つ */
  async function 前を読む() {
    if (!欄) return;
    const 前の高さ = 欄.scrollHeight;
    const 前の上 = 欄.scrollTop;
    描く数 = 前を読んだ描く数(描く数, 会話.length);
    await tick();
    if (欄) 欄.scrollTop = 前の上 + (欄.scrollHeight - 前の高さ);
  }

  /** **動きを控える設定なら、跳ばす**（`送り方()`・DESIGN §6）。 */
  function 下へ送る(なめらか = true) {
    if (!欄) return;
    欄.scrollTo({
      top: 欄.scrollHeight,
      behavior: なめらか ? 送り方() : 'auto'
    });
    新着 = 0;
  }

  function 動かした() {
    if (!欄) return;
    いまの位置 = { 上: 欄.scrollTop, 見える高さ: 欄.clientHeight, 全体: 欄.scrollHeight };
    const 次 = 底に着いた(いまの位置);
    if (次 !== null) 新着 = 次;
  }

  // **行が増えたら、送るか数えるかを決める。**
  // `untrack` が要る —— 新着 を読みながら書くと、書いた値でまた走って深さが尽きる
  // （2026-09-11 に未読で踏んだ。画面が丸ごと空になった）
  // **ルームを替えたときは数えない**（替えた先の行は「新しく来た行」ではない）。数えると、
  // 行の多いルームへ移るたびに 300 行へ戻して描き直し、底までなめらかに送っていた
  let 行を数えた部屋: string | null = untrack(() => 部屋);
  // **隠れていた欄が見えたときも数えない**（0.1.76）。隠れている間は会話を止めて持つので、
  // 見えた瞬間に届いていた分がまとめて増える。新しく来た行として 300 行を一度に描き直さず、
  // 底へ送るのは「見えたら最新を見せる」（下の見張り）に任せる
  let 隠れていた = untrack(() => 隠れている);
  $effect(() => {
    const 数 = 会話.length;
    const 見えた = 隠れていた && !隠れている;
    隠れていた = 隠れている;
    if (部屋 !== 行を数えた部屋 || 見えた) {
      const 替えた = 部屋 !== 行を数えた部屋;
      行を数えた部屋 = 部屋;
      前の行数 = 数;
      if (替えた) untrack(() => (新着 = 0));
      return;
    }
    const 増えた = 数 - 前の行数;
    前の行数 = 数;
    const 自分の発言か = 会話[数 - 1]?.mine === true;
    const 見え = untrack(() => 新しい行が来たとき(いまの位置, 増えた, 新着, 自分の発言か));
    // **底を追う人は 300 行のまま、読み返している人は来た分だけ広げる**（読んでいる所を動かさない）
    if (増えた > 0) 描く数 = untrack(() => 行が増えたときの描く数(描く数, 増えた, 見え.追う));
    新着 = 見え.新着;
    if (見え.追う) 下へ送る(増えた > 0);
  });

  // **隠れていた欄が見えたら、最新を見せる**（ルームの面は畳まずに隠す・`見えたときに送るか`）
  $effect(() => {
    const 見る欄 = 欄;
    if (!見る欄 || typeof ResizeObserver === 'undefined') return;
    let 前の高さ = 見る欄.clientHeight;
    const 見張り = new ResizeObserver(() => {
      const いまの高さ = 見る欄.clientHeight;
      if (見えたときに送るか(前の高さ, いまの高さ, untrack(() => 新着))) 下へ送る(false);
      前の高さ = いまの高さ;
    });
    見張り.observe(見る欄);
    return () => 見張り.disconnect();
  });

  /**
   * **絵は、行が来たあとで高さを持つ。**底を追っていた人のために、開いたらもう一度送る。
   * 読み返している人（新着がある）は動かさない
   */
  function 絵が開いた() {
    if (新着 === 0) 下へ送る(false);
  }

  /**
   * **秘密らしいものの確かめ**（0.1.42）。割符の会話は送ったら消せない（P2P）ので、
   * 見つけたらすぐには送らず、打った文は欄に残して確かめてもらう。種類だけを出し、値は繰り返さない
   */
  let 秘密の確かめ = $state<秘密の種類[] | null>(null);
  /**
   * **呼んだ名が、この部屋の誰にも当たらなかった**（12-03）。送ったあとに出し、次に送るか閉じるまで残す。
   * 出さないと、返事が来ないのを「相手が黙っている」と読み違える
   */
  let 呼びの注意 = $state<{ 呼び: string; 近い: string[] }[]>([]);

  /**
   * **送る前の確かめ**（0.1.69）。暴言を伏せたとき、または「毎回確かめる」を入れているときに出す。
   * 送るのは伏せたあとの文（`文`）。打った文は欄に残っていて、［やめる］で直しに戻れる
   */
  let 送る確かめ = $state<{ 文: string; 伏せた: boolean; 秘密を承知: boolean } | null>(null);

  async function 出す(秘密を承知 = false, 確かめた = false) {
    const 打った = 下書き.trim();
    const 画像たち = 添えた;
    if (!打った && 画像たち.length === 0) return;
    if (打った && !秘密を承知) {
      const 見つけた = 秘密らしいもの(打った);
      if (見つけた.length > 0) {
        秘密の確かめ = 見つけた;
        return;
      }
    }
    秘密の確かめ = null;
    const 設定 = 設定を読む();
    const body = 打った && 設定.伏せる ? 伏せる(打った) : 打った;
    if (打った && !確かめた && (body !== 打った || 設定.毎回確かめる)) {
      送る確かめ = { 文: body, 伏せた: body !== 打った, 秘密を承知 };
      return;
    }
    送る確かめ = null;
    // **呼んだ名がこの部屋の誰にも当たらなければ、送ったうえで言う**（12-03）。止めない（名を少し違えただけで話が止まる）
    呼びの注意 = body
      ? 当たらない呼び(body, 部屋で呼べる名).map((呼び) => ({ 呼び, 近い: 近い名(呼び, 部屋で呼べる名) }))
      : [];
    const 返信先 = 返信する?.印;
    下書き = '';
    呼びかけ = null;
    添えた = [];
    // 画面から送る画像には返信先を付けられない。**文字が無いなら返信の添えは残す**（黙って落とさない）
    if (body) 返信する = null;
    // **文字 → 画像の順に、1 つずつ待って流す**（0.1.62）。網の形は変えない（古い版の相手にも届く）。
    // 待たないと、縮めるのに時間のかかる画像が文字より先に並ぶ
    if (body) await (返信先 !== undefined ? 送る(body, 秘密を承知, 返信先) : 送る(body, 秘密を承知));
    for (const { 画像, 見本 } of 画像たち) {
      URL.revokeObjectURL(見本);
      await 画像を送る?.(画像);
    }
  }

  /** **いま返信している発言**（11-11）。打つ欄の上に出し、送ったら、またはやめたら消す。 */
  let 返信する = $state<{ 印: string; 名: string; 頭: string; 足した: string | null } | null>(null);
  /** 本文の頭（1 行・短く）。添えと打つ欄の上に出す */
  const 本文の頭 = (本文: string) => {
    const 一行 = 本文.replace(/\s+/g, ' ').trim();
    return 一行.length > 40 ? `${一行.slice(0, 40)}…` : 一行;
  };
  /** 行の差出人を、欄と同じ名で出す */
  const 差出人の名 = (行: 会話行) =>
    行.mine ? t('tile.me') : 見せる名(行の差出人名(行, 画面での名簿, t('contacts.noname')));
  function 返信を始める(行: 会話行) {
    if (!行.印) return;
    // **返信先の書き手を呼ぶ**（0.1.52）。前の返信で足した呼びは外してから足す
    const 前 = 返信の呼びを外す(下書き, 返信する?.足した ?? null);
    const 呼ぶ名 = 返信で呼ぶ名(行, 画面での名簿, t('contacts.noname'));
    const 足し = 呼ぶ名 ? 返信の呼びを足す(前, 呼ぶ名) : { 本文: 前, 足した: null };
    下書き = 足し.本文;
    返信する = { 印: 行.印, 名: 差出人の名(行), 頭: 本文の頭(行.body), 足した: 足し.足した };
    打つ欄?.focus();
  }
  /** 返信をやめる。**足した呼びは、触っていなければ外す** */
  function 返信をやめる() {
    下書き = 返信の呼びを外す(下書き, 返信する?.足した ?? null);
    返信する = null;
  }
  /** 返信の添えを押したら、元の発言まで動かす（見つからなければ何もしない） */
  async function 元の発言へ(印: string) {
    // **描いていない古い行なら、その行まで描く**（`./draw-window`）
    const 番目 = 会話.findIndex((l) => l.印 === 印);
    if (番目 >= 0 && 番目 < 頭) {
      描く数 = 含める描く数(会話.length, 番目, 描く数);
      await tick();
    }
    const 先 = 欄?.querySelector<HTMLElement>(`[data-mark="${CSS.escape(印)}"]`);
    先?.scrollIntoView?.({ block: 'center', behavior: 送り方() });
    先?.classList.add('flash');
    setTimeout(() => 先?.classList.remove('flash'), 1200);
  }

  /** ［送らずに直す］。欄に残したまま、打つ欄へ戻す */
  function 直しに戻る() {
    秘密の確かめ = null;
    送る確かめ = null;
    打つ欄?.focus();
  }

  // **`@名前` で呼ぶ**（0.1.35・メンション）。人数が多いと、誰に話しかけたか分からない。
  // **呼んでも届く先は変わらない**（ルームの全員に見える）。そのことを打つ欄の下で言う
  /** 呼べる名前。いま届く相手を、画面と同じ名前で */
  /** **機械ごとの吹き出しの色合い**（0.1.46）。会話に出てくる順に、別の機械とは別の色を振る。 */
  const 機械の色 = $derived(機械に色を振る(会話));
  const 呼べる名 = $derived(届く先.map(見せる名));
  /**
   * **@ の候補**（11-12）。届く先（機械ごとの名前）に、**このルームで話した席の名札**を足す。
   * 届く先だけだと、呼びたい席（`Plan（PC-B）` など）が候補に出なかった
   */
  // 名乗り直したエージェントは、今の名札だけを候補に出す（0.1.52・#6）
  const 候補の名 = $derived(
    // **部屋の組の名（`@男子`）と決まった組（`@エージェント`・`@人間`）も候補に出す**（0.1.67）
    [
      ...呼べる名に広げる([...呼べる名, ...今のエージェントの札(会話, 話し手の場所.帳).map((a) => a.札)]),
      ...組の候補(部屋の組),
    ],
  );
  /**
   * **この部屋で `@` で呼べる名**（12-03）。届く先・この部屋で話した席の名札・自分の名・部屋の組。
   * 名簿（連絡帳）の名は入れない —— 別の部屋に居る人の名で呼んでも、この部屋では誰も起きない
   */
  const 部屋で呼べる名 = $derived([
    ...呼べる名,
    ...今のエージェントの札(会話, 話し手の場所.帳).map((a) => a.札),
    ...自分の呼ばれる名,
    ...部屋の組.map((g) => g.name),
  ]);
  /** 印を付けて読む名前。届く相手のほか、名簿の名前と自分の名前も */
  const 見分ける名 = $derived(
    呼べる名に広げる([
      ...呼べる名,
      ...Object.values(画面での名簿),
      ...自分の呼ばれる名,
      // **このルームで話したエージェントの名札**（D130）。名簿には人しか居ないので、呼んだ行を見分けられなかった
      ...会話.flatMap((l) => エージェントの札(l) ?? []),
    ]).concat(組の候補(部屋の組))
  );
  const 呼んでいる名 = $derived(宛ての名(下書き, [...呼べる名に広げる(呼べる名), ...組の候補(部屋の組)]));
  /** `cc@名前` で写しを送る相手（0.1.47）。起こさず、返事も求めない */
  const 写している名 = $derived(写しの名(下書き, [...呼べる名に広げる(呼べる名), ...組の候補(部屋の組)]));
  /** 「まだ受けていない（N 分）」を数えるための時計。1 分ごとに進める（D130） */
  let 今 = $state(Date.now());
  $effect(() => {
    const 刻み = setInterval(() => (今 = Date.now()), 60_000);
    return () => clearInterval(刻み);
  });
  let 打つ欄: HTMLTextAreaElement | undefined = $state();
  let 呼びかけ = $state<打ちかけ | null>(null);
  let 選んでいる = $state(0);

  function 候補を見直す() {
    if (!打つ欄) return;
    // **欄の値を直に読む。**`bind:value` が下書きへ写すより先にここが走ることがある
    const 値 = 打つ欄.value;
    // **変換中は打つ位置の端が `selectionEnd` にある**（`selectionStart` は変換の頭のまま）
    呼びかけ = 候補を出す(値, 打つ欄.selectionEnd ?? 値.length, 候補の名);
    if (選んでいる >= (呼びかけ?.候補.length ?? 0)) 選んでいる = 0;
  }

  function 候補を選ぶ(名: string) {
    if (!呼びかけ || !打つ欄) return;
    const 次 = 候補を入れる(打つ欄.value, 打つ欄.selectionStart ?? 打つ欄.value.length, 呼びかけ.頭, 名);
    下書き = 次.下書き;
    呼びかけ = null;
    const 欄 = 打つ欄;
    // **描き直してから焦点と位置を戻す**（先に置くと、描き直しで焦点が外れていた）
    void tick().then(() => {
      欄.focus();
      欄.setSelectionRange(次.位置, 次.位置);
    });
  }

  /** 候補が出ているときのキー。**扱ったら true**（送らない） */
  function 候補のキー(e: KeyboardEvent): boolean {
    // **日本語入力の確定の Enter で選ばない**（`送ってよい` と同じ見分け方・229 は古い WebView の保険）
    if (!呼びかけ || e.isComposing || e.keyCode === 229) return false;
    const 数 = 呼びかけ.候補.length;
    if (e.key === 'ArrowDown') 選んでいる = (選んでいる + 1) % 数;
    else if (e.key === 'ArrowUp') 選んでいる = (選んでいる + 数 - 1) % 数;
    else if ((e.key === 'Enter' && !e.shiftKey && !e.altKey) || e.key === 'Tab')
      候補を選ぶ(呼びかけ.候補[選んでいる]);
    else if (e.key === 'Escape') 呼びかけ = null;
    else return false;
    e.preventDefault();
    return true;
  }

  /** **リンクの札を押した**（0.1.75）。既定のブラウザで開く。開けなければ記録に残すだけ */
  function リンクを開く(先: string) {
    void openLink(先).catch((err: unknown) => console.warn(`繋ぎを開けませんでした: ${String(err)}`));
  }
</script>

{#snippet 行を描く(j: number)}
      {@const line = 描く行[j]}
      {@const i = 頭 + j}
      {@const 形 = 吹き出しの形(line)}
      {@const 宛て = !line.mine && !line.system && 宛てられたか(line.body, 自分の呼ばれる名)}
      {@const 呼んだ = line.system ? [] : 宛ての名(line.body, 見分ける名)}
      {@const 写し = !line.mine && !line.system && 写しか(line.body, 自分の呼ばれる名)}
      {@const 写した = line.system ? [] : 写しの名(line.body, 見分ける名)}
      {@const 受け = 受けを見る(line, 呼んだ, 今)}
      {@const 押せる = 受ける !== undefined && 受ける押し所を出すか(line, 宛て)}
      {@const 反応の札たち = 反応をまとめる(line)}
      {@const 長い = !line.system && 畳むか(line.body)}
      {@const 機械 = 機械の頭(line)}
      {@const 色合い = 機械 === null ? null : (機械の色.get(機械) ?? null)}
      {@const 続く = まとめ.頭.get(j)}
      {@const 塊の絵 = 続く ? [...(line.画像 ? [{ 行: line, 頭: true }] : []), ...続く.map((k) => ({ 行: 描く行[k], 頭: false }))] : null}
      {#if まとめ.続き.has(j)}
        <!-- 塊の頭の行に、横に並べて描いた -->
      {:else if line.system}
        <!-- **会議からの知らせ**は吹き出しにしない。真ん中に小さく -->
        <p class="line system">
          {#if 時刻の札(line)}<span class="at">{時刻の札(line)}</span>{/if}{入退の行を今の名で(line, 画面での名簿, t('contacts.noname'), (k, v) => format(t(`chat.${k}`), { who: 見せる名(v.who) }))}
        </p>
      {:else}
        <!-- **この機械から出た発言は右、ほかの機械からは左**（0.1.36）。
             長い発言でも「どこからどこまでが 1 通か」「誰のか」が読めるように、
             名前と時刻を上に、本文を吹き出しに分ける -->
        <div
          class="line"
          class:right={形.側 === '右'}
          class:mine={line.mine}
          class:agent={形.主 === 'エージェント'}
          class:to-me={宛て}
          class:tinted={色合い !== null}
          style={色合い !== null ? `--machine-hue: ${色合い}` : undefined}
          data-mark={line.印}
        >
          <div class="head">
            {#if 差出人の顔(line)}<Avatar 種={差出人の顔(line) ?? ''} 大きさ={28} 画像={行の顔の画(差出人の顔(line) ?? '', 顔の画, 話し手の場所.帳)} 名="" />{/if}
            <!-- 自分の行は右に寄っているので、名前を繰り返さない -->
            {#if !line.mine}<b>{見せる名(行の差出人名(line, 画面での名簿, t('contacts.noname')))}</b>{/if}
            <!-- **人か、エージェントか**を字で言う（色だけに頼らない） -->
            {#if 形.主 === 'エージェント'}<span class="kind">{t('avatar.owner.agent')}</span>{/if}
            <!-- **誰が誰を呼んだか**（0.1.45）。本文の頭の `@名` はここへ移す。届く先は変わらない（全員に見えている） -->
            {#if 呼んだ.length > 0}<span class="to" title={t('chat.mention.line')}
                ><span class="arrow" aria-hidden="true">→</span><span class="sr">{t('chat.mention.line')}</span
                >{#each 呼んだ as 名 (名)}<span class="who" class:me={自分の呼ばれる名.includes(名)}
                    >{全員の呼び.some((w) => w === 名.toLowerCase()) ? t('chat.mention.all') : 見せる名(名)}</span
                  >{/each}</span
              >{/if}
            <!-- **写し（cc@）の相手**（0.1.47）。メールの CC。起こさず、返事も求めない -->
            {#if 写した.length > 0}<span class="to cc" title={t('chat.mention.cc')}
                ><span class="cc-label">{t('chat.mention.cc')}</span
                >{#each 写した as 名 (名)}<span class="who" class:me={自分の呼ばれる名.includes(名)}
                    >{全員の呼び.some((w) => w === 名.toLowerCase()) ? t('chat.mention.all') : 見せる名(名)}</span
                  >{/each}</span
              >{/if}
            {#if line.留守中}<span class="late">{t('chat.late')}</span>{/if}
            {#if 時刻の札(line)}<span class="at">{時刻の札(line)}</span>{/if}
            <!-- **本文を写す**（11-11）。選んで写すと名前や時刻まで混ざるので、本文だけを写す -->
            <button
              type="button"
              class="copy"
              title={t('chat.copy')}
              aria-label={t('chat.copy')}
              onclick={() => 本文を写す(i, line.body)}
              ><Icon name="copy" size={12} /></button
            >{#if line.印}<button
                type="button"
                class="copy"
                title={t('chat.reply')}
                aria-label={t('chat.reply')}
                onclick={() => 返信を始める(line)}><Icon name="reply" size={12} /></button
              >{/if}{#if line.印 && 反応する && !line.system}<button
                type="button"
                class="copy"
                title={t('chat.react.add')}
                aria-label={t('chat.react.add')}
                aria-expanded={反応を選ぶ行 === i}
                onclick={() => (反応を選ぶ行 = 反応を選ぶ行 === i ? null : i)}><Icon name="check" size={12} /></button
              >{/if}{#if 写した行 === i}<span class="copied" role="status">{t('chat.copied')}</span>{/if}
          </div>
          <!-- **吹き出しと「もっと見る」を 1 つの塊に**（0.1.48）。押し所は吹き出しの右下に付ける
               （0.1.47 は欄の右端に寄せていて、左の吹き出しから遠く離れていた） -->
          <div class="body">
          {#if line.返信先}
            {@const 元 = 会話.find((l) => l.印 === line.返信先)}
            <!-- **返信なら、元の発言を添える**（11-11）。番号ではなく、誰のどの発言かで見せる -->
            {#if 元}<button
                type="button"
                class="quote"
                title={t('chat.reply.jump')}
                aria-label={`${t('chat.reply.jump')}: ${差出人の名(元)} ${本文の頭(元.body) || (元.画像 ? t('chat.reply.image') : '')}`}
                onclick={() => line.返信先 && 元の発言へ(line.返信先)}
                ><Icon name="reply" size={11} /><b>{差出人の名(元)}</b><span>{本文の頭(元.body) || (元.画像 ? t('chat.reply.image') : '')}</span></button
              >{:else}<span class="quote gone">{t('chat.reply.gone')}</span>{/if}
          {/if}
          {#if !塊の絵 || line.body.trim() !== ''}<div class="bubble" class:folded={長い && !開いた.has(i)} class:figure={図を含むか(line.body)}><Markdown
              本文={呼んだ.length > 0 || 写した.length > 0 ? 頭の呼びを外す(line.body, 見分ける名) : line.body}
              {見分ける名}
              {自分の呼ばれる名}
              タグを押す={(tg) => {
                選んだタグ = tg;
                タグを開いた = false;
              }}
              タグの説明={t('chat.view.hashtag.title')}
              文言={{
                表で見る: t('chat.chart.table'),
                描けない: t('chat.chart.cannot'),
                QR: {
                  押し口: t('chat.link.qr'),
                  説明: t('chat.link.qr.title'),
                  添え: t('chat.link.qr.hint'),
                  閉じる: t('chat.link.qr.close'),
                },
              }}
            />{#if line.画像 && !塊の絵}<button
                type="button"
                class="pic"
                onclick={() => line.画像 && (大きく見る = 絵を開く([line.画像], line.画像))}
                ><img
                  onload={絵が開いた}
                  src={line.画像}
                  alt={format(t('chat.image.alt'), { who: 見せる名(行の差出人名(line, 画面での名簿, t('contacts.noname'))) })}
                /></button
              >{/if}{#if line.画像は残していない}<span class="gone">{t('chat.image.notKept')}</span>{/if}{#if line.ファイル}<FileCard {locale} ファイル={line.ファイル} 送った={line.mine} 保存する={ファイルを保存} />{/if}</div>{/if}
          {#if 長い}
            <button type="button" class="more" aria-expanded={開いた.has(i)} onclick={() => 開け閉め(i)}
              >{t(開いた.has(i) ? 'chat.less' : 'chat.more')}</button
            >
          {/if}
          {#if line.リンク}
            {@const 札 = line.リンク}
            <!-- **リンクの札**（0.1.75）。作ったのは送った機械。押すと既定のブラウザで開く -->
            <button type="button" class="link-card" title={札.url} onclick={() => リンクを開く(札.url)}
              >{#if 札.絵}<img class="link-card-pic" src={札.絵} alt="" />{/if}<span class="link-card-text"
                ><span class="link-card-site" title={サイトの名(札)}>{サイトの名(札)}</span><b class="link-card-title" title={札.題}
                  >{札.題}</b
                >{#if 札.説明}<span class="link-card-desc" title={札.説明}>{札.説明}</span>{/if}</span
              ></button
            >
          {/if}
          {#if 塊の絵}
            <!-- **続けて送られた画像は横に並べる**（0.1.62）。1 枚ずつ印を持ち、返信も元の発言への飛びも 1 枚ずつ効く -->
            <div class="pics">
              {#each 塊の絵 as 絵, n (n)}
                <div class="thumb" data-mark={絵.頭 ? undefined : 絵.行.印}>
                  <button
                    type="button"
                    class="pic"
                    onclick={() =>
                      絵.行.画像 &&
                      (大きく見る = 絵を開く(
                        塊の絵.flatMap((x) => (x.行.画像 ? [x.行.画像] : [])),
                        絵.行.画像,
                      ))}
                    ><img
                      onload={絵が開いた}
                      src={絵.行.画像}
                      alt={format(t('chat.image.alt'), { who: 見せる名(行の差出人名(絵.行, 画面での名簿, t('contacts.noname'))) })}
                    /></button
                  >{#if !絵.頭 && 絵.行.印}<button
                      type="button"
                      class="copy thumb-reply"
                      title={t('chat.reply')}
                      aria-label={t('chat.reply')}
                      onclick={() => 返信を始める(絵.行)}><Icon name="reply" size={12} /></button
                    >{/if}{#if !絵.頭 && 絵.行.届き && 絵.行.届き.札 !== line.届き?.札}<span
                      class="mark"
                      class:none={絵.行.届き.札 === 'mark.none'}
                      title={t(絵.行.届き.訳 as MessageKey)}>{t(絵.行.届き.札 as MessageKey)}</span
                    >{/if}
                </div>
              {/each}
            </div>
          {/if}
          </div>
          {#if 反応の札たち.length > 0}
            <!-- **付いている反応**（0.1.63）。数と、指を乗せると付けた人。自分の札は押すと外す -->
            <div class="reacts">
              {#each 反応の札たち as 札 (札.種)}
                <button
                  type="button"
                  class="react"
                  class:mine={札.自分が付けた}
                  aria-pressed={札.自分が付けた}
                  title={反応の説明(札.誰たち, 札.自分が付けた)}
                  disabled={!反応する || !line.印}
                  onclick={() => line.印 && 反応する?.(line.印, 札.種, !札.自分が付けた)}
                  >{t(`chat.react.${札.種}` as MessageKey)} <b>{札.数}</b></button
                >
              {/each}
            </div>
          {/if}
          {#if 反応を選ぶ行 === i && line.印 && 反応する}
            <div class="react-pick" role="group" aria-label={t('chat.react.add')}>
              {#each 反応の組 as 種 (種)}
                <button
                  type="button"
                  class="react"
                  onclick={() => {
                    if (line.印) 反応する?.(line.印, 種, !反応の札たち.some((札) => 札.種 === 種 && 札.自分が付けた));
                    反応を選ぶ行 = null;
                  }}>{t(`chat.react.${種}` as MessageKey)}</button
                >
              {/each}
            </div>
          {/if}
          {#if 宛て || 写し || line.届き || 受け}
            <div class="foot">
              {#if 宛て}<span class="mark to-me-mark">{t('chat.mention.me')}</span>{/if}
              {#if 写し}<span class="mark cc-me-mark">{t('chat.mention.ccMe')}</span>{/if}
              {#if 押せる}<button type="button" class="ack" onclick={() => line.印 && 受ける?.(line.印, line.時)}
                  >{t('chat.ack.press')}</button
                >{/if}
              {#if 受け?.種 === '受けた'}<span class="mark acked" title={t('chat.ack.how')}
                  >{format(t('chat.ack.by'), { who: 受け.誰たち.map((u) => 見せる名(u.誰)).join('・') })}</span
                >{:else if 受け?.種 === 'まだ'}<span
                  class="mark"
                  class:none={受け.知らせる}
                  title={t('chat.ack.how')}
                  >{受け.知らせる && 呼んだ.length > 0
                    ? format(t('chat.ack.waiting.who'), { who: 呼んだ.map((名) => `@${見せる名(名)}`).join('・'), n: String(受け.分) })
                    : format(t('chat.ack.waiting'), { n: String(受け.分) })}</span
                >{/if}
              {#if line.届き}<span
                  class="mark"
                  class:none={line.届き.札 === 'mark.none'}
                  title={t(line.届き.訳 as MessageKey)}>{t(line.届き.札 as MessageKey)}</span
                >{/if}
            </div>
          {/if}
        </div>
      {/if}
{/snippet}

<div class="card chat" style={`--chat-size: ${文字の画素[文字]}px`}>
  <!-- **宛先を見出しにする**（**D107**）。
       「文字で話す」は**何をする所か**を言っているが、
       **誰に届くか**を言っていない —— 人が迷っていたのはそこである。 -->
  <div class="見出しの行">
    <div class="見出しの左">
      <h2>
        {#if 見出しの形}
          <span class="見出しの形" style={色の値(見出しの形.色) ? `color: ${色の値(見出しの形.色)}` : ''}>
            <Icon name={見出しの形.アイコン} size={18} />
            {#if 見出しの形.番号}<span class="見出しの番号">{見出しの形.番号}</span>{/if}
          </span>
        {:else}
          <Icon name="chat" size={18} />
        {/if}{見出しの文}
      </h2>
      {#if 見出しの印}{@render 見出しの印()}{/if}
    </div>
    {#if 見出しの右}<div class="見出しの右">{@render 見出しの右()}</div>{/if}
  </div>
  <!-- **注意書きは出さない**（見出しが宛先を名乗るので要らない）。
       **ただし宛先を渡されていない呼び出しでは、これまでどおり出す** ——
       見出しが「文字で話す」のままなら、打ち消しが無いと
       「その人との会話」に見える（2026-09-07 に実物で出た）。 -->
  {#if !宛先 && 相手ごとではない && !打てない訳}
    <p class="hint strong">{t('chat.shared')}</p>
  {/if}
  <!-- **誰に届くかを、そのまま並べる。**「全員に届きます」より読みやすい。
       連絡帳では、まんなかの欄に出すので、ここには出さない（0.1.36） -->
  {#if 届く先を出す}
    <Reach {locale} {届く先} {届く先の顔} {顔の画} />
  {/if}
  <!-- **絞り込みと文字の大きさ**（0.1.64）。上に並べ、押して選ぶ（打ち込ませない） -->
  <div class="view-bar" role="toolbar" aria-label={t('chat.view.label')}>
    <button type="button" class="chip" class:on={自分宛てだけ} aria-pressed={自分宛てだけ} title={t('chat.view.toMe.title')} onclick={() => (自分宛てだけ = !自分宛てだけ)}
      >{t('chat.view.toMe')}{#if 宛ての未読 > 0}<span class="badge" title={format(t('chat.view.unread'), { n: String(宛ての未読) })}>{宛ての未読}</span>{/if}</button
    >
    <!-- **タグは畳んでおく**（0.1.65）。席が多い部屋で全部並べると数段に膨らみ、会話の欄を押し下げていた。
         ［タグ］を押したときだけ下に並べ、選んだら畳む -->
    {#if すべてのタグ.length > 0}<button
        type="button"
        class="chip"
        class:on={選んだタグ !== null}
        aria-expanded={タグを開いた}
        title={t('chat.view.tag.title')}
        onclick={() => (タグを開いた = !タグを開いた)}
        >{選んだタグ !== null ? `#${選んだタグ}` : format(t('chat.view.tags.n'), { n: String(すべてのタグ.length) })} ▾</button
      >{#if 選んだタグ !== null}<button type="button" class="chip" title={t('chat.view.clear')} aria-label={t('chat.view.clear')} onclick={() => (選んだタグ = null)}>×</button>{/if}{/if}
    <span class="size" role="group" aria-label={t('chat.view.size.title')} title={t('chat.view.size.title')}>
      <span class="size-label">{t('chat.view.size')}</span>
      {#each 文字の段 as 段 (段)}<button type="button" class:on={文字 === 段} aria-pressed={文字 === 段} onclick={() => 文字を選ぶ(段)}>{t(段の文言[段])}</button>{/each}
    </span>
  </div>
  {#if タグを開いた && すべてのタグ.length > 0}
    <div class="tag-list" role="group" aria-label={t('chat.view.tags')}>
      {#each すべてのタグ as tg (tg)}<button
          type="button"
          class="chip"
          class:on={選んだタグ === tg}
          aria-pressed={選んだタグ === tg}
          onclick={() => {
            選んだタグ = 選んだタグ === tg ? null : tg;
            タグを開いた = false;
          }}>#{tg}</button
        >{/each}
    </div>
  {/if}
  <div class="talkwrap">
    <div class="talk" bind:this={欄} onscroll={動かした}>
    {#if 会話.length === 0}
      <p class="hint">{t('chat.empty')}</p>
    {/if}
    {#if 頭 > 0}
      <button type="button" class="earlier" onclick={前を読む}
        >{format(t('chat.earlier'), { n: String(Math.min(一度に描く行, 頭)) })}</button
      >
    {/if}
    {#if 絞っている && 見せる行.length === 0 && 会話.length > 0}
      <p class="hint view-none">{t('chat.view.none')} <button type="button" class="btn small quiet" onclick={() => { 自分宛てだけ = false; 選んだタグ = null; }}>{t('chat.view.clear')}</button></p>
    {/if}
    {#each 隠れている ? [] : 見せる行 as j, n (頭 + j)}
      {@const 帯 = 時の帯[n]}
      <!-- **吹き出しの外の地を、その行の時間帯の色にする**（0.1.67）。帯が変わる所に線と名を置く（色だけに頼らない） -->
      <div class="tod" style:background={帯?.地 ?? undefined}>
        {#if 帯?.区切り}<p class="tod-sep"><span>{区切りの名(帯.区切り)}</span></p>{/if}
        {@render 行を描く(j)}
      </div>
    {/each}
    </div>
    <!-- **新しい発言が来たことを、読み返している人にも知らせる。**
         下へ引っ張らない（読んでいた所を失う）。押したら底まで送る。
         **既読ではない**（D94）—— 数えているのは「まだ見ていない画面の下」である -->
    {#if 新着 > 0}
      <button
        type="button"
        class="newer"
        title={t('chat.new.title')}
        onclick={() => 下へ送る()}
      >
        {format(t('chat.new'), { n: String(新着) })}
        <Icon name="arrow-down" size={14} />
      </button>
    {/if}
  </div>
  <!--
    **相手が居ないときは押させない。**押せる形にしておいて「まだ誰も居ません」と
    返すのは、**押した人には「効かない」としか見えない**
    （2026-09-06 に実物で出た）。
    **打ち込みは残す** —— 先に書いておいて、入ってきたら送りたいことがある。
  -->
  <!-- **据え置いたことを必ず言う**（`lib/chat/keep.ts`）。
       黙って据え置くと、**打った物が思った所へ行かない**のと同じくらい悪い -->
  {#if 据え置いている}
    <p class="hint strong">
      {t('chat.keep')}
      {#if 新しい宛先へ移る}
        <button type="button" class="quiet" onclick={() => 新しい宛先へ移る?.()}>
          {t('chat.keep.switch')}
        </button>
      {/if}
    </p>
  {/if}
  {#if 打てない訳}
    <!-- **打てない訳は、その場のものを出す**（ルームの話にすり替えない） -->
    <p class="hint">{t(打てない訳 as MessageKey)}</p>
  {:else if !会議中 && この機械の人数 > 0}
    <!-- **会議に人は居ないが、同じエージェントのエージェント は居る。**話しかけられる。
         **この機械に誰もつながっていないのに出さない** —— 預かり所ごしに 1 人へ
         預けるだけのときにも出ていた（2026-09-08 に実物で踏んだ） -->
    <p class="hint">{t('chat.desk')}</p>
  {/if}
  {#if 呼んでいる名.length > 0}
    <!-- **呼んでも、届く先は変わらない。**「その人にだけ」と誤解させない -->
    <p class="hint mention-to">{format(t('chat.mention.to'), { who: 呼んでいる名.map((n) => `@${n}`).join(' ') })}</p>
  {/if}
  {#if 写している名.length > 0}
    <p class="hint mention-to">{format(t('chat.mention.ccTo'), { who: 写している名.map((n) => `cc@${n}`).join(' ') })}</p>
  {/if}
  {#if 呼びかけ}
    <div class="mention-pick" role="listbox" aria-label={t('chat.mention.pick')} title={t('chat.mention.pick')}>
      {#each 呼びかけ.候補 as 名, i (名)}
        <button
          type="button"
          role="option"
          aria-selected={i === 選んでいる}
          class:picked={i === 選んでいる}
          onmousedown={(e) => {
            // **欄から焦点を奪わない**（奪うと打っている位置を失う）
            e.preventDefault();
            候補を選ぶ(名);
          }}>@{名}</button
        >
      {/each}
    </div>
  {/if}
  {#if 秘密の確かめ}
    <!-- **送ったら消せない。**確かめてから送る（0.1.42）。値は繰り返さない -->
    <div class="secret-check" role="alert" data-agent-hands-off>
      <p>
        {format(t('chat.secret.found'), { what: 秘密を言う(秘密の確かめ, t) })}
      </p>
      <p class="hint">{t('chat.secret.hint')}</p>
      <div class="tail">
        <!-- **押してほしいのは直すほう。**送るほうは控えめにする（取り消せない操作を主にしない） -->
        <button type="button" class="quiet" onclick={() => 出す(true)}>{t('chat.secret.send')}</button>
        <button type="button" onclick={直しに戻る}>{t('chat.secret.cancel')}</button>
      </div>
    </div>
  {/if}
  {#if 送る確かめ}
    <!-- **送る前の確かめ**（0.1.69）。送ると取り消せないので、送る文そのものを見せてから送る -->
    <div class="send-check" role="alert" data-agent-hands-off>
      <p>{t(送る確かめ.伏せた ? 'chat.confirm.masked' : 'chat.confirm.ask')}</p>
      <blockquote class="preview">{送る確かめ.文}</blockquote>
      <div class="tail">
        <button type="button" class="quiet" onclick={直しに戻る}>{t('chat.confirm.cancel')}</button>
        <button type="button" onclick={() => 出す(送る確かめ?.秘密を承知 ?? false, true)}>
          {t(送る確かめ.伏せた ? 'chat.confirm.sendMasked' : 'chat.confirm.send')}
        </button>
      </div>
    </div>
  {/if}
  {#if 呼びの注意.length > 0}
    <!-- **呼んだ名が、この部屋の誰にも当たらなかった**（12-03）。送ってはある。誰も呼ばれていないことを言う -->
    <div class="mention-miss" role="status">
      <div class="lines">
        {#each 呼びの注意 as 注意 (注意.呼び)}
          <p>{format(t('chat.mention.missing'), { who: `@${注意.呼び}` })}</p>
          {#if 注意.近い.length > 0}
            <p class="hint">{format(t('chat.mention.near'), { names: 注意.近い.map((n) => `@${n}`).join('・') })}</p>
          {/if}
        {/each}
      </div>
      <button type="button" class="copy" aria-label={t('help.close')} title={t('help.close')} onclick={() => (呼びの注意 = [])}
        ><Icon name="close" size={12} /></button
      >
    </div>
  {/if}
  {#if 返信する}
    <!-- **いま返信している発言**（11-11）。×で、ふつうの発言に戻す -->
    <div class="replying">
      <Icon name="reply" size={12} /><span class="who">{format(t('chat.reply.to'), { name: 返信する.名 })}</span
      ><span class="text" title={返信する.頭}>{返信する.頭}</span>
      <button type="button" class="copy" aria-label={t('chat.reply.cancel')} title={t('chat.reply.cancel')} onclick={返信をやめる}
        ><Icon name="close" size={12} /></button
      >
    </div>
  {/if}
  {#if 添えた.length > 0}
    <!-- **添えた画像**（0.1.62）。［送る］で文字と一緒に送る。×で 1 枚ずつ外す -->
    <ul class="attached" aria-label={t('chat.image.attached')}>
      {#each 添えた as 添え, k (添え.見本)}
        <li>
          <img src={添え.見本} alt={添え.画像.name} title={添え.画像.name} />
          <button
            type="button"
            class="unattach"
            aria-label={`${t('chat.image.remove')}: ${添え.画像.name}`}
            title={t('chat.image.remove')}
            onclick={() => 添えを外す(k)}><Icon name="close" size={12} /></button
          >
        </li>
      {/each}
    </ul>
  {/if}
  <div class="say">
    <!--
      **改行できる**（2026-09-06）。Shift+Enter / Option+Enter で改行、
      Enter で送る。`preventDefault` を忘れると、**送ったうえに改行が残る。**
      `input` ではなく `textarea` にしたのは、**改行を持てる欄が要る**ため。
    -->
    <!-- data-send-box：右クリックのメニューに、送る前の確かめと伏字の入切を出す（0.1.69） -->
    <textarea
      data-send-box
      rows="1"
      bind:this={打つ欄}
      bind:value={下書き}
      oninput={() => {
        // 打ち直したら確かめは消す（直した文を、また送る前に見る）
        秘密の確かめ = null;
        送る確かめ = null;
        候補を見直す();
      }}
      oncompositionupdate={() => queueMicrotask(候補を見直す)}
      oncompositionend={候補を見直す}
      onclick={候補を見直す}
      onblur={() => (呼びかけ = null)}
      placeholder={会議中
        ? t('chat.placeholder')
        : この機械の人数 > 0
          ? t('chat.placeholder.desk')
          : t('chat.placeholder.nobody')}
      onkeydown={(e) => {
        if (候補のキー(e)) return;
        if (送ってよい(e)) {
          e.preventDefault();
          出す();
        }
      }}
      onpaste={貼った}
    ></textarea>
    {#if 画像を送る}
      <!-- **画像の口。**貼り付け・ドラッグでも送れる。大きい画像は縮めてから送る -->
      <input
        bind:this={画像の口}
        type="file"
        accept="image/jpeg,image/png,image/webp,image/gif"
        multiple
        hidden
        onchange={選んだ画像を添える}
      />
      <button
        type="button"
        class="quiet attach"
        title={画像の届く先がある ? t('chat.image.attach') : t('chat.image.nobody')}
        aria-label={画像の届く先がある ? t('chat.image.attach') : t('chat.image.nobody')}
        disabled={!画像の届く先がある}
        onclick={() => 画像の口?.click()}
      >
        <Icon name="image" size={18} />
      </button>
    {/if}
    {#if ファイルを送る}
      <!-- **ファイルの口**（M8）。1 本 10 MB まで。相手が［保存］を押したときだけ、相手の PC に置かれる -->
      <input bind:this={ファイルの口} type="file" hidden onchange={ファイルを選んだ} />
      <button
        type="button"
        class="quiet attach"
        title={画像の届く先がある ? t('chat.file.attach') : t('chat.file.nobody')}
        aria-label={画像の届く先がある ? t('chat.file.attach') : t('chat.file.nobody')}
        disabled={!画像の届く先がある}
        onclick={() => ファイルの口?.click()}
      >
        <Icon name="file" size={18} />
      </button>
    {/if}
    <!-- **送るのは人**（11-12）。エージェントのカーソルは欄に打てても、送らせない（エージェントは chat_send で流す） -->
    <button type="button" onclick={() => 出す()} disabled={!届く先がある || (!下書き.trim() && 添えた.length === 0)} data-agent-hands-off>
      {t('chat.send')}
    </button>
  </div>
  {#if 確かめ中}
    <!-- **外の人にも届く**（M8）。社内のファイルが、気づかないまま外へ出ないように、送る前に一度だけ聞く -->
    <div class="outsiders" role="alertdialog" aria-live="assertive">
      <p>{format(t('chat.file.outsiders'), { names: 確かめ中.名.join('・') })}</p>
      <div class="outsiders-acts">
        <button type="button" class="quiet" onclick={() => (確かめ中 = null)}>{t('chat.file.outsiders.cancel')}</button>
        <button type="button" onclick={() => void それでも送る()}>{t('chat.file.outsiders.send')}</button>
      </div>
    </div>
  {/if}
</div>

<svelte:window onkeydown={絵のキー} />

{#if 大きく見る && 今の絵}
  {@const 枚数 = 大きく見る.絵たち.length}
  <!-- **押した画像を大きく見る。**Esc か、どこかを押せば閉じる。
       続けて流した画像なら ← → ・左右の送り・横に払う、で前後へ（0.1.65） -->
  <div
    class="lightbox"
    role="dialog"
    aria-modal="true"
    use:閉じ込める
    tabindex="-1"
    onclick={地を押した}
    onkeydown={() => {}}
    onpointerdown={払いを始める}
    onpointerup={払いを終える}
    onpointermove={引いて動かす}
    onwheel={ホイール}
  >
    <img
      src={今の絵}
      alt=""
      draggable="false"
      class:zoomed={寄せ方.倍 !== 1}
      style:transform={`translate(${寄せ方.x}px, ${寄せ方.y}px) scale(${寄せ方.倍})`}
    />
    {#if 枚数 > 1}
      <button
        type="button"
        class="lightbox-nav prev"
        title={t('chat.image.prev')}
        aria-label={t('chat.image.prev')}
        disabled={大きく見る.位置 === 0}
        onclick={(e) => {
          e.stopPropagation();
          送る絵(-1);
        }}><Icon name="back" size={28} /></button
      >
      <button
        type="button"
        class="lightbox-nav next"
        title={t('chat.image.next')}
        aria-label={t('chat.image.next')}
        disabled={大きく見る.位置 === 枚数 - 1}
        onclick={(e) => {
          e.stopPropagation();
          送る絵(1);
        }}><Icon name="forward" size={28} /></button
      >
      <p class="lightbox-count" aria-live="polite">
        {format(t('chat.image.count'), { n: String(大きく見る.位置 + 1), total: String(枚数) })}
      </p>
    {/if}
    <div class="lightbox-actions">
      {#if 画像を保存}
        <button
          type="button"
          class="quiet"
          onclick={(e) => {
            e.stopPropagation();
            if (今の絵) void 保存する(今の絵);
          }}
        >
          <Icon name="download" />{t('chat.image.save')}
        </button>
      {/if}
      <button type="button" class="quiet" onclick={閉じる}>
        {t('chat.image.close')}
      </button>
    </div>
    {#if 保存の知らせ}
      <p class="lightbox-note" role="status">{保存の知らせ}</p>
    {/if}
  </div>
{/if}

<style>
  /* 会話の中の画像。**行の幅に収め、縦に長いものは切らずに縮める** */
  .pic {
    display: block;
    margin: var(--space-1) 0 0;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: none;
    cursor: zoom-in;
    max-width: 100%;
    overflow: hidden;
  }
  .pic img {
    display: block;
    max-width: 100%;
    max-height: 280px;
    object-fit: contain;
  }
  /* **続けて送られた画像の塊**（0.1.62）。横に並べ、幅に収まらなければ折り返す */
  .pics {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-top: var(--space-1);
  }
  .line.right .pics {
    justify-content: flex-end;
  }
  .thumb {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    border-radius: 8px;
  }
  .pics .pic {
    margin: 0;
  }
  .pics .pic img {
    height: 130px;
    width: auto;
    max-width: 100%;
    max-height: none;
    object-fit: cover;
  }
  .thumb .mark {
    margin-left: 0;
  }
  /* 1 枚ずつの返信の押し所。絵の右上に重ねる */
  .thumb-reply {
    position: absolute;
    top: 4px;
    right: 4px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 28px;
    min-height: 28px;
    padding: 4px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  .thumb:global(.flash) .pic {
    outline: 2px solid var(--info-fg);
  }
  /* **添えた画像**（打つ欄の上）。小さく並べ、× で 1 枚ずつ外す */
  .attached {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin: var(--space-1) 0 var(--space-1);
    /* × は絵の右上へはみ出すので、その分を空ける（会話の枠に重ねない） */
    padding: 6px 6px 0 0;
    list-style: none;
  }
  .attached li {
    position: relative;
  }
  .attached img {
    display: block;
    height: 56px;
    width: auto;
    max-width: 120px;
    object-fit: cover;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  .unattach {
    position: absolute;
    top: -6px;
    right: -6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    padding: 0;
    color: var(--text-primary);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
    cursor: pointer;
  }
  /* **送るより目立たせない。**主役は文字の欄と「送る」 */
  /* 高さは 1 行の欄と「送る」に合わせる（欄が伸びても一緒に伸ばさない） */
  .attach {
    flex: none;
    height: 38px;
    padding: 0 var(--space-2);
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-secondary);
  }
  .attach:hover:not(:disabled) {
    color: var(--text-primary);
    border-color: var(--border-strong);
  }
  .lightbox {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--space-4);
    background: rgba(0, 0, 0, 0.8);
    cursor: zoom-out;
  }
  .lightbox img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    transform-origin: center;
  }
  /* 寄っている間は引っ張って動かせることを、指の形で知らせる */
  .lightbox img.zoomed {
    cursor: grab;
  }
  .lightbox-actions {
    position: absolute;
    top: var(--space-3);
    right: var(--space-3);
    display: flex;
    gap: var(--space-2);
  }
  .lightbox-actions button {
    color: #fff;
  }
  /* **左右の送り**（0.1.65）。地を押すと閉じるので、ボタンは押しやすく大きく置く */
  .lightbox-nav {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    /* 矢印は字ではなく線の絵で描き、枠の真ん中に置く（字だと字形の分だけ下と横へずれる） */
    display: flex;
    align-items: center;
    justify-content: center;
    width: 48px;
    height: 72px;
    padding: 0;
    color: #fff;
    background: rgba(0, 0, 0, 0.45);
    border: 1px solid rgba(255, 255, 255, 0.35);
    border-radius: var(--radius-md);
    cursor: pointer;
  }
  .lightbox-nav.prev {
    left: var(--space-3);
  }
  .lightbox-nav.next {
    right: var(--space-3);
  }
  .lightbox-nav:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .lightbox-count {
    position: absolute;
    top: var(--space-3);
    left: 50%;
    transform: translateX(-50%);
    margin: 0;
    padding: 2px 12px;
    font-variant-numeric: tabular-nums;
    color: #fff;
    background: rgba(0, 0, 0, 0.55);
    border-radius: var(--radius-full);
  }
  .lightbox {
    touch-action: pan-y;
  }
  .lightbox-note {
    position: absolute;
    bottom: var(--space-3);
    left: var(--space-3);
    right: var(--space-3);
    margin: 0;
    color: #fff;
    text-align: center;
    overflow-wrap: anywhere;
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
  .card.chat {
    /* **残りを取る。**打ち込み欄は底に固定され、行が増えても動かない。
       見出し・案内・打ち込み欄で 160px はほぼ埋まるので、
       会話欄の min-height と足し合わせた高さにする
       （2026-09-07 に「まだ何もありません」が切れていた） */
    flex: 1;
    /*
      **底の打ち込み欄を、必ず画面の中に置く**（2026-09-24）。

      320px だと、上に札が 2 枚あるだけで**打ち込み欄が窓の下へ出る** ——
      空のときは薄い横線 1 本しか見えず、**それは打ち込み欄の上端**であって、欄が無かったのではない。

      **「まだ何もありません」が切れない高さ**（2026-09-07）は保ちつつ、
      **押し出さない**ところまで下げる。
    */
    min-height: 240px;
    /* **はみ出させない。**中身が高くても、次の札に重ねない（2026-09-24） */
    overflow: hidden;
  }
  /* 見出しと、その右の押し所（#101-1）。狭ければ押し所は次の行へ回る */
  .見出しの行 {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  /* 見出しと、その隣の小さな印（0.1.69・部屋の使い道）。印は見出しから離さない */
  .見出しの左 {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
  }
  .見出しの右 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: var(--text-sm-size);
    font-weight: 600;
  }
  /* 届く先の顔。**目を引く**ように、字より大きい顔と枠で並べる */
  .hint.strong {
    color: var(--text-secondary);
    font-weight: 600;
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
  /* **札を会話欄の上に浮かせるための枠。**会話欄の高さを取らない */
  .talkwrap {
    position: relative;
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .talk {
    display: flex;
    flex-direction: column;
    /* 行どうしの間は .tod の上の余白で取る（地の色が途切れないように） */
    gap: 0;
    /* **溢れたら中で動く。**外側（画面全体）を伸ばさない。
       空でも読める高さを持つ —— 0 だと潰れて 1 行すら切れる。
       **240px にした**（2026-09-12・会話欄が狭かった）——
       140px だと 5〜6 行で埋まり、読み返すたびに動かすことになる */
    flex: 1;
    /*
      **床は低くする。**広いときは `flex: 1` が伸ばすので、ここは「狭いときの下限」である。

      **240px にしていたので、札からはみ出していた**（2026-09-24 に実物で見た）——
      見出し・案内・打ち込み欄で 100px 要るのに、札の下限は 240px。
      **中身のほうが高くなり、次の札に重なって、打ち込み欄が読めなくなっていた。**

      2026-09-12 に狭かったのは**広いときの話**で、
      そこは `flex: 1` が受け持つ。**床を上げる話ではなかった。**
    */
    min-height: 120px;
    /* **なめらかに送る**（2026-09-12）。
       動きを控える設定の人には効かせない（DESIGN §6） */
    scroll-behavior: smooth;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--space-2);
    background: var(--bg-app);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  /* **時間帯の地**（0.1.67）。会話欄の端から端まで敷く（.talk の内側の余白を打ち消す） */
  .tod {
    margin-inline: calc(-1 * var(--space-2));
    padding: 4px var(--space-2) 0;
  }
  /* 帯が変わる所の線。名を真ん中に置き、両脇に細い線 */
  .tod-sep {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 4px 0 6px;
    font-size: var(--text-2xs-size);
    color: var(--text-secondary);
  }
  .tod-sep::before,
  .tod-sep::after {
    content: '';
    flex: 1;
    border-top: 1px solid var(--border);
  }
  /* **1 通＝1 つの吹き出し**（0.1.36）。上に名前と時刻、下に本文。
     ぶら下げ（字下げ）で揃えていた頃は、長い発言ほど区切りが読めなかった */
  .line {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    margin: 0 0 var(--space-2);
    /* **文字の大きさは人が選ぶ**（小・中・大・特大）。中は 0.1.63 と同じ。本文は選んだ大きさ、名前や時刻はそのまま */
    font-size: var(--chat-size, var(--text-sm-size));
    line-height: max(var(--text-sm-line), calc(var(--chat-size, var(--text-sm-size)) * 1.5));
  }
  /* **この機械から出た発言は右**（自分とこの機械のエージェント） */
  .line.right {
    align-items: flex-end;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 6px;
    max-width: 100%;
    /* 名前と時刻は選んだ文字の大きさに付いていかない（特大で押し所が折り返していた） */
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
  }
  /* 吹き出しと「もっと見る」の塊。幅は吹き出しに合わせ、押し所はその右下に置く */
  .body {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    max-width: min(80%, 42em);
    min-width: 0;
  }
  .bubble {
    max-width: 100%;
    padding: 6px 10px;
    /* 打った改行は、本文の塊の側（`Markdown.svelte`）で見せる。ここで pre-wrap にすると、
       塊と塊のあいだの改行まで空の行に見える。折り返しは効かせる */
    overflow-wrap: anywhere;
    word-break: break-word;
    color: var(--text-primary);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .line.mine .bubble {
    background: var(--accent-subtle);
    border-color: var(--accent-border);
  }
  /* **エージェントの吹き出しは点線で囲む。**人の発言と取り違えないように
     （字の札「エージェント」と二重に言う。色だけに頼らない） */
  .line.agent .bubble {
    background: var(--bg-subtle);
    border-style: dashed;
    border-color: var(--border-strong);
  }
  /* **機械ごとに吹き出しの地を少し変える**（0.1.46）。どの機械から来たかを、名前を読む前に見分ける。
     地に色を 2 割ほど混ぜる（字との対比を崩さない）。色だけでは言わない —— 名と顔は今までどおり */
  .line.tinted .bubble {
    background: color-mix(in oklab, var(--bg-elevated) 78%, oklch(68% 0.14 var(--machine-hue)));
  }
  .line.tinted.agent:not(.to-me) .bubble {
    background: color-mix(in oklab, var(--bg-subtle) 78%, oklch(68% 0.14 var(--machine-hue)));
  }
  /* **呼んだ相手**（0.1.45）。差出人の名の右に「→ 相手」。吹き出しの外に出し、本文と混ぜない */
  /* 矢印と相手は**離さない**（狭い欄で折り返すと、矢印だけが前の行に残った） */
  .to {
    display: inline-flex;
    align-items: center;
    /* 相手が多いと 1 行に収まらない。札の間で折り返す（1 行に固定していたら、欄が横に流れた・0.1.46）。
       矢印は先頭の札と同じ行に残る（折り返すのは札と札の間だけ） */
    flex-wrap: wrap;
    max-width: 100%;
    gap: 4px;
    min-width: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .to .arrow {
    color: var(--text-tertiary);
  }
  .to .who {
    padding: 0 6px;
    color: var(--info-fg);
    background: var(--info-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  /* 自分が呼ばれた所は太くする（色だけに頼らない） */
  .to .who.me {
    font-weight: 600;
  }
  /* **写し（cc@）の相手**（0.1.47）。宛て先より控えめにし、「cc」の札を字で前に置く（色だけに頼らない） */
  .to.cc .cc-label {
    color: var(--text-tertiary);
  }
  .to.cc .who {
    color: var(--text-secondary);
    background: transparent;
    border: 1px solid var(--border-strong);
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .kind {
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    color: var(--neutral-fg);
    background: var(--neutral-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  /* **長い発言は頭だけ見せる**（0.1.42）。下を薄くして、続きがあると分かるようにする */
  .bubble.folded {
    max-height: 9em;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 60%, transparent);
  }
  /* **グラフを含む発言は、畳んでも 1 つ目の図が見える高さに**（#8） */
  .bubble.folded.figure {
    max-height: 26em;
  }
  /* **畳む・開くは吹き出しの右下に置く**（左の吹き出しでも右の吹き出しでも）。読み終えた目が行き着く所 */
  .more {
    align-self: flex-end;
    min-height: 24px;
    padding: 2px 6px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--accent);
    background: none;
    border: none;
    cursor: pointer;
  }
  .more:hover {
    text-decoration: underline;
  }
  /* **［前を読む］は会話のいちばん上に、目立たせずに置く**（読み返す人だけが押す） */
  .earlier {
    align-self: center;
    margin: 4px 0 8px;
    min-height: 28px;
    padding: 4px 14px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--accent);
    background: none;
    border: 1px solid var(--border);
    border-radius: 999px;
    cursor: pointer;
  }
  .earlier:hover {
    text-decoration: underline;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  /* **発言への反応**（0.1.63）。吹き出しの下に小さく並べる。自分が付けた札は字と枠の色で分ける */
  .reacts,
  .react-pick {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 2px;
  }
  .react {
    min-height: 26px;
    padding: 3px 10px;
    font: inherit;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
    background: var(--bg-sunken);
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
    white-space: nowrap;
    cursor: pointer;
  }
  .react b {
    font-weight: 600;
  }
  .react:hover:not(:disabled) {
    background: var(--bg-hover);
  }
  .react:disabled {
    cursor: default;
  }
  .react.mine {
    color: var(--accent);
    background: var(--accent-subtle);
    border-color: var(--accent-border);
  }
  .foot .mark {
    margin-left: 0;
  }
  @media (prefers-reduced-motion: reduce) {
    .talk {
      scroll-behavior: auto;
    }
  }
  /* **新しい発言の札。**会話欄の底に浮かせる（行を押し下げない） */
  .newer {
    position: absolute;
    bottom: var(--space-2);
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 4px;
    width: auto;
    min-height: 32px;
    padding: 6px 14px;
    font-size: var(--text-sm-size);
    border-radius: var(--radius-full);
    box-shadow: var(--shadow-sm, 0 1px 4px rgb(0 0 0 / 0.25));
  }
  /* **会議からの知らせ。**人の発言と見分けが付く形にする */
  /* **差出人の顔。**連絡帳と同じ絵を出す（同じ人が場所によって変わらない）。
     行の中に並ぶので、字の高さに合わせて少し下げる */
  .line :global(.face) {
    flex: none;
  }
  /* **どこまで行ったかの札。**既読ではない（読んだかは分からない） */
  .mark {
    margin-left: 6px;
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    color: var(--text-tertiary);
    background: var(--bg-sunken);
    border-radius: var(--radius-full);
    white-space: nowrap;
    cursor: help;
  }
  .mark.none {
    color: var(--warning-fg);
    background: var(--warning-bg);
  }
  /* `@名前` の色は `Markdown.svelte` が持つ（吹き出しの本文はそちらで描く・0.1.44） */
  /* **自分が呼ばれた発言。**吹き出しの左に帯を付ける */
  .line.to-me .bubble {
    box-shadow: inset 3px 0 0 var(--accent);
    background: var(--accent-subtle);
  }
  /* **呼んだ相手が受けた**（D130）。通った色・字でも言う（色だけに頼らない） */
  .mark.acked {
    color: var(--success-fg);
    background: var(--success-bg);
  }
  /* **受ける押し所。**呼ばれた行の足もとに、小さく */
  .ack {
    min-height: 26px;
    padding: 3px 12px;
    font: inherit;
    font-size: var(--text-xs-size);
    color: var(--accent);
    background: var(--accent-subtle);
    border: 1px solid var(--accent-border);
    border-radius: var(--radius-full);
    cursor: pointer;
  }
  .ack:hover {
    background: var(--bg-hover);
  }
  .mark.to-me-mark {
    color: var(--info-fg);
    background: var(--info-bg);
    cursor: default;
  }
  /* 写し（cc@）で呼ばれた行（0.1.47）。返事は要らないので、宛ての印より控えめ */
  .mark.cc-me-mark {
    color: var(--text-secondary);
    border: 1px solid var(--border-strong);
    cursor: default;
  }
  /* **呼んだ名が部屋の誰にも当たらなかった**（12-03）。送ってはあるので、確かめの枠と同じ注意の色で、押す所は閉じるだけ */
  .mention-miss {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 12px;
    color: var(--warning-fg);
    background: var(--warning-bg);
    border-radius: var(--radius-md);
  }
  .mention-miss .lines {
    flex: 1;
    min-width: 0;
  }
  .mention-miss p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .mention-miss .hint {
    color: var(--warning-fg);
  }
  .mention-miss button {
    flex: none;
    color: var(--warning-fg);
  }
  /* **呼ぶ相手の候補。**打つ欄のすぐ上に並べる */
  /* **送ったら消せないものの確かめ**（0.1.42）。打つ欄のすぐ上に、注意の色で出す */
  .secret-check {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 12px;
    color: var(--warning-fg);
    background: var(--warning-bg);
    border-radius: var(--radius-md);
  }
  .secret-check p {
    margin: 0;
  }
  .secret-check .hint {
    color: var(--warning-fg);
  }
  .secret-check .tail {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .secret-check .tail button {
    width: auto;
  }
  .secret-check .tail button.quiet {
    color: var(--warning-fg);
    background: transparent;
    border: 1px solid var(--warning-fg);
  }
  /* **送る前の確かめ**（0.1.69）。送る文そのものを、引用の形で見せる */
  .send-check {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 12px;
    background: var(--bg-subtle);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
  }
  .send-check p {
    margin: 0;
  }
  .send-check .preview {
    margin: 0;
    padding: 4px 8px;
    max-height: 8em;
    overflow-y: auto;
    overflow-x: hidden;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    color: var(--text-primary);
    background: var(--bg-app);
    border-left: 3px solid var(--accent);
    border-radius: var(--radius-sm);
  }
  .send-check .tail {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .send-check .tail button {
    width: auto;
  }
  .send-check .tail button.quiet {
    color: var(--text-primary);
    background: transparent;
    border: 1px solid var(--border-strong);
  }
  .mention-pick {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    /* 大勢でも全員を出す。収まらない分は欄の中でスクロールする（11-12） */
    max-height: 9em;
    overflow-x: hidden;
    overflow-y: auto;
  }
  /* **選んでいない候補は控えめに**（主要な操作に見せない・DESIGN.md §2） */
  .mention-pick button {
    width: auto;
    min-height: 28px;
    padding: 4px 10px;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
    background: transparent;
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
  }
  .mention-pick button.picked {
    color: var(--info-fg);
    background: var(--info-bg);
    border-color: var(--info-fg);
  }

  /* 知らせの行は時刻と本文が横に並ぶので、間を空ける */
  /* 入退室の知らせは、選んだ文字の大きさに付いていかない（大にすると知らせが本文より目立っていた） */
  .line.system {
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
  }
  .line.system .at {
    margin-right: 6px;
  }
  .line.system {
    display: block;
    color: var(--text-tertiary);
    font-style: italic;
    text-align: center;
  }
  /* **留守中に届いた分**（D71）。時刻は「出した側の時計」なので、
     いま届いたように見せない。**印を付けて、そう分かるようにする** */
  .late {
    padding: 0 4px;
    font-size: var(--text-2xs-size);
    color: var(--text-tertiary);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  /* 時刻は等幅で、桁を揃える（DESIGN.md §5）。**本文より前に出て、本文より弱い** */
  /* 残していない画像の札（0.1.44）。本文と取り違えないよう、一段薄く */
  .gone {
    display: block;
    color: var(--text-secondary);
    font-size: var(--text-xs-size);
  }
  /* 本文を写すボタン。ふだんは薄く、行に乗ったとき・押せる所にいるときだけ濃く */
  .copy {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 24px;
    min-height: 24px;
    padding: 4px;
    border: none;
    background: none;
    color: var(--text-tertiary);
    cursor: pointer;
    opacity: 0.35;
  }
  .line:hover .copy,
  .copy:focus-visible {
    opacity: 1;
  }
  .copied {
    font-size: var(--text-2xs-size);
    color: var(--text-tertiary);
  }
  /* 返信の添え。吹き出しの上に小さく、元の発言の差出人と頭 */
  /* **リンクの札**（0.1.75）。吹き出しの下に、絵と題と説明 */
  .link-card {
    display: flex;
    align-items: stretch;
    gap: 8px;
    max-width: min(100%, 420px);
    margin-top: 4px;
    padding: 6px;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
    color: var(--text-primary);
    text-align: left;
    cursor: pointer;
    overflow: hidden;
  }
  .link-card:hover {
    border-color: var(--text-tertiary);
  }
  .link-card-pic {
    flex: none;
    width: 96px;
    height: 72px;
    object-fit: cover;
    border-radius: var(--radius-sm);
  }
  .link-card-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .link-card-site {
    color: var(--text-secondary);
    font-size: var(--text-xs-size);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .link-card-title {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .link-card-desc {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    color: var(--text-secondary);
    font-size: var(--text-xs-size);
    overflow: hidden;
  }
  .quote {
    display: flex;
    align-items: center;
    gap: 4px;
    max-width: 100%;
    margin-bottom: 2px;
    min-height: 24px;
    padding: 2px 8px;
    border: none;
    border-left: 2px solid var(--border);
    background: none;
    color: var(--text-tertiary);
    font-size: var(--text-xs-size);
    text-align: left;
    cursor: pointer;
    overflow: hidden;
  }
  .quote b {
    font-weight: 600;
    flex: none;
  }
  .quote span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quote.gone {
    cursor: default;
  }
  /* 添えを押して動いた先の行を、少しの間だけ目立たせる */
  .line:global(.flash) .bubble {
    outline: 2px solid var(--info-fg);
  }
  /* いま返信している発言（打つ欄の上） */
  .replying {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 8px;
    color: var(--text-secondary);
    font-size: var(--text-xs-size);
    border-left: 2px solid var(--info-fg);
  }
  .replying .text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-tertiary);
  }
  .at {
    font-family: var(--font-mono);
    font-size: var(--text-2xs-size);
    font-variant-numeric: tabular-nums;
    color: var(--text-tertiary);
  }
  .line b {
    font-weight: 500;
    color: var(--text-tertiary);
  }
  .line.mine b {
    color: var(--accent);
  }
  /* **エージェント。**人の発言と一目で見分けが付く必要がある */
  .line.agent b {
    color: var(--text-secondary);
    font-weight: 600;
  }
  /* 欄が伸びても、ボタンは下にそろえる（伸ばさない） */
  .say {
    display: flex;
    align-items: flex-end;
    gap: var(--space-2);
  }
  /* **形は `forms.css`。**ここは幅だけ。高さは中身に合わせて `./grow` が決める */
  .say textarea {
    flex: 1;
    min-width: 0;
    min-height: 34px;
    resize: none;
  }
  button {
    padding: 7px 14px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--on-accent);
    background: var(--accent);
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  /* **押せないものは、押せないように見せる** */
  button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  /* **絞り込みの並び**（0.1.64）。押して選ぶ札。選んでいる札は塗る（色だけでなく aria-pressed と太さでも言う） */
  .view-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  /* ふだんは 1 行。入らないときだけ 2 行目へ回し、隠さない（0.1.69。札を 28px にした分、タグの札が出ると
     右端の［特大］が切れていた）。文字の大きさは右に寄せる */
  .view-bar {
    flex-wrap: wrap;
    row-gap: 4px;
  }
  .view-bar .chip {
    flex: none;
    white-space: nowrap;
  }
  /* 開いたタグの並び。3 段を超えたら中で動かし、会話の欄を押し下げすぎない */
  .tag-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-height: 7.5em;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--space-2);
    background: var(--bg-subtle);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .tag-list .chip {
    min-height: 28px;
    padding: 4px 12px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
    cursor: pointer;
  }
  .tag-list .chip.on {
    font-weight: 600;
    color: var(--accent);
    background: var(--accent-subtle);
    border-color: var(--accent-border);
  }
  .view-bar .chip,
  .size button {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-height: 28px;
    padding: 4px 12px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
    cursor: pointer;
  }
  .view-bar .chip.on,
  .size button.on {
    font-weight: 600;
    color: var(--accent);
    background: var(--accent-subtle);
    border-color: var(--accent-border);
  }
  .view-bar .badge {
    min-width: 18px;
    padding: 0 5px;
    font-size: var(--text-2xs-size);
    font-weight: 700;
    line-height: 18px;
    text-align: center;
    color: var(--danger-fg);
    background: var(--danger-bg);
    border-radius: var(--radius-full);
  }
  .size {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 4px;
    margin-left: auto;
  }
  /* 1 字の札は左右を詰めて、1 行に入りやすくする */
  .size button {
    padding: 4px 8px;
  }
  .size-label {
    white-space: nowrap;
    font-size: var(--text-2xs-size);
    color: var(--text-tertiary);
  }
  .view-none {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3);
  }
  /* 見ているルームの印（0.1.76）。左の一覧の .room-mark と同じ形 */
  .見出しの形 {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    flex: none;
  }
  .見出しの番号 {
    font-size: var(--text-xs-size);
    line-height: 1;
    font-weight: 700;
  }
  .outsiders {
    margin: 6px 8px 0;
    padding: 8px 10px;
    border: 1px solid var(--danger-fg);
    border-radius: var(--radius-md);
    background: var(--danger-bg);
    color: var(--danger-fg);
  }
  .outsiders p {
    margin: 0 0 6px;
    overflow-wrap: anywhere;
  }
  .outsiders-acts {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }
</style>
