<script lang="ts">
  // **```a2ui の囲みを部品で描く**（試作）。読むのは `./a2ui`、描くのは A2UI の Lit の描き手。
  // 押したら `押した` に返す —— 発言への返信として席へ届ける（ChatPanel が送る）。
  import '@a2ui/lit';
  import { Catalog, MessageProcessor } from '@a2ui/web_core';
  import {
    A2uiButton,
    A2uiCard,
    A2uiColumn,
    A2uiDivider,
    A2uiRow,
    A2uiText,
    injectBasicCatalogStyles,
  } from '@a2ui/web_core/catalogs/basic/v1';
  import { 押した返し, 部品を読む, 目録の名 } from './a2ui';

  type Props = {
    文: string;
    /** 押したときに席へ返す文を受ける。渡さなければ押せない（見るだけ） */
    押した?: (返す文: string) => void;
  };
  let { 文, 押した }: Props = $props();

  const 読んだ = $derived(部品を読む(文));
  let 面 = $state<unknown>(null);
  let 済み = $state<string | null>(null);
  let 誤り = $state<string | null>(null);

  injectBasicCatalogStyles();
  const 目録 = new Catalog(目録の名, '1.0', [A2uiText, A2uiRow, A2uiColumn, A2uiCard, A2uiDivider, A2uiButton]);

  $effect(() => {
    const r = 読んだ;
    if ('訳' in r) return;
    const 処理 = new MessageProcessor([目録], (a) => {
      if (済み !== null || !押した) return;
      済み = a.userMessage ?? a.name;
      押した(押した返し({ name: a.name, 見出し: a.userMessage ?? null, 中身: a }));
    });
    const 見張り = 処理.onSurfaceCreated((s) => {
      if (s.id === r.面) 面 = s;
    });
    const 誤りたち = 処理.processMessagesWithErrors(r.文たち);
    誤り = 誤りたち.length > 0 ? JSON.stringify(誤りたち[0]) : null;
    return () => {
      見張り.unsubscribe();
      処理.dispose();
      面 = null;
    };
  });
</script>

{#if '訳' in 読んだ}
  <p class="why">部品を描けません：{読んだ.訳}</p>
  <pre>{文}</pre>
{:else}
  <div class="a2ui" class:done={済み !== null} inert={済み !== null || !押した}>
    {#if 面}<a2ui-surface surface={面}></a2ui-surface>{/if}
  </div>
  {#if 誤り}<p class="why">{誤り}</p>{/if}
  {#if 済み !== null}<p class="sent">［{済み}］を押して、席へ返しました</p>{/if}
{/if}

<style>
  .a2ui {
    padding: 8px 0;
  }
  .a2ui.done {
    opacity: 0.55;
  }
  .why,
  .sent {
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
    margin: 4px 0 0;
  }
  .why {
    color: var(--warning-fg);
  }
  pre {
    white-space: pre-wrap;
  }
</style>
