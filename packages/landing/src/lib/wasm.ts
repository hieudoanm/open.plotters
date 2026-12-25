import init, {
  chart_types,
  example_chart,
  render,
  render_diagnostic,
} from '@open.plotters/wasm';

export interface ChartTypeInfo {
  kind: string;
  title: string;
  description: string;
  data: string;
  basic: boolean;
}

export interface RenderOutput {
  kind: string;
  width: number;
  height: number;
  svg: string;
}

export interface RenderDiagnostic {
  ok: boolean;
  output?: RenderOutput;
  error?: string;
}

let wasmReady: Promise<unknown> | null = null;

export const ensureWasm = (): Promise<unknown> => {
  if (!wasmReady) wasmReady = init();
  return wasmReady;
};

export const parseWasm = <T>(raw: unknown): T | null => {
  if (raw === null || raw === undefined) return null;
  try {
    return JSON.parse(raw as string) as T;
  } catch {
    return null;
  }
};

export const chartTypeList = (): ChartTypeInfo[] =>
  parseWasm<ChartTypeInfo[]>(chart_types()) ?? [];

export const exampleSpec = (kind: string): Record<string, unknown> | null =>
  parseWasm<Record<string, unknown>>(example_chart(kind));

export const renderSpec = (specJson: string): RenderDiagnostic => {
  const diagnostic = parseWasm<RenderDiagnostic>(render_diagnostic(specJson));
  return (
    diagnostic ?? {
      ok: false,
      error: 'The WebAssembly renderer returned invalid JSON.',
    }
  );
};

export const renderExample = (kind: string): RenderOutput | null => {
  const spec = exampleSpec(kind);
  if (!spec) return null;
  return parseWasm<RenderOutput>(render(JSON.stringify(spec)));
};

export const errorMessage = (error: unknown): string =>
  error instanceof Error ? error.message : String(error);
