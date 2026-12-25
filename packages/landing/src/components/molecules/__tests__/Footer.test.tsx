import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Footer from '../Footer';

describe('Footer', () => {
  it('renders copyright, tagline and footer links', () => {
    render(
      <Footer
        name="open.plotters"
        tagline="Rust charts in WebAssembly"
        githubUrl="https://github.com/hieudoanm/open.plotters"
      />
    );
    expect(screen.getByText(/open\.plotters/)).toBeInTheDocument();
    expect(screen.getByText('Rust charts in WebAssembly')).toBeInTheDocument();
    const github = screen.getByRole('link', { name: /GitHub/ });
    expect(github).toHaveAttribute(
      'href',
      'https://github.com/hieudoanm/open.plotters'
    );
    expect(github).toHaveAttribute('target', '_blank');
    expect(screen.getByRole('link', { name: 'README' })).toHaveAttribute(
      'href',
      'https://github.com/hieudoanm/open.plotters#readme'
    );
  });
});
