# Chart types

Fourteen chart kinds ship with the engine. `chart_types()` (WASM) and
`ChartKind::all()` (Rust) enumerate them with titles, descriptions and a
ready-to-render example spec — the playground and gallery are driven by that
same list, so docs and UI never drift apart.

## XY charts

| Kind      | Payload                                  | Notes                       |
| --------- | ---------------------------------------- | --------------------------- |
| `line`    | `series[].points` as `[x, y]` pairs      | Multi-series supported.     |
| `area`    | same as `line`                           | Filled area under the line. |
| `scatter` | `series[].points` as `[x, y]` pairs      | One marker per point.       |
| `bubble`  | `series[].points` as `[x, y, r]` triples | Radius encodes a third var. |

## Categorical charts

| Kind        | Payload                             | Notes                           |
| ----------- | ----------------------------------- | ------------------------------- |
| `bar`       | `labels` + `series[].values`        | Horizontal bars.                |
| `column`    | `labels` + `series[].values`        | Vertical bars (`vertical_bar`). |
| `pie`       | `values` + `labels`                 | Single-series proportions.      |
| `donut`     | `values` + `labels`                 | Pie with a hollow center.       |
| `histogram` | `values` (raw samples)              | Engine bins the data.           |
| `boxplot`   | `series[].values` (samples per box) | Quartiles, whiskers, outliers.  |
| `radar`     | `labels` + `series[].values`        | Spider/web plot (`spider`).     |

## Special charts

| Kind         | Payload                                             | Notes                                  |
| ------------ | --------------------------------------------------- | -------------------------------------- |
| `heatmap`    | `heatmap.rows` × `heatmap.cols` numeric grid        | Color scale across cells (`heat_map`). |
| `parliament` | `parties[]` with `party`, `seats`, optional `color` | Hemicycle, one dot per seat.           |
| `congress`   | same as `parliament`                                | Alternate hemicycle orientation.       |

## Aliases

`ChartKind::parse` accepts `horizontal_bar`, `vertical_bar`, `doughnut`,
`box_plot`, `heat_map`, `spider` and `hemicycle` in addition to the canonical
names above.

## Picking a kind

- Trend over an ordered domain → `line` or `area`
- Compare categories → `column` / `bar`; part-of-whole → `pie` / `donut`
- Distribution of raw values → `histogram`; spread per group → `boxplot`
- Two numeric variables → `scatter`; three → `bubble`
- Matrix of values → `heatmap`; multivariate profile → `radar`
- Legislative seat allocation → `parliament` / `congress`
