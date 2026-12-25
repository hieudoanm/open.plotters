import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const wasm = vi.hoisted(() => ({
  init: vi.fn(),
  chart_types: vi.fn(),
  example_chart: vi.fn(),
  render_diagnostic: vi.fn(),
  map_catalog: vi.fn(),
  map_regions: vi.fn(),
  example_map: vi.fn(),
}));

vi.mock('@open.plotters/wasm', () => ({
  default: wasm.init,
  chart_types: wasm.chart_types,
  example_chart: wasm.example_chart,
  render_diagnostic: wasm.render_diagnostic,
  map_catalog: wasm.map_catalog,
  map_regions: wasm.map_regions,
  example_map: wasm.example_map,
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
const MAP_CATALOG = [
  {
    code: 'world',
    name: 'World',
    region: 'World',
    group: null,
    file: 'world/world.svg',
    width: 1000,
    height: 500,
    variants: [],
  },
  {
    code: 'can',
    name: 'Canada',
    region: 'Americas',
    group: 'North America',
    file: 'americas/north-america/can.svg',
    width: 792,
    height: 1030,
    variants: [
      {
        id: 'hexagon',
        label: 'Hexagon',
        file: 'hexagon/americas/can.svg',
        width: 300,
        height: 300,
      },
    ],
  },
  {
    code: 'usa',
    name: 'United States',
    region: 'Americas',
    group: 'North America',
    file: 'americas/north-america/usa.svg',
    width: 964,
    height: 583,
    variants: [
      {
        id: 'hexagon',
        label: 'Hexagon',
        file: 'hexagon/americas/usa.svg',
        width: 364,
        height: 198,
      },
    ],
  },
  {
    code: 'mco',
    name: 'Monaco',
    region: 'Europe',
    group: 'Western Europe',
    file: null,
    width: 0,
    height: 0,
    variants: [
      {
        id: 'hexagon',
        label: 'Hexagon',
        file: 'hexagon/europe/mco.svg',
        width: 79,
        height: 88,
      },
    ],
  },
];
const MAP_EXAMPLE = JSON.stringify({ type: 'map', map: { code: 'world' } });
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
    wasm.map_catalog.mockReset().mockReturnValue(JSON.stringify([]));
    wasm.map_regions
      .mockReset()
      .mockReturnValue(JSON.stringify([{ id: 'CA-ON', label: 'Ontario' }]));
    wasm.example_map.mockReset().mockReturnValue(MAP_EXAMPLE);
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

  it('maps scope renders country examples and switches geometry', async () => {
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
    wasm.map_catalog.mockReturnValue(JSON.stringify(MAP_CATALOG));
    wasm.example_map.mockImplementation((code: string) =>
      JSON.stringify({ type: 'map', map: { code } })
    );
    render(<Playground scope="maps" />);
    expect(await screen.findByRole('tab', { name: 'Map' })).toBeInTheDocument();
    expect(screen.queryByText(/No map charts/)).not.toBeInTheDocument();
    await waitFor(() =>
      expect(wasm.example_map).toHaveBeenCalledWith('world', 'outline')
    );
    expect(wasm.map_regions).toHaveBeenCalledWith('world', 'outline');
    expect(await screen.findByText('Inspect 1 region ids')).toBeInTheDocument();
    expect(screen.getByText('CA-ON')).toBeInTheDocument();
    expect(screen.getByText(/Ontario/)).toBeInTheDocument();

    const countrySelect = screen.getByLabelText(/Country or region/i);
    fireEvent.change(countrySelect, { target: { value: 'can' } });
    await waitFor(() =>
      expect(wasm.example_map).toHaveBeenLastCalledWith('can', 'outline')
    );

    const geometrySelect = screen.getByLabelText(/Geometry/i);
    fireEvent.change(geometrySelect, { target: { value: 'hexagon' } });
    await waitFor(() =>
      expect(wasm.example_map).toHaveBeenLastCalledWith('can', 'hexagon')
    );
  });

  it('maps scope defaults variant-only countries to their first variant', async () => {
    wasm.chart_types.mockReturnValue(
      JSON.stringify([
        {
          kind: 'map',
          title: 'Map',
          description: 'Geo.',
          data: 'regions',
          basic: false,
        },
      ])
    );
    wasm.map_catalog.mockReturnValue(JSON.stringify([MAP_CATALOG[3]]));
    wasm.example_map.mockImplementation((code: string, variant: string) =>
      JSON.stringify({ type: 'map', map: { code, variant } })
    );
    render(<Playground scope="maps" />);
    await screen.findByRole('tab', { name: 'Map' });
    await waitFor(() =>
      expect(wasm.example_map).toHaveBeenCalledWith('mco', 'hexagon')
    );
  });
});
