import init, {
  chart_types,
  example_chart,
  example_map,
  map_catalog,
  map_regions,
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

export interface MapVariant {
  id: string;
  label: string;
  file: string;
  width: number;
  height: number;
}

export interface MapCatalogEntry {
  code: string;
  name: string;
  region: string;
  group?: string | null;
  file?: string | null;
  width: number;
  height: number;
  variants: MapVariant[];
}

export interface MapRegionInfo {
  id: string;
  label: string;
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

export const mapCatalogList = (): MapCatalogEntry[] =>
  parseWasm<MapCatalogEntry[]>(map_catalog()) ?? [];

export const mapRegionList = (
  code: string,
  variant = ''
): MapRegionInfo[] | null =>
  parseWasm<MapRegionInfo[]>(map_regions(code, variant));

export const exampleMapSpec = (
  code: string,
  variant = ''
): Record<string, unknown> | null =>
  parseWasm<Record<string, unknown>>(example_map(code, variant));

export const renderMapExample = (
  code: string,
  variant = ''
): RenderOutput | null => {
  const spec = exampleMapSpec(code, variant);
  if (!spec) return null;
  return parseWasm<RenderOutput>(render(JSON.stringify(spec)));
};
