/**
 * ルームごとに、連れて入る席を選ぶ（`docs/decisions.md`「ルームごとに、連れて入る席を選ぶ」）。
 *
 * `null` は「この PC の席を全部連れて入っている」。配列は選んだ席だけ（空なら誰も連れて入らない）。
 */

export type 選び = string[] | null;

export interface 席の行 {
  名: string;
  選んだ: boolean;
  つながっている: boolean;
}

/** 欄に並べる席：つながっている席と、選んであるがいまつながっていない席。名前の順。 */
export function 席の並び(つながっている: string[], 選び: 選び): 席の行[] {
  const 名たち = new Set([...つながっている, ...(選び ?? [])]);
  return [...名たち]
    .sort((a, b) => a.localeCompare(b, 'ja'))
    .map((名) => ({
      名,
      選んだ: 選び === null || 選び.includes(名),
      つながっている: つながっている.includes(名),
    }));
}

/**
 * 1 つの席を入れる・外す。
 * 全部を連れて入っている（`null`）ときに外すと、いまつながっている席からその席を除いた選びになる。
 */
export function 切り替える(選び: 選び, つながっている: string[], 名: string, 入れる: boolean): string[] {
  const いま = 選び ?? [...つながっている];
  const 残り = いま.filter((n) => n !== 名);
  return 入れる ? [...残り, 名].sort((a, b) => a.localeCompare(b, 'ja')) : 残り;
}
