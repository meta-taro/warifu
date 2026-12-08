<script lang="ts">
  // **この送り元の規則**（0.1.69）。開いた通の下に置く。
  //
  // 規則があると、エージェントはその送り元の通を structured の段（決めた項目だけ）で読める。
  // **作るのも外すのも人だけ**（エージェントの口には承認の道具が無い）。
  // 承認の前に、いま開いている通で「何が抜けるか」を見せる。見ずに承認すると、空の項目を渡す規則ができる。

  import { onMount } from 'svelte';

  import { mailRules, mailRuleApprove, mailRuleRemove } from '$lib/bridge';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import {
    案を確かめる,
    抽出を読む,
    抜いてみる,
    目印を読む,
    目印が当たるか,
    この送り元の規則,
    type 規則の行,
    type 優先度
  } from './rule';

  interface Props {
    locale: Locale;
    /** 開いた通の差出人のアドレス。 */
    送信元: string;
    /** 開いた通の本文（まだ開けていなければ `null`）。試すのに使うだけで、どこにも送らない。 */
    本文: string | null;
  }
  const { locale, 送信元, 本文 }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 規則たち = $state<規則の行[]>([]);
  let 作っている = $state(false);
  let 種類 = $state('');
  let 目印 = $state('');
  let 抽出 = $state('');
  let 優先 = $state<優先度>('Normal');
  let 要判断 = $state(false);
  let 知らせ = $state<string | null>(null);
  let 誤り = $state<string | null>(null);
  let 送っている = $state(false);

  const この送り元 = $derived(この送り元の規則(規則たち, 送信元));
  const 試し = $derived.by(() => {
    if (本文 === null) return null;
    const { 抽出: 項目 } = 抽出を読む(抽出);
    return { 当たる: 目印が当たるか(本文, 目印を読む(目印)), 値: 抜いてみる(本文, 項目) };
  });

  async function 読む() {
    try {
      規則たち = (await mailRules()) ?? [];
    } catch (e) {
      誤り = String((e as { message?: string })?.message ?? e);
    }
  }
  onMount(読む);

  // 別の通を開いたら、欄と知らせを閉じる（前の送り元の案を、次の送り元で承認しない）
  let 前の送信元 = '';
  $effect(() => {
    if (送信元 !== 前の送信元) {
      前の送信元 = 送信元;
      作っている = false;
      知らせ = null;
      誤り = null;
    }
  });

  function 始める() {
    種類 = '';
    目印 = '';
    抽出 = '';
    優先 = 'Normal';
    要判断 = false;
    知らせ = null;
    誤り = null;
    作っている = true;
  }

  async function 承認() {
    const 確かめ = 案を確かめる({ 送信元, 種類, 優先度: 優先, 要判断, 目印, 抽出 });
    if (!確かめ.ok) {
      誤り = t(確かめ.鍵);
      return;
    }
    送っている = true;
    誤り = null;
    try {
      規則たち = (await mailRuleApprove(確かめ.案)) ?? [];
      作っている = false;
      知らせ = t('mail.rule.saved');
    } catch (e) {
      誤り = String((e as { message?: string })?.message ?? e);
    } finally {
      送っている = false;
    }
  }

  async function 外す(行: 規則の行) {
    送っている = true;
    誤り = null;
    try {
      規則たち = (await mailRuleRemove(行.番号, 行.送信元)) ?? [];
      知らせ = t('mail.rule.removed');
    } catch (e) {
      誤り = String((e as { message?: string })?.message ?? e);
      await 読む();
    } finally {
      送っている = false;
    }
  }

  const 行の言い方 = (r: 規則の行) =>
    format(t('mail.rule.row'), {
      kind: r.種類,
      markers: r.目印.length > 0 ? r.目印.map((m) => `「${m}」`).join(' ') : '—',
      fields: r.抽出.map((e) => e.名).join('・') || '—'
    });
</script>

<section class="rule" aria-label={t('mail.rule.title')}>
  <div class="head">
    <h4 class="title">{t('mail.rule.title')}</h4>
    {#if !作っている}
      <button type="button" class="btn small" onclick={始める}>{t('mail.rule.open')}</button>
    {/if}
  </div>

  {#if この送り元.length > 0}
    <p class="hint">{t('mail.rule.existing')}</p>
    <ul class="list">
      {#each この送り元 as r (r.番号)}
        <li>
          <span class="what" title={行の言い方(r)}>{行の言い方(r)}</span>
          <button type="button" class="btn small quiet" disabled={送っている} onclick={() => 外す(r)}>{t('mail.rule.remove')}</button>
        </li>
      {/each}
    </ul>
  {:else if !作っている}
    <p class="hint">{t('mail.rule.none')}</p>
  {/if}

  {#if 作っている}
    <form
      class="form"
      onsubmit={(e) => {
        e.preventDefault();
        void 承認();
      }}
    >
      <p class="lead">{t('mail.rule.lead')}</p>
      <label class="field">
        <span>{t('mail.rule.kind')}</span>
        <input type="text" bind:value={種類} spellcheck="false" autocomplete="off" placeholder="invoice" />
      </label>
      <label class="field">
        <span>{t('mail.rule.markers')}</span>
        <textarea bind:value={目印} rows="2" spellcheck="false"></textarea>
      </label>
      <label class="field">
        <span>{t('mail.rule.extracts')}</span>
        <textarea bind:value={抽出} rows="4" spellcheck="false" placeholder="金額 = 合計"></textarea>
      </label>
      <div class="row">
        <label class="field">
          <span>{t('mail.rule.priority')}</span>
          <select bind:value={優先}>
            <option value="Low">{t('mail.rule.priority.Low')}</option>
            <option value="Normal">{t('mail.rule.priority.Normal')}</option>
            <option value="High">{t('mail.rule.priority.High')}</option>
          </select>
        </label>
        <label class="check"><input type="checkbox" bind:checked={要判断} />{t('mail.rule.action')}</label>
      </div>

      {#if 試し && 試し.値.length > 0}
        <div class="preview">
          <p class="preview-head">{t('mail.rule.preview')}</p>
          {#if !試し.当たる}<p class="warn">{t('mail.rule.preview.miss')}</p>{/if}
          <dl>
            {#each 試し.値 as v, i (i)}
              <dt>{v.名}</dt>
              <dd class:empty={v.値 === ''}>{v.値 || t('mail.rule.preview.empty')}</dd>
            {/each}
          </dl>
        </div>
      {/if}

      <div class="actions">
        <button type="submit" class="btn primary" disabled={送っている}>{t('mail.rule.approve')}</button>
        <button type="button" class="btn quiet" onclick={() => (作っている = false)}>{t('mail.rule.cancel')}</button>
      </div>
    </form>
  {/if}

  {#if 誤り}<p class="warn" role="alert">{誤り}</p>{/if}
  {#if 知らせ}<p class="done" role="status">{知らせ}</p>{/if}
</section>

<style>
  .rule {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    font-size: var(--text-xs-size);
    background: var(--bg-subtle);
    border-radius: var(--radius-md);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .title {
    margin: 0;
    font-size: var(--text-xs-size);
    font-weight: 600;
    color: var(--text-secondary);
  }
  .hint,
  .lead {
    margin: 0;
    color: var(--text-secondary);
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--text-primary);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-top: 6px;
    border-top: 1px solid var(--border);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    color: var(--text-secondary);
  }
  .field input,
  .field textarea,
  .field select {
    min-width: 0;
    font-size: var(--text-sm-size);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-2);
  }
  .check {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding-bottom: 4px;
    color: var(--text-primary);
  }
  .preview {
    padding: 6px 8px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .preview-head {
    margin: 0 0 4px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 2px 12px;
    margin: 0;
  }
  dt {
    color: var(--text-secondary);
  }
  dd {
    margin: 0;
    color: var(--text-primary);
  }
  dd.empty {
    color: var(--text-tertiary);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
  }
  .warn {
    margin: 0;
    color: var(--warning-fg);
  }
  .done {
    margin: 0;
    color: var(--success-fg);
  }
</style>
