<script lang="ts">
  // **パスワード帳**（0.1.69）。ID とパスワードをしまい、人やエージェントに渡す。
  //
  // - 一覧にパスワードは載らない。［写す］を押したときだけ本体から受け取り、写して 30 秒で消す
  // - ［渡す］は相手を 1 人選ぶだけ（ルームは選ばせない）。受け取るかは相手が決める
  // - ［…］から 直す・消す・記録・「このエージェントには毎回聞かずに渡す」
  // - **人だけが押す。**エージェントのカーソルでは押させない（`data-agent-hands-off`）
  import { 閉じ込める } from '$lib/ui/trap';
  import Icon from '../ui/Icon.svelte';
  import { MESSAGES, format, type MessageKey } from '../i18n/messages';
  import type { Locale } from '../i18n/locales';
  import {
    EVENT_LOGINS,
    loginAdd,
    loginAgents,
    loginEdit,
    loginGive,
    loginGiveCandidates,
    loginList,
    loginLog,
    loginNoAsk,
    loginPassword,
    loginRemove,
    onEvent,
    type ログイン,
    type ログインの記録,
    type 渡す相手,
  } from '../bridge';
  import {
    伏せ字,
    写して消す,
    名前の順,
    形を見る,
    相手を並べる,
    渡した文の鍵,
    聞かないの候補,
    記録の鍵,
    type 下書き,
  } from './logins';

  interface Props {
    locale: Locale;
    /** 試験と撮影のための初めの並び（渡せば本体へ読みに行かない）。 */
    初めの並び?: ログイン[];
    初めの候補?: 渡す相手[];
    初めのエージェント?: string[];
    /** 撮影のため：開いておく窓。 */
    開いておく?: { 足す?: boolean; 渡す?: string; メニュー?: string };
  }
  let { locale, 初めの並び, 初めの候補, 初めのエージェント, 開いておく }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 全部 = $state<ログイン[]>([]);
  let 読んだ = $state(false);
  let 訳 = $state('');
  let 知らせ = $state('');
  let エージェントたち = $state<string[]>([]);
  // 足す・直すの窓
  let 書いている = $state<'足す' | { 直す: ログイン } | null>(null);
  let 下 = $state<下書き>({ title: '', username: '', password: '', url: '' });
  let 書く訳 = $state<MessageKey | null>(null);
  // ［…］のメニュー・渡す・消す・記録
  let メニュー = $state<string | null>(null);
  let 渡す先 = $state<ログイン | null>(null);
  let 候補 = $state<渡す相手[]>([]);
  let 渡している = $state(false);
  let 消すか = $state<ログイン | null>(null);
  let 記録を見る = $state<ログイン | null>(null);
  let 記録 = $state<ログインの記録[]>([]);

  const 並び = $derived(名前の順(全部));
  const 読める = (e: unknown) => String((e as { message?: string })?.message ?? e);

  async function 読む() {
    if (初めの並び) {
      全部 = 初めの並び;
      エージェントたち = 初めのエージェント ?? [];
      読んだ = true;
      return;
    }
    try {
      全部 = (await loginList()) ?? [];
      エージェントたち = (await loginAgents()) ?? [];
      訳 = '';
    } catch (e) {
      訳 = 読める(e);
    }
    読んだ = true;
  }

  $effect(() => {
    void 読む();
    let 外す: (() => void) | undefined;
    void onEvent(EVENT_LOGINS, () => void 読む()).then((un) => (外す = un));
    return () => 外す?.();
  });

  // 撮影のため：決めた窓を開いておく
  $effect(() => {
    if (!開いておく || !読んだ) return;
    if (開いておく.足す) 足し始める();
    const 渡す = 全部.find((l) => l.id === 開いておく.渡す);
    if (渡す) void 渡し始める(渡す);
    if (開いておく.メニュー) メニュー = 開いておく.メニュー;
  });

  function 足し始める() {
    書いている = '足す';
    下 = { title: '', username: '', password: '', url: '' };
    書く訳 = null;
    メニュー = null;
  }

  function 直し始める(l: ログイン) {
    書いている = { 直す: l };
    下 = { title: l.title, username: l.username, password: '', url: l.url };
    書く訳 = null;
    メニュー = null;
  }

  async function 保存() {
    if (!書いている) return;
    const 直す = 書いている !== '足す';
    書く訳 = 形を見る(下, 直す);
    if (書く訳) return;
    try {
      if (書いている === '足す') await loginAdd(下.title, 下.username, 下.password, 下.url);
      else await loginEdit(書いている.直す.id, 下.title, 下.username, 下.password, 下.url);
      書いている = null;
      下 = { title: '', username: '', password: '', url: '' };
      await 読む();
    } catch (e) {
      訳 = 読める(e);
    }
  }

  async function 写す(l: ログイン) {
    try {
      const 字 = await loginPassword(l.id);
      if (字 === null) return;
      await 写して消す(
        {
          書く: (s) => navigator.clipboard.writeText(s),
          読む: () => navigator.clipboard.readText().catch(() => null),
        },
        字,
      );
      知らせ = t('logins.copied');
    } catch (e) {
      訳 = 読める(e);
    }
  }

  async function 渡し始める(l: ログイン) {
    渡す先 = l;
    メニュー = null;
    候補 = 相手を並べる(初めの候補 ?? (await loginGiveCandidates().catch(() => null)) ?? []);
  }

  // **名前を 1 回押せば渡す**（選んでから［渡す］を押す 2 段にしない）。受け取るかは相手が決めるので、
  // 押し間違えても相手の手元で止まる。押した直後のもう 1 回で二重に渡さないよう、渡している間は押せない
  async function 渡す(相手: 渡す相手) {
    if (!渡す先 || 渡している) return;
    渡している = true;
    try {
      const 結果 = await loginGive(渡す先.id, 相手);
      知らせ = format(t(渡した文の鍵(相手, 結果?.届いた ?? false)), { who: 相手.名 });
      渡す先 = null;
    } catch (e) {
      訳 = 読める(e);
    } finally {
      渡している = false;
    }
  }

  async function 本当に消す() {
    if (!消すか) return;
    try {
      await loginRemove(消すか.id);
      消すか = null;
      await 読む();
    } catch (e) {
      訳 = 読める(e);
    }
  }

  async function 記録を開く(l: ログイン) {
    メニュー = null;
    try {
      記録 = (await loginLog(l.id)) ?? [];
      記録を見る = l;
    } catch (e) {
      訳 = 読める(e);
    }
  }

  async function 聞かないを切り替える(l: ログイン, 名: string, on: boolean) {
    try {
      await loginNoAsk(l.id, 名, on);
      await 読む();
    } catch (e) {
      訳 = 読める(e);
    }
  }

  function 記録の文(行: ログインの記録): string {
    return format(t(記録の鍵(行.何)), { who: 行.誰, what: 行.何 });
  }
</script>

<section class="logins" data-agent-hands-off>
  <header>
    <h2><Icon name="key" size={18} />{t('logins.title')}</h2>
    {#if 並び.length > 0}
      <button type="button" class="btn primary" onclick={足し始める}>{t('logins.add')}</button>
    {/if}
  </header>
  {#if 訳}<p class="error" role="alert">{訳}</p>{/if}
  {#if 知らせ}<p class="notice" role="status">{知らせ}</p>{/if}

  {#if 読んだ && 並び.length === 0}
    <div class="empty">
      <p>{t('logins.empty')}</p>
      <button type="button" class="btn primary" onclick={足し始める}>{t('logins.add')}</button>
    </div>
  {:else}
    <ul class="rows">
      {#each 並び as l (l.id)}
        <li class="row">
          <div class="who">
            <span class="name" title={l.title}>{l.title}</span>
            <span class="sub" title={l.username}>{l.username}</span>
            {#if l.url}<span class="sub url" title={l.url}>{l.url}</span>{/if}
            {#if l.宛て.length > 0 || l.聞かない.length > 0}
              <span class="tags">
                {#each l.宛て as 名 (名)}<span class="tag">{format(t('logins.for'), { who: 名 })}</span>{/each}
                <!-- 聞かずに渡しているエージェントは、行の上で［×］の 1 押しで外せる（0.1.74）。外すと次から毎回聞く -->
                {#each l.聞かない as 名 (名)}<span class="tag no-ask-tag"
                    >{format(t('logins.noAskTag'), { who: 名 })}<button
                      type="button"
                      class="tag-off"
                      aria-label={format(t('logins.noAskOff'), { who: 名 })}
                      title={format(t('logins.noAskOff'), { who: 名 })}
                      onclick={() => void 聞かないを切り替える(l, 名, false)}><Icon name="close" size={12} /></button
                    ></span
                  >{/each}
              </span>
            {/if}
          </div>
          <span class="mask" aria-hidden="true">{伏せ字}</span>
          <div class="acts">
            <!-- ［渡す］は帳の主な使い道なので、行の中でいちばん目に入る形にする（0.1.69） -->
            <button type="button" class="btn give-btn" onclick={() => void 渡し始める(l)}>
              <Icon name="forward" size={16} />{t('logins.give')}
            </button>
            <button type="button" class="btn small" onclick={() => void 写す(l)}>
              <Icon name="copy" size={14} />{t('logins.copy')}
            </button>
            <button
              type="button"
              class="btn small quiet more"
              aria-label={t('logins.more')}
              title={t('logins.more')}
              aria-expanded={メニュー === l.id}
              onclick={() => (メニュー = メニュー === l.id ? null : l.id)}>…</button
            >
            {#if メニュー === l.id}
              <div class="menu" role="menu">
                <button type="button" role="menuitem" onclick={() => 直し始める(l)}>
                  <Icon name="pencil" size={14} />{t('logins.menu.edit')}
                </button>
                <button type="button" role="menuitem" onclick={() => void 記録を開く(l)}>
                  <Icon name="book" size={14} />{t('logins.menu.log')}
                </button>
                <button
                  type="button"
                  role="menuitem"
                  class="danger"
                  onclick={() => {
                    消すか = l;
                    メニュー = null;
                  }}
                >
                  <Icon name="close" size={14} />{t('logins.menu.remove')}
                </button>
                <div class="no-ask">
                  <p class="label">{t('logins.menu.noAsk')}</p>
                  {#each 聞かないの候補(エージェントたち, l) as 名 (名)}
                    <label>
                      <input
                        type="checkbox"
                        checked={l.聞かない.includes(名)}
                        onchange={(e) => void 聞かないを切り替える(l, 名, e.currentTarget.checked)}
                      />
                      <span>{名}</span>
                    </label>
                  {:else}
                    <p class="hint">{t('logins.menu.noAgents')}</p>
                  {/each}
                </div>
              </div>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

{#if 書いている}
  <div class="幕" role="presentation">
    <div class="箱 login-form" role="dialog" aria-modal="true" use:閉じ込める aria-labelledby="login-form-title" data-agent-hands-off>
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void 保存();
      }}
    >
      <p class="what" id="login-form-title">{t(書いている === '足す' ? 'logins.add.title' : 'logins.edit.title')}</p>
      <label>
        <span>{t('logins.field.title')}</span>
        <!-- 窓を開いたときに自動で選ばない（0.1.69）。JS で選んだ欄へ日本語入力で打つと、最初の確定が落ちた -->
        <input type="text" bind:value={下.title} placeholder={t('logins.field.title.hint')} />
      </label>
      <label>
        <span>{t('logins.field.username')}</span>
        <input type="text" bind:value={下.username} autocomplete="off" />
      </label>
      <label>
        <span>{t('logins.field.password')}</span>
        <input
          type="password"
          bind:value={下.password}
          autocomplete="new-password"
          placeholder={書いている === '足す' ? '' : t('logins.field.password.keep')}
        />
      </label>
      <label>
        <span>{t('logins.field.url')}</span>
        <input type="url" bind:value={下.url} placeholder="https://" />
      </label>
      {#if 書く訳}<p class="error" role="alert">{t(書く訳)}</p>{/if}
      <div class="tail">
        <button type="button" class="btn quiet" onclick={() => (書いている = null)}>{t('logins.cancel')}</button>
        <button type="submit" class="btn primary">{t('logins.save')}</button>
      </div>
    </form>
    </div>
  </div>
{/if}

{#if 渡す先}
  <div class="幕" role="presentation">
    <div class="箱 give" role="dialog" aria-modal="true" use:閉じ込める aria-labelledby="login-give-title" data-agent-hands-off>
      <p class="what" id="login-give-title">{format(t('logins.give.title'), { name: 渡す先.title })}</p>
      {#if 候補.length === 0}
        <p class="hint">{t('logins.give.none')}</p>
      {:else}
        <p class="hint">{t('logins.give.hint')}</p>
        <ul class="people" aria-labelledby="login-give-title">
          {#each 候補 as 相手 (相手.種 + 相手.鍵 + 相手.名)}
            <li>
              <button type="button" disabled={渡している} onclick={() => void 渡す(相手)}>
                <Icon name={相手.種 === 'エージェント' ? 'desk' : 'people'} size={16} />
                <span class="person" title={相手.名}>{相手.名}</span>
                {#if 相手.種 === 'エージェント'}<span class="kind">{t('logins.give.agent')}</span>{/if}
                {#if 相手.この機械}<span class="kind">{t('logins.give.thisPc')}</span>{/if}
                {#if !相手.つながっている}<span class="kind off">{t('logins.give.offline')}</span>{/if}
                <span class="go"><Icon name="forward" size={14} />{t('logins.give.go')}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      <div class="tail">
        <button type="button" class="btn quiet" onclick={() => (渡す先 = null)}>{t('logins.cancel')}</button>
      </div>
    </div>
  </div>
{/if}

{#if 消すか}
  <div class="幕" role="presentation">
    <div class="箱" role="alertdialog" aria-modal="true" use:閉じ込める aria-labelledby="login-remove-title" data-agent-hands-off>
      <p class="what" id="login-remove-title">{format(t('logins.remove.confirm'), { name: 消すか.title })}</p>
      <div class="tail">
        <button type="button" class="btn quiet" onclick={() => (消すか = null)}>{t('logins.cancel')}</button>
        <button type="button" class="btn danger-go" onclick={() => void 本当に消す()}>{t('logins.remove.go')}</button>
      </div>
    </div>
  </div>
{/if}

{#if 記録を見る}
  <div class="幕" role="presentation" onclick={() => (記録を見る = null)} onkeydown={(e) => e.key === 'Escape' && (記録を見る = null)}>
    <div class="箱 log" role="dialog" aria-modal="true" use:閉じ込める aria-labelledby="login-log-title" tabindex="-1">
      <p class="what" id="login-log-title">{format(t('logins.log.title'), { name: 記録を見る.title })}</p>
      {#if 記録.length === 0}
        <p class="hint">{t('logins.log.empty')}</p>
      {:else}
        <ul class="log-rows">
          {#each 記録 as 行, i (i)}
            <li>
              <span class="when">{行.いつ}</span>
              <span>{記録の文(行)}</span>
              {#if 行.押した && 行.押した !== 行.誰}<span class="hint">{format(t('logins.log.pressed'), { who: 行.押した })}</span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </div>
{/if}

<style>
  .logins {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    width: 100%;
    max-width: 760px;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-md-size);
    font-weight: 600;
    color: var(--text-primary);
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-5);
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  .empty p {
    margin: 0;
    font-size: var(--text-base-size);
    color: var(--text-primary);
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .row {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-subtle);
  }
  .who {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .name {
    font-size: var(--text-base-size);
    font-weight: 600;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-top: 2px;
  }
  .tag {
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    color: var(--accent);
    background: var(--accent-subtle);
    border-radius: var(--radius-sm);
  }
  .no-ask-tag {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding-right: 2px;
  }
  .tag-off {
    display: inline-flex;
    align-items: center;
    padding: 1px;
    color: inherit;
    background: none;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .tag-off:hover {
    background: var(--accent);
    color: var(--text-on-accent);
  }
  .mask {
    font-family: var(--font-mono);
    color: var(--text-secondary);
    letter-spacing: 1px;
  }
  .acts {
    position: relative;
    display: flex;
    gap: var(--space-1);
  }
  .acts {
    align-items: center;
  }
  .give-btn {
    padding: 7px 16px;
    font-weight: 600;
    color: var(--accent);
    border-color: var(--accent);
  }
  .give-btn:hover:not(:disabled) {
    color: var(--text-on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }
  .more {
    min-width: 28px;
    font-weight: 600;
  }
  .menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    min-width: 260px;
    padding: var(--space-1);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
    box-shadow: var(--shadow-lg);
  }
  .menu > button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 6px 10px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--text-primary);
    text-align: left;
    background: transparent;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .menu > button:hover {
    background: var(--bg-hover);
  }
  .menu > button.danger {
    color: var(--danger-fg);
  }
  .no-ask {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: var(--space-1);
    padding: var(--space-2) 10px var(--space-1);
    border-top: 1px solid var(--border);
  }
  .no-ask .label {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .no-ask label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm-size);
    color: var(--text-primary);
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .error {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-xs-size);
    color: var(--danger-fg);
    background: var(--danger-bg);
    border-radius: var(--radius-sm);
  }
  .notice {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-sm-size);
    color: var(--success-fg);
    background: var(--success-bg);
    border-radius: var(--radius-sm);
  }
  .login-form {
    width: 400px;
  }
  .login-form form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .login-form label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .give {
    width: 420px;
  }
  .people {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 320px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    overflow-x: hidden;
    list-style: none;
  }
  .people button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    padding: 8px 10px;
    font: inherit;
    font-size: var(--text-sm-size);
    color: var(--text-primary);
    text-align: left;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }
  .people button:hover {
    background: var(--bg-hover);
  }
  .people button:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .people .go {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-left: auto;
    padding: 4px 10px;
    font-weight: 600;
    color: var(--accent);
    background: var(--accent-subtle);
    border: 1px solid var(--accent-border);
    border-radius: var(--radius-sm);
    flex-shrink: 0;
  }
  .person {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .kind {
    flex: none;
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    color: var(--text-secondary);
    background: var(--bg-sunken);
    border-radius: var(--radius-sm);
  }
  .kind.off {
    color: var(--warning-fg);
    background: var(--warning-bg);
  }
  .danger-go {
    color: var(--danger-fg);
    background: var(--danger-bg);
    border-color: var(--danger-fg);
  }
  .log {
    width: 460px;
  }
  .log-rows {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-height: 360px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    overflow-x: hidden;
    list-style: none;
    font-size: var(--text-sm-size);
    color: var(--text-primary);
  }
  /* 時刻は左の列に置き、文は右の列で折り返す（長い名前で、時刻だけが 1 行に取り残されないように・0.1.74） */
  .log-rows li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    column-gap: var(--space-2);
  }
  .log-rows li > :not(.when) {
    grid-column: 2;
    overflow-wrap: anywhere;
  }
  .when {
    font-variant-numeric: tabular-nums;
    color: var(--text-secondary);
  }
</style>
