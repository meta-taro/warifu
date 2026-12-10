<script lang="ts">
  // ルームの行の右クリックのメニュー（0.1.69）。アイコンと色を選ぶ。
  // 押したらすぐ効く（［決める］を挟まない）。元に戻すも 1 回で済む。
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, type MessageKey } from '$lib/i18n/messages';
  import Icon from '$lib/ui/Icon.svelte';
  import { 選べるアイコン, 選べる色, type ルームの印, type 色の名 } from './room-look';

  interface Props {
    locale: Locale;
    x: number;
    y: number;
    印: ルームの印 | undefined;
    変える: (変え: ルームの印 | null) => void;
    閉じる: () => void;
  }
  let { locale, x, y, 印, 変える, 閉じる }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];
  const 色たち = Object.keys(選べる色) as 色の名[];
  const 色の言い方 = (c: 色の名) => t(`room.look.color.${c}` as MessageKey);

  let 枠 = $state<HTMLDivElement | null>(null);
  // 窓の端からはみ出さないように寄せる
  let 左 = $state(0);
  let 上 = $state(0);
  $effect(() => {
    const w = 枠?.offsetWidth ?? 0;
    const h = 枠?.offsetHeight ?? 0;
    左 = Math.max(4, Math.min(x, window.innerWidth - w - 4));
    上 = Math.max(4, Math.min(y, window.innerHeight - h - 4));
  });
</script>

<svelte:window
  onclick={閉じる}
  onkeydown={(e) => e.key === 'Escape' && 閉じる()}
  onblur={閉じる}
  oncontextmenu={閉じる}
/>

<div
  class="menu"
  bind:this={枠}
  style="left: {左}px; top: {上}px"
  role="menu"
  tabindex="-1"
  onclick={(e) => e.stopPropagation()}
  onkeydown={() => {}}
>
  <p class="head">{t('room.look.icon')}</p>
  <div class="grid">
    {#each 選べるアイコン as 名 (名)}
      <button
        type="button"
        role="menuitemradio"
        aria-checked={(印?.アイコン ?? 'chat') === 名}
        aria-label={名}
        title={名}
        class:on={(印?.アイコン ?? 'chat') === 名}
        style={印?.色 ? `color: ${選べる色[印.色]}` : ''}
        onclick={() => {
          変える({ アイコン: 名 });
          閉じる();
        }}><Icon name={名} /></button
      >
    {/each}
  </div>
  <p class="head">{t('room.look.color')}</p>
  <div class="grid">
    <button
      type="button"
      role="menuitemradio"
      aria-checked={!印?.色}
      aria-label={t('room.look.color.none')}
      title={t('room.look.color.none')}
      class="swatch none"
      class:on={!印?.色}
      onclick={() => {
        変える({ 色: undefined });
        閉じる();
      }}
    ></button>
    {#each 色たち as c (c)}
      <button
        type="button"
        role="menuitemradio"
        aria-checked={印?.色 === c}
        aria-label={色の言い方(c)}
        title={色の言い方(c)}
        class="swatch"
        class:on={印?.色 === c}
        style="background: {選べる色[c]}"
        onclick={() => {
          変える({ 色: c });
          閉じる();
        }}
      ></button>
    {/each}
  </div>
  <hr />
  <button
    type="button"
    role="menuitem"
    class="reset"
    disabled={!印}
    onclick={() => {
      変える(null);
      閉じる();
    }}>{t('room.look.reset')}</button
  >
</div>

<style>
  .menu {
    position: fixed;
    z-index: 100;
    width: 236px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: var(--space-2);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
  }
  .head {
    margin: 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-secondary);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 28px);
    gap: 4px;
  }
  .grid button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-primary);
    cursor: pointer;
  }
  .grid button:hover {
    background: var(--bg-hover);
  }
  .grid button.on {
    border-color: var(--text-primary);
  }
  .swatch {
    border-radius: var(--radius-full) !important;
  }
  .swatch.none {
    background: var(--bg-app) !important;
    border: 1px dashed var(--border-strong) !important;
  }
  .swatch.on {
    box-shadow: 0 0 0 2px var(--bg-elevated), 0 0 0 4px var(--text-primary);
  }
  .swatch.none.on {
    border-style: solid !important;
    border-color: var(--text-primary) !important;
  }
  hr {
    width: 100%;
    margin: 2px 0;
    border: 0;
    border-top: 1px solid var(--border);
  }
  .reset {
    padding: 5px var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-sm-size);
    text-align: left;
    cursor: pointer;
  }
  .reset:hover:not(:disabled) {
    background: var(--bg-hover);
  }
  .reset:disabled {
    color: var(--text-tertiary);
    cursor: default;
  }
  button:focus-visible {
    outline: 3px solid var(--accent-subtle);
    outline-offset: -1px;
  }
</style>
