// **会話を絞る・まとめる**（0.1.64）。
//
// エージェントに慣れていない人ほど、流れる発言の中から自分に関係するものを探せず、
// 割符の画面を開かなくなる。開けばすぐ分かるように、画面の上で 3 つの見方を選べるようにする。
//
// - **自分宛てだけ**：自分を `@` で呼んだ発言・`@all`・自分の発言への返信だけを残す
// - **スレッド**：返信でつながった発言を 1 つの塊にし、最初は最新の 1 件だけを見せる
// - **タグ**：席の名札から製品のタグを付け、押した製品の発言だけを残す（人が足し外しもできる）
//
// ここは判断だけを持つ（DOM を触らない）。行は会話の何番目か（添字）で返す。

import type { 会話行 } from '$lib/meeting/announce';
import { 全員の呼び, 宛ての名, 宛てられたか } from './mention';
import { エージェントの札 } from './name';

/** 自分を呼ぶ名に `@all` / `@全員` を足す（全員を呼んだ発言は自分宛てでもある）。 */
function 自分と全員(自分の名: readonly string[]): string[] {
  return [...自分の名, ...全員の呼び];
}

/**
 * **自分宛ての発言か。**自分を `@` で呼んだ・`@all`・自分の発言への返信のどれか。
 * 自分の発言と知らせは入れない（自分に宛てたものではない）。
 */
export function 自分宛てか(
  行: 会話行,
  自分の名: readonly string[],
  自分の印: ReadonlySet<string>,
): boolean {
  if (行.mine || 行.system) return false;
  if (宛てられたか(行.body, 自分と全員(自分の名))) return true;
  return 行.返信先 !== undefined && 自分の印.has(行.返信先);
}

/** 自分が出した発言の印（返信を見分けるのに使う）。 */
export function 自分の発言の印(会話: readonly 会話行[]): Set<string> {
  const 印 = new Set<string>();
  for (const 行 of 会話) if (行.mine && 行.印) 印.add(行.印);
  return 印;
}

/** 自分宛ての発言の数。 */
export function 自分宛ての数(会話: readonly 会話行[], 自分の名: readonly string[]): number {
  const 印 = 自分の発言の印(会話);
  return 会話.filter((行) => 自分宛てか(行, 自分の名, 印)).length;
}

/**
 * **名札から製品のタグを取る。**席の名札は起動したフォルダ（多くはリポの名前）から付くので、
 * それを製品の名として使う。
 *
 * - `dbboard（mac mini）` → `dbboard`（括弧の中は機械の名前）
 * - `git-qa のエージェント` → `git-qa`
 * - `docs-site 担当AI` → `docs-site`（英数字の語で始まるなら、その語）
 */
export function 製品のタグ(札: string): string | null {
  let 名 = 札.trim().replace(/（[^（）]*）$/, '').trim();
  名 = 名.replace(/ のエージェント$/, '').trim();
  const 語 = /^([A-Za-z0-9][A-Za-z0-9._-]*)(?:\s|$)/.exec(名)?.[1];
  if (語) return 語;
  return 名 === '' ? null : 名;
}

/** 行を話したエージェントの名札（相手の機械のも、この機械のも）。人の行なら `undefined`。 */
function 話したエージェントの札(行: 会話行): string | undefined {
  const 種 = 行.顔の種;
  if (種?.startsWith('desk:')) return 種.slice('desk:'.length) || undefined;
  return エージェントの札(行);
}

/**
 * **行に自動で付くタグ。**話したエージェントの製品と、本文で `@` で呼んだエージェントの製品。
 * `呼べる札` は、このルームで話したエージェントの名札（呼んだ名を製品へ引くのに使う）。
 */
export function 行の自動タグ(行: 会話行, 呼べる札: readonly string[]): string[] {
  if (行.system) return [];
  const タグ = new Set<string>();
  const 札 = 話したエージェントの札(行);
  const 自分の = 札 ? 製品のタグ(札) : null;
  if (自分の) タグ.add(自分の);
  const 呼び名 = 呼べる札.flatMap((s) => {
    const 製品 = 製品のタグ(s);
    return 製品 ? [s, 製品] : [s];
  });
  for (const 呼んだ of 宛ての名(行.body, 呼び名)) {
    // `@all` は全員を呼んだだけで、製品ではない
    if ((全員の呼び as readonly string[]).includes(呼んだ.toLowerCase())) continue;
    const 製品 = 製品のタグ(呼んだ);
    if (製品) タグ.add(製品);
  }
  return [...タグ];
}

/** 人が手で足し外ししたタグ（行の印 → 足したタグ・外したタグ）。 */
export type 手のタグ = Readonly<Record<string, { 足す: readonly string[]; 外す: readonly string[] }>>;

/** 行のタグ（自動 ＋ 人が足した分 − 人が外した分）。 */
export function 行のタグ(行: 会話行, 呼べる札: readonly string[], 手: 手のタグ): string[] {
  const 手の分 = 行.印 ? 手[行.印] : undefined;
  const タグ = new Set(行の自動タグ(行, 呼べる札));
  for (const t of 手の分?.足す ?? []) タグ.add(t);
  for (const t of 手の分?.外す ?? []) タグ.delete(t);
  return [...タグ];
}

/** タグを付ける・外す（元は壊さない）。自動で付いたタグを外すときは「外す」に入れる。 */
export function タグを替える(手: 手のタグ, 印: string, タグ: string, 付ける: boolean): 手のタグ {
  const 前 = 手[印] ?? { 足す: [], 外す: [] };
  const 足す = new Set(前.足す);
  const 外す = new Set(前.外す);
  if (付ける) {
    外す.delete(タグ);
    足す.add(タグ);
  } else {
    足す.delete(タグ);
    外す.add(タグ);
  }
  return { ...手, [印]: { 足す: [...足す], 外す: [...外す] } };
}

/** タグの名を整える（前後の空白と頭の `#` を落とす）。空なら `null`。 */
export function タグの名を整える(打った: string): string | null {
  const 名 = 打った.trim().replace(/^#+/, '').trim();
  return 名 === '' || 名.length > 40 ? null : 名;
}

/**
 * **スレッド**：返信でつながった行を、いちばん上の発言（根）の印でまとめる。
 * 返す `根` は行の添字 → 根の印。返信の無い・返信されていない行は入らない。
 * 元の発言が会話に無い返信は、返信先の印を根にする（同じ発言への返信どうしはまとまる）。
 */
export function スレッドを組む(会話: readonly 会話行[]): Map<number, string> {
  const 印の行 = new Map<string, 会話行>();
  for (const 行 of 会話) if (行.印) 印の行.set(行.印, 行);
  const 根を引く = (行: 会話行): string | undefined => {
    let 今 = 行;
    const 通った = new Set<string>();
    while (今.返信先 !== undefined) {
      if (通った.has(今.返信先)) break; // 輪になっていたら止める（壊れた記録でも固まらない）
      通った.add(今.返信先);
      const 元 = 印の行.get(今.返信先);
      if (!元) return 今.返信先;
      今 = 元;
    }
    return 今.印;
  };
  const 返信のある根 = new Set<string>();
  for (const 行 of 会話) {
    if (行.返信先 === undefined) continue;
    const 根 = 根を引く(行);
    if (根) 返信のある根.add(根);
  }
  const 根: Map<number, string> = new Map();
  会話.forEach((行, i) => {
    const r = 行.返信先 !== undefined ? 根を引く(行) : 行.印;
    if (r && 返信のある根.has(r)) 根.set(i, r);
  });
  return 根;
}

/** 描く 1 つ分。`塊` はスレッドの行（添字・古い順）、`閉じた` なら最新の 1 件だけを見せる。 */
export type 並び = { 添字: number; 塊?: { 根: string; 行: number[]; 閉じた: boolean } };

/**
 * **描く並び。**絞りを当て、スレッドは最新の行の位置に 1 つの塊として置く。
 *
 * - `残す(i)` が偽の行は出さない（自分宛て・タグの絞り）。スレッドは、塊の中に 1 行でも残る行があれば塊ごと出す
 *   （返信だけ出して元の発言が分からないと、何への返事か読めない）
 * - 開いた塊は、塊の中の行をすべて古い順に出す。閉じた塊は最新の 1 件だけ
 */
export function 並べる(
  会話: readonly 会話行[],
  残す: (i: number) => boolean,
  開いた塊: ReadonlySet<string>,
): 並び[] {
  const 根 = スレッドを組む(会話);
  const 塊の行 = new Map<string, number[]>();
  for (const [i, r] of [...根.entries()].sort((a, b) => a[0] - b[0])) {
    const 行たち = 塊の行.get(r) ?? [];
    行たち.push(i);
    塊の行.set(r, 行たち);
  }
  const 出す: 並び[] = [];
  会話.forEach((_, i) => {
    const r = 根.get(i);
    if (r === undefined) {
      if (残す(i)) 出す.push({ 添字: i });
      return;
    }
    const 行たち = 塊の行.get(r) ?? [i];
    // 塊は最新の行の位置にだけ置く
    if (行たち[行たち.length - 1] !== i) return;
    if (!行たち.some(残す)) return;
    出す.push({ 添字: i, 塊: { 根: r, 行: 行たち, 閉じた: !開いた塊.has(r) } });
  });
  return 出す;
}

/** 文字の大きさの段（画面の上で選ぶ）。 */
export const 文字の段 = ['小', '中', '大', '特大'] as const;
export type 文字の大きさ = (typeof 文字の段)[number];

/** 段ごとの本文の大きさ（px）。 */
export const 文字の画素: Readonly<Record<文字の大きさ, number>> = { 小: 13, 中: 15, 大: 18, 特大: 22 };

/** 覚えていた値を読む。知らない値なら「中」。 */
export function 文字の大きさを読む(値: string | null | undefined): 文字の大きさ {
  return (文字の段 as readonly string[]).includes(値 ?? '') ? (値 as 文字の大きさ) : '中';
}
