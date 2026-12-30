# Contributing to OpenPlotters

Thanks for your interest! OpenPlotters is a small, dependency-light project —
keep changes focused and idiomatic.

## Development setup

```bash
git clone https://github.com/hieudoanm/open.plotters
cd open.plotters

# Rust
cargo build --workspace
cargo test --workspace

# WASM package
rustup target add wasm32-unknown-unknown
pnpm install
pnpm --filter @open.plotters/wasm build:wasm

# Landing site
pnpm --filter @open.plotters/landing dev

# Python consumer
cd packages/data
uv sync --reinstall-package open-plotters
uv run pytest
```

## Ground rules

- **Rust**: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`
  and `cargo test --workspace` must stay green. Pin dependency versions with `=`
  in the workspace `Cargo.toml`.
- **Determinism**: `plotters-core` must stay pure — no I/O, clocks or randomness
  in the render path. The same spec renders byte-identical SVG.
- **WASM contract**: exports return JSON strings; keep the
  `render`/`render_diagnostic`/`chart_types`/`example_chart`/`map_catalog`
  surface stable. The Python package mirrors the same contract with dicts.
- **Landing**: `output: "export"` stays; follow the shared molecule conventions
  in `packages/landing/AGENTS.md`.
- **Commits**: Conventional Commits (`feat:`, `fix:`, `docs:`, …) — enforced by
  commitlint via Husky.
- **Docs**: user-facing behaviour changes should update `docs/` (the spec
  series) and the landing docs under `packages/landing/docs/`.

## Pull requests

1. Fork and branch from `master`.
2. Run `make check` (or the per-package commands above).
3. Open a PR with a clear Conventional Commit-style title and a short
   explanation of the _why_.

## Reporting issues

Use the [issue tracker](https://github.com/hieudoanm/open.plotters/issues). For
rendering bugs, include the JSON spec — it is the entire reproduction case.

## Cutting a release

1. Ensure `master` is green: `make check`.
2. Bump `version` in the root `Cargo.toml` `[workspace.package]`,
   `crates/plotters-wasm/package.json` and
   `crates/plotters-python/pyproject.toml`.
3. Commit as `chore(release): vX.Y.Z`.
4. Tag `vX.Y.Z` and push the tag; GitHub Release notes are generated from
   conventional commits.
5. After publishing to crates.io, update the landing
   `packages/landing/docs/getting-started/installation.md` dependency snippet
   and the README install section.
