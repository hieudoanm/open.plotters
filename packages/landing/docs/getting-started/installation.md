# Installation

OpenPlotters ships as a Rust library crate and a WebAssembly package. Both wrap
the same `plotters-core` engine, so output is identical on every platform.

## Rust

Add `plotters-core` to your `Cargo.toml` (library name `plot`):

```toml
[dependencies]
plotters-core = { path = "../crates/plotters-core" }
```

Until the crate is published, depend on it by path or git. The core has a single
dependency — `serde`/`serde_json` — and no platform-specific code.

## JavaScript / TypeScript

The WASM bindings live in `crates/plotters-wasm` and are packaged as
`@open.plotters/wasm` (a private workspace package). Build the bindings once,
then import them like any other module:

```bash
pnpm install
pnpm --filter @open.plotters/wasm build:wasm
```

```ts
import init, { render } from '@open.plotters/wasm';

await init();
const output = JSON.parse(render(specJson)); // exports return JSON strings
element.innerHTML = output.svg;
```

The generated `pkg/` directory is gitignored — it is rebuilt before every
deployment and before running the playground.

## Playground

No install needed: the [playground](/playground/) runs the WASM build in your
browser so you can edit a spec and see the SVG immediately.
