// ルームごとの印（アイコンと色・0.1.69）。左の一覧で、ルームを見分けやすくする。
//
// **この PC の画面だけで持つ**（`localStorage`）。相手の画面には出ない。
// 読めない・書けない環境では、印の無い元の形で出す（壊れない）。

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

export interface ルームの印 {
  アイコン?: IconName;
  色?: 色の名;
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
    if (typeof 色 === 'string' && 色 in 選べる色) 印.色 = 色 as 色の名;
    if (印.アイコン || 印.色) 出[id] = 印;
  }
  return 出;
}

/** 1 つのルームの印を変える。空になったら外す（元の形に戻る）。 */
export function 変える(印たち: 印たち, id: string, 変え: ルームの印 | null): 印たち {
  const 次 = { ...印たち };
  const 合わせた = 変え === null ? {} : { ...次[id], ...変え };
  if (合わせた.アイコン === 'chat') delete 合わせた.アイコン;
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
