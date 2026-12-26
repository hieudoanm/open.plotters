'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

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

interface MapCatalogEntry {
  code: string;
  name: string;
  region: string;
  group?: string | null;
  file?: string | null;
  width: number;
  height: number;
  variants: { id: string; label: string; file: string }[];
}

interface MapRegionInfo {
  id: string;
  label: string;
}

interface WasmModule {
  default: () => Promise<unknown>;
  map_catalog: () => string;
  map_regions: (code: string, variant: string) => string | null;
  example_map: (code: string, variant: string) => string | null;
  render_diagnostic: (specJson: string) => string;
}

const REGION_ORDER = [
  'World',
  'Africa',
  'Americas',
  'Asia',
  'Europe',
  'Oceania',
];

const loadWasm = async (): Promise<WasmModule> => {
  const mod = (await import('@open.plotters/wasm')) as unknown as WasmModule;
  await mod.default();
  return mod;
};

const renderOutline = (
  wasm: WasmModule,
  code: string
): { svg: string; error: string } => {
  try {
    const example = wasm.example_map(code, 'outline');
    if (!example) return { svg: '', error: 'no example' };
    const spec = JSON.parse(example) as Record<string, unknown>;
    spec.theme = 'light';
    spec.animation ??= {};
    const result = JSON.parse(
      wasm.render_diagnostic(JSON.stringify(spec))
    ) as Diagnostic;
    if (result.ok && result.output)
      return { svg: result.output.svg, error: '' };
    return { svg: '', error: result.error ?? 'render failed' };
  } catch (e) {
    return { svg: '', error: e instanceof Error ? e.message : 'render failed' };
  }
};

interface CardProps {
  entry: MapCatalogEntry;
  wasm: WasmModule;
  onSelect: (entry: MapCatalogEntry) => void;
}

const MapCard: React.FC<CardProps> = ({ entry, wasm, onSelect }) => {
  const hostRef = useRef<HTMLButtonElement | null>(null);
  const [svg, setSvg] = useState('');

  useEffect(() => {
    const host = hostRef.current;
    if (!host || svg) return;
    const paint = () => setSvg(renderOutline(wasm, entry.code).svg);
    if (typeof IntersectionObserver === 'undefined') {
      paint();
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((item) => item.isIntersecting)) {
          paint();
          observer.disconnect();
        }
      },
      { rootMargin: '200px' }
    );
    observer.observe(host);
    return () => observer.disconnect();
  }, [entry.code, wasm, svg]);

  return (
    <button
      ref={hostRef}
      type="button"
      onClick={() => onSelect(entry)}
      className="card border-base-300 bg-base-100 hover:border-primary/60 group border p-4 text-left transition-colors">
      <div className="flex h-32 items-center justify-center [&>svg]:h-full [&>svg]:w-auto [&>svg]:max-w-full">
        {svg ? (
          <span
            className="flex h-full w-full items-center justify-center [&>svg]:h-full [&>svg]:w-auto [&>svg]:max-w-full"
            // SVG is produced by the local WASM renderer from built-in
            // example specs; it contains no scripts or external resources.
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        ) : (
          <span className="text-base-content/30 text-xs">…</span>
        )}
      </div>
      <div className="mt-3 flex items-baseline justify-between gap-2">
        <span className="text-base-content truncate text-sm font-semibold">
          {entry.name}
        </span>
        <span className="text-base-content/50 shrink-0 text-xs">
          {entry.region}
        </span>
      </div>
    </button>
  );
};

interface DetailProps {
  entry: MapCatalogEntry;
  wasm: WasmModule;
  onClose: () => void;
}

const MapDetail: React.FC<DetailProps> = ({ entry, wasm, onClose }) => {
  const [svg] = useState(() => renderOutline(wasm, entry.code).svg);
  const [regions] = useState<MapRegionInfo[]>(() => {
    try {
      const raw = wasm.map_regions(entry.code, 'outline');
      const parsed = raw ? (JSON.parse(raw) as MapRegionInfo[]) : [];
      return Array.isArray(parsed) ? parsed : [];
    } catch {
      return [];
    }
  });

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
      role="dialog"
      aria-modal="true"
      aria-label={entry.name}
      onClick={onClose}>
      <div
        className="border-base-300 bg-base-100 max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-2xl border p-6"
        onClick={(event) => event.stopPropagation()}>
        <div className="flex items-start justify-between gap-4">
          <div>
            <h3 className="text-base-content text-lg font-bold">
              {entry.name}
            </h3>
            <p className="text-base-content/60 text-sm">
              {entry.region}
              {entry.group ? ` — ${entry.group}` : ''} · outline geometry
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="btn btn-sm btn-circle btn-ghost"
            aria-label="Close">
            ✕
          </button>
        </div>
        <div className="border-base-300 bg-base-200 mt-4 overflow-hidden rounded-xl border">
          <div
            className="flex max-h-[50vh] items-center justify-center p-4 [&>svg]:h-auto [&>svg]:w-full"
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        </div>
        {regions.length > 0 && (
          <details className="border-base-300 mt-4 rounded-xl border p-4">
            <summary className="text-base-content/80 cursor-pointer text-sm font-semibold">
              Inspect {regions.length} region ids
            </summary>
            <div className="mt-3 grid max-h-44 gap-x-4 gap-y-1 overflow-y-auto font-mono text-xs sm:grid-cols-2 lg:grid-cols-3">
              {regions.map((region) => (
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
    </div>
  );
};

const MapGallery: React.FC = () => {
  const [entries, setEntries] = useState<MapCatalogEntry[]>([]);
  const [wasm, setWasm] = useState<WasmModule | null>(null);
  const [query, setQuery] = useState('');
  const [region, setRegion] = useState('All');
  const [selected, setSelected] = useState<MapCatalogEntry | null>(null);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    loadWasm()
      .then((mod) => {
        if (cancelled) return;
        const catalog = JSON.parse(mod.map_catalog()) as MapCatalogEntry[];
        setEntries(catalog.filter((entry) => entry.file));
        setWasm(mod);
        setLoading(false);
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
  }, []);

  const regions = useMemo(() => {
    const present = new Set(entries.map((entry) => entry.region));
    return ['All', ...REGION_ORDER.filter((name) => present.has(name))];
  }, [entries]);

  const visible = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return entries.filter((entry) => {
      if (region !== 'All' && entry.region !== region) return false;
      if (!needle) return true;
      return (
        entry.name.toLowerCase().includes(needle) ||
        entry.code.toLowerCase().includes(needle)
      );
    });
  }, [entries, query, region]);

  const selectEntry = useCallback((entry: MapCatalogEntry) => {
    setSelected(entry);
  }, []);

  if (loading) {
    return <p className="text-base-content/60 text-sm">Loading WASM…</p>;
  }
  if (error) {
    return <p className="text-error text-sm whitespace-pre-wrap">{error}</p>;
  }

  return (
    <div className="w-full space-y-6">
      <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
        <input
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Search countries or codes…"
          aria-label="Search maps"
          className="input input-bordered w-full rounded-full md:max-w-xs"
        />
        <div
          className="flex flex-wrap gap-2"
          role="group"
          aria-label="Region filter">
          {regions.map((name) => (
            <button
              key={name}
              type="button"
              aria-pressed={region === name}
              onClick={() => setRegion(name)}
              className={`btn btn-sm rounded-full ${
                region === name
                  ? 'btn-neutral'
                  : 'btn-ghost border-base-300 border'
              }`}>
              {name}
            </button>
          ))}
        </div>
      </div>
      <p className="text-base-content/60 text-sm">
        {visible.length} of {entries.length} outline maps — every card is
        rendered live in your browser with deterministic mock values.
      </p>
      {visible.length === 0 ? (
        <div className="border-base-300 bg-base-200 text-base-content/60 rounded-2xl border p-8 text-center text-sm">
          No maps match this search.
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
          {visible.map((entry) => (
            <MapCard
              key={entry.code}
              entry={entry}
              wasm={wasm as WasmModule}
              onSelect={selectEntry}
            />
          ))}
        </div>
      )}
      {selected && wasm && (
        <MapDetail
          key={selected.code}
          entry={selected}
          wasm={wasm}
          onClose={() => setSelected(null)}
        />
      )}
    </div>
  );
};

export default MapGallery;
