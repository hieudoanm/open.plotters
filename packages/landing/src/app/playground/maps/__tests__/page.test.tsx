import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/Playground', () => ({
  default: ({ scope }: { scope: string }) => (
    <div data-testid="playground" data-scope={scope} />
  ),
}));

import MapsPlaygroundPage, { metadata } from '../page';

describe('MapsPlaygroundPage', () => {
  it('renders the maps-scope playground', () => {
    render(<MapsPlaygroundPage />);
    expect(screen.getByTestId('playground')).toHaveAttribute(
      'data-scope',
      'maps'
    );
    expect(
      screen.getByRole('heading', { name: 'Map charts.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Maps playground');
    expect(metadata.alternates?.canonical).toBe('/playground/maps/');
  });
});
