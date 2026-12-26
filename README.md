# OpenPlotters

OpenPlotters is an open-source charting library written in Rust. Describe a
chart as a JSON specification and get a self-contained SVG document — from a
native Rust crate, Python, or the browser via WebAssembly.

- **Site**: https://hieudoanm.github.io/open.plotters/
- **Playground**: https://hieudoanm.github.io/open.plotters/playground/
- **License**: MIT

## Features

- **72 statistical chart types** — XY, categorical, grouped/stacked,
  distribution, matrix, flow and part-to-whole charts, plus geographic maps and
  legislative layouts.
- **One JSON spec** — `type`, `theme`, `palette`, `colors`, labels and series
  in, one self-contained `<svg>` document out. No canvas, no DOM required.
- **Optional declarative animation** — `"animation": {}` embeds CSS keyframes
  in the SVG: lines draw themselves in, bars grow from the baseline, everything
  else fades in a staggered cascade. No JavaScript — it plays even inside
  `<img>` embeds, and static contexts show the finished chart.
- **Runs anywhere** — pure Rust core compiles to native and
  `wasm32-unknown-unknown`; output is byte-identical on every platform.
- **Embedded world atlas** — a 226-entry atlas of outline and hexagon SVG maps
  is compressed into the core for offline choropleth and region-coloring charts.
  Country outlines expose first-level province/state/prefecture regions through
  `map_regions`.
- **WASM package** — `@open.plotters/wasm` exposes rendering, chart metadata,
  examples, map catalog and country-region discovery to JavaScript.
- **Python SDK** — `open-plotters` exposes the same dict-based API through
  PyO3/maturin bindings; `packages/data` exercises it as a data pipeline.
- **Deterministic** — no clocks, no randomness; golden-test friendly.
- **Minimal dependencies** — the core crate uses serde for JSON and a small
  pure-Rust deflate implementation for embedded map assets.

## Screenshots

| Chart gallery | Statistical charts |
| --- | --- |
| ![Chart gallery overview](packages/landing/screenshots/01-gallery.png) | ![Statistical chart types rendered as SVG](packages/landing/screenshots/02-gallery-charts.png) |
| **Legislative layouts** | **Geographic maps** |
| ![Legislative assembly layout charts](packages/landing/screenshots/03-gallery-legislation.png) | ![Choropleth and region-coloring map charts](packages/landing/screenshots/04-gallery-maps.png) |

## Repository layout

```text
open.plotters/
├── crates/
│   ├── plotters-core/   # `plot` library — models, layout, SVG renderers
│   ├── plotters-wasm/   # wasm-bindgen bindings + @open.plotters/wasm package
│   └── plotters-python/ # PyO3/maturin bindings packaged as open-plotters
├── packages/
│   ├── data/            # uv Python data pipeline and CLI smoke tests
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
import init, { render_diagnostic } from '@open.plotters/wasm';

await init();
const result = JSON.parse(render_diagnostic(specJson)); // exports return JSON strings
if (result.ok) element.innerHTML = result.output.svg;
```

Python:

```bash
cd crates/plotters-python
uv tool run maturin build --release --out dist
pip install dist/open_plotters-*.whl
```

```python
import plotters

output = plotters.render(spec)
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
cd packages/data && uv sync --reinstall-package open-plotters && uv run pytest
```

`make check` runs the full Rust + landing + Python data verification suite.

## License and attribution

Project code is MIT licensed. The embedded map atlas combines original MapSVG
exports with maps from [amCharts](https://www.amcharts.com/svg-maps/) (CC BY
4.0). The amCharts credit embedded in those SVGs is preserved in rendered map
output; keep it visible when presenting or redistributing those maps. Review
map-data licensing terms before commercial redistribution.

## Documentation

- [Docs site](https://hieudoanm.github.io/open.plotters/docs/) — installation,
  quickstart, chart spec, rendering model, chart types, WASM, Rust and Python
  API references.
- `docs/` — numbered product/engineering specification.
- Per-package conventions live in each package's `AGENTS.md`.
