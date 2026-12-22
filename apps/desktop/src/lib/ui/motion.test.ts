import { afterEach, describe, expect, it, vi } from 'vitest';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { 送り方 } from './motion';

/**
 * **動きを控える設定の人には、動かさない。**
 *
 * 2026-12-23 に数えたとき、なめらかな送りを直に書いた所が 3 つ、
 * 長さを決め打ちした動き（120ms）が 1 つあり、設定を入れても動いた。
 */
const 根 = new URL('../../', import.meta.url).pathname;

function 集める(場所: string, 出: string[] = []): string[] {
  for (const 名 of readdirSync(場所)) {
    const 道 = join(場所, 名);
    if (statSync(道).isDirectory()) 集める(道, 出);
    else if (/\.(svelte|ts)$/.test(名) && !名.endsWith('.test.ts')) 出.push(道);
  }
  return 出;
}

function 設定(控える: boolean) {
  vi.stubGlobal('window', { matchMedia: (q: string) => ({ matches: 控える && q.includes('reduce') }) });
}

afterEach(() => vi.unstubAllGlobals());

describe('動きを控える設定', () => {
  it('控える人には送りをすぐ飛ばす', () => {
    設定(true);
    expect(送り方()).toBe('auto');
    設定(false);
    expect(送り方()).toBe('smooth');
  });

  it("behavior: 'smooth' を直に書かない（送り方() を通す）", () => {
    const 漏れ = 集める(根)
      .filter((道) => !道.endsWith('motion.ts'))
      .filter((道) => /behavior:\s*'smooth'/.test(readFileSync(道, 'utf8')))
      .map((道) => relative(根, 道));
    expect(漏れ).toEqual([]);
  });

  it('長さを決め打ちした動きも、設定で止まる（全体に効く規則がある）', () => {
    const 文 = readFileSync(new URL('../styles/tokens.css', import.meta.url), 'utf8');
    const 塊 = 文.slice(文.indexOf('@media (prefers-reduced-motion: reduce)'));
    expect(塊).toMatch(/transition-duration:\s*1ms\s*!important/);
    expect(塊).toMatch(/animation-duration:\s*1ms\s*!important/);
    expect(塊).toMatch(/scroll-behavior:\s*auto\s*!important/);
  });
});
