import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const wasm = vi.hoisted(() => ({
  init: vi.fn(),
  map_catalog: vi.fn(),
  map_regions: vi.fn(),
  example_map: vi.fn(),
  render_diagnostic: vi.fn(),
}));

vi.mock('@open.plotters/wasm', () => ({
  default: wasm.init,
  map_catalog: wasm.map_catalog,
  map_regions: wasm.map_regions,
  example_map: wasm.example_map,
  render_diagnostic: wasm.render_diagnostic,
}));

import MapGallery from '../MapGallery';

const outline = (code: string) => ({
  code,
  name: code.toUpperCase(),
  region: 'Europe',
  group: 'Western Europe',
  file: `europe/${code}.svg`,
  width: 100,
  height: 100,
  variants: [],
});

const CATALOG = [
  outline('fra'),
  outline('deu'),
  { ...outline('usa'), region: 'Americas', group: 'North America' },
  { ...outline('world'), name: 'World', region: 'World', group: null },
  {
    code: 'mco',
    name: 'Monaco',
    region: 'Europe',
    group: 'Western Europe',
    file: null,
    width: 0,
    height: 0,
    variants: [],
  },
];

const OK = JSON.stringify({
  ok: true,
  output: {
    kind: 'map',
    width: 100,
    height: 80,
    svg: '<svg><path/></svg>',
  },
});

describe('MapGallery', () => {
  beforeEach(() => {
    wasm.init.mockReset().mockResolvedValue(undefined);
    wasm.map_catalog.mockReset().mockReturnValue(JSON.stringify(CATALOG));
    wasm.map_regions
      .mockReset()
      .mockReturnValue(
        JSON.stringify([{ id: 'FR-IDF', label: 'Ile-de-France' }])
      );
    wasm.example_map
      .mockReset()
      .mockImplementation((code: string) =>
        JSON.stringify({ type: 'map', map: { code, variant: 'outline' } })
      );
    wasm.render_diagnostic.mockReset().mockReturnValue(OK);
  });

  it('renders outline entries as cards and skips variant-only entries', async () => {
    render(<MapGallery />);
    expect(await screen.findByText('FRA')).toBeInTheDocument();
    expect(screen.getByText('DEU')).toBeInTheDocument();
    expect(screen.getByText('USA')).toBeInTheDocument();
    expect(screen.getAllByText('World').length).toBeGreaterThan(0);
    expect(screen.queryByText('Monaco')).not.toBeInTheDocument();
    expect(screen.getByText(/4 of 4 outline maps/)).toBeInTheDocument();
    await waitFor(() => expect(wasm.example_map).toHaveBeenCalled());
    await waitFor(() => expect(document.querySelector('svg')).not.toBeNull());
  });

  it('filters cards by search query across names and codes', async () => {
    render(<MapGallery />);
    await screen.findByText('FRA');
    fireEvent.change(screen.getByLabelText('Search maps'), {
      target: { value: 'fr' },
    });
    expect(screen.getByText('FRA')).toBeInTheDocument();
    expect(screen.queryByText('DEU')).not.toBeInTheDocument();
    expect(screen.getByText(/1 of 4 outline maps/)).toBeInTheDocument();
  });

  it('shows an empty state when nothing matches', async () => {
    render(<MapGallery />);
    await screen.findByText('FRA');
    fireEvent.change(screen.getByLabelText('Search maps'), {
      target: { value: 'zzz' },
    });
    expect(screen.getByText('No maps match this search.')).toBeInTheDocument();
  });

  it('filters cards by region', async () => {
    render(<MapGallery />);
    await screen.findByText('FRA');
    fireEvent.click(screen.getByRole('button', { name: 'Americas' }));
    expect(screen.queryByText('FRA')).not.toBeInTheDocument();
    expect(screen.getByText('USA')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'All' }));
    expect(screen.getByText('FRA')).toBeInTheDocument();
  });

  it('opens a detail dialog with region ids and closes it', async () => {
    render(<MapGallery />);
    const card = await screen.findByText('FRA');
    fireEvent.click(card);
    const dialog = await screen.findByRole('dialog', { name: 'FRA' });
    expect(dialog).toBeInTheDocument();
    expect(screen.getByText('Inspect 1 region ids')).toBeInTheDocument();
    expect(screen.getByText('FR-IDF')).toBeInTheDocument();
    expect(wasm.map_regions).toHaveBeenCalledWith('fra', 'outline');
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('reports wasm load failure', async () => {
    wasm.map_catalog.mockImplementation(() => {
      throw new Error('no wasm');
    });
    render(<MapGallery />);
    expect(await screen.findByText(/no wasm/)).toBeInTheDocument();
  });

  it('tolerates map regions parsing failures in the detail view', async () => {
    wasm.map_regions.mockImplementation(() => {
      throw new Error('bad regions');
    });
    render(<MapGallery />);
    const card = await screen.findByText('FRA');
    fireEvent.click(card);
    expect(
      await screen.findByRole('dialog', { name: 'FRA' })
    ).toBeInTheDocument();
    expect(screen.queryByText(/Inspect/)).not.toBeInTheDocument();
  });
});
