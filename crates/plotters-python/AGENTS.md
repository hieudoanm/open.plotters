# plotters-python

Python bindings (PyO3/maturin) for `plotters-core`; produces the `plotters`
Python package (`open-plotters` on PyPI). Modeled on
`docslite/crates/docslite-sdk-py`. See `README.md` in this directory and the
workspace [AGENTS.md](../../AGENTS.md).

## Commands

```bash
cargo build -p plotters-python                          # host check (links libpython)
cd crates/plotters-python && uv tool run maturin build --release --out dist
uv tool run maturin develop                             # editable install (needs venv)
```

## Conventions

- FFI boundary is JSON strings only — no pyo3-serde conversions; the Python
  wrapper owns dict marshalling. Export surface mirrors `plotters-wasm`
  (`render`, `render_diagnostic`, `chart_types`, `example_chart`,
  `map_catalog`, `map_regions`, `example_map`).
- `extension-module` feature stays off for `cargo build/test --workspace`
  (test executables need libpython); maturin enables it via `[tool.maturin]
  features`.
- Keep the `_core` function set in parity with `plotters-core`'s public API.

## Validation

`cargo build -p plotters-python`; `uv tool run maturin build` + a smoke
`import plotters; plotters.render({...})`.
