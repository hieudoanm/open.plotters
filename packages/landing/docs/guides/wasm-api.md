# WASM API

`@open.plotters/wasm` wraps `plotters-core` with `wasm-bindgen`. Every export
takes or returns **JSON strings** — parse the result before use.

## Install

```bash
pnpm --filter @open.plotters/wasm build:wasm   # generates pkg/
```

## Exports

### `init()`

Initializes the WebAssembly module. Call once before any other export (the
landing helpers in `src/lib/wasm.ts` memoize this for you).

### `render(specJson: string): string`

Renders a spec and returns a JSON string shaped like
`{ kind, width, height, svg }`. Throws a JS error when the spec is invalid —
prefer `render_diagnostic` when you want to display failures.

### `render_diagnostic(specJson: string): string`

Same render, but always succeeds at the API level. Returns
`{ ok: true, output }` or `{ ok: false, error }` so callers can surface
validation messages directly.

### `chart_types(): string`

JSON array of `{ kind, title, description, data, basic }` for every chart type,
including a built-in example spec per kind (`data` names the payload field to
edit). `basic: false` marks the two assembly charts.

### `example_chart(kind: string): string | null`

JSON spec for a kind's built-in example, or `null` for unknown kinds. Feed it
straight back into `render`/`render_diagnostic`.

## Example

```ts
import init, {
  chart_types,
  example_chart,
  render_diagnostic,
} from '@open.plotters/wasm';

await init();

const types = JSON.parse(chart_types());
const spec = JSON.parse(example_chart('line'));
const result = JSON.parse(render_diagnostic(JSON.stringify(spec)));

if (result.ok) preview.innerHTML = result.output.svg;
else status.textContent = result.error;
```

## Notes

- The module is stateless and synchronous after `init()` — safe to call from
  event handlers.
- `pkg/` is generated and gitignored; rebuild it after changing the Rust core.
- Output SVG is self-contained: no external assets, scripts or fonts.
- See the [crate README](../../../crates/plotters-wasm/README.md) for the
  Rust-side build details.
