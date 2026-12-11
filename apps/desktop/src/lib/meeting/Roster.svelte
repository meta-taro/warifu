<script lang="ts">
  // 名簿（DESIGN.md §7）。**現在数と定員の両方**を出す（§4.3 / D27）。
  import LinkBadge from '../link/LinkBadge.svelte';
  import Icon from '../ui/Icon.svelte';
  import { MESSAGES, format } from '../i18n/messages';
  import type { Locale } from '../i18n/locales';
  import type { LinkPath } from '../link/path';
  import { clampCapacity } from './roster';
  import { 出す名, 鍵の頭 } from './names';
  import Avatar from '$lib/contacts/Avatar.svelte';
  import type { 部屋の組 } from '$lib/chat/mention';

  export interface Member {
    /** 公開鍵（base32・全桁）。**名前ではなくこれで数える**（呼び名は変わる） */
    key: string;
    /** 自分か */
    me?: boolean;
    /** 主催者はひとりだけ */
    host?: boolean;
    path: LinkPath;
  }

  interface Props {
    locale: Locale;
    members: readonly Member[];
    capacity: number;
    /**
     * 公開鍵 → 画面に出す名前。
     *
     * **呼ぶ名の決め方は 1 か所に置く**（`routes/+page.svelte` の `画面での名`）——
     * 2 か所で決めると、**同じ人が会話と名簿で別の名前で出る**
     * （2026-09-09 に実物で見た）。
     */
    names?: Readonly<Record<string, string>>;
    /** 呼び名を付ける。**空にすると忘れる** */
    onRename?: (key: string, label: string) => void;
    /**
     * いまこの機械につながっている、同じ PC の AI。
     *
     * **ルームに誰が居るかを見たときに、AI が居ないのは不自然である**
     * （`issues/012`「この PC で会議するとき、私とあなたはセットでしょっていう」）。
     *
     * **`n / 定員` には数えない。**定員はルームに居る人の数である（§4.3 / **D27**）。
     * 数に入れると、**割符 1 本 = 1 人**（D12）とずれる。
     */
    この機械のAIたち?: readonly string[];
    /**
     * **経路の札を出すか**（0.1.41）。文字だけの部屋では映像の経路を張らないので、札は「不明」ばかりになり、
     * 状態がほぼ不明と読まれた（10-29・人が報告）。映像を使っているときだけ出す。自分の行には出さない
     */
    経路を出す?: boolean;
    /**
     * **主催が客を外す**（11-12）。この機械が主催している部屋のときだけ渡す（渡さなければ［外す］は出ない）。
     * 外した相手はその部屋へ戻れないので、2 段で押す
     */
    onKick?: (key: string) => void;
    /** 置いた顔の画（`me` と相手の機械の鍵）。**置いた絵があれば既定の顔の代わりに出す**（11-24） */
    顔の画?: Readonly<Record<string, string>>;
    /**
     * **この部屋の組**（0.1.67・`@男子` のような組での呼び）。`@組の名` と書くと、入れた名の人と席が呼ばれる。
     * 作る・消すのはエージェントの口（`room_group_set`）から。ここは見るだけ
     */
    組たち?: readonly 部屋の組[];
  }
  let {
    locale,
    members,
    capacity,
    names = {},
    onRename,
    この機械のAIたち = [],
    経路を出す = true,
    onKick,
    顔の画 = {},
    組たち = [],
  }: Props = $props();
  /** いま「外しますか」を聞いている行の鍵 */
  let 外す確かめ = $state<string | null>(null);

  const t = (key: keyof (typeof MESSAGES)[Locale]) => MESSAGES[locale][key];
  /** 出す名前。**名前の無い人は「名無しさん」**（0.1.42） */
  const 名 = (key: string) => 出す名(names, key, t('contacts.noname'));
  /** title。**名無しさんが並んでも見分けられるよう、鍵の頭を添える** */
  const 名の札 = (key: string) => (名(key) === t('contacts.noname') ? `${名(key)}（${鍵の頭(key)}）` : 名(key));

  /** いま名前を付けている相手（公開鍵）。**1 人ずつ** */
  let 書き換え中 = $state<string | null>(null);
  let 下書き = $state('');

  function 始める(key: string) {
    書き換え中 = key;
    下書き = names[key] ?? '';
  }
  function 決める(key: string) {
    onRename?.(key, 下書き);
    書き換え中 = null;
  }

  // 招待に書かれた定員をそのまま信じない（D27）
  const shown = $derived(clampCapacity(capacity));
</script>

<!--
  **見出しを付ける**（2026-09-24）。

  **この帯が見つけられなかった** —— 名簿がどの画面にあるか分からず、人の一覧が無いように見えた。
  実際には在って、**映像の札と会話の間**に出ていた。
  **h2 が無いので、上から見出しを拾うと飛ばす。**

  **02（経路が direct になる）を測る所がここ**なので、
  見つけられないと**測れない行がある。**
-->
<section class="roster" aria-label={MESSAGES[locale]['roster.title']}>
  <header>
    <Icon name="people" />
    <h2>{MESSAGES[locale]['roster.title']}</h2>
    <span class="count"
      >{format(MESSAGES[locale]['roster.capacity'], {
        current: members.length,
        capacity: shown,
      })}</span
    >
  </header>
  <ul>
    {#each members as m (m.key)}
      <li>
        {#if 書き換え中 === m.key}
          <!-- **その場で付ける。**別の画面へ行かせない -->
          <input
            type="text"
            bind:value={下書き}
            placeholder={t('roster.name.placeholder')}
            onkeydown={(e) => {
              if (e.key === 'Enter') 決める(m.key);
              if (e.key === 'Escape') 書き換え中 = null;
            }}
          />
          <button type="button" class="quiet" onclick={() => 決める(m.key)}>
            {t('roster.name.save')}
          </button>
        {:else}
          <!-- **連絡帳と同じ顔を出す。**呼び名を付けていない相手は名前が鍵の頭なので、
               字だけでは誰が誰か追えない（2026-09-12）。
               **確かめるのは全桁の鍵**であって、顔は見分けにすぎない -->
          <Avatar 種={m.key} 大きさ={18} 画像={顔の画[m.me ? 'me' : m.key] ?? null} 名="" />
          <span class="name" title={`${名の札(m.key)}${m.me ? `（${t('tile.me')}）` : ''}`}>{名(m.key)}{m.me ? `（${t('tile.me')}）` : ''}</span>
          {#if m.host}<span class="host">{t('roster.host')}</span>{/if}
          {#if 経路を出す && !m.me}<LinkBadge {locale} path={m.path} />{/if}
          {#if onRename && !m.me}
            <!-- **鍵の頭では、人もエージェントも見分けが付かない。**呼び名を付けられるようにする -->
            <button
              type="button"
              class="quiet"
              title={t('roster.name.action')}
              aria-label={t('roster.name.action')}
              onclick={() => 始める(m.key)}>{t('roster.name.action')}</button
            >
          {/if}
          {#if onKick && !m.me}
            {#if 外す確かめ === m.key}
              <!-- **外すと戻せない**ので、2 段で押す。確かめの窓（confirm）は画面の操作を止めるので使わない -->
              <span class="kick-sure" data-agent-hands-off
                >{t('roster.kick.sure')}<button
                  type="button"
                  class="danger"
                  aria-label={t('roster.kick.yes')}
                  onclick={() => {
                    外す確かめ = null;
                    onKick(m.key);
                  }}>{t('roster.kick.yes')}</button
                ><button type="button" class="quiet" onclick={() => (外す確かめ = null)}>{t('roster.kick.no')}</button></span
              >
            {:else}
              <button
                type="button"
                class="quiet"
                title={t('roster.kick')}
                aria-label={t('roster.kick')}
                data-agent-hands-off
                onclick={() => (外す確かめ = m.key)}>{t('roster.kick')}</button
              >
            {/if}
          {/if}
        {/if}
      </li>
    {/each}
  </ul>

  {#if この機械のAIたち.length > 0}
    <!-- **このエージェントに居るもの。**ルームの人数（定員）には数えない -->
    <h3>{MESSAGES[locale]['contacts.this']}</h3>
    <ul class="desk">
      {#each この機械のAIたち as 呼び方 (呼び方)}
        <li><span class="name" title={呼び方}>{呼び方}</span></li>
      {/each}
    </ul>
  {/if}

  {#if 組たち.length > 0}
    <!-- **この部屋の組**（0.1.67）。`@組の名` で、入れた名の人と席が呼ばれる。人数（定員）には数えない -->
    <h3>{t('roster.groups')}</h3>
    <ul class="groups">
      {#each 組たち as 組 (組.name)}
        <li>
          <span class="group">@{組.name}</span>
          <span class="name" title={組.members.join('・')}>{組.members.join('・')}</span>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  h3 {
    margin: var(--space-2) var(--space-3) 2px;
    font-size: var(--text-2xs-size);
    font-weight: 600;
    color: var(--text-tertiary);
  }
  /* **ルームの人と見分けが付く形にする。**同じ並びに混ぜない */
  ul.desk li {
    color: var(--text-secondary);
  }
  /* **組の名は、呼ぶときに打つ形（`@男子`）で出す**（0.1.67） */
  ul.groups li {
    color: var(--text-secondary);
  }
  .group {
    flex: none;
    font-weight: 600;
    color: var(--text-primary);
  }
  .roster {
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

  /* **見出しは、札の見出しと同じ重さで出す**（飛ばされないため） */
  header h2 {
    flex: 1;
    margin: 0;
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
    color: var(--text-secondary);
  }
  .count {
    font-family: var(--font-mono);
    /* 桁が動くと読み違える（DESIGN.md §5） */
    font-variant-numeric: tabular-nums;
    font-size: var(--text-xs-size);
    color: var(--text-secondary);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-top: 1px solid var(--border);
    font-size: var(--text-sm-size);
    line-height: var(--text-sm-line);
  }
  li:first-child {
    border-top: 0;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .host {
    font-size: var(--text-2xs-size);
    font-weight: var(--text-2xs-weight);
    color: var(--accent);
    background: var(--accent-subtle);
    border: 1px solid var(--accent-border);
    border-radius: var(--radius-sm);
    padding: 1px 6px;
  }
  /* **形は `forms.css`。**行の中に収めるぶんだけ詰める */
  .roster li input[type='text'] {
    flex: 1;
    min-width: 0;
    min-height: 28px;
    font-size: var(--text-xs-size);
    padding: 3px var(--space-2);
  }
  .roster li button.quiet {
    flex: none;
    background: transparent;
    color: var(--accent);
    border: 1px solid var(--accent-border);
    border-radius: var(--radius-sm);
    min-height: 28px;
    padding: 4px var(--space-2);
    font-size: var(--text-sm-size);
    cursor: pointer;
  }
  .roster li button.quiet:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  /* **外すかの確かめ**（11-12）。戻せない操作なので、押すほうを危うい色にする */
  .kick-sure {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: var(--text-xs-size);
    color: var(--danger-fg);
  }
  .kick-sure .danger {
    color: var(--danger-fg);
    background: var(--danger-bg);
    border: 1px solid var(--danger-fg);
  }
</style>
