import type { Metadata, NextPage } from 'next';
import FootballGallery from '@/components/FootballGallery';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Football gallery',
  description:
    'Football formations rendered live in your browser — one team on the pitch or two mirrored sides, from classic hyphenated line notation like 4-4-2 or 4-2-3-1.',
  alternates: { canonical: '/gallery/football/' },
};

const FootballGalleryPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Football formations."
          description="One team attacking across the full pitch, or two sides mirrored in their own halves — rendered live by WebAssembly from hyphenated line notation. Open any card for a full-size render and its payload contract."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <FootballGallery />
      </div>
    </section>
  </main>
);

export default FootballGalleryPage;
