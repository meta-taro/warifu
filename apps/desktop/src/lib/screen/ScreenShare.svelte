<script lang="ts">
  // **画面を見る**（0.1.75・`screen.ts`）。見る側の窓と、見せている側の帯。
  //
  // 見せるかを決めるのは見せる側の機械（任せる相手にだけ・直接の線でだけ）。
  // 見せている間は帯を出し続け、［止める］でいつでもやめられる。
  import { onMount } from 'svelte';
  import {
    EVENT_SCREEN,
    onEvent,
    screenShareState,
    screenShareStop,
    screenView,
    screenViewStop,
  } from '$lib/bridge';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import Icon from '$lib/ui/Icon.svelte';
  import {
    初めの様子,
    当てる,
    送れなかった,
    閉じた,
    頼んだ,
    type 画面の知らせ,
    type 画面の様子,
  } from './screen';

  interface Props {
    locale: Locale;
    /** 機械の鍵から、画面で呼ぶ名前。 */
    名: (key: string) => string;
  }

  const { locale, 名 }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 様子 = $state<画面の様子>(初めの様子);

  const 訳を読む = (e: unknown) =>
    typeof e === 'object' && e && 'message' in e ? String(e.message) : String(e);

  /** **相手の画面を見せてと頼む**（参加者の欄の［画面を見る］から）。 */
  export function 見る(peer: string, room: string) {
    様子 = 頼んだ(様子, peer, room);
    screenView(peer, room).catch((e: unknown) => {
      様子 = 送れなかった(様子, format(t('screen.sendFailed'), { reason: 訳を読む(e) }));
    });
  }

  function 閉じる() {
    様子 = 閉じた(様子);
    void screenViewStop().catch(() => {});
  }

  onMount(() => {
    let やめる: (() => void) | null = null;
    void onEvent<画面の知らせ>(EVENT_SCREEN, (知) => {
      様子 = 当てる(様子, 知);
    }).then((un) => (やめる = un));
    // 画面を開き直したときは、見せている帯を戻す
    void screenShareState()
      .then((知) => {
        if (知) 様子 = 当てる(様子, 知);
      })
      .catch(() => {});
    return () => やめる?.();
  });

  const 見る様子 = $derived(様子.見る);
</script>

{#if 様子.見せる}
  <!-- **見せている間は、帯を出し続ける。**見せている側の人が、いつでも止められるように -->
  <div class="sharing" role="status">
    <Icon name="camera" size={14} />
    <span class="what" title={format(t('screen.sharing'), { name: 名(様子.見せる.peer) })}
      >{format(t('screen.sharing'), { name: 名(様子.見せる.peer) })}</span
    >
    <button type="button" class="stop" onclick={() => void screenShareStop()}>{t('screen.stop')}</button>
  </div>
{/if}

{#if 見る様子}
  <div class="viewer" role="dialog" aria-label={format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}>
    <div class="head">
      <h2 title={format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}>
        {format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}
      </h2>
      <button type="button" class="close" onclick={閉じる}>{t('screen.close')}</button>
    </div>
    <div class="stage">
      {#if 見る様子.絵 && 見る様子.段 !== '断られた'}
        <img src={見る様子.絵} alt={format(t('screen.viewTitle'), { name: 名(見る様子.peer) })} />
      {/if}
      {#if 見る様子.段 === '待つ'}
        <p class="note">{t('screen.waiting')}</p>
      {:else if 見る様子.段 === '断られた'}
        <p class="note">{format(t('screen.refused'), { reason: 見る様子.訳 ?? '' })}</p>
      {:else if 見る様子.段 === '終わった'}
        <p class="note over">{t('screen.stopped')}</p>
      {/if}
    </div>
  </div>
{/if}

<style>
  .sharing {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0.5rem 0.75rem 0;
    padding: 0.5rem 0.75rem;
    border-radius: var(--radius-md);
    background: var(--warning-bg);
    color: var(--warning-fg);
    font-weight: 600;
  }

  .sharing .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sharing .stop {
    flex: none;
  }

  .viewer {
    position: fixed;
    inset: 1.5rem;
    z-index: 50;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    box-shadow: var(--shadow-lg);
    overflow: hidden;
  }

  .viewer .head {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--border);
  }

  .viewer h2 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font-size: var(--text-md-size);
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-sunken);
  }

  /* **窓に収める**（縦横の比は保つ） */
  .stage img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }

  .note {
    margin: 1rem;
    max-width: 36rem;
    color: var(--text-secondary);
    text-align: center;
  }

  .note.over {
    position: absolute;
    bottom: 0.5rem;
    padding: 0.4rem 0.75rem;
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
  }
</style>
