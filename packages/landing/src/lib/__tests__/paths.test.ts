import { describe, expect, it } from 'vitest';
import { BASE } from '../paths';

describe('BASE', () => {
  it('is a string path prefix', () => {
    expect(typeof BASE).toBe('string');
    expect(BASE.startsWith('/') || BASE === '').toBe(true);
  });
});
