import { describe, expect, it } from 'vitest';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';

/**
 * **字の無いボタン（絵だけ）には、読み上げに渡す名前（`aria-label`）が要る。**
 *
 * 2026-12-23 に数えたとき、ボタン 217 個のうち絵だけは 9 個で、どれも名前があった。
 * 足したときに漏れないよう、ここで機械に見させる（`title` だけでは読み上げに確かには渡らない）。
 */
const 根 = new URL('../../', import.meta.url).pathname;

function 集める(場所: string, 出: string[] = []): string[] {
  for (const 名 of readdirSync(場所)) {
    const 道 = join(場所, 名);
    if (statSync(道).isDirectory()) 集める(道, 出);
    else if (名.endsWith('.svelte')) 出.push(道);
  }
  return 出;
}

/** `<button …>中身</button>` を、属性の式の中の `>` に惑わされずに切り出す。 */
export function ボタンたち(文: string): Array<{ 頭: string; 中身: string; 行: number }> {
  const 出: Array<{ 頭: string; 中身: string; 行: number }> = [];
  let i = 0;
  for (;;) {
    i = 文.indexOf('<button', i);
    if (i < 0) return 出;
    if (!/[\s>/]/.test(文[i + 7] ?? '')) {
      i += 1;
      continue;
    }
    let 深さ = 0;
    let j = i;
    for (; j < 文.length; j++) {
      const c = 文[j];
      if (c === '{') 深さ++;
      else if (c === '}') 深さ--;
      else if (c === '>' && 深さ === 0) break;
    }
    const 終わり = 文.indexOf('</button>', j);
    出.push({ 頭: 文.slice(i, j + 1), 中身: 文.slice(j + 1, 終わり), 行: 文.slice(0, i).split('\n').length });
    i = j;
  }
}

/** 字が無いか（タグ・コメントを除いて、式 `{…}` も無い）。 */
export function 字が無い(中身: string): boolean {
  const 字 = 中身.replace(/<!--[\s\S]*?-->/g, '').replace(/<(?:[^<>{}]|\{[^{}]*\})*>/g, '');
  return !/\S/.test(字);
}

describe('絵だけのボタンの名前', () => {
  it('見分けの規則そのもの', () => {
    const [a, b, c] = ボタンたち(
      '<button onclick={() => x()}><Icon name="a" /></button><button>{t("k")}</button><button aria-label="閉じる"><Icon name="x" /></button>',
    );
    expect(字が無い(a.中身)).toBe(true);
    expect(字が無い(b.中身)).toBe(false);
    expect(c.頭).toContain('aria-label');
  });

  it('絵だけのボタンは、どれも aria-label を持つ', () => {
    const 漏れ: string[] = [];
    let 絵だけ = 0;
    for (const 道 of 集める(根)) {
      for (const b of ボタンたち(readFileSync(道, 'utf8'))) {
        if (!字が無い(b.中身)) continue;
        絵だけ++;
        if (!/aria-label(ledby)?=/.test(b.頭)) 漏れ.push(`${relative(根, 道)}:${b.行}`);
      }
    }
    expect(絵だけ).toBeGreaterThan(5);
    expect(漏れ).toEqual([]);
  });
});
