# Chart types

Thirty-nine chart kinds ship with the engine. `chart_types()` enumerates them in
Rust, WASM and Python with titles, descriptions and payload hints — the
playground and gallery are driven by that same list, so docs and UI never drift
apart. Thirty-six kinds are general statistical charts; `map`, `hemicycle` and
`opposing_benches` are specialized geographic and legislative kinds.

## XY charts

| Kind        | Payload                       | Notes                                 |
| ----------- | ----------------------------- | ------------------------------------- |
| Kind        | Payload                       | Notes                                 |
| ---------   | ----------------------------- | ------------------------------------- |
| `line`      | `series[].points[{x,y}]`      | Multi-series supported.               |
| `area`      | `series[].points[{x,y}]`      | Filled area under the line.           |
| `step_line` | `series[].points[{x,y}]`      | Step interpolation (`step`).          |
| `scatter`   | `series[].points[{x,y}]`      | One marker per point.                 |
| `bubble`    | `series[].points[{x,y,size}]` | Marker size encodes a third variable. |

## Single-series categorical charts

| Kind         | Payload                        | Notes                                                    |
| ------------ | ------------------------------ | -------------------------------------------------------- |
| `bar`        | `values[{label,value,color?}]` | Horizontal bars (`horizontal_bar`).                      |
| `column`     | `values[{label,value,color?}]` | Vertical bars (`vertical_bar`).                          |
| `lollipop`   | `values[{label,value,color?}]` | Thin stems with emphasized endpoint markers.             |
| `dot_plot`   | `values[{label,value,color?}]` | Cleveland dots on a shared scale (`cleveland`).          |
| `pareto`     | `values[{label,value,color?}]` | Sorted columns plus cumulative percentage line.          |
| `pie`        | `values[{label,value,color?}]` | Single-series proportions.                               |
| `donut`      | `values[{label,value,color?}]` | Pie with a hollow center (`doughnut`).                   |
| `polar_area` | `values[{label,value,color?}]` | Equal-angle radial sectors; area encodes value (`rose`). |
| `radial_bar` | `values[{label,value,color?}]` | Concentric circular progress rings (`radial-bar`).       |

## Multi-series categorical charts

These kinds share `labels[]` plus `series[].values[]`; every series must have
exactly one value per label. Negative values are supported in the grouped and
stacked bar layouts. `streamgraph` requires non-negative values and at least two
labels.

| Kind                   | Orientation   | Arrangement                                      |
| ---------------------- | ------------- | ------------------------------------------------ |
| `grouped_column`       | vertical      | Series side by side (`clustered_column`).        |
| `stacked_column`       | vertical      | Series accumulated into one column.              |
| `grouped_bar`          | horizontal    | Series side by side (`clustered_bar`).           |
| `stacked_bar`          | horizontal    | Series accumulated into one bar.                 |
| `streamgraph`          | horizontal    | Non-negative series flowing around a centerline. |
| `dumbbell`             | horizontal    | Paired range per category; exactly two series.   |
| `slope`                | horizontal    | Slopegraph across ordered points (`slopegraph`). |
| `parallel_coordinates` | vertical axes | Multivariate normalized profiles (`parallel`).   |

## Distribution charts

| Kind         | Payload                             | Notes                                                       |
| ------------ | ----------------------------------- | ----------------------------------------------------------- |
| `histogram`  | `series[].values[]` raw samples     | Engine bins the data.                                       |
| `boxplot`    | `series[].values[]` samples per box | Quartiles, whiskers and range (`box_plot`).                 |
| `violin`     | `series[].values[]` samples         | Kernel-density shape plus quartile markers (`violin_plot`). |
| `strip_plot` | `series[].values[]` samples         | Jittered raw samples per group (`jitter`).                  |
| `beeswarm`   | `series[].values[]` samples         | Non-overlapping packed samples per group (`swarm`).         |
| `density`    | `series[].values[]` samples         | Kernel-density estimate curves (`kde`).                     |
| `ridgeline`  | `series[].values[]` samples         | Stacked overlapping density curves (`joyplot`).             |
| `ecdf`       | `series[].values[]` samples         | Empirical cumulative distribution steps (`empirical_cdf`).  |

## Matrix and multivariate charts

| Kind      | Payload                                            | Notes                             |
| --------- | -------------------------------------------------- | --------------------------------- |
| `heatmap` | `heatmap.columns` + `heatmap.rows[{label,values}]` | Color-scaled matrix (`heat_map`). |
| `radar`   | `labels` + `series[].values[]`                     | One value per label (`spider`).   |

## Flow and part-to-whole charts

| Kind        | Payload                        | Notes                                                    |
| ----------- | ------------------------------ | -------------------------------------------------------- |
| `waterfall` | `values[{label,value,color?}]` | Positive and negative contributions to a running total.  |
| `funnel`    | `values[{label,value,color?}]` | Ordered stage conversion; values must be non-negative.   |
| `gauge`     | one `values[]` item            | Single percentage from 0 to 100 on a semicircular scale. |
| `treemap`   | `values[{label,value,color?}]` | Non-negative proportions as rectangular areas.           |

## Geographic maps

| Kind  | Payload                                        | Notes                                        |
| ----- | ---------------------------------------------- | -------------------------------------------- |
| `map` | `map.code` + `map.regions[{id,value?,color?}]` | Outline or hexagon cartogram (`choropleth`). |

The embedded atlas contains 226 catalog entries. Most country outline maps
expose first-level administrative regions — provinces, states, prefectures or
equivalent divisions — as individually addressable SVG paths. Examples include
Canada (`CA-ON` / Ontario), the United States (`US-CA` / California), India,
Brazil, Japan, Germany, Mexico, China, Australia, the United Kingdom and France.

Region ids are geometry-dependent. For example, the United States outline uses
ISO-style ids such as `US-CA`, while its hexagon cartogram uses compact state
codes such as `CA`. Use `map_regions(code, variant)` to inspect the exact ids
and display labels before constructing data. `example_map(code, variant)`
returns a deterministic mock spec using a sample of those ids.

`variant` may be omitted for the default geometry (outline when available,
otherwise the first catalog variant), or set explicitly to `outline` or a
catalog variant such as `hexagon`. `map_catalog()` describes which assets each
entry provides.

## Legislative charts

| Kind               | Payload                                                  | Notes                                                            |
| ------------------ | -------------------------------------------------------- | ---------------------------------------------------------------- |
| `hemicycle`        | `parties[{party,seats,color,abbreviation?}]`             | Semicircular chamber, one dot per seat (`semicircle`).           |
| `opposing_benches` | `parties[{party,seats,color,abbreviation?,government?}]` | Westminster-style government/opposition benches (`westminster`). |

For `opposing_benches`, parties with `"government": true` are placed on the
government bench and all others on the opposition bench. When no party declares
the flag, the largest party is treated as the government side.

## Aliases

`ChartKind::parse` accepts `horizontal_bar`, `vertical_bar`, `clustered_column`,
`clustered_bar`, `doughnut`, `stream_graph`, `stream`, `lollipop_chart`,
`polar-area`, `rose`, `nightingale`, `radial-bar`, `circular_bar`, `step`,
`stepline`, `cleveland`, `dotplot`, `pareto_chart`, `strip`, `jitter`, `swarm`,
`kde`, `density_plot`, `ridge`, `joyplot`, `empirical_cdf`, `dumbbell_chart`,
`slopegraph`, `parallel`, `box_plot`, `violin_plot`, `heat_map`, `spider`,
`choropleth`, `semicircle`, `westminster` and `opposing-benches` in addition to
the canonical names above.

## Picking a kind

- Trend over an ordered domain → `line` or `area`; discrete step changes →
  `step_line`
- Compare one series across categories → `column` / `bar` / `lollipop` /
  `dot_plot`; prioritize contributors → `pareto`
- Compare magnitudes radially → `polar_area`; progress toward a maximum per
  category → `radial_bar`
- Compare several series across shared categories → grouped or stacked
  column/bar; emphasize flowing composition over time → `streamgraph`
- Change between two paired values per category → `dumbbell`; rank change across
  ordered points → `slope`
- Static part-of-whole proportions → `pie` / `donut` / `treemap`
- Contribution to a running total → `waterfall`; stage conversion → `funnel`
- Single completion or health percentage → `gauge`
- Distribution of raw values → `histogram`; spread per group → `boxplot` or
  `violin`; every sample visible → `strip_plot` / `beeswarm`; smooth shape →
  `density` / `ridgeline`; cumulative proportions → `ecdf`
- Two numeric variables → `scatter`; three → `bubble`
- Matrix of values → `heatmap`; multivariate profile → `radar` or
  `parallel_coordinates`
- Regional numeric or categorical values → `map`
- Legislative seat allocation → `hemicycle` / `opposing_benches`
