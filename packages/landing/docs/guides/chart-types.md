# Chart types

Sixty-three chart kinds ship with the engine. `chart_types()` enumerates them in
Rust, WASM and Python with titles, descriptions and payload hints — the
playground and gallery are driven by that same list, so docs and UI never drift
apart. Sixty kinds are general statistical charts; `map`, `hemicycle` and
`opposing_benches` are specialized geographic and legislative kinds.

## XY charts

| Kind                | Payload                       | Notes                                                          |
| ------------------- | ----------------------------- | -------------------------------------------------------------- |
| `line`              | `series[].points[{x,y}]`      | Multi-series supported.                                        |
| `area`              | `series[].points[{x,y}]`      | Filled area under the line.                                    |
| `step_line`         | `series[].points[{x,y}]`      | Step interpolation (`step`).                                   |
| `stem`              | `series[].points[{x,y}]`      | Vertical needles from a zero baseline.                         |
| `scatter`           | `series[].points[{x,y}]`      | One marker per point.                                          |
| `bubble`            | `series[].points[{x,y,size}]` | Marker size encodes a third variable.                          |
| `hexbin`            | `series[].points[{x,y}]`      | Hexagonal density binning for dense point clouds.              |
| `connected_scatter` | `series[].points[{x,y}]`      | Points connected in input order — a trajectory (`trajectory`). |

## Single-series categorical charts

| Kind            | Payload                        | Notes                                                    |
| --------------- | ------------------------------ | -------------------------------------------------------- |
| `bar`           | `values[{label,value,color?}]` | Horizontal bars (`horizontal_bar`).                      |
| `column`        | `values[{label,value,color?}]` | Vertical bars (`vertical_bar`).                          |
| `lollipop`      | `values[{label,value,color?}]` | Thin stems with emphasized endpoint markers.             |
| `dot_plot`      | `values[{label,value,color?}]` | Cleveland dots on a shared scale (`cleveland`).          |
| `pareto`        | `values[{label,value,color?}]` | Sorted columns plus cumulative percentage line.          |
| `pie`           | `values[{label,value,color?}]` | Single-series proportions.                               |
| `donut`         | `values[{label,value,color?}]` | Pie with a hollow center (`doughnut`).                   |
| `polar_area`    | `values[{label,value,color?}]` | Equal-angle radial sectors; area encodes value (`rose`). |
| `radial_bar`    | `values[{label,value,color?}]` | Concentric circular progress rings (`radial-bar`).       |
| `waffle`        | `values[{label,value,color?}]` | 10×10 grid of unit squares showing proportions.          |
| `radial_column` | `values[{label,value,color?}]` | Circular barplot radiating outward (`circular_barplot`). |
| `packed_bubble` | `values[{label,value,color?}]` | Proportionally sized non-overlapping circles.            |

## Multi-series categorical charts

These kinds share `labels[]` plus `series[].values[]`; every series must have
exactly one value per label. Negative values are supported in the grouped and
stacked bar layouts. `streamgraph`, `stacked_area`, `percent_column`, `horizon`
and `marimekko` require non-negative values; `streamgraph` requires at least two
labels.

| Kind                   | Orientation   | Arrangement                                               |
| ---------------------- | ------------- | --------------------------------------------------------- |
| `grouped_column`       | vertical      | Series side by side (`clustered_column`).                 |
| `stacked_column`       | vertical      | Series accumulated into one column.                       |
| `percent_column`       | vertical      | 100%-normalized stacked columns for comparing mix.        |
| `grouped_bar`          | horizontal    | Series side by side (`clustered_bar`).                    |
| `stacked_bar`          | horizontal    | Series accumulated into one bar.                          |
| `streamgraph`          | horizontal    | Non-negative series flowing around a centerline.          |
| `stacked_area`         | horizontal    | Baseline-zero stacked filled areas over time.             |
| `percent_area`         | horizontal    | 100%-normalized stacked areas for proportional mix.       |
| `range_area`           | horizontal    | Filled band between two bound series (`confidence_band`). |
| `small_multiples`      | grid          | Trellis of per-series area panels (`trellis`).            |
| `population_pyramid`   | horizontal    | Back-to-back bars; exactly two series (`tornado`).        |
| `bullet`               | horizontal    | Actual bar vs target marker; exactly two series.          |
| `marimekko`            | vertical      | Variable-width columns; width encodes column totals.      |
| `horizon`              | horizontal    | Layered bands compressing series into dense rows.         |
| `dumbbell`             | horizontal    | Paired range per category; exactly two series.            |
| `slope`                | horizontal    | Slopegraph across ordered points (`slopegraph`).          |
| `parallel_coordinates` | vertical axes | Multivariate normalized profiles (`parallel`).            |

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
| `qq_plot`    | `series[].values[]` samples         | Sample vs theoretical normal quantiles (`qq`).              |
| `raincloud`  | `series[].values[]` samples         | Half-violin, boxplot and jittered samples combined.         |

## Matrix and multivariate charts

| Kind            | Payload                                            | Notes                                    |
| --------------- | -------------------------------------------------- | ---------------------------------------- |
| `heatmap`       | `heatmap.columns` + `heatmap.rows[{label,values}]` | Color-scaled matrix (`heat_map`).        |
| `matrix_bubble` | `heatmap.columns` + `heatmap.rows[{label,values}]` | Balloon plot sized by value (`balloon`). |
| `radar`         | `labels` + `series[].values[]`                     | One value per label (`spider`).          |

## Flow and part-to-whole charts

| Kind        | Payload                             | Notes                                                           |
| ----------- | ----------------------------------- | --------------------------------------------------------------- |
| `waterfall` | `values[{label,value,color?}]`      | Positive and negative contributions to a running total.         |
| `funnel`    | `values[{label,value,color?}]`      | Ordered stage conversion; values must be non-negative.          |
| `gauge`     | one `values[]` item                 | Single percentage from 0 to 100 on a semicircular scale.        |
| `treemap`   | `values[{label,value,color?}]`      | Non-negative proportions as rectangular areas.                  |
| `sunburst`  | `values[{label,value}]` path labels | Hierarchical radial partition; labels use `parent/child` paths. |
| `icicle`    | `values[{label,value}]` path labels | Hierarchical rectangular partition (`partition`).               |

## Timeline and financial charts

| Kind          | Payload                                | Notes                                           |
| ------------- | -------------------------------------- | ----------------------------------------------- |
| `gantt`       | `intervals[{label,start,end,group?}]`  | Task bars on a shared timeline (`gantt_chart`). |
| `candlestick` | `candles[{label,open,high,low,close}]` | OHLC price candles (`ohlc`).                    |

## Flow network charts

| Kind     | Payload                        | Notes                                             |
| -------- | ------------------------------ | ------------------------------------------------- |
| `sankey` | `links[{source,target,value}]` | Weighted flow ribbons between nodes (`alluvial`). |

Sankey links must form a directed acyclic graph — cyclic links are rejected with
a diagnostic. Node columns are assigned by longest-path layering.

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
`choropleth`, `semicircle`, `westminster`, `opposing-benches`, `needle`,
`stem_plot`, `hex_bin`, `hexagonal_binning`, `stacked-area`, `waffle_chart`,
`isotype`, `tornado`, `butterfly`, `pyramid`, `mosaic`, `mekko`,
`horizon_chart`, `percent_stacked_column`, `normalized_column`, `bullet_chart`,
`bullet_graph`, `partition`, `balloon`, `balloon_plot` and `bubble_matrix` in
addition to the canonical names above.

## Picking a kind

- Trend over an ordered domain → `line` or `area`; discrete step changes →
  `step_line`
- Compare one series across categories → `column` / `bar` / `lollipop` /
  `dot_plot`; prioritize contributors → `pareto`
- Compare magnitudes radially → `polar_area`; progress toward a maximum per
  category → `radial_bar`
- Compare several series across shared categories → grouped or stacked
  column/bar; emphasize flowing composition over time → `streamgraph`;
  part-to-whole composition over time → `stacked_area`; compare proportional mix
  → `percent_column`
- Compare two groups per category back to back → `population_pyramid`; actual
  performance vs target → `bullet`; column width and height both meaningful →
  `marimekko`; dense rows of many overlapping series → `horizon`
- Change between two paired values per category → `dumbbell`; rank change across
  ordered points → `slope`; continuous lower/upper bounds over a domain →
  `range_area`; one panel per series → `small_multiples`
- Static part-of-whole proportions → `pie` / `donut` / `treemap` / `waffle` /
  `packed_bubble`; hierarchical proportions → `sunburst` / `icicle` / `tree`
- Contribution to a running total → `waterfall`; stage conversion → `funnel`
- Single completion or health percentage → `gauge`
- Distribution of raw values → `histogram`; spread per group → `boxplot` or
  `violin`; every sample visible → `strip_plot` / `beeswarm`; smooth shape →
  `density` / `ridgeline`; cumulative proportions → `ecdf`; normality assessment
  → `qq_plot`; all distribution views at once → `raincloud`
- Two numeric variables → `scatter`; three → `bubble`; dense point clouds →
  `hexbin`; discrete event magnitudes → `stem`; trajectory through XY space →
  `connected_scatter`
- Matrix of values → `heatmap` or `matrix_bubble`; multivariate profile →
  `radar` or `parallel_coordinates`
- Task schedules over time → `gantt`; price movement per period → `candlestick`
- Flow quantities between stages or entities → `sankey`
- Regional numeric or categorical values → `map`
- Legislative seat allocation → `hemicycle` / `opposing_benches`
