import { describe, expect, it } from 'vitest';
import robots from '../robots';

describe('robots', () => {
  it('allows all agents including AI crawlers and lists the sitemap', () => {
    const r = robots();
    const rules = Array.isArray(r.rules) ? r.rules : [r.rules];
    expect(rules).toHaveLength(2);
    expect(rules[0].userAgent).toBe('*');
    expect(rules[1].userAgent).toContain('GPTBot');
    expect(rules[1].userAgent).toContain('ClaudeBot');
    expect(r.sitemap).toBe(
      'https://hieudoanm.github.io/open.plotters/sitemap.xml'
    );
  });
});
