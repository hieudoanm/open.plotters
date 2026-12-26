import type { Metadata, NextPage } from 'next';
import MapGallery from '@/components/MapGallery';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Maps gallery',
  description:
    'Every country outline in the embedded OpenPlotters atlas rendered live in your browser — search and filter the gallery, then inspect province and state-level regions.',
  alternates: { canonical: '/playground/maps/' },
};

const MapsGalleryPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Map gallery."
          description="Two hundred-plus country and region outlines from the embedded atlas, each rendered live by WebAssembly — search by name or filter by continent, then open any card to inspect its subdivision region ids."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <MapGallery />
      </div>
    </section>
  </main>
);

export default MapsGalleryPage;
