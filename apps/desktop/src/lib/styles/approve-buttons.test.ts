// **人が押して決める窓のボタンは、大きい形（`.押す列`）を着る**（0.1.69）。
//
// 札の許し・ルームキーの［入る］・預け物の取り出し・メールの［送る］・鍵の手渡しのボタンが、
// 行の中のボタンと同じ小ささ（字 12px・高さ 24px ほど）で、押しにくかった。
// 人にしか押せない窓を足したときに漏れないよう、ファイルから数える。
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const 置き場 = join(__dirname);
const 読む = (相対: string) => readFileSync(join(置き場, 相対), 'utf8');

describe('人が押して決める窓のボタン', () => {
  it('共通の形は高さ 44px・ふつうの字の大きさで、控えめな答えと主な答えを分ける', () => {
    const 形 = 読む('buttons.css');
    expect(形).toContain('.押す列.押す列 > button {');
    expect(形).toMatch(/min-height:\s*44px/);
    expect(形).toContain('font-size: var(--text-base-size)');
    expect(形).toContain('.押す列.押す列 > button.quiet');
    expect(形).toContain('.押す列 > .左へ');
  });

  it('札の許しの窓は、ボタンの列に .押す列 を付け、断るを左へ離す', () => {
    const 窓 = 読む('../pass/PassDialog.svelte');
    expect(窓).toContain('class="tail 押す列"');
    expect(窓).toMatch(/class="quiet 左へ" onclick=\{\(\) => p\.断る/);
  });

  it('画面の「人が答える」窓（data-agent-hands-off の invited）は、どれもボタンの列に .押す列 を付ける', () => {
    const 画面 = 読む('../../routes/+page.svelte');
    const 窓たち = 画面.split(/(?=<div class="invited[^"]*"[^>]*data-agent-hands-off)/).slice(1);
    expect(窓たち.length).toBeGreaterThanOrEqual(4);
    for (const 窓 of 窓たち) {
      const 列 = /<div class="tail[^"]*">/.exec(窓)?.[0] ?? '';
      expect(列, 窓.slice(0, 80)).toContain('押す列');
    }
  });
});
