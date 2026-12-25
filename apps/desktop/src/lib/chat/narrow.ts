// **会話を絞る・まとめる**（0.1.64）。
//
// エージェントに慣れていない人ほど、流れる発言の中から自分に関係するものを探せず、
// 割符の画面を開かなくなる。開けばすぐ分かるように、画面の上で見方を選べるようにする。
//
// - **自分宛てだけ**：自分を `@` で呼んだ発言・`@all`・自分の発言への返信だけを残す
// - **タグ**：席の名札から製品のタグを付け、押した製品の発言だけを残す。本文の `#語` もタグにする（0.1.67）
// - **文字の大きさ**：本文だけを 4 段から選ぶ（中は 0.1.63 と同じ大きさ）
//
// 発言は届いた順のまま、元の位置から動かさない（0.1.64 で返信を塊にまとめて動かしたら、読みにくくなった）
//
// ここは判断だけを持つ（DOM を触らない）。行は会話の何番目か（添字）で返す。

import type { 会話行 } from '$lib/meeting/announce';
import { 全員の呼び, 宛ての名, 宛てられたか } from './mention';
import { エージェントの札 } from './name';
import { 本文のタグ } from './hashtag';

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
 * - `みどりの相談役` → なし（英数字の語で始まらない名札は製品ではない）
 */
export function 製品のタグ(札: string): string | null {
  let 名 = 札.trim().replace(/（[^（）]*）$/, '').trim();
  名 = 名.replace(/ のエージェント$/, '').trim();
  // **製品はリポの名（英数字の語）だけ。**日本語の名札（人の名・役目）までタグにすると、
  // 席の多い部屋で 30 近く並んで、絞る役に立たなかった（0.1.65）
  return /^([A-Za-z0-9][A-Za-z0-9._-]*)(?:\s|$)/.exec(名)?.[1] ?? null;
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
  // **本文の `#語`**（0.1.67・`./hashtag`）。書く側が決めた話の札（`#朝の統計` など）。製品の後に並べる
  for (const 語 of 本文のタグ(行.body)) タグ.add(語);
  return [...タグ];
}

/** 絞り方（画面の上で選んだもの）。 */
export interface 絞り方 {
  /** 選んだタグ。選んでいなければ `null`。 */
  タグ: string | null;
  /** ［自分宛て］を押しているか。 */
  自分宛てだけ: boolean;
  /** 自分を呼ぶ名。 */
  自分の名: readonly string[];
  /** このルームで話したエージェントの名札（`行の自動タグ` と同じ）。 */
  札: readonly string[];
}

/**
 * **絞りに合う行の番目**（会話の何番目か・届いた順）。絞っていなければ `null`。
 *
 * **会話ぜんぶから探す**（0.1.67）。描く範囲（新しい 300 行）だけを見ていたので、
 * 朝の発言は夕方には範囲の外に出て、タグで絞っても出てこなかった。描くのは合う行だけなので重くならない。
 */
export function 絞りに合う行(会話: readonly 会話行[], 絞り: 絞り方): number[] | null {
  if (絞り.タグ === null && !絞り.自分宛てだけ) return null;
  const 印 = 絞り.自分宛てだけ ? 自分の発言の印(会話) : new Set<string>();
  const 出: number[] = [];
  会話.forEach((行, i) => {
    if (絞り.自分宛てだけ && !自分宛てか(行, 絞り.自分の名, 印)) return;
    if (絞り.タグ !== null && !行の自動タグ(行, 絞り.札).includes(絞り.タグ)) return;
    出.push(i);
  });
  return 出;
}

/** **会話ぜんぶのタグ**を、多い順（同じ数なら名前順）に並べる（0.1.67・描く範囲の外も数える）。 */
export function タグを数える(会話: readonly 会話行[], 札: readonly string[]): string[] {
  const 数 = new Map<string, number>();
  for (const 行 of 会話) for (const tg of 行の自動タグ(行, 札)) 数.set(tg, (数.get(tg) ?? 0) + 1);
  return [...数.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([tg]) => tg);
}

/** 文字の大きさの段（画面の上で選ぶ）。 */
export const 文字の段 = ['小', '中', '大', '特大'] as const;
export type 文字の大きさ = (typeof 文字の段)[number];

/** 段ごとの本文の大きさ（px）。 */
export const 文字の画素: Readonly<Record<文字の大きさ, number>> = { 小: 12, 中: 13, 大: 16, 特大: 20 };

/** 覚えていた値を読む。知らない値なら「中」。 */
export function 文字の大きさを読む(値: string | null | undefined): 文字の大きさ {
  return (文字の段 as readonly string[]).includes(値 ?? '') ? (値 as 文字の大きさ) : '中';
}
