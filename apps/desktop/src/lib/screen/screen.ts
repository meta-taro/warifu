// **画面を見る**（0.1.75）。本体から届く画面の知らせを、見る側・見せる側の様子に当てる（純粋）。
//
// 見せるかを決めるのは見せる側の機械（任せる相手にだけ・直接の線でだけ）。
// この層は、届いた知らせで「いま何が出ているか」を決めるだけで、判断は持たない。

/** 本体の `画面の様子`（`screen_share.rs`）。 */
export interface 画面の知らせ {
  kind: 'sharing' | 'share_stopped' | 'frame' | 'refused' | 'stopped';
  /** 相手の機械の鍵 */
  peer: string;
  room: string;
  reason?: string;
  /** `data:image/jpeg;base64,…` */
  frame?: string;
}

/** 見る側の様子。 */
export interface 見る様子 {
  peer: string;
  room: string;
  /** 待つ：頼んで返事を待っている。見ている：絵が来ている。断られた・終わった：窓に訳を出す */
  段: '待つ' | '見ている' | '断られた' | '終わった';
  絵: string | null;
  訳: string | null;
}

export interface 画面の様子 {
  見る: 見る様子 | null;
  /** 見せている相手（帯を出す）。 */
  見せる: { peer: string; room: string } | null;
}

export const 初めの様子: 画面の様子 = { 見る: null, 見せる: null };

/** **見せてと頼んだ。**窓を開いて返事を待つ。 */
export function 頼んだ(様子: 画面の様子, peer: string, room: string): 画面の様子 {
  return { ...様子, 見る: { peer, room, 段: '待つ', 絵: null, 訳: null } };
}

/** **頼みを送れなかった**（直接の線が無いなど）。窓に訳を出す。 */
export function 送れなかった(様子: 画面の様子, 訳: string): 画面の様子 {
  if (!様子.見る) return 様子;
  return { ...様子, 見る: { ...様子.見る, 段: '断られた', 訳 } };
}

/** **窓を閉じた。** */
export function 閉じた(様子: 画面の様子): 画面の様子 {
  return { ...様子, 見る: null };
}

/** **本体から知らせが届いた。**見ていない相手の絵・断りは捨てる。 */
export function 当てる(様子: 画面の様子, 知: 画面の知らせ): 画面の様子 {
  switch (知.kind) {
    case 'sharing':
      return { ...様子, 見せる: { peer: 知.peer, room: 知.room } };
    case 'share_stopped':
      return 様子.見せる?.peer === 知.peer ? { ...様子, 見せる: null } : 様子;
    default:
      break;
  }
  const 見る = 様子.見る;
  if (!見る || 見る.peer !== 知.peer) return 様子;
  switch (知.kind) {
    case 'frame':
      // 断られた・終わったあとに遅れて着いた絵では、窓を戻さない
      if (見る.段 === '断られた' || 見る.段 === '終わった' || !知.frame) return 様子;
      return { ...様子, 見る: { ...見る, 段: '見ている', 絵: 知.frame } };
    case 'refused':
      return { ...様子, 見る: { ...見る, 段: '断られた', 訳: 知.reason ?? null } };
    case 'stopped':
      return { ...様子, 見る: { ...見る, 段: '終わった' } };
    default:
      return 様子;
  }
}
