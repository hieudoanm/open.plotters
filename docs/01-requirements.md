# 01 — Requirements

## Functional

- Parse a JSON `ChartSpec` and render SVG for 15 chart kinds
- Support `light` and `dark` themes
- Return structured errors for invalid specs — never panic on user input
- Expose the same API to Rust and JavaScript (WASM)
- Produce self-contained SVG (inline colours/geometry, escaped text)

## Non-functional

- Deterministic: identical spec → identical SVG bytes
- `wasm32-unknown-unknown` compatible: no threads, I/O, clock or RNG
- Minimal dependencies (serde/serde_json only)
- Fast enough for live editing in the playground

## Platform

- Rust stable (edition 2024), `wasm32-unknown-unknown` target
- Node 26 + pnpm 12 for the landing/wasm packages
- GitHub Pages for the static site
