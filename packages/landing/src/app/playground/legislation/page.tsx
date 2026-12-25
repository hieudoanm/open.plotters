import type { Metadata, NextPage } from 'next';
import Playground from '@/components/Playground';
import SectionHead from '@/components/molecules/SectionHead';

export const metadata: Metadata = {
  title: 'Legislation playground',
  description:
    'Render parliament and congress hemicycle charts live in your browser — one dot per seat, party ordering and majority thresholds from the Rust core via WebAssembly.',
  alternates: { canonical: '/playground/legislation/' },
};

const LegislationPlaygroundPage: NextPage = () => (
  <main>
    <section className="pt-20 pb-10">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Assembly hemicycles."
          description="Parliament and congress charts allocate one dot per seat. Edit the parties payload and watch the hemicycle re-layout instantly."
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
