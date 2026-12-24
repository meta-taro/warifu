/**
 * **空いていればフォーカスを当てる**（0.1.77）。
 *
 * メールの［送る］の窓は、エージェントの頼みで、人の手と関係なく出る。窓は幕を張らない（人の作業を止めない）ので、
 * 出てもフォーカスは元の所のまま。キーボードだけの人は、画面ぜんぶを Tab で回らないと窓に届かなかった。
 *
 * - 人が何にもフォーカスを当てていなければ、渡した所（本文）へ当てる
 * - **人が打っている最中なら奪わない**（打った字や Enter が窓へ流れない）
 * - 当てる先は本文で、［送る］ではない。当たったまま Enter を押しても送らない
 */

/** いま人が字を打っている所か（入力欄・文の欄・書ける要素）。 */
export function 打っている所か(el: Element | null): boolean {
  if (!(el instanceof HTMLElement)) return false;
  if (el instanceof HTMLTextAreaElement) return true;
  if (el instanceof HTMLInputElement) return true;
  if (el instanceof HTMLSelectElement) return true;
  return el.isContentEditable || el.getAttribute('contenteditable') === 'true';
}

/** 打っている人が居なければ、`先` へフォーカスを当てる。 */
export function 空いていれば当てる(先: HTMLElement): void {
  if (打っている所か(document.activeElement)) return;
  先.focus();
}

/** Svelte の `use:` で付ける形。描いたときに 1 回だけ見る。 */
export function 空いていれば当たる(先: HTMLElement) {
  queueMicrotask(() => 空いていれば当てる(先));
}
