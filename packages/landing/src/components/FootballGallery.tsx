'use client';

import { useEffect, useRef, useState } from 'react';
import { ensureWasm, renderSpec } from '@/lib/wasm';

interface FormationExample {
  title: string;
  description: string;
  spec: Record<string, unknown>;
}

const shirtNumbers = Array.from({ length: 11 }, (_, index) =>
  String(index + 1)
);

const oneTeam = (formation: string): Record<string, unknown> => ({
  type: 'football',
  title: `${formation} — one team on the pitch`,
  football: {
    home: { formation, color: '#dc2626', players: shirtNumbers },
  },
});

const twoTeams = (
  home: string,
  away: string
): Record<string, unknown> => ({
  type: 'football',
  title: `${home} vs ${away}`,
  show_legend: true,
  football: {
    home: {
      formation: home,
      name: 'Reds',
      color: '#dc2626',
      players: shirtNumbers,
    },
    away: {
      formation: away,
      name: 'Blues',
      color: '#2563eb',
      players: shirtNumbers,
    },
  },
});

const EXAMPLES: FormationExample[] = [
  {
    title: 'One team — 4-2-3-1',
    description:
      'A single formation attacking left-to-right across the full pitch — the classic lineup graphic.',
    spec: oneTeam('4-2-3-1'),
  },
  {
    title: 'One team — 3-5-2',
    description:
      'Back three with wing-backs — any hyphenated line notation summing to ten outfield players.',
    spec: oneTeam('3-5-2'),
  },
  {
    title: 'Two teams — 4-3-3 vs 4-4-2',
    description:
      'With an away team present the pitch splits into mirrored halves, home defending the left goal.',
    spec: twoTeams('4-3-3', '4-4-2'),
  },
  {
    title: 'Two teams — 5-3-2 vs 4-2-3-1',
    description:
      'Team names feed the legend and shirt numbers label every player.',
    spec: twoTeams('5-3-2', '4-2-3-1'),
  },
];

const renderExample = (spec: Record<string, unknown>): string => {
  const themed = { ...spec, theme: 'light', animation: {} };
  const diagnostic = renderSpec(JSON.stringify(themed));
  return diagnostic.ok && diagnostic.output ? diagnostic.output.svg : '';
};

interface CardProps {
  example: FormationExample;
  onSelect: (example: FormationExample) => void;
}

const FormationCard: React.FC<CardProps> = ({ example, onSelect }) => {
  const hostRef = useRef<HTMLButtonElement | null>(null);
  const [svg, setSvg] = useState('');

  useEffect(() => {
    const host = hostRef.current;
    if (!host || svg) return;
    const paint = () => setSvg(renderExample(example.spec));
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
  }, [example.spec, svg]);

  return (
    <button
      ref={hostRef}
      type="button"
      onClick={() => onSelect(example)}
      className="card border-base-300 bg-base-100 hover:border-primary/60 group border p-4 text-left transition-colors">
      <div className="flex h-32 items-center justify-center [&>svg]:h-full [&>svg]:w-full">
        {svg ? (
          <span
            className="flex h-full w-full items-center justify-center [&>svg]:h-full [&>svg]:w-full"
            // SVG is produced by the local WASM renderer from static specs;
            // it contains no scripts or external resources.
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        ) : (
          <span className="text-base-content/30 text-xs">…</span>
        )}
      </div>
      <div className="mt-3">
        <span className="text-base-content block truncate text-sm font-semibold">
          {example.title}
        </span>
        <span className="text-base-content/50 mt-1 line-clamp-2 block text-xs">
          {example.description}
        </span>
      </div>
    </button>
  );
};

interface DetailProps {
  example: FormationExample;
  onClose: () => void;
}

const FormationDetail: React.FC<DetailProps> = ({ example, onClose }) => {
  const [svg] = useState(() => renderExample(example.spec));
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
      role="dialog"
      aria-modal="true"
      aria-label={example.title}
      onClick={onClose}>
      <div
        className="border-base-300 bg-base-100 max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-2xl border p-6"
        onClick={(event) => event.stopPropagation()}>
        <div className="flex items-start justify-between gap-4">
          <div>
            <h3 className="text-base-content text-lg font-bold">
              {example.title}
            </h3>
            <p className="text-base-content/60 text-sm">
              {example.description}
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
            className="flex items-center justify-center p-4 [&>svg]:h-auto [&>svg]:w-full"
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        </div>
        <p className="text-base-content/60 mt-4 text-sm">
          <span className="text-base-content font-semibold">Payload:</span>{' '}
          {'football{home{formation,color?,name?,players?[11]},away?{…}}'}
        </p>
      </div>
    </div>
  );
};

const FootballGallery: React.FC = () => {
  const [ready, setReady] = useState(false);
  const [error, setError] = useState('');
  const [selected, setSelected] = useState<FormationExample | null>(null);

  useEffect(() => {
    let cancelled = false;
    ensureWasm()
      .then(() => {
        if (!cancelled) setReady(true);
      })
      .catch((cause: unknown) => {
        if (!cancelled)
          setError(
            cause instanceof Error ? cause.message : 'WebAssembly load failed'
          );
      });
    return () => {
      cancelled = true;
    };
  }, []);

  if (error) {
    return (
      <p className="text-error text-sm">
        Failed to load the WebAssembly module: {error}
      </p>
    );
  }
  if (!ready) {
    return <p className="text-base-content/50 text-sm">Loading formations…</p>;
  }
  return (
    <div>
      <div className="grid gap-4 sm:grid-cols-2">
        {EXAMPLES.map((example) => (
          <FormationCard
            key={example.title}
            example={example}
            onSelect={setSelected}
          />
        ))}
      </div>
      {selected && (
        <FormationDetail example={selected} onClose={() => setSelected(null)} />
      )}
    </div>
  );
};

export default FootballGallery;
