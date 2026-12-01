// **送信済みを人の画面で見る**（0.1.66）。
//
// 送った通はエージェントの口（`sent_list` / `sent_open`・0.1.59）からしか見られず、
// 人の画面には見る所が無かった。メールの画面に［送信済み］を足し、口ごとに新しい順で並べる。
// 読むだけ（送信済みの箱は `EXAMINE` で開き、何も書き換えない）。ここは並べ方だけを持つ。

/** 画面へ届く送信済みの 1 通（本文は入らない）。 */
export type 送った行 = {
  /** どの口の送信済みか（アドレス）。 */
  user: string;
  uid: number;
  /** 宛先（`To` と `Cc`・書いてある順）。 */
  宛先: string[];
  件名: string;
  /** サーバが送信済みに置いた時刻（epoch 秒）。分からなければ `null`。 */
  送った: number | null;
  /** `Message-ID`。 */
  印: string | null;
};

/** 選んだ口の通だけを、新しい順に並べる（`null` ならすべての口）。時刻の分からない通は最後。 */
export function 送信済みを絞る(行たち: readonly 送った行[], 口: string | null): 送った行[] {
  const 見る = 口 === null ? [...行たち] : 行たち.filter((r) => r.user.toLowerCase() === 口.toLowerCase());
  return 見る.sort((a, b) => {
    if (a.送った === b.送った) return 0;
    if (a.送った === null) return 1;
    if (b.送った === null) return -1;
    return b.送った - a.送った;
  });
}

/** 宛先を 1 行で言う。`上限` を超えた分は数だけ（`ほか` が言い方を持つ）。 */
export function 宛先の言い方(宛先: readonly string[], ほか: (n: number) => string, 上限 = 3): string {
  const 出す = 宛先.slice(0, 上限).join(', ');
  return 宛先.length > 上限 ? `${出す} ${ほか(宛先.length - 上限)}` : 出す;
}
