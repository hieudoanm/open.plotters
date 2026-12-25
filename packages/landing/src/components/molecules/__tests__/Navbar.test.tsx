import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Navbar, { type NavGroup } from '../Navbar';

const groups: NavGroup[] = [
  {
    label: 'Docs',
    items: [
      { label: 'Install', href: '/docs/install' },
      { label: 'External', href: 'https://example.com' },
    ],
  },
];

const renderNavbar = (overrides = {}) =>
  render(
    <Navbar
      name="open.plotters"
      logoSrc="/logo.svg"
      links={[
        { label: 'Features', href: '/#features' },
        { label: 'Site', href: 'https://example.com' },
      ]}
      groups={groups}
      githubUrl="https://github.com/hieudoanm/open.plotters"
      {...overrides}
    />
  );

describe('Navbar', () => {
  it('renders the brand, links and GitHub button', () => {
    const { container } = renderNavbar();
    expect(screen.getByText('open.plotters')).toBeInTheDocument();
    expect(container.querySelector('img')).toHaveAttribute('src', '/logo.svg');
    expect(screen.getAllByText('Features').length).toBeGreaterThan(0);
    expect(screen.getAllByText('GitHub').length).toBeGreaterThan(0);
  });

  it('toggles a dropdown group open and closed', () => {
    renderNavbar();
    const toggle = screen.getByRole('button', { name: /Docs/ });
    expect(toggle).toHaveAttribute('aria-expanded', 'false');
    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute('aria-expanded', 'true');
    expect(screen.getByText('Install')).toBeInTheDocument();
    fireEvent.click(toggle);
    expect(screen.queryByText('Install')).not.toBeInTheDocument();
  });

  it('renders external links as anchors', () => {
    renderNavbar();
    const external = screen.getAllByText('Site')[0].closest('a');
    expect(external).toHaveAttribute('href', 'https://example.com');
  });

  it('renders without logo or groups', () => {
    render(
      <Navbar
        name="bare"
        links={[{ label: 'Home', href: '/' }]}
        githubUrl="https://github.com/x/y"
      />
    );
    expect(screen.queryByRole('img')).not.toBeInTheDocument();
    expect(screen.getByText('Home')).toBeInTheDocument();
  });
});
