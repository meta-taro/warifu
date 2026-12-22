// **急ぎ（汽笛）**（0.1.77）。相手の機械から届いた急ぎを、全画面に出すための形と計算。
//
// 出す・下げる・鳴らすは本体（`urgent.rs`）が決める。画面は出ているものを描き、人の答えを返すだけ。

/** 本体が画面に出している急ぎ（`urgent.rs` の `出している急ぎ`）。 */
export interface 急ぎ {
  番号: number;
  場所: string;
  やること: string;
  /** 期限（Unix 秒）。 */
  期限: number;
  誰から: string;
  見る場所: string;
  /** 送った機械の名前。 */
  機械: string;
}

/** 期限まであと何分か（切り上げ）。過ぎていれば null。 */
export function 残りの分(期限秒: number, 今ミリ秒: number): number | null {
  const 残り = 期限秒 * 1000 - 今ミリ秒;
  if (残り <= 0) return null;
  return Math.ceil(残り / 60_000);
}

/** 期限の時刻を、この機械の時計で `HH:MM` にする。 */
export function 期限の時刻(期限秒: number): string {
  const 時 = new Date(期限秒 * 1000);
  return `${String(時.getHours()).padStart(2, '0')}:${String(時.getMinutes()).padStart(2, '0')}`;
}
