import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import { BASE } from '@/lib/paths';
import {
  GITHUB_URL,
  OG_IMAGE_URL,
  SITE_DESCRIPTION,
  SITE_NAME,
  SITE_URL,
} from '@/lib/site';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('open-plotters-theme');if(!t){t='plotters-light';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });
const LOGO = `${BASE}/logo.svg`;

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: {
    default: 'open.plotters — Rust and WebAssembly charts',
    template: '%s — open.plotters',
  },
  description: SITE_DESCRIPTION,
  applicationName: SITE_NAME,
  keywords: [
    'charts',
    'data visualization',
    'SVG charts',
    'Rust',
    'WebAssembly',
    'parliament chart',
    'congress chart',
  ],
  authors: [{ name: 'hieudoan', url: 'https://github.com/hieudoanm' }],
  category: 'developer tools',
  alternates: { canonical: '/' },
  openGraph: {
    siteName: SITE_NAME,
    type: 'website',
    locale: 'en_US',
    title: 'open.plotters — Rust and WebAssembly charts',
    description: SITE_DESCRIPTION,
    url: SITE_URL,
    images: [
      {
        url: OG_IMAGE_URL,
        width: 1200,
        height: 630,
        alt: 'open.plotters chart engine',
      },
    ],
  },
  twitter: {
    card: 'summary_large_image',
    title: 'open.plotters — Rust and WebAssembly charts',
    description: SITE_DESCRIPTION,
    images: [OG_IMAGE_URL],
  },
  icons: {
    icon: [
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' },
      { url: `${BASE}/favicon.ico`, sizes: 'any' },
    ],
    apple: [{ url: `${BASE}/apple-touch-icon.png`, sizes: '180x180' }],
  },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@type': 'SoftwareApplication',
  name: SITE_NAME,
  applicationCategory: 'DeveloperApplication',
  operatingSystem: 'Any',
  url: SITE_URL,
  codeRepository: GITHUB_URL,
  description: SITE_DESCRIPTION,
  isAccessibleForFree: true,
  license: 'https://opensource.org/licenses/MIT',
  image: OG_IMAGE_URL,
  offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="plotters-light"
    suppressHydrationWarning
    className={`scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}>
    <body className="bg-base-100 text-base-content m-0 leading-relaxed">
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <Navbar
        name={SITE_NAME}
        logoSrc={LOGO}
        links={[
          { label: 'Features', href: '/#features' },
          { label: 'Demo', href: '/#demo' },
          { label: 'Docs', href: '/docs/' },
          { label: 'Schema', href: '/#schema' },
        ]}
        githubUrl={GITHUB_URL}
      />
      {children}
      <Footer
        name={SITE_NAME}
        tagline="Rust charts in WebAssembly · MIT licensed"
        githubUrl={GITHUB_URL}
      />
    </body>
  </html>
);

export default RootLayout;
