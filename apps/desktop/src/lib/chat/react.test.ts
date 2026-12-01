import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { 会話行 } from '$lib/meeting/announce';
import { 反応の組, 反応を当てる, 反応をまとめる, 知っている反応か } from './react';
import type { ルームの会話 } from './rooms';

const 行 = (印: string, 追加: Partial<会話行> = {}): 会話行 => ({ who: 'A', body: '写真を送ります', mine: false, 印, ...追加 });

describe('反応の組', () => {
  it('7 つで、本体（Rust）の組と同じ並び', () => {
    expect(反応の組).toEqual(['thanks', 'ok', 'okay', 'will_check', 'on_it', 'done', 'wait']);
    // **組は 2 か所にある**（画面と本体）。片方だけ足すと、もう片方が「知らない種」で捨てる
    const 本体 = readFileSync(new URL('../../../../../crates/warifu-desk/src/react.rs', import.meta.url), 'utf-8');
    const 本体の組 = [...本体.matchAll(/^\s+\("([a-z_]+)", "/gm)].map((m) => m[1]);
    expect(本体の組).toEqual([...反応の組]);
    expect(知っている反応か('ok')).toBe(true);
    expect(知っている反応か('brand_new')).toBe(false);
  });
});

describe('反応を当てる', () => {
  const 会話: ルームの会話 = { R: [行('x'), 行('y'), 行('x', { body: '同じ印の 2 行目' })] };

  it('付けると、その部屋の印の合う行に足し、別の行には足さない', () => {
    const 次 = 反応を当てる(会話, 'R', 'x', { 種: 'ok', 誰: 'B', 鍵: 'KB:', 付ける: true, 自分: false });
    expect(次.R[0].反応).toEqual([{ 種: 'ok', 誰: 'B', 鍵: 'KB:', 自分: false }]);
    expect(次.R[2].反応).toHaveLength(1);
    expect(次.R[1].反応).toBeUndefined();
  });

  it('同じ人・同じ種は 1 つだけ。外すとその人の分だけ消える', () => {
    let 次 = 反応を当てる(会話, 'R', 'x', { 種: 'ok', 誰: 'B', 鍵: 'KB:', 付ける: true, 自分: false });
    次 = 反応を当てる(次, 'R', 'x', { 種: 'ok', 誰: 'B', 鍵: 'KB:', 付ける: true, 自分: false });
    次 = 反応を当てる(次, 'R', 'x', { 種: 'ok', 誰: 'C', 鍵: 'KC:席', 付ける: true, 自分: false });
    expect(次.R[0].反応).toHaveLength(2);
    次 = 反応を当てる(次, 'R', 'x', { 種: 'ok', 誰: 'B', 鍵: 'KB:', 付ける: false, 自分: false });
    expect(次.R[0].反応).toEqual([{ 種: 'ok', 誰: 'C', 鍵: 'KC:席', 自分: false }]);
  });

  it('知らない部屋・知らない種は、会話をそのまま返す', () => {
    expect(反応を当てる(会話, 'Z', 'x', { 種: 'ok', 誰: 'B', 鍵: 'KB:', 付ける: true, 自分: false })).toBe(会話);
    expect(反応を当てる(会話, 'R', 'x', { 種: 'brand_new', 誰: 'B', 鍵: 'KB:', 付ける: true, 自分: false })).toBe(会話);
  });
});

describe('反応をまとめる', () => {
  it('組の順に、種ごとの数と名前と、自分が付けたかを出す', () => {
    const l = 行('x', {
      反応: [
        { 種: 'ok', 誰: 'B', 鍵: 'KB:', 自分: false },
        { 種: 'thanks', 誰: '自分', 鍵: 'KM:', 自分: true },
        { 種: 'ok', 誰: '自分', 鍵: 'KM:', 自分: true },
        { 種: 'brand_new', 誰: 'D', 鍵: 'KD:', 自分: false },
      ],
    });
    expect(反応をまとめる(l)).toEqual([
      { 種: 'thanks', 数: 1, 誰たち: ['自分'], 自分が付けた: true },
      { 種: 'ok', 数: 2, 誰たち: ['B', '自分'], 自分が付けた: true },
    ]);
  });

  it('反応の無い行は空', () => {
    expect(反応をまとめる(行('x'))).toEqual([]);
  });
});
