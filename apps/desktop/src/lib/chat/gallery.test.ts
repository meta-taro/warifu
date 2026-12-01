import { describe, expect, it } from 'vitest';
import { キーの向き, めくる, 払いの向き, 絵を開く } from './gallery';

const 七枚 = ['a', 'b', 'c', 'd', 'e', 'f', 'g'];

describe('絵を開く', () => {
  it('並びの中の押した 1 枚から開く', () => {
    expect(絵を開く(七枚, 'c')).toEqual({ 絵たち: 七枚, 位置: 2 });
  });
  it('並びに無ければ、その 1 枚だけ', () => {
    expect(絵を開く(七枚, 'z')).toEqual({ 絵たち: ['z'], 位置: 0 });
  });
});

describe('めくる', () => {
  it('→ で 7 枚を最後まで送れ、端で止まる（回り込まない）', () => {
    let 見る = 絵を開く(七枚, 'a');
    const 見た = [見る.位置];
    for (let n = 0; n < 7; n++) {
      見る = めくる(見る, 1);
      見た.push(見る.位置);
    }
    expect(見た).toEqual([0, 1, 2, 3, 4, 5, 6, 6]);
    expect(めくる(絵を開く(七枚, 'a'), -1).位置).toBe(0);
  });
  it('← で前へ戻る', () => {
    expect(めくる(絵を開く(七枚, 'd'), -1).位置).toBe(2);
  });
});

describe('キーの向き', () => {
  it('← は前・→ は後ろ・ほかは送らない', () => {
    expect(キーの向き('ArrowLeft')).toBe(-1);
    expect(キーの向き('ArrowRight')).toBe(1);
    expect(キーの向き('Escape')).toBe(0);
  });
});

describe('払いの向き', () => {
  it('左へ払えば次、右へ払えば前', () => {
    expect(払いの向き(-120, 10)).toBe(1);
    expect(払いの向き(120, -10)).toBe(-1);
  });
  it('短い払い・縦の動きのほうが大きいときは送らない', () => {
    expect(払いの向き(-30, 0)).toBe(0);
    expect(払いの向き(-80, 120)).toBe(0);
  });
});
