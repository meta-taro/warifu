// **アドレスを 1 つのメーラーにまとめる**（0.1.63）。
//
// 受信箱は「すべての受信箱」でまとめて見る。どのアドレス宛てかは、口が 2 つ以上のときだけ色の点で見せる
// （1 つなら言うまでもない）。色だけでは言わない —— 点には title でアドレスの全文を付ける。

import { 機械の色合いたち } from '$lib/chat/bubble';
import type { メールの行 } from './order';

/** アドレスに振る色合い。会話の機械と同じ 8 つ（隣どうしが見分けられる 45 度おき）。 */
export const 口の色合いたち = 機械の色合いたち;

/** 色の点を出すか。**口が 2 つ以上のときだけ。** */
export function 色の点を出すか(口の数: number): boolean {
  return 口の数 >= 2;
}

/** **控えた順に**色合いを振る（並びが変わらなければ色も変わらない）。足りなければ頭から使い回す。 */
export function 口に色を振る(users: readonly string[]): Map<string, number> {
  return new Map(users.map((user, i) => [user, 口の色合いたち[i % 口の色合いたち.length]]));
}

/** 未読の数。`user` を渡せばその口宛てだけ。 */
export function 未読の数(行たち: readonly メールの行[], user?: string): number {
  return 行たち.filter((行) => !行.既読 && (user === undefined || 行.user === user)).length;
}

/** 選んだ口宛てだけにする。`null` なら全部（すべての受信箱）。 */
export function 口で絞る(行たち: readonly メールの行[], user: string | null): メールの行[] {
  return user === null ? [...行たち] : 行たち.filter((行) => 行.user === user);
}

/** **送るだけ**の口（Resend など。受信箱には何も来ない）。 */
export function 送るだけか(口: { 読む: boolean; 送る: boolean }): boolean {
  return 口.送る && !口.読む;
}

/**
 * **人が打った「読む箱」を、本体へ渡す並びにする**（0.1.69）。`,`・`、`・改行で区切る。
 * 空なら `null`（今の設定のまま）。`inbox` / `all` かどうかの決め方は本体の 1 か所（エージェントと同じ）。
 */
export function 読む箱を読む(字: string): string[] | null {
  const 名たち = 字
    .split(/[,、\n]/)
    .map((s) => s.trim())
    .filter((s) => s !== '');
  return 名たち.length === 0 ? null : 名たち;
}
