// @vitest-environment jsdom
//
// **アドレスの列の試験**（0.1.63）。すべての受信箱と、アドレスごとの未読・種別・送るだけ・色の点。
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { 控えた口 } from '$lib/bridge';
import MailAddressNav from './MailAddressNav.svelte';
import type { メールの行 } from './order';

afterEach(cleanup);

const 口 = (user: string, kind: 控えた口['kind'], 読む = true, 送る = true): 控えた口 => ({
  user,
  kind,
  繋ぎ先: 'mail.example.com',
  読む,
  送る,
  秘密がある: true,
});
const 行 = (user: string, uid: number, 既読: boolean): メールの行 => ({
  user,
  uid,
  差出人: `from${uid}@example.com`,
  名: null,
  件名: `件名 ${uid}`,
  届いた: uid,
  既読,
  札: '未分類',
  理由: [],
});

describe('MailAddressNav', () => {
  it('すべての受信箱に全部の未読、アドレスごとに未読・種別・送るだけを出す', () => {
    const { container } = render(MailAddressNav, {
      locale: 'ja',
      口たち: [口('work@example.com', 'gmail'), 口('notice@example.com', 'resend', false, true)],
      行たち: [行('work@example.com', 1, false), 行('work@example.com', 2, false), 行('work@example.com', 3, true)],
      選んだ口: null,
      選ぶ: () => {},
      開く: () => {},
    });
    const 全部 = screen.getByRole('button', { name: /すべての受信箱/ });
    expect(全部.textContent).toContain('2');
    expect(全部.getAttribute('aria-pressed')).toBe('true');
    // 省略される番地には hover で全文（lib/ui/ellipsis の決まり）
    expect(screen.getByTitle('work@example.com')).toBeTruthy();
    // 送るだけの口は、種別の札がそう言う（別の札を重ねない）
    expect(screen.getByText('Resend（送るだけ）')).toBeTruthy();
    // 口が 2 つなので、色の点が口ごとに出る
    expect(container.querySelectorAll('.dot').length).toBe(2);
  });

  it('口が 1 つなら色の点を出さない', () => {
    const { container } = render(MailAddressNav, {
      locale: 'ja',
      口たち: [口('me@example.com', 'imap')],
      行たち: [],
      選んだ口: null,
      選ぶ: () => {},
      開く: () => {},
    });
    expect(container.querySelectorAll('.dot').length).toBe(0);
  });

  it('アドレスを押すとその口を、すべての受信箱を押すと null を渡す。［アドレスとコネクタ］で開く', async () => {
    const 選ぶ = vi.fn();
    const 開く = vi.fn();
    render(MailAddressNav, {
      locale: 'ja',
      口たち: [口('a@example.com', 'gmail'), 口('b@example.com', 'imap')],
      行たち: [],
      選んだ口: 'a@example.com',
      選ぶ,
      開く,
    });
    await fireEvent.click(screen.getByTitle('b@example.com'));
    expect(選ぶ).toHaveBeenLastCalledWith('b@example.com');
    await fireEvent.click(screen.getByRole('button', { name: /すべての受信箱/ }));
    expect(選ぶ).toHaveBeenLastCalledWith(null);
    await fireEvent.click(screen.getByRole('button', { name: /アドレスとコネクタ/ }));
    expect(開く).toHaveBeenCalledOnce();
  });

  it('［送信済み］を押すと送信済みの箱を渡し、押している箱だけが押された形になる（0.1.66）', async () => {
    const 箱を選ぶ = vi.fn();
    render(MailAddressNav, {
      locale: 'ja',
      口たち: [口('a@example.com', 'gmail')],
      行たち: [],
      選んだ口: null,
      箱: '送信済み',
      箱を選ぶ,
      選ぶ: () => {},
      開く: () => {},
    });
    const 送信済み = screen.getByRole('button', { name: /^送信済み$/ });
    expect(送信済み.getAttribute('aria-pressed')).toBe('true');
    expect(screen.getByRole('button', { name: /すべての受信箱/ }).getAttribute('aria-pressed')).toBe('false');
    await fireEvent.click(screen.getByRole('button', { name: /すべての受信箱/ }));
    expect(箱を選ぶ).toHaveBeenLastCalledWith('受信箱');
    await fireEvent.click(送信済み);
    expect(箱を選ぶ).toHaveBeenLastCalledWith('送信済み');
  });
});
