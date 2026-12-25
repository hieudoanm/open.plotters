# 04 — Architecture

## Crates

- `plotters-core` (`plot`) — pure library. `src/model.rs` (spec types),
  `src/charts/` (renderers: `xy`, `categorical`, `circular`, `distribution`,
  `heatmap`, `radar`, `map`, `assembly`), `src/maps.rs` (embedded atlas
  catalog/asset decompression), `src/svg.rs` (SVG builder + colours),
  `src/render.rs` (shared layout), `src/lib.rs` (dispatch + examples).
- `plotters-wasm` (`plotters-wasm`) — thin `#[wasm_bindgen]` layer over the
  core; returns JSON strings.

## Packages

- `@open.plotters/wasm` — pnpm wrapper for `pkg/` (wasm-bindgen output).
- `@open.plotters/landing` — Next.js static export; playground dynamic-
  imports the wasm package client-side.

## Data flow

JSON spec → `serde` parse → `ChartSpec` → `ChartKind` dispatch → renderer →
`Svg` builder → `<svg>` string → (WASM) JSON string to JS. Map SVGs are
compressed at compile time by `plotters-core/build.rs` and decompressed in
memory only for the map being rendered.
