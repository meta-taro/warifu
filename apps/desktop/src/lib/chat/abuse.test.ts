import { describe, expect, it } from 'vitest';
import { 伏せる, 暴言がある } from './abuse';

describe('暴言を伏字にする', () => {
  it('日本語の語を、字数のまま ＊ に替える', () => {
    expect(伏せる('お前はバカだ、死ね')).toBe('お前は＊＊だ、＊＊');
    expect(伏せる('クソみたいな仕様')).toBe('＊＊みたいな仕様');
  });

  it('英字は * で、大文字小文字を見ない', () => {
    expect(伏せる('What the FUCK is this shit')).toBe('What the **** is this ****');
  });

  it('中国語と韓国語も伏せる', () => {
    expect(伏せる('你这个傻逼')).toBe('你这个＊＊');
    expect(伏せる('씨발 진짜')).toBe('＊＊ 진짜');
  });

  it('普通の語に含まれる形は伏せない', () => {
    const 普通 = [
      'これだけばかりは譲れない',
      'バカンスに行きます',
      'カスタムの設定を見てください',
      'ゴミ箱に入れました',
      'class と assert を直しました',
      'Scunthorpe ではなく bass の話です',
    ];
    for (const 文 of 普通) expect(伏せる(文), 文).toBe(文);
  });

  it('見つからなければ、ありとは言わない', () => {
    expect(暴言がある('よろしくお願いします')).toBe(false);
    expect(暴言がある('ふざけるなバカ')).toBe(true);
  });
});
