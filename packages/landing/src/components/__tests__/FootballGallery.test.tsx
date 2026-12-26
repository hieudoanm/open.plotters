import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const wasm = vi.hoisted(() => ({
  init: vi.fn(),
  render_diagnostic: vi.fn(),
}));

vi.mock('@open.plotters/wasm', () => ({
  default: wasm.init,
  chart_types: vi.fn(),
  example_chart: vi.fn(),
  render_diagnostic: wasm.render_diagnostic,
  example_map: vi.fn(),
  map_catalog: vi.fn(),
  map_regions: vi.fn(),
  render: vi.fn(),
}));

import FootballGallery from '../FootballGallery';

const OK = JSON.stringify({
  ok: true,
  output: {
    kind: 'football',
    width: 100,
    height: 100,
    svg: '<svg><circle cx="1" cy="1" r="1"/></svg>',
  },
});

describe('FootballGallery', () => {
  beforeEach(() => {
    wasm.init.mockReset().mockResolvedValue(undefined);
    wasm.render_diagnostic.mockReset().mockReturnValue(OK);
  });

  it('renders one-team and two-team formation cards', async () => {
    render(<FootballGallery />);
    await waitFor(() =>
      expect(screen.getByText(/One team — 4-2-3-1/)).toBeInTheDocument()
    );
    expect(screen.getByText(/One team — 3-5-2/)).toBeInTheDocument();
    expect(
      screen.getByText(/Two teams — 4-3-3 vs 4-4-2/)
    ).toBeInTheDocument();
    expect(
      screen.getByText(/Two teams — 5-3-2 vs 4-2-3-1/)
    ).toBeInTheDocument();
  });

  it('renders cards through the wasm renderer', async () => {
    render(<FootballGallery />);
    await waitFor(() =>
      expect(screen.getByText(/One team — 4-2-3-1/)).toBeInTheDocument()
    );
    await waitFor(() => expect(wasm.render_diagnostic).toHaveBeenCalled());
    const spec = JSON.parse(wasm.render_diagnostic.mock.calls[0][0]);
    expect(spec.type).toBe('football');
    expect(spec.football.home.formation).toBeTruthy();
  });

  it('opens a detail modal with the payload contract', async () => {
    render(<FootballGallery />);
    await waitFor(() =>
      expect(screen.getByText(/One team — 4-2-3-1/)).toBeInTheDocument()
    );
    fireEvent.click(screen.getByText(/One team — 4-2-3-1/));
    expect(
      screen.getByRole('dialog', { name: /One team — 4-2-3-1/ })
    ).toBeInTheDocument();
    expect(screen.getByText(/players\?\[11\]/)).toBeInTheDocument();
    fireEvent.click(screen.getByLabelText('Close'));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
});
