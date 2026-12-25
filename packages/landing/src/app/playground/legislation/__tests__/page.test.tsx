import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/Playground', () => ({
  default: ({ scope }: { scope: string }) => (
    <div data-testid="playground" data-scope={scope} />
  ),
}));

import LegislationPlaygroundPage, { metadata } from '../page';

describe('LegislationPlaygroundPage', () => {
  it('renders the assembly-scope playground', () => {
    render(<LegislationPlaygroundPage />);
    expect(screen.getByTestId('playground')).toHaveAttribute(
      'data-scope',
      'assembly'
    );
    expect(
      screen.getByRole('heading', { name: 'Legislative chamber layouts.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Legislation playground');
    expect(metadata.alternates?.canonical).toBe('/playground/legislation/');
  });
});
