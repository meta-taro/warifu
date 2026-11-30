// @vitest-environment jsdom
//
// **アドレスとコネクタの画面の試験**（0.1.63）。控えた口は受信箱から外してここへ。
// P2P とコネクタは「これから」の枠だけで、押す所を置かない。
import { cleanup, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/bridge', () => ({
  mailSecretSet: vi.fn(async () => null),
  mailTerminalSends: vi.fn(async () => []),
  setMailTerminalSend: vi.fn(async () => null),
}));

import type { 控えた口 } from '$lib/bridge';
import MailAccounts from './MailAccounts.svelte';

afterEach(cleanup);

const 口 = (user: string, 秘密がある: boolean): 控えた口 => ({
  user,
  kind: 'imap',
  繋ぎ先: 'mail.example.com',
  読む: true,
  送る: true,
  秘密がある,
});

describe('MailAccounts', () => {
  it('控えた口を並べ、秘密が無い口には［秘密を入れる］を出す', () => {
    render(MailAccounts, {
      locale: 'ja',
      口たち: [口('a@example.com', true), 口('b@example.com', false)],
      読み直す: async () => {},
    });
    expect(screen.getByTitle('a@example.com')).toBeTruthy();
    expect(screen.getByTitle('b@example.com')).toBeTruthy();
    expect(screen.getAllByText('いまのアドレス').length).toBe(1);
  });

  it('P2P とふつうのメールへ出す口は「これから」の枠で、中に押す所が無い', () => {
    render(MailAccounts, { locale: 'ja', 口たち: [], 読み直す: async () => {} });
    const 枠たち = document.querySelectorAll('.soon[aria-disabled="true"]');
    expect(枠たち.length).toBe(2);
    for (const 枠 of 枠たち) {
      expect(枠.textContent).toContain('これから');
      expect(枠.querySelectorAll('button, a, input, select').length).toBe(0);
    }
    // 送るのは使う人のアドレスの SMTP（運営は共通の送信元を持たない）
    expect(screen.getByText(/あなたのアドレスの SMTP/)).toBeTruthy();
  });
});
