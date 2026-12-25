import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const wasm = vi.hoisted(() => ({
  init: vi.fn(),
  chart_types: vi.fn(),
  example_chart: vi.fn(),
  render_diagnostic: vi.fn(),
}));

vi.mock('@open.plotters/wasm', () => ({
  default: wasm.init,
  chart_types: wasm.chart_types,
  example_chart: wasm.example_chart,
  render_diagnostic: wasm.render_diagnostic,
}));

import Playground from '../Playground';

const TYPES = [
  {
    kind: 'line',
    title: 'Line',
    description: 'A line.',
    data: 'series',
    basic: true,
  },
  {
    kind: 'hemicycle',
    title: 'Hemicycle',
    description: 'Seats.',
    data: 'parties',
    basic: false,
  },
  {
    kind: 'opposing_benches',
    title: 'Opposing benches',
    description: 'Benches.',
    data: 'parties',
    basic: false,
  },
];

const LINE_EXAMPLE = JSON.stringify({
  type: 'line',
  series: [{ points: [] }],
});
const HEMICYCLE_EXAMPLE = JSON.stringify({ type: 'hemicycle', parties: [] });
const BENCHES_EXAMPLE = JSON.stringify({
  type: 'opposing_benches',
  parties: [],
});
const OK = JSON.stringify({
  ok: true,
  output: {
    kind: 'line',
    width: 100,
    height: 80,
    svg: '<svg data-testid="chart"><path/></svg>',
  },
});

describe('Playground', () => {
  beforeEach(() => {
    wasm.init.mockReset().mockResolvedValue(undefined);
    wasm.chart_types.mockReset().mockReturnValue(JSON.stringify(TYPES));
    wasm.example_chart.mockReset().mockReturnValue(LINE_EXAMPLE);
    wasm.render_diagnostic.mockReset().mockReturnValue(OK);
  });

  it('loads wasm, shows chart tabs and renders the first basic example', async () => {
    render(<Playground scope="basic" />);
    const tab = await screen.findByRole('tab', { name: 'Line' });
    expect(
      screen.getByRole('tablist', { name: 'Chart types' })
    ).toContainElement(tab);
    expect(tab).toHaveAttribute('aria-selected', 'true');
    expect(screen.queryByRole('tab', { name: 'Hemicycle' })).toBeNull();
    await waitFor(() =>
      expect(wasm.render_diagnostic).toHaveBeenCalledWith(LINE_EXAMPLE)
    );
    await waitFor(() => expect(document.querySelector('svg')).not.toBeNull());
    expect(screen.queryByRole('textbox')).toBeNull();
    expect(screen.queryByText(/Chart spec/)).toBeNull();
  });

  it('switches tabs and renders that kind with built-in mock data', async () => {
    wasm.example_chart.mockImplementation((kind: string) =>
      kind === 'opposing_benches' ? BENCHES_EXAMPLE : HEMICYCLE_EXAMPLE
    );
    render(<Playground scope="assembly" />);
    expect(
      await screen.findByRole('tab', { name: 'Hemicycle' })
    ).toHaveAttribute('aria-selected', 'true');
    const benchesTab = screen.getByRole('tab', { name: 'Opposing benches' });
    fireEvent.click(benchesTab);
    expect(benchesTab).toHaveAttribute('aria-selected', 'true');
    await waitFor(() =>
      expect(wasm.render_diagnostic).toHaveBeenLastCalledWith(BENCHES_EXAMPLE)
    );
  });

  it('shows render errors from diagnostics', async () => {
    wasm.render_diagnostic.mockReturnValue(
      JSON.stringify({ ok: false, error: 'bad spec' })
    );
    render(<Playground scope="basic" />);
    await screen.findByRole('tab', { name: 'Line' });
    expect(await screen.findByText('bad spec')).toBeInTheDocument();
  });

  it('shows an error when the renderer throws', async () => {
    wasm.render_diagnostic.mockImplementation(() => {
      throw new Error('wasm exploded');
    });
    render(<Playground scope="basic" />);
    await screen.findByRole('tab', { name: 'Line' });
    expect(await screen.findByText(/wasm exploded/)).toBeInTheDocument();
  });

  it('shows an error when no built-in example exists', async () => {
    wasm.example_chart.mockReturnValue(null);
    render(<Playground scope="basic" />);
    await screen.findByRole('tab', { name: 'Line' });
    expect(
      await screen.findByText('No built-in example exists for line.')
    ).toBeInTheDocument();
  });

  it('reports wasm load failure', async () => {
    wasm.chart_types.mockImplementation(() => {
      throw new Error('no wasm');
    });
    render(<Playground scope="basic" />);
    expect(await screen.findByText(/no wasm/)).toBeInTheDocument();
  });

  it('assembly scope lists only assembly kinds', async () => {
    render(<Playground scope="assembly" />);
    expect(await screen.findByText('Hemicycle')).toBeInTheDocument();
    expect(screen.getByText('Opposing benches')).toBeInTheDocument();
    expect(screen.queryByText('Line')).not.toBeInTheDocument();
  });

  it('basic scope hides non-basic kinds', async () => {
    render(<Playground scope="basic" />);
    await screen.findByText('Line');
    expect(screen.queryByText('Hemicycle')).not.toBeInTheDocument();
    expect(screen.queryByText('Opposing benches')).not.toBeInTheDocument();
  });

  it('assembly scope excludes map kinds', async () => {
    wasm.chart_types.mockReturnValue(
      JSON.stringify([
        ...TYPES,
        {
          kind: 'map',
          title: 'Map',
          description: 'Geo.',
          data: 'regions',
          basic: false,
        },
      ])
    );
    render(<Playground scope="assembly" />);
    expect(await screen.findByText('Hemicycle')).toBeInTheDocument();
    expect(screen.queryByText('Map')).not.toBeInTheDocument();
  });

  it('maps scope shows an empty state when no map kind exists', async () => {
    render(<Playground scope="maps" />);
    expect(
      await screen.findByText(/No map charts in this build/)
    ).toBeInTheDocument();
  });

  it('maps scope picks up map kinds automatically', async () => {
    wasm.chart_types.mockReturnValue(
      JSON.stringify([
        ...TYPES,
        {
          kind: 'map',
          title: 'Map',
          description: 'Geo.',
          data: 'regions',
          basic: false,
        },
      ])
    );
    wasm.example_chart.mockImplementation((kind: string) =>
      kind === 'map' ? JSON.stringify({ type: 'map' }) : LINE_EXAMPLE
    );
    render(<Playground scope="maps" />);
    expect(await screen.findByText('Map')).toBeInTheDocument();
    expect(screen.queryByText(/No map charts/)).not.toBeInTheDocument();
  });
});
