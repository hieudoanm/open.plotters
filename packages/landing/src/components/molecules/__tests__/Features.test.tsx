import { render, screen } from '@testing-library/react';
import { PiChartLineUp } from 'react-icons/pi';
import { describe, expect, it } from 'vitest';
import Features from '../Features';

describe('Features', () => {
  it('renders the heading and feature cards', () => {
    render(
      <Features
        title="Why charts"
        description="Because data."
        features={[
          { icon: PiChartLineUp, title: 'Fast', body: 'Rust fast.' },
          { icon: PiChartLineUp, title: 'Small', body: 'Tiny output.' },
        ]}
      />
    );
    expect(
      screen.getByRole('heading', { name: 'Why charts' })
    ).toBeInTheDocument();
    expect(screen.getByText('Because data.')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Fast' })).toBeInTheDocument();
    expect(screen.getByText('Tiny output.')).toBeInTheDocument();
  });
});
