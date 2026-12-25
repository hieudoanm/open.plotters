import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import SectionHead from '../SectionHead';

describe('SectionHead', () => {
  it('renders the title and description', () => {
    render(<SectionHead title="Section" description="Details here." />);
    expect(
      screen.getByRole('heading', { name: 'Section' })
    ).toBeInTheDocument();
    expect(screen.getByText('Details here.')).toBeInTheDocument();
  });
});
