<script lang="ts">
  // **この部屋に誰が居るか**を、まんなかの欄の空いている所に並べる（0.1.38・`participants.ts`）。
  import Avatar from '$lib/contacts/Avatar.svelte';
  import type { Locale } from '$lib/i18n/locales';
  import { MESSAGES, format, type MessageKey } from '$lib/i18n/messages';
  import { エージェントの名を言い換える, type 場所の帳 as 帳の形 } from './name';
  import { 席の顔の画 } from './peer-face';
  import type { 参加者 } from './participants';

  interface Props {
    locale: Locale;
    並び: readonly 参加者[];
    /** 機械の鍵から、画面で呼ぶ名前。 */
    名: (key: string) => string;
    /**
     * **この端末の人の名乗り。**無ければ連絡帳と同じ「あなた（この PC の人）」で出す。
     * 名乗りの無い機械では、`名` が自分の鍵の頭を返していた（0.1.42 で直した）
     */
    自分の名?: string | null;
    顔の画?: Readonly<Record<string, string>>;
    /** この機械のエージェントの名札（届く先と同じ形・`連動（docs）`）。 */
    席の名札?: (席: string) => string;
    /** 話し手の場所の帳。**相手の機械の席の顔を、名札から引く**（11-24） */
    場所の帳?: 帳の形;
    /** **戻っていない人**（0.1.74）。線が切れたまま戻らない一員と、切れてからの秒 */
    戻っていない?: readonly { key: string; 秒: number }[];
    /** ［呼び戻す］を押した（0.1.74） */
    呼び戻す?: () => void;
    /** **［画面を見る］を押した**（0.1.75）。相手の機械の鍵。見せるかは相手の機械が決める */
    画面を見る?: (key: string) => void;
  }

  const {
    locale,
    並び,
    名,
    自分の名 = null,
    顔の画 = {},
    席の名札 = (席: string) => 席,
    場所の帳 = {},
    戻っていない = [],
    呼び戻す,
    画面を見る,
  }: Props = $props();

  const t = (key: MessageKey) => MESSAGES[locale][key];
  const 主の名 = (主: '人' | 'エージェント') =>
    t(主 === 'エージェント' ? 'avatar.owner.agent' : 'avatar.owner.person');
  const エージェントの名 = (札: string) =>
    エージェントの名を言い換える(札, (n) => format(t('chat.agentOf'), { name: n }));
  /** 行に出す名前。自分は名乗りか、連絡帳と同じ呼び方（鍵の頭を出さない）。 */
  const 出す名 = (p: 参加者) => (p.自分 ? (自分の名 ?? t('contacts.me.row')) : 名(p.key));
  /** 切れてからの長さ（1 時間までは分、それより長ければ時間） */
  const 長さ = (秒: number) =>
    秒 < 3600
      ? format(t('room.absent.minutes'), { n: String(Math.max(1, Math.floor(秒 / 60))) })
      : format(t('room.absent.hours'), { n: String(Math.floor(秒 / 3600)) });
  const 相手にエージェントが居ないか = $derived(
    並び.some((p) => !p.自分 && p.エージェントたち.length === 0),
  );
</script>

{#if 並び.length > 0}
  <section class="people" aria-label={format(t('room.people'), { n: String(並び.length) })}>
    <h3>{format(t('room.people'), { n: String(並び.length) })}</h3>
    <ul>
      {#each 並び as p (p.key)}
        <li>
          <div class="who">
            <Avatar 種={p.key} 大きさ={24} 画像={顔の画[p.key] ?? null} 名={出す名(p)} {主の名} />
            <span class="name" title={出す名(p)}>{出す名(p)}</span>
            <!-- 名乗りが無ければ名前が「あなた（この PC の人）」なので、札を重ねない -->
            {#if p.自分 && 自分の名}<span class="chip">{t('contacts.me')}</span>{/if}
            {#if p.主催}<span class="chip host">{t('room.people.host')}</span>{/if}
            {#if !p.自分 && 画面を見る}
              <button type="button" class="btn quiet view" onclick={() => 画面を見る?.(p.key)}>{t('screen.view')}</button>
            {/if}
          </div>
          {#if p.エージェントたち.length > 0}
            <ul class="agents">
              {#each p.エージェントたち as 札 (札)}
                <li>
                  <!-- **席の顔**（11-24）。置いた絵が無ければ既定の顔。顔は名前の言い換えなので、読み上げからは外す -->
                  <span class="seat-face" aria-hidden="true">
                    <Avatar
                      種={p.自分 ? `desk:${札}` : `${p.key}\n${札}`}
                      大きさ={16}
                      画像={席の顔の画(p.key, 札, p.自分, 顔の画, 場所の帳)}
                      名=""
                    />
                  </span>
                  <span class="kind">{t('avatar.owner.agent')}</span>
                  <span class="name" title={エージェントの名(p.自分 ? 席の名札(札) : 札)}>{エージェントの名(p.自分 ? 席の名札(札) : 札)}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </li>
      {/each}
    </ul>
    {#if 相手にエージェントが居ないか}
      <p class="hint">{t('room.people.hint')}</p>
    {/if}
  </section>
{/if}
{#if 戻っていない.length > 0}
  <!-- **戻っていない人**（0.1.74）。12-16、ゲストの機械が 20 時間戻らず、主催の画面からは見えも呼べもしなかった -->
  <section class="absent" aria-label={format(t('room.absent.title'), { n: String(戻っていない.length) })}>
    <div class="absent-head">
      <h3>{format(t('room.absent.title'), { n: String(戻っていない.length) })}</h3>
      {#if 呼び戻す}<button type="button" class="btn quiet" onclick={() => 呼び戻す?.()}>{t('room.absent.recall')}</button>{/if}
    </div>
    <ul>
      {#each 戻っていない as p (p.key)}
        <li>
          <div class="who">
            <Avatar 種={p.key} 大きさ={24} 画像={顔の画[p.key] ?? null} 名={名(p.key)} {主の名} />
            <span class="name" title={名(p.key)}>{名(p.key)}</span>
            <span class="chip">{長さ(p.秒)}</span>
          </div>
        </li>
      {/each}
    </ul>
    <p class="hint">{t('room.absent.hint')}</p>
  </section>
{/if}

<style>
  .seat-face {
    display: inline-flex;
    flex: none;
  }
  .absent {
    margin-top: var(--space-3);
    padding-top: var(--space-3);
    border-top: 1px dashed var(--border);
    opacity: 0.85;
  }
  .absent-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .absent-head h3 {
    margin: 0;
  }
  .people {
    margin-top: var(--space-4);
    padding-top: var(--space-3);
    border-top: 1px solid var(--border);
  }
  h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-xs-size);
    font-weight: 600;
    color: var(--text-secondary);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .who {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }
  /* ［画面を見る］は名前の後ろ、行の右端へ寄せる */
  .who .view {
    margin-left: auto;
    flex: none;
    font-size: var(--text-xs-size);
  }
  .who :global(.face) {
    border-radius: 50%;
    flex: none;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-sm-size);
  }
  .chip {
    flex: none;
    padding: 0 8px;
    border-radius: 999px;
    font-size: var(--text-xs-size);
    background: var(--neutral-bg);
    color: var(--neutral-fg);
  }
  .chip.host {
    background: var(--accent-subtle);
    color: var(--text-primary);
  }
  /* **機械の下に、その機械のエージェント**（顔の幅だけ下げる） */
  .agents {
    margin: var(--space-1) 0 0 32px;
    gap: var(--space-1);
  }
  .agents li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }
  .kind {
    flex: none;
    padding: 0 6px;
    border: 1px dashed var(--border-strong);
    border-radius: 999px;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  .hint {
    margin: var(--space-2) 0 0;
    font-size: var(--text-xs-size);
    line-height: var(--text-xs-line);
    color: var(--text-tertiary);
  }
</style>
