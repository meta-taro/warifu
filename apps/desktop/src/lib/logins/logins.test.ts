import { describe, expect, it } from 'vitest';
import type { ログイン, 渡す相手 } from '$lib/bridge';
import { MESSAGES } from '$lib/i18n/messages';
import {
  伏せ字,
  写して消す,
  名前の順,
  同じ相手,
  形を見る,
  相手を並べる,
  渡した文の鍵,
  聞かないの候補,
  記録の鍵,
  項目の上限,
  type 写す口,
} from './logins';

const 下書き = (上書き: Partial<{ title: string; username: string; password: string; url: string }> = {}) => ({
  title: '見本ショップ',
  username: 'user@example.com',
  password: 'pa55',
  url: 'https://example.com',
  ...上書き,
});

describe('しまう形', () => {
  it('名前とパスワードは要り、直すときはパスワードが空でよい', () => {
    expect(形を見る(下書き())).toBeNull();
    expect(形を見る(下書き({ title: '  ' }))).toBe('logins.bad.title');
    expect(形を見る(下書き({ password: '' }))).toBe('logins.bad.password');
    expect(形を見る(下書き({ password: '' }), true)).toBeNull();
  });

  it('名前・ID・URL に改行は入れない', () => {
    expect(形を見る(下書き({ username: 'a\nb' }))).toBe('logins.bad.line');
  });

  it('長さは UTF-16 の単位で数え、本体と同じ 1200 で止める', () => {
    expect(形を見る(下書き({ password: 'x'.repeat(項目の上限) }))).toBeNull();
    expect(形を見る(下書き({ password: 'x'.repeat(項目の上限 + 1) }))).toBe('logins.bad.long');
    // 絵文字は 2 単位
    expect(形を見る(下書き({ title: '😀'.repeat(600) }))).toBe('logins.bad.long');
  });
});

describe('並び', () => {
  const l = (title: string): ログイン => ({ id: title, title, username: '', url: '', 宛て: [], 聞かない: [] });

  it('名前の順（大文字・小文字を分けない）', () => {
    expect(名前の順([l('b'), l('A'), l('c')]).map((x) => x.title)).toEqual(['A', 'b', 'c']);
  });

  it('渡す相手は 1 本：つながっている人 → つながっていない人 → この PC のエージェント → ほかの PC のエージェント', () => {
    const 相手 = (種: '人' | 'エージェント', 名: string, この機械: boolean, つながっている: boolean): 渡す相手 => ({
      種,
      鍵: `K-${名}`,
      名,
      この機械,
      つながっている,
    });
    const 並び = 相手を並べる([
      相手('エージェント', 'よその見本', false, true),
      相手('人', 'たま', false, false),
      相手('エージェント', '見本', true, true),
      相手('人', 'あお', false, true),
    ]);
    expect(並び.map((a) => a.名)).toEqual(['あお', 'たま', '見本', 'よその見本']);
    expect(同じ相手(並び[0], 並び[0])).toBe(true);
    expect(同じ相手(null, 並び[0])).toBe(false);
  });

  it('毎回聞かずに渡すの候補は、この PC のエージェントと、もう印のあるもの', () => {
    const 一件: ログイン = { ...l('x'), 聞かない: ['昔の見本'], 宛て: ['見本'] };
    expect(聞かないの候補(['見本', '別'], 一件)).toEqual(['別', '昔の見本', '見本'].sort((a, b) => a.localeCompare(b)));
  });
});

describe('文言', () => {
  it('つながっていない相手には「つながったら届きます」と 1 行で言う', () => {
    const 人: 渡す相手 = { 種: '人', 鍵: 'K', 名: 'あお', この機械: false, つながっている: false };
    expect(渡した文の鍵(人, false)).toBe('logins.give.queued');
    expect(MESSAGES.ja['logins.give.queued']).toBe('{who}さんは今つながっていません。つながったら届きます');
    expect(渡した文の鍵({ ...人, つながっている: true }, true)).toBe('logins.give.sent');
    expect(渡した文の鍵({ ...人, 種: 'エージェント', この機械: true }, true)).toBe('logins.give.sentAgent');
  });

  it('記録の「何」は、知らないものも文にできる', () => {
    expect(記録の鍵('渡した')).toBe('logins.log.gave');
    expect(記録の鍵('聞かずに渡した')).toBe('logins.log.gaveNoAsk');
    expect(記録の鍵('未知')).toBe('logins.log.other');
  });

  it('空の帳の 1 文と、ボタンの名は決めたとおり', () => {
    expect(MESSAGES.ja['logins.empty']).toBe('ID とパスワードをしまっておけます。しまったものは、人やエージェントに渡せます。');
    expect(MESSAGES.ja['logins.add']).toBe('＋ 追加');
    expect(MESSAGES.ja['logins.menu.noAsk']).toBe('このエージェントには毎回聞かずに渡す');
    expect(伏せ字).not.toMatch(/[A-Za-z0-9]/);
  });
});

describe('写して消す', () => {
  function 箱(読める = true) {
    const 中 = { 字: '' };
    const 口: 写す口 = {
      書く: async (字) => {
        中.字 = 字;
      },
      読む: async () => (読める ? 中.字 : null),
    };
    let 予定: (() => void) | null = null;
    const あとで = (f: () => void) => {
      予定 = f;
    };
    const 進める = async () => {
      予定?.();
      await new Promise((r) => setTimeout(r, 0));
    };
    return { 中, 口, あとで, 進める };
  }

  it('30 秒たったら、まだそのパスワードなら消す', async () => {
    const b = 箱();
    await 写して消す(b.口, 'pa55', 30, b.あとで);
    expect(b.中.字).toBe('pa55');
    await b.進める();
    expect(b.中.字).toBe('');
  });

  it('人がそのあとほかのものを写していたら、触らない', async () => {
    const b = 箱();
    await 写して消す(b.口, 'pa55', 30, b.あとで);
    b.中.字 = '別のもの';
    await b.進める();
    expect(b.中.字).toBe('別のもの');
  });

  it('読めない WebView では、確かめずに消す', async () => {
    const b = 箱(false);
    await 写して消す(b.口, 'pa55', 30, b.あとで);
    await b.進める();
    expect(b.中.字).toBe('');
  });
});
