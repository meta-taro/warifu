<script lang="ts">
  // **部屋の使い道**（0.1.69）。部屋名の横の小さな印。押したときだけ開く。
  //
  // 掲示板のスレッドの 1 番目の書き込みのように、主催が「この部屋で何を話すか・話さないか、
  // 誰が何の役か、報告はどこへ出すか」を書く。席は room_status と chat_read の頭で読む。
  // - ふだんは印だけ（大きく見せると会話の邪魔になる）。使い道があれば印に点を付ける
  // - 主催は［直す］で書ける。ゲストは読むだけ（本体も主催でなければ断る）
  // - **人だけが押す。**エージェントのカーソルでは押させない（`data-agent-hands-off`）
  import { untrack } from 'svelte';
  import Icon from '../ui/Icon.svelte';
  import { MESSAGES, format, type MessageKey } from '../i18n/messages';
  import type { Locale } from '../i18n/locales';
  import { 使い道の上限, 印の頭, 印を出すか, 形を見る, 揃える, 数える } from './purpose';

  interface Props {
    locale: Locale;
    /** いまの使い道（無ければ空か undefined）。 */
    文: string | undefined;
    /** この PC がその部屋を主催しているか。 */
    主催か: boolean;
    /** 書く（空なら外す）。本体が揃えた文で終わる。断られたら投げる。 */
    書く: (文: string) => Promise<void>;
    /** 撮影と試験のために、開いた形・直す形で始める。 */
    初めに開く?: boolean;
    初めに直す?: boolean;
  }
  let { locale, 文, 主催か, 書く, 初めに開く = false, 初めに直す = false }: Props = $props();
  const t = (key: MessageKey) => MESSAGES[locale][key];

  // 初めの形は 1 回だけ読む（撮影・試験用の入口）
  const 初め = (() => ({ 開く: 初めに開く, 直す: 初めに直す }))();
  let 開いている = $state(初め.開く || 初め.直す);
  let 直している = $state(初め.直す);
  let 下書き = $state(初め.直す ? untrack(() => 文 ?? '') : '');
  let 訳 = $state('');
  let 送っている = $state(false);
  /** 印のボタン（札を置く位置を測る）。 */
  let 印の要素 = $state<HTMLButtonElement | null>(null);
  /**
   * **札の位置**（画面の座標）。会話の札は中身をはみ出させない（`overflow: hidden`）ので、
   * 札をその中に置くと下が切れる。画面に固定して、印の下に出す（右と下は画面の内に収める）。
   */
  let 位置 = $state({ top: 0, left: 0 });

  function 位置を測る() {
    if (!印の要素 || typeof window === 'undefined') return;
    const r = 印の要素.getBoundingClientRect();
    const 幅 = Math.min(420, window.innerWidth * 0.8);
    位置 = {
      top: r.bottom + 6,
      left: Math.max(8, Math.min(r.left, window.innerWidth - 幅 - 8)),
    };
  }

  $effect(() => {
    if (!開いている) return;
    位置を測る();
    window.addEventListener('resize', 位置を測る);
    return () => window.removeEventListener('resize', 位置を測る);
  });

  const ある = $derived(!!文?.trim());
  const 頭 = $derived(印の頭(文));
  const 形の訳 = $derived(直している ? 形を見る(下書き) : null);
  const 字数 = $derived(数える(揃える(下書き)));

  function 直し始める() {
    下書き = 文 ?? '';
    訳 = '';
    直している = true;
  }

  async function 決める(次: string) {
    if (形を見る(次)) return;
    送っている = true;
    訳 = '';
    try {
      await 書く(揃える(次));
      直している = false;
    } catch (e) {
      // 本体の断りは文字で来る（invoke）。試験や JS の例外なら、その文だけを出す
      訳 = e instanceof Error ? e.message : String(e);
    } finally {
      送っている = false;
    }
  }
</script>

{#if 印を出すか(文, 主催か)}
  <span class="使い道" data-agent-hands-off>
    <button
      bind:this={印の要素}
      type="button"
      class="印"
      class:ある
      aria-expanded={開いている}
      aria-label={t('room.purpose.label')}
      title={ある ? `${t('room.purpose.label')}: ${頭}` : t('room.purpose.empty.host')}
      onclick={() => {
        開いている = !開いている;
        if (!開いている) 直している = false;
      }}
    >
      <Icon name="info" size={14} />
    </button>
    {#if 開いている}
      <div
        class="札"
        role="dialog"
        aria-label={t('room.purpose.label')}
        style:top={`${位置.top}px`}
        style:left={`${位置.left}px`}
      >
        <div class="頭">
          <span class="題">{t('room.purpose.label')}</span>
          <button
            type="button"
            class="btn quiet small 閉じる"
            aria-label={t('room.purpose.close')}
            onclick={() => {
              開いている = false;
              直している = false;
            }}
          >
            <Icon name="close" size={14} />
          </button>
        </div>
        {#if 直している}
          <textarea
            rows="7"
            value={下書き}
            placeholder={t('room.purpose.placeholder')}
            oninput={(e) => (下書き = e.currentTarget.value)}
          ></textarea>
          <div class="数" class:越えた={字数 > 使い道の上限}>
            {format(t('room.purpose.count'), { n: String(字数), max: String(使い道の上限) })}
          </div>
          {#if 形の訳}<p class="訳">{t(形の訳)}</p>{/if}
          {#if 訳}<p class="訳">{訳}</p>{/if}
          <p class="hint">{t('room.purpose.hint.host')}</p>
          <div class="押し所">
            <button
              type="button"
              class="btn primary"
              disabled={送っている || !!形の訳 || (!ある && !揃える(下書き))}
              onclick={() => void 決める(下書き)}
            >
              {t('profile.save')}
            </button>
            {#if ある}
              <button type="button" class="btn quiet" disabled={送っている} onclick={() => void 決める('')}>
                {t('room.purpose.remove')}
              </button>
            {/if}
            <button type="button" class="btn quiet" disabled={送っている} onclick={() => (直している = false)}>
              {t('room.purpose.cancel')}
            </button>
          </div>
        {:else}
          {#if ある}
            <p class="本文">{文}</p>
          {:else}
            <p class="hint">{t(主催か ? 'room.purpose.empty.host' : 'room.purpose.empty.guest')}</p>
          {/if}
          <p class="hint">{t(主催か ? 'room.purpose.hint.host' : 'room.purpose.hint.guest')}</p>
          {#if 主催か}
            <div class="押し所">
              <button type="button" class="btn small" onclick={直し始める}>
                <Icon name="pencil" size={14} />{t(ある ? 'room.purpose.edit' : 'room.purpose.write')}
              </button>
            </div>
          {/if}
        {/if}
      </div>
    {/if}
  </span>
{/if}

<style>
  .使い道 {
    position: relative;
    display: inline-flex;
    align-items: center;
  }
  /* **印は小さく、静かに。**使い道があるときだけ点で知らせる（色だけで言わない —— 名札にも出す） */
  .印 {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: none;
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--text-tertiary);
    cursor: pointer;
  }
  .印:hover,
  .印[aria-expanded='true'] {
    background: var(--bg-hover);
    color: var(--text-primary);
  }
  .印.ある {
    color: var(--text-secondary);
  }
  .印.ある::after {
    content: '';
    position: absolute;
    top: 2px;
    right: 2px;
    width: 6px;
    height: 6px;
    border-radius: var(--radius-full);
    background: var(--accent);
  }
  .札 {
    position: fixed;
    z-index: 20;
    width: min(420px, 80vw);
    max-height: calc(100vh - 80px);
    overflow-y: auto;
    overflow-x: hidden;
    box-sizing: border-box;
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
    box-shadow: var(--shadow-md);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .頭 {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .題 {
    font-size: var(--text-sm-size);
    font-weight: 600;
    color: var(--text-primary);
  }
  .閉じる {
    min-width: 28px;
    min-height: 28px;
    padding: 4px 6px;
  }
  /* 改行をそのまま見せる（箇条書きで書く人が多い）。長い URL ははみ出させずに折る */
  .本文 {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    color: var(--text-primary);
    max-height: 50vh;
    overflow-y: auto;
    overflow-x: hidden;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    resize: vertical;
    font: inherit;
    font-size: var(--text-sm-size);
  }
  .数 {
    align-self: flex-end;
    font-size: var(--text-xs-size);
    color: var(--text-tertiary);
  }
  .数.越えた,
  .訳 {
    color: var(--danger-fg);
  }
  .訳 {
    margin: 0;
    font-size: var(--text-xs-size);
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .押し所 {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
</style>
