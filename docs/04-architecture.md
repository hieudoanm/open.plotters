# 04 — Architecture

## Crates

- `plotters-core` (`plot`) — pure library. `src/model.rs` (spec types),
  `src/charts/` (statistical renderers: `xy`, `streamgraph`, `categorical`,
  `lollipop`, `circular`, `polar_area`, `radial_bar`, `distribution`, `flow`,
  `gauge`, `heatmap`, `hierarchy`, `matrix`, `radar`), `src/maps/` (embedded
  atlas catalog/asset decompression and the geographic renderer),
  `src/legislation/` (hemicycle and opposing-bench renderers), `src/svg.rs` (SVG
  builder + colours), `src/render.rs` (shared layout), `src/lib.rs` (dispatch +
  examples).
- `plotters-wasm` (`plotters-wasm`) — thin `#[wasm_bindgen]` layer over the
  core; returns JSON strings.
- `plotters-python` (`plotters`) — PyO3/maturin bindings; JSON strings cross the
  FFI boundary and the Python wrapper converts them to dicts.

## Packages

- `@open.plotters/wasm` — pnpm wrapper for `pkg/` (wasm-bindgen output).
- `@open.plotters/landing` — Next.js static export; playground dynamic- imports
  the wasm package client-side.
- `plotters-data` — uv-managed Python package/CLI used to validate the Python
  SDK from a consumer’s perspective.

## Data flow

JSON spec → `serde` parse → `ChartSpec` → `ChartKind` dispatch → renderer →
`Svg` builder → `<svg>` string → (WASM/Python) JSON string to the host language.
Map SVGs are compressed at compile time by `plotters-core/build.rs` and
decompressed in memory only for the map being rendered.
