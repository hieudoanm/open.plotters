import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Maps playground',
  description:
    'Render geographic charts live in your browser — outline maps and hexagon cartograms from the embedded OpenPlotters atlas via WebAssembly.',
  alternates: { canonical: '/playground/maps/' },
};

const MapsPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Map charts."
          description="Pick regions by identifier, then color them explicitly or interpolate numeric values across the embedded outline and hexagon map variants."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <Playground scope="maps" />
      </div>
    </section>
  </main>
);

export default MapsPlaygroundPage;
