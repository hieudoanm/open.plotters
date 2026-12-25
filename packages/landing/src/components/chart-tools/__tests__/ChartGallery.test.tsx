import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const wasm = vi.hoisted(() => ({
  ensureWasm: vi.fn(),
  chartTypeList: vi.fn(),
  exampleSpec: vi.fn(),
  renderExample: vi.fn(),
  renderSpec: vi.fn(),
  errorMessage: vi.fn((e: unknown) =>
    e instanceof Error ? e.message : String(e)
  ),
}));

vi.mock('@/lib/wasm', () => wasm);

import ChartGallery from '../ChartGallery';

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

const OUTPUT = {
  kind: 'line',
  width: 100,
  height: 80,
  svg: '<svg><path/></svg>',
};
const SPEC = { type: 'line', series: [] };

describe('ChartGallery', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    wasm.ensureWasm.mockResolvedValue(undefined);
    wasm.chartTypeList.mockReturnValue(TYPES);
    wasm.exampleSpec.mockReturnValue(SPEC);
    wasm.renderExample.mockReturnValue(OUTPUT);
    wasm.renderSpec.mockReturnValue({ ok: true, output: OUTPUT });
  });

  it('loads the engine and renders previews for every type', async () => {
    render(<ChartGallery />);
    expect(
      await screen.findByText('Twelve essential charts')
    ).toBeInTheDocument();
    expect(screen.getByText('Legislative layouts')).toBeInTheDocument();
    expect(wasm.ensureWasm).toHaveBeenCalled();
  });

  it('groups map previews separately from assembly previews', async () => {
    wasm.chartTypeList.mockReturnValue([
      ...TYPES,
      {
        kind: 'map',
        title: 'Map',
        description: 'Geo.',
        data: 'regions',
        basic: false,
      },
    ]);
    render(<ChartGallery />);
    const assemblyHeading = await screen.findByRole('heading', {
      name: 'Legislative layouts',
    });
    const assemblySection = assemblyHeading.parentElement
      ?.parentElement as HTMLElement;
    expect(within(assemblySection).queryByText('Map')).not.toBeInTheDocument();

    const mapHeading = screen.getByRole('heading', { name: 'Geographic maps' });
    const mapSection = mapHeading.parentElement?.parentElement as HTMLElement;
    expect(within(mapSection).getByText('Map')).toBeInTheDocument();
  });

  it('shows a load error when ensureWasm rejects', async () => {
    wasm.ensureWasm.mockRejectedValue(new Error('wasm fetch failed'));
    render(<ChartGallery />);
    expect(await screen.findByText(/wasm fetch failed/)).toBeInTheDocument();
  });

  it('selects a chart type from the button row', async () => {
    render(<ChartGallery />);
    const btn = await screen.findByRole('button', { name: 'Hemicycle' });
    fireEvent.click(btn);
    await waitFor(() =>
      expect(wasm.exampleSpec).toHaveBeenCalledWith('hemicycle')
    );
  });

  it('ignores selection when no example spec exists', async () => {
    wasm.exampleSpec.mockReturnValue(null);
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.click(screen.getAllByRole('button', { name: 'Line' })[0]);
    expect(wasm.renderSpec).not.toHaveBeenCalled();
  });

  it('renders a diagnostic error for bad JSON', async () => {
    wasm.renderSpec.mockReturnValue({ ok: false, error: 'missing series' });
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    const area = screen.getByLabelText('Chart JSON specification');
    fireEvent.change(area, { target: { value: '{bad' } });
    expect(
      (await screen.findAllByText('missing series')).length
    ).toBeGreaterThan(0);
  });

  it('falls back to a generic error when diagnostic has none', async () => {
    wasm.renderSpec.mockReturnValue({ ok: false });
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.change(screen.getByLabelText('Chart JSON specification'), {
      target: { value: 'x' },
    });
    expect(
      (await screen.findAllByText('Unable to render this chart specification.'))
        .length
    ).toBeGreaterThan(0);
  });

  it('copies JSON and SVG via the clipboard', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.assign(navigator, { clipboard: { writeText } });
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.click(screen.getByRole('button', { name: /Copy JSON/ }));
    await waitFor(() => expect(writeText).toHaveBeenCalled());
    fireEvent.click(screen.getByRole('button', { name: /Copy SVG/ }));
    await waitFor(() => expect(writeText).toHaveBeenCalledTimes(2));
  });

  it('handles clipboard failure silently', async () => {
    const writeText = vi.fn().mockRejectedValue(new Error('denied'));
    Object.assign(navigator, { clipboard: { writeText } });
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.click(screen.getByRole('button', { name: /Copy JSON/ }));
    await waitFor(() => expect(writeText).toHaveBeenCalled());
    expect(
      screen.getByRole('button', { name: /Copy JSON/ })
    ).toBeInTheDocument();
  });

  it('applies light and dark themes to a valid draft', async () => {
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.click(screen.getByRole('button', { name: 'Dark' }));
    await waitFor(() =>
      expect(wasm.renderSpec).toHaveBeenCalledWith(
        expect.stringContaining('"theme": "dark"')
      )
    );
    fireEvent.click(screen.getByRole('button', { name: 'Light' }));
    await waitFor(() =>
      expect(wasm.renderSpec).toHaveBeenCalledWith(
        expect.stringContaining('"theme": "light"')
      )
    );
  });

  it('shows an error when changing theme with invalid JSON', async () => {
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.change(screen.getByLabelText('Chart JSON specification'), {
      target: { value: '{broken' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Dark' }));
    expect(
      await screen.findByText('Fix the JSON before changing the theme.')
    ).toBeInTheDocument();
  });

  it('resets the selected spec', async () => {
    render(<ChartGallery />);
    await screen.findByText('Twelve essential charts');
    fireEvent.click(screen.getByRole('button', { name: /Reset/ }));
    await waitFor(() => expect(wasm.exampleSpec).toHaveBeenCalled());
  });
});
