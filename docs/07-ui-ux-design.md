# 07 — UI/UX design

The landing follows the shared `open.*` visual language: monochrome DaisyUI
themes (`plotters-light`/`plotters-dark`), fully rounded pill buttons, Inter
type, dense layouts.

- `/` — minimal landing: hero with a static SVG preview, a compact feature
  grid and a CTA linking into the galleries.
- `/gallery/` — hub linking to three focused renderers: `/gallery/charts/`
  (the 72 statistical kinds), `/gallery/legislation/` (five assembly layouts) and `/gallery/maps/` (a searchable gallery of every country outline in the atlas, rendered live).
- Every gallery — a searchable grid of live-rendered cards; the charts
  gallery adds chart-family filter pills, the maps gallery continent filters.
  Opening a card shows a full-size render with its payload contract or region
  ids. WASM initializes client-side before any export is called.
- `/docs/` — sidebar nav, TOC, prev/next, full-text search.

Charts themselves are renderer output, not themed UI — the spec's `theme` field
(`light`/`dark`) controls chart colours independently of the site theme.
