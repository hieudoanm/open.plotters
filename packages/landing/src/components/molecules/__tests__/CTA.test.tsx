import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import CTA from '../CTA';

describe('CTA', () => {
  it('renders title, description and both actions', () => {
    render(
      <CTA
        title="Get started"
        description="Do the thing."
        primary={{ label: 'Primary', href: '/start' }}
        secondary={{
          label: 'GitHub',
          href: 'https://github.com/x/y',
          external: true,
        }}
      />
    );
    expect(
      screen.getByRole('heading', { name: 'Get started' })
    ).toBeInTheDocument();
    expect(screen.getByText('Do the thing.')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Primary' })).toHaveAttribute(
      'href',
      '/start'
    );
    const ext = screen.getByRole('link', { name: 'GitHub' });
    expect(ext).toHaveAttribute('target', '_blank');
    expect(ext).toHaveAttribute('rel', 'noreferrer');
  });

  it('renders anchor and internal hash links correctly', () => {
    render(
      <CTA
        title="T"
        description="d"
        primary={{ label: 'Hash', href: '#demo' }}
        secondary={{ label: 'Page', href: '/docs' }}
      />
    );
    expect(screen.getByRole('link', { name: 'Hash' })).toHaveAttribute(
      'href',
      '#demo'
    );
    expect(screen.getByRole('link', { name: 'Page' })).toHaveAttribute(
      'href',
      '/docs'
    );
  });

  it('omits the secondary action when not provided', () => {
    render(
      <CTA title="T" description="d" primary={{ label: 'Only', href: '#' }} />
    );
    expect(screen.getAllByRole('link')).toHaveLength(1);
  });
});
