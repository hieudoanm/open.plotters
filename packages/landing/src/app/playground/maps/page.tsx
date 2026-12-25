import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Maps playground',
  description:
    'Render geographic charts live in your browser — country outlines with province/state-level regions and hexagon cartograms from the embedded OpenPlotters atlas.',
  alternates: { canonical: '/playground/maps/' },
};

const MapsPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Map charts."
          description="Explore built-in regional coloring and numeric interpolation examples across country outline subdivisions and hexagon map variants."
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
