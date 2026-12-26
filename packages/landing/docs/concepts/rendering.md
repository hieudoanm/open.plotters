# Rendering model

`plotters-core` is deliberately small and deterministic. A render call moves
through four stages:

1. **Parse** — `render_json` deserializes the JSON spec into `ChartSpec` with
   serde. Malformed JSON returns a readable `String` error.
2. **Validate** — the kind's renderer checks its payload (non-empty series or
   values, finite numbers, matching heatmap dimensions, known map regions,
   positive dimensions). Failures are returned, not panicked.
3. **Layout** — scales, ticks, geometry and color assignment are computed in
   pure functions. There are no clocks, no randomness and no render-path I/O, so
   the same spec produces byte-identical SVG on every platform — which makes
   golden tests and visual diffs practical.
4. **Emit** — a single self-contained `<svg>` document is built by string
   concatenation. No external fonts, images, CSS or scripts are referenced; the
   document drops into any HTML page, Markdown file or print pipeline.
5. **Animate (optional)** — when the spec carries an `animation` field, the
   emitted body is scanned for graphical primitives, which are annotated with
   staggered `animation-delay`s, and a `<style>` block with the keyframes is
   embedded. Still fully declarative and deterministic — no JavaScript — and
   static contexts simply show the finished chart.

## Themes

`theme: "light"` and `theme: "dark"` select from two built-in palettes in
`src/svg.rs`. Colors are fixed inside the SVG rather than inherited from the
host page, so choose the theme that matches the surface the SVG will live on.

## Where code lives

- `src/model.rs` — `ChartKind`, `ThemeName`, spec and catalog types
- `src/lib.rs` — public API, kind dispatch and built-in examples
- `src/render.rs` — shared validation, scales, ticks, axes and legends
- `src/charts/` — one module per statistical chart family
- `src/maps/` + `build.rs` — embedded atlas catalog, compressed SVG assets and
  the geographic map renderer
- `src/legislation/` — assembly seating renderers (hemicycle, Westminster
  benches, horseshoe, seat grid, seat waffle)
- `src/svg.rs` — SVG element helpers, themes and color utilities shared by all
  renderers
- `src/animation.rs` — the CSS-keyframe post-processor behind `animation`

The WASM and Python crates add no rendering logic — they are thin adapters that
forward JSON strings to the core and serialize the result back.
