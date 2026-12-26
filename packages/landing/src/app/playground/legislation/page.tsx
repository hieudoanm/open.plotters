import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Legislation playground',
  description:
    'Render legislative assembly charts live in your browser — hemicycle, Westminster benches, horseshoe, seat grid and waffle layouts — one mark per seat, party grouping and majority thresholds from the Rust core via WebAssembly.',
  alternates: { canonical: '/playground/legislation/' },
};

const LegislationPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Legislative chamber layouts."
          description="Five chamber layouts — semicircular hemicycle, Westminster benches, horseshoe, rectangular seat grid and seat waffle — one mark per seat. Switch tabs to compare built-in chamber examples rendered locally."
        />
      </div>
    </section>
    <section className="pb-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <Playground scope="assembly" />
      </div>
    </section>
  </main>
);

export default LegislationPlaygroundPage;
