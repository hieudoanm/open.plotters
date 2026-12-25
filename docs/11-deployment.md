# 11 — Deployment

- Landing: `.github/workflows/ci-landing.yaml` builds the static export and
  deploys to GitHub Pages (`build_type: workflow`) on pushes to `master`.
- Rust quality: `.github/workflows/ci-rust.yaml` runs fmt, clippy, tests and
  the scoped wasm build.
- Python consumer: `.github/workflows/ci-python.yaml` builds the maturin path
  dependency through `packages/data` and runs pytest.
- Site URL: https://hieudoanm.github.io/open.plotters/
- No server, no backend, no analytics — fully static.
- WASM `pkg/` is a build artifact: regenerate with
  `cd crates/plotters-wasm && make build-wasm` after core changes.
