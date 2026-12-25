import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Charts playground',
  description:
    'Render the twelve essential OpenPlotters chart types live in your browser — line, area, bar, column, pie, donut, scatter, bubble, histogram, boxplot, heatmap and radar.',
  alternates: { canonical: '/playground/charts/' },
};

const ChartsPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Essential charts."
          description="Switch between chart-type tabs to compare built-in examples — every preview is rendered locally by the Rust core compiled to WebAssembly."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <Playground scope="basic" />
      </div>
    </section>
  </main>
);

export default ChartsPlaygroundPage;
