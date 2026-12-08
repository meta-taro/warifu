// @vitest-environment jsdom
//
// **この送り元の規則**（0.1.69）。承認の前に、開いた通で何が抜けるかを見せ、人が押したときだけ本体へ渡す。
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

const 既存 = [
  { 番号: 0, 送信元: 'other@example.com', 種類: 'order', 優先度: 'Normal', 要判断: false, 目印: [], 抽出: [{ 名: '番号', 後ろ: '注文', まで: null }] },
  { 番号: 1, 送信元: 'billing@example.com', 種類: 'invoice', 優先度: 'High', 要判断: true, 目印: ['請求書'], 抽出: [{ 名: '金額', 後ろ: '合計', まで: null }] }
];

vi.mock('$lib/bridge', () => ({
  mailRules: vi.fn(async () => 既存),
  mailRuleApprove: vi.fn(async () => 既存),
  mailRuleRemove: vi.fn(async () => [既存[0]])
}));

import { mailRuleApprove, mailRuleRemove } from '$lib/bridge';
import MailRule from './MailRule.svelte';

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

const 本文 = '請求書\n合計 12,000 円\n';

describe('MailRule', () => {
  it('この送り元の規則だけを並べ、［外す］は番号と送り元を渡す', async () => {
    render(MailRule, { locale: 'ja', 送信元: 'billing@example.com', 本文 });
    await screen.findByText(/invoice・目印 「請求書」・抜く 金額/);
    expect(screen.queryByText(/order/)).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '外す' }));
    expect(mailRuleRemove).toHaveBeenCalledWith(1, 'billing@example.com');
  });

  it('欄に書くと、開いた通で何が抜けるかを見せ、承認で案を渡す', async () => {
    render(MailRule, { locale: 'ja', 送信元: 'billing@example.com', 本文 });
    await fireEvent.click(screen.getByRole('button', { name: 'この送り元の規則を作る' }));
    await fireEvent.input(screen.getByPlaceholderText('invoice'), { target: { value: 'invoice' } });
    await fireEvent.input(screen.getByPlaceholderText('金額 = 合計'), { target: { value: '金額 = 合計' } });
    expect(await screen.findByText('12,000 円')).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: '承認する' }));
    await waitFor(() => expect(mailRuleApprove).toHaveBeenCalledTimes(1));
    expect(mailRuleApprove).toHaveBeenCalledWith({
      送信元: 'billing@example.com',
      種類: 'invoice',
      優先度: 'Normal',
      要判断: false,
      目印: [],
      抽出: [{ 名: '金額', 後ろ: '合計', まで: null }]
    });
  });

  it('形が違えば、本体へ渡さずに訳を言う', async () => {
    render(MailRule, { locale: 'ja', 送信元: 'billing@example.com', 本文 });
    await fireEvent.click(screen.getByRole('button', { name: 'この送り元の規則を作る' }));
    await fireEvent.input(screen.getByPlaceholderText('invoice'), { target: { value: '請求' } });
    await fireEvent.click(screen.getByRole('button', { name: '承認する' }));
    expect((await screen.findByRole('alert')).textContent).toContain('英小文字');
    expect(mailRuleApprove).not.toHaveBeenCalled();
  });
});
