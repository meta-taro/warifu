// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { MESSAGES } from '$lib/i18n/messages';
import RoomSeats from './RoomSeats.svelte';

const ja = MESSAGES.ja;
afterEach(cleanup);

function 組む(選び: string[] | null, 決める = vi.fn(async () => {})) {
  render(RoomSeats, {
    locale: 'ja',
    部屋id: 'ROOMA',
    つながっている: ['見積 のエージェント', '別のお客さん のエージェント'],
    読む: async () => 選び,
    決める,
  });
  return 決める;
}

describe('連れて入るエージェントの欄', () => {
  it('誰も選んでいないルームでは、どのエージェントにも印が無い', async () => {
    組む([]);
    const 見積 = await screen.findByLabelText('見積 のエージェント');
    expect((見積 as HTMLInputElement).checked).toBe(false);
    expect((screen.getByLabelText(ja['room.seats.all']) as HTMLInputElement).checked).toBe(false);
  });

  it('エージェントに印を付けると、そのエージェントだけを連れて入る選びで決める', async () => {
    const 決める = 組む([]);
    await fireEvent.click(await screen.findByLabelText('見積 のエージェント'));
    expect(決める).toHaveBeenCalledWith('ROOMA', ['見積 のエージェント']);
  });

  it('全部から外すと、誰も連れて入らない選びで決める', async () => {
    const 決める = 組む(null);
    await fireEvent.click(await screen.findByLabelText(ja['room.seats.all']));
    expect(決める).toHaveBeenCalledWith('ROOMA', []);
  });

  it('書けなければ前の選びに戻し、そう言う', async () => {
    組む(
      [],
      vi.fn(async () => {
        throw new Error('書けない');
      }),
    );
    const 見積 = (await screen.findByLabelText('見積 のエージェント')) as HTMLInputElement;
    await fireEvent.click(見積);
    expect(await screen.findByText(ja['room.seats.failed'])).toBeTruthy();
    expect(見積.checked).toBe(false);
  });
});
