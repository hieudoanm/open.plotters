# OpenPlotters documentation

OpenPlotters turns a JSON chart specification into a self-contained SVG
document. The same Rust core (`plotters-core`, library name `plot`) runs
natively and in the browser through the `@open.plotters/wasm` package.

## Getting started

- [Installation](getting-started/installation.md) — add the crate or the WASM
  package to your project.
- [Quickstart](getting-started/quickstart.md) — render your first chart in Rust
  and in JavaScript.

## Concepts

- [Chart specification](concepts/chart-spec.md) — the JSON format every chart
  shares: `type`, `theme`, labels, dimensions and kind-specific payloads.
- [Rendering model](concepts/rendering.md) — validation, layout, geometry and
  deterministic SVG output.

## Guides

- [Chart types](guides/chart-types.md) — all fourteen kinds, their payloads and
  aliases.
- [WASM API](guides/wasm-api.md) — `render`, `render_diagnostic`, `chart_types`,
  `example_chart`.
- [Rust API](guides/rust-api.md) — `render`, `render_json`, `RenderOutput` and
  error handling.

## Live demo

The [playground](/playground/) renders every built-in chart in your browser with
no server calls — a good place to prototype a spec before writing code.
