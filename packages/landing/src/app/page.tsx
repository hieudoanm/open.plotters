import type { Metadata, NextPage } from 'next';
import type { FC } from 'react';
import { PiBank, PiChartLineUp, PiFileSvg, PiMapTrifold } from 'react-icons/pi';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import { GITHUB_URL } from '@/lib/site';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const FEATURES: Feature[] = [
  {
    icon: PiChartLineUp,
    title: 'Seventy-two statistical charts',
    body: 'XY, categorical, radial, grouped and stacked, distribution, multivariate, flow and part-to-whole charts — seventy-two kinds sharing one consistent JSON model.',
  },
  {
    icon: PiMapTrifold,
    title: 'Embedded world atlas',
    body: 'Choropleths render offline from a 226-entry compressed atlas, including first-level province and state regions and hexagon cartogram variants.',
  },
  {
    icon: PiBank,
    title: 'Legislative layouts',
    body: 'Five assembly layouts — hemicycle, Westminster benches, horseshoe, seat grid and waffle — allocate one mark per seat and make majority control visible.',
  },
  {
    icon: PiFileSvg,
    title: 'JSON in, SVG out',
    body: 'A compact serializable specification goes in; a portable self-contained SVG document comes out — no canvas, fonts, images or client-side dependencies.',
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
      primary={{ label: 'Browse the gallery', href: '/gallery/' }}
      secondary={{ label: 'View on GitHub', href: GITHUB_URL, external: true }}
      stats={[
        { value: '96', label: 'chart types' },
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

    <CTA
      title="Ready to render charts locally?"
      description="Browse every chart type rendered live in your browser, or inspect the Rust core and adapt the JSON API for your own application."
      primary={{ label: 'Browse the gallery', href: '/gallery/' }}
      secondary={{ label: 'View on GitHub', href: GITHUB_URL, external: true }}
    />
  </main>
);

export default HomePage;
