# 10 — Implementation plan

## Done

- `plotters-core` with renderers for all 63 chart kinds, spec model, examples,
  subdivision-map discovery, tests
- `plotters-wasm` bindings + `@open.plotters/wasm` package + `pkg/` build
- `plotters-python` bindings + `packages/data` uv CLI/consumer test suite
- Landing: home, playground, docs engine, SEO/GEO metadata
- Repo plumbing: pnpm/turbo, husky, renovate, CI workflows

## Next

- crates.io publish + versioned releases (see RELEASE.md)
- More chart types (sankey, gantt) behind the same spec
- CLI renderer (`plotters-cli`) for shell pipelines — not scaffolded yet
- Editor extensions / framework wrappers (React component, Observable plot)
