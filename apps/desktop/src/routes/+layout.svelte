<script lang="ts">
  import '$lib/styles/tokens.css';
  // 幕（まんなかに出す窓）。**部品ごとの style では当たらない**ので、ここで入れる
  import '$lib/styles/overlay.css';
  // 打ち込む所の見た目。**唯一の出典**（部品側で上書きするのは幅と行数だけ）
  import '$lib/styles/forms.css';
  // ボタンの共通の形（0.1.63・`class="btn"`）。部品の中で書き忘れると既定の灰色の枠になっていた
  import '$lib/styles/buttons.css';
  // エージェントの専用カーソル（11-12）。画面のどこにでも重ねるので、ここで入れる
  import '$lib/styles/agent-cursor.css';
  import ContextMenu from '$lib/ui/ContextMenu.svelte';
  import { resolveLocale, type Locale } from '$lib/i18n/locales';

  let { children } = $props();

  // 右クリックは窓のどこでも出る。**画面ごとに置かない**（置き忘れが英語のまま残る）
  const locale: Locale = resolveLocale(
    typeof navigator === 'undefined' ? [] : [...navigator.languages],
  );
</script>

<ContextMenu {locale} />

<div class="app">
  {@render children()}
</div>

<style>
  /* **窓そのものは動かさない。**帯（タイトルバー）は上に据えたまま、
     中身だけが動くようにする。ここを開けると帯まで一緒にスクロールする */
  :global(html) {
    height: 100%;
    overflow: hidden;
  }
  :global(body) {
    height: 100%;
    overflow: hidden;
    margin: 0;
    background: var(--bg-app);
    color: var(--text-primary);
    font-family: var(--font-ui);
    font-size: var(--text-base-size);
    line-height: var(--text-base-line);
    -webkit-font-smoothing: antialiased;
  }
  .app {
    display: flex;
    flex-direction: column;
    height: 100%;
    /* 子（帯と中身）の側で動かす。ここでは動かさない */
    overflow: hidden;
  }
</style>
