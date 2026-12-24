import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';

/**
 * **LP（`site/style.css`・日英のページで共有）の字と地の対比も、機械が数える。**
 *
 * LP の色は画面とは別に書いてあり、画面で薄い字を濃くしたとき（`#918373`）に
 * LP だけ古い薄さ（`#9b8c7b`）のまま残っていた（2026-12-23）。
 *
 * 組は LP の規則から拾う：`color: var(--字)` を書いた規則の地は、同じ規則の `background` か、無ければ `--bg-app`。
 * **LP の目安は、どの字も 4.5 : 1**（WCAG 2.2 AA。LP の字は本文の大きさ）。
 * そのため LP は薄い字（`--text-tertiary`・画面と同じ 3 : 1 の値）を字の色に使わない（2026-12-25・axe で測った）。
 */
const 文 = readFileSync(new URL('../../../../../site/style.css', import.meta.url), 'utf8');
const ページ = ['index.html', 'en/index.html'].map((p) =>
  readFileSync(new URL(`../../../../../site/${p}`, import.meta.url), 'utf8'),
);

function 色たち(始め: number, 終わり: number): Record<string, string> {
  const 出: Record<string, string> = {};
  for (const m of 文.slice(始め, 終わり).matchAll(/(--[a-z0-9-]+):\s*(#[0-9a-fA-F]{6})\s*;/g)) 出[m[1]] = m[2];
  return 出;
}

function 明るさ(色: string): number {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(色.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function 対比(前: string, 後ろ: string): number {
  const [a, b] = [明るさ(前), 明るさ(後ろ)].sort((x, y) => y - x);
  return (a + 0.05) / (b + 0.05);
}

const 暗い始め = 文.indexOf('@media (prefers-color-scheme: dark)');
const 明るい = 色たち(0, 暗い始め);
const 暗い = { ...明るい, ...色たち(暗い始め, 文.indexOf('}', 文.indexOf('{', 暗い始め + 40)) + 1) };

/** LP の規則から、字と地の組を拾う。 */
function 組たち(): Array<{ 字: string; 地: string; 選択子: string }> {
  const 型 = 文.replace(/\/\*[\s\S]*?\*\//g, '');
  const 出: Array<{ 字: string; 地: string; 選択子: string }> = [];
  for (const [, 選択子, 本体] of 型.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const 字 = 本体.match(/(?<![-\w])color:\s*var\((--[a-z0-9-]+)\)/)?.[1];
    if (!字) continue;
    const 地 = 本体.match(/background(?:-color)?:\s*var\((--[a-z0-9-]+)\)/)?.[1] ?? '--bg-app';
    出.push({ 字, 地, 選択子: 選択子.trim().replace(/\s+/g, ' ') });
  }
  return 出;
}

describe('LP の字と地の対比', () => {
  it('組を拾えている（規則が変わって 0 件にならない）', () => {
    expect(組たち().length).toBeGreaterThan(20);
    expect(明るい['--text-primary']).toBeDefined();
    expect(暗い['--text-primary']).not.toBe(明るい['--text-primary']);
  });

  it.each([
    ['明るい', 明るい],
    ['暗い', 暗い],
  ] as const)('%s地で、どの組も目安を満たす', (_, 色) => {
    const 足りない: string[] = [];
    for (const { 字, 地, 選択子 } of 組たち()) {
      if (!色[字] || !色[地]) continue;
      const 目安 = 4.5;
      const 値 = 対比(色[字], 色[地]);
      if (値 < 目安) 足りない.push(`${選択子}: ${字} on ${地} = ${値.toFixed(2)}（${目安} 必要）`);
    }
    expect(足りない).toEqual([]);
  });

  it('**LP は薄い字を字の色に使わない**（規則にも、ページの style にも）', () => {
    expect(組たち().filter((c) => c.字 === '--text-tertiary').map((c) => c.選択子)).toEqual([]);
    for (const 頁 of ページ) expect(頁).not.toMatch(/(?<![-\w])color:\s*var\(--text-tertiary\)/);
  });

  it('画面と同じ名前の色は、画面と同じ値（薄い字・本文・操作の色）', () => {
    const 画面 = readFileSync(new URL('../styles/tokens.css', import.meta.url), 'utf8');
    const 明るい画面 = 画面.slice(画面.indexOf('\n:root {'), 画面.indexOf("\n:root[data-theme='dark'] {"));
    for (const 名 of ['--text-primary', '--text-secondary', '--text-tertiary', '--accent', '--bg-app']) {
      const 値 = 明るい画面.match(new RegExp(`${名}:\\s*(#[0-9a-fA-F]{6})`))?.[1];
      expect(明るい[名], 名).toBe(値);
    }
  });
});
