<script lang="ts">
  // **画面を見る**（0.1.75・`screen.ts`）。見る側の窓と、見せている側の帯。
  //
  // 見せるかを決めるのは見せる側の機械（任せる相手にだけ・直接の線でだけ）。
  // 見せている間は帯を出し続け、［止める］でいつでもやめられる。
  // **操作**（2 段目・`input.ts`）：見ている窓の［操作する］で、絵の上のマウスとキーを相手へ送る。
  // 送るのはマウスが絵の上にある間だけ。見せる側の帯は「操作されています」に変わる。
  import { onMount } from 'svelte';
  import {
    EVENT_SCREEN,
    onEvent,
    screenControl,
    screenInput,
    screenShareState,
    screenShareStop,
    screenView,
    screenViewStop,
  } from '$lib/bridge';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import Icon from '$lib/ui/Icon.svelte';
  import {
    初めの様子,
    待ち切れた,
    途絶えた,
    当てる,
    操作をやめた,
    操作を頼んだ,
    送れなかった,
    閉じた,
    頼んだ,
    type 画面の知らせ,
    type 画面の様子,
  } from './screen';
  import { キーを読む, 動きのまとめ, 目盛り, 絵の中の割合, 送る文字, type 送る入力 } from './input';

  /** 頼んでから、返事を待つ長さ。 */
  const 待つ長さ = 15_000;
  /** 見ている間に絵がこれだけ来なければ、途絶えたとみなす（見せる側は 1 秒に 5 枚送る）。 */
  const 途絶える長さ = 10_000;

  interface Props {
    locale: Locale;
    /** 機械の鍵から、画面で呼ぶ名前。 */
    名: (key: string) => string;
  }

  const { locale, 名 }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  let 様子 = $state<画面の様子>(初めの様子);

  const 訳を読む = (e: unknown) =>
    typeof e === 'object' && e && 'message' in e ? String(e.message) : String(e);

  let 待ちの時計: ReturnType<typeof setTimeout> | null = null;
  let 最後の絵の時 = 0;

  /** **相手の画面を見せてと頼む**（参加者の欄の［画面を見る］から）。 */
  export function 見る(peer: string, room: string) {
    様子 = 頼んだ(様子, peer, room);
    if (待ちの時計) clearTimeout(待ちの時計);
    // **15 秒たっても返事が無ければ諦める**（古い版は何も返さない）
    待ちの時計 = setTimeout(() => {
      様子 = 待ち切れた(様子, t('screen.noAnswer'));
    }, 待つ長さ);
    screenView(peer, room).catch((e: unknown) => {
      様子 = 送れなかった(様子, format(t('screen.sendFailed'), { reason: 訳を読む(e) }));
    });
  }

  function 閉じる() {
    押している.clear();
    様子 = 閉じた(様子);
    void screenViewStop().catch(() => {});
  }

  // ─── 操作 ────────────────────────────────────

  const mac = typeof navigator !== 'undefined' && /Mac/i.test(navigator.userAgent);
  let 絵の要素: HTMLImageElement | undefined = $state();
  let 打つ欄: HTMLTextAreaElement | undefined = $state();
  /** 押しているボタン（絵の外へ出たら離す）。 */
  const 押している = new Set<'left' | 'right' | 'middle'>();
  let 最後の位置 = { x: 0.5, y: 0.5 };

  const 送る = (入力: 送る入力) => void screenInput(入力).catch(() => {});
  const 動き = new 動きのまとめ((位置) => 送る({ kind: 'move', ...位置 }));
  const 操作中 = $derived(様子.見る?.操作 === 'している');

  function 操作を切り替える() {
    const 今 = 様子.見る?.操作 ?? 'しない';
    if (今 === 'しない') {
      様子 = 操作を頼んだ(様子);
      screenControl(true).catch((e: unknown) => {
        様子 = 操作をやめた(様子, 訳を読む(e));
      });
      return;
    }
    離す();
    様子 = 操作をやめた(様子);
    void screenControl(false).catch(() => {});
  }

  function 位置(e: MouseEvent) {
    if (!絵の要素) return null;
    return 絵の中の割合(
      e.clientX,
      e.clientY,
      絵の要素.getBoundingClientRect(),
      絵の要素.naturalWidth,
      絵の要素.naturalHeight,
    );
  }

  const ボタンの名 = (b: number) => (b === 2 ? 'right' : b === 1 ? 'middle' : 'left');

  function 動いた(e: MouseEvent) {
    if (!操作中) return;
    const p = 位置(e);
    if (!p) return;
    最後の位置 = p;
    動き.足す(p);
  }

  function 押した(e: MouseEvent) {
    if (!操作中) return;
    e.preventDefault();
    打つ欄?.focus();
    const p = 位置(e);
    if (!p) return;
    最後の位置 = p;
    動き.吐く();
    const ボタン = ボタンの名(e.button);
    押している.add(ボタン);
    送る({ kind: 'button', down: true, button: ボタン, ...p });
  }

  function 離した(e: MouseEvent) {
    if (!操作中) return;
    e.preventDefault();
    const p = 位置(e) ?? 最後の位置;
    動き.吐く();
    const ボタン = ボタンの名(e.button);
    押している.delete(ボタン);
    送る({ kind: 'button', down: false, button: ボタン, ...p });
  }

  /** 押したまま絵の外へ出た・操作をやめた：押しているボタンを、最後の位置で離す。 */
  function 離す() {
    動き.吐く();
    for (const ボタン of 押している) {
      送る({ kind: 'button', down: false, button: ボタン, ...最後の位置 });
    }
    押している.clear();
  }

  function 回した(e: WheelEvent) {
    if (!操作中) return;
    e.preventDefault();
    const 行で = e.deltaMode === 1;
    const dy = 目盛り(e.deltaY, 行で);
    const dx = 目盛り(e.deltaX, 行で);
    if (dy !== 0 || dx !== 0) 送る({ kind: 'wheel', dy, dx });
  }

  function 入った() {
    if (操作中) 打つ欄?.focus();
  }

  function 出た() {
    離す();
    打つ欄?.blur();
  }

  function キーを押した(e: KeyboardEvent) {
    if (!操作中) return;
    const 扱い = キーを読む(e, mac);
    if (扱い.扱い === '送る') {
      e.preventDefault();
      送る(扱い.入力);
    } else if (扱い.扱い === '捨てる') {
      e.preventDefault();
    }
    // 打つ欄へ・この機械で：止めない
  }

  /** 打つ欄に入った文字を送って空にする（変換中は確定を待つ）。 */
  function 文字を送る() {
    if (!打つ欄) return;
    const 字 = 送る文字(打つ欄.value);
    打つ欄.value = '';
    if (操作中 && 字) 送る({ kind: 'text', text: 字 });
  }

  function 打った(e: Event) {
    if ((e as InputEvent).isComposing) return;
    文字を送る();
  }

  onMount(() => {
    let やめる: (() => void) | null = null;
    void onEvent<画面の知らせ>(EVENT_SCREEN, (知) => {
      if (知.kind === 'frame') 最後の絵の時 = Date.now();
      様子 = 当てる(様子, 知);
    }).then((un) => (やめる = un));
    // **絵が途絶えたら終わりにする**（見せる側が知らせずに止まると、固まった絵のまま操作中に見えていた）
    const 見回り = setInterval(() => {
      if (様子.見る?.段 !== '見ている' || Date.now() - 最後の絵の時 < 途絶える長さ) return;
      離す();
      様子 = 途絶えた(様子, t('screen.lost'));
      void screenViewStop().catch(() => {});
    }, 2_000);
    // 画面を開き直したときは、見せている帯を戻す
    void screenShareState()
      .then((知) => {
        if (知) 様子 = 当てる(様子, 知);
      })
      .catch(() => {});
    return () => {
      やめる?.();
      clearInterval(見回り);
      if (待ちの時計) clearTimeout(待ちの時計);
    };
  });

  const 見る様子 = $derived(様子.見る);
  const 帯の文 = $derived(
    様子.見せる
      ? format(t(様子.見せる.操作されている ? 'screen.controlled' : 'screen.sharing'), {
          name: 名(様子.見せる.peer),
        })
      : '',
  );
</script>

{#if 様子.見せる}
  <!-- **見せている間は、帯を出し続ける。**見せている側の人が、いつでも止められるように -->
  <div class="sharing" role="status">
    <Icon name="camera" size={14} />
    <span class="what" title={帯の文}>{帯の文}</span>
    <button type="button" class="stop" onclick={() => void screenShareStop()}>{t('screen.stop')}</button>
  </div>
{/if}

{#if 見る様子}
  <div class="viewer" role="dialog" aria-label={format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}>
    <div class="head">
      <h2 title={format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}>
        {format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}
      </h2>
      {#if 見る様子.段 === '見ている'}
        {#if 操作中}
          <span class="chip" role="status">{t('screen.controlling')}</span>
        {/if}
        <button
          type="button"
          class="control"
          aria-pressed={見る様子.操作 !== 'しない'}
          disabled={見る様子.操作 === '頼んだ'}
          onclick={操作を切り替える}
          >{見る様子.操作 === '頼んだ' ? t('screen.controlAsking') : t('screen.control')}</button
        >
      {/if}
      <button type="button" class="close" onclick={閉じる}>{t('screen.close')}</button>
    </div>
    {#if 見る様子.操作の訳}
      <p class="control-note" role="status">
        {format(t('screen.controlRefused'), { reason: 見る様子.操作の訳 })}
      </p>
    {:else if 操作中}
      <p class="control-note">{t('screen.controlHint')}</p>
    {/if}
    <div class="stage">
      {#if 見る様子.絵 && 見る様子.段 !== '断られた'}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <img
          bind:this={絵の要素}
          class:controlling={操作中}
          src={見る様子.絵}
          alt={format(t('screen.viewTitle'), { name: 名(見る様子.peer) })}
          draggable="false"
          onmousemove={動いた}
          onmousedown={押した}
          onmouseup={離した}
          onmouseenter={入った}
          onmouseleave={出た}
          onwheel={回した}
          oncontextmenu={(e) => 操作中 && e.preventDefault()}
        />
        <!-- **打つ欄**（見えない）。キーと、日本語の変換を確定した文字をここで受けて送る -->
        <textarea
          bind:this={打つ欄}
          class="typing"
          aria-label={t('screen.controlling')}
          tabindex="-1"
          onkeydown={キーを押した}
          oninput={打った}
          oncompositionend={文字を送る}
        ></textarea>
      {/if}
      {#if 見る様子.段 === '待つ'}
        <p class="note">{t('screen.waiting')}</p>
      {:else if 見る様子.段 === '断られた'}
        <p class="note">{format(t('screen.refused'), { reason: 見る様子.訳 ?? '' })}</p>
      {:else if 見る様子.段 === '終わった'}
        <p class="note over">{見る様子.訳 ?? t('screen.stopped')}</p>
      {/if}
    </div>
  </div>
{/if}

<style>
  .sharing {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0.5rem 0.75rem 0;
    padding: 0.5rem 0.75rem;
    border-radius: var(--radius-md);
    background: var(--warning-bg);
    color: var(--warning-fg);
    font-weight: 600;
  }

  .sharing .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sharing .stop {
    flex: none;
  }

  .viewer {
    position: fixed;
    inset: 1.5rem;
    z-index: 50;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    box-shadow: var(--shadow-lg);
    overflow: hidden;
  }

  .viewer .head {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--border);
  }

  .viewer h2 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font-size: var(--text-md-size);
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .viewer .chip {
    flex: none;
    padding: 0.1rem 0.5rem;
    border-radius: var(--radius-md);
    background: var(--warning-bg);
    color: var(--warning-fg);
    font-weight: 600;
  }

  .viewer .control {
    flex: none;
  }

  .viewer .control[aria-pressed='true'] {
    font-weight: 600;
  }

  .control-note {
    margin: 0;
    padding: 0.35rem 0.75rem;
    border-bottom: 1px solid var(--border);
    color: var(--text-secondary);
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-sunken);
  }

  /* **窓に収める**（縦横の比は保つ） */
  .stage img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }

  .stage img.controlling {
    cursor: crosshair;
  }

  /* 打つ欄は見せない（キーと変換の確定を受けるだけ） */
  .typing {
    position: absolute;
    left: 0;
    bottom: 0;
    width: 1px;
    height: 1px;
    opacity: 0;
    resize: none;
    border: 0;
    padding: 0;
    pointer-events: none;
  }

  .note {
    margin: 1rem;
    max-width: 36rem;
    color: var(--text-secondary);
    text-align: center;
  }

  .note.over {
    position: absolute;
    bottom: 0.5rem;
    padding: 0.4rem 0.75rem;
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
  }
</style>
