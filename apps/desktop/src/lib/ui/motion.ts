/**
 * **送り（スクロール）の動かし方。**動きを控える設定（OS の「視差効果を減らす」など）の人には、すぐ飛ぶ。
 *
 * `behavior: 'smooth'` を直に書かず、これを通す（`motion.test.ts` が見る）。
 */
export function 送り方(): ScrollBehavior {
  if (typeof window === 'undefined' || !window.matchMedia) return 'auto';
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth';
}
