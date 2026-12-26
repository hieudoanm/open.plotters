import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/KindGallery', () => ({
  default: ({ scope }: { scope: string }) => (
    <div data-testid="kind-gallery" data-scope={scope} />
  ),
}));

import ChartsGalleryPage, { metadata } from '../page';

describe('ChartsGalleryPage', () => {
  it('renders the basic-scope kind gallery', () => {
    render(<ChartsGalleryPage />);
    expect(screen.getByTestId('kind-gallery')).toHaveAttribute(
      'data-scope',
      'basic'
    );
    expect(
      screen.getByRole('heading', { name: 'Statistical charts.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Charts gallery');
    expect(metadata.alternates?.canonical).toBe('/gallery/charts/');
  });
});
