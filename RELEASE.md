# Release process

OpenPlotters is currently source-only — there is no crates.io publish or binary
release pipeline yet. When cutting a release:

1. Ensure `master` is green: `make check`.
2. Bump `version` in the root `Cargo.toml` `[workspace.package]`,
   `crates/plotters-wasm/package.json` and
   `crates/plotters-python/pyproject.toml` (currently `0.0.1`).
3. Commit as `chore(release): vX.Y.Z`.
4. Tag `vX.Y.Z` and push the tag; GitHub Release notes are generated from
   conventional commits.
5. After publishing to crates.io (future), update the landing
   `packages/landing/docs/getting-started/installation.md` dependency snippet
   and the README install section.

The landing site deploys automatically to GitHub Pages on every push to `master`
via `.github/workflows/ci-landing.yaml`.
