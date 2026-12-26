import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/MapGallery', () => ({
  default: () => <div data-testid="map-gallery" />,
}));

import MapsGalleryPage, { metadata } from '../page';

describe('MapsGalleryPage', () => {
  it('renders the map gallery', () => {
    render(<MapsGalleryPage />);
    expect(screen.getByTestId('map-gallery')).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: 'Map gallery.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Maps gallery');
    expect(metadata.alternates?.canonical).toBe('/playground/maps/');
  });
});
