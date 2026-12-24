// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import A2ui from './A2ui.svelte';
import { 目録の名 } from './a2ui';

const 文 = JSON.stringify([
  {
    version: '1.0',
    createSurface: {
      surfaceId: 's1',
      catalogId: 目録の名,
      components: [
        { id: 'root', component: 'Button', child: 'l', action: { event: { name: 'approve', userMessage: 'OK' } } },
        { id: 'l', component: 'Text', text: 'OK' },
      ],
    },
  },
]);

function 深く探す(根: Element | ShadowRoot, sel: string): HTMLElement | null {
  const 見た = 根.querySelector(sel) as HTMLElement | null;
  if (見た) return 見た;
  for (const el of Array.from(根.querySelectorAll('*'))) {
    if (el.shadowRoot) {
      const r = 深く探す(el.shadowRoot, sel);
      if (r) return r;
    }
  }
  return null;
}

describe('A2ui', () => {
  it('**ボタンを押すと、席へ返す文が出る**', async () => {
    const 押した = vi.fn();
    const { container } = render(A2ui, { 文, 押した });
    await new Promise((r) => setTimeout(r, 50));
    const b = 深く探す(container, 'button');
    b?.click();
    await new Promise((r) => setTimeout(r, 50));
    expect(押した).toHaveBeenCalledTimes(1);
    expect(押した.mock.calls[0][0]).toContain('［OK］を押しました');
  });
});
