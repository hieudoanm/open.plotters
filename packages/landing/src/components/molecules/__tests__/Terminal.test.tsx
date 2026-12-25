import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Terminal from '../Terminal';

describe('Terminal', () => {
  it('renders plain lines without a prompt', () => {
    const { container } = render(
      <Terminal lines={['hello world', 'second line']} />
    );
    expect(screen.getByText('hello world')).toBeInTheDocument();
    expect(container.querySelectorAll('pre')).toHaveLength(2);
    expect(container.querySelector('pre')).not.toHaveAttribute('data-prefix');
  });

  it('extracts a shell prompt into data-prefix', () => {
    const { container } = render(
      <Terminal lines={['$ cargo test', '> output']} />
    );
    const pres = container.querySelectorAll('pre');
    expect(pres[0]).toHaveAttribute('data-prefix', '$');
    expect(pres[1]).toHaveAttribute('data-prefix', '>');
  });

  it('syntax-highlights urls, flags, strings, keys, env vars and errors', () => {
    const { container } = render(
      <Terminal
        lines={[
          '$ curl https://example.com --flag "a string"',
          '"key": value, ERROR: failed',
          'PORT=3000 HOST=localhost:3000 { } ; | \\',
        ]}
      />
    );
    const classes = Array.from(container.querySelectorAll('span')).map(
      (el) => el.className
    );
    expect(classes.some((c) => c.includes('cyan-300'))).toBe(true); // url
    expect(classes.some((c) => c.includes('amber-400'))).toBe(true); // flag
    expect(classes.some((c) => c.includes('green-300'))).toBe(true); // string
    expect(classes.some((c) => c.includes('violet-300'))).toBe(true); // key/env
    expect(classes.some((c) => c.includes('red-400'))).toBe(true); // error
    expect(classes.some((c) => c.includes('sky-300'))).toBe(true); // cmd
    expect(classes.some((c) => c.includes('base-content/50'))).toBe(true); // dim
  });

  it('accepts a className', () => {
    const { container } = render(<Terminal lines={['x']} className="extra" />);
    expect(container.firstChild).toHaveClass('mockup-code', 'extra');
  });
});
