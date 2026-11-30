<script lang="ts">
  // **アドレスとコネクタ**（0.1.63）。受信箱の中にあった「控えた口」を、独立した画面へ出した。
  //
  // - パスワードや鍵は、人がここで打つ（エージェントは入れられない）。字は返らない・残さない
  // - 「端末の許可で送る」は人だけが決める（0.1.53）
  // - P2P のアドレスと、ふつうのメールへ出す口は、中身ができるまで「これから」の枠だけ。押す所を置かない

  import { onMount } from 'svelte';

  import { mailSecretSet, mailTerminalSends, setMailSender, setMailTerminalSend, type 控えた口 } from '$lib/bridge';
  import type { Locale } from '$lib/i18n/locales';
  import { format, MESSAGES, type MessageKey } from '$lib/i18n/messages';
  import { 口に色を振る, 色の点を出すか } from './accounts';
  import { 秘密の置き場のキー } from './sender';

  interface Props {
    locale: Locale;
    口たち: 控えた口[];
    /** 口を読み直す（秘密を入れたあと）。 */
    読み直す: () => Promise<void>;
  }
  const { locale, 口たち, 読み直す }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  const 色 = $derived(口に色を振る(口たち.map((口) => 口.user)));
  const 点を出す = $derived(色の点を出すか(口たち.length));

  let 入れている = $state<string | null>(null);
  let 打った = $state('');
  let 置いている = $state(false);
  let 置けない = $state<string | null>(null);
  let 置いた = $state<string | null>(null);
  /** 秘密を置くボタンの字（OS の置き場の名前に合わせる・0.1.63）。 */
  const 置くボタンの字 = t(秘密の置き場のキー(typeof navigator === 'undefined' ? '' : navigator.userAgent));

  /** 口ごとに打ちかけの別名（0.1.63）。 */
  let 打った別名 = $state<Record<string, string>>({});
  let 差出人を変えている = $state(false);

  /**
   * **送れる差出人を足す・外す**（0.1.63）。足せるのは人だけ（この枠はエージェントのカーソルで押せない）。
   * Gmail で承認していない別名は、Gmail がログインのアドレスへ書き換える —— 人がそれを分かったうえで足す。
   */
  async function 差出人を変える(user: string, sender: string, on: boolean) {
    差出人を変えている = true;
    置けない = null;
    try {
      await setMailSender(user, sender, on);
      if (on) 打った別名 = { ...打った別名, [user]: '' };
      await 読み直す();
    } catch (e) {
      置けない = String((e as { message?: string })?.message ?? e);
    } finally {
      差出人を変えている = false;
    }
  }

  /**
   * **端末の許可で送る口**（0.1.53）。人がここで入れた口は、エージェントの `mail_send` を
   * 画面の［送る］を待たずに送る（人はエージェントの道具が出す全文を見て許す。リモートでも送れるように）。
   */
  let 端末で送る = $state<string[]>([]);

  async function 端末で送るを読む() {
    端末で送る = (await mailTerminalSends().catch(() => null)) ?? [];
  }

  async function 端末で送るを決める(user: string, on: boolean) {
    置けない = null;
    try {
      await setMailTerminalSend(user, on);
      await 端末で送るを読む();
    } catch (e) {
      置けない = String((e as { message?: string })?.message ?? e);
    }
  }

  function 入れ始める(user: string) {
    入れている = user;
    打った = '';
    置けない = null;
    置いた = null;
  }

  async function 秘密を置く(user: string) {
    置いている = true;
    置けない = null;
    try {
      await mailSecretSet(user, 打った);
      置いた = user;
      入れている = null;
      // **入れたら口も受信箱も読み直す**（11-10）。入れる前の「読めなかった」が残り、1 通も出ないままだった
      await 読み直す();
    } catch (e) {
      置けない = String((e as { message?: string })?.message ?? e);
    } finally {
      // **打った字は残さない**（置けても置けなくても消す）
      打った = '';
      置いている = false;
    }
  }

  onMount(() => {
    void 端末で送るを読む();
  });
</script>

<div class="accounts-screen">
  <section class="card" aria-labelledby="mail-accounts-h">
    <h3 id="mail-accounts-h">{t('mail.accounts.title')}<span class="count">{口たち.length}</span></h3>
    <!-- **一覧が読めなかったことを、欄の外にも出す**（11-10）。入力欄の中にしか出さず、読めないまま「0」に見えた -->
    {#if 置けない && 入れている === null}<p class="warn" role="alert">{置けない}</p>{/if}
    {#if 口たち.length === 0}
      <p class="hint">{t('mail.accounts.none')}</p>
    {/if}
    <ul>
      {#each 口たち as 口 (口.user)}
        <li class="account">
          {#if 点を出す}<span class="dot" style={`--mail-hue: ${色.get(口.user) ?? 0}`} aria-hidden="true"></span>{/if}
          <span class="who" title={口.user}>{口.user}</span>
          <span class="chip">{t(`mail.kind.${口.kind}`)}</span>
          <span class="secret" class:missing={!口.秘密がある}
            >{t(口.秘密がある ? 'mail.secret.ok' : 'mail.secret.missing')}</span
          >
          {#if 置いた === 口.user}<span class="saved">{t('mail.secret.saved')}</span>{/if}
          {#if 口.送る}
            <!-- **人だけが決める**（0.1.53）。エージェントのカーソルがここを押すと、自分で送りの許しを出せてしまう -->
            <label class="terminal-send" data-agent-hands-off
              ><input
                type="checkbox"
                checked={端末で送る.includes(口.user)}
                onchange={(e) => void 端末で送るを決める(口.user, e.currentTarget.checked)}
              />{t('mail.terminal.label')}</label
            >
            {#if 端末で送る.includes(口.user)}<p class="hint terminal-hint">{t('mail.terminal.hint')}</p>{/if}
          {/if}
          {#if 口.送る && 口.kind === 'gmail'}
            <!-- **送れる差出人**（0.1.63）。人だけが足す・外す。エージェントは mail_send の sender で選ぶだけ -->
            <div class="senders" data-agent-hands-off>
              <p class="senders-head">{t('mail.senders.title')}</p>
              <ul class="sender-list">
                <li class="sender-chip" title={口.user}>{口.user}</li>
                {#each 口.送れる差出人 ?? [] as 別名 (別名)}
                  <li class="sender-chip" title={別名}>
                    {別名}<button
                      type="button"
                      class="chip-x"
                      aria-label={format(t('mail.senders.remove'), { who: 別名 })}
                      title={format(t('mail.senders.remove'), { who: 別名 })}
                      disabled={差出人を変えている}
                      onclick={() => void 差出人を変える(口.user, 別名, false)}>×</button
                    >
                  </li>
                {/each}
              </ul>
              <form
                class="sender-add"
                onsubmit={(e) => {
                  e.preventDefault();
                  void 差出人を変える(口.user, (打った別名[口.user] ?? '').trim(), true);
                }}
              >
                <input
                  type="email"
                  autocomplete="off"
                  spellcheck="false"
                  placeholder={t('mail.senders.placeholder')}
                  aria-label={t('mail.senders.placeholder')}
                  value={打った別名[口.user] ?? ''}
                  oninput={(e) => (打った別名 = { ...打った別名, [口.user]: e.currentTarget.value })}
                />
                <button
                  type="submit"
                  class="btn small"
                  disabled={差出人を変えている || (打った別名[口.user] ?? '').trim() === ''}>{t('mail.senders.add')}</button
                >
              </form>
              <p class="hint">{t('mail.senders.hint')}</p>
            </div>
          {/if}
          {#if 入れている === 口.user}
            <form
              class="secret-form"
              onsubmit={(e) => {
                e.preventDefault();
                void 秘密を置く(口.user);
              }}
            >
              <p class="hint">{t(口.kind === 'resend' ? 'mail.secret.hint.apikey' : 'mail.secret.hint.password')}</p>
              <input type="password" autocomplete="off" spellcheck="false" aria-label={t('mail.secret.enter')} bind:value={打った} />
              <div class="buttons">
                <button type="submit" class="btn primary" disabled={置いている || 打った.trim() === ''}>{置くボタンの字}</button>
                <button
                  type="button"
                  class="btn quiet"
                  onclick={() => {
                    入れている = null;
                    打った = '';
                  }}>{t('mail.secret.cancel')}</button
                >
              </div>
              {#if 置けない}<p class="warn" role="alert">{置けない}</p>{/if}
            </form>
          {:else}
            <button type="button" class="btn small" onclick={() => 入れ始める(口.user)}
              >{t(口.秘密がある ? 'mail.secret.redo' : 'mail.secret.enter')}</button
            >
          {/if}
        </li>
      {/each}
    </ul>
  </section>

  <!-- **これから**（0.1.63）。中身ができるまで枠だけ。押す所を置かないので、押しても何も起きないと読める -->
  <section class="card soon-list" aria-labelledby="mail-soon-h">
    <h3 id="mail-soon-h">{t('mail.soon.title')}</h3>
    <div class="soon" aria-disabled="true">
      <p class="soon-head">{t('mail.soon.p2p')}<span class="soon-chip">{t('mail.soon')}</span></p>
      <p class="hint">{t('mail.soon.p2p.desc')}</p>
    </div>
    <div class="soon" aria-disabled="true">
      <p class="soon-head">{t('mail.soon.connector')}<span class="soon-chip">{t('mail.soon')}</span></p>
      <p class="hint">{t('mail.soon.connector.desc')}</p>
    </div>
  </section>
</div>

<style>
  .accounts-screen {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-4);
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    flex: 3 1 420px;
    min-width: 0;
    padding: var(--space-4);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .soon-list {
    flex: 2 1 280px;
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: var(--text-md-size);
  }
  .count {
    font-size: var(--text-xs-size);
    font-weight: 400;
    color: var(--text-secondary);
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .warn {
    margin: 0;
    padding: 6px 8px;
    font-size: var(--text-xs-size);
    color: var(--warning-fg);
    background: var(--warning-bg);
    border-radius: var(--radius-md);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .account {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    padding: var(--space-2) 0;
    border-top: 1px solid var(--border);
    font-size: var(--text-xs-size);
  }
  .account:first-child {
    border-top: 0;
  }
  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: var(--radius-full);
    background: oklch(62% 0.14 var(--mail-hue));
  }
  .who {
    flex: 1 1 60%;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-sm-size);
    color: var(--text-primary);
  }
  .chip {
    padding: 0 6px;
    color: var(--neutral-fg);
    background: var(--neutral-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  .secret {
    padding: 0 6px;
    color: var(--success-fg);
    background: var(--success-bg);
    border-radius: var(--radius-full);
  }
  .secret.missing {
    color: var(--warning-fg);
    background: var(--warning-bg);
  }
  .saved {
    color: var(--success-fg);
  }
  .terminal-send {
    display: inline-flex;
    flex: 1 1 100%;
    align-items: center;
    gap: 6px;
    color: var(--text-primary);
    cursor: pointer;
  }
  .terminal-hint {
    flex: 1 1 100%;
  }
  .secret-form {
    display: flex;
    flex: 1 1 100%;
    flex-direction: column;
    gap: 6px;
  }
  .buttons {
    display: flex;
    gap: 6px;
  }
  .senders {
    display: flex;
    flex: 1 1 100%;
    flex-direction: column;
    gap: 6px;
    padding-top: 4px;
  }
  .senders-head {
    margin: 0;
    font-size: var(--text-xs-size);
    font-weight: 600;
    color: var(--text-secondary);
  }
  .sender-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .sender-chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    max-width: 100%;
    padding: 1px 2px 1px 8px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-primary);
    background: var(--bg-sunken);
    border: 1px solid var(--border);
    border-radius: var(--radius-full);
  }
  .sender-chip:first-child {
    padding-right: 8px;
  }
  .chip-x {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    padding: 0;
    font: inherit;
    line-height: 1;
    color: var(--text-secondary);
    background: transparent;
    border: 0;
    border-radius: var(--radius-full);
    cursor: pointer;
  }
  .chip-x:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--bg-hover);
  }
  .chip-x:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .sender-add {
    display: flex;
    gap: 6px;
  }
  .sender-add input {
    flex: 1;
    min-width: 0;
  }
  .soon {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: var(--space-3);
    background: var(--bg-subtle);
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-md);
    cursor: default;
  }
  .soon-head {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: var(--text-sm-size);
    font-weight: 600;
    color: var(--text-secondary);
  }
  .soon-chip {
    padding: 0 6px;
    font-size: var(--text-2xs-size);
    font-weight: 600;
    color: var(--info-fg);
    background: var(--info-bg);
    border-radius: var(--radius-full);
  }
</style>
