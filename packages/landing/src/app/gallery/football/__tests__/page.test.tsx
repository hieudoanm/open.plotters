import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/FootballGallery', () => ({
  default: () => <div data-testid="football-gallery" />,
}));

import FootballGalleryPage, { metadata } from '../page';

describe('FootballGalleryPage', () => {
  it('renders the football gallery', () => {
    render(<FootballGalleryPage />);
    expect(screen.getByTestId('football-gallery')).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: 'Football formations.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Football gallery');
    expect(metadata.alternates?.canonical).toBe('/gallery/football/');
  });
});
