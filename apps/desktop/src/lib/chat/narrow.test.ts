import { describe, expect, it } from 'vitest';
import type { 会話行 } from '$lib/meeting/announce';
import {
  文字の大きさを読む,
  文字の画素,
  製品のタグ,
  自分宛てか,
  自分宛ての数,
  自分の発言の印,
  行の自動タグ,
  絞りに合う行,
  タグを数える,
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
    expect(製品のタグ('割符')).toBeNull();
    expect(製品のタグ('クロちゃん・梶原の相談役（kaji PC）')).toBeNull();
    expect(製品のタグ('1919girl担当（kaji PC）')).toBeNull();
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

  it('本文の #語 もタグになり、製品のタグの後に並ぶ（人の行でも付く）', () => {
    expect(
      行の自動タグ(行('g', { 顔の種: 'desk:dbboard', body: '#朝の統計 今日の数' }), 札),
    ).toEqual(['dbboard', '朝の統計']);
    expect(行の自動タグ(行('h', { body: '#週報 です' }), 札)).toEqual(['週報']);
    // 製品と同じ名の #語 は 1 つにまとまる
    expect(行の自動タグ(行('i', { 顔の種: 'desk:dbboard', body: '#dbboard の話' }), 札)).toEqual(['dbboard']);
  });

});

describe('絞りに合う行', () => {
  const 会話 = [
    行('a', { body: '#朝の統計 朝の数' }),
    ...Array.from({ length: 400 }, (_, n) => 行(`x${n}`, { body: `雑談 ${n}` })),
    行('z', { body: '#朝の統計 夕方の数' }),
  ];

  it('描く範囲の外の古い行も、会話ぜんぶから合う行の番目を返す', () => {
    expect(絞りに合う行(会話, { タグ: '朝の統計', 自分宛てだけ: false, 自分の名: [], 札: [] })).toEqual([0, 401]);
  });

  it('何も選んでいなければ null（絞っていない）', () => {
    expect(絞りに合う行(会話, { タグ: null, 自分宛てだけ: false, 自分の名: [], 札: [] })).toBeNull();
  });

  it('タグと自分宛ては重ねて効く', () => {
    const 宛て = [行('a', { body: '#朝の統計 @割符 見て' }), 行('b', { body: '#朝の統計 数' })];
    expect(絞りに合う行(宛て, { タグ: '朝の統計', 自分宛てだけ: true, 自分の名: ['割符'], 札: [] })).toEqual([0]);
  });
});

describe('タグを数える', () => {
  it('会話ぜんぶから数え、多い順（同じ数なら名前順）に並べる', () => {
    const 会話 = [
      行('a', { body: '#朝の統計' }),
      行('b', { body: '#週報' }),
      行('c', { body: '#朝の統計' }),
    ];
    expect(タグを数える(会話, [])).toEqual(['朝の統計', '週報']);
  });
});

describe('文字の大きさを読む', () => {
  it('4 段のどれかなら、その段。知らない値は「中」', () => {
    expect(文字の大きさを読む('特大')).toBe('特大');
    expect(文字の大きさを読む('huge')).toBe('中');
    expect(文字の大きさを読む(null)).toBe('中');
  });
  it('中は 0.1.63 の本文と同じ 13px', () => {
    expect(文字の画素.中).toBe(13);
  });
});
