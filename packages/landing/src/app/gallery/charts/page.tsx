import type { Metadata, NextPage } from 'next';
import KindGallery from '@/components/KindGallery';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Charts gallery',
  description:
    'All seventy-two OpenPlotters statistical chart types rendered live in your browser — search by name, filter by chart family, and inspect the payload each kind expects.',
  alternates: { canonical: '/gallery/charts/' },
};

const ChartsGalleryPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Statistical charts."
          description="Every statistical chart type in the engine, rendered live by WebAssembly — search by name or filter by family, then open any card for a full-size render and its payload contract."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <KindGallery scope="basic" />
      </div>
    </section>
  </main>
);

export default ChartsGalleryPage;
