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
    kind: 'parliament',
    title: 'Parliament',
    description: 'Seats.',
    data: 'parties',
    basic: false,
  },
];

const EXAMPLE = JSON.stringify({ type: 'line', series: [{ points: [] }] });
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
    wasm.example_chart.mockReset().mockReturnValue(EXAMPLE);
    wasm.render_diagnostic.mockReset().mockReturnValue(OK);
  });

  it('loads wasm, lists chart types and renders the first basic example', async () => {
    render(<Playground scope="basic" />);
    expect(await screen.findByText('Line')).toBeInTheDocument();
    expect(screen.queryByText('Parliament')).not.toBeInTheDocument();
    await waitFor(() =>
      expect(wasm.render_diagnostic).toHaveBeenCalledWith(
        JSON.stringify(JSON.parse(EXAMPLE), null, 2)
      )
    );
    await waitFor(() => expect(document.querySelector('svg')).not.toBeNull());
  });

  it('switches chart kind and updates the spec', async () => {
    wasm.example_chart.mockImplementation((kind: string) =>
      kind === 'parliament' ? JSON.stringify({ type: 'parliament' }) : EXAMPLE
    );
    render(<Playground scope="assembly" />);
    const tab = await screen.findByRole('button', { name: 'Parliament' });
    fireEvent.click(tab);
    await waitFor(() =>
      expect(
        (screen.getByRole('textbox') as HTMLTextAreaElement).value
      ).toContain('parliament')
    );
  });

  it('shows render errors from diagnostics', async () => {
    wasm.render_diagnostic.mockReturnValue(
      JSON.stringify({ ok: false, error: 'bad spec' })
    );
    render(<Playground scope="basic" />);
    await screen.findByText('Line');
    expect(await screen.findByText('bad spec')).toBeInTheDocument();
  });

  it('shows an error when the spec JSON is invalid for the renderer', async () => {
    wasm.render_diagnostic.mockImplementation(() => {
      throw new Error('wasm exploded');
    });
    render(<Playground scope="basic" />);
    await screen.findByText('Line');
    expect(await screen.findByText(/wasm exploded/)).toBeInTheDocument();
  });

  it('reports wasm load failure', async () => {
    wasm.chart_types.mockImplementation(() => {
      throw new Error('no wasm');
    });
    render(<Playground scope="basic" />);
    expect(await screen.findByText(/no wasm/)).toBeInTheDocument();
  });

  it('re-renders on textarea edit', async () => {
    render(<Playground scope="basic" />);
    const area = await screen.findByRole('textbox');
    await waitFor(() => expect(wasm.render_diagnostic).toHaveBeenCalled());
    wasm.render_diagnostic.mockClear();
    fireEvent.change(area, { target: { value: '{"type":"line"}' } });
    expect(wasm.render_diagnostic).toHaveBeenCalledWith('{"type":"line"}');
  });

  it('assembly scope lists only assembly kinds', async () => {
    render(<Playground scope="assembly" />);
    expect(await screen.findByText('Parliament')).toBeInTheDocument();
    expect(screen.queryByText('Line')).not.toBeInTheDocument();
  });

  it('basic scope hides non-basic kinds', async () => {
    render(<Playground scope="basic" />);
    await screen.findByText('Line');
    expect(screen.queryByText('Parliament')).not.toBeInTheDocument();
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
      ]),
    );
    render(<Playground scope="assembly" />);
    expect(await screen.findByText('Parliament')).toBeInTheDocument();
    expect(screen.queryByText('Map')).not.toBeInTheDocument();
  });

  it('maps scope shows an empty state when no map kind exists', async () => {
    render(<Playground scope="maps" />);
    expect(
      await screen.findByText(/No map charts in this build/),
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
      ]),
    );
    wasm.example_chart.mockImplementation((k: string) =>
      k === 'map' ? JSON.stringify({ type: 'map' }) : EXAMPLE,
    );
    render(<Playground scope="maps" />);
    expect(await screen.findByText('Map')).toBeInTheDocument();
    expect(screen.queryByText(/No map charts/)).not.toBeInTheDocument();
  });
});
