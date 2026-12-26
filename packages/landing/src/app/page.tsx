import type { Metadata, NextPage } from 'next';
import type { FC } from 'react';
import {
  PiBank,
  PiBracketsCurly,
  PiChartLineUp,
  PiCpu,
  PiFileSvg,
  PiGlobeHemisphereWest,
  PiMapTrifold,
  PiWrench,
} from 'react-icons/pi';
import ChartGallery from '@/components/chart-tools/ChartGallery';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';
import { GITHUB_URL } from '@/lib/site';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const FEATURES: Feature[] = [
  {
    icon: PiChartLineUp,
    title: 'Seventy-two statistical charts',
    body: 'Line, area, step line, scatter, bubble, categorical, radial, grouped and stacked bars, distribution, density, multivariate, flow and part-to-whole charts — seventy-two kinds sharing one consistent JSON model.',
  },
  {
    icon: PiMapTrifold,
    title: 'Embedded world atlas',
    body: 'Choropleths and hexagon cartograms render offline from a 226-entry compressed atlas, including first-level province and state regions for countries such as Canada, the United States, India, Brazil and Japan.',
  },
  {
    icon: PiBank,
    title: 'Legislative layouts',
    body: 'Five assembly layouts — hemicycle, Westminster benches, horseshoe, seat grid and waffle — allocate one mark per seat and make party strength, coalition size and majority thresholds visible.',
  },
  {
    icon: PiCpu,
    title: 'Rust core, thin edges',
    body: 'Validation, layout, geometry and SVG construction live in plotters-core; WebAssembly and web UI layers stay thin adapters.',
  },
  {
    icon: PiFileSvg,
    title: 'Self-contained SVG',
    body: 'The engine returns portable SVG markup with no canvas, runtime CSS, images, fonts or client-side chart dependencies.',
  },
  {
    icon: PiBracketsCurly,
    title: 'Plain JSON input',
    body: 'Every chart is described by a compact serializable specification, making the API easy to generate from apps, CLIs or servers.',
  },
  {
    icon: PiGlobeHemisphereWest,
    title: 'Browser-native WebAssembly',
    body: 'The demo below runs the same Rust engine locally in your browser — no server rendering, uploads or network calls.',
  },
];

const SCHEMA_LINES = [
  '{',
  '  "type": "opposing_benches",',
  '  "theme": "dark",',
  '  "title": "UK House of Commons",',
  '  "parties": [',
  '    { "party": "Labour", "seats": 412, "color": "#ef4444", "government": true },',
  '    { "party": "Conservative", "seats": 121, "color": "#3b82f6" }',
  '  ]',
  '}',
];

const BUILD_LINES = [
  '$ cargo test --workspace',
  'test result: ok. 62 passed; 0 failed',
  '$ cargo build -p plotters-wasm --release --target wasm32-unknown-unknown',
  '   Finished `release` profile [optimized]',
  '$ wasm-bindgen --target web --out-dir pkg plotters_wasm.wasm',
  'pkg/plotters_wasm_bg.wasm',
];

const HeroPreview: FC = () => (
  <div className="border-base-300 bg-base-200 overflow-hidden rounded-3xl border shadow-xl">
    <div className="border-base-300 flex items-center gap-2 border-b px-4 py-3">
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="text-base-content/60 ml-2 text-xs font-medium">
        chart.json → chart.svg
      </span>
    </div>
    <div className="grid gap-0 md:grid-cols-2">
      <pre className="text-base-content/80 overflow-x-auto p-5 font-mono text-xs leading-6">
        {SCHEMA_LINES.join('\n')}
      </pre>
      <div className="border-base-300 flex items-center justify-center border-t p-6 md:border-t-0 md:border-l">
        <svg
          viewBox="0 0 260 170"
          className="h-auto w-full max-w-64"
          role="img"
          aria-label="Stylized opposing-bench chart preview">
          <rect width="260" height="170" rx="18" fill="#101828" />
          <text x="14" y="19" fill="#98a2b3" fontSize="7">
            government
          </text>
          {Array.from({ length: 36 }, (_, index) => {
            const row = index % 3;
            const column = Math.floor(index / 3);
            return (
              <circle
                key={`government-${index}`}
                cx={26 + column * 18}
                cy={30 + row * 17}
                r="5"
                fill="#ef4444"
              />
            );
          })}
          <line
            x1="18"
            y1="84"
            x2="242"
            y2="84"
            stroke="#344054"
            strokeWidth="1"
          />
          <text
            x="113"
            y="89"
            textAnchor="middle"
            fill="#f2f4f7"
            fontSize="15"
            fontWeight="700">
            72
          </text>
          <text x="132" y="89" fill="#98a2b3" fontSize="7">
            seats
          </text>
          <rect
            x="222"
            y="76"
            width="22"
            height="12"
            rx="3"
            fill="#1d2939"
            stroke="#667085"
          />
          <text x="233" y="99" textAnchor="middle" fill="#98a2b3" fontSize="7">
            speaker
          </text>
          <text x="14" y="103" fill="#98a2b3" fontSize="7">
            opposition
          </text>
          {Array.from({ length: 36 }, (_, index) => {
            const row = index % 3;
            const column = Math.floor(index / 3);
            const color =
              column < 5 ? '#3b82f6' : column < 9 ? '#f59e0b' : '#64748b';
            return (
              <circle
                key={`opposition-${index}`}
                cx={26 + column * 18}
                cy={112 + row * 17}
                r="5"
                fill={color}
              />
            );
          })}
        </svg>
      </div>
    </div>
  </div>
);

const HomePage: NextPage = () => (
  <main>
    <Hero
      title="Charts computed in Rust. Rendered anywhere."
      description="OpenPlotters is a small chart engine with validation, layout and SVG generation in Rust — compiled to WebAssembly for interactive browser rendering and exposed to Python through the same JSON API."
      primary={{ label: 'Try the live demo', href: '#demo' }}
      secondary={{ label: 'View on GitHub', href: GITHUB_URL, external: true }}
      stats={[
        { value: '72', label: 'chart types' },
        { value: '226', label: 'embedded maps' },
        { value: '0', label: 'server calls' },
      ]}>
      <HeroPreview />
    </Hero>

    <Features
      title="A chart engine with the logic in one place."
      description="The core crate owns the chart model, validation, geometry and SVG output; WebAssembly and Python only expose that work to host applications."
      features={FEATURES}
    />

    <section id="demo" className="bg-base-200 py-20">
      <div className="mx-auto w-full max-w-7xl px-5">
        <SectionHead
          title="Live WebAssembly chart gallery"
          description="Select a chart, edit its JSON specification, copy the generated SVG, or browse every built-in example rendered locally in your browser."
        />
        <ChartGallery />
      </div>
    </section>

    <section id="schema" className="py-20">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-10 px-5 lg:grid-cols-[0.9fr_1.1fr]">
        <div>
          <h2 className="text-base-content m-0 text-3xl leading-tight font-bold tracking-normal text-balance">
            One serializable chart specification.
          </h2>
          <p className="text-base-content/60 mt-3 text-lg">
            Chart type, dimensions, labels, theme and data travel as ordinary
            JSON. The engine validates required shapes, rejects inconsistent
            values and returns diagnostics that applications can display
            directly.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <a href="#demo" className="btn btn-primary">
              Edit a live specification
            </a>
            <a
              href={GITHUB_URL}
              target="_blank"
              rel="noreferrer"
              className="btn btn-ghost">
              Read the source
            </a>
          </div>
        </div>
        <Terminal lines={SCHEMA_LINES} />
      </div>
    </section>

    <section className="bg-base-200 py-20">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-10 px-5 lg:grid-cols-[1.1fr_0.9fr]">
        <Terminal lines={BUILD_LINES} />
        <div>
          <h2 className="text-base-content m-0 text-3xl leading-tight font-bold tracking-normal text-balance">
            Built like the rest of the Open family.
          </h2>
          <p className="text-base-content/60 mt-3 text-lg">
            A reusable Rust core, wasm-bindgen and PyO3 crates with JSON-string
            boundaries, and a static Next.js landing page. The generated{' '}
            <code>pkg/</code> directory stays out of git and is rebuilt before
            deployment.
          </p>
          <div className="mt-6 flex items-center gap-3">
            <PiWrench className="text-primary h-6 w-6" />
            <span className="text-base-content/70 text-sm">
              Reproducible local builds with Cargo, pnpm and Turborepo.
            </span>
          </div>
          <div className="mt-3 flex items-center gap-3">
            <PiFileSvg className="text-primary h-6 w-6" />
            <span className="text-base-content/70 text-sm">
              Portable SVG output for documents, dashboards, static sites and
              print.
            </span>
          </div>
        </div>
      </div>
    </section>

    <CTA
      title="Ready to render charts locally?"
      description="Explore the live WebAssembly demo or inspect the Rust core and adapt the JSON API for your own application."
      primary={{ label: 'Try the demo', href: '#demo' }}
      secondary={{ label: 'View on GitHub', href: GITHUB_URL, external: true }}
    />
  </main>
);

export default HomePage;
