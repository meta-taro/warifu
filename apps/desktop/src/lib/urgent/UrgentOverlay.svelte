<script lang="ts">
  // **急ぎ（汽笛）**（0.1.77・`urgent.ts`）。相手の機械から届いた急ぎを、窓いっぱいに出す。
  //
  // 窓を全画面でいちばん前に出すのと、鳴らし続けるのは本体（`urgent.rs`）。ここは描いて、押されたら返すだけ。
  // 地の色を変えて、いつもの画面と見分けがつくようにする。押すまで消えない。
  import { 閉じ込める } from '$lib/ui/trap';
  import { onMount } from 'svelte';
  import { EVENT_URGENT, answerUrgent, onEvent, urgentCurrent } from '$lib/bridge';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import { 期限の時刻, 残りの分, type 急ぎ } from './urgent';

  interface Props {
    locale: Locale;
  }

  const { locale }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 出ている = $state<急ぎ | null>(null);
  let 今 = $state(Date.now());
  let 送っている = $state(false);

  const 残り = $derived(出ている ? 残りの分(出ている.期限, 今) : null);
  const 時刻 = $derived(出ている ? 期限の時刻(出ている.期限) : '');

  async function 答える(見た: boolean) {
    if (!出ている || 送っている) return;
    送っている = true;
    try {
      await answerUrgent(出ている.番号, 見た);
    } catch {
      // 握り潰す理由: もう下げていた（期限切れと重なった）。下げた知らせで消える
    } finally {
      送っている = false;
      出ている = null;
    }
  }

  onMount(() => {
    const 時計 = setInterval(() => (今 = Date.now()), 1000);
    let 外す: (() => void) | null = null;
    void onEvent<急ぎ | null>(EVENT_URGENT, (e) => {
      出ている = e;
      今 = Date.now();
    }).then((f) => (外す = f));
    // **立ち上がる前に届いていた分を取りに行く**
    void urgentCurrent()
      .then((e) => {
        if (e) 出ている = e;
      })
      .catch(() => {});
    return () => {
      clearInterval(時計);
      外す?.();
    };
  });
</script>

{#if 出ている}
  <div class="urgent" role="alertdialog" aria-modal="true" use:閉じ込める aria-labelledby="urgent-title">
    <h1 id="urgent-title">{format(t('urgent.title'), { place: 出ている.場所 })}</h1>
    <dl>
      <dt>{t('urgent.task')}</dt>
      <dd>{出ている.やること}</dd>
      <dt>{t('urgent.deadline')}</dt>
      <dd>
        {残り === null
          ? format(t('urgent.over'), { time: 時刻 })
          : format(t('urgent.left'), { min: String(残り), time: 時刻 })}
      </dd>
      <dt>{t('urgent.from')}</dt>
      <dd>{出ている.誰から}</dd>
      <dt>{t('urgent.where')}</dt>
      <dd>{出ている.見る場所}</dd>
    </dl>
    <p class="machine">{format(t('urgent.machine'), { machine: 出ている.機械 })}</p>
    <div class="buttons">
      <button class="seen" disabled={送っている} onclick={() => 答える(true)}>{t('urgent.seen')}</button>
      <button class="cannot" disabled={送っている} onclick={() => 答える(false)}>{t('urgent.cannot')}</button>
    </div>
  </div>
{/if}

<style>
  .urgent {
    position: fixed;
    inset: 0;
    z-index: 10000;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 2rem;
    padding: 3rem 4rem;
    background: var(--urgent-bg);
    color: var(--urgent-fg);
    overflow: auto;
  }

  h1 {
    margin: 0;
    font-size: clamp(2rem, 5vw, 4rem);
    line-height: 1.2;
  }

  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 1rem 2rem;
    margin: 0;
    font-size: clamp(1.25rem, 2.6vw, 2rem);
  }

  dt {
    font-weight: 700;
    opacity: 0.85;
  }

  dd {
    margin: 0;
    font-weight: 700;
    overflow-wrap: anywhere;
  }

  .machine {
    margin: 0;
    font-size: 1rem;
    opacity: 0.85;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 1.5rem;
  }

  button {
    min-width: 14rem;
    padding: 1rem 2rem;
    border-radius: 0.75rem;
    font-size: 1.5rem;
    font-weight: 700;
    cursor: pointer;
  }

  .seen {
    border: 3px solid var(--urgent-fg);
    background: var(--urgent-fg);
    color: var(--urgent-bg);
  }

  .cannot {
    border: 3px solid var(--urgent-fg);
    background: transparent;
    color: var(--urgent-fg);
  }

  button:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
