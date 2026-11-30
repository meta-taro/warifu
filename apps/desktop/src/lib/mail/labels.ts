// **仕分けの札の言い方**（0.1.64）。受信箱の一覧と、メールの冒頭の「なぜこの仕分けか」で同じ言い方にする。
import type { MessageKey } from '$lib/i18n/messages';

/** 札（`warifu-read` の札の名）から、画面の言い方の鍵へ。知らない札は未分類として言う。 */
export const 札の名: Record<string, MessageKey> = {
  なりすまし疑い: 'mail.tag.spoof',
  迷惑: 'mail.tag.spam',
  請求: 'mail.tag.billing',
  受注: 'mail.tag.order',
  問い合わせ: 'mail.tag.inquiry',
  知らせ: 'mail.tag.notice',
  広告: 'mail.tag.ad',
  未分類: 'mail.tag.unsorted'
};

export function 札の鍵(札: string): MessageKey {
  return 札の名[札] ?? 'mail.tag.unsorted';
}
