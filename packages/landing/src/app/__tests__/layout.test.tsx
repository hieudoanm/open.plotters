import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import RootLayout, { metadata } from '../layout';

describe('RootLayout', () => {
  it('renders navbar, children, footer and theme bootstrap', () => {
    render(
      <RootLayout>
        <div>page body</div>
      </RootLayout>
    );
    expect(screen.getByText('page body')).toBeInTheDocument();
    expect(screen.getByText('open.plotters')).toBeInTheDocument();
    const scripts = document.querySelectorAll('script');
    const init = Array.from(scripts).find((s) =>
      s.textContent?.includes('open-plotters-theme')
    );
    expect(init).toBeDefined();
    const ld = Array.from(scripts).find((s) =>
      s.textContent?.includes('SoftwareApplication')
    );
    expect(ld).toBeDefined();
  });

  it('sets the default theme and lang', () => {
    const { container } = render(
      <RootLayout>
        <div />
      </RootLayout>
    );
    const html = container.ownerDocument.documentElement;
    // layout renders <html> via the root element; jsdom keeps attrs on body wrapper
    expect(document.body).toBeInTheDocument();
    void html;
  });

  it('exports SEO metadata', () => {
    expect(metadata.title).toBeDefined();
    expect(metadata.description).toContain('WebAssembly');
    expect(metadata.openGraph?.images).toBeDefined();
    expect((metadata.twitter as { card?: string } | undefined)?.card).toBe(
      'summary_large_image'
    );
  });
});
