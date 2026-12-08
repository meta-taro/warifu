// @vitest-environment jsdom
//
// **部屋の使い道の印**（0.1.69）。判断は `./purpose` が持ち、そちらにも試験がある。
// ここで見るのは、組んだ画面で「ふだんは印だけ・押すと開く・主催だけが書ける」になっているか。
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { MESSAGES } from '$lib/i18n/messages';
import RoomPurpose from './RoomPurpose.svelte';

const ja = MESSAGES.ja;
afterEach(cleanup);

describe('RoomPurpose', () => {
  it('ふだんは印だけで、押すと全文が開く（ゲストには直す口が無い）', async () => {
    render(RoomPurpose, {
      locale: 'ja',
      文: '朝の報告はここへ\n- お客の名前は書かない',
      主催か: false,
      書く: async () => {},
    });
    expect(screen.queryByText(/お客の名前は書かない/)).toBeNull();
    const 印 = screen.getByRole('button', { name: ja['room.purpose.label'] });
    expect(印.getAttribute('title')).toContain('朝の報告はここへ');
    await fireEvent.click(印);
    expect(screen.getByText(/お客の名前は書かない/)).toBeTruthy();
    expect(screen.getByText(ja['room.purpose.hint.guest'])).toBeTruthy();
    expect(screen.queryByRole('button', { name: new RegExp(ja['room.purpose.edit']) })).toBeNull();
  });

  it('使い道の無い部屋では、ゲストには印も出さない', () => {
    render(RoomPurpose, { locale: 'ja', 文: undefined, 主催か: false, 書く: async () => {} });
    expect(screen.queryByRole('button', { name: ja['room.purpose.label'] })).toBeNull();
  });

  it('主催は書けて、揃えた文で書く。長すぎれば押せない', async () => {
    const 書く = vi.fn(async () => {});
    render(RoomPurpose, { locale: 'ja', 文: undefined, 主催か: true, 書く });
    await fireEvent.click(screen.getByRole('button', { name: ja['room.purpose.label'] }));
    await fireEvent.click(screen.getByRole('button', { name: new RegExp(ja['room.purpose.write']) }));
    const 欄 = screen.getByRole('textbox') as HTMLTextAreaElement;
    const 保存 = () => screen.getByRole('button', { name: ja['profile.save'] }) as HTMLButtonElement;
    await fireEvent.input(欄, { target: { value: 'あ'.repeat(1001) } });
    expect(保存().disabled).toBe(true);
    expect(screen.getByText(ja['room.purpose.tooLong'])).toBeTruthy();
    await fireEvent.input(欄, { target: { value: ' 見積の部屋 \r\n- 報告は全機へ ' } });
    expect(保存().disabled).toBe(false);
    await fireEvent.click(保存());
    expect(書く).toHaveBeenCalledWith('見積の部屋\n- 報告は全機へ');
  });

  it('本体に断られたら、その訳を札に出す', async () => {
    const 書く = vi.fn(async () => {
      throw new Error('部屋の使い道を書けるのは、その部屋の主催だけです');
    });
    render(RoomPurpose, { locale: 'ja', 文: '前の文', 主催か: true, 書く, 初めに直す: true });
    await fireEvent.click(screen.getByRole('button', { name: ja['profile.save'] }));
    expect(await screen.findByText('部屋の使い道を書けるのは、その部屋の主催だけです')).toBeTruthy();
  });
});
