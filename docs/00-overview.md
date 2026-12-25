# 00 — Overview

## Vision

One small, open-source library that turns a JSON chart specification into a
self-contained SVG document — usable from Rust natively and from JavaScript
via WebAssembly.

## Problem

Charting in the browser usually means a runtime: canvas, a DOM library, a
framework. Server-side rendering means a heavy dependency tree. Neither is
friendly to deterministic tests, tiny binaries, or "render a chart and diff
the output" workflows.

## Solution

`plotters-core` (library name `plot`) — a pure Rust crate where:

- a `ChartSpec` JSON describes kind, theme, labels and data
- `render`/`render_json` dispatch to one of fourteen SVG renderers
- output is a single self-contained `<svg>` document, byte-identical on
  every platform

`plotters-wasm` exposes the same core to JavaScript as `@open.plotters/wasm`.
`packages/landing` demonstrates it live in the browser playground.

## Non-goals

- No canvas/WebGL rendering — output is SVG only
- No interactivity inside charts (tooltips, zoom) — compose that in the host
- No data fetching, no CSV/JSON data loaders
- No crates.io publishing yet (source-only)
