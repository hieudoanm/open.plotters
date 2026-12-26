import { describe, expect, it } from 'vitest';
import sitemap from '../sitemap';

describe('sitemap', () => {
  it('lists the home, gallery and every docs page', () => {
    const entries = sitemap();
    const urls = entries.map((e) => e.url);
    expect(urls).toContain('https://hieudoanm.github.io/open.plotters/');
    expect(urls).toContain(
      'https://hieudoanm.github.io/open.plotters/gallery/'
    );
    expect(urls).toContain('https://hieudoanm.github.io/open.plotters/docs/');
    expect(urls).toContain(
      'https://hieudoanm.github.io/open.plotters/docs/guides/chart-types/'
    );
    expect(entries[0].priority).toBe(1);
  });
});
