// **部屋の預け物の、画面の判断**（0.1.68）。DOM を触らない。
//
// 値は一覧に載らない。［見る］を押したときだけ本体から受け取り、しばらくしたら伏せ字に戻す。
// 預ける形の決まりは本体（`room_secret.rs` の `検める`）と同じ。ここは押す前に言うためのもの。

import type { 預け物, 預け物の相手, 預け物の記録 } from '$lib/bridge';

/** 名前の長さ（文字）。 */
export const 名前の上限 = 64;
/** 目的の 1 行の長さ（文字）。 */
export const 目的の上限 = 200;
/** 値の長さ（文字）。 */
export const 値の上限 = 4096;
/** 見せた値を伏せ字に戻すまでの秒。 */
export const 見せておく秒 = 30;

/** 預ける形の決まりに合わない所（無ければ null）。返すのは文言の鍵。 */
export type 形の訳 = 'secret.bad.name' | 'secret.bad.purpose' | 'secret.bad.value' | 'secret.bad.to';

const 制御文字か = (c: string) => /[\u0000-\u001f\u007f]/.test(c);

export function 形を見る(名前: string, 目的: string, 値: string, 宛先: readonly 預け物の相手[]): 形の訳 | null {
  const 名 = [...名前];
  if (名.length === 0 || 名.length > 名前の上限 || 名.some((c) => /\s/.test(c) || 制御文字か(c))) return 'secret.bad.name';
  const 的 = [...目的.trim()];
  if (的.length === 0 || 的.length > 目的の上限 || [...目的].some(制御文字か)) return 'secret.bad.purpose';
  const 値の字 = [...値];
  if (値の字.length === 0 || 値の字.length > 値の上限 || 値の字.some(制御文字か)) return 'secret.bad.value';
  if (宛先.length === 0) return 'secret.bad.to';
  return null;
}

/** 伏せ字（長さを漏らさないよう、いつも同じ数）。 */
export const 伏せ字 = '••••••••';

/** 宛先を 1 行に（人と席を見分けられるように、席には印を付ける）。 */
export function 宛先の札(宛先: readonly 預け物の相手[], 席の印: string): string {
  return 宛先.map((a) => (a.種 === '席' ? `${a.名}（${席の印}）` : a.名)).join('・');
}

/** その部屋の分（部屋を指さなければ自分が預けたもの）。名前の順。 */
export function 見せる分(全部: readonly 預け物[], 部屋: string | null): 預け物[] {
  const 分 = 部屋 === null ? 全部.filter((s) => s.自分が預けた) : 全部.filter((s) => s.部屋 === 部屋);
  return [...分].sort((a, b) => (a.部屋 === b.部屋 ? a.名前.localeCompare(b.名前) : a.部屋.localeCompare(b.部屋)));
}

/** 記録の 1 行を文にする鍵と差し込み。 */
export function 記録の言い方(行: 預け物の記録): { 鍵: 'secret.log.saw' | 'secret.log.took' | 'secret.log.refused' | 'secret.log.other'; 値: Record<string, string> } {
  const 値 = { who: 行.誰, pressed: 行.押した, what: 行.何, when: 行.いつ };
  if (行.何 === '見た') return { 鍵: 'secret.log.saw', 値 };
  if (行.何 === '取り出した') return { 鍵: 'secret.log.took', 値 };
  if (行.何 === '断った') return { 鍵: 'secret.log.refused', 値 };
  return { 鍵: 'secret.log.other', 値 };
}

/** 宛先の選びを切り替える（同じ種・鍵・名は 1 つ）。 */
export function 宛先を切り替える(選んだ: readonly 預け物の相手[], 相手: 預け物の相手): 預け物の相手[] {
  const 同じ = (a: 預け物の相手) => a.種 === 相手.種 && a.鍵 === 相手.鍵 && a.名 === 相手.名;
  return 選んだ.some(同じ) ? 選んだ.filter((a) => !同じ(a)) : [...選んだ, { 種: 相手.種, 鍵: 相手.鍵, 名: 相手.名 }];
}

/** 宛先に入っているか。 */
export function 選んでいるか(選んだ: readonly 預け物の相手[], 相手: 預け物の相手): boolean {
  return 選んだ.some((a) => a.種 === 相手.種 && a.鍵 === 相手.鍵 && a.名 === 相手.名);
}
