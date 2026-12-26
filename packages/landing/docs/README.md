# OpenPlotters documentation

OpenPlotters turns a JSON chart specification into a self-contained SVG
document. The same Rust core (`plotters-core`, library name `plot`) runs
natively, in Python through `open-plotters`, and in the browser through the
`@open.plotters/wasm` package.

## Getting started

- [Installation](getting-started/installation.md) — add the Rust crate, Python
  package or WASM package to your project.
- [Quickstart](getting-started/quickstart.md) — render your first chart in Rust,
  JavaScript and Python.

## Concepts

- [Chart specification](concepts/chart-spec.md) — the JSON format every chart
  shares: `type`, `theme`, labels, dimensions and kind-specific payloads.
- [Rendering model](concepts/rendering.md) — validation, layout, geometry and
  deterministic SVG output.

## Guides

- [Chart types](guides/chart-types.md) — all 78 kinds, their payloads and
  aliases.
- [WASM API](guides/wasm-api.md) — `render`, `render_diagnostic`, `chart_types`,
  `example_chart`, `map_catalog`, `map_regions`, `example_map`.
- [Rust API](guides/rust-api.md) — `render`, `render_json`, `RenderOutput` and
  error handling.
- [Python API](guides/python-api.md) — dict-based rendering through the
  `open-plotters` package.

## Live demo

The [playground](https://hieudoanm.github.io/open.plotters/playground/) renders
every built-in chart in your browser with no server calls — a good place to
compare chart types and inspect atlas region ids before writing code.
