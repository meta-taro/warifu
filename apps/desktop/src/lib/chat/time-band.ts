// **会話欄の地を、時間帯で塗る**（0.1.67）。
//
// 朝に書いた発言を夕方に読み返すと、どれが朝でどれが昼か、時刻の字を 1 つずつ読まないと分からない。
// 会話欄の地（吹き出しの外）を、行の時刻に合わせて色を少しずつ移し、
// 時間帯が変わる所に線と名（朝・昼・夕方・夜・深夜）を置く。色だけに頼らず、線の名で言う。
//
// ここは判断だけを持つ（DOM を触らない）。色そのものは tokens.css の `--tod-*` にある。

import type { 会話行 } from '$lib/meeting/announce';

/** 時間帯。境は 5 時・10 時・16 時・19 時・0 時（その時刻から次の帯）。 */
export type 時間帯 = '深夜' | '朝' | '昼' | '夕' | '夜';

/** 帯の始まり（0 時からの分）。並びは 1 日の順。 */
const 帯の始め: ReadonlyArray<readonly [時間帯, number]> = [
  ['深夜', 0],
  ['朝', 5 * 60],
  ['昼', 10 * 60],
  ['夕', 16 * 60],
  ['夜', 19 * 60],
];

/** 帯の色がいちばん濃く出る時刻（帯のおおよそ真ん中）。この間を混ぜて、境をなめらかにする。 */
const 色の芯: ReadonlyArray<readonly [時間帯, number]> = [
  ['深夜', 2 * 60 + 30],
  ['朝', 7 * 60 + 30],
  ['昼', 13 * 60],
  ['夕', 17 * 60 + 30],
  ['夜', 21 * 60 + 30],
];

const 一日 = 24 * 60;

/** 0 時からの分を、その時間帯にする。 */
export function 時間帯を見る(分: number): 時間帯 {
  const m = ((Math.floor(分) % 一日) + 一日) % 一日;
  let 帯: 時間帯 = '深夜';
  for (const [名, 始め] of 帯の始め) if (m >= 始め) 帯 = 名;
  return 帯;
}

/** 行の時刻。日（その日の 0 時のミリ秒）と、0 時からの分。時刻が読めない行は null。 */
export type 行の時 = { 日: number; 分: number };

/**
 * **行がいつのものか。**送った側の時計（`時`）があればそれで、無ければ `at` の `HH:MM` を今日として読む。
 */
export function 行の時を読む(行: 会話行, 今: Date = new Date()): 行の時 | null {
  if (行.時 !== undefined) {
    const d = new Date(行.時);
    return { 日: new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime(), 分: d.getHours() * 60 + d.getMinutes() };
  }
  const m = 行.at?.match(/^(\d{1,2}):(\d{2})$/);
  if (!m) return null;
  const 時 = Number(m[1]);
  const 分 = Number(m[2]);
  if (時 > 23 || 分 > 59) return null;
  return { 日: new Date(今.getFullYear(), 今.getMonth(), 今.getDate()).getTime(), 分: 時 * 60 + 分 };
}

/**
 * **地の色の混ぜ方。**前の芯と次の芯のあいだのどこにいるか（0〜100）。
 * CSS では `color-mix(in oklab, var(--tod-<前>), var(--tod-<次>) <割合>%)` にする。
 */
export function 地の混ぜ(分: number): { 前: 時間帯; 次: 時間帯; 割合: number } {
  const m = ((Math.floor(分) % 一日) + 一日) % 一日;
  for (let i = 0; i < 色の芯.length; i++) {
    const [前, 前の分] = 色の芯[i];
    const [次, 次の分素] = 色の芯[(i + 1) % 色の芯.length];
    const 次の分 = 次の分素 <= 前の分 ? 次の分素 + 一日 : 次の分素;
    const 見る = m < 前の分 ? m + 一日 : m;
    if (見る >= 前の分 && 見る < 次の分) {
      return { 前, 次, 割合: Math.round(((見る - 前の分) / (次の分 - 前の分)) * 100) };
    }
  }
  return { 前: '深夜', 次: '深夜', 割合: 0 };
}

/** 帯の名を CSS の名にする（`--tod-<名>`）。 */
export const 帯の札: Record<時間帯, string> = {
  深夜: 'late',
  朝: 'morning',
  昼: 'day',
  夕: 'evening',
  夜: 'night',
};

/** 行の地の style。時刻が読めない行は null（前の行の地に任せる）。 */
export function 地の色(時: 行の時 | null): string | null {
  if (時 === null) return null;
  const { 前, 次, 割合 } = 地の混ぜ(時.分);
  return `color-mix(in oklab, var(--tod-${帯の札[前]}), var(--tod-${帯の札[次]}) ${割合}%)`;
}

/** 区切りの線に出すもの。日が変わったら日も添える。 */
export type 区切り = { 帯: 時間帯; 日: number | null };

/**
 * **前の行から帯か日が変わったら、区切りを置く。**
 * 時刻の読めない行（知らせなど）は、前の行の時を受け継いだものとして呼び手が渡す。
 * 最初の行（前が無い）にも置く —— 読み始めがいつなのかを言うため。
 */
export function 区切りを見る(前: 行の時 | null, 今の行: 行の時 | null, 今日: number): 区切り | null {
  if (今の行 === null) return null;
  const 帯 = 時間帯を見る(今の行.分);
  const 日 = 今の行.日 === 今日 ? null : 今の行.日;
  if (前 === null) return { 帯, 日 };
  if (前.日 !== 今の行.日) return { 帯, 日: 今の行.日 };
  if (時間帯を見る(前.分) !== 帯) return { 帯, 日 };
  return null;
}
