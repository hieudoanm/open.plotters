import { describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => ({
  init: vi.fn(),
  chartTypes: vi.fn(),
  exampleChart: vi.fn(),
  render: vi.fn(),
  renderDiagnostic: vi.fn(),
}));

vi.mock('@open.plotters/wasm', () => ({
  default: mocks.init,
  chart_types: mocks.chartTypes,
  example_chart: mocks.exampleChart,
  render: mocks.render,
  render_diagnostic: mocks.renderDiagnostic,
}));

import {
  chartTypeList,
  ensureWasm,
  errorMessage,
  exampleSpec,
  renderExample,
  renderSpec,
} from '../wasm';

describe('ensureWasm', () => {
  it('calls init once and caches the promise', async () => {
    mocks.init.mockResolvedValue(undefined);
    const first = ensureWasm();
    const second = ensureWasm();
    expect(first).toBe(second);
    await first;
    expect(mocks.init).toHaveBeenCalledTimes(1);
  });
});

describe('chartTypeList', () => {
  it('parses the JSON list', () => {
    mocks.chartTypes.mockReturnValue(
      JSON.stringify([
        { kind: 'line', title: 'Line', description: '', data: '', basic: true },
      ])
    );
    expect(chartTypeList()).toHaveLength(1);
    expect(chartTypeList()[0].kind).toBe('line');
  });

  it('returns [] for null and invalid JSON', () => {
    mocks.chartTypes.mockReturnValue(null);
    expect(chartTypeList()).toEqual([]);
    mocks.chartTypes.mockReturnValue('{not json');
    expect(chartTypeList()).toEqual([]);
  });
});

describe('exampleSpec', () => {
  it('parses a spec object', () => {
    mocks.exampleChart.mockReturnValue(
      JSON.stringify({ type: 'line', series: [] })
    );
    expect(exampleSpec('line')).toEqual({ type: 'line', series: [] });
  });

  it('returns null for missing or invalid examples', () => {
    mocks.exampleChart.mockReturnValue(null);
    expect(exampleSpec('nope')).toBeNull();
    mocks.exampleChart.mockReturnValue('oops');
    expect(exampleSpec('line')).toBeNull();
  });
});

describe('renderSpec', () => {
  it('returns the parsed diagnostic', () => {
    mocks.renderDiagnostic.mockReturnValue(
      JSON.stringify({
        ok: true,
        output: { kind: 'line', width: 1, height: 1, svg: '<svg/>' },
      })
    );
    const result = renderSpec('{}');
    expect(result.ok).toBe(true);
    expect(result.output?.svg).toBe('<svg/>');
  });

  it('returns an error diagnostic for invalid JSON output', () => {
    mocks.renderDiagnostic.mockReturnValue('not-json');
    const result = renderSpec('{}');
    expect(result.ok).toBe(false);
    expect(result.error).toContain('invalid JSON');
  });
});

describe('renderExample', () => {
  it('renders an example spec end to end', () => {
    mocks.exampleChart.mockReturnValue(JSON.stringify({ type: 'line' }));
    mocks.render.mockReturnValue(
      JSON.stringify({ kind: 'line', width: 2, height: 2, svg: '<svg/>' })
    );
    expect(renderExample('line')?.svg).toBe('<svg/>');
    expect(mocks.render).toHaveBeenCalledWith(JSON.stringify({ type: 'line' }));
  });

  it('returns null when the example is missing', () => {
    mocks.exampleChart.mockReturnValue(null);
    expect(renderExample('missing')).toBeNull();
    expect(mocks.render).not.toHaveBeenCalled();
  });

  it('returns null when render output is invalid', () => {
    mocks.exampleChart.mockReturnValue(JSON.stringify({ type: 'line' }));
    mocks.render.mockReturnValue('bad');
    expect(renderExample('line')).toBeNull();
  });
});

describe('errorMessage', () => {
  it('formats Errors and other values', () => {
    expect(errorMessage(new Error('boom'))).toBe('boom');
    expect(errorMessage('plain')).toBe('plain');
    expect(errorMessage(42)).toBe('42');
  });
});
