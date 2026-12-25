import { describe, expect, it } from 'vitest';
import manifest from '../manifest';

describe('manifest', () => {
  it('describes the installable app under the base path', () => {
    const m = manifest();
    expect(m.name).toContain('open.plotters');
    expect(m.start_url).toBe('/open.plotters/');
    expect(m.scope).toBe('/open.plotters/');
    expect(m.display).toBe('standalone');
    expect(m.icons?.length).toBeGreaterThanOrEqual(4);
  });
});
