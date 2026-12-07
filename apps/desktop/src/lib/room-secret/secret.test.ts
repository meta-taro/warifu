import { describe, expect, it } from 'vitest';
import type { 預け物, 預け物の相手 } from '$lib/bridge';
import { 伏せ字, 宛先の札, 宛先を切り替える, 形を見る, 見せる分, 記録の言い方, 選んでいるか } from './secret';

const 席: 預け物の相手 = { 種: '席', 鍵: 'K1', 名: 'shopapp' };
const 人: 預け物の相手 = { 種: '人', 鍵: 'K2', 名: 'はなこ' };

const 預 = (部屋: string, 名前: string, 自分が預けた: boolean): 預け物 => ({
  部屋,
  部屋の名: '',
  id: `${部屋}-${名前}`,
  名前,
  目的: '試し',
  預けた人: 'たろう',
  宛先: [席],
  預けた日: '2026-12-07',
  版: 1,
  自分が預けた,
});

describe('形を見る', () => {
  it('本体と同じ決まりで、押す前に言う', () => {
    expect(形を見る('shop-develop/admin', '試しの管理画面', 'pa$$ word!', [席])).toBeNull();
    expect(形を見る('a b', '目的', 'v', [席])).toBe('secret.bad.name');
    expect(形を見る('', '目的', 'v', [席])).toBe('secret.bad.name');
    expect(形を見る('k', '  ', 'v', [席])).toBe('secret.bad.purpose');
    expect(形を見る('k', '目的', 'a\nb', [席])).toBe('secret.bad.value');
    expect(形を見る('k', '目的', '', [席])).toBe('secret.bad.value');
    expect(形を見る('k', '目的', 'v', [])).toBe('secret.bad.to');
  });
});

describe('一覧', () => {
  it('部屋を指せばその部屋の分、指さなければ自分が預けた分（部屋をまたぐ）', () => {
    const 全部 = [預('R2', 'b', true), 預('R1', 'z', false), 預('R1', 'a', true)];
    expect(見せる分(全部, 'R1').map((s) => s.名前)).toEqual(['a', 'z']);
    expect(見せる分(全部, null).map((s) => `${s.部屋}/${s.名前}`)).toEqual(['R1/a', 'R2/b']);
  });

  it('宛先は人と席を見分けて 1 行に', () => {
    expect(宛先の札([人, 席], '席')).toBe('はなこ・shopapp（席）');
  });

  it('伏せ字は値の長さを漏らさない', () => {
    expect(伏せ字.length).toBe(8);
  });
});

describe('宛先の選び', () => {
  it('押すたびに入れる・外す', () => {
    let 選んだ = 宛先を切り替える([], 席);
    expect(選んでいるか(選んだ, 席)).toBe(true);
    選んだ = 宛先を切り替える(選んだ, 人);
    expect(選んだ).toHaveLength(2);
    選んだ = 宛先を切り替える(選んだ, 席);
    expect(選んでいるか(選んだ, 席)).toBe(false);
    // 同じ機械の同じ名でも、人と席は別
    expect(選んでいるか([{ 種: '人', 鍵: 'K1', 名: 'shopapp' }], 席)).toBe(false);
  });
});

describe('見た記録', () => {
  it('エージェントの取り出しには、押した人を添える', () => {
    expect(記録の言い方({ 何: '取り出した', 誰: 'shopapp', 押した: 'たろう', いつ: '12-07 15:00' })).toEqual({
      鍵: 'secret.log.took',
      値: { who: 'shopapp', pressed: 'たろう', what: '取り出した', when: '12-07 15:00' },
    });
    expect(記録の言い方({ 何: '見た', 誰: 'たろう', 押した: '', いつ: '' }).鍵).toBe('secret.log.saw');
    expect(記録の言い方({ 何: '断った', 誰: 'shopapp', 押した: 'たろう', いつ: '' }).鍵).toBe('secret.log.refused');
  });
});
