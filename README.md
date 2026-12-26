# OpenPlotters

OpenPlotters is an open-source charting library written in Rust. Describe a
chart as a JSON specification and get a self-contained SVG document — from a
native Rust crate, Python, or the browser via WebAssembly.

- **Site**: https://hieudoanm.github.io/open.plotters/
- **Gallery**: https://hieudoanm.github.io/open.plotters/gallery/
- **License**: MIT

## Features

- **72 statistical chart types** — XY, categorical, grouped/stacked,
  distribution, matrix, flow and part-to-whole charts, plus geographic maps,
  legislative layouts and football formations.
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
- **Thirty-six built-in themes** — from `light`/`dark` and the canonical
  editor themes (`dracula`, `nord`, `gruvbox`, `monokai`, `tokyo_night`,
  `rose_pine`, `one_dark`, `kanagawa`, `everforest`, `palenight`,
  `github_dark`, both solarized flavors) to publication looks (`ggplot`,
  `tableau`, `seaborn`, `ft`, `economist`, `fivethirtyeight`, `excel`,
  `material`) and purpose-built palettes (`colorblind` carries Okabe–Ito,
  `high_contrast` maximizes ink separation) — every theme restyles both the
  chart chrome and the data palette; a spec's own `palette`/`colors` always
  win.
- **Deterministic** — no clocks, no randomness; golden-test friendly.
- **Minimal dependencies** — the core crate uses serde for JSON and a small
  pure-Rust deflate implementation for embedded map assets.

## Themes

One line chart rendered in each of the thirty-six built-in themes — the
series colors come from the theme palette, the chrome from the theme colors:

| light | dark | solarized |
| --- | --- | --- |
| ![light theme](packages/data/figures/png/themes/light.png) | ![dark theme](packages/data/figures/png/themes/dark.png) | ![solarized theme](packages/data/figures/png/themes/solarized.png) |
| **solarized light** | **ggplot** | **tableau** |
| ![solarized light theme](packages/data/figures/png/themes/solarized_light.png) | ![ggplot theme](packages/data/figures/png/themes/ggplot.png) | ![tableau theme](packages/data/figures/png/themes/tableau.png) |
| **seaborn** | **vivid** | **pastel** |
| ![seaborn theme](packages/data/figures/png/themes/seaborn.png) | ![vivid theme](packages/data/figures/png/themes/vivid.png) | ![pastel theme](packages/data/figures/png/themes/pastel.png) |
| **noir** | **corporate** | **retro** |
| ![noir theme](packages/data/figures/png/themes/noir.png) | ![corporate theme](packages/data/figures/png/themes/corporate.png) | ![retro theme](packages/data/figures/png/themes/retro.png) |
| **neon** | **dracula** | **nord** |
| ![neon theme](packages/data/figures/png/themes/neon.png) | ![dracula theme](packages/data/figures/png/themes/dracula.png) | ![nord theme](packages/data/figures/png/themes/nord.png) |
| **gruvbox** | **monokai** | **tokyo night** |
| ![gruvbox theme](packages/data/figures/png/themes/gruvbox.png) | ![monokai theme](packages/data/figures/png/themes/monokai.png) | ![tokyo night theme](packages/data/figures/png/themes/tokyo_night.png) |
| **rosé pine** | **catppuccin** | **ocean** |
| ![rosé pine theme](packages/data/figures/png/themes/rose_pine.png) | ![catppuccin theme](packages/data/figures/png/themes/catppuccin.png) | ![ocean theme](packages/data/figures/png/themes/ocean.png) |
| **forest** | **sunset** | **colorblind** |
| ![forest theme](packages/data/figures/png/themes/forest.png) | ![sunset theme](packages/data/figures/png/themes/sunset.png) | ![colorblind theme](packages/data/figures/png/themes/colorblind.png) |
| **one dark** | **kanagawa** | **everforest** |
| ![one dark theme](packages/data/figures/png/themes/one_dark.png) | ![kanagawa theme](packages/data/figures/png/themes/kanagawa.png) | ![everforest theme](packages/data/figures/png/themes/everforest.png) |
| **palenight** | **github dark** | **high contrast** |
| ![palenight theme](packages/data/figures/png/themes/palenight.png) | ![github dark theme](packages/data/figures/png/themes/github_dark.png) | ![high contrast theme](packages/data/figures/png/themes/high_contrast.png) |
| **ft** | **economist** | **fivethirtyeight** |
| ![ft theme](packages/data/figures/png/themes/ft.png) | ![economist theme](packages/data/figures/png/themes/economist.png) | ![fivethirtyeight theme](packages/data/figures/png/themes/fivethirtyeight.png) |
| **excel** | **material** | **candy** |
| ![excel theme](packages/data/figures/png/themes/excel.png) | ![material theme](packages/data/figures/png/themes/material.png) | ![candy theme](packages/data/figures/png/themes/candy.png) |

Pick one with `"theme": "retro"` in the spec; the engine exposes the full
theme metadata through `themes()` in Rust, WASM and Python for building
pickers. Figures regenerate with `render-themes.py` in `packages/data`.

## Screenshots

| Chart gallery | Statistical charts |
| --- | --- |
| ![Chart gallery overview](packages/landing/screenshots/01-gallery.png) | ![Statistical chart types rendered as SVG](packages/landing/screenshots/02-gallery-charts.png) |
| **Legislative layouts** | **Football formations** |
| ![Legislative assembly layout charts](packages/landing/screenshots/03-gallery-legislation.png) | ![Football formation diagrams](packages/landing/screenshots/04-gallery-football.png) |
| **Geographic maps** | |
| ![Choropleth and region-coloring map charts](packages/landing/screenshots/05-gallery-maps.png) | |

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
