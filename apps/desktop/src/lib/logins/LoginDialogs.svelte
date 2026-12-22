<script lang="ts">
  // **パスワード帳の、人が決める窓**（0.1.69）。画面の真ん中に大きく出す。
  //
  // - 届いた：「○○さんから『…』（ID: …）が届きました」［受け取る］［受け取らない］。パスワードは出さない
  // - エージェントが使いたい：「○○（エージェント）が『…』を使いたいと言っています（訳）」［渡す］［渡さない］
  //   ［このエージェントにはずっと渡す］（0.1.74）：同じエージェントが同じログインを何度も使う作業で、毎回人を呼ばない
  // - 1 つずつ出す（届いたものが先）。どのボタンもエージェントのカーソルでは押せない（`data-agent-hands-off`）
  import { 閉じ込める } from '$lib/ui/trap';
  import type { Locale } from '../i18n/locales';
  import { MESSAGES, format, type MessageKey } from '../i18n/messages';
  import type { ログインの頼み, 届いたログイン } from '../bridge';
  import Icon from '../ui/Icon.svelte';

  interface Props {
    locale: Locale;
    届いたもの: readonly 届いたログイン[];
    頼みたち: readonly ログインの頼み[];
    受け取る: (番号: string, 受ける: boolean) => void;
    /** `ずっと` は［このエージェントにはずっと渡す］（0.1.74）。渡すと同時に、次からこの組は聞かない */
    答える: (番号: number, 渡す: boolean, ずっと?: boolean) => void;
  }
  const p: Props = $props();
  const t = (key: MessageKey) => MESSAGES[p.locale][key];

  const 届いた = $derived(p.届いたもの[0] ?? null);
  const 頼み = $derived(届いた ? null : (p.頼みたち[0] ?? null));
  const 残り = $derived(p.届いたもの.length + p.頼みたち.length - 1);
  /** 名乗りが「〜のエージェント」「… agent」で終わるなら、見出しに（エージェント）を重ねない（0.1.74） */
  const 名乗りに入っているか = (名: string) => /(エージェント|agent|代理|에이전트)\s*$/i.test(名);
</script>

{#if 届いた}
  <div class="幕" role="presentation">
    <div class="箱 login-ask" role="alertdialog" aria-modal="true" use:閉じ込める aria-labelledby="login-offer-title" data-agent-hands-off>
      <p class="icon"><Icon name="key" size={28} /></p>
      <p class="what big" id="login-offer-title">
        {format(t('logins.offer.title'), { who: 届いた.渡した人, name: 届いた.title, id: 届いた.username })}
      </p>
      {#if 届いた.エージェント}
        <p class="for">{format(t(名乗りに入っているか(届いた.エージェント) ? 'logins.offer.forAgentBare' : 'logins.offer.forAgent'), { agent: 届いた.エージェント })}</p>
      {/if}
      <p class="hint">{t('logins.offer.hint')}</p>
      <div class="tail 押す列">
        <button type="button" class="quiet 左へ" onclick={() => p.受け取る(届いた.番号, false)}>
          {t('logins.offer.decline')}
        </button>
        <button type="button" onclick={() => p.受け取る(届いた.番号, true)}>{t('logins.offer.accept')}</button>
      </div>
      {#if 残り > 0}<p class="hint more">+{残り}</p>{/if}
    </div>
  </div>
{:else if 頼み}
  <div class="幕" role="presentation">
    <div class="箱 login-ask" role="alertdialog" aria-modal="true" use:閉じ込める aria-labelledby="login-use-title" data-agent-hands-off>
      <p class="icon"><Icon name="key" size={28} /></p>
      <p class="what big" id="login-use-title">
        {format(t(名乗りに入っているか(頼み.エージェント) ? 'logins.use.titleBare' : 'logins.use.title'), { agent: 頼み.エージェント, name: 頼み.title })}
      </p>
      {#if 頼み.username}<p class="for">{format(t('logins.use.id'), { id: 頼み.username })}</p>{/if}
      <p class="why"><span class="label">{t('logins.use.why')}</span>{頼み.訳}</p>
      <p class="hint">{t('logins.use.hint')}</p>
      <div class="tail 押す列">
        <button type="button" class="quiet 左へ" onclick={() => p.答える(頼み.番号, false)}>
          {t('logins.use.keep')}
        </button>
        <button type="button" class="quiet" onclick={() => p.答える(頼み.番号, true, true)}>
          {t('logins.use.always')}
        </button>
        <button type="button" onclick={() => p.答える(頼み.番号, true)}>{t('logins.use.give')}</button>
      </div>
      <p class="hint">{t('logins.use.alwaysHint')}</p>
      {#if 残り > 0}<p class="hint more">+{残り}</p>{/if}
    </div>
  </div>
{/if}

<style>
  .login-ask {
    width: 520px;
    gap: var(--space-3);
    padding: var(--space-6);
  }
  .icon {
    margin: 0;
    color: var(--accent);
  }
  .big {
    font-size: var(--text-lg-size);
    line-height: var(--text-lg-line);
    overflow-wrap: anywhere;
  }
  .for {
    margin: 0;
    font-size: var(--text-base-size);
    color: var(--text-primary);
  }
  .why {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
    color: var(--text-primary);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .why .label {
    margin-right: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm-size);
  }
  .hint {
    margin: 0;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
  }
  .more {
    text-align: right;
  }
</style>
