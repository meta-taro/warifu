// @vitest-environment jsdom
//
// **なぜこの仕分けか**（0.1.64）。メールの冒頭に、機械の判定（ヘッダだけ）と、
// エージェントの判定（本文まで読んだ席が書いたもの）を、どちらの判定か分かる形で並べる。
import { cleanup, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';

import MailWhy from './MailWhy.svelte';

afterEach(cleanup);

describe('MailWhy', () => {
  it('機械の判定だけなら、機械の札と理由を出し、エージェントの欄は出さない', () => {
    render(MailWhy, {
      locale: 'ja',
      札: '受注',
      理由: ['件名に「発注」（差出人の申告）'],
      判定: null
    });
    expect(screen.getByText('なぜこの仕分けか')).toBeTruthy();
    expect(screen.getByText('機械の判定（ヘッダだけ）')).toBeTruthy();
    expect(screen.getByText('件名に「発注」（差出人の申告）')).toBeTruthy();
    expect(screen.queryByText(/の判定（本文まで読んだ/)).toBeNull();
  });

  it('エージェントの判定があれば、誰の判定かと理由を並べ、機械と違えばそう言う', () => {
    render(MailWhy, {
      locale: 'ja',
      札: '未分類',
      理由: [],
      判定: { 札: '問い合わせ', 理由: '本文に見積もりの依頼がある', 誰: '受付の席', 時: 1_764_480_000 }
    });
    expect(screen.getByText(/受付の席 の判定（本文まで読んだ/)).toBeTruthy();
    expect(screen.getByText('本文に見積もりの依頼がある')).toBeTruthy();
    expect(screen.getByText('機械と違う')).toBeTruthy();
    // 機械の欄も消さない（理由が無ければ「どの規則にも当たらなかった」）
    expect(screen.getByText('機械の判定（ヘッダだけ）')).toBeTruthy();
    expect(screen.getByText('どの規則にも当たりませんでした。')).toBeTruthy();
  });

  it('機械と同じ札なら「機械と違う」は出さない', () => {
    render(MailWhy, {
      locale: 'ja',
      札: '受注',
      理由: ['件名に「発注」（差出人の申告）'],
      判定: { 札: '受注', 理由: '本文に数量と納期', 誰: '受付の席', 時: 1_764_480_000 }
    });
    expect(screen.queryByText('機械と違う')).toBeNull();
  });
});
