<script lang="ts">
  // **会話の行に載るファイル**（M8・12-25）。
  //
  // 届いた行：送り手・名前・大きさ・指紋の頭を出し、人が［保存］を押したときだけ Downloads に置く。
  // 実行できる型なら、置く前に警告を出す。指紋は、送り手に「この指紋で合っていますか」と聞き返すため。
  // 送った行：何台へ渡したかと指紋を出す（受け手の画面と同じ指紋）。
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import type { 会話のファイル } from '$lib/meeting/announce';
  import { 大きさの字 } from './file-size';

  interface Props {
    locale: Locale;
    ファイル: 会話のファイル;
    /** 自分が送った行か。 */
    送った: boolean;
    /** ［保存］を押したとき。書いた道を返す。無ければ押し口を出さない。 */
    保存する?: (id: number) => Promise<string>;
  }

  const { locale, ファイル, 送った, 保存する }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 置いた = $state<string | null>(null);
  let しくじり = $state<string | null>(null);
  let 押している = $state(false);

  async function 保存() {
    if (!保存する || ファイル.id === undefined || 押している) return;
    押している = true;
    しくじり = null;
    try {
      置いた = await 保存する(ファイル.id);
    } catch (e) {
      しくじり = e instanceof Error ? e.message : String(e);
    } finally {
      押している = false;
    }
  }
</script>

<div class="file" class:warn={ファイル.executable && !送った}>
  <div class="head">
    <span class="name" title={ファイル.name}>{ファイル.name}</span>
    <span class="size">{大きさの字(ファイル.size)}</span>
  </div>
  {#if 送った}
    <p class="line">{format(t('chat.file.sent'), { n: String(ファイル.to ?? 0), fp: '\u2060' + ファイル.fingerprint.replace('-', '\u2011') })}</p>
  {:else}
    <p class="line fp">{format(t('chat.file.fingerprint'), { fp: ファイル.fingerprint })}</p>
    {#if ファイル.executable}
      <p class="line exec" role="note">{t('chat.file.exec')}</p>
    {/if}
    <p class="line hint">{format(t('chat.file.check'), { fp: ファイル.fingerprint })}</p>
    {#if 置いた}
      <p class="line done" role="status">{format(t('chat.file.saved'), { path: 置いた })}</p>
    {:else if 保存する && ファイル.id !== undefined}
      <button type="button" class="save" onclick={保存} disabled={押している}>{t('chat.file.save')}</button>
    {/if}
    {#if しくじり}
      <p class="line exec" role="alert">{しくじり}</p>
    {/if}
  {/if}
</div>

<style>
  .file {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
    max-width: 360px;
  }
  .file.warn {
    border-color: var(--danger-fg);
  }
  .head {
    display: flex;
    gap: 8px;
    align-items: baseline;
    min-width: 0;
  }
  .name {
    font-weight: 600;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .size {
    color: var(--text-secondary);
    font-size: var(--text-xs-size);
    flex: none;
  }
  .line {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }
  .fp {
    font-family: var(--font-mono);
    color: var(--text-primary);
    white-space: nowrap;
  }
  .exec {
    color: var(--danger-fg);
  }
  .done {
    color: var(--success-fg);
  }
  .save {
    align-self: flex-start;
    margin-top: 2px;
  }
</style>
