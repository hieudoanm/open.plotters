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

interface WasmModule {
  default: () => Promise<unknown>;
  chart_types: () => string;
  example_chart: (kind: string) => string | null;
  render_diagnostic: (specJson: string) => string;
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
    return info.kind === 'parliament' || info.kind === 'congress';
  }
  return info.kind === 'map';
};

const loadWasm = async (): Promise<WasmModule> => {
  const mod = (await import('@open.plotters/wasm')) as unknown as WasmModule;
  await mod.default();
  return mod;
};

interface PlaygroundProps {
  scope: PlaygroundScope;
}

const Playground: React.FC<PlaygroundProps> = ({ scope }) => {
  const [types, setTypes] = useState<ChartTypeInfo[]>([]);
  const [kind, setKind] = useState('line');
  const [spec, setSpec] = useState('');
  const [svg, setSvg] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(true);
  const wasmRef = useRef<WasmModule | null>(null);

  const visible = useMemo(
    () => types.filter((t) => inScope(t, scope)),
    [types, scope]
  );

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

  const selectKind = useCallback(
    (next: string) => {
      const wasm = wasmRef.current;
      if (!wasm) return;
      setKind(next);
      const example = wasm.example_chart(next);
      if (example) {
        const parsed = JSON.parse(example) as unknown;
        const text = JSON.stringify(parsed, null, 2);
        setSpec(text);
        renderSpec(text);
      }
    },
    [renderSpec]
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
        const first =
          list.find((t) => inScope(t, scope))?.kind ?? list[0]?.kind ?? 'line';
        selectKind(first);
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
  }, [scope, selectKind]);

  if (!loading && types.length > 0 && visible.length === 0) {
    return (
      <div className="border-base-300 bg-base-200 text-base-content/60 rounded-2xl border p-8 text-center text-sm">
        {EMPTY_SCOPE_MESSAGE[scope]}
      </div>
    );
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[280px_1fr]">
      <div className="space-y-4">
        <div className="flex flex-wrap gap-2">
          {visible.map((t) => (
            <button
              key={t.kind}
              type="button"
              className={`btn btn-sm ${
                kind === t.kind ? 'btn-primary' : 'btn-ghost'
              }`}
              onClick={() => selectKind(t.kind)}>
              {t.title}
            </button>
          ))}
        </div>
        {loading && (
          <p className="text-base-content/60 text-sm">Loading WASM…</p>
        )}
        {error && (
          <p className="text-error text-sm whitespace-pre-wrap">{error}</p>
        )}
      </div>
      <div className="space-y-4">
        <div className="border-base-300 bg-base-200 overflow-hidden rounded-2xl border">
          <div
            className="bg-base-100 flex min-h-64 items-center justify-center p-4 [&>svg]:h-auto [&>svg]:max-w-full"
            // SVG is produced by the local WASM renderer from user-editable
            // JSON; it contains no scripts or external runtime resources.
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        </div>
        <label className="form-control">
          <span className="label-text mb-1 text-sm">Chart spec (JSON)</span>
          <textarea
            className="textarea textarea-bordered border-base-300 bg-base-100 font-mono text-xs"
            rows={14}
            value={spec}
            onChange={(e) => {
              setSpec(e.target.value);
              renderSpec(e.target.value);
            }}
            spellCheck={false}
          />
        </label>
      </div>
    </div>
  );
};

export default Playground;
