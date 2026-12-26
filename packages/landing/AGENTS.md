# AGENTS.md — packages/landing

Next.js 16 static-export site for OpenPlotters: marketing home, a live
WASM-powered chart galleries (`/gallery/`), and a Markdown-driven docs section
(`/docs/`). Deployed to GitHub Pages at
`https://hieudoanm.github.io/open.plotters/`.

## Commands

```bash
pnpm install
pnpm --filter @open.plotters/wasm build:wasm   # required once; generates crates/plotters-wasm/pkg/
pnpm dev          # local dev server
pnpm format       # prettier --write
pnpm lint
pnpm typecheck
pnpm test:coverage  # vitest with enforced 80% coverage thresholds
pnpm build        # static export -> out/
pnpm e2e:screenshots  # render out/ into screenshots/*.png
```

## Structure

- `src/app/` — routes: `/`, `/gallery/`, `/docs/[[...slug]]`, plus
  `robots.ts`/`sitemap.ts`/`manifest.ts`/`api/search-index`
- `src/components/molecules/` — shared Navbar/Hero/Features/CTA/Footer/
  Terminal/ThemeToggle/DocsSearch (shared contract with sibling `open.*`
  landings — pass content via props, do not fork)
- `src/components/KindGallery.tsx` and `src/components/MapGallery.tsx` — client
  components that dynamic-import `@open.plotters/wasm` and render searchable
  live chart galleries
- `src/lib/` — `docs.ts` (Markdown → HTML + search index), `site.ts`,
  `sections.ts`, `paths.ts`
- `docs/` — documentation pages rendered by the docs engine
- `public/` — `llms.txt`, `llms-full.txt`, `index.md`, `humans.txt`, branding
  synced from `assets/`
- `e2e/screenshots.mjs` — Playwright captures of every route

## Conventions

- `output: "export"` stays enabled; production `basePath` is `/open.plotters`.
- DaisyUI themes are `plotters-light`/`plotters-dark`; buttons are fully rounded
  monochrome pills.
- WASM exports return **JSON strings** — always `JSON.parse` the result of
  `render`/`render_diagnostic`/`chart_types`/`example_chart`/`map_catalog`/
  `map_regions`/`example_map`.
- Docs internal links must be relative `.md` links (the docs engine rewrites
  them); links escaping `docs/` resolve to the GitHub blob. Absolute site links
  need the full `https://hieudoanm.github.io/open.plotters/` URL.
- SVG injected via `dangerouslySetInnerHTML` must come from the WASM renderer
  (escaped, script-free) — never from raw user HTML.
- SEO/GEO metadata covers `sitemap.ts`, `robots.ts`, `manifest.ts`,
  `public/{humans,llms,llms-full}.txt`, and Markdown alternates in
  `public/index.md`; keep them synchronized with route and copy changes.
- `e2e/screenshots.mjs` renders the production export with Playwright into
  `screenshots/`; regenerate those PNGs after intentional visual changes.

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may
all differ from your training data. Read the relevant guide in
`node_modules/next/dist/docs/` (resolved from this file's directory; in
monorepos the `next` package may not be visible from the repo root) before
writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at
`node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a
diff only re-creates the uncommitted change; committing it with your work keeps
the tree clean.

<!-- END:nextjs-agent-rules -->

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during
`next dev` or `next build` are part of the `experimental.agentUpgrade` workflow.
Follow these reminders' instructions while respecting user instructions
declining upgrades.

<!-- END:nextjs-agent-upgrade -->
