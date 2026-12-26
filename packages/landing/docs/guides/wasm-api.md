# WASM API

`@open.plotters/wasm` wraps `plotters-core` with `wasm-bindgen`. Successful
exports are **JSON strings** — parse the result before use. Fallible lookup and
render helpers return `null` when you do not use their diagnostic variants.

## Install

```bash
pnpm --filter @open.plotters/wasm build:wasm   # generates pkg/
```

## Initialization

### `init(): Promise<InitOutput>`

Initializes the WebAssembly module. Call and await it once before any other
export (the landing helpers in `src/lib/wasm.ts` memoize this for you).

## Exports

### `render(specJson: string): string | null`

Renders a spec and returns a JSON string shaped like
`{ kind, width, height, svg }`. Returns `null` when the spec is invalid — prefer
`render_diagnostic` when you want to display failures.

### `render_diagnostic(specJson: string): string`

Same render, but always returns diagnostic JSON: `{ ok: true, output }` or
`{ ok: false, error }` so callers can surface validation messages directly.

### `chart_types(): string`

JSON array of `{ kind, title, description, data, basic }` for all 78 chart
types. `data` is a short payload-shape hint; `basic` is true for the 36 general
statistical kinds and false for map and assembly charts.

### `themes(): string`

JSON array of the twenty-four built-in themes — `name`, `dark`, chrome `colors`
and data `palette` — for building theme pickers.

### `example_chart(kind: string): string | null`

JSON spec for a kind's built-in example, or `null` for unknown kinds. Feed it
straight back into `render`/`render_diagnostic`.

### `map_catalog(): string`

JSON array of embedded atlas metadata: map `code`, display `name`, `region`,
dimensions, optional outline asset and available hexagon variants.

### `map_regions(code: string, variant: string): string | null`

JSON array of `{ id, label }` region metadata for one map geometry. Pass an
empty string as `variant` to use the default geometry, or pass `outline` /
`hexagon` explicitly. Returns `null` for unknown maps or variants. Use this to
discover first-level province/state/prefecture ids before constructing
`map.regions`.

### `example_map(code: string, variant: string): string | null`

JSON spec for a deterministic region-level example. Pass an empty string for the
default geometry. The mock values are for demos and smoke tests, not real
statistics.

## Example

```ts
import init, {
  chart_types,
  example_chart,
  map_regions,
  render_diagnostic,
} from '@open.plotters/wasm';

await init();

const types = JSON.parse(chart_types());
const example = example_chart('line');
if (!example) throw new Error('missing built-in line example');
const result = JSON.parse(render_diagnostic(example));

if (result.ok) preview.innerHTML = result.output.svg;
else status.textContent = result.error;

const canadaRegions = JSON.parse(map_regions('can', 'outline') ?? '[]');
console.log(canadaRegions.find((region) => region.id === 'CA-ON'));
```

## Notes

- The module is stateless and synchronous after `init()` — safe to call from
  event handlers.
- `pkg/` is generated and gitignored; rebuild it after changing the Rust core.
- Output SVG is self-contained: no external assets, scripts or fonts.
- See the [crate README](../../../crates/plotters-wasm/README.md) for the
  Rust-side build details.
