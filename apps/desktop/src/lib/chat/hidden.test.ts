import { describe, expect, it } from 'vitest';

import type { 会話行 } from '$lib/meeting/announce';
import { 隠れている間は止める } from './hidden';

const 行 = (body: string): 会話行 => ({ who: '相手', body, mine: false });

describe('隠れている欄は、会話を止めて持つ（0.1.76）', () => {
  it('見えている間は、届いた会話をそのまま使う', () => {
    const 届いた = [行('1')];
    expect(隠れている間は止める(null, 届いた, false, 'A')).toEqual({ 止めた: null, 会話: 届いた });
  });

  it('隠れたら、そのときの会話のまま。行が届いても同じものを返す（描かない欄で全部を数え直さない）', () => {
    const 前 = [行('1')];
    const 隠れた = 隠れている間は止める(null, 前, true, 'A');
    expect(隠れた.会話).toBe(前);
    const 後 = [...前, 行('2')];
    const 届いた後 = 隠れている間は止める(隠れた.止めた, 後, true, 'A');
    expect(届いた後.会話).toBe(前);
  });

  it('見えたら、届いていた分まで出す', () => {
    const 前 = [行('1')];
    const 隠れた = 隠れている間は止める(null, 前, true, 'A');
    const 後 = [...前, 行('2')];
    expect(隠れている間は止める(隠れた.止めた, 後, false, 'A')).toEqual({ 止めた: null, 会話: 後 });
  });

  it('隠れている間に部屋が替わったら、替わった先の会話で止め直す', () => {
    const A = [行('a')];
    const B = [行('b')];
    const 隠れた = 隠れている間は止める(null, A, true, 'A');
    expect(隠れている間は止める(隠れた.止めた, B, true, 'B').会話).toBe(B);
  });
});
