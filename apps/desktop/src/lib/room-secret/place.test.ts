// **部屋の預け物が、人がいつも見る部屋の画面にあるか**（0.1.68）。
//
// 会議の面（ふだんは隠れている）にだけ置いていたので、連絡帳から部屋を開いた人には
// ［預ける］が見つからなかった。置き場所を動かしたら、ここで止める。
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const 画面 = readFileSync(fileURLToPath(new URL('../../routes/+page.svelte', import.meta.url)), 'utf-8');
const 部品 = readFileSync(fileURLToPath(new URL('./RoomSecrets.svelte', import.meta.url)), 'utf-8');

describe('部屋の預け物の置き場所', () => {
  it('連絡帳の部屋の画面（参加者の欄）に置く', () => {
    const 欄 = 画面.match(/\{#snippet 参加者の欄\(\)\}([\s\S]*?)\{\/snippet\}/);
    expect(欄).not.toBeNull();
    expect(欄![1]).toContain('<Participants');
    expect(欄![1]).toMatch(/<RoomSecrets \{locale\} 部屋=\{見ている\} \/>/);
  });

  it('1 か所だけに置く（隠れた会議の面にも置くと、2 つが同時に動く）', () => {
    expect(画面.match(/<RoomSecrets /g)?.length).toBe(1);
  });

  it('縦の列の中で縮まない（縮むと宛先と［預ける］が切れ、列も巻けない）', () => {
    const 枠 = 部品.match(/\n  \.secrets \{([\s\S]*?)\n  \}/);
    expect(枠).not.toBeNull();
    expect(枠![1]).toMatch(/flex: none;/);
  });
});
