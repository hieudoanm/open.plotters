'use client';

import { useCallback, useEffect, useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiCheck, PiCopy, PiArrowClockwise } from 'react-icons/pi';
import {
  chartTypeList,
  ensureWasm,
  errorMessage,
  exampleSpec,
  renderExample,
  renderSpec,
} from '@/lib/wasm';
import type { ChartTypeInfo, RenderOutput } from '@/lib/wasm';

interface Preview {
  info: ChartTypeInfo;
  output: RenderOutput | null;
}

const copyText = async (text: string): Promise<boolean> => {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
};

const formatSpec = (spec: Record<string, unknown>): string =>
  JSON.stringify(spec, null, 2);

const ChartFigure: FC<{ output: RenderOutput; compact?: boolean }> = ({
  output,
  compact = false,
}) => (
  <div
    className={`[&_svg]:h-auto [&_svg]:w-full ${
      compact
        ? 'overflow-hidden rounded-xl'
        : 'overflow-hidden rounded-2xl shadow-sm'
    }`}
    dangerouslySetInnerHTML={{ __html: output.svg }}
  />
);

const CopyButton: FC<{ text: string; label: string }> = ({ text, label }) => {
  const [copied, setCopied] = useState(false);
  return (
    <button
      type="button"
      className="btn btn-ghost btn-sm"
      onClick={async () => {
        if (await copyText(text)) {
          setCopied(true);
          window.setTimeout(() => setCopied(false), 1200);
        }
      }}>
      {copied ? (
        <PiCheck className="h-4 w-4" />
      ) : (
        <PiCopy className="h-4 w-4" />
      )}
      {copied ? 'Copied' : label}
    </button>
  );
};

const ChartGallery: FC = () => {
  const [state, setState] = useState<'loading' | 'ready' | 'error'>('loading');
  const [loadError, setLoadError] = useState('');
  const [types, setTypes] = useState<ChartTypeInfo[]>([]);
  const [selected, setSelected] = useState('line');
  const [draft, setDraft] = useState('');
  const [output, setOutput] = useState<RenderOutput | null>(null);
  const [error, setError] = useState('');

  const renderDraft = useCallback((source: string) => {
    const diagnostic = renderSpec(source);
    if (diagnostic.ok && diagnostic.output) {
      setOutput(diagnostic.output);
      setError('');
    } else {
      setOutput(null);
      setError(
        diagnostic.error ?? 'Unable to render this chart specification.'
      );
    }
  }, []);

  const selectKind = useCallback(
    (kind: string) => {
      const spec = exampleSpec(kind);
      if (!spec) return;
      const source = formatSpec(spec);
      setSelected(kind);
      setDraft(source);
      renderDraft(source);
    },
    [renderDraft]
  );

  useEffect(() => {
    let active = true;
    ensureWasm()
      .then(() => {
        if (!active) return;
        const list = chartTypeList();
        setTypes(list);
        setState('ready');
        selectKind(list[0]?.kind ?? 'line');
      })
      .catch((wasmError) => {
        if (!active) return;
        setLoadError(errorMessage(wasmError));
        setState('error');
      });
    return () => {
      active = false;
    };
  }, [selectKind]);

  const previews = useMemo<Preview[]>(() => {
    if (state !== 'ready') return [];
    return types.map((info) => ({ info, output: renderExample(info.kind) }));
  }, [state, types]);

  if (state === 'error') {
    return (
      <div className="alert alert-error mx-auto max-w-3xl text-sm">
        Failed to load the WebAssembly chart engine: {loadError}
      </div>
    );
  }

  if (state === 'loading') {
    return (
      <div className="text-base-content/70 flex min-h-80 items-center justify-center gap-3 text-sm">
        <span className="loading loading-spinner loading-md" />
        Loading the Rust chart engine…
      </div>
    );
  }

  const selectedInfo = types.find((item) => item.kind === selected);
  const basicPreviews = previews.filter((preview) => preview.info.basic);
  const mapPreviews = previews.filter((preview) => preview.info.kind === 'map');
  const assemblyPreviews = previews.filter(
    (preview) => !preview.info.basic && preview.info.kind !== 'map'
  );

  const applyTheme = (theme: 'light' | 'dark') => {
    try {
      const spec = JSON.parse(draft) as Record<string, unknown>;
      spec.theme = theme;
      const source = formatSpec(spec);
      setDraft(source);
      renderDraft(source);
    } catch {
      setError('Fix the JSON before changing the theme.');
    }
  };

  return (
    <div className="space-y-16">
      <div className="grid gap-8 lg:grid-cols-[1.1fr_0.9fr]">
        <div className="space-y-5">
          <div className="flex flex-wrap items-center gap-2">
            {types.map((item) => (
              <button
                key={item.kind}
                type="button"
                className={`btn btn-sm ${
                  selected === item.kind ? 'btn-primary' : 'btn-ghost'
                }`}
                onClick={() => selectKind(item.kind)}>
                {item.title}
              </button>
            ))}
          </div>
          <div className="card border-base-300 bg-base-100 border p-4">
            {output ? (
              <ChartFigure output={output} />
            ) : (
              <div className="border-error/40 bg-error/10 text-error grid min-h-80 place-items-center rounded-2xl border p-6 text-center text-sm">
                {error || 'No chart rendered yet.'}
              </div>
            )}
          </div>
        </div>

        <aside className="card border-base-300 bg-base-100 border p-5">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <h3 className="text-base-content m-0 text-xl font-semibold">
                {selectedInfo?.title ?? 'Chart'} specification
              </h3>
              <p className="text-base-content/60 mt-1 text-sm">
                {selectedInfo?.description}
              </p>
            </div>
            <div className="flex gap-2">
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                onClick={() => selectKind(selected)}>
                <PiArrowClockwise className="h-4 w-4" />
                Reset
              </button>
              <CopyButton text={draft} label="Copy JSON" />
              {output && <CopyButton text={output.svg} label="Copy SVG" />}
            </div>
          </div>
          <div className="text-base-content/50 mt-3 font-mono text-xs">
            data: {selectedInfo?.data}
          </div>
          <textarea
            aria-label="Chart JSON specification"
            className="textarea textarea-bordered bg-base-200 text-base-content mt-4 h-96 w-full font-mono text-xs leading-relaxed"
            spellCheck={false}
            value={draft}
            onChange={(event) => {
              setDraft(event.target.value);
              renderDraft(event.target.value);
            }}
          />
          {error && <p className="text-error mt-3 text-sm">{error}</p>}
          <div className="mt-4 flex flex-wrap items-center gap-2">
            <span className="text-base-content/50 text-sm">Theme</span>
            <button
              type="button"
              className="btn btn-sm"
              onClick={() => applyTheme('light')}>
              Light
            </button>
            <button
              type="button"
              className="btn btn-sm"
              onClick={() => applyTheme('dark')}>
              Dark
            </button>
          </div>
        </aside>
      </div>

      <div>
        <div className="mb-8 max-w-2xl">
          <h3 className="text-base-content m-0 text-2xl font-bold">
            Statistical charts
          </h3>
          <p className="text-base-content/60 mt-2">
            Every preview below is produced by the same Rust core through
            WebAssembly — seventy-two statistical chart types in total.
          </p>
        </div>
        <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
          {basicPreviews.map(({ info, output: previewOutput }) => (
            <button
              key={info.kind}
              type="button"
              className={`card border-base-300 bg-base-100 hover:border-primary/60 border p-4 text-left transition-colors ${
                selected === info.kind ? 'ring-primary ring-2' : ''
              }`}
              onClick={() => selectKind(info.kind)}>
              {previewOutput && <ChartFigure output={previewOutput} compact />}
              <div className="mt-4">
                <h4 className="text-base-content m-0 font-semibold">
                  {info.title}
                </h4>
                <p className="text-base-content/60 mt-1 text-sm">
                  {info.description}
                </p>
              </div>
            </button>
          ))}
        </div>
      </div>

      <div>
        <div className="mb-8 max-w-2xl">
          <h3 className="text-base-content m-0 text-2xl font-bold">
            Geographic maps
          </h3>
          <p className="text-base-content/60 mt-2">
            Outline maps and hexagon cartograms render entirely from the atlas
            embedded in the Rust core — no geographic data service required.
          </p>
        </div>
        <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
          {mapPreviews.map(({ info, output: previewOutput }) => (
            <button
              key={info.kind}
              type="button"
              className={`card border-base-300 bg-base-100 hover:border-primary/60 border p-4 text-left transition-colors ${
                selected === info.kind ? 'ring-primary ring-2' : ''
              }`}
              onClick={() => selectKind(info.kind)}>
              {previewOutput && <ChartFigure output={previewOutput} compact />}
              <div className="mt-4">
                <h4 className="text-base-content m-0 font-semibold">
                  {info.title}
                </h4>
                <p className="text-base-content/60 mt-1 text-sm">
                  {info.description}
                </p>
              </div>
            </button>
          ))}
        </div>
        <p className="text-base-content/50 mt-4 text-xs">
          Map geometry combines original MapSVG exports with maps from{' '}
          <a
            href="https://www.amcharts.com/svg-maps/"
            target="_blank"
            rel="noreferrer"
            className="link">
            amCharts
          </a>{' '}
          (CC BY 4.0); required credits are preserved in generated SVG.
        </p>
      </div>

      <div>
        <div className="mb-8 max-w-2xl">
          <h3 className="text-base-content m-0 text-2xl font-bold">
            Legislative layouts
          </h3>
          <p className="text-base-content/60 mt-2">
            Five assembly layouts — hemicycle, Westminster benches, horseshoe,
            seat grid and seat waffle — allocate one mark per seat, preserve
            party grouping, and make majority control readable at a glance.
          </p>
        </div>
        <div className="grid gap-5 lg:grid-cols-2">
          {assemblyPreviews.map(({ info, output: previewOutput }) => (
            <button
              key={info.kind}
              type="button"
              className={`card border-base-300 bg-base-100 hover:border-primary/60 border p-4 text-left transition-colors ${
                selected === info.kind ? 'ring-primary ring-2' : ''
              }`}
              onClick={() => selectKind(info.kind)}>
              {previewOutput && <ChartFigure output={previewOutput} compact />}
              <div className="mt-4">
                <h4 className="text-base-content m-0 font-semibold">
                  {info.title}
                </h4>
                <p className="text-base-content/60 mt-1 text-sm">
                  {info.description}
                </p>
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};

export default ChartGallery;
