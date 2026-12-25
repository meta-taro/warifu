// @vitest-environment jsdom
//
// **会話欄の部品の試験**（計画 1-D・0.1.42）。
// 判断は純粋な部品（`./bubble`・`./name`・`./draft`・`./mention`）が持ち、そちらにも試験がある。
// ここで見るのは、**組んだ画面に、その判断がそのまま出るか**（spec 00 S00-12・02 S02-2／S02-8・D107）。
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

import type { 会話行 } from '$lib/meeting/announce';
import { MESSAGES } from '$lib/i18n/messages';
import ChatPanel from './ChatPanel.svelte';

const ja = MESSAGES.ja;
const 鍵 = (c: string) => c.repeat(52);

const 素 = {
  locale: 'ja' as const,
  会話: [] as 会話行[],
  届く先がある: true,
  会議中: true,
  この機械の人数: 0,
  送る: () => {},
  届く先: ['山田さん'],
};

// jsdom は要素の scrollTo を持たない（欄を底へ送るのに使う）
beforeAll(() => {
  Element.prototype.scrollTo = () => {};
});
afterEach(cleanup);

const 打つ欄 = () => screen.getByRole('textbox') as HTMLTextAreaElement;
const 打つ = async (文: string) => {
  await fireEvent.input(打つ欄(), { target: { value: 文 } });
};

describe('ChatPanel', () => {
  it('見ているルームの印を渡すと、見出しに一覧と同じ番号と色を出し、渡さなければ吹き出しのまま', () => {
    // 0.1.76：左の一覧で「青の 3 番」と呼べても、開いた先の見出しで確かめられなかった
    const { container } = render(ChatPanel, {
      ...素,
      見出しの形: { アイコン: 'star', 色: 'blue', 番号: '3' },
    });
    const 形 = container.querySelector('h2 .見出しの形') as HTMLElement;
    expect(形).not.toBeNull();
    expect(形.textContent).toContain('3');
    expect(形.getAttribute('style') ?? '').toContain('color');
    cleanup();
    const 素のまま = render(ChatPanel, 素);
    expect(素のまま.container.querySelector('h2 .見出しの形')).toBeNull();
  });

  it('5,000 行あっても新しい 300 行だけ描き、［前を読む］で 300 行ずつ足す', async () => {
    // 11-13、人数の多いルームでは数日で 5,000 行になり、全部を吹き出しにしていた
    const 多い: 会話行[] = Array.from({ length: 5000 }, (_, n) => ({
      who: '山田さん',
      body: `行 ${n}`,
      mine: false,
    }));
    const 始め = performance.now();
    const { container } = render(ChatPanel, { ...素, 会話: 多い });
    const 掛かった = performance.now() - 始め;
    expect(container.querySelectorAll('.bubble').length).toBe(300);
    expect(screen.getByText('行 4999')).toBeTruthy();
    expect(screen.queryByText('行 4699')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '前の 300 件を読む' }));
    expect(container.querySelectorAll('.bubble').length).toBe(600);
    expect(screen.getByText('行 4400')).toBeTruthy();
    console.log(`5,000 行を渡して描き終えるまで ${Math.round(掛かった)} ms（jsdom）`);
    // 確かめているのは描く行の数で、速さではない。全部の試験を並べて流すと jsdom が混み、
    // 時間帯の地を足す前から既定の 5 秒の際（5.2 秒）にいた
  }, 20_000);

  it('本文の #語 を押すと、描く範囲（新しい 300 行）より前の行までそのタグで絞って出す', async () => {
    // 朝の決まった報告を、夕方に探せなかった（絞りが描く範囲にしか効かなかった）
    const 会話: 会話行[] = [
      { who: '集計の席', body: '#朝の統計 朝の数です', mine: false },
      ...Array.from({ length: 400 }, (_, n) => ({ who: '山田さん', body: `雑談 ${n}`, mine: false })),
      { who: '集計の席', body: '#朝の統計 夕方の数です', mine: false },
    ];
    const { container } = render(ChatPanel, { ...素, 会話 });
    // 絞る前は、朝の行は描く範囲の外
    expect(screen.queryByText(/朝の数です/)).toBeNull();
    const 札 = container.querySelectorAll<HTMLButtonElement>('button.hashtag');
    expect(札.length).toBe(1);
    await fireEvent.click(札[0]);
    expect(screen.getByText(/朝の数です/)).toBeTruthy();
    expect(screen.getByText(/夕方の数です/)).toBeTruthy();
    expect(container.querySelectorAll('.bubble').length).toBe(2);
  });

  it('発言ごとに［コピー］があり、押すと本文をそのまま写して「コピーしました」と出る', async () => {
    // 11-11、発言の字を写す手が無かった（選んで写すと名前や時刻まで混ざる）
    const 写した: string[] = [];
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText: (s: string) => (写した.push(s), Promise.resolve()) },
      configurable: true,
    });
    render(ChatPanel, {
      ...素,
      会話: [{ who: '山田さん', body: '見て https://example.com\n2 行目', mine: false }],
    });
    await fireEvent.click(screen.getByRole('button', { name: ja['chat.copy'] }));
    expect(写した).toEqual(['見て https://example.com\n2 行目']);
    expect(await screen.findByText(ja['chat.copied'])).toBeTruthy();
  });

  it('返信の行には、元の発言の名前と頭を添える（番号ではなく、どの発言か分かる）', () => {
    // 11-11、エージェントが「#999」と書いて返していて、人にはどの発言のことか分からなかった
    render(ChatPanel, {
      ...素,
      会話: [
        { who: '山田さん', body: '見積を確かめてください', mine: false, 印: 'a'.repeat(64) },
        { who: '佐藤さん', body: '確かめました', mine: false, 印: 'b'.repeat(64), 返信先: 'a'.repeat(64) },
        { who: '佐藤さん', body: '前のは', mine: false, 印: 'c'.repeat(64), 返信先: 'd'.repeat(64) },
      ],
    });
    const 添え = screen.getAllByRole('button', { name: new RegExp(ja['chat.reply.jump']) });
    expect(添え[0].textContent).toContain('山田さん');
    expect(添え[0].textContent).toContain('見積を確かめてください');
    expect(screen.getByText(ja['chat.reply.gone'])).toBeTruthy();
  });

  it('画像の行への返信は、元の差出人と［画像］を添える（文字が無くても空にしない）', () => {
    // 0.1.60、画像の行にも印が付き、返信できるようになった
    render(ChatPanel, {
      ...素,
      会話: [
        { who: '山田さん', body: '', 画像: 'blob:x', mine: false, 印: 'e'.repeat(64) },
        { who: '佐藤さん', body: '見ました', mine: false, 印: 'f'.repeat(64), 返信先: 'e'.repeat(64) },
      ],
    });
    const 添え = screen.getByRole('button', { name: new RegExp(ja['chat.reply.jump']) });
    expect(添え.textContent).toContain('山田さん');
    expect(添え.textContent).toContain(ja['chat.reply.image']);
  });

  it('［返信］を押して送ると、その発言の印を返信先として渡し、送ったら返信をやめる', async () => {
    const 送った: [string, boolean, string | undefined][] = [];
    render(ChatPanel, {
      ...素,
      送る: (b: string, 承知: boolean, 先?: string) => 送った.push([b, 承知, 先]),
      会話: [{ who: '山田さん', body: '見積を確かめてください', mine: false, 印: 'a'.repeat(64) }],
    });
    await fireEvent.click(screen.getByRole('button', { name: ja['chat.reply'] }));
    expect(screen.getByText(/見積を確かめてください/, { selector: '.replying *' })).toBeTruthy();
    await 打つ('確かめました');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(送った).toEqual([['確かめました', false, 'a'.repeat(64)]]);
    expect(document.querySelector('.replying')).toBeNull();
  });

  it('@ の候補に、このルームで話した席の名前も出る（機械の名前だけにしない）', async () => {
    // 11-12、候補が届く先（機械ごと）だけで、呼びたい席の名前が出なかった
    render(ChatPanel, {
      ...素,
      届く先: ['ドスパラ'],
      会話: [
        { who: 'x', 顔の種: 'PLANKEYAAAAA…（Plan（PC-B））', body: 'はい', mine: false },
        { who: 'y', 顔の種: 'EKBN2GCQO35W…（sshboard（mac air））', body: 'はい', mine: false },
      ],
    });
    await 打つ('@');
    const 候補 = screen.getAllByRole('option').map((b) => b.textContent);
    expect(候補).toContain('@Plan（PC-B）');
    expect(候補).toContain('@sshboard（mac air）');
    expect(候補).toContain('@ドスパラ');
  });

  it('見出しは「文字で話す」ではなく、宛先を名乗る', () => {
    render(ChatPanel, { ...素, 宛先: { 鍵: 'chat.to.room', 値: { name: '開発', n: 3 } } });
    expect(screen.getByRole('heading').textContent).toContain('開発（3 人）へ');
    expect(screen.queryByText(ja['chat.title'])).toBeNull();
  });

  it('名簿に名前のある相手は、行の鍵の頭ではなく名前で出る（生の鍵を見せない）', () => {
    const 相手 = 鍵('K');
    render(ChatPanel, {
      ...素,
      会話: [{ who: 相手.slice(0, 8), 顔の種: 相手, body: 'こんにちは', mine: false }],
      画面での名簿: { [相手]: '山田さん' },
    });
    expect(screen.getByText('山田さん', { selector: 'b' })).toBeTruthy();
    expect(document.body.textContent).not.toContain(相手.slice(0, 8));
  });

  it('自分の発言は右・ほかの機械からは左・知らせは吹き出しにせず、エージェントには字で印を付ける', () => {
    const { container } = render(ChatPanel, {
      ...素,
      会話: [
        { who: 'わたし', body: '送った', mine: true },
        { who: '山田さん', body: '届いた', mine: false },
        { who: '', body: '山田さんが入りました', mine: false, system: true },
        { who: 'dev', body: '調べます', mine: true, agent: true },
      ],
    });
    const 行 = (文: string) => screen.getByText(文).closest('.line') as HTMLElement;
    expect(行('送った').classList.contains('right')).toBe(true);
    expect(行('届いた').classList.contains('right')).toBe(false);
    expect(行('山田さんが入りました').classList.contains('system')).toBe(true);
    expect(container.querySelectorAll('.bubble').length).toBe(3);
    expect(行('調べます').querySelector('.kind')?.textContent).toBe(ja['avatar.owner.agent']);
  });

  it('発言のマークダウンは表や見出しとして見せ、タグは字のまま出す（0.1.44）', () => {
    const { container } = render(ChatPanel, {
      ...素,
      会話: [
        {
          who: '山田さん',
          body: '## 題\n\n| 問い | 場所 |\n|---|---|\n| 仕様 | **試験書** |\n\n<img src=x onerror=alert(1)>',
          mine: false,
        },
      ],
    });
    const 吹き出し = container.querySelector('.bubble') as HTMLElement;
    expect(吹き出し.querySelector('table td strong')?.textContent).toBe('試験書');
    expect(吹き出し.textContent).not.toContain('|---|');
    // 届いた文で要素を作らない
    expect(吹き出し.querySelector('img')).toBeNull();
    expect(吹き出し.textContent).toContain('<img src=x onerror=alert(1)>');
  });

  it('Enter で前後の空白を落として送り、欄を空ける。届く先が無ければ送る押し所は押せない', async () => {
    const 送る = vi.fn();
    const { rerender } = render(ChatPanel, { ...素, 送る });
    await 打つ('  こんにちは  ');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(送る).toHaveBeenCalledWith('こんにちは', false);
    expect(打つ欄().value).toBe('');

    await rerender({ ...素, 送る, 届く先がある: false });
    await 打つ('まだ送らない');
    const 押し所 = screen.getAllByRole('button').find((b) => b.closest('.say') && !b.classList.contains('attach'));
    expect((押し所 as HTMLButtonElement).disabled).toBe(true);
  });

  it('部屋の誰にも当たらない @ で送ると、送ったうえで見当たらないと言い、近い名を出す', async () => {
    // 12-03。居ない名で呼んでも何も言われず、返事が来ないのを「相手が黙っている」と読み違えた
    const 送る = vi.fn();
    const { rerender } = render(ChatPanel, { ...素, 送る, 届く先: ['山田さん', 'かみやま'], 部屋: 'A' });
    await 打つ('@かみかみ 見てください');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(送る).toHaveBeenCalledWith('@かみかみ 見てください', false);
    const 注意 = screen.getByRole('status');
    expect(注意.textContent).toContain(ja['chat.mention.missing'].replace('{who}', '@かみかみ'));
    expect(注意.textContent).toContain('@かみやま');

    // 当たる名で送れば、注意は消える
    await 打つ('@山田さん 見てください');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(screen.queryByRole('status')).toBeNull();

    // 別の部屋へ持ち越さない
    await 打つ('@かみかみ もう一度');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(screen.getByRole('status')).toBeTruthy();
    await rerender({ ...素, 送る, 届く先: ['山田さん', 'かみやま'], 部屋: 'B' });
    expect(screen.queryByRole('status')).toBeNull();
  });

  it('部屋を替えても打ちかけの文は混ざらず、戻れば前の文が出る', async () => {
    const { rerender } = render(ChatPanel, { ...素, 部屋: 'A' });
    await 打つ('A に書きかけ');
    await rerender({ ...素, 部屋: 'B' });
    expect(打つ欄().value).toBe('');
    await 打つ('B に書きかけ');
    await rerender({ ...素, 部屋: 'A' });
    expect(打つ欄().value).toBe('A に書きかけ');
  });

  it('@ で呼んでも届く先は変わらないと言い、呼ばれた行にだけ「あなた宛て」が付く', async () => {
    render(ChatPanel, {
      ...素,
      自分の呼ばれる名: ['わたし'],
      会話: [
        { who: '山田さん', body: '@わたし 見てください', mine: false },
        { who: '山田さん', body: 'みなさんへ', mine: false },
      ],
    });
    expect(screen.getAllByText(ja['chat.mention.me']).length).toBe(1);
    expect(screen.getByText('みなさんへ').closest('.line')?.classList.contains('to-me')).toBe(false);

    await 打つ('@山田さん お願いします');
    expect(screen.getByText(/@山田さん を呼びます（ルームの全員に見えます）/)).toBeTruthy();
  });

  it('呼ばれた行にだけ［受けました］を出して押せば返し、自分が呼んだ行には受けた／まだを出す（D130・0.1.44）', async () => {
    const 受ける = vi.fn();
    const 分 = 60_000;
    const 今 = Date.now();
    render(ChatPanel, {
      ...素,
      受ける,
      自分の呼ばれる名: ['わたし'],
      会話: [
        { who: '山田さん', body: '@わたし 見積を見てください', mine: false, 印: 'aa' },
        { who: '山田さん', body: 'みなさんへ', mine: false, 印: 'bb' },
        { who: 'わたし', body: '@山田さん 受注です', mine: true, 印: 'cc', 時: 今 - 40 * 分 },
        {
          who: 'わたし',
          body: '@山田さん 請求です',
          mine: true,
          印: 'dd',
          時: 今,
          受け: [{ 誰: '山田さん', 方: '押した', 時: 今 }],
        },
      ],
    });
    const 押し所 = screen.getAllByRole('button', { name: ja['chat.ack.press'] });
    expect(押し所).toHaveLength(1);
    await fireEvent.click(押し所[0]);
    expect(受ける).toHaveBeenCalledWith('aa', undefined);
    // 10 分を過ぎた「まだ」は注意の色で、呼んだ相手の名と次の手も字で言う（12-07）
    const まだ = screen.getByText('@山田さん がまだ受けていない（40 分）。送り直すか、人に知らせてください');
    expect(まだ.classList.contains('none')).toBe(true);
    expect(screen.getByText('山田さん が受けた')).toBeTruthy();
  });

  it('秘密らしいものは、すぐ送らずに確かめる。直すなら欄に残り、「それでも送る」で初めて送る（0.1.42）', async () => {
    // 割符の会話は送ったら消せない（P2P）。止められるのは送る前だけ
    const 送る = vi.fn();
    render(ChatPanel, { ...素, 送る });
    const 値 = '0f1e2d3c4b5a6978'.repeat(4);
    await 打つ(`TOKEN=${値}`);
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });

    expect(送る).not.toHaveBeenCalled();
    expect(打つ欄().value).toBe(`TOKEN=${値}`);
    const 確かめ = screen.getByRole('alert');
    expect(確かめ.textContent).toContain('取り消せません');
    // 値は確かめの文に繰り返さない
    expect(確かめ.textContent).not.toContain(値);

    await fireEvent.click(screen.getByRole('button', { name: ja['chat.secret.send'] }));
    expect(送る).toHaveBeenCalledWith(`TOKEN=${値}`, true);
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it('秘密らしいものを見つけても「送らずに直す」なら送らず、欄に残す', async () => {
    const 送る = vi.fn();
    render(ChatPanel, { ...素, 送る });
    await 打つ('ghp_' + 'aZ3kQ9mX7pL2'.repeat(3));
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    await fireEvent.click(screen.getByRole('button', { name: ja['chat.secret.cancel'] }));
    expect(送る).not.toHaveBeenCalled();
    expect(screen.queryByRole('alert')).toBeNull();
    expect(打つ欄().value).toContain('ghp_');
  });

  it('秘密らしいものが無ければ、確かめずにそのまま送る', async () => {
    const 送る = vi.fn();
    render(ChatPanel, { ...素, 送る });
    await 打つ('commit 9085f6a を push しました');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(送る).toHaveBeenCalledWith('commit 9085f6a を push しました', false);
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it('暴言は ＊ で伏せた文を見せてから送る。［やめて直す］なら送らず、打った文は欄に残す（0.1.69）', async () => {
    localStorage.clear();
    const 送る = vi.fn();
    render(ChatPanel, { ...素, 送る });
    await 打つ('ふざけるなバカ');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    expect(送る).not.toHaveBeenCalled();
    expect(screen.getByRole('alert').textContent).toContain('ふざけるな＊＊');

    await fireEvent.click(screen.getByRole('button', { name: ja['chat.confirm.cancel'] }));
    expect(送る).not.toHaveBeenCalled();
    expect(打つ欄().value).toBe('ふざけるなバカ');

    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    await fireEvent.click(screen.getByRole('button', { name: ja['chat.confirm.sendMasked'] }));
    expect(送る).toHaveBeenCalledWith('ふざけるな＊＊', false);
  });

  it('「送る前に毎回確かめる」を入れていれば、暴言が無くても確かめてから送る（0.1.69）', async () => {
    localStorage.setItem('warifu-confirm-send', '1');
    try {
      const 送る = vi.fn();
      render(ChatPanel, { ...素, 送る });
      await 打つ('よろしくお願いします');
      await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
      expect(送る).not.toHaveBeenCalled();
      const 確かめ = screen.getByRole('alert');
      await fireEvent.click(within(確かめ).getByRole('button', { name: ja['chat.confirm.send'] }));
      expect(送る).toHaveBeenCalledWith('よろしくお願いします', false);
    } finally {
      localStorage.clear();
    }
  });

  it('長い発言だけ畳み、［もっと見る］で開いて［たたむ］で戻る（0.1.42）', async () => {
    const { container } = render(ChatPanel, {
      ...素,
      会話: [
        { who: '山田さん', body: 'あ'.repeat(500), mine: false },
        { who: '山田さん', body: '短い', mine: false },
      ],
    });
    const 吹き出し = container.querySelectorAll('.bubble');
    expect(吹き出し[0].classList.contains('folded')).toBe(true);
    expect(吹き出し[1].classList.contains('folded')).toBe(false);
    const 開く = screen.getByRole('button', { name: ja['chat.more'] });
    expect(screen.getAllByRole('button', { name: ja['chat.more'] })).toHaveLength(1);
    expect(開く.getAttribute('aria-expanded')).toBe('false');

    await fireEvent.click(開く);
    expect(container.querySelectorAll('.bubble')[0].classList.contains('folded')).toBe(false);
    const 閉じる = screen.getByRole('button', { name: ja['chat.less'] });
    expect(閉じる.getAttribute('aria-expanded')).toBe('true');

    await fireEvent.click(閉じる);
    expect(container.querySelectorAll('.bubble')[0].classList.contains('folded')).toBe(true);
  });
});

describe('ChatPanel の画像（0.1.62）', () => {
  const 絵 = (印: string, extra: Partial<会話行> = {}): 会話行 => ({
    who: '山田さん',
    body: '',
    画像: `blob:${印}`,
    mine: false,
    at: '10:00',
    時: 0,
    印,
    ...extra,
  });

  it('同じ人の画像の連投は 1 つの行に横並びで出し、1 枚ずつ印と返信の押し所を持つ', () => {
    const { container } = render(ChatPanel, {
      ...素,
      会話: [{ who: '山田さん', body: '写真です', mine: false, at: '10:00', 時: 0, 印: 'T' }, 絵('A'), 絵('B'), 絵('C')],
    });
    expect(container.querySelectorAll('.line').length).toBe(1);
    const 並び = container.querySelector('.pics');
    expect(並び?.querySelectorAll('img').length).toBe(3);
    expect([...container.querySelectorAll('.thumb')].map((t) => t.getAttribute('data-mark'))).toEqual(['A', 'B', 'C']);
    expect(container.querySelectorAll('.thumb-reply').length).toBe(3);
    expect(container.querySelector('.bubble')?.textContent).toContain('写真です');
  });

  it('1 枚だけなら今の見た目のまま（吹き出しの中に出す）', () => {
    const { container } = render(ChatPanel, { ...素, 会話: [絵('A')] });
    expect(container.querySelector('.pics')).toBeNull();
    expect(container.querySelector('.bubble img')).toBeTruthy();
  });

  it('画像を添えて文字と一緒に送ると、文字 → 画像の順に 1 つずつ送り、添えは消える', async () => {
    URL.createObjectURL = (() => { let n = 0; return () => `blob:見本${n++}`; })();
    URL.revokeObjectURL = () => {};
    const 順: string[] = [];
    const 送る = vi.fn(async (body: string) => {
      順.push(`文字:${body}`);
    });
    const 画像を送る = vi.fn(async (f: File) => {
      await new Promise((r) => setTimeout(r, 5));
      順.push(`画像:${f.name}`);
    });
    const { container } = render(ChatPanel, { ...素, 送る, 画像を送る });
    const 口 = container.querySelector('input[type=file]') as HTMLInputElement;
    const files = [new File(['1'], '1.png', { type: 'image/png' }), new File(['2'], '2.png', { type: 'image/png' })];
    Object.defineProperty(口, 'files', { value: files, configurable: true });
    await fireEvent.change(口);
    expect(container.querySelectorAll('.attached li').length).toBe(2);
    // 1 枚外す
    await fireEvent.click(screen.getAllByRole('button', { name: /この画像を外す/ })[1]);
    expect(container.querySelectorAll('.attached li').length).toBe(1);
    await 打つ('見てください');
    await fireEvent.keyDown(打つ欄(), { key: 'Enter' });
    await vi.waitFor(() => expect(順).toEqual(['文字:見てください', '画像:1.png']));
    expect(container.querySelector('.attached')).toBeNull();
  });

  it('文字が無くても、添えた画像があれば送れる', async () => {
    URL.createObjectURL = (() => { let n = 0; return () => `blob:見本${n++}`; })();
    URL.revokeObjectURL = () => {};
    const 送る = vi.fn();
    const 画像を送る = vi.fn();
    const { container } = render(ChatPanel, { ...素, 送る, 画像を送る });
    const 口 = container.querySelector('input[type=file]') as HTMLInputElement;
    Object.defineProperty(口, 'files', { value: [new File(['1'], '1.png', { type: 'image/png' })], configurable: true });
    await fireEvent.change(口);
    const 押し所 = screen.getAllByRole('button').find((b) => b.closest('.say') && !b.classList.contains('attach')) as HTMLButtonElement;
    expect(押し所.disabled).toBe(false);
    await fireEvent.click(押し所);
    await vi.waitFor(() => expect(画像を送る).toHaveBeenCalledTimes(1));
    expect(送る).not.toHaveBeenCalled();
  });
});

describe('ChatPanel の反応と顔（0.1.63）', () => {
  it('付いている反応を吹き出しの下に数で出し、自分の札は押すと外す。押し所から組を選んで付ける', async () => {
    // 0.1.63、受け取った席が「読んだ・やる」を軽く返す道が無く、送った側は 1 時間止まった
    const 反応する = vi.fn();
    const 行: 会話行 = {
      who: '山田さん',
      body: '写真を 16 枚送ります',
      mine: false,
      印: 'a'.repeat(64),
      反応: [
        { 種: 'ok', 誰: '佐藤さん', 鍵: 'S:', 自分: false },
        { 種: 'ok', 誰: 'わたし', 鍵: 'M:', 自分: true },
        { 種: 'brand_new', 誰: '未来の版', 鍵: 'F:', 自分: false },
      ],
    };
    const { container } = render(ChatPanel, { ...素, 会話: [行], 反応する });
    const 札 = screen.getByRole('button', { name: /承知しました 2/ });
    expect(札.getAttribute('aria-pressed')).toBe('true');
    expect(札.getAttribute('title')).toContain('佐藤さん・わたし');
    // 知らない種は出さない
    expect(container.querySelectorAll('.reacts .react').length).toBe(1);
    await fireEvent.click(札);
    expect(反応する).toHaveBeenLastCalledWith('a'.repeat(64), 'ok', false);
    // 押し所を開くと 6 つ並び、選ぶと付けて閉じる
    await fireEvent.click(screen.getByRole('button', { name: ja['chat.react.add'] }));
    const 組 = container.querySelectorAll('.react-pick .react');
    expect(組.length).toBe(7);
    await fireEvent.click(screen.getByRole('button', { name: ja['chat.react.on_it'] }));
    expect(反応する).toHaveBeenLastCalledWith('a'.repeat(64), 'on_it', true);
    expect(container.querySelector('.react-pick')).toBeNull();
  });

  it('差出人の顔は 28px で出す（小さくて見分けられなかった）', () => {
    const { container } = render(ChatPanel, {
      ...素,
      会話: [{ who: '山田さん', 顔の種: 鍵('A'), body: 'こんにちは', mine: false }],
    });
    const 顔 = container.querySelector('.line .head .face') as HTMLElement | null;
    expect(顔).not.toBeNull();
    expect(顔?.getAttribute('width')).toBe('28');
  });
});
