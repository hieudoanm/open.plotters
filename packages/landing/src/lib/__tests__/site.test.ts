import { describe, expect, it } from 'vitest';
import {
  GITHUB_URL,
  OG_IMAGE_URL,
  SITE_DESCRIPTION,
  SITE_NAME,
  SITE_URL,
} from '../site';

describe('site constants', () => {
  it('exposes the canonical site identity', () => {
    expect(SITE_NAME).toBe('open.plotters');
    expect(SITE_URL).toBe('https://hieudoanm.github.io/open.plotters/');
    expect(GITHUB_URL).toBe('https://github.com/hieudoanm/open.plotters');
    expect(SITE_DESCRIPTION).toContain('WebAssembly');
    expect(OG_IMAGE_URL).toBe(`${SITE_URL}og.png`);
  });
});
