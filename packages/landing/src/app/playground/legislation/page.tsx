import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Legislation playground',
  description:
    'Render hemicycle and opposing-bench legislative charts live in your browser — one dot per seat, party grouping and majority thresholds from the Rust core via WebAssembly.',
  alternates: { canonical: '/playground/legislation/' },
};

const LegislationPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Legislative chamber layouts."
          description="Hemicycle charts use semicircular chamber rows; opposing-bench charts split government and opposition into facing rows. Switch tabs to compare built-in chamber examples rendered locally."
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
