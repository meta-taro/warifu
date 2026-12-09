// @vitest-environment jsdom
//
// **アドレスとコネクタの画面の試験**（0.1.63）。控えた口は受信箱から外してここへ。
// P2P とコネクタは「これから」の枠だけで、押す所を置かない。
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/bridge', () => ({
  mailAccountAdd: vi.fn(async () => null),
  mailSecretSet: vi.fn(async () => null),
  mailTerminalSends: vi.fn(async () => []),
  setMailTerminalSend: vi.fn(async () => null),
}));

import { mailAccountAdd, type 控えた口 } from '$lib/bridge';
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

  it('［口を足す］で、アドレス・種類・知らせ方・秘密を 1 画面で入れて足し、打った秘密は残さない', async () => {
    let 読み直した = 0;
    render(MailAccounts, {
      locale: 'ja',
      口たち: [],
      読み直す: async () => {
        読み直した += 1;
      },
    });
    await fireEvent.click(screen.getByRole('button', { name: '口を足す' }));
    await fireEvent.input(screen.getByLabelText('アドレス'), { target: { value: 'info@example.com' } });
    await fireEvent.change(screen.getByLabelText('種類'), { target: { value: 'imap' } });
    // imap のときだけホストとポートを聞く
    await fireEvent.input(screen.getByLabelText('IMAP のホスト'), { target: { value: 'mail.example.com' } });
    await fireEvent.change(screen.getByLabelText('新しい通の知らせ方'), { target: { value: 'all' } });
    const 秘密 = screen.getByLabelText('秘密（パスワード・API キー）') as HTMLInputElement;
    expect(秘密.type).toBe('password');
    await fireEvent.input(秘密, { target: { value: 's3cret' } });
    await fireEvent.click(screen.getByRole('button', { name: 'この口を足す' }));
    expect(mailAccountAdd).toHaveBeenCalledWith({
      kind: 'imap',
      user: 'info@example.com',
      host: 'mail.example.com',
      port: null,
      notify: 'all',
      mailboxes: null,
      secret: 's3cret',
    });
    await vi.waitFor(() => expect(読み直した).toBe(1));
    // 足したら畳み、打った秘密は欄ごと消える
    expect(screen.queryByLabelText('秘密（パスワード・API キー）')).toBeNull();
  });

  it('読む箱を打てば並びにして渡し、口の一覧に出す（受信箱だけなら出さない）', async () => {
    vi.mocked(mailAccountAdd).mockClear();
    render(MailAccounts, {
      locale: 'ja',
      口たち: [
        { user: 'a@example.com', kind: 'gmail', 繋ぎ先: 'imap.gmail.com:993', 読む: true, 送る: true, 秘密がある: true, 読む箱: 'all' },
        { user: 'b@example.com', kind: 'gmail', 繋ぎ先: 'imap.gmail.com:993', 読む: true, 送る: true, 秘密がある: true, 読む箱: 'inbox' },
      ],
      読み直す: async () => {},
    });
    expect(screen.getByText('読む箱: all')).toBeTruthy();
    expect(screen.queryByText('読む箱: inbox')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '口を足す' }));
    await fireEvent.input(screen.getByLabelText('アドレス'), { target: { value: 'c@example.com' } });
    await fireEvent.input(screen.getByLabelText('読む箱'), { target: { value: '請求書, Clients/ACME' } });
    await fireEvent.click(screen.getByRole('button', { name: 'この口を足す' }));
    expect(mailAccountAdd).toHaveBeenCalledWith(
      expect.objectContaining({ user: 'c@example.com', mailboxes: ['請求書', 'Clients/ACME'] }),
    );
  });

  it('resend は送るだけなので、ホストと知らせ方を聞かない', async () => {
    render(MailAccounts, { locale: 'ja', 口たち: [], 読み直す: async () => {} });
    await fireEvent.click(screen.getByRole('button', { name: '口を足す' }));
    await fireEvent.change(screen.getByLabelText('種類'), { target: { value: 'resend' } });
    expect(screen.queryByLabelText('IMAP のホスト')).toBeNull();
    expect(screen.queryByLabelText('新しい通の知らせ方')).toBeNull();
  });
});
