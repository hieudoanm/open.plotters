import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/KindGallery', () => ({
  default: ({ scope }: { scope: string }) => (
    <div data-testid="kind-gallery" data-scope={scope} />
  ),
}));

import LegislationGalleryPage, { metadata } from '../page';

describe('LegislationGalleryPage', () => {
  it('renders the assembly-scope kind gallery', () => {
    render(<LegislationGalleryPage />);
    expect(screen.getByTestId('kind-gallery')).toHaveAttribute(
      'data-scope',
      'assembly'
    );
    expect(
      screen.getByRole('heading', { name: 'Assembly layouts.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Legislation gallery');
    expect(metadata.alternates?.canonical).toBe('/gallery/legislation/');
  });
});
