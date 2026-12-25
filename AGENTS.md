# AGENTS.md — open.plotters

Guidance for AI agents working in this repository.

OpenPlotters is an open-source charting library: a JSON chart spec goes in,
a self-contained SVG document comes out. Rust core + WebAssembly/Python
bindings and a Next.js landing site with a live playground.

## Structure

- `crates/plotters-core/` — the `plot` library crate (models, validation,
  layout, statistical SVG renderers under `src/charts/`, geographic
  rendering/catalog code under `src/maps/`, and legislative renderers under
  `src/legislation/`). See its `AGENTS.md`.
- `crates/plotters-wasm/` — `plotters-wasm` cdylib + `@open.plotters/wasm`
  pnpm package (`pkg/` is generated, gitignored). See its `AGENTS.md`.
- `crates/plotters-python/` — PyO3/maturin bindings packaged as
  `open-plotters`. See its `AGENTS.md`.
- `packages/data/` — uv-managed Python consumer CLI and smoke tests. See its
  `AGENTS.md`.
- `packages/landing/` — Next.js 16 static-export site → GitHub Pages at
  `https://hieudoanm.github.io/open.plotters/` (home, `/playground/`,
  `/docs/`). See its `AGENTS.md`.
- `docs/` — numbered product/engineering specification.
- `assets/` — canonical branding SVGs + generated PNGs; `svg-to-png.sh` and
  `sync-assets.sh` keep `packages/landing/public/` in sync.
- `.github/workflows/` — CI for the Rust workspace, Python consumer and
  landing deploy.

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build -p plotters-core -p plotters-wasm --target wasm32-unknown-unknown   # wasm check
# (scope this build; plotters-python/PyO3 is native-only)
cd crates/plotters-wasm && make build-wasm    # regenerate pkg/

pnpm install
pnpm --filter @open.plotters/landing dev
pnpm typecheck && pnpm lint && pnpm test && pnpm build   # turbo, all packages
cd packages/data && uv sync --reinstall-package open-plotters && uv run pytest
make check                  # Rust + wasm + landing + Python verification
```

## Conventions

- pnpm 12 + Node 26, Turborepo; Husky + commitlint (Conventional Commits).
- Rust: edition 2024, dependency versions pinned with `=` in
  `[workspace.dependencies]`; `Cargo.lock` is committed.
- `plotters-core` stays pure and `wasm32`-friendly: no threads, no
  filesystem, no clock — the same spec must render byte-identical SVG on
  every platform.
- WASM exports return JSON **strings** (the open-md convention) — callers
  `JSON.parse` the result. The Python crate uses the same string boundary,
  with its Python wrapper converting to/from dicts.
- Landing: `output: "export"` stays; `basePath` is `/open.plotters` in
  production. DaisyUI themes are `plotters-light`/`plotters-dark`.
- Docs internal links are relative `.md` links rewritten by the docs engine;
  absolute site links need the full Pages URL.
- Commit messages use Conventional Commits. Do not add AI attribution or
  co-author trailers.

## Validation

`cargo test --workspace` + clippy `-D warnings` + `cargo fmt --check`;
`cargo build -p plotters-core -p plotters-wasm --target wasm32-unknown-unknown`;
`make wasm-build` regenerates `pkg/`; `pnpm typecheck`, `pnpm lint`,
`pnpm test` (80% coverage gate), `pnpm build` (static `out/`) across the
workspace; `uv sync --reinstall-package open-plotters` followed by
`uv run pytest` in `packages/data` validates the current Python SDK build.
