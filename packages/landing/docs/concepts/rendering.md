# Rendering model

`plotters-core` is deliberately small and deterministic. A render call moves
through four stages:

1. **Parse** — the JSON spec is deserialized into `ChartSpec`.
2. **Validate** — the kind's payload is checked (non-empty series, matching
   label counts, positive dimensions). Failures return a `PlotError` with a
   human-readable message instead of panicking.
3. **Layout** — scales, ticks, geometry and color assignment are computed in
   pure functions. There are no clocks, no randomness and no I/O, so the same
   spec produces byte-identical SVG on every platform — which makes golden tests
   and visual diffs practical.
4. **Emit** — a single self-contained `<svg>` document is built by string
   concatenation. No external fonts, images, CSS or scripts are referenced; the
   document drops into any HTML page, Markdown file or print pipeline.

## Themes

`theme: "light"` and `theme: "dark"` select from two built-in palettes in
`theme.rs`. Colors are fixed per theme, so charts remain readable when the host
page switches its own color scheme — pick the theme that matches the surface the
SVG will live on.

## Where code lives

- `src/model.rs` — `ChartKind`, `ThemeName`, spec types
- `src/spec.rs` — JSON deserialization and validation entry points
- `src/scale.rs` — linear/category scales and tick generation
- `src/charts/` — one module per chart family
- `src/svg.rs` — SVG element helpers shared by all renderers
- `src/render.rs` — `render` / `render_json` dispatch

The WASM crate adds no rendering logic — it is a thin `wasm-bindgen` adapter
that forwards JSON strings to the core and serializes the result back.
