# plotters-core

Pure Rust chart engine for
[OpenPlotters](https://github.com/hieudoanm/open.plotters). The crate is
published internally with library name `plot`: a JSON-compatible `ChartSpec`
goes in and a deterministic, self-contained SVG document comes out.

## API

```rust
let output = plot::render_json(spec_json)?; // RenderOutput { kind, width, height, svg }
let svg = plot::render(&spec)?;             // render an already typed ChartSpec
```

Useful metadata helpers:

- `plot::chart_types()` — all 51 chart kinds and payload hints
- `plot::example_chart(kind)` — ready-to-render example specs
- `plot::map_catalog()` — embedded outline/hexagon map metadata
- `plot::map_regions(code, variant)` — exact province/state/cartogram region ids
  and labels for one map geometry
- `plot::example_map(code, variant)` — deterministic region-level map specs

## Design

- No render-path filesystem, clock, randomness or threads; the same spec renders
  byte-identical SVG on native and `wasm32-unknown-unknown` targets.
- SVG is emitted directly as a self-contained document with no external assets.
- The world atlas under `assets/` is compressed into the crate by `build.rs`.
  The geometry is mirrored from the
  [open.vectors](https://github.com/hieudoanm/open.vectors) atlas, which
  combines original MapSVG exports with amCharts maps (CC BY 4.0). Embedded
  amCharts credits are preserved in rendered output and must not be stripped.

## Validation

```bash
cargo test -p plotters-core
cargo clippy -p plotters-core --all-targets -- -D warnings
cargo build -p plotters-core --target wasm32-unknown-unknown
```
