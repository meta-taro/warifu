<script lang="ts">
  // **受信箱**（0.1.45・DESIGN §1・読むだけ）。決めてもらうための 1 枚目の案。
  //
  // - 札（仕分け）ごとにまとめ、人が見るべきものを上に（`order.ts`）
  // - 札には「なぜそうなったか」を添える。件名の語で決めた札は差出人の申告である
  // - 開いても既読にしない。本文は文字だけ。外の画像は読み込まず、数だけ言う
  // - 送る押し所は置かない（D49）

  import { onMount } from 'svelte';

  import {
    mailAccounts,
    mailList,
    mailOpen,
    mailSentList,
    mailSentOpen,
    standingPasses,
    allowUntilRevoked,
    revokePass,
    type 控えた口,
    type 開いたメール,
  } from '$lib/bridge';
  import { メールの映り } from './seen.svelte';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import Icon from '$lib/ui/Icon.svelte';
  import { 本文を見やすく } from './body';
  import { 並べる, 在りかの字, 畳む札か, 行の印, type メールの行 } from './order';
  import { 口で絞る, 口に色を振る, 色の点を出すか, 未読の数 } from './accounts';
  import MailAddressNav from './MailAddressNav.svelte';
  import MailAccounts from './MailAccounts.svelte';
  import MailWhy from './MailWhy.svelte';
  import MailRule from './MailRule.svelte';
  import { 札の鍵 } from './labels';
  import { 宛先の言い方, 送信済みを絞る, type 送った行 } from './sent';

  interface Props {
    locale: Locale;
  }
  const { locale }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 行たち = $state<メールの行[]>([]);
  let 落ちた = $state<string[]>([]);
  let 控え無し = $state(false);
  let 読んでいる = $state(true);
  let 読めない = $state<string | null>(null);
  let 選んだ = $state<メールの行 | null>(null);
  let 中身 = $state<開いたメール | null>(null);
  let 開いている = $state(false);
  let 開けない = $state<string | null>(null);

  /**
   * **どのアドレスの受信箱を見ているか**（0.1.63）。`null` ならすべての受信箱。
   * 複数のアドレスを 1 つのメーラーとして置き、まとめて見るのが既定。
   */
  let 選んだ口 = $state<string | null>(null);
  /** **受信箱か、アドレスとコネクタの画面か**（0.1.63）。控えた口は受信箱の中から外した */
  let 見ている = $state<'受信箱' | '口'>('受信箱');

  const 組たち = $derived(並べる(口で絞る(行たち, 選んだ口)));

  // **送信済み**（0.1.66）。送った通は前はエージェントの口（sent_list）からしか見られなかった。
  // 箱を選んだときに初めて読む（受信箱を開くたびに送信済みの箱まで繋がない）。読むだけ
  let 箱 = $state<'受信箱' | '送信済み'>('受信箱');
  let 送った行たち = $state<送った行[]>([]);
  let 送信済みの落ちた = $state<string[]>([]);
  let 送信済みを読んだ = $state(false);
  let 送信済みを読んでいる = $state(false);
  let 送信済みが読めない = $state<string | null>(null);
  let 選んだ送った = $state<送った行 | null>(null);
  const 送った並び = $derived(送信済みを絞る(送った行たち, 選んだ口));
  /** 開いて見せる通。口で絞って一覧から外れた通は出さない（一覧に無い通の本文が残って見えていた） */
  const 見せる送った = $derived(
    選んだ送った && 送った並び.some((r) => r.user === 選んだ送った?.user && r.uid === 選んだ送った?.uid) ? 選んだ送った : null,
  );
  /** 読めなかった口の知らせ。口で絞っているときは、その口の分だけ */
  const 見せる落ちた = $derived.by(() => {
    const 口 = 選んだ口;
    if (口 === null) return 送信済みの落ちた;
    return 送信済みの落ちた.filter((l) => l.toLowerCase().startsWith(`${口.toLowerCase()}:`));
  });
  const 宛先を言う = (宛先: readonly string[]) =>
    宛先の言い方(宛先, (n) => format(t('mail.sent.more'), { n: String(n) })) || t('mail.sent.noTo');

  async function 送信済みを読み直す() {
    送信済みを読んでいる = true;
    送信済みが読めない = null;
    try {
      const 答え = await mailSentList();
      送った行たち = 答え?.行たち ?? [];
      送信済みの落ちた = 答え?.落ちた ?? [];
      送信済みを読んだ = true;
    } catch (e) {
      送信済みが読めない = String((e as { message?: string })?.message ?? e);
    } finally {
      送信済みを読んでいる = false;
    }
  }

  function 箱を選ぶ(次: '受信箱' | '送信済み') {
    箱 = 次;
    if (次 === '送信済み' && !送信済みを読んだ && !送信済みを読んでいる) void 送信済みを読み直す();
  }

  async function 送ったのを選ぶ(行: 送った行) {
    選んだ送った = 行;
    // 本文の欄は受信箱と分け合うので、もう片方の選びは外す（前の箱の本文を出さない）
    選んだ = null;
    中身 = null;
    開けない = null;
    開いている = true;
    try {
      中身 = await mailSentOpen(行.user, 行.uid);
    } catch (e) {
      開けない = String((e as { message?: string })?.message ?? e);
    } finally {
      開いている = false;
    }
  }

  // **控えた口**（0.1.45）。秘密は入っているかだけを見る。入れるのは人が［アドレスとコネクタ］で打つ
  let 口たち = $state<控えた口[]>([]);
  let 口が読めない = $state<string | null>(null);
  const 口の色 = $derived(口に色を振る(口たち.map((口) => 口.user)));
  const 点を出す = $derived(色の点を出すか(口たち.length));
  const 秘密の無い口がある = $derived(口たち.some((口) => !口.秘密がある));

  /**
   * **席にメールを読ませる（取り消すまで）**（11-20）。要点と本文の札を、人が一度入れれば取り消すまで聞かない。
   * 運用の窓口の席は届いた通を読むのが仕事で、読むたびに画面で押す形では、人が居ない夜と朝に止まった。
   * 送る札は入れない（送るのは人が確かめる）。**今の状態は上の帯に常に出す**（0.1.63）
   */
  const 読ませる札 = ['inbox.open.structured', 'inbox.open.raw'];
  let 読ませている = $state(false);

  async function 読ませているかを読む() {
    const 札 = (await standingPasses().catch(() => null)) ?? [];
    読ませている = 読ませる札.every((動作) => 札.some(([a]) => a === 動作));
  }

  async function 読ませるを決める(on: boolean) {
    口が読めない = null;
    try {
      for (const 動作 of 読ませる札) await (on ? allowUntilRevoked(動作) : revokePass(動作));
    } catch (e) {
      口が読めない = String((e as { message?: string })?.message ?? e);
    }
    await 読ませているかを読む();
  }

  async function 口を読み直す() {
    try {
      口たち = (await mailAccounts()) ?? [];
      // 選んでいた口が消えたら、すべての受信箱へ戻す（空の受信箱を見続けない）
      if (選んだ口 !== null && !口たち.some((口) => 口.user === 選んだ口)) 選んだ口 = null;
      await 読ませているかを読む();
    } catch (e) {
      口が読めない = String((e as { message?: string })?.message ?? e);
    }
  }

  /** 秘密を入れたあと。口と受信箱を読み直す（11-10） */
  async function 口と受信箱を読み直す() {
    await 口を読み直す();
    void 読み直す();
  }

  const 札を言う = (札: string) => t(札の鍵(札));

  async function 読み直す() {
    読んでいる = true;
    読めない = null;
    try {
      const 答え = await mailList();
      行たち = 答え?.行たち ?? [];
      落ちた = 答え?.落ちた ?? [];
      控え無し = 答え?.控え無し ?? false;
    } catch (e) {
      読めない = String((e as { message?: string })?.message ?? e);
    } finally {
      読んでいる = false;
    }
  }

  async function 選ぶ(行: メールの行) {
    選んだ = 行;
    選んだ送った = null;
    中身 = null;
    開けない = null;
    開いている = true;
    try {
      中身 = await mailOpen(行.user, 行.uid, 行.所 ?? null);
    } catch (e) {
      開けない = String((e as { message?: string })?.message ?? e);
    } finally {
      開いている = false;
    }
  }

  function 時刻(秒: number | null): string {
    if (秒 === null) return '';
    const d = new Date(秒 * 1000);
    const 今日 = new Date().toDateString() === d.toDateString();
    return 今日
      ? d.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })
      : d.toLocaleDateString(locale, { month: 'numeric', day: 'numeric' });
  }

  onMount(() => {
    void 読み直す();
    void 口を読み直す();
    return () => {
      if (メールの映り.いま) メールの映り.いま = { ...メールの映り.いま, 開いている: false };
    };
  });

  // **欄の様子を写しへ渡す**（11-10・`app_view`）。本文・差出人・件名は渡さない
  $effect(() => {
    const 文言: string[] = [];
    if (口が読めない) 文言.push(口が読めない);
    if (読めない) 文言.push(読めない);
    if (落ちた.length > 0) 文言.push(format(t('mail.failed'), { list: 落ちた.join('／') }));
    if (控え無し) 文言.push(t('mail.none'));
    メールの映り.いま = {
      開いている: true,
      口たち: 口たち.map((口) => ({ user: 口.user, kind: 口.kind, 秘密がある: 口.秘密がある })),
      件数: 読んでいる || 読めない ? null : 行たち.length,
      文言,
    };
  });
</script>

<div class="mail">
  <!-- **上の帯**（0.1.63）。エージェントに読ませているかを、今の状態として常に出す -->
  <header class="band">
    <h2><Icon name="mail" size={18} />{t(見ている === '口' ? 'mail.manage' : 箱 === '送信済み' ? 'mail.sent' : 'mail.title')}</h2>
    {#if 口たち.length > 0}
      <span class="counts">{format(t('mail.counts'), { n: String(口たち.length), unread: String(未読の数(行たち)) })}</span>
    {/if}
    <span class="reads" class:on={読ませている} title={t('mail.readStanding.hint')}
      >{t(読ませている ? 'mail.agentReads.on' : 'mail.agentReads.off')}</span
    >
    <!-- **人だけが決める**（11-20）。エージェントのカーソルがここを押すと、自分で読む許しを出せてしまう -->
    <label class="read-standing" data-agent-hands-off
      ><input type="checkbox" checked={読ませている} onchange={(e) => void 読ませるを決める(e.currentTarget.checked)} />{t(
        'mail.readStanding.label',
      )}</label
    >
    <span class="spacer"></span>
    <!-- **［読み直す］は控えた口も読み直す**（11-10）。開いたときに 1 回しか読まず、
         あとからエージェントが足した口が「控えた口 0」のまま［秘密を入れる］が出なかった -->
    <button
      type="button"
      class="btn quiet"
      onclick={() => {
        void 読み直す();
        void 口を読み直す();
        if (箱 === '送信済み') void 送信済みを読み直す();
      }}
      disabled={読んでいる || 送信済みを読んでいる}>{t('mail.reload')}</button
    >
    {#if 見ている === '受信箱'}
      <button type="button" class="btn" onclick={() => (見ている = '口')}>{t('mail.manage')}</button>
    {:else}
      <button type="button" class="btn quiet back" onclick={() => (見ている = '受信箱')}><Icon name="back" size={16} />{t('mail.back')}</button>
    {/if}
  </header>
  {#if 口が読めない}<p class="warn" role="alert">{口が読めない}</p>{/if}

  {#if 見ている === '口'}
    <MailAccounts {locale} {口たち} 読み直す={口と受信箱を読み直す} />
  {:else}
    <div class="panes">
      <MailAddressNav
        {locale}
        {口たち}
        {行たち}
        {選んだ口}
        選ぶ={(user) => {
          選んだ口 = user;
        }}
        開く={() => (見ている = '口')}
        {箱}
        {箱を選ぶ}
      />

      {#if 箱 === '送信済み'}
        <!-- **送信済み**（0.1.66・読むだけ）。口をまたいで新しい順。読めなかった口は名指しで出す -->
        <section class="list card" aria-label={t('mail.sent')}>
          <h3 class="list-title" title={選んだ口 ?? t('mail.sent.all')}>{選んだ口 ? `${t('mail.sent')}・${選んだ口}` : t('mail.sent.all')}</h3>
          <p class="hint">{t('mail.sent.readonly')}</p>
          {#if 送信済みを読んでいる}
            <p class="hint">{t('mail.loading')}</p>
          {:else if 送信済みが読めない}
            <p class="warn" role="alert">{送信済みが読めない}</p>
          {:else}
            {#if 見せる落ちた.length > 0}
              <p class="warn" role="alert">{format(t('mail.sent.failed'), { list: 見せる落ちた.join('／') })}</p>
            {/if}
            {#if 送った並び.length === 0}
              <p class="hint">{t('mail.sent.empty')}</p>
            {/if}
            <ul>
              {#each 送った並び as 行 (行.user + 行.uid)}
                <li>
                  <button
                    type="button"
                    class="row"
                    class:on={選んだ送った?.uid === 行.uid && 選んだ送った?.user === 行.user}
                    onclick={() => void 送ったのを選ぶ(行)}
                  >
                    <span class="who-line">
                      {#if 点を出す}<span
                          class="dot"
                          style={`--mail-hue: ${口の色.get(行.user) ?? 0}`}
                          title={format(t('mail.dot'), { address: 行.user })}
                          aria-label={format(t('mail.dot'), { address: 行.user })}
                          role="img"
                        ></span>{/if}
                      <span class="who" title={行.宛先.join(', ')}>{宛先を言う(行.宛先)}</span>
                    </span>
                    <span class="at">{時刻(行.送った)}</span>
                    <span class="subject" title={行.件名}>{行.件名 || t('mail.noSubject')}</span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </section>

        <section class="read card" aria-live="polite">
          {#if !見せる送った}
            <p class="hint">{t('mail.sent.pick')}</p>
          {:else}
            <h3 class="subject-big">{見せる送った.件名 || t('mail.noSubject')}</h3>
            <p class="from">{format(t('mail.sent.to'), { to: 見せる送った.宛先.join(', ') || t('mail.sent.noTo') })}<span class="at">{時刻(見せる送った.送った)}</span></p>
            <p class="from">{format(t('mail.sent.from'), { address: 見せる送った.user })}</p>
            {#if 開いている}
              <p class="hint">{t('mail.opening')}</p>
            {:else if 開けない}
              <p class="warn" role="alert">{開けない}</p>
            {:else if 中身}
              {#if 中身.外の画像 > 0}<p class="note">{format(t('mail.images'), { n: String(中身.外の画像) })}</p>{/if}
              {#if 中身.添付.length > 0}<p class="note">{format(t('mail.attachments'), { names: 中身.添付.join('・') })}</p>{/if}
              <pre class="body">{本文を見やすく(中身.本文)}</pre>
            {/if}
          {/if}
        </section>
      {:else}

      <section class="list card" aria-label={t('mail.title')}>
        <h3 class="list-title" title={選んだ口 ?? t('mail.all')}>{選んだ口 ?? t('mail.all')}</h3>
        <p class="hint">{t('mail.readonly')}</p>
        {#if 秘密の無い口がある}
          <p class="warn">
            {t('mail.secretMissing')}
            <button type="button" class="btn small" onclick={() => (見ている = '口')}>{t('mail.manage')}</button>
          </p>
        {/if}

        {#if 読んでいる}
          <p class="hint">{t('mail.loading')}</p>
        {:else if 読めない}
          <p class="warn" role="alert">{読めない}</p>
        {:else if 控え無し}
          <p class="hint">{t('mail.none')}</p>
        {:else}
          {#if 落ちた.length > 0}
            <p class="warn" role="alert">{format(t('mail.failed'), { list: 落ちた.join('／') })}</p>
          {/if}
          {#if 組たち.length === 0}
            <p class="hint">{t('mail.empty')}</p>
          {/if}
          {#each 組たち as 組 (組.札)}
            <details class="group" class:spoof={組.札 === 'なりすまし疑い'} open={!畳む札か(組.札)}>
              <summary><span class="tag" data-tag={組.札}>{札を言う(組.札)}</span><span class="count">{組.行たち.length}</span></summary>
              <ul>
                {#each 組.行たち as 行 (行の印(行))}
                  <li>
                    <button
                      type="button"
                      class="row"
                      class:on={選んだ !== null && 行の印(選んだ) === 行の印(行)}
                      class:unread={!行.既読}
                      onclick={() => void 選ぶ(行)}
                    >
                      <span class="who-line">
                        <!-- **どのアドレス宛てか**（0.1.63）。口が 2 つ以上のときだけ。色だけで言わない（title にアドレス） -->
                        {#if 点を出す}<span
                            class="dot"
                            style={`--mail-hue: ${口の色.get(行.user) ?? 0}`}
                            title={format(t('mail.dot'), { address: 行.user })}
                            aria-label={format(t('mail.dot'), { address: 行.user })}
                            role="img"
                          ></span>{/if}
                        <span class="who" title={行.差出人}>{行.名 ?? 行.差出人}</span>
                      </span>
                      <span class="at">{時刻(行.届いた)}</span>
                      <span class="subject" title={行.件名}>{行.件名 || t('mail.noSubject')}</span>
                      <!-- **どの箱から読んだか**（0.1.69）。受信箱のほかの箱も読む口の通だけ。Gmail はラベル -->
                      {#if 行.在りか && 行.在りか.length > 0}<span class="where" title={在りかの字(行)}>{在りかの字(行)}</span>{/if}
                    </button>
                  </li>
                {/each}
              </ul>
            </details>
          {/each}
        {/if}
      </section>

      <section class="read card" aria-live="polite">
        {#if !選んだ}
          <p class="hint">{t('mail.pick')}</p>
        {:else}
          <h3 class="subject-big">{選んだ.件名 || t('mail.noSubject')}</h3>
          <p class="from">{選んだ.名 ? `${選んだ.名} <${選んだ.差出人}>` : 選んだ.差出人}<span class="at">{時刻(選んだ.届いた)}</span></p>
          {#if 点を出す}<p class="from">{format(t('mail.dot'), { address: 選んだ.user })}</p>{/if}
          {#if 選んだ.在りか && 選んだ.在りか.length > 0}<p class="from">{format(t('mail.where'), { where: 在りかの字(選んだ) })}</p>{/if}
          <!-- **なぜこの仕分けか**（0.1.64）。機械の判定と、エージェントの判定（あれば）を冒頭に並べる -->
          <MailWhy {locale} 札={選んだ.札} 理由={選んだ.理由} 判定={選んだ.判定 ?? null} />
          {#if 開いている}
            <p class="hint">{t('mail.opening')}</p>
          {:else if 開けない}
            <p class="warn" role="alert">{開けない}</p>
          {:else if 中身}
            {#if 中身.外の画像 > 0}<p class="note">{format(t('mail.images'), { n: String(中身.外の画像) })}</p>{/if}
            {#if 中身.添付.length > 0}<p class="note">{format(t('mail.attachments'), { names: 中身.添付.join('・') })}</p>{/if}
            <pre class="body">{本文を見やすく(中身.本文)}</pre>
          {/if}
          <!-- **この送り元の規則**（0.1.69）。人が承認すると、エージェントが決めた項目だけを読める -->
          <MailRule {locale} 送信元={選んだ.差出人} 本文={中身?.本文 ?? null} />
        {/if}
      </section>
      {/if}
    </div>
  {/if}
</div>

<style>
  .mail {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
    gap: var(--space-3);
  }
  /* **上の帯**（0.1.63）。題・数・エージェントに読ませているか・読み直す・アドレスとコネクタ */
  .band {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
  .spacer {
    flex: 1;
  }
  .counts {
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .reads {
    padding: 2px 8px;
    font-size: var(--text-xs-size);
    font-weight: 600;
    color: var(--neutral-fg);
    background: var(--neutral-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  .reads.on {
    color: var(--success-fg);
    background: var(--success-bg);
  }
  .back {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .panes {
    display: flex;
    flex: 1;
    min-width: 0;
    min-height: 0;
    gap: var(--space-4);
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--space-4);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .list {
    width: 360px;
    flex: none;
  }
  .read {
    flex: 1;
    min-width: 0;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: var(--text-md-size);
  }
  .list-title {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-md-size);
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
  .read-standing {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--text-sm-size);
    color: var(--text-secondary);
  }
  .small {
    font-size: var(--text-xs-size);
  }
  .who-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: var(--radius-full);
    background: oklch(62% 0.14 var(--mail-hue));
  }
  .group {
    border-top: 1px solid var(--border);
    padding-top: var(--space-2);
  }
  summary {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    list-style-position: inside;
  }
  .count {
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .tag {
    padding: 0 8px;
    font-size: var(--text-xs-size);
    color: var(--neutral-fg);
    background: var(--neutral-bg);
    border-radius: var(--radius-full);
    white-space: nowrap;
  }
  .tag[data-tag='なりすまし疑い'] {
    color: var(--danger-fg);
    background: var(--danger-bg);
    font-weight: 600;
  }
  .tag[data-tag='受注'],
  .tag[data-tag='問い合わせ'] {
    color: var(--info-fg);
    background: var(--info-bg);
  }
  .tag[data-tag='請求'] {
    color: var(--warning-fg);
    background: var(--warning-bg);
  }
  ul {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }
  .row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0 var(--space-2);
    width: 100%;
    padding: 6px 8px;
    text-align: left;
    color: var(--text-primary);
    background: transparent;
    border: 0;
    border-radius: var(--radius-md);
    cursor: pointer;
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.on {
    background: var(--accent-subtle);
  }
  .row.unread .who {
    font-weight: 600;
  }
  .who,
  .subject,
  .where {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .subject,
  .where {
    grid-column: 1 / -1;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .at {
    margin-left: var(--space-2);
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .subject-big {
    margin: 0;
    font-size: var(--text-md-size);
  }
  .from {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .note {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .body {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-family: inherit;
    font-size: var(--text-sm-size);
    line-height: 1.7;
    color: var(--text-primary);
  }
</style>
