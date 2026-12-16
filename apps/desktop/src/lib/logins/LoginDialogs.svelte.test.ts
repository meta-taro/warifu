// @vitest-environment jsdom
//
// **パスワード帳の、人が決める窓**（0.1.69）。届いたものは［受け取る］［受け取らない］、
// エージェントの頼みは［渡す］［渡さない］。どちらも大きいボタン（`.押す列`）で、パスワードは出さない。
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import LoginDialogs from './LoginDialogs.svelte';
import LoginsPane from './LoginsPane.svelte';

afterEach(cleanup);

const 渡した = vi.hoisted(() => vi.fn());
const 聞かないを変えた = vi.hoisted(() => vi.fn());
vi.mock('$lib/bridge', async (元) => ({
  ...(await 元<typeof import('$lib/bridge')>()),
  loginGive: async (...引数: unknown[]) => {
    渡した(...引数);
    return { 届いた: true };
  },
  loginNoAsk: async (...引数: unknown[]) => {
    聞かないを変えた(...引数);
  },
}));

const 届いた = {
  番号: 'n1',
  渡した人: '見本',
  title: '見本ショップ',
  username: 'user@example.com',
  エージェント: null,
};
const 頼み = {
  番号: 3,
  エージェント: '見本エージェント',
  id: '0123456789abcdef',
  title: '見本ショップ',
  username: 'user@example.com',
  訳: '注文の画面を確かめるため',
  頼んだ時刻: '12-09 10:00',
};

describe('LoginDialogs', () => {
  it('届いたら「○○さんから『…』（ID: …）が届きました」と出し、押したほうを本体へ渡す', async () => {
    const 受け取る = vi.fn();
    const { container } = render(LoginDialogs, {
      locale: 'ja',
      届いたもの: [届いた],
      頼みたち: [頼み],
      受け取る,
      答える: vi.fn(),
    });
    expect(screen.getByText('見本さんから『見本ショップ』（ID: user@example.com）が届きました')).toBeTruthy();
    // 1 つずつ出す（届いたものが先）
    expect(screen.queryByText(/使いたいと言っています/)).toBeNull();
    expect(container.querySelector('.押す列')).toBeTruthy();
    await fireEvent.click(screen.getByText('受け取る'));
    expect(受け取る).toHaveBeenCalledWith('n1', true);
    await fireEvent.click(screen.getByText('受け取らない'));
    expect(受け取る).toHaveBeenCalledWith('n1', false);
  });

  it('エージェント宛てなら、そう書く', () => {
    render(LoginDialogs, {
      locale: 'ja',
      届いたもの: [{ ...届いた, エージェント: '見本エージェント' }],
      頼みたち: [],
      受け取る: vi.fn(),
      答える: vi.fn(),
    });
    expect(screen.getByText('見本エージェント宛て')).toBeTruthy();
  });

  it('エージェントが使いたいときは、訳を出して［渡す］［渡さない］', async () => {
    const 答える = vi.fn();
    render(LoginDialogs, { locale: 'ja', 届いたもの: [], 頼みたち: [頼み], 受け取る: vi.fn(), 答える });
    expect(screen.getByText('見本エージェントが『見本ショップ』を使いたいと言っています')).toBeTruthy();
    expect(screen.getByText('注文の画面を確かめるため')).toBeTruthy();
    await fireEvent.click(screen.getByText('渡さない'));
    expect(答える).toHaveBeenCalledWith(3, false);
    await fireEvent.click(screen.getByText('渡す'));
    expect(答える).toHaveBeenCalledWith(3, true);
  });

  it('名乗りが「エージェント」で終わらなければ、（エージェント）を添える。終わっていれば重ねない', () => {
    const { unmount } = render(LoginDialogs, { locale: 'ja', 届いたもの: [], 頼みたち: [{ ...頼み, エージェント: '見本の席' }], 受け取る: vi.fn(), 答える: vi.fn() });
    expect(screen.getByText('見本の席（エージェント）が『見本ショップ』を使いたいと言っています')).toBeTruthy();
    unmount();
    render(LoginDialogs, { locale: 'ja', 届いたもの: [], 頼みたち: [{ ...頼み, エージェント: '試験の席 0174 のエージェント' }], 受け取る: vi.fn(), 答える: vi.fn() });
    expect(screen.getByText('試験の席 0174 のエージェントが『見本ショップ』を使いたいと言っています')).toBeTruthy();
    expect(screen.queryByText(/エージェント（エージェント）/)).toBeNull();
  });

  it('［このエージェントにはずっと渡す］は 1 押しで、渡すと同時に次から聞かない', async () => {
    const 答える = vi.fn();
    render(LoginDialogs, { locale: 'ja', 届いたもの: [], 頼みたち: [頼み], 受け取る: vi.fn(), 答える });
    await fireEvent.click(screen.getByText('このエージェントにはずっと渡す'));
    expect(答える).toHaveBeenCalledWith(3, true, true);
    expect(screen.getByText(/あとから［パスワード］の画面で外せます/)).toBeTruthy();
  });

  it('何も無ければ何も出さない', () => {
    const { container } = render(LoginDialogs, {
      locale: 'ja',
      届いたもの: [],
      頼みたち: [],
      受け取る: vi.fn(),
      答える: vi.fn(),
    });
    expect(container.querySelector('.幕')).toBeNull();
  });
});

describe('LoginsPane', () => {
  it('空なら 1 文と［＋ 追加］だけ', async () => {
    render(LoginsPane, { locale: 'ja', 初めの並び: [] });
    expect(await screen.findByText('ID とパスワードをしまっておけます。しまったものは、人やエージェントに渡せます。')).toBeTruthy();
    expect(screen.getAllByText('＋ 追加').length).toBe(1);
  });

  it('［＋ 追加］の窓は、名前・ID・パスワード・URL と［保存］［やめる］だけ', async () => {
    const { container } = render(LoginsPane, { locale: 'ja', 初めの並び: [] });
    await fireEvent.click(await screen.findByText('＋ 追加'));
    const 欄 = container.querySelectorAll('.login-form input');
    expect(欄.length).toBe(4);
    expect([...container.querySelectorAll('.login-form button')].map((b) => b.textContent?.trim())).toEqual([
      'やめる',
      '保存',
    ]);
    // 名前が空なら、本体へ行く前に言う
    await fireEvent.click(screen.getByText('保存'));
    expect(screen.getByText('名前を入れてください')).toBeTruthy();
  });

  it('一覧の行は 名前・ID・URL と伏せ字、［写す］［渡す］［…］。パスワードは載らない', async () => {
    const { container } = render(LoginsPane, {
      locale: 'ja',
      初めの並び: [
        { id: 'a', title: '見本ショップ', username: 'user@example.com', url: 'https://example.com', 宛て: [], 聞かない: [] },
      ],
    });
    expect(await screen.findByText('見本ショップ')).toBeTruthy();
    expect(screen.getByText('user@example.com')).toBeTruthy();
    expect(screen.getByText('https://example.com')).toBeTruthy();
    expect(screen.getByText('写す')).toBeTruthy();
    expect(screen.getByText('渡す')).toBeTruthy();
    expect(container.querySelector('.mask')?.textContent).toBe('••••••••');
  });

  it('聞かずに渡しているエージェントは行に出て、［×］の 1 押しで外せる', async () => {
    聞かないを変えた.mockClear();
    render(LoginsPane, {
      locale: 'ja',
      初めの並び: [{ id: 'a', title: '見本ショップ', username: 'u', url: '', 宛て: [], 聞かない: ['見本エージェント'] }],
    });
    expect(await screen.findByText('聞かずに渡す：見本エージェント')).toBeTruthy();
    await fireEvent.click(screen.getByLabelText('見本エージェント に聞かずに渡すのをやめる（次から毎回聞く）'));
    expect(聞かないを変えた).toHaveBeenCalledWith('a', '見本エージェント', false);
  });

  it('渡すは、相手の名前を 1 回押すだけで渡る（選んでから［渡す］を押す 2 段にしない）', async () => {
    渡した.mockClear();
    const 相手 = { 種: '人' as const, 鍵: 'K1', 名: 'あお', この機械: false, つながっている: true };
    render(LoginsPane, {
      locale: 'ja',
      初めの並び: [{ id: 'a', title: '見本ショップ', username: 'u', url: '', 宛て: [], 聞かない: [] }],
      初めの候補: [相手],
      開いておく: { 渡す: 'a' },
    });
    expect(await screen.findByText('『見本ショップ』を誰に渡しますか')).toBeTruthy();
    expect(screen.getByText('名前を押すと渡します。受け取るかは相手が決めます。')).toBeTruthy();
    await fireEvent.click(screen.getByText('あお'));
    await vi.waitFor(() => expect(渡した).toHaveBeenCalledTimes(1));
    expect(渡した).toHaveBeenCalledWith('a', 相手);
    expect(await screen.findByText('あおに渡しました。受け取るかは相手が決めます')).toBeTruthy();
    expect(screen.queryByText('『見本ショップ』を誰に渡しますか')).toBeNull();
  });
});
