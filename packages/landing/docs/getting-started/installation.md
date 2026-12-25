# Installation

OpenPlotters ships as a Rust library crate, a Python package, and a WebAssembly
package. All three wrap the same `plotters-core` engine, so output is identical
on every platform.

## Rust

Add `plotters-core` to your `Cargo.toml` (library name `plot`):

```toml
[dependencies]
plotters-core = { path = "../crates/plotters-core" }
```

Until the crate is published, depend on it by path or git. The core uses
`serde`/`serde_json` for specs and a small pure-Rust deflate implementation for
embedded map assets; it has no platform-specific render code.

## JavaScript / TypeScript

The WASM bindings live in `crates/plotters-wasm` and are packaged as
`@open.plotters/wasm` (a private workspace package). Build the bindings once,
then import them like any other module:

```bash
pnpm install
pnpm --filter @open.plotters/wasm build:wasm
```

```ts
import init, { render_diagnostic } from '@open.plotters/wasm';

await init();
const result = JSON.parse(render_diagnostic(specJson));
if (result.ok) element.innerHTML = result.output.svg;
```

The generated `pkg/` directory is gitignored — it is rebuilt before every
deployment and before running the playground.

## Python

The Python bindings live in `crates/plotters-python` and build with maturin:

```bash
cd crates/plotters-python
uv tool run maturin build --release --out dist
pip install dist/open_plotters-*.whl
```

```python
import plotters

output = plotters.render(spec)
```

For local development, `packages/data` consumes the crate as a uv path
dependency; run `cd packages/data && uv sync` to build and install it into that
project's virtual environment. After changing the Rust core, refresh the cached
path-source build with `uv sync --reinstall-package open-plotters`.

## Playground

No install needed: the
[playground](https://hieudoanm.github.io/open.plotters/playground/) runs the
WASM build in your browser so you can compare built-in examples, inspect map
region ids and see the SVG immediately.
