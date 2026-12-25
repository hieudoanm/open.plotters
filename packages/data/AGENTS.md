# plotters-data

uv-managed Python data pipeline for open.plotters. Produces chart specs and
renders SVGs via the `plotters` SDK (`crates/plotters-python`). See
`README.md` here and the workspace `AGENTS.md`.

## Commands

```bash
uv sync --reinstall-package open-plotters  # rebuild the Rust extension
uv run plotters-data ...   # CLI: types | example | render | maps | regions | render-map
uv run pytest              # tests
```

## Conventions

- `open-plotters` comes from `[tool.uv.sources]` → `../../crates/plotters-python`
  (maturin build). Re-run `uv sync --reinstall-package open-plotters` after
  Rust changes; uv otherwise reuses the cached path-source build.
- Python >= 3.11; the extension is abi3-py311 (GIL-enabled interpreters only —
  free-threaded builds like Homebrew's python3.15 cannot load it; uv's managed
  interpreters work).
- Keep the CLI a thin wrapper over `plotters.*`; data logic belongs here, not
  in the binding crate.

## Validation

`uv sync --reinstall-package open-plotters` + `uv run pytest` green; `uv run plotters-data render column -o /tmp/c.svg`
produces an SVG.
