<script lang="ts">
  // **部屋の預け物**（0.1.68）。開発・試しの ID・パスワード・API キーを、部屋の決めた相手にだけ渡す。
  //
  // - 一覧に値は載らない。［見る］を押したときだけ本体から受け取り、30 秒で伏せ字に戻す（見た記録が残る）
  // - ［自分が預けたもの］は部屋をまたいで 1 か所。直す・取り消すは預けた人だけ
  // - **人だけが押す。**エージェントのカーソルでは押させない（`data-agent-hands-off`）
  import { 送り方 } from '$lib/ui/motion';
  import { tick } from 'svelte';
  import Icon from '../ui/Icon.svelte';
  import { MESSAGES, format, type MessageKey } from '../i18n/messages';
  import type { Locale } from '../i18n/locales';
  import {
    EVENT_ROOM_SECRET,
    onEvent,
    roomSecretCancel,
    roomSecretCandidates,
    roomSecretDeposit,
    roomSecretEdit,
    roomSecretList,
    roomSecretLog,
    roomSecretReveal,
    type 預け物,
    type 預け物の候補,
    type 預け物の相手,
    type 預け物の記録,
  } from '../bridge';
  import { 伏せ字, 宛先の札, 宛先を切り替える, 形を見る, 見せておく秒, 見せる分, 記録の言い方, 選んでいるか } from './secret';

  interface Props {
    locale: Locale;
    /** 見ている部屋（無ければ null）。 */
    部屋: string | null;
    /** この PC がその部屋を主催しているか（第 1 段は主催の部屋にだけ預けられる）。 */
    /** 試験と撮影のための初めの並び（渡せば本体へ読みに行かない）。 */
    初めの並び?: 預け物[];
    初めの候補?: 預け物の候補[];
  }
  let { locale, 部屋, 初めの並び, 初めの候補 }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 全部 = $state<預け物[]>([]);
  let 見方 = $state<'here' | 'mine'>('here');
  let 訳 = $state('');
  /** 見せている値（id → 値）。30 秒で消す。 */
  let 見せている = $state<Record<string, string>>({});
  let 写した = $state<string | null>(null);
  let 記録を開いた = $state<string | null>(null);
  let 記録 = $state<預け物の記録[]>([]);
  let 足している = $state(false);
  let フォーム = $state<HTMLFormElement | null>(null);
  let 直す欄 = $state<HTMLFormElement | null>(null);
  let 直している = $state<string | null>(null);
  let 取り消すか = $state<string | null>(null);
  let 候補 = $state<預け物の候補[]>([]);
  // 預ける・直すの下書き
  let 名前 = $state('');
  let 目的 = $state('');
  let 値 = $state('');
  let 宛先 = $state<預け物の相手[]>([]);

  const 並び = $derived(見せる分(全部, 見方 === 'mine' ? null : 部屋));

  async function 読む() {
    if (初めの並び) {
      全部 = 初めの並び;
      return;
    }
    try {
      全部 = (await roomSecretList()) ?? [];
    } catch (e) {
      訳 = String((e as { message?: string })?.message ?? e);
    }
  }

  $effect(() => {
    void 読む();
    let 外す: (() => void) | undefined;
    void onEvent(EVENT_ROOM_SECRET, () => void 読む()).then((un) => (外す = un));
    return () => 外す?.();
  });

  async function 見る(s: 預け物): Promise<string | null> {
    try {
      const v = await roomSecretReveal(s.部屋, s.id);
      if (v === null) return null;
      見せている = { ...見せている, [s.id]: v };
      setTimeout(() => {
        const { [s.id]: _, ...残り } = 見せている;
        見せている = 残り;
      }, 見せておく秒 * 1000);
      return v;
    } catch (e) {
      訳 = String((e as { message?: string })?.message ?? e);
      return null;
    }
  }

  function 隠す(id: string) {
    const { [id]: _, ...残り } = 見せている;
    見せている = 残り;
  }

  async function 写す(s: 預け物) {
    const v = 見せている[s.id] ?? (await 見る(s));
    if (v === null) return;
    try {
      await navigator.clipboard.writeText(v);
      写した = s.id;
      setTimeout(() => (写した = null), 2000);
    } catch (e) {
      訳 = String(e);
    }
  }

  async function 記録を開く(s: 預け物) {
    if (記録を開いた === s.id) {
      記録を開いた = null;
      return;
    }
    try {
      記録 = (await roomSecretLog(s.部屋, s.id)) ?? [];
      記録を開いた = s.id;
    } catch (e) {
      訳 = String((e as { message?: string })?.message ?? e);
    }
  }

  async function 候補を読む(部屋: string) {
    if (初めの候補) {
      候補 = 初めの候補;
      return;
    }
    候補 = (await roomSecretCandidates(部屋).catch(() => null)) ?? [];
  }

  async function 足し始める() {
    if (!部屋) return;
    足している = true;
    直している = null;
    名前 = '';
    目的 = '';
    値 = '';
    宛先 = [];
    訳 = '';
    await 候補を読む(部屋);
    // 欄の下まで見える所へ巻く（宛先と［預ける］が窓の外に出ていた）
    await tick();
    フォーム?.scrollIntoView({ block: 'nearest', behavior: 送り方() });
  }

  async function 直し始める(s: 預け物) {
    直している = s.id;
    足している = false;
    目的 = s.目的;
    値 = '';
    宛先 = s.宛先.map((a) => ({ ...a }));
    訳 = '';
    await 候補を読む(s.部屋);
    // 直す欄も、宛先と［直す］まで見える所へ巻く
    await tick();
    直す欄?.scrollIntoView({ block: 'nearest', behavior: 送り方() });
  }

  function やめる() {
    足している = false;
    直している = null;
    値 = '';
    訳 = '';
  }

  async function 預ける() {
    if (!部屋) return;
    const 違い = 形を見る(名前.trim(), 目的, 値, 宛先);
    if (違い) {
      訳 = t(違い);
      return;
    }
    try {
      await roomSecretDeposit(部屋, 名前.trim(), 目的.trim(), 値, 宛先);
      やめる();
      await 読む();
    } catch (e) {
      訳 = String((e as { message?: string })?.message ?? e);
    }
  }

  async function 直す(s: 預け物) {
    const 違い = 形を見る(s.名前, 目的, 値 === '' ? 'x' : 値, 宛先);
    if (違い) {
      訳 = t(違い);
      return;
    }
    try {
      await roomSecretEdit(s.部屋, s.id, { 目的: 目的.trim(), 値: 値 === '' ? null : 値, 宛先 });
      隠す(s.id);
      やめる();
      await 読む();
    } catch (e) {
      訳 = String((e as { message?: string })?.message ?? e);
    }
  }

  async function 取り消す(s: 預け物) {
    try {
      await roomSecretCancel(s.部屋, s.id);
      取り消すか = null;
      隠す(s.id);
      await 読む();
    } catch (e) {
      訳 = String((e as { message?: string })?.message ?? e);
    }
  }

  function 候補の札(c: 預け物の候補): string {
    // ほかの PC の席は、どの PC かも分かるように「エージェント・別の PC」と書く
    const 札たち = [...(c.種 === '席' ? [t('secret.seat')] : []), ...(c.この機械 ? [] : [t('secret.other')])];
    const 印 = 札たち.length > 0 ? `（${札たち.join('・')}）` : '';
    // この PC の人は、名簿と同じ「あなた（この PC の人）」で出す（自分の名乗りでは自分と分からない）
    if (c.種 === '人' && c.この機械) return t('contacts.me.row');
    return `${c.名}${印}`;
  }
</script>

{#snippet 宛先の選び()}
  <fieldset class="to">
    <legend>{t('secret.to')}</legend>
    <p class="hint">{t('secret.to.hint')}</p>
    {#each 候補 as c (`${c.種}:${c.鍵}:${c.名}`)}
      <!-- **古い PC の割符には渡せない**（0.1.67 まで）。選べないようにし、訳を字で言う -->
      <label class="pick" class:old={c.古い}>
        <input
          type="checkbox"
          disabled={c.古い}
          checked={選んでいるか(宛先, c)}
          onchange={() => (宛先 = 宛先を切り替える(宛先, c))}
        />
        <span class="who">{候補の札(c)}</span>
        {#if c.古い}<span class="old-note">{t('secret.old')}</span>{/if}
      </label>
    {/each}
  </fieldset>
{/snippet}

<section class="secrets" aria-label={t('secret.title')} data-agent-hands-off>
  <header>
    <Icon name="key" />
    <h2>{t('secret.title')}</h2>
    <div class="views" role="group">
      <button type="button" class:on={見方 === 'here'} aria-pressed={見方 === 'here'} onclick={() => (見方 = 'here')}
        >{t('secret.here')}</button
      >
      <button type="button" class:on={見方 === 'mine'} aria-pressed={見方 === 'mine'} onclick={() => (見方 = 'mine')}
        >{t('secret.mine')}</button
      >
    </div>
  </header>

  {#if 並び.length === 0 && !足している}
    <p class="empty">{t(見方 === 'mine' ? 'secret.mineEmpty' : 'secret.empty')}</p>
  {/if}

  <ul>
    {#each 並び as s (s.部屋 + s.id)}
      <li>
        <div class="line">
          <b class="name" title={s.名前}>{s.名前}</b>
          <span class="purpose" title={s.目的}>{s.目的}</span>
        </div>
        <p class="meta">
          {[
            format(t('secret.from'), { who: s.預けた人, to: 宛先の札(s.宛先, t('secret.seat')) }),
            format(t('secret.when'), { date: s.預けた日 }),
            ...(見方 === 'mine' ? [format(t('secret.room'), { room: s.部屋の名 || s.部屋.slice(0, 8) })] : []),
          ].join('・')}
        </p>
        <div class="value">
          <code class="shown">{見せている[s.id] ?? 伏せ字}</code>
          {#if 見せている[s.id] !== undefined}
            <button type="button" class="quiet" onclick={() => 隠す(s.id)}>{t('secret.hide')}</button>
          {:else}
            <button type="button" class="quiet" onclick={() => void 見る(s)}>{t('secret.show')}</button>
          {/if}
          <button type="button" class="quiet" onclick={() => void 写す(s)}
            >{写した === s.id ? t('secret.copied') : t('secret.copy')}</button
          >
          <button type="button" class="quiet" aria-expanded={記録を開いた === s.id} onclick={() => void 記録を開く(s)}
            >{t('secret.log')}</button
          >
          {#if s.自分が預けた}
            <button type="button" class="quiet" onclick={() => void 直し始める(s)}>{t('secret.edit')}</button>
            {#if 取り消すか === s.id}
              <button type="button" class="danger" onclick={() => void 取り消す(s)}>{t('secret.revoke.confirm')}</button>
              <button type="button" class="quiet" onclick={() => (取り消すか = null)}>{t('secret.cancel')}</button>
            {:else}
              <button type="button" class="quiet" onclick={() => (取り消すか = s.id)}>{t('secret.revoke')}</button>
            {/if}
          {/if}
        </div>
        {#if 記録を開いた === s.id}
          <ol class="log">
            {#each 記録 as r, i (i)}
              {@const 言い = 記録の言い方(r)}
              <li>{format(t(言い.鍵), 言い.値)}</li>
            {:else}
              <li class="hint">{t('secret.log.empty')}</li>
            {/each}
          </ol>
        {/if}
        {#if 直している === s.id}
          <form class="form" bind:this={直す欄} onsubmit={(e) => (e.preventDefault(), void 直す(s))}>
            <label>{t('secret.purpose')}<input type="text" bind:value={目的} maxlength="200" /></label>
            <label
              >{t('secret.edit.value')}<input type="password" bind:value={値} autocomplete="off" spellcheck="false" /></label
            >
            {@render 宛先の選び()}
            <div class="tail">
              <button type="submit" class="btn primary">{t('secret.edit.save')}</button>
              <button type="button" class="quiet" onclick={やめる}>{t('secret.cancel')}</button>
            </div>
          </form>
        {/if}
      </li>
    {/each}
  </ul>

  {#if 見方 === 'here' && 部屋}
    {#if 足している}
      <form class="form" bind:this={フォーム} onsubmit={(e) => (e.preventDefault(), void 預ける())}>
        <p class="what">{t('secret.add.title')}</p>
        <label
          >{t('secret.name')}<input
            type="text"
            bind:value={名前}
            placeholder={t('secret.name.hint')}
            maxlength="64"
            spellcheck="false"
          /></label
        >
        <label>{t('secret.purpose')}<input type="text" bind:value={目的} maxlength="200" /></label>
        <label>{t('secret.value')}<input type="password" bind:value={値} autocomplete="off" spellcheck="false" /></label>
        {@render 宛先の選び()}
        <div class="tail">
          <button type="submit" class="btn primary">{t('secret.save')}</button>
          <button type="button" class="quiet" onclick={やめる}>{t('secret.cancel')}</button>
        </div>
      </form>
    {:else}
      <button type="button" class="add" onclick={() => void 足し始める()}><Icon name="plus" size={14} />{t('secret.add')}</button>
    {/if}
  {/if}

  {#if 訳}
    <p class="error" role="alert">{訳}</p>
  {/if}
</section>

<style>
  .secrets {
    /*
      **縮ませない。**親の列は縦の flex で、ここは overflow: hidden なので、
      縮むと入れる欄の下（宛先・［預ける］）が切れ、列も巻けなかった（0.1.68 の試験の窓）
    */
    flex: none;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
    overflow: hidden;
    min-width: 280px;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-tertiary);
    padding: var(--space-2) var(--space-3);
    background: var(--bg-sunken);
    border-bottom: 1px solid var(--border);
  }
  header h2 {
    flex: 1;
    margin: 0;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    color: var(--text-secondary);
  }
  .views {
    display: inline-flex;
    gap: 2px;
  }
  .views button {
    min-height: 28px;
    font-size: var(--text-sm-size);
    padding: 4px var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
  }
  .views button.on {
    color: var(--accent);
    border-color: var(--accent-border);
    background: var(--accent-subtle);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  ul > li {
    padding: var(--space-2) var(--space-3);
    border-top: 1px solid var(--border);
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
  }
  ul > li:first-child {
    border-top: 0;
  }
  .line {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
  }
  .name {
    flex: none;
    max-width: 50%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: var(--text-xs-size);
    color: var(--text-primary);
  }
  .purpose {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-secondary);
  }
  .meta,
  .hint,
  .empty {
    margin: 2px 0 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
  .empty {
    padding: var(--space-2) var(--space-3);
  }
  .value {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin-top: var(--space-1);
  }
  .shown {
    flex: 1 1 100%;
    font-family: var(--font-mono);
    font-size: var(--text-xs-size);
    color: var(--text-primary);
    background: var(--bg-sunken);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 2px var(--space-2);
    word-break: break-all;
  }
  button.quiet,
  button.danger,
  .add {
    min-height: 28px;
    font-size: var(--text-sm-size);
    padding: 4px var(--space-3);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  button.quiet,
  .add {
    background: transparent;
    color: var(--accent);
    border: 1px solid var(--accent-border);
  }
  button.danger {
    color: var(--danger-fg);
    background: var(--danger-bg);
    border: 1px solid var(--danger-fg);
  }
  .add {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin: var(--space-2) var(--space-3);
  }
  .log {
    margin: var(--space-1) 0 0;
    padding-left: var(--space-4);
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-top: 1px solid var(--border);
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .form label {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .form input[type='text'],
  .form input[type='password'] {
    min-height: 28px;
    font-size: var(--text-xs-size);
    padding: 3px var(--space-2);
  }
  .what {
    margin: 0;
    font-weight: 600;
    color: var(--text-primary);
  }
  .to {
    margin: 0;
    padding: var(--space-2);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  .to legend {
    padding: 0 4px;
  }
  .pick {
    flex-direction: row !important;
    flex-wrap: wrap;
    /* 名前が長くても、四角と名前を同じ行に置く（名前だけ次の行へ落ちて、四角が名無しに見えた） */
    align-items: flex-start;
    gap: var(--space-2) !important;
    color: var(--text-primary);
  }
  .who {
    flex: 1;
    min-width: 0;
  }
  /* 古い PC の割符には渡せない。薄くし、訳を添える（色だけで言わない） */
  .pick.old {
    color: var(--text-tertiary);
  }
  /* 訳は項目のすぐ下に、字下げして添える */
  .old-note {
    flex-basis: 100%;
    margin: -4px 0 2px 1.6rem;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .tail {
    display: flex;
    gap: var(--space-2);
  }
  .error {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-xs-size);
    color: var(--danger-fg);
    background: var(--danger-bg);
  }
</style>
