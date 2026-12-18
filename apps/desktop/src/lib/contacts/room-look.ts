// ルームごとの印（アイコンと色・0.1.69、番号・0.1.76）。左の一覧で、ルームを見分けやすくする。
//
// **0.1.76 から、印は居る人みんなで持つ**（主催が配る・ルームの名前と同じ）。人どうしで「青の 3 番」と指せる。
// 0.1.69 の印はこの PC の画面だけ（`localStorage`）だった。選んだものを黙って捨てないように、
// みんなの印が無い所だけ、この PC の印で埋める（[`重ねる`]）。メニューで選び直すと、みんなの印になる。
// 読めない・書けない環境では、元の形で出す（壊れない）。
//
// **選んでいないルームにも、ひとりでに印を付ける**（0.1.76）。ルームが多いと、どれも同じ吹き出しで
// 見分けられなかった。ルームの id から、いつも同じアイコンと色を決める。色だけで見分けさせない
// （色の見え方は人による）ので、アイコンも散らす。人が選んだ方が勝つ。

import type { IconName } from '$lib/ui/Icon.svelte';

/** 選べるアイコン。先頭が元の形（吹き出し）。 */
export const 選べるアイコン: readonly IconName[] = [
  'chat',
  'folder',
  'people',
  'star',
  'flag',
  'book',
  'calendar',
  'mail',
  'key',
  'desk',
  'camera',
  'image',
];

/** 選べる色。値は CSS の色のトークン（明るい画面・暗い画面の両方で定義がある）。 */
export const 選べる色 = {
  brown: 'var(--accent)',
  green: 'var(--success-fg)',
  yellow: 'var(--warning-fg)',
  red: 'var(--danger-fg)',
  blue: 'var(--info-fg)',
  gray: 'var(--text-tertiary)',
} as const;

export type 色の名 = keyof typeof 選べる色;

/** 人が「色なし」を選んだ印（ひとりでにの色に戻さないため、持つ）。 */
export type 色の選び = 色の名 | 'none';

export interface ルームの印 {
  アイコン?: IconName;
  色?: 色の選び;
  /** 番号（0.1.76・みんなの印だけ）。「3」「A」のような、口で呼べる短いもの。 */
  番号?: string;
}

/** 画面に出す印。アイコンと色は必ず決まっている。 */
export interface 見える形 {
  アイコン: IconName;
  色: 色の選び;
  番号?: string;
}

/** 番号の長さ（文字）。Rust の `ROOM_LOOK_NUMBER_MAX` と同じ。 */
export const 番号の長さ = 4;

/** 本体とやり取りする形（空は「決めていない」）。 */
export interface 印の行 {
  icon: string;
  color: string;
  number: string;
}

/** 届いた印を読む。知らない名は捨てる。何も決めていなければ `undefined`。 */
export function 届いた印を読む(行: 印の行): ルームの印 | undefined {
  const 印: ルームの印 = {};
  if ((選べるアイコン as readonly string[]).includes(行.icon)) 印.アイコン = 行.icon as IconName;
  if (行.color === 'none' || 行.color in 選べる色) 印.色 = 行.color as 色の選び;
  const 番号 = 行.number.trim().slice(0, 番号の長さ);
  if (番号) 印.番号 = 番号;
  return 印.アイコン || 印.色 || 印.番号 ? 印 : undefined;
}

/** 本体へ送る形にする。 */
export function 送る形(印: ルームの印): 印の行 {
  return { icon: 印.アイコン ?? '', color: 印.色 ?? '', number: 印.番号 ?? '' };
}

/** **みんなの印に、この PC だけの印（0.1.69）を重ねる。**みんなの印が勝ち、無い所だけ手元で埋める。 */
export function 重ねる(みんな: 印たち, 手元: 印たち): 印たち {
  const 出 = { ...手元 } as Record<string, ルームの印>;
  for (const [id, 印] of Object.entries(みんな)) 出[id] = { ...手元[id], ...印 };
  return 出;
}

/** 色の選びを CSS の色にする。「色なし」なら空（地の文字の色のまま）。 */
export function 色の値(色: 色の選び): string {
  return 色 === 'none' ? '' : 選べる色[色];
}

/** id から 32 ビットの数を作る（FNV-1a）。同じ id はいつも同じ数。 */
function 数にする(id: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < id.length; i++) {
    h ^= id.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}

const 色の並び = Object.keys(選べる色) as 色の名[];

/** **選んでいないルームの印**（0.1.76）。id から、いつも同じアイコンと色を決める。 */
export function ひとりでに(id: string): 見える形 {
  const h = 数にする(id);
  return {
    アイコン: 選べるアイコン[h % 選べるアイコン.length],
    色: 色の並び[Math.floor(h / 選べるアイコン.length) % 色の並び.length],
  };
}

/** 画面に出す印。人が選んだ方を先に、選んでいない方はひとりでにの印で埋める。 */
export function 見える印(印たち: 印たち, id: string): 見える形 {
  const 元 = ひとりでに(id);
  const 選んだ = 印たち[id];
  const 形: 見える形 = { アイコン: 選んだ?.アイコン ?? 元.アイコン, 色: 選んだ?.色 ?? 元.色 };
  if (選んだ?.番号) 形.番号 = 選んだ.番号;
  return 形;
}

export type 印たち = Readonly<Record<string, ルームの印>>;

export const 覚える鍵 = 'warifu-room-look';

/** 覚えた形を読む。知らない値は捨てる（古い・壊れた値で画面を壊さない）。 */
export function 読み取る(値: string | null | undefined): 印たち {
  if (!値) return {};
  let 生: unknown;
  try {
    生 = JSON.parse(値);
  } catch {
    // 壊れた値は、無かったことにする（印が消えるだけ）
    return {};
  }
  if (!生 || typeof 生 !== 'object') return {};
  const 出 = {} as Record<string, ルームの印>;
  for (const [id, v] of Object.entries(生 as Record<string, unknown>)) {
    if (!v || typeof v !== 'object') continue;
    const { アイコン, 色 } = v as Record<string, unknown>;
    const 印: ルームの印 = {};
    if (typeof アイコン === 'string' && (選べるアイコン as readonly string[]).includes(アイコン)) {
      印.アイコン = アイコン as IconName;
    }
    if (typeof 色 === 'string' && (色 === 'none' || 色 in 選べる色)) 印.色 = 色 as 色の選び;
    if (印.アイコン || 印.色) 出[id] = 印;
  }
  return 出;
}

/** 1 つのルームの印を変える。空になったら外す（ひとりでにの印に戻る）。 */
export function 変える(印たち: 印たち, id: string, 変え: ルームの印 | null): 印たち {
  const 次 = { ...印たち };
  const 合わせた = 変え === null ? {} : { ...次[id], ...変え };
  if (合わせた.アイコン || 合わせた.色) 次[id] = 合わせた;
  else delete 次[id];
  return 次;
}

export function 覚えを読む(): 印たち {
  try {
    return 読み取る(localStorage.getItem(覚える鍵));
  } catch {
    // 覚える所が無い環境。印なしで出す
    return {};
  }
}

export function 覚える(印たち: 印たち): void {
  try {
    localStorage.setItem(覚える鍵, JSON.stringify(印たち));
  } catch {
    // 書けない環境。その窓の間だけ効く
  }
}
