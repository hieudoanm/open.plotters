# plotters-wasm

WebAssembly bindings for [`plotters-core`](../plotters-core), packaged in this
workspace as `@open.plotters/wasm`.

## Build

```bash
make build-wasm
```

This compiles the crate for `wasm32-unknown-unknown` and regenerates the
gitignored `pkg/` directory with `wasm-bindgen --target web`.

## JavaScript usage

```ts
import init, { render_diagnostic } from '@open.plotters/wasm';

await init();
const result = JSON.parse(render_diagnostic(specJson));
if (result.ok) element.innerHTML = result.output.svg;
```

All successful exports are JSON strings. `render`, `example_chart`,
`map_regions` and `example_map` return `null` for invalid input;
`render_diagnostic` preserves validation messages as `{ ok, output | error }`.
The export surface is:

- `render(specJson)`
- `render_diagnostic(specJson)`
- `chart_types()`
- `example_chart(kind)`
- `map_catalog()`
- `map_regions(code, variant)` — pass an empty variant for the default geometry
- `example_map(code, variant)` — pass an empty variant for the default geometry

## Validation

`cargo test -p plotters-wasm`, clippy with `-D warnings`, and
`cargo build -p plotters-wasm --target wasm32-unknown-unknown` must stay green.
