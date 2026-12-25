// **`@名前` で呼ぶ**（0.1.35・メンション）。
//
// 人数が多いと、誰に話しかけたのかが分からない。**呼ぶのは本文の中の `@名前` だけ** ——
// 届く先は変わらない（ルームの全員に見える）。呼ばれた人の行に印を付け、通知を鳴らす。
//
// 見分けの規則は `warifu-desk` の `宛てられたか` と同じにする（エージェントもそれで見分ける）。

/**
 * **呼ぶ印。**日本語入力では `@` が全角の `＠` で入るので、どちらも呼びとして読む
 * （`warifu-desk` の規則も同じ）。
 */
const 呼ぶ印 = ['@', '＠'];
const 呼ぶ印か = (c: string | undefined) => c !== undefined && 呼ぶ印.includes(c);

/**
 * **全員を呼ぶ印**（0.1.45）。`@all`（大文字小文字を問わない）と `@全員`。届く先は変わらない。
 * `warifu-desk` の `全員の呼び` と同じ。
 */
export const 全員の呼び = ['all', '全員'] as const;

/** 名前の後ろに続いていたら「別の名前」とみなす字。 */
const 続きの字 = /[A-Za-z0-9_]/;

/** 見る名前に揃える。**1 文字の名前は見ない**（当たりすぎる）。長い順に並べる。 */
function 揃える(名前たち: readonly string[]): string[] {
  const 並び = [
    ...new Set([...名前たち.map((n) => n.trim()).filter((n) => [...n].length >= 2), ...全員の呼び])
  ];
  return 並び.sort((a, b) => b.length - a.length);
}

/** 本文の `i` から `@名` が始まっていて、後ろが名前の続きでないか。 */
/**
 * その位置が `` ` `` で囲んだ所（コード）の中か。前の `` ` `` が奇数なら中（0.1.46）。
 * 説明の中で `` `@all` `` と書いただけで全員が呼ばれていた。`warifu-desk` の規則と同じ。
 */
function コードの中か(本文: string, i: number): boolean {
  let 数 = 0;
  for (let j = 0; j < i; j++) if (本文[j] === '`') 数++;
  return 数 % 2 === 1;
}

/**
 * **`@` の直前が `cc`（大文字小文字を問わない）で、その前が英数字でないか**（0.1.47・写し）。
 * `warifu-desk` の `写しの印か` と同じ。
 */
function 写しの印か(本文: string, i: number): boolean {
  if (i < 2 || 本文.slice(i - 2, i).toLowerCase() !== 'cc') return false;
  return i === 2 || !/[A-Za-z0-9]/.test(本文[i - 3]);
}

const 英字を小さく = (s: string) => s.replace(/[A-Z]/g, (c) => c.toLowerCase());

function ここで呼んでいるか(本文: string, i: number, 名: string, 名たち: readonly string[] = []): boolean {
  if (!呼ぶ印か(本文[i])) return false;
  if (コードの中か(本文, i)) return false;
  const 打った = 本文.slice(i + 1, i + 1 + 名.length);
  // `@ALL` も `@all` として読む（全員の呼びだけ。人の名前は打ったとおりに見る）
  // **英字の大文字・小文字は問わない**（11-12・`warifu-desk` と同じ）。ASCII だけを小さくする（字数が変わらない）
  const 当たる = 英字を小さく(打った) === 英字を小さく(名);
  if (!当たる) return false;
  const 次 = 本文[i + 1 + 名.length];
  if (次 !== undefined && 続きの字.test(次)) return false;
  return !別の機械の名が続くか(本文.slice(i + 1 + 名.length), 名, 名たち);
}

/**
 * **`@名（機械）` の機械が、名前たちのものでないか**（12-07・`warifu-desk` と同じ）。
 *
 * 同じ名札の席が 2 つの機械に居ると、`@見積くん（PC-A）` が PC-B の `見積くん` にも当たっていた。
 * 名の直後に `（…）` が続き、`名（…）` も括弧の中も名前たちに無ければ、別の機械の同じ名を呼んだものとみる。
 */
function 別の機械の名が続くか(後: string, 名: string, 名たち: readonly string[]): boolean {
  if (名たち.length === 0) return false;
  const m = /^[（(]([^（）()]+)[）)]/.exec(後);
  if (!m) return false;
  const 中 = m[1].trim();
  if (中 === '' || [...中].length > 32) return false;
  const 小 = (s: string) => 英字を小さく(s);
  const 候補 = [中, `${名}（${中}）`, `${名}(${中})`].map(小);
  return !名たち.some((n) => 候補.includes(小(n)));
}

/**
 * **呼べる名前に広げる。**エージェントの名札は `名前（場所）` の形なので、`名前` だけでも呼べる。
 * 人が打つのは短いほうである（`@連動` と打ち、`@連動（docs）` とは打たない）。
 */
export function 呼べる名に広げる(名前たち: readonly string[]): string[] {
  const 広げた: string[] = [];
  for (const 名 of 名前たち) {
    広げた.push(名);
    const 頭 = /^(.+?)（[^（）]+）$/.exec(名.trim())?.[1];
    if (頭) 広げた.push(頭);
    // **エージェントは名札で呼ばれる**（机が組む `{名札} のエージェント` の、名札だけ）
    const 札 = /^(.+?) のエージェント$/.exec((頭 ?? 名).trim())?.[1];
    if (札) 広げた.push(札);
    // **英数字の語で始まる名札は、その語（多くはフォルダ名）でも呼べる**（0.1.47）。
    // 席の口はフォルダ名でも起きるので、画面も同じに見分ける（`docs-site 担当AI` → `docs-site`）
    const 語 = /^([A-Za-z0-9][A-Za-z0-9._-]+) \S/.exec(名.trim())?.[1];
    if (語) 広げた.push(語);
    // **括弧の中（機械の名前・フォルダ名）でも呼べる**（11-12・機械ごとのメンション）
    for (const m of 名.matchAll(/（([^（）]+)）/g)) if (m[1].trim()) 広げた.push(m[1].trim());
  }
  return [...new Set(広げた)];
}

/** **エージェントを全部呼ぶ組**（0.1.67・用意しなくても在る組）。`warifu-desk` の `エージェントの呼び` と同じ。 */
export const エージェントの呼び = ['エージェント', 'agents'] as const;
/** **人を全部呼ぶ組**（0.1.67・用意しなくても在る組）。`warifu-desk` の `人の呼び` と同じ。 */
export const 人の呼び = ['人間', 'humans'] as const;

/** **部屋の組**（0.1.67・`@男子` のような組での呼び）。組の名前と、入れた呼び名。 */
export type 部屋の組 = { name: string; members: readonly string[] };

/**
 * **組で呼ばれうる名前**（0.1.67）。自分が入っている組の名前と、決まった組（人なら `@人間`、席なら `@エージェント`）。
 *
 * 組に入れた呼び名は、自分の名を `呼べる名に広げる` で広げたものと照らす（英字の大文字・小文字は問わない）。
 * 返した名前を自分の名に足して `宛てられたか` で照らせば、組での呼びも `@名前` と同じ規則で見分けられる。
 * `warifu-desk` の `組で呼ばれる名` と同じ規則。
 */
export function 組で呼ばれる名(
  自分の名: readonly string[],
  組たち: readonly 部屋の組[],
  エージェントか: boolean
): string[] {
  const 広げた = 呼べる名に広げる(自分の名).map((n) => 英字を小さく(n.trim()));
  const 入っている = 組たち
    .filter((g) => g.members.some((m) => 広げた.includes(英字を小さく(m.trim()))))
    .map((g) => g.name.trim())
    .filter((n) => n !== '');
  return [...new Set([...入っている, ...(エージェントか ? エージェントの呼び : 人の呼び)])];
}

/** **@ の候補に出す組の名**（0.1.67）。部屋の組と、決まった組（日本語の呼びだけ）。 */
export function 組の候補(組たち: readonly 部屋の組[]): string[] {
  return [...new Set([...組たち.map((g) => g.name), エージェントの呼び[0], 人の呼び[0]])];
}

/** 本文に `@名前` があるか（`cc@名前` の写しは数えない）。 */
export function 宛てられたか(本文: string, 名前たち: readonly string[]): boolean {
  return 宛ての名(本文, 名前たち).length > 0;
}

/** 本文に `cc@名前` で写しとして呼ばれ、宛て先には居ないか（0.1.47）。 */
export function 写しか(本文: string, 名前たち: readonly string[]): boolean {
  return !宛てられたか(本文, 名前たち) && 写しの名(本文, 名前たち).length > 0;
}

/** 本文で呼ばれている名前（出てきた順・重ねない）。`cc@` の写しは入れない。 */
export function 宛ての名(本文: string, 名前たち: readonly string[]): string[] {
  return 呼びを集める(本文, 名前たち, false);
}

/** 本文で `cc@` の写しとして呼ばれている名前（0.1.47）。宛て先にも居る名前は入れない（宛て先が勝つ）。 */
export function 写しの名(本文: string, 名前たち: readonly string[]): string[] {
  const 宛て = 宛ての名(本文, 名前たち);
  return 呼びを集める(本文, 名前たち, true).filter((n) => !宛て.includes(n));
}

function 呼びを集める(本文: string, 名前たち: readonly string[], 写し: boolean): string[] {
  const 名 = 揃える(名前たち);
  const 出た: string[] = [];
  for (const 片 of 本文を分ける(本文, 名)) {
    if (片.呼び && (片.写し === true) === 写し && !出た.includes(片.呼び)) 出た.push(片.呼び);
  }
  return 出た;
}

/** `から` 以降で、次に呼ぶ印がある位置。無ければ -1。 */
function 次の印(本文: string, から: number): number {
  for (let i = から; i < 本文.length; i++) if (呼ぶ印か(本文[i])) return i;
  return -1;
}

/** 本文のひと切れ。`呼び` があれば、その名前を呼んでいる `@名前` の切れ。`写し` なら `cc@名前`（`cc` も切れに入る）。 */
export type 切れ = { 文: string; 呼び?: string; 写し?: boolean };

/** 本文を、`@名前` とそれ以外に分ける（目立たせるため）。 */
export function 本文を分ける(本文: string, 名前たち: readonly string[]): 切れ[] {
  const 名 = 揃える(名前たち);
  const 切れたち: 切れ[] = [];
  let 頭 = 0;
  let i = 次の印(本文, 0);
  while (i !== -1 && 名.length > 0) {
    const 当たり = 名.find((n) => ここで呼んでいるか(本文, i, n, 名));
    if (当たり) {
      const 写し = 写しの印か(本文, i);
      const 始め = 写し ? i - 2 : i;
      if (始め > 頭) 切れたち.push({ 文: 本文.slice(頭, 始め) });
      切れたち.push(
        写し
          ? { 文: 本文.slice(始め, i + 1 + 当たり.length), 呼び: 当たり, 写し: true }
          : { 文: 本文.slice(i, i + 1 + 当たり.length), 呼び: 当たり }
      );
      頭 = i + 1 + 当たり.length;
      i = 次の印(本文, 頭);
    } else {
      i = 次の印(本文, i + 1);
    }
  }
  if (頭 < 本文.length) 切れたち.push({ 文: 本文.slice(頭) });
  return 切れたち;
}

/** 打ちかけの `@…`。`頭` は `@` の位置。 */
export type 打ちかけ = { 頭: number; 候補: string[] };

/** 候補を出す数。**多いと選べない** */
// **人数で切らない**（11-12）。6 で切っていて、大勢のルームで全員が候補に出ず、名前を当てずっぽうに打つしかなかった。
// 欄の中でスクロールさせる。上限は、名前の並びが異常に長いときの歯止めだけ
const 候補の数 = 200;

/**
 * **打っている所の `@…` に合う名前**を出す。無ければ `null`。
 *
 * `@` から打っている所までに空白が無いときだけ（`@` のあとに空白を打てば閉じる）。
 */
export function 候補を出す(
  下書き: string,
  位置: number,
  名前たち: readonly string[]
): 打ちかけ | null {
  const 前 = 下書き.slice(0, 位置);
  const 頭 = Math.max(前.lastIndexOf('@'), 前.lastIndexOf('＠'));
  if (頭 === -1) return null;
  // **語の途中の @ は呼びではない**（メールの番地など）。`cc@` は写しの呼び（0.1.47）
  if (頭 > 0 && !/\s/.test(前[頭 - 1]) && !写しの印か(前, 頭)) return null;
  const 打った = 前.slice(頭 + 1);
  if (/\s/.test(打った)) return null;
  const 小 = 打った.toLowerCase();
  const 候補 = 揃える(名前たち)
    .filter((n) => n.toLowerCase().startsWith(小) && n !== 打った)
    .sort((a, b) => a.localeCompare(b))
    .slice(0, 候補の数);
  return 候補.length > 0 ? { 頭, 候補 } : null;
}

/** 候補を選んで、`@名前 ` を入れる。新しい下書きと、打つ位置を返す。 */
export function 候補を入れる(
  下書き: string,
  位置: number,
  頭: number,
  名: string
): { 下書き: string; 位置: number } {
  const 後 = 下書き.slice(位置).replace(/^\S*/, '');
  // **空白を重ねない。**後ろが空白で始まるなら、その空白の後ろへ打つ
  const 入れる = /^\s/.test(後) ? `@${名}` : `@${名} `;
  const 新 = 下書き.slice(0, 頭) + 入れる + 後;
  return { 下書き: 新, 位置: /^\s/.test(後) ? 頭 + 入れる.length + 1 : 頭 + 入れる.length };
}

/**
 * **頭に並んだ `@名` を外す**（0.1.45）。呼んだ相手は吹き出しの上の宛ての行に出すので、本文で繰り返さない。
 *
 * 外すのは、本文の頭に**呼びだけが並んでいる**ときのその並び（`@Plan @連動 本文` → `本文`）。
 * 文の途中の呼び・知らない `@` は残す。呼びしか無い本文は空にしない（そのまま返す）。
 */
export function 頭の呼びを外す(本文: string, 名前たち: readonly string[]): string {
  let i = 0;
  let 外した = false;
  for (;;) {
    while (i < 本文.length && /\s/.test(本文[i])) i++;
    const 片 = 本文を分ける(本文.slice(i), 名前たち)[0];
    if (!片?.呼び) break;
    i += 片.文.length;
    外した = true;
  }
  if (!外した) return 本文;
  const 残り = 本文.slice(i).trimStart();
  return 残り === '' ? 本文 : 残り;
}

/**
 * **その部屋で呼べる名に当たらない呼び**（12-03）。出てきた順・重ねない。`warifu-desk` の `当たらない呼び` と同じ規則。
 *
 * 部屋に居ない名で `@` を打っても、何も言われずに流れ、誰も起きなかった。送った人が
 * 「相手が黙っている」と読み違えないよう、流したうえで知らせるのに使う。
 * `@all`・`@全員`・`@エージェント`・`@人間`（英語の呼びも）はいつも当たる。
 * 呼びでない `@` は拾わない：コードの中・語の途中（メールの番地など。`cc@` は写しの呼び）・1 字。
 */
export function 当たらない呼び(本文: string, 呼べる名: readonly string[]): string[] {
  const 名たち = [
    ...new Set(
      [...呼べる名に広げる(呼べる名), ...全員の呼び, ...エージェントの呼び, ...人の呼び]
        .map((n) => 英字を小さく(n.trim()))
        .filter((n) => [...n].length >= 2),
    ),
  ];
  const 出た: string[] = [];
  for (let i = 0; i < 本文.length; i++) {
    if (!呼ぶ印か(本文[i]) || コードの中か(本文, i) || 語の途中か(本文, i)) continue;
    const 後 = 本文.slice(i + 1);
    const 小さく = 英字を小さく(後);
    const 当たる = 名たち.some((n) => 小さく.startsWith(n) && !続きの字.test(小さく[n.length] ?? ''));
    if (当たる) continue;
    const 語 = 呼びの語(後);
    if ([...語].length >= 2 && !出た.includes(語)) 出た.push(語);
  }
  return 出た;
}

/** `@` の直前が語の続き（英数字・`._-/`）か。`cc@` は写しの呼びなので語の途中にしない。 */
function 語の途中か(本文: string, i: number): boolean {
  if (i === 0) return false;
  return /[A-Za-z0-9_.\-/]/.test(本文[i - 1]) && !写しの印か(本文, i);
}

/** `@` の後ろの、呼びとして打った語。空白・句読点・括弧で切り、末尾の `.` と `-` を落とす。 */
function 呼びの語(後: string): string {
  const 終わり = 後.search(/[\s、。，．,!?！？「」『』()（）:：;；<>[\]{}"'@＠`]/);
  return (終わり === -1 ? 後 : 後.slice(0, 終わり)).replace(/[.-]+$/, '');
}

/** 比べる形にそろえる：カタカナ→ひらがな・全角英数→半角・英字は小さく。 */
function そろえる(名: string): string[] {
  return [...名.trim()].map((c) => {
    const n = c.codePointAt(0) ?? 0;
    if (n >= 0x30a1 && n <= 0x30f6) return String.fromCodePoint(n - 0x60);
    if (n >= 0xff01 && n <= 0xff5e) return 英字を小さく(String.fromCodePoint(n - 0xfee0));
    return 英字を小さく(c);
  });
}

/** 2 つの字の並びの近さ（0〜1）。共通する字の並び（LCS）の長さ × 2 ÷ 両方の長さ。 */
function 似ている度合い(a: readonly string[], b: readonly string[]): number {
  if (a.length === 0 || b.length === 0) return 0;
  let 前 = new Array<number>(b.length + 1).fill(0);
  for (const x of a) {
    const 今 = new Array<number>(b.length + 1).fill(0);
    b.forEach((y, j) => {
      今[j + 1] = x === y ? 前[j] + 1 : Math.max(今[j], 前[j + 1]);
    });
    前 = 今;
  }
  return (前[b.length] * 2) / (a.length + b.length);
}

/**
 * **近い名**（12-03）。`呼び` に似た名を、似ている順に 3 つまで。1 字も重ならない名は出さない。
 * 名は `呼べる名に広げる` で広げた形とも比べ、いちばん近いもので並べる。`warifu-desk` の `近い名` と同じ。
 */
export function 近い名(呼び: string, 候補: readonly string[]): string[] {
  const 打った = そろえる(呼び);
  return [...new Set(候補)]
    .map((名) => ({
      名,
      点: Math.max(0, ...呼べる名に広げる([名]).map((形) => 似ている度合い(打った, そろえる(形)))),
    }))
    .filter((x) => x.点 > 0)
    .sort((a, b) => b.点 - a.点)
    .slice(0, 3)
    .map((x) => x.名);
}
