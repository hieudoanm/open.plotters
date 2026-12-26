import type { MetadataRoute } from 'next';
import { getDocPages } from '@/lib/docs';
import { SITE_URL } from '@/lib/site';

export const dynamic = 'force-static';

const sitemap = (): MetadataRoute.Sitemap => [
  { url: SITE_URL, changeFrequency: 'weekly', priority: 1 },
  { url: `${SITE_URL}gallery/`, changeFrequency: 'weekly', priority: 0.9 },
  {
    url: `${SITE_URL}gallery/charts/`,
    changeFrequency: 'weekly',
    priority: 0.9,
  },
  {
    url: `${SITE_URL}gallery/legislation/`,
    changeFrequency: 'weekly',
    priority: 0.9,
  },
  {
    url: `${SITE_URL}gallery/football/`,
    changeFrequency: 'weekly',
    priority: 0.8,
  },
  {
    url: `${SITE_URL}gallery/maps/`,
    changeFrequency: 'weekly',
    priority: 0.9,
  },
  ...getDocPages().map((page) => ({
    url: page.slug ? `${SITE_URL}docs/${page.slug}/` : `${SITE_URL}docs/`,
    changeFrequency: 'weekly' as const,
    priority: 0.8,
  })),
];

export default sitemap;
