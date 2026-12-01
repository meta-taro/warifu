<script lang="ts">
  // **アドレスの列**（0.1.63）。複数のアドレスを 1 つのメーラーとして置く。
  //
  // 上に「すべての受信箱」と「送信済み」（0.1.66）、その下にアドレスを控えた順に並べる。
  // アドレスは、いま見ている箱（受信箱か送信済み）をその口に絞る。
  // 色の点は口が 2 つ以上のときだけ（一覧の行の点と同じ色）。色だけでは言わない —— 字でアドレスを出す。

  import type { 控えた口 } from '$lib/bridge';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import Icon from '$lib/ui/Icon.svelte';
  import { 口に色を振る, 色の点を出すか, 未読の数 } from './accounts';
  import type { メールの行 } from './order';

  interface Props {
    locale: Locale;
    口たち: 控えた口[];
    行たち: メールの行[];
    /** 選んでいるアドレス。`null` ならすべての受信箱。 */
    選んだ口: string | null;
    選ぶ: (user: string | null) => void;
    /** ［アドレスとコネクタ］を開く。 */
    開く: () => void;
    /** **見ている箱**（0.1.66）。受信箱か送信済み。 */
    箱?: '受信箱' | '送信済み';
    箱を選ぶ?: (箱: '受信箱' | '送信済み') => void;
  }
  const { locale, 口たち, 行たち, 選んだ口, 選ぶ, 開く, 箱 = '受信箱', 箱を選ぶ }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  const 色 = $derived(口に色を振る(口たち.map((口) => 口.user)));
  const 点を出す = $derived(色の点を出すか(口たち.length));
  const 全部の未読 = $derived(未読の数(行たち));
</script>

<nav class="addresses" aria-label={t('mail.addresses')}>
  <button
    type="button"
    class="acct all"
    class:on={箱 === '受信箱' && 選んだ口 === null}
    aria-pressed={箱 === '受信箱' && 選んだ口 === null}
    onclick={() => {
      箱を選ぶ?.('受信箱');
      選ぶ(null);
    }}
  >
    <Icon name="mail" size={16} />
    <span class="name">{t('mail.all')}</span>
    {#if 全部の未読 > 0}<span class="unread">{全部の未読}</span>{/if}
  </button>
  <!-- **送信済み**（0.1.66）。送った通は前はエージェントの口からしか見られなかった。下のアドレスで口に絞る -->
  {#if 箱を選ぶ}
    <button
      type="button"
      class="acct all"
      class:on={箱 === '送信済み' && 選んだ口 === null}
      aria-pressed={箱 === '送信済み' && 選んだ口 === null}
      onclick={() => {
        箱を選ぶ('送信済み');
        選ぶ(null);
      }}
    >
      <Icon name="enter" size={16} />
      <span class="name">{t('mail.sent')}</span>
    </button>
  {/if}

  <p class="label">{t('mail.addresses')}</p>
  {#each 口たち as 口 (口.user)}
    {@const 未読 = 未読の数(行たち, 口.user)}
    <button
      type="button"
      class="acct"
      class:on={選んだ口 === 口.user}
      aria-pressed={選んだ口 === 口.user}
      onclick={() => 選ぶ(口.user)}
    >
      {#if 点を出す}<span class="dot" style={`--mail-hue: ${色.get(口.user) ?? 0}`} aria-hidden="true"></span>{/if}
      <span class="body">
        <span class="addr" title={口.user}>{口.user}</span>
        <span class="chips">
          <span class="chip">{t(`mail.kind.${口.kind}`)}</span>
        </span>
      </span>
      {#if 未読 > 0}<span class="unread">{未読}</span>{/if}
    </button>
  {/each}

  <button type="button" class="acct manage" onclick={開く}>
    <Icon name="plus" size={16} />
    <span class="name">{t('mail.manage')}</span>
  </button>
  <p class="sr">{format(t('mail.counts'), { n: String(口たち.length), unread: String(全部の未読) })}</p>
</nav>

<style>
  .addresses {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 220px;
    flex: none;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--space-3) var(--space-2);
    background: var(--bg-subtle);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .acct {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    min-height: 40px;
    padding: 6px var(--space-2);
    text-align: left;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--text-primary);
    background: transparent;
    border: 0;
    border-radius: var(--radius-md);
    cursor: pointer;
  }
  .acct:hover {
    background: var(--bg-hover);
  }
  .acct.on {
    background: var(--accent-subtle);
    font-weight: 600;
  }
  .acct.manage {
    margin-top: var(--space-1);
    color: var(--accent);
    font-weight: 600;
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .label {
    margin: var(--space-3) var(--space-2) 2px;
    font-size: var(--text-2xs-size);
    font-weight: 600;
    color: var(--text-secondary);
  }
  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: var(--radius-full);
    background: oklch(62% 0.14 var(--mail-hue));
  }
  .body {
    display: flex;
    flex: 1;
    min-width: 0;
    flex-direction: column;
    gap: 2px;
  }
  .addr {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-xs-size);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .chip {
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    color: var(--neutral-fg);
    background: var(--neutral-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  .unread {
    flex: none;
    font-size: var(--text-xs-size);
    font-weight: 600;
    color: var(--accent);
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
