# OpenPlotters

OpenPlotters is an open-source charting library written in Rust. Describe a
chart as a JSON specification and get a self-contained SVG document — from a
native Rust crate or from the browser via WebAssembly.

- **Site**: https://hieudoanm.github.io/open.plotters/
- **Playground**: https://hieudoanm.github.io/open.plotters/playground/
- **License**: MIT

## Features

- **Fifteen chart types** — line, area, bar, column, pie, donut, scatter,
  bubble, histogram, boxplot, heatmap, radar, map, parliament and congress.
- **One JSON spec** — `type`, `theme`, labels and series in, one
  self-contained `<svg>` document out. No canvas, no DOM required.
- **Runs anywhere** — pure Rust core compiles to native and
  `wasm32-unknown-unknown`; output is byte-identical on every platform.
- **Embedded world atlas** — 226 outline/hexagon SVG maps are compressed
  into the core for offline choropleth and region-coloring charts.
- **WASM package** — `@open.plotters/wasm` exposes `render`,
  `render_diagnostic`, `chart_types`, `example_chart` and `map_catalog` to
  JavaScript.
- **Deterministic** — no clocks, no randomness; golden-test friendly.
- **Minimal dependencies** — the core crate uses serde for JSON and a small
  pure-Rust deflate implementation for embedded map assets.

## Repository layout

```text
open.plotters/
├── crates/
│   ├── plotters-core/   # `plot` library — models, layout, SVG renderers
│   └── plotters-wasm/   # wasm-bindgen bindings + @open.plotters/wasm package
├── packages/
│   └── landing/         # Next.js static-export site → GitHub Pages
├── docs/                # numbered product/engineering specification
└── assets/              # branding SVG sources + generated PNGs
```

## Quick start

Rust:

```rust
let output = plot::render_json(spec_json)?;
std::fs::write("chart.svg", output.svg)?;
```

JavaScript:

```bash
pnpm install
pnpm --filter @open.plotters/wasm build:wasm
```

```ts
import { render } from '@open.plotters/wasm';

const output = JSON.parse(render(specJson)); // exports return JSON strings
element.innerHTML = output.svg;
```

Or open the [playground](https://hieudoanm.github.io/open.plotters/playground/)
and render a chart without writing any code.

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build -p plotters-core -p plotters-wasm --target wasm32-unknown-unknown
pnpm install && pnpm build
```

`make check` runs the full Rust + landing verification suite.

## Documentation

- [Docs site](https://hieudoanm.github.io/open.plotters/docs/) —
  installation, quickstart, chart spec, rendering model, chart types, WASM
  and Rust API references.
- `docs/` — numbered product/engineering specification.
- Per-package conventions live in each package's `AGENTS.md`.
