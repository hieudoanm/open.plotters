# 11 — Deployment

- Landing: `.github/workflows/ci-landing.yaml` builds the static export and
  deploys to GitHub Pages (`build_type: workflow`) on pushes to `master`.
- Site URL: https://hieudoanm.github.io/open.plotters/
- No server, no backend, no analytics — fully static.
- WASM `pkg/` is a build artifact: regenerate with
  `cd crates/plotters-wasm && make build-wasm` after core changes.
