import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Hero from '../Hero';

describe('Hero', () => {
  const props = {
    title: 'Big title',
    description: 'A description.',
    primary: { label: 'Go', href: '/go' },
    secondary: { label: 'Ext', href: 'https://example.com', external: true },
    stats: [
      { value: '12', label: 'charts' },
      { value: '2', label: 'hemicycles' },
    ],
  };

  it('renders heading, description, actions and stats', () => {
    render(<Hero {...props} />);
    expect(
      screen.getByRole('heading', { name: 'Big title' })
    ).toBeInTheDocument();
    expect(screen.getByText('A description.')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Go' })).toHaveAttribute(
      'href',
      '/go'
    );
    const ext = screen.getByRole('link', { name: 'Ext' });
    expect(ext).toHaveAttribute('target', '_blank');
    expect(screen.getByText('12')).toBeInTheDocument();
    expect(screen.getByText('hemicycles')).toBeInTheDocument();
  });

  it('renders children and omits secondary when absent', () => {
    render(
      <Hero {...props} secondary={undefined}>
        <div data-testid="preview" />
      </Hero>
    );
    expect(screen.getByTestId('preview')).toBeInTheDocument();
    expect(screen.queryByRole('link', { name: 'Ext' })).not.toBeInTheDocument();
  });

  it('treats hash links as anchors', () => {
    render(<Hero {...props} primary={{ label: 'Demo', href: '#demo' }} />);
    expect(screen.getByRole('link', { name: 'Demo' })).toHaveAttribute(
      'href',
      '#demo'
    );
  });
});
