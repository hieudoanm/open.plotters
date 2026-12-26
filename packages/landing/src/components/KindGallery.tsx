'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  chartTypeList,
  ensureWasm,
  errorMessage,
  exampleSpec,
  renderSpec,
} from '@/lib/wasm';
import type { ChartTypeInfo } from '@/lib/wasm';
import { chartFamily, CHART_FAMILIES } from '@/lib/chart-families';

export type KindGalleryScope = 'basic' | 'assembly';

const inScope = (info: ChartTypeInfo, scope: KindGalleryScope): boolean => {
  // Football formations have their own curated gallery at /gallery/football/.
  if (scope === 'basic') return info.basic;
  return !info.basic && info.kind !== 'map' && info.kind !== 'football';
};

const renderKind = (kind: string): string => {
  const spec = exampleSpec(kind);
  if (!spec) return '';
  spec.theme = 'light';
  // Showcase the engine's declarative animation: cards render lazily as they
  // scroll into view, so the cascade plays right when the visitor sees them.
  spec.animation ??= {};
  const diagnostic = renderSpec(JSON.stringify(spec));
  return diagnostic.ok && diagnostic.output ? diagnostic.output.svg : '';
};

interface CardProps {
  info: ChartTypeInfo;
  onSelect: (info: ChartTypeInfo) => void;
}

const KindCard: React.FC<CardProps> = ({ info, onSelect }) => {
  const hostRef = useRef<HTMLButtonElement | null>(null);
  const [svg, setSvg] = useState('');

  useEffect(() => {
    const host = hostRef.current;
    if (!host || svg) return;
    const paint = () => setSvg(renderKind(info.kind));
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
  }, [info.kind, svg]);

  return (
    <button
      ref={hostRef}
      type="button"
      onClick={() => onSelect(info)}
      className="card border-base-300 bg-base-100 hover:border-primary/60 group border p-4 text-left transition-colors">
      <div className="flex h-32 items-center justify-center [&>svg]:h-full [&>svg]:w-full">
        {svg ? (
          <span
            className="flex h-full w-full items-center justify-center [&>svg]:h-full [&>svg]:w-full"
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
          {info.title}
        </span>
        <span className="text-base-content/50 shrink-0 text-xs">
          {chartFamily(info.kind)}
        </span>
      </div>
    </button>
  );
};

interface DetailProps {
  info: ChartTypeInfo;
  onClose: () => void;
}

const KindDetail: React.FC<DetailProps> = ({ info, onClose }) => {
  const [svg] = useState(() => renderKind(info.kind));
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
      role="dialog"
      aria-modal="true"
      aria-label={info.title}
      onClick={onClose}>
      <div
        className="border-base-300 bg-base-100 max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-2xl border p-6"
        onClick={(event) => event.stopPropagation()}>
        <div className="flex items-start justify-between gap-4">
          <div>
            <h3 className="text-base-content text-lg font-bold">
              {info.title}
            </h3>
            <p className="text-base-content/60 text-sm">{info.description}</p>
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
            className="flex items-center justify-center p-4 [&>svg]:h-auto [&>svg]:w-full"
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        </div>
        <p className="text-base-content/60 mt-4 text-sm">
          <span className="text-base-content font-semibold">Payload:</span>{' '}
          {info.data}
        </p>
      </div>
    </div>
  );
};

interface KindGalleryProps {
  scope: KindGalleryScope;
}

const KindGallery: React.FC<KindGalleryProps> = ({ scope }) => {
  const [types, setTypes] = useState<ChartTypeInfo[]>([]);
  const [query, setQuery] = useState('');
  const [family, setFamily] = useState('All');
  const [selected, setSelected] = useState<ChartTypeInfo | null>(null);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    ensureWasm()
      .then(() => {
        if (cancelled) return;
        setTypes(chartTypeList().filter((info) => inScope(info, scope)));
        setLoading(false);
      })
      .catch((wasmError) => {
        if (!cancelled) {
          setError(errorMessage(wasmError));
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [scope]);

  const families = useMemo(() => {
    const present = new Set(types.map((info) => chartFamily(info.kind)));
    const ordered = Object.keys(CHART_FAMILIES).filter((name) =>
      present.has(name)
    );
    for (const name of present) {
      if (!ordered.includes(name)) ordered.push(name);
    }
    return ordered;
  }, [types]);

  const visible = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return types.filter((info) => {
      if (family !== 'All' && chartFamily(info.kind) !== family) return false;
      if (!needle) return true;
      return (
        info.title.toLowerCase().includes(needle) ||
        info.kind.toLowerCase().includes(needle) ||
        info.description.toLowerCase().includes(needle)
      );
    });
  }, [types, query, family]);

  const selectInfo = useCallback((info: ChartTypeInfo) => {
    setSelected(info);
  }, []);

  if (loading) {
    return (
      <div className="text-base-content/70 flex min-h-80 items-center justify-center gap-3 text-sm">
        <span className="loading loading-spinner loading-md" />
        Loading the Rust chart engine…
      </div>
    );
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
          placeholder="Search chart types…"
          aria-label="Search chart types"
          className="input input-bordered w-full rounded-full md:max-w-xs"
        />
        {families.length > 1 && (
          <div
            className="flex flex-wrap gap-2"
            role="group"
            aria-label="Family filter">
            {['All', ...families].map((name) => (
              <button
                key={name}
                type="button"
                aria-pressed={family === name}
                onClick={() => setFamily(name)}
                className={`btn btn-sm rounded-full ${
                  family === name
                    ? 'btn-neutral'
                    : 'btn-ghost border-base-300 border'
                }`}>
                {name}
              </button>
            ))}
          </div>
        )}
      </div>
      <p className="text-base-content/60 text-sm">
        {visible.length} of {types.length} chart types — every card is rendered
        live in your browser from the built-in example spec.
      </p>
      {visible.length === 0 ? (
        <div className="border-base-300 bg-base-200 text-base-content/60 rounded-2xl border p-8 text-center text-sm">
          No chart types match this search.
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
          {visible.map((info) => (
            <KindCard key={info.kind} info={info} onSelect={selectInfo} />
          ))}
        </div>
      )}
      {selected && (
        <KindDetail
          key={selected.kind}
          info={selected}
          onClose={() => setSelected(null)}
        />
      )}
    </div>
  );
};

export default KindGallery;
