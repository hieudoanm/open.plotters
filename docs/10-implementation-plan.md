# 10 — Implementation plan

## Done

- `plotters-core` with all 15 renderers, spec model, examples, tests
- `plotters-wasm` bindings + `@open.plotters/wasm` package + `pkg/` build
- Landing: home, playground, docs engine, SEO/GEO metadata
- Repo plumbing: pnpm/turbo, husky, renovate, CI workflows

## Next

- crates.io publish + versioned releases (see RELEASE.md)
- More chart types (sankey, treemap, gantt) behind the same spec
- CLI renderer (`plotters-cli`) for shell pipelines — not scaffolded yet
- Editor extensions / framework wrappers (React component, Observable plot)
