// **部屋の使い道の、画面の判断**（0.1.69）。DOM を触らない。
//
// 掲示板のスレッドの 1 番目の書き込みのように、主催が部屋ごとに「この部屋で何を話すか・話さないか、
// 誰が何の役か、報告はどこへ出すか」を書く。ふだんは邪魔になるので、部屋名の横の小さな印だけを出し、
// 押したときだけ開く。書けるのは主催だけ（本体も主催でなければ断る）。
// 形の決まりは本体（`room_purpose.rs` の `揃える` と `warifu_desk::使い道を検める`）と同じ。ここは押す前に言うためのもの。

/** 使い道の長さ（文字）。本体の上限と同じ。 */
export const 使い道の上限 = 1000;

/** **送る形に揃える**。CRLF・CR を改行に直し、行末と全体の前後の空白を落とす（本体の `揃える` と同じ）。 */
export function 揃える(文: string): string {
  return 文
    .replace(/\r\n?/g, '\n')
    .split('\n')
    .map((行) => 行.replace(/\s+$/u, ''))
    .join('\n')
    .trim();
}

/** 文字の数（サロゲートペアを 1 字に数える）。 */
export const 数える = (文: string): number => [...文].length;

/** 書ける形か。合わなければ文言の鍵（長すぎる・改行のほかの制御文字）。 */
export type 形の訳 = 'room.purpose.tooLong' | 'room.purpose.bad';

export function 形を見る(文: string): 形の訳 | null {
  const 揃えた = 揃える(文);
  if (数える(揃えた) > 使い道の上限) return 'room.purpose.tooLong';
  // 改行のほかの制御文字（タブ・CR は揃えたあとには残らないが、タブは残る）
  if ([...揃えた].some((c) => c !== '\n' && /[\u0000-\u001f\u007f]/.test(c))) return 'room.purpose.bad';
  return null;
}

/**
 * **印を出すか**。使い道があれば誰にでも出す。無ければ主催にだけ（書く入り口として）出す。
 * ゲストに空の印を出しても、押して何も無いだけになる。
 */
export function 印を出すか(文: string | undefined, 主催か: boolean): boolean {
  return !!文?.trim() || 主催か;
}

/** **印の名札**（読み上げ・hover の全文）。使い道があれば 1 行目を添える。 */
export function 印の頭(文: string | undefined): string {
  const 一行目 = (文 ?? '').split('\n').find((l) => l.trim()) ?? '';
  return 一行目.trim();
}
