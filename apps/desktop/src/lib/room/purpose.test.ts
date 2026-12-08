import { describe, expect, it } from 'vitest';
import { 使い道の上限, 印の頭, 印を出すか, 形を見る, 揃える, 数える } from './purpose';

describe('部屋の使い道（0.1.69）', () => {
  it('改行を揃え、行末と前後の空白を落とす（本体と同じ）', () => {
    expect(揃える('  - 朝の報告はここへ  \r\n- お客の名前は書かない\r\r\n')).toBe(
      '- 朝の報告はここへ\n- お客の名前は書かない',
    );
    expect(揃える(' \n ')).toBe('');
  });

  it('上限は揃えたあとの文字数で数え、絵文字も 1 字に数える', () => {
    expect(数える('😀あ')).toBe(2);
    expect(形を見る('あ'.repeat(使い道の上限))).toBeNull();
    expect(形を見る('あ'.repeat(使い道の上限) + '   ')).toBeNull();
    expect(形を見る('あ'.repeat(使い道の上限 + 1))).toBe('room.purpose.tooLong');
  });

  it('改行は通し、タブなどほかの制御文字は通さない', () => {
    expect(形を見る('1 行目\n2 行目')).toBeNull();
    expect(形を見る('タブ\tは通さない')).toBe('room.purpose.bad');
  });

  it('印は、使い道があれば誰にでも、無ければ主催にだけ出す', () => {
    expect(印を出すか('見積の部屋', false)).toBe(true);
    expect(印を出すか(undefined, true)).toBe(true);
    expect(印を出すか('  ', false)).toBe(false);
    expect(印を出すか(undefined, false)).toBe(false);
  });

  it('印の名札は、空でない最初の行', () => {
    expect(印の頭('\n  朝の報告はここへ \n- お客の名前は書かない')).toBe('朝の報告はここへ');
    expect(印の頭(undefined)).toBe('');
  });
});
