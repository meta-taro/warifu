/**
 * **人が押して決める窓（`aria-modal`）の中に、キーボードを閉じ込める。**
 *
 * 2026-12-23 —— 札の窓（エージェントが許可を求めています）で Tab を 1 回押すと、
 * フォーカスが窓の後ろの画面へ抜けた。幕で見えない所を回り続け、
 * **キーボードだけの人は［断る］［許可する］へ戻れなかった。**
 *
 * - 開いたとき、窓の中にフォーカスが無ければ、窓の中の最初の押せる所へ移す
 *   （窓が自分で決めた所＝`autofocus` などに当たっていれば、そのままにする）
 * - Tab・Shift+Tab は、窓の中の押せる所だけを回る
 * - 閉じたら、開く前にフォーカスがあった所へ戻す（まだ画面にあれば）
 */
const 押せる所 = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled]):not([type="hidden"]):not([hidden])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  'summary',
  '[tabindex]:not([tabindex="-1"])',
].join(',');

/** 窓の中で、いま Tab で行ける所（順に）。 */
export function 押せる所たち(窓: HTMLElement): HTMLElement[] {
  return Array.from(窓.querySelectorAll<HTMLElement>(押せる所)).filter(
    (el) => !el.closest('[hidden], [inert]'),
  );
}

/** Tab を窓の中で回す。回したら true。 */
export function 回す(窓: HTMLElement, 後ろへ: boolean, 今: Element | null): HTMLElement | null {
  const 所 = 押せる所たち(窓);
  if (所.length === 0) return 窓;
  const i = 今 ? 所.indexOf(今 as HTMLElement) : -1;
  if (i === -1) return 後ろへ ? 所[所.length - 1] : 所[0];
  if (後ろへ && i === 0) return 所[所.length - 1];
  if (!後ろへ && i === 所.length - 1) return 所[0];
  return null; // 端でなければ、ふつうの Tab に任せる
}

export function 閉じ込める(窓: HTMLElement) {
  const 前 = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  if (!窓.hasAttribute('tabindex')) 窓.tabIndex = -1;
  // 窓の中の子が描き終わってから見る（autofocus を先に効かせる）
  queueMicrotask(() => {
    if (窓.contains(document.activeElement)) return;
    (押せる所たち(窓)[0] ?? 窓).focus();
  });
  function 鍵(e: KeyboardEvent) {
    if (e.key !== 'Tab') return;
    const 次 = 回す(窓, e.shiftKey, document.activeElement);
    if (!次) return;
    e.preventDefault();
    次.focus();
  }
  窓.addEventListener('keydown', 鍵);
  return {
    destroy() {
      窓.removeEventListener('keydown', 鍵);
      if (前 && 前.isConnected) 前.focus();
    },
  };
}
