'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

interface ChartTypeInfo {
  kind: string;
  title: string;
  description: string;
  data: string;
  basic: boolean;
}

interface RenderOutput {
  kind: string;
  width: number;
  height: number;
  svg: string;
}

interface Diagnostic {
  ok: boolean;
  output?: RenderOutput;
  error?: string;
}

interface MapVariant {
  id: string;
  label: string;
  file: string;
  width: number;
  height: number;
}

interface MapCatalogEntry {
  code: string;
  name: string;
  region: string;
  group?: string | null;
  file?: string | null;
  width: number;
  height: number;
  variants: MapVariant[];
}

interface MapRegionInfo {
  id: string;
  label: string;
}

interface WasmModule {
  default: () => Promise<unknown>;
  chart_types: () => string;
  example_chart: (kind: string) => string | null;
  render_diagnostic: (specJson: string) => string;
  map_catalog: () => string;
  map_regions: (code: string, variant: string) => string | null;
  example_map: (code: string, variant: string) => string | null;
}

export type PlaygroundScope = 'basic' | 'assembly' | 'maps';

const EMPTY_SCOPE_MESSAGE: Record<PlaygroundScope, string> = {
  basic: 'No basic charts in this build.',
  assembly: 'No assembly charts in this build.',
  maps: 'No map charts in this build.',
};

const inScope = (info: ChartTypeInfo, scope: PlaygroundScope): boolean => {
  if (scope === 'basic') return info.basic;
  if (scope === 'assembly') {
    return info.kind === 'hemicycle' || info.kind === 'opposing_benches';
  }
  return info.kind === 'map';
};

const loadWasm = async (): Promise<WasmModule> => {
  const mod = (await import('@open.plotters/wasm')) as unknown as WasmModule;
  await mod.default();
  return mod;
};

const defaultMapVariant = (entry: MapCatalogEntry): string => {
  if (entry.file) return 'outline';
  return entry.variants[0]?.id ?? '';
};

const parseMapRegions = (raw: string | null): MapRegionInfo[] => {
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw) as MapRegionInfo[];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
};

interface PlaygroundProps {
  scope: PlaygroundScope;
}

const Playground: React.FC<PlaygroundProps> = ({ scope }) => {
  const [types, setTypes] = useState<ChartTypeInfo[]>([]);
  const [mapEntries, setMapEntries] = useState<MapCatalogEntry[]>([]);
  const [kind, setKind] = useState('line');
  const [mapCode, setMapCode] = useState('world');
  const [mapVariant, setMapVariant] = useState('outline');
  const [mapRegions, setMapRegions] = useState<MapRegionInfo[]>([]);
  const [svg, setSvg] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);
  const wasmRef = useRef<WasmModule | null>(null);

  const visible = useMemo(
    () => types.filter((t) => inScope(t, scope)),
    [types, scope]
  );

  const selectedMap = useMemo(
    () => mapEntries.find((entry) => entry.code === mapCode),
    [mapEntries, mapCode]
  );

  const mapGroups = useMemo(() => {
    const groups = new Map<string, MapCatalogEntry[]>();
    for (const entry of mapEntries) {
      const label =
        entry.region === 'World' ? 'World and continents' : entry.region;
      groups.set(label, [...(groups.get(label) ?? []), entry]);
    }
    return Array.from(groups.entries());
  }, [mapEntries]);

  const renderSpec = useCallback((specJson: string) => {
    const wasm = wasmRef.current;
    if (!wasm) return;
    try {
      const result = JSON.parse(wasm.render_diagnostic(specJson)) as Diagnostic;
      if (result.ok && result.output) {
        setSvg(result.output.svg);
        setError('');
      } else {
        setSvg('');
        setError(result.error ?? 'render failed');
      }
    } catch (e) {
      setSvg('');
      setError(e instanceof Error ? e.message : 'render failed');
    }
  }, []);

  const selectChartKind = useCallback(
    (next: string) => {
      const wasm = wasmRef.current;
      if (!wasm) return;
      setKind(next);
      const example = wasm.example_chart(next);
      if (example) {
        renderSpec(example);
      } else {
        setSvg('');
        setError(`No built-in example exists for ${next}.`);
      }
    },
    [renderSpec]
  );

  const renderMap = useCallback(
    (code: string, variant: string) => {
      const wasm = wasmRef.current;
      if (!wasm) return;
      setMapRegions(parseMapRegions(wasm.map_regions(code, variant)));
      const example = wasm.example_map(code, variant);
      if (example) {
        renderSpec(example);
      } else {
        setSvg('');
        setError(`No built-in example exists for map ${code}.`);
      }
    },
    [renderSpec]
  );

  const selectMap = useCallback(
    (code: string) => {
      const entry = mapEntries.find((item) => item.code === code);
      const variant = entry ? defaultMapVariant(entry) : '';
      setMapCode(code);
      setMapVariant(variant);
      renderMap(code, variant);
    },
    [mapEntries, renderMap]
  );

  const selectVariant = useCallback(
    (variant: string) => {
      setMapVariant(variant);
      renderMap(mapCode, variant);
    },
    [mapCode, renderMap]
  );

  useEffect(() => {
    let cancelled = false;
    loadWasm()
      .then((wasm) => {
        if (cancelled) return;
        wasmRef.current = wasm;
        const list = JSON.parse(wasm.chart_types()) as ChartTypeInfo[];
        setTypes(list);
        setLoading(false);
        if (scope === 'maps') {
          const catalog = JSON.parse(wasm.map_catalog()) as MapCatalogEntry[];
          setMapEntries(catalog);
          setKind('map');
          const first =
            catalog.find((entry) => entry.code === 'world') ?? catalog[0];
          if (!first) {
            setSvg('');
            setError('The embedded map catalog is empty.');
            return;
          }
          const variant = defaultMapVariant(first);
          setMapCode(first.code);
          setMapVariant(variant);
          renderMap(first.code, variant);
          return;
        }
        const first =
          list.find((t) => inScope(t, scope))?.kind ?? list[0]?.kind ?? 'line';
        selectChartKind(first);
      })
      .catch((e) => {
        if (!cancelled) {
          setError(e instanceof Error ? e.message : 'failed to load wasm');
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [scope, selectChartKind, renderMap]);

  if (!loading && types.length > 0 && visible.length === 0) {
    return (
      <div className="border-base-300 bg-base-200 text-base-content/60 rounded-2xl border p-8 text-center text-sm">
        {EMPTY_SCOPE_MESSAGE[scope]}
      </div>
    );
  }

  return (
    <div className="w-full space-y-5">
      <div
        role="tablist"
        aria-label="Chart types"
        className="tabs tabs-box w-full">
        {visible.map((t) => (
          <button
            key={t.kind}
            type="button"
            role="tab"
            aria-selected={kind === t.kind}
            className={`tab whitespace-nowrap ${
              kind === t.kind ? 'tab-active' : ''
            }`}
            onClick={() => {
              if (scope === 'maps') {
                setKind(t.kind);
                renderMap(mapCode, mapVariant);
              } else {
                selectChartKind(t.kind);
              }
            }}>
            {t.title}
          </button>
        ))}
      </div>
      {scope === 'maps' && visible.length > 0 && (
        <div className="grid gap-3 md:grid-cols-[minmax(0,1fr)_minmax(12rem,auto)]">
          <label className="flex flex-col gap-2">
            <span className="text-base-content/60 text-xs font-semibold tracking-wide uppercase">
              Country or region
            </span>
            <select
              className="select select-bordered w-full rounded-full"
              value={mapCode}
              onChange={(event) => selectMap(event.target.value)}>
              {mapGroups.map(([group, entries]) => (
                <optgroup key={group} label={group}>
                  {entries.map((entry) => (
                    <option key={entry.code} value={entry.code}>
                      {entry.name}
                    </option>
                  ))}
                </optgroup>
              ))}
            </select>
          </label>
          {selectedMap &&
            (selectedMap.file || selectedMap.variants.length > 1) && (
              <label className="flex flex-col gap-2">
                <span className="text-base-content/60 text-xs font-semibold tracking-wide uppercase">
                  Geometry
                </span>
                <select
                  className="select select-bordered w-full rounded-full"
                  value={mapVariant}
                  onChange={(event) => selectVariant(event.target.value)}>
                  {selectedMap.file && <option value="outline">Outline</option>}
                  {selectedMap.variants.map((variant) => (
                    <option key={variant.id} value={variant.id}>
                      {variant.label}
                    </option>
                  ))}
                </select>
              </label>
            )}
        </div>
      )}
      {scope === 'maps' && visible.length > 0 && (
        <div className="-mt-2 space-y-3">
          <p className="text-base-content/60 text-sm">
            Examples use deterministic mock values across region ids exposed by
            the selected atlas geometry.
          </p>
          {mapRegions.length > 0 && (
            <details className="border-base-300 bg-base-100 rounded-xl border p-4">
              <summary className="text-base-content/80 cursor-pointer text-sm font-semibold">
                Inspect {mapRegions.length} region ids
              </summary>
              <div className="mt-3 grid max-h-44 gap-x-4 gap-y-1 overflow-y-auto font-mono text-xs sm:grid-cols-2 lg:grid-cols-3">
                {mapRegions.map((region) => (
                  <span key={region.id} className="text-base-content/70">
                    <span className="text-base-content font-semibold">
                      {region.id}
                    </span>{' '}
                    — {region.label}
                  </span>
                ))}
              </div>
            </details>
          )}
        </div>
      )}
      {loading && <p className="text-base-content/60 text-sm">Loading WASM…</p>}
      {error && (
        <p className="text-error text-sm whitespace-pre-wrap">{error}</p>
      )}
      <div className="border-base-300 bg-base-200 overflow-hidden rounded-2xl border">
        <div
          className="bg-base-100 flex min-h-64 w-full items-center justify-center p-4 [&>svg]:h-auto [&>svg]:w-full"
          // SVG is produced by the local WASM renderer from built-in example
          // specs; it contains no scripts or external runtime resources.
          dangerouslySetInnerHTML={{ __html: svg }}
        />
      </div>
    </div>
  );
};

export default Playground;
