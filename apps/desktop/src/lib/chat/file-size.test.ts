import { describe, expect, it } from 'vitest';
import { 大きさの字 } from './file-size';

describe('大きさの字', () => {
  it('バイト・KB・MB で出す', () => {
    expect(大きさの字(512)).toBe('512 B');
    expect(大きさの字(1025)).toBe('2 KB');
    expect(大きさの字(3.4 * 1024 * 1024)).toBe('3.4 MB');
  });
});
