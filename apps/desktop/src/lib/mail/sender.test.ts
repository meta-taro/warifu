import { describe, expect, it } from 'vitest';
import { 差出人を見せる, 秘密の置き場のキー } from './sender';

describe('差出人を見せる（0.1.63）', () => {
  it('差出人が無い古い頼みは、口のアドレスを差出人として出す', () => {
    expect(差出人を見せる({ 口: 'me@example.com' })).toEqual({ 差出人: 'me@example.com', 別名: false });
  });

  it('口と同じなら別名ではない（大小は問わない）', () => {
    expect(差出人を見せる({ 口: 'me@example.com', 差出人: 'ME@example.com' })).toEqual({
      差出人: 'ME@example.com',
      別名: false
    });
  });

  it('別名なら、どの口から送るかも言えるように印を立てる', () => {
    expect(差出人を見せる({ 口: 'me@example.com', 差出人: 'desk@example.com' })).toEqual({
      差出人: 'desk@example.com',
      別名: true
    });
  });
});

describe('秘密の置き場のキー（OS に合わせた言い方）', () => {
  it('Windows は資格情報マネージャー', () => {
    expect(秘密の置き場のキー('Mozilla/5.0 (Windows NT 10.0; Win64; x64)')).toBe('mail.secret.save.windows');
  });

  it('macOS はキーチェーン', () => {
    expect(秘密の置き場のキー('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)')).toBe('mail.secret.save');
  });

  it('ほか（Linux など）は置き場の名前を言い当てない', () => {
    expect(秘密の置き場のキー('Mozilla/5.0 (X11; Linux x86_64)')).toBe('mail.secret.save.other');
  });
});
