import { describe, expect, it } from 'vitest';
import { 初めの様子, 当てる, 送れなかった, 閉じた, 頼んだ } from './screen';

const 絵 = 'data:image/jpeg;base64,AAAA';

describe('画面を見る様子', () => {
  it('頼むと待ち、絵が来たら見ている、相手がやめたら終わった', () => {
    let s = 頼んだ(初めの様子, 'K1', 'R');
    expect(s.見る?.段).toBe('待つ');
    s = 当てる(s, { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 });
    expect(s.見る).toMatchObject({ 段: '見ている', 絵 });
    s = 当てる(s, { kind: 'stopped', peer: 'K1', room: 'R' });
    expect(s.見る?.段).toBe('終わった');
    expect(閉じた(s).見る).toBeNull();
  });

  it('ほかの相手の絵と、断られたあとに遅れて着いた絵は当てない', () => {
    let s = 頼んだ(初めの様子, 'K1', 'R');
    expect(当てる(s, { kind: 'frame', peer: 'K2', room: 'R', frame: 絵 })).toBe(s);
    s = 当てる(s, { kind: 'refused', peer: 'K1', room: 'R', reason: '任せる相手ではありません' });
    expect(s.見る).toMatchObject({ 段: '断られた', 訳: '任せる相手ではありません' });
    expect(当てる(s, { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 })).toBe(s);
  });

  it('見ていないときの絵は捨てる', () => {
    expect(当てる(初めの様子, { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 })).toBe(初めの様子);
  });

  it('頼みを送れなかったら、窓に訳を出す', () => {
    const s = 送れなかった(頼んだ(初めの様子, 'K1', 'R'), '直接つながっていません');
    expect(s.見る).toMatchObject({ 段: '断られた', 訳: '直接つながっていません' });
  });

  it('見せ始めたら帯を出し、同じ相手でやめたら帯を消す', () => {
    let s = 当てる(初めの様子, { kind: 'sharing', peer: 'K3', room: 'R' });
    expect(s.見せる).toEqual({ peer: 'K3', room: 'R' });
    expect(当てる(s, { kind: 'share_stopped', peer: 'K9', room: 'R' }).見せる).not.toBeNull();
    s = 当てる(s, { kind: 'share_stopped', peer: 'K3', room: 'R' });
    expect(s.見せる).toBeNull();
  });
});
