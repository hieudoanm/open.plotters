import type { Metadata, NextPage } from 'next';
import Link from 'next/link';
import SectionHead from '@/components/molecules/SectionHead';
import { PiBank, PiChartLineUp, PiMapTrifold, PiSoccerBall } from 'react-icons/pi';

export const metadata: Metadata = {
  title: 'Gallery',
  description:
    'Browse every OpenPlotters chart live in your browser — searchable galleries of statistical charts, assembly layouts, football formations and geographic maps rendered via WebAssembly.',
  alternates: { canonical: '/gallery/' },
};

interface GalleryCard {
  href: string;
  title: string;
  description: string;
  icon: typeof PiChartLineUp;
}

const SECTIONS: GalleryCard[] = [
  {
    href: '/gallery/charts/',
    title: 'Charts',
    description:
      'Seventy-two statistical kinds — XY, categorical, distribution, matrix, flow and part-to-whole charts sharing one JSON model.',
    icon: PiChartLineUp,
  },
  {
    href: '/gallery/legislation/',
    title: 'Legislation',
    description:
      'Five assembly layouts — hemicycle, Westminster benches, horseshoe, seat grid and waffle, one mark per seat with party strength at a glance.',
    icon: PiBank,
  },
  {
    href: '/gallery/football/',
    title: 'Football',
    description:
      'Team formations on a football pitch — one side attacking across the full field or two teams mirrored in their own halves, from notation like 4-4-2.',
    icon: PiSoccerBall,
  },
  {
    href: '/gallery/maps/',
    title: 'Maps',
    description:
      'Browse every country outline in the embedded atlas as a live-rendered gallery — search, filter by continent, and inspect province, state and prefecture-level regions.',
    icon: PiMapTrifold,
  },
];

const GalleryPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Chart gallery."
          description="Everything below is rendered in your browser by @open.plotters/wasm — the same Rust core that powers the crate, compiled to WebAssembly. Pick a family, then search and filter the live galleries."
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
            <Icon className="text-primary h-7 w-7" />
            <h2 className="text-base-content mt-4 text-lg font-bold">
              {title}
            </h2>
            <p className="text-base-content/70 mt-2 text-sm">{description}</p>
          </Link>
        ))}
      </div>
    </section>
  </main>
);

export default GalleryPage;
