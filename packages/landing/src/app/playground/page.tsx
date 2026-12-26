import type { Metadata, NextPage } from 'next';
import Link from 'next/link';
import SectionHead from '@/components/molecules/SectionHead';
import { PiBank, PiChartLineUp, PiMapTrifold } from 'react-icons/pi';

export const metadata: Metadata = {
  title: 'Playground',
  description:
    'Render OpenPlotters charts live in your browser — pick a chart family, switch chart-type tabs, and compare built-in examples via WebAssembly.',
  alternates: { canonical: '/playground/' },
};

interface PlaygroundCard {
  href: string;
  title: string;
  description: string;
  icon: typeof PiChartLineUp;
}

const SECTIONS: PlaygroundCard[] = [
  {
    href: '/playground/charts/',
    title: 'Charts',
    description:
      'Seventy-two statistical kinds — XY, categorical, distribution, matrix, flow and part-to-whole charts sharing one JSON model.',
    icon: PiChartLineUp,
  },
  {
    href: '/playground/legislation/',
    title: 'Legislation',
    description:
      'Five assembly layouts — hemicycle, Westminster benches, horseshoe, seat grid and waffle, one mark per seat with party strength at a glance.',
    icon: PiBank,
  },
  {
    href: '/playground/maps/',
    title: 'Maps',
    description:
      'Browse every country outline in the embedded atlas as a live-rendered gallery — search, filter by continent, and inspect province, state and prefecture-level regions.',
    icon: PiMapTrifold,
  },
];

const PlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Chart playground."
          description="Every chart below is rendered in your browser by @open.plotters/wasm — the same Rust core that powers the crate, compiled to WebAssembly. Pick a family, then switch chart-type tabs."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto grid w-full max-w-6xl gap-6 px-5 sm:grid-cols-2 lg:grid-cols-3">
        {SECTIONS.map(({ href, title, description, icon: Icon }) => (
          <Link
            key={href}
            href={href}
            className="card border-base-300 bg-base-100 hover:border-primary/60 group border p-6 no-underline transition-colors">
            <div className="bg-primary/10 text-primary mb-4 flex h-11 w-11 items-center justify-center rounded-lg">
              <Icon className="h-6 w-6" />
            </div>
            <h2 className="text-base-content m-0 text-lg font-semibold">
              {title}
            </h2>
            <p className="text-base-content/60 mt-2 text-sm">{description}</p>
            <span className="text-primary mt-4 inline-block text-sm font-semibold">
              Open playground →
            </span>
          </Link>
        ))}
      </div>
    </section>
  </main>
);

export default PlaygroundPage;
