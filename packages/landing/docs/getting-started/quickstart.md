# Quickstart

A chart is a JSON object. Give it a `type`, optional `theme`/`title`/labels, and
the data payload that type expects. The engine returns one self-contained
`<svg>` document.

## Rust

```rust
use plot::render_json;

let spec = r#"{
  "type": "column",
  "title": "Quarterly revenue",
  "x_label": "Quarter",
  "y_label": "USD",
  "series": [
    { "label": "2025", "values": [12, 18, 15, 21] }
  ],
  "labels": ["Q1", "Q2", "Q3", "Q4"]
}"#;

let output = render_json(spec)?;
std::fs::write("chart.svg", output.svg)?;
```

`render_json` parses and renders in one call. For diagnostics instead of a hard
error, use `render` with a `ChartSpec` value, or catch the `PlotError` returned
for invalid specs.

## JavaScript

```ts
import init, { render_diagnostic } from '@open.plotters/wasm';

await init();
const diagnostic = JSON.parse(render_diagnostic(specJson));
if (diagnostic.ok) {
  element.innerHTML = diagnostic.output.svg;
} else {
  console.error(diagnostic.error);
}
```

Prefer `render_diagnostic` in UI code — it returns `{ ok, output, error }`
instead of throwing, which maps cleanly onto form validation. See the
[WASM API](../guides/wasm-api.md) guide for the full surface.

## Next steps

- Learn the [chart specification](../concepts/chart-spec.md) fields.
- Browse every kind in [chart types](../guides/chart-types.md).
- Prototype interactively in the [playground](/playground/).
