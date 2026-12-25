# Chart types

Fifteen chart kinds ship with the engine. `chart_types()` enumerates them in
Rust, WASM and Python with titles, descriptions and payload hints — the
playground and gallery are driven by that same list, so docs and UI never drift
apart.

## XY charts

| Kind      | Payload                       | Notes                                 |
| --------- | ----------------------------- | ------------------------------------- |
| `line`    | `series[].points[{x,y}]`      | Multi-series supported.               |
| `area`    | `series[].points[{x,y}]`      | Filled area under the line.           |
| `scatter` | `series[].points[{x,y}]`      | One marker per point.                 |
| `bubble`  | `series[].points[{x,y,size}]` | Marker size encodes a third variable. |

## Categorical charts

| Kind     | Payload                        | Notes                                  |
| -------- | ------------------------------ | -------------------------------------- |
| `bar`    | `values[{label,value,color?}]` | Horizontal bars (`horizontal_bar`).    |
| `column` | `values[{label,value,color?}]` | Vertical bars (`vertical_bar`).        |
| `pie`    | `values[{label,value,color?}]` | Single-series proportions.             |
| `donut`  | `values[{label,value,color?}]` | Pie with a hollow center (`doughnut`). |

## Distribution and multivariate charts

| Kind        | Payload                             | Notes                                       |
| ----------- | ----------------------------------- | ------------------------------------------- |
| `histogram` | `series[].values[]` raw samples     | Engine bins the data.                       |
| `boxplot`   | `series[].values[]` samples per box | Quartiles, whiskers and range (`box_plot`). |
| `radar`     | `labels` + `series[].values[]`      | One value per label (`spider`).             |

## Special charts

| Kind               | Payload                                                  | Notes                                                            |
| ------------------ | -------------------------------------------------------- | ---------------------------------------------------------------- |
| `heatmap`          | `heatmap.columns` + `heatmap.rows[{label,values}]`       | Color-scaled matrix (`heat_map`).                                |
| `map`              | `map.code` + `map.regions[{id,value?,color?}]`           | Outline or hexagon cartogram (`choropleth`).                     |
| `hemicycle`        | `parties[{party,seats,color,abbreviation?}]`             | Semicircular chamber, one dot per seat (`semicircle`).           |
| `opposing_benches` | `parties[{party,seats,color,abbreviation?,government?}]` | Westminster-style government/opposition benches (`westminster`). |

For `opposing_benches`, parties with `"government": true` are placed on the
government bench and all others on the opposition bench. When no party declares
the flag, the largest party is treated as the government side.

## Aliases

`ChartKind::parse` accepts `horizontal_bar`, `vertical_bar`, `doughnut`,
`box_plot`, `heat_map`, `spider`, `choropleth`, `semicircle` and `westminster`
in addition to the canonical names above.

## Picking a kind

- Trend over an ordered domain → `line` or `area`
- Compare categories → `column` / `bar`; part-of-whole → `pie` / `donut`
- Distribution of raw values → `histogram`; spread per group → `boxplot`
- Two numeric variables → `scatter`; three → `bubble`
- Matrix of values → `heatmap`; multivariate profile → `radar`
- Regional numeric or categorical values → `map`
- Legislative seat allocation → `hemicycle` / `opposing_benches`
