// **リンクの札**（0.1.75）。発言に書いた URL の先の、題・説明・サイト名・小さな絵。
//
// 作るのは送った機械（本体・`link_card.rs`）。受けた機械は URL の先へ行かず、届いた札を行に当てるだけ。
// 札が行より先に着くこともあるので、当たらなかった札は少しあとにもう一度当てる（画面の側）。

import type { 会話行 } from '$lib/meeting/announce';
import type { ルームの会話 } from './rooms';

/** 行に付けて残す札。 */
export type リンクの札 = {
  url: string;
  題: string;
  説明: string;
  サイト: string;
  /** `data:image/…` の URL。無ければ絵なし。 */
  絵?: string;
};

/** 本体から届く形（`link_card::画面の札`）。 */
export type 届いた札 = {
  room: string;
  mark: string;
  url: string;
  title: string;
  desc: string;
  site: string;
  image: string | null;
};

/** 届いた形を、行に付ける形にする。**絵は `data:image/` だけ**通す。 */
export function 札の形(届: 届いた札): リンクの札 {
  const 絵 = typeof 届.image === 'string' && 届.image.startsWith('data:image/') ? 届.image : undefined;
  return { url: 届.url, 題: 届.title, 説明: 届.desc, サイト: 届.site, ...(絵 ? { 絵 } : {}) };
}

/**
 * **札を当てる。**その部屋の、印の合う行のうち、**本文にその URL を書いている行だけ**に付ける
 * （ほかの人の行へ札を付けさせない）。当たった行が無ければ、会話をそのまま返す。
 */
export function 札を当てる(会話: ルームの会話, 部屋: string, 印: string, 札: リンクの札): ルームの会話 {
  const 行たち = 会話[部屋];
  const 当たる = (行: 会話行) => 行.印 === 印 && 行.body.includes(札.url);
  if (!行たち || !行たち.some(当たる)) return 会話;
  return { ...会話, [部屋]: 行たち.map((行) => (当たる(行) ? { ...行, リンク: 札 } : 行)) };
}

/** 当たる行があるか（無ければ、あとでもう一度当てる）。 */
export function 当たる行があるか(会話: ルームの会話, 部屋: string, 印: string, url: string): boolean {
  return (会話[部屋] ?? []).some((行) => 行.印 === 印 && 行.body.includes(url));
}

/** 札に出すサイト名。無ければ URL の名前（`example.com`）。 */
export function サイトの名(札: リンクの札): string {
  if (札.サイト.trim() !== '') return 札.サイト;
  try {
    return new URL(札.url).host;
  } catch {
    return 札.url;
  }
}
