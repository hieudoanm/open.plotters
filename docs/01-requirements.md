# 01 — Requirements

## Functional

- Parse a JSON `ChartSpec` and render SVG for 27 chart kinds — 24 general
  statistical kinds plus geographic and legislative charts
- Support `light` and `dark` themes
- Return structured errors for invalid specs — never panic on user input
- Expose the same chart-spec contract to Rust, JavaScript (WASM) and Python
- Produce self-contained SVG (inline colours/geometry, escaped text)
- Embed the map atlas so geographic charts work offline, including first-level
  province/state/prefecture regions where present in country geometry

## Non-functional

- Deterministic: identical spec → identical SVG bytes
- `wasm32-unknown-unknown` compatible: no threads, render-path I/O, clock or RNG
  in `plotters-core`
- Minimal dependencies (serde/serde_json plus pure-Rust deflate in the core)
- Fast enough for interactive chart switching in the playground

## Platform

- Rust stable (edition 2024), `wasm32-unknown-unknown` target
- Python 3.11+ with maturin/PyO3 (`abi3-py311`)
- Node 26 + pnpm 12 for the landing/wasm packages
- GitHub Pages for the static site
