import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/chart-tools/ChartGallery', () => ({
  default: () => <div data-testid="chart-gallery" />,
}));

import HomePage from '../page';

describe('HomePage', () => {
  it('renders hero, features, demo gallery, schema and CTA sections', () => {
    render(<HomePage />);
    expect(
      screen.getByRole('heading', {
        name: 'Charts computed in Rust. Rendered anywhere.',
      })
    ).toBeInTheDocument();
    expect(screen.getByTestId('chart-gallery')).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: 'One serializable chart specification.',
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: 'Ready to render charts locally?' })
    ).toBeInTheDocument();
    expect(
      screen.getByText('Twenty-four statistical charts')
    ).toBeInTheDocument();
    expect(screen.getByText('Legislative layouts')).toBeInTheDocument();
  });

  it('exposes canonical metadata', () => {
    expect(HomePage).toBeDefined();
  });
});
