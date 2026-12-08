// **メールの規則を、画面で人が作る**（0.1.69）。
//
// 規則は「この送り元の通は、この目印があれば、この項目を抜く」という決まり。当たった通は、
// エージェントが structured の段（抜いた項目だけ）で読める。**作るのも外すのも人だけ**で、
// 形の最後の確かめは本体（warifu-read の RuleStore::approve）が行う。ここは画面で先に言うための写し。
import type { MessageKey } from '$lib/i18n/messages';

export type 優先度 = 'Low' | 'Normal' | 'High';
export type 抜く項目 = { 名: string; 後ろ: string; まで: string | null };

/** 本体へ渡す案（`mail_rule_approve`）。 */
export type 規則の案 = {
  送信元: string;
  種類: string;
  優先度: 優先度;
  要判断: boolean;
  目印: string[];
  抽出: 抜く項目[];
};

/** 本体から来る承認済みの規則。`番号` は外すときに使う。 */
export type 規則の行 = 規則の案 & { 番号: number };

/** 画面の欄の中身（目印と抽出は 1 行 1 つの文字）。 */
export type 規則の入力 = {
  送信元: string;
  種類: string;
  優先度: 優先度;
  要判断: boolean;
  目印: string;
  抽出: string;
};

/** warifu-read の `Kind::new` と同じ形（英小文字・数字・点。点は区切りにだけ・64 字まで）。 */
export function 種類の形が正しい(s: string): boolean {
  return s.length > 0 && s.length <= 64 && /^[a-z0-9]+(\.[a-z0-9]+)*$/.test(s);
}

export function 目印を読む(text: string): string[] {
  return text
    .split('\n')
    .map((l) => l.trim())
    .filter((l) => l !== '');
}

/** 「名前 = 目印の語」を 1 行 1 つ読む。読めない行は 1 から数えた行番号で返す（空行は数えるが捨てる）。 */
export function 抽出を読む(text: string): { 抽出: 抜く項目[]; 読めない行: number[] } {
  const 抽出: 抜く項目[] = [];
  const 読めない行: number[] = [];
  text.split('\n').forEach((行, i) => {
    if (行.trim() === '') return;
    const 区切り = 行.indexOf('=');
    const 名 = 区切り < 0 ? '' : 行.slice(0, 区切り).trim();
    const 後ろ = 区切り < 0 ? '' : 行.slice(区切り + 1).trim();
    if (名 === '' || 後ろ === '') {
      読めない行.push(i + 1);
      return;
    }
    抽出.push({ 名, 後ろ, まで: null });
  });
  return { 抽出, 読めない行 };
}

/** 本文で試す。Rust の `Extract::apply` と同じく、**最初の 1 か所**の後ろを行末（または `まで`）まで取り、前後の空白を落とす。 */
export function 抜いてみる(本文: string, 抽出: 抜く項目[]): { 名: string; 値: string }[] {
  return 抽出.map(({ 名, 後ろ, まで }) => {
    const 位置 = 本文.indexOf(後ろ);
    if (位置 < 0) return { 名, 値: '' };
    const 残り = 本文.slice(位置 + 後ろ.length);
    const 終わり = まで ? 残り.indexOf(まで) : 残り.indexOf('\n');
    return { 名, 値: (終わり < 0 ? 残り : 残り.slice(0, 終わり)).trim() };
  });
}

/** 目印が**すべて**本文にあるか（warifu-read の当たり判定と同じ）。 */
export function 目印が当たるか(本文: string, 目印: string[]): boolean {
  return 目印.every((m) => 本文.includes(m));
}

// eslint-disable-next-line no-control-regex
const 制御文字 = /[\u0000-\u001f\u007f]/;

/** 欄の中身を確かめて、本体へ渡す形にする。だめなら訳の鍵を返す。 */
export function 案を確かめる(入力: 規則の入力): { ok: true; 案: 規則の案 } | { ok: false; 鍵: MessageKey } {
  const 種類 = 入力.種類.trim();
  if (!種類の形が正しい(種類)) return { ok: false, 鍵: 'mail.rule.err.kind' };
  const 目印 = 目印を読む(入力.目印);
  const { 抽出, 読めない行 } = 抽出を読む(入力.抽出);
  if (読めない行.length > 0) return { ok: false, 鍵: 'mail.rule.err.extract' };
  if (抽出.length === 0) return { ok: false, 鍵: 'mail.rule.err.noExtract' };
  const 語 = [...目印, ...抽出.flatMap((e) => [e.名, e.後ろ])];
  if (語.some((w) => 制御文字.test(w))) return { ok: false, 鍵: 'mail.rule.err.control' };
  return {
    ok: true,
    案: { 送信元: 入力.送信元.trim(), 種類, 優先度: 入力.優先度, 要判断: 入力.要判断, 目印, 抽出 }
  };
}

/** その送り元の規則だけ（並びの順。**先に承認したものが当たる**）。 */
export function この送り元の規則(規則たち: 規則の行[], 送信元: string): 規則の行[] {
  return 規則たち.filter((r) => r.送信元 === 送信元);
}
