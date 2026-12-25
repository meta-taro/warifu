<script lang="ts">
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, type MessageKey } from '$lib/i18n/messages';
  import { 切り替える, 席の並び, type 選び as 選びの形 } from './room-seats';

  interface Props {
    locale: Locale;
    部屋id: string;
    /** この PC にいまつながっている席（呼び方）。 */
    つながっている: string[];
    読む: (部屋id: string) => Promise<選びの形>;
    決める: (部屋id: string, 選び: 選びの形) => Promise<void>;
  }
  let { locale, 部屋id, つながっている, 読む, 決める }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 選び = $state<選びの形 | undefined>(undefined);
  let 書けなかった = $state(false);
  $effect(() => {
    const id = 部屋id;
    void 読む(id).then((読んだ) => {
      if (id === 部屋id) 選び = 読んだ;
    });
  });
  const 並び = $derived(選び === undefined ? [] : 席の並び(つながっている, 選び));

  async function 置く(次: 選びの形) {
    const 前 = 選び;
    選び = 次;
    try {
      await 決める(部屋id, 次);
      書けなかった = false;
    } catch {
      // 書けなければ前に戻す。画面だけ変わって、席には前のまま渡る形にしない
      選び = 前;
      書けなかった = true;
    }
  }
</script>

<div class="seats">
  <span class="label">{t('room.seats.label')}</span>
  {#if 選び !== undefined}
    <label class="row">
      <input type="checkbox" checked={選び === null} onchange={(e) => void 置く(e.currentTarget.checked ? null : [])} />
      {t('room.seats.all')}
    </label>
    {#if 並び.length === 0}
      <p class="hint">{t('room.seats.none')}</p>
    {:else}
      <ul>
        {#each 並び as 行 (行.名)}
          <li>
            <label class="row">
              <input
                type="checkbox"
                checked={行.選んだ}
                disabled={選び === null}
                onchange={(e) => void 置く(切り替える(選び ?? null, つながっている, 行.名, e.currentTarget.checked))}
              />
              {行.名}{#if !行.つながっている}<span class="off">{t('room.seats.offline')}</span>{/if}
            </label>
          </li>
        {/each}
      </ul>
    {/if}
    {#if 書けなかった}<p class="hint bad">{t('room.seats.failed')}</p>{/if}
  {/if}
  <p class="hint">{t('room.seats.hint')}</p>
</div>

<style>
  .seats {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 8px;
  }
  .label {
    color: var(--text-secondary);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 0 0 20px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    color: var(--text-primary);
  }
  .off {
    color: var(--text-tertiary);
    margin-left: 4px;
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
  .bad {
    color: var(--danger-fg);
  }
</style>
