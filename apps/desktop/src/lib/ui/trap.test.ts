// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { 回す, 押せる所たち, 閉じ込める } from './trap';

function 窓を作る(中身: string): HTMLElement {
  const 窓 = document.createElement('div');
  窓.innerHTML = 中身;
  document.body.append(窓);
  return 窓;
}

describe('人が押して決める窓の中にキーボードを閉じ込める', () => {
  it('押せない所・隠した所は数えない', () => {
    const 窓 = 窓を作る(
      '<button id="a">断る</button><button disabled>x</button><input type="file" hidden><span tabindex="-1">y</span><button id="b">許可する</button>',
    );
    expect(押せる所たち(窓).map((e) => e.id)).toEqual(['a', 'b']);
  });

  it('最後で Tab なら最初へ、最初で Shift+Tab なら最後へ。間はふつうの Tab に任せる', () => {
    const 窓 = 窓を作る('<button id="a"></button><button id="m"></button><button id="b"></button>');
    const [a, m, b] = 押せる所たち(窓);
    expect(回す(窓, false, b)).toBe(a);
    expect(回す(窓, true, a)).toBe(b);
    expect(回す(窓, false, m)).toBeNull();
    // 窓の外にフォーカスがあれば、窓の中へ引き戻す
    expect(回す(窓, false, document.body)).toBe(a);
  });

  it('開くと中へ移し、閉じると前の所へ戻す', async () => {
    const 外 = document.createElement('button');
    document.body.append(外);
    外.focus();
    const 窓 = 窓を作る('<button id="a">断る</button><button id="b">許可する</button>');
    const 手 = 閉じ込める(窓);
    await Promise.resolve();
    expect(document.activeElement?.id).toBe('a');
    手.destroy();
    expect(document.activeElement).toBe(外);
  });

  it('窓が自分で決めた所に当たっていれば、動かさない', async () => {
    const 窓 = 窓を作る('<button id="a">断る</button><button id="b">許可する</button>');
    (窓.querySelector('#b') as HTMLElement).focus();
    閉じ込める(窓);
    await Promise.resolve();
    expect(document.activeElement?.id).toBe('b');
  });
});
