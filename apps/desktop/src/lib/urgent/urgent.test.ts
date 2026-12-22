import { describe, expect, it } from 'vitest';
import { 期限の時刻, 残りの分 } from './urgent';

describe('急ぎの残り', () => {
  it('残りは分で切り上げ、過ぎたら null', () => {
    const 期限 = 1_800_000_000;
    expect(残りの分(期限, (期限 - 9 * 60) * 1000)).toBe(9);
    expect(残りの分(期限, (期限 - 61) * 1000)).toBe(2);
    expect(残りの分(期限, (期限 - 1) * 1000)).toBe(1);
    expect(残りの分(期限, 期限 * 1000)).toBeNull();
  });

  it('期限の時刻は HH:MM', () => {
    const 期限 = new Date(2026, 11, 22, 16, 40).getTime() / 1000;
    expect(期限の時刻(期限)).toBe('16:40');
  });
});
