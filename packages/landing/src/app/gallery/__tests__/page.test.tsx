import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import GalleryPage, { metadata } from '../page';

describe('GalleryPage (hub)', () => {
  it('links to the four gallery sections', () => {
    render(<GalleryPage />);
    expect(screen.getByRole('heading', { name: 'Chart gallery.' }));
    expect(screen.getByRole('link', { name: /Charts/ })).toHaveAttribute(
      'href',
      '/gallery/charts'
    );
    expect(screen.getByRole('link', { name: /Legislation/ })).toHaveAttribute(
      'href',
      '/gallery/legislation'
    );
    expect(screen.getByRole('link', { name: /Football/ })).toHaveAttribute(
      'href',
      '/gallery/football'
    );
    expect(screen.getByRole('link', { name: /Maps/ })).toHaveAttribute(
      'href',
      '/gallery/maps'
    );
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Gallery');
    expect(metadata.alternates?.canonical).toBe('/gallery/');
  });
});
