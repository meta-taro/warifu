import { describe, expect, it } from 'vitest';

import { 大きさを言う } from './size';

describe('大きさを言う', () => {
  it('B・KB・MB で言う', () => {
    expect(大きさを言う(512)).toBe('512 B');
    expect(大きさを言う(200 * 1024)).toBe('200 KB');
    expect(大きさを言う(Math.round(2.5 * 1024 * 1024))).toBe('2.5 MB');
  });
});
