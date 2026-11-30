// **差出人（From）の見せ方と、秘密の置き場の言い方**（0.1.63）。
//
// 送るのは人で、人は［送る］の帯で全文を見て押す。**From が見えないまま押させない** ——
// 別名（Gmail で承認した送信元アドレス）から送るときは、どの口から送るかも並べて出す。

import type { MessageKey } from '$lib/i18n/messages';

/** 帯に出す差出人。`差出人` の無い頼み（古い机）は、口のアドレスを差出人として出す。 */
export function 差出人を見せる(頼み: { 口: string; 差出人?: string | null }): { 差出人: string; 別名: boolean } {
  const 差出人 = 頼み.差出人?.trim() || 頼み.口;
  return { 差出人, 別名: 差出人.toLowerCase() !== 頼み.口.toLowerCase() };
}

/**
 * 秘密を置くボタンの字のキー。**OS の置き場の名前に合わせる**（macOS はキーチェーン、
 * Windows は資格情報マネージャー）。分からない OS は名前を言い当てない。
 *
 * @param 名乗り `navigator.userAgent`
 */
export function 秘密の置き場のキー(名乗り: string): MessageKey {
  if (名乗り.includes('Windows')) return 'mail.secret.save.windows';
  if (名乗り.includes('Mac')) return 'mail.secret.save';
  return 'mail.secret.save.other';
}
