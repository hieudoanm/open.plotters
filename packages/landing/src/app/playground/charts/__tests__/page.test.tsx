import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@/components/Playground', () => ({
  default: ({ scope }: { scope: string }) => (
    <div data-testid="playground" data-scope={scope} />
  ),
}));

import ChartsPlaygroundPage, { metadata } from '../page';

describe('ChartsPlaygroundPage', () => {
  it('renders the basic-scope playground', () => {
    render(<ChartsPlaygroundPage />);
    expect(screen.getByTestId('playground')).toHaveAttribute(
      'data-scope',
      'basic'
    );
    expect(
      screen.getByRole('heading', { name: 'Statistical charts.' })
    ).toBeInTheDocument();
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Charts playground');
    expect(metadata.alternates?.canonical).toBe('/playground/charts/');
  });
});
