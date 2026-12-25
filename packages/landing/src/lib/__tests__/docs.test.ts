import { describe, expect, it, vi } from 'vitest';
import { getDocPages } from '../docs';
import { DOC_SECTIONS, sectionLabel } from '../sections';

describe('getDocPages', () => {
  const pages = getDocPages();

  it('includes the docs index page with an empty slug', () => {
    const index = pages.find((p) => p.slug === '');
    expect(index).toBeDefined();
    expect(index?.title).toContain('OpenPlotters');
  });

  it('produces slugs without the .md extension', () => {
    const slugs = pages.map((p) => p.slug);
    expect(slugs).toContain('getting-started/quickstart');
    expect(slugs).toContain('concepts/chart-spec');
    expect(slugs).toContain('guides/chart-types');
    expect(slugs.every((s) => !s.endsWith('.md'))).toBe(true);
  });

  it('renders markdown to html with heading ids and a toc', () => {
    const page = pages.find((p) => p.slug === 'getting-started/quickstart');
    expect(page).toBeDefined();
    expect(page?.html).toContain('<h1 id=');
    expect(page?.toc.length).toBeGreaterThan(0);
    expect(page?.toc[0].level).toBeGreaterThanOrEqual(2);
  });

  it('strips tags for the plain-text search index', () => {
    const page = pages.find((p) => p.slug === '');
    expect(page?.text).not.toContain('<');
    expect(page?.text.length).toBeGreaterThan(0);
  });

  it('points links escaping the docs tree at the repo blob', () => {
    const page = pages.find((p) => p.slug === 'guides/wasm-api');
    expect(page?.html).toContain(
      'https://github.com/hieudoanm/open.plotters/blob/master/crates/plotters-wasm/README'
    );
  });

  it('rewrites relative .md links to docs routes', () => {
    const page = pages.find((p) => p.slug === 'getting-started/quickstart');
    expect(page?.html).toContain('/docs/concepts/chart-spec/');
    expect(page?.html).toContain('/docs/guides/chart-types/');
  });

  it('decodes entities in TOC text and heading anchors', () => {
    const page = pages.find((p) => p.slug === 'guides/python-api');
    const heading = page?.toc.find((item) =>
      item.text.startsWith('render(spec:')
    );
    expect(heading?.text).toBe('render(spec: dict | str) -> dict');
    expect(heading?.id).not.toContain('gt');
  });

  it('prefixes root-relative links with the Pages base path in production', async () => {
    vi.stubEnv('NODE_ENV', 'production');
    vi.resetModules();
    try {
      const { getDocPages: getProductionDocPages } = await import('../docs');
      const unprefixed = getProductionDocPages().flatMap((page) =>
        (page.html.match(/href="\/(?!open\.plotters\/)[^"]*"/g) ?? []).map(
          (href) => `${page.slug}: ${href}`
        )
      );
      expect(unprefixed).toEqual([]);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it('sorts pages by file path', () => {
    const slugs = pages.map((p) => p.slug);
    expect(slugs).toEqual([...slugs].sort());
  });
});

describe('DOC_SECTIONS', () => {
  it('covers the top-level doc directories', () => {
    const ids = DOC_SECTIONS.map((s) => s.id);
    expect(ids).toEqual(['getting-started', 'concepts', 'guides']);
  });

  it('labels known sections and falls back to the id', () => {
    expect(sectionLabel('guides')).toBe('Guides');
    expect(sectionLabel('unknown')).toBe('unknown');
  });
});
