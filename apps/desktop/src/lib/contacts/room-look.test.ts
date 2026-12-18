import { describe, expect, it } from 'vitest';
import { ひとりでに, 送る形, 届いた印を読む, 変える, 見える印, 読み取る, 重ねる } from './room-look';

describe('ルームの印（アイコンと色）', () => {
  it('選んだアイコンと色を重ねて持ち、元の形に戻すと外す', () => {
    let 印 = 変える({}, 'R1', { アイコン: 'folder' });
    印 = 変える(印, 'R1', { 色: 'blue' });
    expect(印).toEqual({ R1: { アイコン: 'folder', 色: 'blue' } });
    expect(変える(印, 'R1', null)).toEqual({});
  });

  it('壊れた値・知らないアイコンと色は捨てる', () => {
    expect(読み取る('{')).toEqual({});
    expect(読み取る(JSON.stringify({ R1: { アイコン: 'rocket', 色: 'pink' }, R2: { 色: 'red' } }))).toEqual({
      R2: { 色: 'red' },
    });
  });
});

describe('選んでいないルームの印（ひとりでに付ける・0.1.76）', () => {
  it('同じルームはいつも同じアイコンと色になる', () => {
    expect(ひとりでに('NBIW3PA2TUQ52DTJNVXSQOL3G4')).toEqual(ひとりでに('NBIW3PA2TUQ52DTJNVXSQOL3G4'));
  });

  it('ルームが多くても、アイコンも色も散らばる（色だけで見分けさせない）', () => {
    const 印たち = Array.from({ length: 24 }, (_, i) => ひとりでに(`ROOM${i}ABCDEFGHIJ`));
    expect(new Set(印たち.map((x) => x.アイコン)).size).toBeGreaterThanOrEqual(6);
    expect(new Set(印たち.map((x) => x.色)).size).toBeGreaterThanOrEqual(4);
    expect(new Set(印たち.map((x) => `${x.アイコン}/${x.色}`)).size).toBeGreaterThanOrEqual(16);
  });

  it('人が選んだものが勝ち、選んでいない方だけひとりでに埋める', () => {
    const 元 = ひとりでに('R1');
    expect(見える印({}, 'R1')).toEqual(元);
    expect(見える印({ R1: { アイコン: 'star' } }, 'R1')).toEqual({ アイコン: 'star', 色: 元.色 });
    expect(見える印({ R1: { 色: 'none' } }, 'R1')).toEqual({ アイコン: 元.アイコン, 色: 'none' });
  });

  it('吹き出しや「色なし」を選んだら、それを覚える（ひとりでにの印に戻らない）', () => {
    expect(変える({}, 'R1', { アイコン: 'chat' })).toEqual({ R1: { アイコン: 'chat' } });
    expect(変える({}, 'R1', { 色: 'none' })).toEqual({ R1: { 色: 'none' } });
    expect(読み取る(JSON.stringify({ R1: { 色: 'none' } }))).toEqual({ R1: { 色: 'none' } });
  });

  it('元に戻すと、ひとりでにの印に戻る', () => {
    const 印 = 変える(変える({}, 'R1', { アイコン: 'star' }), 'R1', null);
    expect(見える印(印, 'R1')).toEqual(ひとりでに('R1'));
  });
});

describe('ルームの印を居る人みんなで持つ（0.1.76）', () => {
  it('届いた印を読む。空は決めていない、知らない名は捨てる', () => {
    expect(届いた印を読む({ icon: 'star', color: 'blue', number: '3' })).toEqual({ アイコン: 'star', 色: 'blue', 番号: '3' });
    expect(届いた印を読む({ icon: '', color: 'none', number: '' })).toEqual({ 色: 'none' });
    expect(届いた印を読む({ icon: 'rocket', color: 'pink', number: '' })).toBeUndefined();
  });

  it('みんなの印が、この PC だけの印（0.1.69 で選んだもの）より勝つ。無い所だけ手元で埋める', () => {
    const 重ねた = 重ねる({ R1: { 色: 'red', 番号: '2' } }, { R1: { アイコン: 'book', 色: 'blue' }, R2: { 色: 'gray' } });
    expect(重ねた).toEqual({ R1: { アイコン: 'book', 色: 'red', 番号: '2' }, R2: { 色: 'gray' } });
  });

  it('番号は見える印にそのまま出る（無ければ出さない）', () => {
    expect(見える印({ R1: { 番号: '3' } }, 'R1').番号).toBe('3');
    expect(見える印({}, 'R1').番号).toBeUndefined();
  });

  it('元の形は Rust の room_look.rs と同じ数え方（同じ id で同じ答え）', () => {
    expect(ひとりでに('NBIW3PA2TUQ52DTJNVXSQOL3G4')).toEqual({ アイコン: 'image', 色: 'green' });
    expect(ひとりでに('R1')).toEqual({ アイコン: 'flag', 色: 'brown' });
  });

  it('送る形にする。決めていない所は空で送る', () => {
    expect(送る形({ アイコン: 'star', 番号: '3' })).toEqual({ icon: 'star', color: '', number: '3' });
  });
});
