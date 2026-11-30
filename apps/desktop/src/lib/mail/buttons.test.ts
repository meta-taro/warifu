// **メールの画面のボタンは、共通の形（`lib/styles/buttons.css` の `.btn`）を着る**（0.1.63）。
//
// 部品ごとに形を書いていたので、メールの画面の［読み直す］［入れ直す］［やめる］などが
// ブラウザ既定の灰色の枠のまま出ていた。ボタンを足すたびに漏れないよう、ファイルから数える。
// 一覧の行（`row`）と左の列の項目（`acct`）・札の外し（`chip-x`）は、それぞれの形を持つので除く。
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const 置き場 = join(__dirname);
const 自分の形を持つ = ['row', 'acct', 'chip-x'];

function ボタンたち(中身: string): string[] {
  return [...中身.matchAll(/<button\b[^>]*>/gs)].map((m) => m[0]);
}

describe('メールの画面のボタン', () => {
  const ファイル = readdirSync(置き場).filter((f) => f.endsWith('.svelte'));

  it('ボタンが在る（数え方が壊れていない）', () => {
    const 数 = ファイル.reduce((n, f) => n + ボタンたち(readFileSync(join(置き場, f), 'utf8')).length, 0);
    expect(数).toBeGreaterThan(5);
  });

  for (const f of ファイル) {
    it(`${f} のボタンは .btn か、自分の形を持つもの`, () => {
      for (const タグ of ボタンたち(readFileSync(join(置き場, f), 'utf8'))) {
        const 札 = /class="([^"]*)"/.exec(タグ)?.[1].split(/\s+/) ?? [];
        const よい = 札.includes('btn') || 札.some((c) => 自分の形を持つ.includes(c));
        expect(よい, `${f}: ${タグ.replace(/\s+/g, ' ').slice(0, 120)}`).toBe(true);
      }
    });
  }

  it('共通の形は全体に読み込まれ、押せる・押せない・選んだの印がある', () => {
    const 形 = readFileSync(join(置き場, '../styles/buttons.css'), 'utf8');
    for (const 印 of ['.btn):hover', '.btn):focus-visible', '.btn):disabled', '.btn.primary', '.btn.quiet']) {
      expect(形).toContain(印);
    }
    const 外枠 = readFileSync(join(置き場, '../../routes/+layout.svelte'), 'utf8');
    expect(外枠).toContain("$lib/styles/buttons.css");
  });
});
