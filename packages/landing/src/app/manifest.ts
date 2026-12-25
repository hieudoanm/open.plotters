import type { MetadataRoute } from 'next';
import { SITE_DESCRIPTION, SITE_NAME } from '@/lib/site';

export const dynamic = 'force-static';

const BASE = '/open.plotters';

const manifest = (): MetadataRoute.Manifest => ({
  name: `${SITE_NAME} — Rust and WebAssembly charts`,
  short_name: SITE_NAME,
  description: SITE_DESCRIPTION,
  id: `${BASE}/`,
  start_url: `${BASE}/`,
  scope: `${BASE}/`,
  display: 'standalone',
  background_color: '#ffffff',
  theme_color: '#111111',
  categories: ['utilities', 'developer tools'],
  icons: [
    { src: `${BASE}/favicon.ico`, sizes: 'any', type: 'image/x-icon' },
    {
      src: `${BASE}/logo.svg`,
      sizes: 'any',
      type: 'image/svg+xml',
      purpose: 'any',
    },
    {
      src: `${BASE}/icon-192.png`,
      sizes: '192x192',
      type: 'image/png',
      purpose: 'any',
    },
    {
      src: `${BASE}/icon-512.png`,
      sizes: '512x512',
      type: 'image/png',
      purpose: 'any',
    },
  ],
});

export default manifest;
