import { describe, expect, it } from 'vitest';
import { 区切りを見る, 地の混ぜ, 地の色, 時間帯を見る, 行の時を読む } from './time-band';

const 時分 = (h: number, m = 0) => h * 60 + m;

describe('時間帯を見る', () => {
  it('境の時刻から次の帯になる', () => {
    expect(時間帯を見る(時分(4, 59))).toBe('深夜');
    expect(時間帯を見る(時分(5))).toBe('朝');
    expect(時間帯を見る(時分(9, 59))).toBe('朝');
    expect(時間帯を見る(時分(10))).toBe('昼');
    expect(時間帯を見る(時分(16))).toBe('夕');
    expect(時間帯を見る(時分(19))).toBe('夜');
    expect(時間帯を見る(時分(23, 59))).toBe('夜');
    expect(時間帯を見る(時分(0))).toBe('深夜');
  });
});

describe('地の混ぜ', () => {
  it('芯の時刻では、その帯の色だけ', () => {
    expect(地の混ぜ(時分(7, 30))).toEqual({ 前: '朝', 次: '昼', 割合: 0 });
    expect(地の混ぜ(時分(13))).toEqual({ 前: '昼', 次: '夕', 割合: 0 });
  });

  it('芯と芯のあいだは、なめらかに移る', () => {
    // 7:30 と 13:00 のちょうど真ん中は 10:15
    expect(地の混ぜ(時分(10, 15))).toEqual({ 前: '朝', 次: '昼', 割合: 50 });
  });

  it('夜から深夜へは 0 時をまたいで混ぜる', () => {
    // 21:30 と 2:30 の真ん中は 0:00
    expect(地の混ぜ(時分(0))).toEqual({ 前: '夜', 次: '深夜', 割合: 50 });
    expect(地の混ぜ(時分(23))).toEqual({ 前: '夜', 次: '深夜', 割合: 30 });
  });

  it('CSS の color-mix にする', () => {
    expect(地の色({ 日: 0, 分: 時分(10, 15) })).toBe('color-mix(in oklab, var(--tod-morning), var(--tod-day) 50%)');
    expect(地の色(null)).toBeNull();
  });
});

describe('行の時を読む', () => {
  const 今 = new Date(2026, 11, 4, 18, 0);
  const 今日 = new Date(2026, 11, 4).getTime();

  it('送った側の時計があれば、それで日と分を出す', () => {
    const 時 = new Date(2026, 11, 3, 7, 45).getTime();
    expect(行の時を読む({ who: 'a', body: 'x', mine: false, at: '07:45', 時 }, 今)).toEqual({
      日: new Date(2026, 11, 3).getTime(),
      分: 時分(7, 45),
    });
  });

  it('時計が無ければ HH:MM を今日として読む', () => {
    expect(行の時を読む({ who: 'a', body: 'x', mine: false, at: '09:05' }, 今)).toEqual({ 日: 今日, 分: 時分(9, 5) });
  });

  it('時刻の無い行は読めない', () => {
    expect(行の時を読む({ who: '', body: '入りました', mine: false, system: true }, 今)).toBeNull();
    expect(行の時を読む({ who: 'a', body: 'x', mine: false, at: '25:00' }, 今)).toBeNull();
  });
});

describe('区切りを見る', () => {
  const 今日 = 1000;
  const 昨日 = 500;

  it('最初の行には、読み始めの帯を置く', () => {
    expect(区切りを見る(null, { 日: 今日, 分: 時分(8) }, 今日)).toEqual({ 帯: '朝', 日: null });
  });

  it('同じ帯の中では置かない', () => {
    expect(区切りを見る({ 日: 今日, 分: 時分(8) }, { 日: 今日, 分: 時分(9, 50) }, 今日)).toBeNull();
  });

  it('帯が変わったら置く', () => {
    expect(区切りを見る({ 日: 今日, 分: 時分(9, 50) }, { 日: 今日, 分: 時分(10, 5) }, 今日)).toEqual({ 帯: '昼', 日: null });
  });

  it('日が変わったら、同じ帯でも日を添えて置く', () => {
    expect(区切りを見る({ 日: 昨日, 分: 時分(22) }, { 日: 今日, 分: 時分(22) }, 今日)).toEqual({ 帯: '夜', 日: 今日 });
  });

  it('今日でない日の行には日を添える', () => {
    expect(区切りを見る(null, { 日: 昨日, 分: 時分(13) }, 今日)).toEqual({ 帯: '昼', 日: 昨日 });
  });

  it('時刻の読めない行には置かない', () => {
    expect(区切りを見る({ 日: 今日, 分: 時分(8) }, null, 今日)).toBeNull();
  });
});
