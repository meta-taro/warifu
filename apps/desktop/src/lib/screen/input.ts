// **画面の操作の入力**（0.1.75・2 段目・純粋）。見る側の窓で受けたマウスとキーを、送る形にする。
//
// - 座標は、窓に収めて出した絵の中の割合（0〜1）。絵の外（余白）は送らない
// - キーは「1 回打つ」だけを送る。修飾キーは一緒に押しているビットで添える
// - 文字は、打つ欄（見えない textarea）に入った文字をそのまま送る（日本語の変換を確定したものも）
// - ショートカットの主のキー（mac の command・Windows の Ctrl）は「主」として送り、相手の OS の主のキーで押す
// - この機械を閉じるキー（mac の command+Q・Windows の Alt+F4）は送らず、この機械で効かせる

/** 本体の `送る入力`（`screen_share.rs`）。 */
export type 送る入力 =
  | { kind: 'move'; x: number; y: number }
  | { kind: 'button'; down: boolean; button: 'left' | 'right' | 'middle'; x: number; y: number }
  | { kind: 'wheel'; dy: number; dx: number }
  | { kind: 'key'; name: string; mods: number }
  | { kind: 'text'; text: string };

/** 修飾のビット（`warifu_meeting::修飾`）。 */
export const 修飾 = { SHIFT: 1, CONTROL: 2, ALT: 4, META: 8, 主: 16 } as const;

/** 窓の中の箱（`getBoundingClientRect` の形）。 */
export interface 箱 {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * **窓の中の位置を、絵の中の割合にする。**絵は縦横の比を保って箱に収めてある（`object-fit: contain`）。
 * 絵の外（上下・左右の余白）なら `null`。
 */
export function 絵の中の割合(
  clientX: number,
  clientY: number,
  枠: 箱,
  絵の幅: number,
  絵の高さ: number,
): { x: number; y: number } | null {
  if (枠.width <= 0 || 枠.height <= 0 || 絵の幅 <= 0 || 絵の高さ <= 0) return null;
  const 倍 = Math.min(枠.width / 絵の幅, 枠.height / 絵の高さ);
  const 幅 = 絵の幅 * 倍;
  const 高さ = 絵の高さ * 倍;
  const 左 = 枠.left + (枠.width - 幅) / 2;
  const 上 = 枠.top + (枠.height - 高さ) / 2;
  const x = (clientX - 左) / 幅;
  const y = (clientY - 上) / 高さ;
  if (x < 0 || x > 1 || y < 0 || y > 1) return null;
  return { x, y };
}

/** キーの出来事のうち、使うところ。 */
export interface キーの出来事 {
  key: string;
  code: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  isComposing: boolean;
}

/** 名で送る特別なキー。 */
const 特別なキー = new Set([
  'Enter',
  'Backspace',
  'Tab',
  'Escape',
  'Delete',
  'Home',
  'End',
  'PageUp',
  'PageDown',
  'ArrowLeft',
  'ArrowRight',
  'ArrowUp',
  'ArrowDown',
  ...Array.from({ length: 12 }, (_, i) => `F${i + 1}`),
]);

/** 修飾キーそのもの（それだけでは送らない）。 */
const 修飾キーそのもの = new Set(['Shift', 'Control', 'Alt', 'Meta', 'CapsLock', 'OS', 'Hyper', 'Super']);

/**
 * **キーをどう扱うか。**
 * - `送る`：このキーを 1 回打つ（既定の動きは止める）
 * - `打つ欄へ`：止めずに打つ欄へ通す（文字は打つ欄に入ってから送る・変換中もここ）
 * - `この機械で`：送らず、この機械で効かせる（閉じるキー）
 * - `捨てる`：送らない（修飾キーだけを押した）
 */
export type キーの扱い =
  | { 扱い: '送る'; 入力: { kind: 'key'; name: string; mods: number } }
  | { 扱い: '打つ欄へ' }
  | { 扱い: 'この機械で' }
  | { 扱い: '捨てる' };

/** 修飾キーと一緒に打つ文字のキーの名（配列に左右されないよう、まず `code` から読む）。 */
function 文字のキーの名(e: キーの出来事): string | null {
  const 字 = /^Key([A-Z])$/.exec(e.code);
  if (字) return 字[1].toLowerCase();
  const 数 = /^Digit(\d)$/.exec(e.code);
  if (数) return 数[1];
  // 記号は、見える ASCII の 1 文字ならそのまま
  return /^[\x21-\x7e]$/.test(e.key) ? e.key : null;
}

/** **キーをどう扱うかを決める。**`mac` は見る側の機械が mac か。 */
export function キーを読む(e: キーの出来事, mac: boolean): キーの扱い {
  // 変換中は打つ欄に任せる（確定した文字を送る）
  if (e.isComposing || e.key === 'Process' || e.key === 'Dead') return { 扱い: '打つ欄へ' };
  if (修飾キーそのもの.has(e.key)) return { 扱い: '捨てる' };
  // **この機械を閉じるキーは送らない**
  if ((mac && e.metaKey && e.code === 'KeyQ') || (!mac && e.altKey && e.key === 'F4')) {
    return { 扱い: 'この機械で' };
  }
  const 主 = mac ? e.metaKey : e.ctrlKey;
  const mods =
    (e.shiftKey ? 修飾.SHIFT : 0) |
    (e.ctrlKey && !(主 && !mac) ? 修飾.CONTROL : 0) |
    (e.altKey ? 修飾.ALT : 0) |
    (e.metaKey && !(主 && mac) ? 修飾.META : 0) |
    (主 ? 修飾.主 : 0);
  if (特別なキー.has(e.key)) return { 扱い: '送る', 入力: { kind: 'key', name: e.key, mods } };
  // Shift だけ（か無し）で打つ文字は、打つ欄で文字にして送る
  if ((mods & ~修飾.SHIFT) === 0) return { 扱い: '打つ欄へ' };
  const 名 = 文字のキーの名(e);
  if (!名) return { 扱い: '捨てる' };
  return { 扱い: '送る', 入力: { kind: 'key', name: 名, mods } };
}

/** **打つ欄に入った文字を、送れる形にする。**改行などの制御文字は除く（改行は Enter のキーで送る）。 */
export function 送る文字(字: string): string {
  // 制御文字（改行・タブなど）を落とす
  // eslint-disable-next-line no-control-regex
  return 字.replace(/[\u0000-\u001f\u007f]/g, '');
}

/** **ホイールの量を目盛りにする**（画素なら 40 画素で 1 目盛り・少しでも回せば 1）。 */
export function 目盛り(量: number, 行で: boolean): number {
  if (量 === 0) return 0;
  const 目 = 行で ? 量 : 量 / 40;
  const 丸め = Math.round(目);
  if (丸め === 0) return 目 > 0 ? 1 : -1;
  return Math.max(-100, Math.min(100, 丸め));
}

/**
 * **マウスを動かすのをまとめる。**`間` ミリ秒に 1 回、最後の位置だけを送る（1 秒に 60 回まで）。
 * 押す・離すの前には `吐く` で溜めた位置を先に送る（押した場所がずれないように）。
 */
export class 動きのまとめ {
  #溜め: { x: number; y: number } | null = null;
  #待ち: unknown = null;

  constructor(
    private readonly 送る: (位置: { x: number; y: number }) => void,
    private readonly 間 = 16,
    private readonly 後で: (f: () => void, ms: number) => unknown = (f, ms) => setTimeout(f, ms),
  ) {}

  /** 位置を足す。間が来たら最後の位置を送る。 */
  足す(位置: { x: number; y: number }) {
    this.#溜め = 位置;
    if (this.#待ち !== null) return;
    this.#待ち = this.後で(() => {
      this.#待ち = null;
      this.吐く();
    }, this.間);
  }

  /** 溜めた位置があれば、いま送る。 */
  吐く() {
    const 位置 = this.#溜め;
    this.#溜め = null;
    if (位置) this.送る(位置);
  }
}
