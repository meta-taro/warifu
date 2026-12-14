// @vitest-environment jsdom
//
// 左の帯の［パスワード］を、エージェントが「パスワード帳」「預け物」と言っても指せるか（0.1.70）。
// 12-14、人が預け物を入れる場所を探して、エージェントの指し示しが「画面に見つかりません」になった
import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';

import { 探す } from '$lib/agent/cursor';
import PaneRail from './PaneRail.svelte';

afterEach(cleanup);
const いつも見える = () => true;

describe('PaneRail', () => {
  it.each(['パスワード帳', '預け物', 'パスワード'])('「%s」で［パスワード］の入り口を指せる', (言葉) => {
    render(PaneRail, { locale: 'ja', いまの面: '連絡帳', 状態: '会議前', 選ぶ: () => {} });
    const 的 = 探す(言葉, document, いつも見える);
    expect(的?.getAttribute('aria-label')).toBe('パスワード');
  });
});
