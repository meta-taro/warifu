// **発言への反応**（0.1.63）。
//
// 決まった組から選ぶ（自由な絵文字にしない）—— 人とエージェントが同じものを見て、
// エージェントが読めるように。組は本体（Rust・`warifu_desk::反応の組`）と同じ並び。
// 網に載るのは種の id だけで、言い方は画面が訳して出す（`chat.react.<id>`）。
//
// 1 人 1 発言 1 種類につき 1 つ。誰かは「鍵:札」で見分ける（同じ機械の人と席は別の人）。
// 時刻の前後（直接と主催ごしの 2 本の道）は本体が見て、変わったときだけ画面へ渡す。

import type { 会話行 } from '$lib/meeting/announce';
import type { ルームの会話 } from './rooms';

/** 反応の組（画面に出す順）。 */
export const 反応の組 = ['thanks', 'ok', 'okay', 'will_check', 'on_it', 'done', 'wait'] as const;

/** 反応の種。 */
export type 反応の種 = (typeof 反応の組)[number];

/** 知っている種か。**知らない種（新しい版）は出さない。** */
export function 知っている反応か(種: string): 種 is 反応の種 {
  return (反応の組 as readonly string[]).includes(種);
}

/** 行に付いた 1 つの反応。 */
export type 付いた反応 = {
  種: string;
  /** 見せる名（本体が付けた名）。 */
  誰: string;
  /** 誰かを見分ける印（`鍵:札`）。 */
  鍵: string;
  /** この機械の人が付けたか（押すと外せる）。 */
  自分: boolean;
};

/** 本体から届いた、反応の変わり目。 */
export type 反応の知らせ = 付いた反応 & { 付ける: boolean };

/**
 * **反応を当てる。**その部屋の、印の合う行すべてに（同じ文を 2 回言うと印も同じになる）。
 * 知らない部屋・知らない種なら、会話をそのまま返す。
 */
export function 反応を当てる(会話: ルームの会話, 部屋: string, 印: string, 知: 反応の知らせ): ルームの会話 {
  const 行たち = 会話[部屋];
  if (!行たち || !知っている反応か(知.種)) return 会話;
  if (!行たち.some((行) => 行.印 === 印)) return 会話;
  const { 付ける, ...一つ } = 知;
  return {
    ...会話,
    [部屋]: 行たち.map((行) => {
      if (行.印 !== 印) return 行;
      const ほか = (行.反応 ?? []).filter((r) => !(r.鍵 === 一つ.鍵 && r.種 === 一つ.種));
      const 次 = 付ける ? [...ほか, 一つ] : ほか;
      if (次.length === 0) {
        const { 反応: _外す, ...残り } = 行;
        return 残り;
      }
      return { ...行, 反応: 次 };
    }),
  };
}

/** 吹き出しの下に出す 1 つの札。 */
export type 反応の札 = { 種: 反応の種; 数: number; 誰たち: string[]; 自分が付けた: boolean };

/** **行の反応を、組の順に種ごとにまとめる。**知らない種は出さない。 */
export function 反応をまとめる(行: 会話行): 反応の札[] {
  const 付いた = 行.反応 ?? [];
  return 反応の組.flatMap((種) => {
    const その種 = 付いた.filter((r) => r.種 === 種);
    if (その種.length === 0) return [];
    return [{ 種, 数: その種.length, 誰たち: その種.map((r) => r.誰), 自分が付けた: その種.some((r) => r.自分) }];
  });
}
