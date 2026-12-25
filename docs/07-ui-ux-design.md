# 07 — UI/UX design

The landing follows the shared `open.*` visual language: monochrome DaisyUI
themes (`plotters-light`/`plotters-dark`), fully rounded pill buttons,
Inter type, dense layouts.

- `/` — hero with a static SVG preview, features grid, install terminal,
  pipeline explainer, FAQ + JSON-LD.
- `/playground/` — chart-type tabs, live SVG preview, editable JSON spec;
  WASM loads client-side only (`ssr: false`).
- `/docs/` — sidebar nav, TOC, prev/next, full-text search.

Charts themselves are renderer output, not themed UI — the spec's `theme`
field (`light`/`dark`) controls chart colours independently of the site theme.
