import { describe, expect, it } from 'vitest';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';

/**
 * **`aria-modal` の窓は、どれもキーボードを閉じ込める（`use:閉じ込める`）。**
 *
 * 2026-12-23 —— 札の窓で Tab を押すと、フォーカスが幕の後ろへ抜けた（`trap.ts`）。
 * 窓は 17 か所あり、1 つずつ気をつける形では漏れるので、ここで機械に見させる。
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

/**
 * `aria-modal="true"` のすぐ後に `use:閉じ込める` が無いものの、前後の字。
 * 属性の式に `=>` があるとタグの終わりを見誤るので、**すぐ後に並べる**決まりにする。
 */
export function 閉じ込めていない窓(文: string): string[] {
  const 出: string[] = [];
  for (const m of 文.matchAll(/aria-modal="true"(\s+use:閉じ込める)?/g)) {
    if (!m[1]) 出.push(文.slice(Math.max(0, m.index - 60), m.index + 20).replace(/\s+/g, ' '));
  }
  return 出;
}

describe('人が押して決める窓', () => {
  it('見分けの規則そのもの', () => {
    expect(閉じ込めていない窓('<div role="dialog" aria-modal="true">')).toHaveLength(1);
    expect(閉じ込めていない窓('<div role="dialog" aria-modal="true" use:閉じ込める>')).toHaveLength(0);
    expect(閉じ込めていない窓('<div\n  role="dialog"\n  aria-modal="true"\n  use:閉じ込める\n>')).toHaveLength(0);
    expect(閉じ込めていない窓('<div aria-modal="true" onclick={() => x} use:閉じ込める>')).toHaveLength(1);
  });

  it('aria-modal の窓は、どれも use:閉じ込める を持つ', () => {
    const 漏れ: string[] = [];
    let 数 = 0;
    for (const 道 of 集める(根)) {
      const 文 = readFileSync(道, 'utf8');
      数 += (文.match(/aria-modal="true"/g) ?? []).length;
      for (const 頭 of 閉じ込めていない窓(文)) 漏れ.push(`${relative(根, 道)}: ${頭}`);
    }
    expect(数).toBeGreaterThan(10);
    expect(漏れ).toEqual([]);
  });
});
