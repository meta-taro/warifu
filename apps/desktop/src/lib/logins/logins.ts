// **パスワード帳の、画面の判断**（0.1.69）。DOM を触らない。
//
// しまう形の決まりは本体（`warifu-logins` の `検める`）と同じ。ここは押す前に言うためのもの。
// パスワードは一覧に載らない。［写す］を押したときだけ本体から受け取り、写して 30 秒で消す。

import type { MessageKey } from '$lib/i18n/messages';
import type { ログイン, 渡す相手 } from '$lib/bridge';

/** 1 つの項目の長さ（UTF-16 の単位。JavaScript の length と同じ）。 */
export const 項目の上限 = 1200;
/** 写したパスワードを消すまでの秒。 */
export const 写しておく秒 = 30;
/** 伏せ字（長さを漏らさないよう、いつも同じ数）。 */
export const 伏せ字 = '••••••••';

export type 下書き = { title: string; username: string; password: string; url: string };

const 制御文字か = (s: string) => /[\u0000-\u001f\u007f]/.test(s);

/**
 * しまう形の決まりに合わない所（無ければ null）。返すのは文言の鍵。
 * `直す` なら、パスワードは空でよい（空なら今のまま）。
 */
export function 形を見る(d: 下書き, 直す = false): MessageKey | null {
  if (d.title.trim() === '') return 'logins.bad.title';
  if (!直す && d.password === '') return 'logins.bad.password';
  if ([d.title, d.username, d.url].some(制御文字か)) return 'logins.bad.line';
  if (d.password.length > 項目の上限) return 'logins.bad.long';
  // 名前・ID・URL は 1 つの項目（entry）に入る。本体と同じ形でまとめた長さで数える
  const 項目 = JSON.stringify({
    version: 1,
    id: '0000000000000000',
    title: d.title.trim(),
    username: d.username.trim(),
    url: d.url.trim(),
    note: '',
  });
  if (項目.length > 項目の上限) return 'logins.bad.long';
  return null;
}

/** 名前の順（大文字・小文字を分けない）。 */
export function 名前の順(並び: readonly ログイン[]): ログイン[] {
  return [...並び].sort((a, b) => a.title.localeCompare(b.title, undefined, { sensitivity: 'base' }));
}

/**
 * **渡す相手を 1 本の並びにする。**人（つながっている人が先）→ この PC のエージェント → ほかの PC のエージェント。
 * それぞれ名前の順。
 */
export function 相手を並べる(候補: readonly 渡す相手[]): 渡す相手[] {
  const 組 = (a: 渡す相手) => (a.種 === '人' ? (a.つながっている ? 0 : 1) : a.この機械 ? 2 : 3);
  return [...候補].sort((a, b) => 組(a) - 組(b) || a.名.localeCompare(b.名));
}

/** 相手を選んだときの同じさ（種・鍵・名）。 */
export function 同じ相手(a: 渡す相手 | null, b: 渡す相手): boolean {
  return a !== null && a.種 === b.種 && a.鍵 === b.鍵 && a.名 === b.名;
}

/** 渡したあとに出す 1 行の鍵。 */
export function 渡した文の鍵(相手: 渡す相手, 届いた: boolean): MessageKey {
  if (!届いた) return 'logins.give.queued';
  if (相手.種 === 'エージェント' && 相手.この機械) return 'logins.give.sentAgent';
  return 'logins.give.sent';
}

/** 記録の 1 行を文にする鍵（本体が書く「何」から）。 */
export function 記録の鍵(何: string): MessageKey {
  const 表: Record<string, MessageKey> = {
    しまった: 'logins.log.saved',
    直した: 'logins.log.edited',
    写した: 'logins.log.copied',
    渡した: 'logins.log.gave',
    受け取った: 'logins.log.accepted',
    受け取られた: 'logins.log.wasAccepted',
    受け取られなかった: 'logins.log.wasDeclined',
    聞かずに渡した: 'logins.log.gaveNoAsk',
    断った: 'logins.log.refused',
    聞かずに渡すにした: 'logins.log.noAskOn',
    聞かずに渡すをやめた: 'logins.log.noAskOff',
  };
  return 表[何] ?? 'logins.log.other';
}

/** 「毎回聞かずに渡す」を選べるエージェント（この PC のエージェントと、もう入れてあるもの・重ねない）。 */
export function 聞かないの候補(この機械のエージェント: readonly string[], l: ログイン): string[] {
  return [...new Set([...この機械のエージェント, ...l.聞かない, ...l.宛て])].sort((a, b) => a.localeCompare(b));
}

/** 写す口（試験では手元の箱に替える）。 */
export interface 写す口 {
  書く(字: string): Promise<void>;
  /** 読めないことがある（WebView が許さない）。そのときは null。 */
  読む(): Promise<string | null>;
}

/**
 * **パスワードを写し、`秒` たったら消す。**消すのは、そのとき写しの中身がまだそのパスワードのときだけ
 * （人がそのあとほかのものを写していたら触らない）。読めない WebView では、確かめずに消す。
 * 返りは「消すのをやめる」口。
 */
export async function 写して消す(
  口: 写す口,
  字: string,
  秒: number = 写しておく秒,
  あとで: (f: () => void, ms: number) => unknown = setTimeout,
): Promise<() => void> {
  await 口.書く(字);
  let やめた = false;
  あとで(() => {
    if (やめた) return;
    void (async () => {
      const 今 = await 口.読む().catch(() => null);
      if (今 === null || 今 === 字) await 口.書く('').catch(() => {});
    })();
  }, 秒 * 1000);
  return () => {
    やめた = true;
  };
}
