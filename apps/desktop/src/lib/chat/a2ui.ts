/**
 * **```a2ui の囲みを読む**（試作・A2UI v1.0）。
 *
 * 席が発言に ```a2ui の囲みで A2UI のメッセージ（JSON の配列か、1 行 1 つの JSONL）を書くと、
 * 画面がそれを部品として描く。人が部品のボタンを押すと、その発言への返信として結果が席へ返る。
 *
 * **人の画面に出してよい部品は、ここで決めた分だけ**（字・並び・枠・区切り・ボタン）。
 * 画像・動画・音・入力欄・URL を開く関数は出さない —— 届いた文は相手の言い分で、
 * 人に何かを読み込ませたり打たせたりする部品は、まだ許す決まりが無い。
 */

/** 割符の画面が受ける部品の目録の名。席はこの名を `catalogId` に書く。 */
export const 目録の名 = 'urn:warifu:a2ui:approve:1';

/** 出してよい部品。 */
export const 許す部品 = ['Text', 'Row', 'Column', 'Card', 'Divider', 'Button'] as const;

/** メッセージの数の上限（長すぎる囲みを描かない）。 */
export const 文の上限 = 50;

export type 読んだ部品 = { 文たち: unknown[]; 面: string } | { 訳: string };

export function 部品の囲みか(情報: string): boolean {
  return 情報.trim().toLowerCase() === 'a2ui';
}

/** 囲みの中を、A2UI のメッセージの並びとして読む。描けないなら訳を返す。 */
export function 部品を読む(文: string): 読んだ部品 {
  const 並び = 並びにする(文);
  if ('訳' in 並び) return 並び;
  if (並び.文たち.length === 0) return { 訳: '中が空です' };
  if (並び.文たち.length > 文の上限) return { 訳: `メッセージが ${文の上限} を超えています` };
  let 面: string | null = null;
  for (const m of 並び.文たち) {
    const 訳 = 一つを見る(m);
    if (訳) return { 訳 };
    const 作る = (m as { createSurface?: { surfaceId?: unknown; catalogId?: unknown } }).createSurface;
    if (作る) {
      if (作る.catalogId !== 目録の名) return { 訳: `catalogId は ${目録の名} にしてください` };
      if (typeof 作る.surfaceId === 'string') 面 = 作る.surfaceId;
    }
  }
  if (!面) return { 訳: 'createSurface がありません' };
  return { 文たち: 並び.文たち, 面 };
}

function 並びにする(文: string): { 文たち: unknown[] } | { 訳: string } {
  const 頭 = 文.trim();
  try {
    if (頭.startsWith('[')) {
      const v: unknown = JSON.parse(頭);
      return Array.isArray(v) ? { 文たち: v } : { 訳: '配列ではありません' };
    }
    return { 文たち: 頭.split('\n').filter((l) => l.trim() !== '').map((l) => JSON.parse(l) as unknown) };
  } catch (e) {
    return { 訳: `JSON として読めません（${e instanceof Error ? e.message : String(e)}）` };
  }
}

function 一つを見る(m: unknown): string | null {
  if (typeof m !== 'object' || m === null) return 'メッセージが object ではありません';
  const 版 = (m as { version?: unknown }).version;
  if (版 !== '1.0') return 'version は "1.0" だけを受けます';
  const 部品たち =
    (m as { createSurface?: { components?: unknown } }).createSurface?.components ??
    (m as { updateComponents?: { components?: unknown } }).updateComponents?.components;
  if (部品たち === undefined) return null;
  if (!Array.isArray(部品たち)) return 'components が配列ではありません';
  for (const c of 部品たち) {
    const 名 = (c as { component?: unknown })?.component;
    if (!(許す部品 as readonly unknown[]).includes(名)) return `部品 ${String(名)} は出せません（出せるのは ${許す部品.join('・')}）`;
    if ((c as { action?: { functionCall?: unknown } }).action?.functionCall !== undefined)
      return 'ボタンで画面の関数は呼べません（event だけ）';
  }
  return null;
}

/** 押したものを、席へ返す発言にする。人が読む 1 行と、席が読む ```a2ui-action の囲み。 */
export function 押した返し(押した: { name: string; 見出し?: string | null; 中身: unknown }): string {
  const 呼び = 押した.見出し && 押した.見出し.trim() !== '' ? 押した.見出し : 押した.name;
  return `［${呼び}］を押しました\n\n\`\`\`a2ui-action\n${JSON.stringify(押した.中身)}\n\`\`\``;
}
