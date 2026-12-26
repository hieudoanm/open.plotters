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
  example_map: vi.fn(),
  map_catalog: vi.fn(),
  map_regions: vi.fn(),
  render: vi.fn(),
}));

import KindGallery from '../KindGallery';
import { CHART_FAMILIES, chartFamily } from '@/lib/chart-families';

const TYPES = [
  {
    kind: 'line',
    title: 'Line',
    description: 'Trends over time.',
    data: 'series[].points',
    basic: true,
  },
  {
    kind: 'histogram',
    title: 'Histogram',
    description: 'Distribution bins.',
    data: 'series[].values',
    basic: true,
  },
  {
    kind: 'hemicycle',
    title: 'Hemicycle',
    description: 'Semicircular chamber.',
    data: 'parties[]',
    basic: false,
  },
  {
    kind: 'map',
    title: 'Map',
    description: 'Geographic.',
    data: 'map.regions',
    basic: false,
  },
];

const OK = JSON.stringify({
  ok: true,
  output: {
    kind: 'line',
    width: 100,
    height: 80,
    svg: '<svg><path/></svg>',
  },
});

describe('KindGallery', () => {
  beforeEach(() => {
    wasm.init.mockReset().mockResolvedValue(undefined);
    wasm.chart_types.mockReset().mockReturnValue(JSON.stringify(TYPES));
    wasm.example_chart
      .mockReset()
      .mockImplementation((kind: string) => JSON.stringify({ type: kind }));
    wasm.render_diagnostic.mockReset().mockReturnValue(OK);
  });

  it('renders basic-scope cards and excludes assembly and map kinds', async () => {
    render(<KindGallery scope="basic" />);
    expect(await screen.findByText('Line')).toBeInTheDocument();
    expect(screen.getByText('Histogram')).toBeInTheDocument();
    expect(screen.queryByText('Hemicycle')).not.toBeInTheDocument();
    expect(screen.queryByText('Map')).not.toBeInTheDocument();
    expect(screen.getByText(/2 of 2 chart types/)).toBeInTheDocument();
    await waitFor(() => expect(document.querySelector('svg')).not.toBeNull());
  });

  it('renders assembly-scope cards only', async () => {
    render(<KindGallery scope="assembly" />);
    expect(await screen.findByText('Hemicycle')).toBeInTheDocument();
    expect(screen.queryByText('Line')).not.toBeInTheDocument();
    expect(screen.queryByText('Map')).not.toBeInTheDocument();
  });

  it('filters cards by family', async () => {
    render(<KindGallery scope="basic" />);
    await screen.findByText('Line');
    fireEvent.click(screen.getByRole('button', { name: 'Distributions' }));
    expect(screen.queryByText('Line')).not.toBeInTheDocument();
    expect(screen.getByText('Histogram')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'All' }));
    expect(screen.getByText('Line')).toBeInTheDocument();
  });

  it('filters cards by search query', async () => {
    render(<KindGallery scope="basic" />);
    await screen.findByText('Line');
    fireEvent.change(screen.getByLabelText('Search chart types'), {
      target: { value: 'histo' },
    });
    expect(screen.queryByText('Line')).not.toBeInTheDocument();
    expect(screen.getByText('Histogram')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Search chart types'), {
      target: { value: 'zzzz' },
    });
    expect(
      screen.getByText('No chart types match this search.')
    ).toBeInTheDocument();
  });

  it('opens a detail dialog with description and payload, then closes', async () => {
    render(<KindGallery scope="basic" />);
    const card = await screen.findByText('Line');
    fireEvent.click(card);
    expect(
      await screen.findByRole('dialog', { name: 'Line' })
    ).toBeInTheDocument();
    expect(screen.getByText('Trends over time.')).toBeInTheDocument();
    expect(screen.getByText('series[].points')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('reports wasm load failure', async () => {
    wasm.chart_types.mockImplementation(() => {
      throw new Error('no wasm');
    });
    render(<KindGallery scope="basic" />);
    expect(await screen.findByText(/no wasm/)).toBeInTheDocument();
  });
});

describe('chart families', () => {
  it('assigns a family to every kind and never Other for known kinds', () => {
    const all = Object.values(CHART_FAMILIES).flat();
    expect(new Set(all).size).toBe(all.length);
    expect(chartFamily('line')).toBe('XY');
    expect(chartFamily('gantt')).toBe('Timeline & financial');
    expect(chartFamily('nonexistent_kind')).toBe('Other');
  });

  it('covers all 96 statistical kinds plus assemblies and football', () => {
    const statistical = Object.entries(CHART_FAMILIES)
      .filter(([family]) => family !== 'Assembly' && family !== 'Sport')
      .flatMap(([, kinds]) => kinds);
    expect(statistical).toHaveLength(96);
    expect(CHART_FAMILIES.Assembly).toHaveLength(5);
    expect(CHART_FAMILIES.Sport).toEqual(['football']);
    expect(chartFamily('football')).toBe('Sport');
  });
});
