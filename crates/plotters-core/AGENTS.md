# plotters-core

Pure charting library crate (`plot`). This crate owns the chart spec,
validation, layout, renderers and embedded map atlas. It must remain usable on
both native targets and `wasm32-unknown-unknown`.

## Commands

```bash
cargo test -p plotters-core
cargo clippy -p plotters-core --all-targets -- -D warnings
cargo build -p plotters-core --target wasm32-unknown-unknown
```

## Conventions

- Keep rendering deterministic: no filesystem, clock, randomness or threads in
  the render path. The same spec must produce byte-identical SVG everywhere.
- Public errors are readable `String` messages; do not panic for invalid user
  specs.
- `ChartSpec` remains forward-compatible: unknown JSON fields are ignored.
- Add or update a built-in `example_chart` and integration coverage whenever a
  chart kind changes.
- Raw atlas SVGs live in `assets/` and are embedded by `build.rs`; do not load
  them at runtime. The catalog count and asset-rendering integration tests must
  stay green.
- Keep dependencies minimal and pinned through the workspace `Cargo.toml`.

## Validation

`cargo test -p plotters-core`, clippy with `-D warnings`, rustfmt and the wasm
build above are required.
