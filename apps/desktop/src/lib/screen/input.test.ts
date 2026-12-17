import { describe, expect, it } from 'vitest';
import { キーを読む, 修飾, 動きのまとめ, 目盛り, 絵の中の割合, 送る文字, type キーの出来事 } from './input';

const キー = (key: string, code: string, 足す: Partial<キーの出来事> = {}): キーの出来事 => ({
  key,
  code,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  shiftKey: false,
  isComposing: false,
  ...足す,
});

describe('絵の中の割合', () => {
  // 1000×500 の箱に、16:9 の絵（1600×900）を収める → 幅 1000・高さ 562.5 にはならず、高さ 500・幅 888.9
  const 枠 = { left: 100, top: 50, width: 1000, height: 500 };

  it('収めた絵の左上が 0、右下が 1', () => {
    const 幅 = (1600 * 500) / 900;
    const 左 = 100 + (1000 - 幅) / 2;
    expect(絵の中の割合(左, 50, 枠, 1600, 900)).toEqual({ x: 0, y: 0 });
    const 右下 = 絵の中の割合(左 + 幅, 550, 枠, 1600, 900);
    expect(右下?.x).toBeCloseTo(1);
    expect(右下?.y).toBeCloseTo(1);
    const 真ん中 = 絵の中の割合(600, 300, 枠, 1600, 900);
    expect(真ん中?.x).toBeCloseTo(0.5);
    expect(真ん中?.y).toBeCloseTo(0.5);
  });

  it('左右の余白は絵の外', () => {
    expect(絵の中の割合(110, 300, 枠, 1600, 900)).toBeNull();
    expect(絵の中の割合(1090, 300, 枠, 1600, 900)).toBeNull();
  });

  it('絵の大きさが分からなければ送らない', () => {
    expect(絵の中の割合(600, 300, 枠, 0, 0)).toBeNull();
  });
});

describe('キーを読む', () => {
  it('特別なキーは名で送る', () => {
    expect(キーを読む(キー('Enter', 'Enter'), true)).toEqual({
      扱い: '送る',
      入力: { kind: 'key', name: 'Enter', mods: 0 },
    });
    expect(キーを読む(キー('ArrowLeft', 'ArrowLeft', { shiftKey: true }), false)).toEqual({
      扱い: '送る',
      入力: { kind: 'key', name: 'ArrowLeft', mods: 修飾.SHIFT },
    });
  });

  it('ふつうの文字と変換中は打つ欄へ（確定した文字を送る）', () => {
    expect(キーを読む(キー('a', 'KeyA'), true)).toEqual({ 扱い: '打つ欄へ' });
    expect(キーを読む(キー('A', 'KeyA', { shiftKey: true }), true)).toEqual({ 扱い: '打つ欄へ' });
    expect(キーを読む(キー('Enter', 'Enter', { isComposing: true }), true)).toEqual({ 扱い: '打つ欄へ' });
    expect(キーを読む(キー('Process', 'KeyK'), false)).toEqual({ 扱い: '打つ欄へ' });
  });

  it('主のキーは、mac なら command、Windows なら Ctrl を「主」で送る', () => {
    expect(キーを読む(キー('c', 'KeyC', { metaKey: true }), true)).toEqual({
      扱い: '送る',
      入力: { kind: 'key', name: 'c', mods: 修飾.主 },
    });
    expect(キーを読む(キー('c', 'KeyC', { ctrlKey: true }), false)).toEqual({
      扱い: '送る',
      入力: { kind: 'key', name: 'c', mods: 修飾.主 },
    });
    // mac の control は主ではない
    expect(キーを読む(キー('c', 'KeyC', { ctrlKey: true }), true)).toEqual({
      扱い: '送る',
      入力: { kind: 'key', name: 'c', mods: 修飾.CONTROL },
    });
  });

  it('option で字が変わっても、配列の位置の字で送る', () => {
    expect(キーを読む(キー('å', 'KeyA', { altKey: true }), true)).toEqual({
      扱い: '送る',
      入力: { kind: 'key', name: 'a', mods: 修飾.ALT },
    });
  });

  it('この機械を閉じるキーは送らない', () => {
    expect(キーを読む(キー('q', 'KeyQ', { metaKey: true }), true)).toEqual({ 扱い: 'この機械で' });
    expect(キーを読む(キー('F4', 'F4', { altKey: true }), false)).toEqual({ 扱い: 'この機械で' });
  });

  it('修飾キーだけは送らない', () => {
    expect(キーを読む(キー('Shift', 'ShiftLeft', { shiftKey: true }), true)).toEqual({ 扱い: '捨てる' });
    expect(キーを読む(キー('Meta', 'MetaLeft', { metaKey: true }), true)).toEqual({ 扱い: '捨てる' });
  });
});

describe('送る文字と目盛り', () => {
  it('改行などの制御文字は落とす', () => {
    expect(送る文字('こんにちは\nabc\t')).toBe('こんにちはabc');
  });

  it('ホイールは 40 画素で 1 目盛り、少しでも回せば 1', () => {
    expect(目盛り(0, false)).toBe(0);
    expect(目盛り(5, false)).toBe(1);
    expect(目盛り(-5, false)).toBe(-1);
    expect(目盛り(120, false)).toBe(3);
    expect(目盛り(3, true)).toBe(3);
    expect(目盛り(99999, false)).toBe(100);
  });
});

describe('動きのまとめ', () => {
  it('間のうちの位置は最後の 1 つだけ送り、吐けばすぐ送る', () => {
    const 送った: { x: number; y: number }[] = [];
    const 待ち: (() => void)[] = [];
    const ま = new 動きのまとめ(
      (p) => 送った.push(p),
      16,
      (f) => 待ち.push(f),
    );
    ま.足す({ x: 0.1, y: 0.1 });
    ま.足す({ x: 0.2, y: 0.2 });
    ま.足す({ x: 0.3, y: 0.3 });
    expect(待ち).toHaveLength(1);
    expect(送った).toEqual([]);
    待ち[0]();
    expect(送った).toEqual([{ x: 0.3, y: 0.3 }]);
    ま.足す({ x: 0.4, y: 0.4 });
    ま.吐く();
    expect(送った.at(-1)).toEqual({ x: 0.4, y: 0.4 });
  });
});
