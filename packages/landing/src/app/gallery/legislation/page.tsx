import type { Metadata, NextPage } from 'next';
import KindGallery from '@/components/KindGallery';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Legislation gallery',
  description:
    'All five OpenPlotters assembly layouts rendered live in your browser — hemicycle, Westminster benches, horseshoe, seat grid and seat waffle, one mark per seat.',
  alternates: { canonical: '/gallery/legislation/' },
};

const LegislationGalleryPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Assembly layouts."
          description="Five legislative seating layouts rendered live by WebAssembly — one mark per seat, party grouping and majority control readable at a glance. Open any card for a full-size render."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <KindGallery scope="assembly" />
      </div>
    </section>
  </main>
);

export default LegislationGalleryPage;
