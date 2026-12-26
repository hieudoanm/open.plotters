import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import HomePage from '../page';

describe('HomePage', () => {
  it('renders hero, features and CTA sections', () => {
    render(<HomePage />);
    expect(
      screen.getByRole('heading', {
        name: /Charts computed in Rust/,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: /A chart engine with the logic in one place/,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByText('Seventy-two statistical charts')
    ).toBeInTheDocument();
    expect(screen.getByText('Embedded world atlas')).toBeInTheDocument();
    expect(screen.getByText('Legislative layouts')).toBeInTheDocument();
    expect(screen.getByText('JSON in, SVG out')).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /Ready to render charts locally/ })
    ).toBeInTheDocument();
  });

  it('links the primary actions to the gallery', () => {
    render(<HomePage />);
    const links = screen.getAllByRole('link', { name: 'Browse the gallery' });
    expect(links.length).toBeGreaterThan(0);
    for (const link of links) {
      expect(link).toHaveAttribute('href', '/gallery');
    }
  });
});
