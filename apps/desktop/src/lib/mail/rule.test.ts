import { describe, expect, it } from 'vitest';
import { 案を確かめる, 抽出を読む, 抜いてみる, 目印を読む, 目印が当たるか, この送り元の規則, 種類の形が正しい } from './rule';

describe('種類の形（warifu-read の Kind と同じ）', () => {
  it('英小文字・数字・点。点は区切りにだけ', () => {
    expect(種類の形が正しい('invoice')).toBe(true);
    expect(種類の形が正しい('ci.failure2')).toBe(true);
    expect(種類の形が正しい('Invoice')).toBe(false);
    expect(種類の形が正しい('請求')).toBe(false);
    expect(種類の形が正しい('.x')).toBe(false);
    expect(種類の形が正しい('a..b')).toBe(false);
    expect(種類の形が正しい('a'.repeat(65))).toBe(false);
  });
});

describe('目印と抽出の読み方', () => {
  it('目印は 1 行 1 つ、空行は捨てる', () => {
    expect(目印を読む(' 請求書 \n\n合計\n')).toEqual(['請求書', '合計']);
  });

  it('抽出は「名前 = 目印の語」。= の無い行は読めない行として返す', () => {
    expect(抽出を読む('金額 = 合計\n\n期限=支払期限：\nだめな行')).toEqual({
      抽出: [
        { 名: '金額', 後ろ: '合計', まで: null },
        { 名: '期限', 後ろ: '支払期限：', まで: null }
      ],
      読めない行: [4]
    });
  });

  it('名前か目印の語が空なら読めない', () => {
    expect(抽出を読む(' = 合計\n金額 = ').読めない行).toEqual([1, 2]);
  });
});

describe('本文で試す（Rust の Extract::apply と同じ取り方）', () => {
  const 本文 = '請求書\n合計 12,000 円\n支払期限：12/31\n合計 99 円\n';
  it('最初の 1 か所の後ろを、行末まで取って前後の空白を落とす', () => {
    expect(抜いてみる(本文, [{ 名: '金額', 後ろ: '合計', まで: null }])).toEqual([{ 名: '金額', 値: '12,000 円' }]);
  });
  it('見つからなければ空のまま（埋めない）', () => {
    expect(抜いてみる(本文, [{ 名: '件', 後ろ: '注文番号', まで: null }])).toEqual([{ 名: '件', 値: '' }]);
  });
  it('目印は全部入っているときだけ当たる', () => {
    expect(目印が当たるか(本文, ['請求書', '合計'])).toBe(true);
    expect(目印が当たるか(本文, ['請求書', '領収書'])).toBe(false);
    expect(目印が当たるか(本文, [])).toBe(true);
  });
});

describe('案を確かめる', () => {
  const 入力 = {
    送信元: 'billing@example.com',
    種類: 'invoice',
    優先度: 'High' as const,
    要判断: true,
    目印: '請求書',
    抽出: '金額 = 合計'
  };

  it('揃っていれば、画面から本体へ渡す形にする', () => {
    expect(案を確かめる(入力)).toEqual({
      ok: true,
      案: {
        送信元: 'billing@example.com',
        種類: 'invoice',
        優先度: 'High',
        要判断: true,
        目印: ['請求書'],
        抽出: [{ 名: '金額', 後ろ: '合計', まで: null }]
      }
    });
  });

  it('種類の形が違えば、その訳の鍵を返す', () => {
    expect(案を確かめる({ ...入力, 種類: '請求' })).toEqual({ ok: false, 鍵: 'mail.rule.err.kind' });
  });

  it('抜く項目が 1 つも無ければ断る（structured で何も読めない規則になる）', () => {
    expect(案を確かめる({ ...入力, 抽出: '' })).toEqual({ ok: false, 鍵: 'mail.rule.err.noExtract' });
  });

  it('読めない抽出の行があれば断る', () => {
    expect(案を確かめる({ ...入力, 抽出: '金額 = 合計\nだめ' })).toEqual({ ok: false, 鍵: 'mail.rule.err.extract' });
  });

  it('タブや改行を含む語は断る（保存した規則を割らない）', () => {
    expect(案を確かめる({ ...入力, 抽出: '金額 = 合\t計' })).toEqual({ ok: false, 鍵: 'mail.rule.err.control' });
  });
});

describe('この送り元の規則', () => {
  it('送り元が同じものだけ、並びの順で', () => {
    const 行 = (番号: number, 送信元: string) => ({ 番号, 送信元, 種類: 'x', 優先度: 'Normal' as const, 要判断: false, 目印: [], 抽出: [] });
    expect(この送り元の規則([行(0, 'a@x'), 行(1, 'b@x'), 行(2, 'a@x')], 'a@x').map((r) => r.番号)).toEqual([0, 2]);
  });
});
