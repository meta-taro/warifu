import { describe, expect, it } from 'vitest';
import { 宛先の言い方, 送信済みを絞る, type 送った行 } from './sent';

const 行 = (user: string, uid: number, 送った: number | null): 送った行 => ({
  user,
  uid,
  宛先: [`to${uid}@example.com`],
  件名: `件名 ${uid}`,
  送った,
  印: null,
});

describe('送信済みを絞る', () => {
  const 行たち = [行('a@example.com', 1, 100), 行('b@example.com', 2, 300), 行('a@example.com', 3, null), 行('a@example.com', 4, 200)];

  it('新しい順に並べ、時刻の分からない通は最後に置く', () => {
    expect(送信済みを絞る(行たち, null).map((r) => r.uid)).toEqual([2, 4, 1, 3]);
  });

  it('アドレスを選んでいれば、その口の通だけ（大文字・小文字は問わない）', () => {
    expect(送信済みを絞る(行たち, 'A@example.com').map((r) => r.uid)).toEqual([4, 1, 3]);
  });

  it('時刻の分からない通が 2 通あっても、並びが乱れない', () => {
    const 二つ = [行('a@example.com', 5, null), 行('a@example.com', 6, 50), 行('a@example.com', 7, null)];
    expect(送信済みを絞る(二つ, null).map((r) => r.uid)).toEqual([6, 5, 7]);
  });

  it('元の並びは壊さない', () => {
    送信済みを絞る(行たち, null);
    expect(行たち.map((r) => r.uid)).toEqual([1, 2, 3, 4]);
  });
});

describe('宛先の言い方', () => {
  const ほか = (n: number) => `ほか ${n}`;

  it('3 つまでは並べ、それより多い分は数だけ言う', () => {
    expect(宛先の言い方(['a@example.com', 'b@example.com'], ほか)).toBe('a@example.com, b@example.com');
    expect(宛先の言い方(['a@example.com', 'b@example.com', 'c@example.com', 'd@example.com', 'e@example.com'], ほか)).toBe(
      'a@example.com, b@example.com, c@example.com ほか 2',
    );
  });

  it('宛先が無ければ空（下書きから送った通など）', () => {
    expect(宛先の言い方([], ほか)).toBe('');
  });
});
