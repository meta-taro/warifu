import { describe, expect, it } from 'vitest';
import type { 会話行 } from '$lib/meeting/announce';
import {
  タグの名を整える,
  タグを替える,
  スレッドを組む,
  並べる,
  文字の大きさを読む,
  製品のタグ,
  自分宛てか,
  自分宛ての数,
  自分の発言の印,
  行のタグ,
  行の自動タグ,
} from './narrow';

const 行 = (印: string, 追加: Partial<会話行> = {}): 会話行 => ({ who: 'A', body: 'こんにちは', mine: false, 印, ...追加 });

describe('自分宛てか', () => {
  const 会話 = [
    行('a', { mine: true, body: '確認お願いします' }),
    行('b', { body: '@割符 見てください' }),
    行('c', { body: '@all 集合です' }),
    行('d', { body: '@全員 連絡です' }),
    行('e', { body: '了解です', 返信先: 'a' }),
    行('f', { body: '@dbboard どう？' }),
    行('g', { body: 'cc@割符 写しです' }),
    行('h', { body: '@割符 知らせ', system: true }),
    行('i', { body: '@割符 自分で呼んだ', mine: true }),
  ];
  const 印 = 自分の発言の印(会話);
  const 残る = 会話.filter((l) => 自分宛てか(l, ['割符'], 印)).map((l) => l.印);

  it('自分を呼んだ・@all・@全員・自分の発言への返信だけを残す', () => {
    expect(残る).toEqual(['b', 'c', 'd', 'e']);
  });

  it('写し（cc@）・ほかの人宛て・知らせ・自分の発言は残さない', () => {
    expect(残る).not.toContain('g');
    expect(残る).not.toContain('f');
    expect(残る).not.toContain('h');
    expect(残る).not.toContain('i');
  });

  it('数える', () => {
    expect(自分宛ての数(会話, ['割符'])).toBe(4);
  });
});

describe('製品のタグ', () => {
  it('括弧の機械名・「のエージェント」を落とし、英数字の語で始まればその語', () => {
    expect(製品のタグ('dbboard（mac mini）')).toBe('dbboard');
    expect(製品のタグ('git-qa のエージェント')).toBe('git-qa');
    expect(製品のタグ('docs-site 担当AI')).toBe('docs-site');
    expect(製品のタグ('割符')).toBe('割符');
    expect(製品のタグ('（だけ）')).toBeNull();
  });
});

describe('行のタグ', () => {
  const 札 = ['zumen（mac mini）', 'dbboard（mac mini）'];

  it('話したエージェントの製品が付く（相手の機械・この機械）', () => {
    expect(行の自動タグ(行('a', { 顔の種: 'ABCDEF…（zumen（mac mini））' }), 札)).toEqual(['zumen']);
    expect(行の自動タグ(行('b', { 顔の種: 'desk:git-qa' }), 札)).toEqual(['git-qa']);
  });

  it('@ で呼んだエージェントの製品も付く。人の行で何も呼ばなければ付かない', () => {
    expect(行の自動タグ(行('c', { body: '@dbboard 表を見て' }), 札)).toEqual(['dbboard']);
    expect(行の自動タグ(行('d'), 札)).toEqual([]);
    // 全員の呼びは製品ではない（呼び名の一覧に紛れていても）
    expect(行の自動タグ(行('f', { body: '@all 集合' }), [...札, 'all'])).toEqual([]);
    expect(行の自動タグ(行('e', { system: true, body: '@dbboard' }), 札)).toEqual([]);
  });

  it('人が足したタグは付き、外したタグは自動の分でも外れる', () => {
    let 手 = タグを替える({}, 'c', '請求', true);
    手 = タグを替える(手, 'c', 'dbboard', false);
    expect(行のタグ(行('c', { body: '@dbboard 表を見て' }), 札, 手)).toEqual(['請求']);
    手 = タグを替える(手, 'c', 'dbboard', true);
    expect(行のタグ(行('c', { body: '@dbboard 表を見て' }), 札, 手).sort()).toEqual(['dbboard', '請求']);
  });

  it('打ったタグの名を整える', () => {
    expect(タグの名を整える('  #請求 ')).toBe('請求');
    expect(タグの名を整える('#')).toBeNull();
    expect(タグの名を整える('x'.repeat(41))).toBeNull();
  });
});

describe('スレッド', () => {
  const 会話 = [
    行('r'),
    行('x'),
    行('r1', { 返信先: 'r' }),
    行('y'),
    行('r2', { 返信先: 'r1' }),
    行('o', { 返信先: '消えた' }),
    行('o2', { 返信先: '消えた' }),
  ];

  it('返信のつながりを根でまとめる。返信の無い行は入らない', () => {
    const 根 = スレッドを組む(会話);
    expect([0, 2, 4].map((i) => 根.get(i))).toEqual(['r', 'r', 'r']);
    expect(根.has(1)).toBe(false);
    expect(根.get(5)).toBe('消えた');
    expect(根.get(6)).toBe('消えた');
  });

  it('閉じた塊は最新の行の位置に 1 つだけ置く', () => {
    const 並び = 並べる(会話, () => true, new Set());
    expect(並び.map((p) => p.添字)).toEqual([1, 3, 4, 6]);
    expect(並び[2].塊).toEqual({ 根: 'r', 行: [0, 2, 4], 閉じた: true });
  });

  it('開いた塊は「閉じた」が偽', () => {
    const 並び = 並べる(会話, () => true, new Set(['r']));
    expect(並び.find((p) => p.添字 === 4)?.塊?.閉じた).toBe(false);
  });

  it('絞りで 1 行でも残る塊は塊ごと出し、1 行も残らない塊は出さない', () => {
    const 並び = 並べる(会話, (i) => i === 2, new Set());
    expect(並び.map((p) => p.添字)).toEqual([4]);
  });

  it('輪になった返信でも止まる', () => {
    const 輪 = [行('p', { 返信先: 'q' }), 行('q', { 返信先: 'p' })];
    expect(() => スレッドを組む(輪)).not.toThrow();
  });
});

describe('文字の大きさを読む', () => {
  it('4 段のどれかなら、その段。知らない値は「中」', () => {
    expect(文字の大きさを読む('特大')).toBe('特大');
    expect(文字の大きさを読む('huge')).toBe('中');
    expect(文字の大きさを読む(null)).toBe('中');
  });
});
