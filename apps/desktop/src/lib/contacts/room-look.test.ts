import { describe, expect, it } from 'vitest';
import { 変える, 読み取る } from './room-look';

describe('ルームの印（アイコンと色）', () => {
  it('選んだアイコンと色を重ねて持ち、元の形に戻すと外す', () => {
    let 印 = 変える({}, 'R1', { アイコン: 'folder' });
    印 = 変える(印, 'R1', { 色: 'blue' });
    expect(印).toEqual({ R1: { アイコン: 'folder', 色: 'blue' } });
    expect(変える(印, 'R1', null)).toEqual({});
  });

  it('吹き出しは元の形なので、選んでも持たない', () => {
    expect(変える({}, 'R1', { アイコン: 'chat' })).toEqual({});
  });

  it('壊れた値・知らないアイコンと色は捨てる', () => {
    expect(読み取る('{')).toEqual({});
    expect(読み取る(JSON.stringify({ R1: { アイコン: 'rocket', 色: 'pink' }, R2: { 色: 'red' } }))).toEqual({
      R2: { 色: 'red' },
    });
  });
});
