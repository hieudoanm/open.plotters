# 09 — Testing strategy

- `plotters-core`: unit tests per module + `tests/render.rs` integration —
  every built-in `example_chart` must render valid SVG; invalid JSON/specs
  must error, not panic.
- `plotters-wasm`: covered indirectly through core tests + playground.
- `plotters-python`: maturin build plus consumer tests in `packages/data`
  (`uv run pytest`) covering rendering, diagnostics, examples and the map
  catalog.
- Landing: Vitest component/route tests, 80% coverage thresholds; Playwright
  screenshots per route (`pnpm e2e:screenshots`).
- Determinism is the superpower: SVG output can be golden-tested byte-for-byte.
