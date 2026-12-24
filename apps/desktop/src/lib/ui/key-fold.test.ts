// **ルームキーの全文は畳んで出し、畳んだままでも写せる**（仕様 S08-17・12-25）。
//
// 鍵は持参人式で、画面に開いたまま出すと、画面を共有した相手や後ろの人にも読まれる。
// ただし畳んだせいで写せなくなると、人は全文を開いて手で選ぶことになる。
// 画面（+page.svelte）を読み、鍵の全文を出す所は必ず <details> の中にあり、
// その鍵を写すボタンは <details> の外（畳んだままでも押せる所）にあることを見る。
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const 画面 = readFileSync(new URL('../../routes/+page.svelte', import.meta.url), 'utf8');

/** 位置より前で、閉じていない <details> があるか（その位置が畳みの中か）。 */
function 畳みの中か(字: string, 位置: number): boolean {
  const 前 = 字.slice(0, 位置);
  const 開き = (前.match(/<details[\s>]/g) ?? []).length;
  const 閉じ = (前.match(/<\/details>/g) ?? []).length;
  return 開き > 閉じ;
}

describe('ルームキーの全文（S08-17）', () => {
  it('鍵の全文を出す所は、どれも畳みの中にある', () => {
    const 出す所 = [...画面.matchAll(/value=\{[^}]*\.鍵\}/g)].map((m) => m.index ?? 0);
    expect(出す所.length).toBeGreaterThan(0);
    for (const 位置 of 出す所) {
      expect(畳みの中か(画面, 位置), `畳まずに鍵を出している: ${画面.slice(位置, 位置 + 40)}`).toBe(true);
    }
  });

  it('鍵を写すボタンは、畳みの外にある（畳んだままでも写せる）', () => {
    const 写す所 = [...画面.matchAll(/写し取る\([^)]*:鍵`?'?,/g)].map((m) => m.index ?? 0);
    expect(写す所.length).toBeGreaterThan(0);
    for (const 位置 of 写す所) {
      expect(畳みの中か(画面, 位置), `写すボタンが畳みの中にある: ${画面.slice(位置, 位置 + 40)}`).toBe(false);
    }
  });
});
