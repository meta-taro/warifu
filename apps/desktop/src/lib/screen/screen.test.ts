import { describe, expect, it } from 'vitest';
import { 初めの様子, 途絶えた, 待ち切れた, 当てる, 操作をやめた, 操作を頼んだ, 送れなかった, 閉じた, 頼んだ } from './screen';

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
    expect(s.見せる).toEqual({ peer: 'K3', room: 'R', 操作されている: false });
    expect(当てる(s, { kind: 'share_stopped', peer: 'K9', room: 'R' }).見せる).not.toBeNull();
    s = 当てる(s, { kind: 'share_stopped', peer: 'K3', room: 'R' });
    expect(s.見せる).toBeNull();
  });

  it('15 秒待っても返事が無ければ訳を出し、絵が来ていれば何もしない', () => {
    const s = 頼んだ(初めの様子, 'K1', 'R');
    expect(待ち切れた(s, '古いか直接でない').見る).toMatchObject({ 段: '断られた', 訳: '古いか直接でない' });
    const 見ている = 当てる(s, { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 });
    expect(待ち切れた(見ている, 'x')).toBe(見ている);
  });

  it('［操作する］は見ているときだけ頼め、返事で始まり、断られたら訳を出す', () => {
    let s = 頼んだ(初めの様子, 'K1', 'R');
    expect(操作を頼んだ(s)).toBe(s);
    s = 当てる(s, { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 });
    s = 操作を頼んだ(s);
    expect(s.見る?.操作).toBe('頼んだ');
    const 始めた = 当てる(s, { kind: 'control_on', peer: 'K1', room: 'R' });
    expect(始めた.見る?.操作).toBe('している');
    const 断られた = 当てる(s, { kind: 'control_refused', peer: 'K1', room: 'R', reason: 'アクセシビリティ' });
    expect(断られた.見る).toMatchObject({ 操作: 'しない', 操作の訳: 'アクセシビリティ' });
    // 相手がやめた・見せるのをやめたら、操作も終わる
    expect(当てる(始めた, { kind: 'control_off', peer: 'K1', room: 'R' }).見る?.操作).toBe('しない');
    expect(当てる(始めた, { kind: 'stopped', peer: 'K1', room: 'R' }).見る?.操作).toBe('しない');
    expect(操作をやめた(始めた).見る?.操作).toBe('しない');
  });

  it('切ったあとに遅れて着いた「始めた」では、操作を始めない', () => {
    let s = 当てる(頼んだ(初めの様子, 'K1', 'R'), { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 });
    s = 操作をやめた(操作を頼んだ(s));
    expect(当てる(s, { kind: 'control_on', peer: 'K1', room: 'R' }).見る?.操作).toBe('しない');
  });

  it('見せる側の帯は、操作されている間だけ「操作されています」にする', () => {
    let s = 当てる(初めの様子, { kind: 'sharing', peer: 'K3', room: 'R' });
    s = 当てる(s, { kind: 'controlled', peer: 'K3', room: 'R' });
    expect(s.見せる?.操作されている).toBe(true);
    s = 当てる(s, { kind: 'sharing', peer: 'K3', room: 'R' });
    expect(s.見せる?.操作されている).toBe(false);
  });

  it('絵が途絶えたら、訳を添えて終わりにし、操作もやめる（見ていなければ何もしない）', () => {
    let s = 当てる(頼んだ(初めの様子, 'K1', 'R'), { kind: 'frame', peer: 'K1', room: 'R', frame: 絵 });
    s = 当てる(操作を頼んだ(s), { kind: 'control_on', peer: 'K1', room: 'R' });
    const 途 = 途絶えた(s, '画面が届かなくなりました');
    expect(途.見る).toMatchObject({ 段: '終わった', 訳: '画面が届かなくなりました', 操作: 'しない' });
    const 待ち = 頼んだ(初めの様子, 'K1', 'R');
    expect(途絶えた(待ち, 'x')).toBe(待ち);
  });
});
