<script lang="ts">
  // **なぜこの仕分けか**（0.1.64）。メールの冒頭に置く。
  //
  // 機械の判定（ヘッダだけ・`warifu-read`）と、エージェントの判定（本文まで読んだ席が `mail_judge` で
  // 書いたもの）を、**どちらの判定か字で分かる形**で並べる。機械の判定は消さない。
  // 2 つの札が違えば「機械と違う」と言う（色だけに頼らない）。

  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import { 札の鍵 } from './labels';
  import type { エージェントの判定 } from './order';

  interface Props {
    locale: Locale;
    /** 機械の札。 */
    札: string;
    /** 機械の理由。 */
    理由: string[];
    /** エージェントの判定（無ければ `null`）。 */
    判定: エージェントの判定 | null;
  }
  const { locale, 札, 理由, 判定 }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];
  const 札を言う = (札: string) => t(札の鍵(札));

  function 時刻(秒: number): string {
    return new Date(秒 * 1000).toLocaleString(locale, {
      month: 'numeric',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit'
    });
  }

  const 違う = $derived(判定 !== null && 判定.札 !== 札);
</script>

<section class="why" class:spoof={札 === 'なりすまし疑い' || 判定?.札 === 'なりすまし疑い'} aria-label={t('mail.why.title')}>
  <h4 class="title">{t('mail.why.title')}</h4>
  {#if 判定}
    <div class="row agent">
      <p class="who">
        <span class="tag" data-tag={判定.札}>{札を言う(判定.札)}</span>
        <span>{format(t('mail.why.agent'), { who: 判定.誰, at: 時刻(判定.時) })}</span>
        {#if 違う}<span class="differs">{t('mail.why.differs')}</span>{/if}
      </p>
      <p class="reason">{判定.理由}</p>
    </div>
  {/if}
  <div class="row machine">
    <p class="who">
      <span class="tag" data-tag={札}>{札を言う(札)}</span>
      <span>{t('mail.why.machine')}</span>
    </p>
    {#if 理由.length > 0}
      <ul>
        {#each 理由 as r (r)}<li>{r}</li>{/each}
      </ul>
    {:else}
      <p class="reason hint">{t('mail.noRule')}</p>
    {/if}
  </div>
</section>

<style>
  .why {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    font-size: var(--text-xs-size);
    background: var(--bg-subtle);
    border-radius: var(--radius-md);
  }
  .why.spoof {
    background: var(--danger-bg);
  }
  .title {
    margin: 0;
    font-size: var(--text-xs-size);
    font-weight: 600;
    color: var(--text-secondary);
  }
  .row {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .row.agent {
    padding-bottom: 6px;
    border-bottom: 1px solid var(--border);
  }
  .who {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 0;
    color: var(--text-secondary);
  }
  .reason {
    margin: 0;
    color: var(--text-primary);
  }
  .reason.hint {
    color: var(--text-secondary);
  }
  .differs {
    padding: 0 6px;
    font-weight: 600;
    color: var(--warning-fg);
    background: var(--warning-bg);
    border-radius: var(--radius-full);
  }
  .tag {
    padding: 0 8px;
    color: var(--neutral-fg);
    background: var(--neutral-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  .tag[data-tag='なりすまし疑い'] {
    color: var(--danger-fg);
    background: var(--danger-bg);
    font-weight: 600;
  }
  .tag[data-tag='受注'],
  .tag[data-tag='問い合わせ'] {
    color: var(--info-fg);
    background: var(--info-bg);
  }
  .tag[data-tag='請求'] {
    color: var(--warning-fg);
    background: var(--warning-bg);
  }
  ul {
    margin: 0;
    padding-left: 1em;
    list-style: disc;
    color: var(--text-primary);
  }
</style>
