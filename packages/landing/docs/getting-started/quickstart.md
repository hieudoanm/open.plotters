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
  "y_label": "USD",
  "values": [
    { "label": "Q1", "value": 12 },
    { "label": "Q2", "value": 18 },
    { "label": "Q3", "value": 15 },
    { "label": "Q4", "value": 21 }
  ]
}"#;

let output = render_json(spec)?;
std::fs::write("chart.svg", output.svg)?;
```

`render_json` parses and renders in one call. If you already have a typed
`ChartSpec`, call `render(&spec)` to receive just the SVG string.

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
instead of collapsing invalid specs to `null`, which maps cleanly onto form
validation. See the [WASM API](../guides/wasm-api.md) guide for the full
surface.

## Python

```python
import plotters

spec = {
    "type": "column",
    "title": "Quarterly revenue",
    "values": [
        {"label": "Q1", "value": 12},
        {"label": "Q2", "value": 18},
    ],
}

output = plotters.render(spec)
with open("chart.svg", "w", encoding="utf-8") as f:
    f.write(output["svg"])
```

The Python API accepts ordinary dicts and returns ordinary dicts; the JSON
encoding boundary is handled inside the `open-plotters` wrapper. See the
[Python API](../guides/python-api.md) guide.

## Next steps

- Learn the [chart specification](../concepts/chart-spec.md) fields.
- Browse every kind in [chart types](../guides/chart-types.md).
- Prototype interactively in the
  [playground](https://hieudoanm.github.io/open.plotters/playground/).
