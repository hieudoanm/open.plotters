# 00 — Overview

## Vision

One small, open-source library that turns a JSON chart specification into a
self-contained SVG document — usable from Rust natively, Python, and JavaScript
via WebAssembly.

## Problem

Charting in the browser usually means a runtime: canvas, a DOM library, a
framework. Server-side rendering means a heavy dependency tree. Neither is
friendly to deterministic tests, tiny binaries, or "render a chart and diff the
output" workflows.

## Solution

`plotters-core` (library name `plot`) — a pure Rust crate where:

- a `ChartSpec` JSON describes kind, theme, labels and data
- `render`/`render_json` dispatch to a renderer for one of 27 chart kinds
- output is a single self-contained `<svg>` document, byte-identical on every
  platform

`plotters-wasm` exposes the same core to JavaScript as `@open.plotters/wasm`.
`plotters-python` exposes it to Python as `open-plotters`. `packages/landing`
demonstrates it live in the browser playground, while `packages/data` provides a
small Python data pipeline and executable smoke tests.

## Non-goals

- No canvas/WebGL rendering — output is SVG only
- No chart interactivity such as tooltips or zoom — compose that in the host
  (required map-attribution hyperlinks are preserved)
- No data fetching, no CSV/JSON data loaders
- No crates.io or PyPI publishing yet (source-only)
