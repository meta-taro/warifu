import { describe, expect, it } from 'vitest';
import type { 会話行 } from '$lib/meeting/announce';
import { サイトの名, 札の形, 札を当てる, 当たる行があるか, type 届いた札 } from './link-card';
import type { ルームの会話 } from './rooms';

const 行 = (印: string, body: string): 会話行 => ({ who: 'A', body, mine: false, 印 });
const 届: 届いた札 = {
  room: 'R',
  mark: 'x',
  url: 'https://example.com/p',
  title: '見本の題',
  desc: '見本の説明',
  site: '',
  image: 'data:image/jpeg;base64,AAAA',
};

describe('リンクの札', () => {
  const 会話: ルームの会話 = {
    R: [行('x', '見て https://example.com/p です'), 行('y', 'https://example.com/p'), 行('x', 'URL の無い同じ印')],
  };

  it('印が合い、本文にその URL がある行だけに付ける', () => {
    const 次 = 札を当てる(会話, 'R', 'x', 札の形(届));
    expect(次.R[0].リンク?.題).toBe('見本の題');
    expect(次.R[1].リンク).toBeUndefined();
    expect(次.R[2].リンク).toBeUndefined();
  });

  it('当たる行が無ければ、会話をそのまま返す', () => {
    expect(札を当てる(会話, 'R', 'z', 札の形(届))).toBe(会話);
    expect(札を当てる(会話, 'S', 'x', 札の形(届))).toBe(会話);
    expect(当たる行があるか(会話, 'R', 'x', 届.url)).toBe(true);
    expect(当たる行があるか(会話, 'R', 'z', 届.url)).toBe(false);
  });

  it('絵は data:image/ だけ通し、サイト名が無ければ URL の名前を出す', () => {
    expect(札の形(届).絵).toBe('data:image/jpeg;base64,AAAA');
    expect(札の形({ ...届, image: 'https://tracker.example/p.gif' }).絵).toBeUndefined();
    expect(札の形({ ...届, image: null }).絵).toBeUndefined();
    expect(サイトの名(札の形(届))).toBe('example.com');
    expect(サイトの名(札の形({ ...届, site: '見本' }))).toBe('見本');
  });
});
