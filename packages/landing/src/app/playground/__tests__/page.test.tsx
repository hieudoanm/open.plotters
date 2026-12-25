import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import PlaygroundPage, { metadata } from '../page';

describe('PlaygroundPage (hub)', () => {
  it('renders links to the three playground sections', () => {
    render(<PlaygroundPage />);
    expect(
      screen.getByRole('heading', { name: 'Chart playground.' })
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: /Charts/ })).toHaveAttribute(
      'href',
      '/playground/charts'
    );
    expect(screen.getByRole('link', { name: /Legislation/ })).toHaveAttribute(
      'href',
      '/playground/legislation'
    );
    expect(screen.getByRole('link', { name: /Maps/ })).toHaveAttribute(
      'href',
      '/playground/maps'
    );
  });

  it('sets page metadata', () => {
    expect(metadata.title).toBe('Playground');
    expect(metadata.alternates?.canonical).toBe('/playground/');
  });
});
