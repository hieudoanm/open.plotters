# 07 — UI/UX design

The landing follows the shared `open.*` visual language: monochrome DaisyUI
themes (`plotters-light`/`plotters-dark`), fully rounded pill buttons, Inter
type, dense layouts.

- `/` — hero with a static SVG preview, feature grid, live chart gallery, JSON
  schema explainer, build-pipeline section and CTA.
- `/playground/` — hub linking to three focused renderers: `/playground/charts/`
  (the 72 statistical kinds), `/playground/legislation/` (five assembly layouts) and `/playground/maps/` (a searchable gallery of every country outline in the atlas, rendered live).
- Chart and assembly playgrounds — chart-type tabs above a full-width live
  SVG preview of built-in examples; the maps playground instead shows a
  searchable live-rendered gallery card per country. WASM initializes
  client-side before any export is called.
- `/docs/` — sidebar nav, TOC, prev/next, full-text search.

Charts themselves are renderer output, not themed UI — the spec's `theme` field
(`light`/`dark`) controls chart colours independently of the site theme.
