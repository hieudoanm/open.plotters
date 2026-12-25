import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Maps playground',
  description:
    'Geographic chart rendering for OpenPlotters — the map chart kind is being built in the Rust core and will appear here automatically.',
  alternates: { canonical: '/playground/maps/' },
};

const MapsPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Map charts."
          description="Geographic rendering is in progress in the Rust core. When a map chart kind ships, it shows up on this page with no changes needed here."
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
