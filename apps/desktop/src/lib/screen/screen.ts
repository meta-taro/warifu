// **画面を見る**（0.1.75）。本体から届く画面の知らせを、見る側・見せる側の様子に当てる（純粋）。
//
// 見せるかを決めるのは見せる側の機械（任せる相手にだけ・直接の線でだけ）。
// この層は、届いた知らせで「いま何が出ているか」を決めるだけで、判断は持たない。

/** 本体の `画面の様子`（`screen_share.rs`）。 */
export interface 画面の知らせ {
  kind:
    | 'sharing'
    | 'share_stopped'
    | 'frame'
    | 'refused'
    | 'stopped'
    // 操作（2 段目）：見せる側の帯・見る側の［操作する］の返り
    | 'controlled'
    | 'control_on'
    | 'control_refused'
    | 'control_off';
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
  /** 操作（2 段目）。しない：［操作する］が切れている。頼んだ：返事待ち。している：マウスとキーを送る */
  操作: 'しない' | '頼んだ' | 'している';
  /** 操作を断られた訳（窓に出す）。 */
  操作の訳: string | null;
}

export interface 画面の様子 {
  見る: 見る様子 | null;
  /** 見せている相手（帯を出す）。`操作されている` なら帯を「操作されています」にする。 */
  見せる: { peer: string; room: string; 操作されている: boolean } | null;
}

export const 初めの様子: 画面の様子 = { 見る: null, 見せる: null };

/** **見せてと頼んだ。**窓を開いて返事を待つ。 */
export function 頼んだ(様子: 画面の様子, peer: string, room: string): 画面の様子 {
  return {
    ...様子,
    見る: { peer, room, 段: '待つ', 絵: null, 訳: null, 操作: 'しない', 操作の訳: null },
  };
}

/** **頼みを送れなかった**（直接の線が無いなど）。窓に訳を出す。 */
export function 送れなかった(様子: 画面の様子, 訳: string): 画面の様子 {
  if (!様子.見る) return 様子;
  return { ...様子, 見る: { ...様子.見る, 段: '断られた', 訳 } };
}

/** **返事を待ち切れなかった**（15 秒）。まだ待っていれば、窓に訳を出す（絵が来ていれば何もしない）。 */
export function 待ち切れた(様子: 画面の様子, 訳: string): 画面の様子 {
  if (様子.見る?.段 !== '待つ') return 様子;
  return { ...様子, 見る: { ...様子.見る, 段: '断られた', 訳 } };
}

/**
 * **絵が途絶えた**（見せる側の割符が止まった・線が切れた）。見ていれば、訳を添えて終わりにし、操作もやめる。
 * 見せる側が知らせずに止まると「止めた」が届かないので、見る側が時間で気づく。
 */
export function 途絶えた(様子: 画面の様子, 訳: string): 画面の様子 {
  if (様子.見る?.段 !== '見ている') return 様子;
  return { ...様子, 見る: { ...様子.見る, 段: '終わった', 訳, 操作: 'しない' } };
}

/** **［操作する］を押した。**見ているときだけ。 */
export function 操作を頼んだ(様子: 画面の様子): 画面の様子 {
  if (様子.見る?.段 !== '見ている') return 様子;
  return { ...様子, 見る: { ...様子.見る, 操作: '頼んだ', 操作の訳: null } };
}

/** **［操作する］を切った**（頼みを送れなかったときは訳を添える）。 */
export function 操作をやめた(様子: 画面の様子, 訳: string | null = null): 画面の様子 {
  if (!様子.見る) return 様子;
  return { ...様子, 見る: { ...様子.見る, 操作: 'しない', 操作の訳: 訳 } };
}

/** **窓を閉じた。** */
export function 閉じた(様子: 画面の様子): 画面の様子 {
  return { ...様子, 見る: null };
}

/** **本体から知らせが届いた。**見ていない相手の絵・断りは捨てる。 */
export function 当てる(様子: 画面の様子, 知: 画面の知らせ): 画面の様子 {
  switch (知.kind) {
    case 'sharing':
      return { ...様子, 見せる: { peer: 知.peer, room: 知.room, 操作されている: false } };
    case 'controlled':
      return { ...様子, 見せる: { peer: 知.peer, room: 知.room, 操作されている: true } };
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
      return { ...様子, 見る: { ...見る, 段: '断られた', 訳: 知.reason ?? null, 操作: 'しない' } };
    case 'stopped':
      return { ...様子, 見る: { ...見る, 段: '終わった', 操作: 'しない' } };
    case 'control_on':
      // 頼んでいないのに来た返事（切ったあとに遅れて着いた）では、操作を始めない
      if (見る.操作 !== '頼んだ') return 様子;
      return { ...様子, 見る: { ...見る, 操作: 'している', 操作の訳: null } };
    case 'control_refused':
      return { ...様子, 見る: { ...見る, 操作: 'しない', 操作の訳: 知.reason ?? null } };
    case 'control_off':
      return { ...様子, 見る: { ...見る, 操作: 'しない' } };
    default:
      return 様子;
  }
}
