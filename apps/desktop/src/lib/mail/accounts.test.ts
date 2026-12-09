import { describe, expect, it } from 'vitest';

import { 口で絞る, 口に色を振る, 口の色合いたち, 色の点を出すか, 送るだけか, 未読の数, 読む箱を読む } from './accounts';
import type { メールの行 } from './order';

const 行 = (user: string, uid: number, 既読: boolean): メールの行 => ({
  user,
  uid,
  差出人: `from${uid}@example.com`,
  名: null,
  件名: `件名 ${uid}`,
  届いた: uid,
  既読,
  札: '未分類',
  理由: [],
});

describe('アドレスの色の点', () => {
  it('口が 1 つなら点を出さない（どこ宛てかは言うまでもない）', () => {
    expect(色の点を出すか(0)).toBe(false);
    expect(色の点を出すか(1)).toBe(false);
    expect(色の点を出すか(2)).toBe(true);
  });

  it('控えた順に、隣どうしが見分けられる色合いを振る', () => {
    const 色 = 口に色を振る(['a@example.com', 'b@example.com', 'c@example.com']);
    expect(色.get('a@example.com')).toBe(口の色合いたち[0]);
    expect(色.get('b@example.com')).toBe(口の色合いたち[1]);
    expect(new Set(色.values()).size).toBe(3);
  });

  it('色合いの数より多ければ、頭から使い回す（落とさない）', () => {
    const 口 = Array.from({ length: 口の色合いたち.length + 1 }, (_, i) => `u${i}@example.com`);
    const 色 = 口に色を振る(口);
    expect(色.size).toBe(口.length);
    expect(色.get(口[口.length - 1])).toBe(口の色合いたち[0]);
  });
});

describe('すべての受信箱と、アドレスごとの受信箱', () => {
  const 行たち = [行('a@example.com', 1, false), 行('a@example.com', 2, true), 行('b@example.com', 3, false)];

  it('未読の数は、全部と口ごとに数える', () => {
    expect(未読の数(行たち)).toBe(2);
    expect(未読の数(行たち, 'a@example.com')).toBe(1);
    expect(未読の数(行たち, 'b@example.com')).toBe(1);
    expect(未読の数(行たち, 'c@example.com')).toBe(0);
  });

  it('口を選んでいなければ全部、選べばその口宛てだけ', () => {
    expect(口で絞る(行たち, null)).toHaveLength(3);
    expect(口で絞る(行たち, 'b@example.com').map((r) => r.uid)).toEqual([3]);
  });
});

describe('送るだけの口', () => {
  it('送れて読めない口だけが「送るだけ」', () => {
    expect(送るだけか({ 読む: false, 送る: true })).toBe(true);
    expect(送るだけか({ 読む: true, 送る: true })).toBe(false);
    expect(送るだけか({ 読む: true, 送る: false })).toBe(false);
  });
});

describe('読む箱（0.1.69）', () => {
  it('「,」「、」改行で区切り、空なら今の設定のまま（null）', () => {
    expect(読む箱を読む('')).toBeNull();
    expect(読む箱を読む('  ,  ')).toBeNull();
    expect(読む箱を読む('all')).toEqual(['all']);
    expect(読む箱を読む(' 請求書, Clients/ACME、Work\nINBOX ')).toEqual(['請求書', 'Clients/ACME', 'Work', 'INBOX']);
  });
});
