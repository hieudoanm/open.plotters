# Chart types

One hundred and three chart kinds ship with the engine. `chart_types()` enumerates them
in Rust, WASM and Python with titles, descriptions and payload hints — the
gallery and gallery are driven by that same list, so docs and UI never drift
apart. Ninety-six kinds are general statistical charts; `map` is the geographic
kind and `hemicycle`, `opposing_benches`, `horseshoe`, `seat_grid` and
`seat_waffle` are the specialized legislative kinds.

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
| `spline`            | `series[].points[{x,y}]`      | Cubic spline smoothing through every point (`smooth_line`).    |
| `step_area`         | `series[].points[{x,y}]`      | Step interpolation with a filled area.                         |
| `polar_scatter`     | `series[].points[{x,y}]`      | x is the angular coordinate, y the radius (`polar_plot`).      |
| `sparkline`         | `series[].points[{x,y}]`      | Axes-free compact trend with subtle fill.                      |
| `spiral`            | `series[].points[{x,y}]`      | Cyclical series wound around a spiral (`time_spiral`).         |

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
| `word_cloud`    | `values[{label,value,color?}]` | Frequency-scaled words in a deterministic spiral.        |
| `venn`          | `values[{label,value}]`        | Two/three-set overlaps; labels join sets with `&`.       |
| `semi_donut`    | `values[{label,value,color?}]` | Half-circle ring composition (`half_donut`).             |
| `pyramid_chart` | `values[{label,value,color?}]` | Inverted funnel tapering to the apex (`inverted_funnel`). |
| `proportional_area` | `values[{label,value,color?}]` | Squares sized by value (`proportional_squares`).     |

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
| `percent_bar`          | horizontal    | 100%-normalized stacked bars (`normalized_bar`).          |
| `range_column`         | vertical      | Floating spans between two series (`floating_column`).    |
| `range_bar`            | horizontal    | Floating spans between two series (`floating_bar`).       |
| `difference_area`      | horizontal    | Sign-split deviation fill; exactly two series.            |
| `bar_in_bar`           | horizontal    | Nested bars comparing two series (`nested_bar`).          |
| `bump`                 | horizontal    | Rank changes across ordered points (`bump_chart`).        |
| `wind_rose`            | radial        | Stacked directional sectors (`windrose`).               |
| `nested_donut`         | radial        | Concentric composition rings per series (`multi_ring`). |
| `radial_area`          | radial        | Filled area wrapped around a polar grid.                |
| `diverging_bar`        | horizontal    | Signed values from a center baseline (`likert`).        |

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
| `frequency_polygon` | `series[].values[]` samples         | Binned distribution as a closed polyline.                  |
| `stem_leaf`   | `series[].values[]` samples         | Tukey stem-and-leaf digit display (`stemplot`).             |
| `rug_plot`    | `series[].values[]` samples         | One tick per observation along the axis (`rug`).            |

## Matrix and multivariate charts

| Kind            | Payload                                            | Notes                                            |
| --------------- | -------------------------------------------------- | ------------------------------------------------ |
| `heatmap`       | `heatmap.columns` + `heatmap.rows[{label,values}]` | Color-scaled matrix (`heat_map`).                |
| `matrix_bubble` | `heatmap.columns` + `heatmap.rows[{label,values}]` | Balloon plot sized by value (`balloon`).         |
| `radar`         | `labels` + `series[].values[]`                     | One value per label (`spider`).                  |
| `splom`         | `labels` + `series[].values[]`                     | Scatter plot matrix across dimensions (`pairs`). |
| `chord`         | `heatmap.rows[{label,values}]` square matrix       | Ribbons joining entity arcs (`chord_diagram`).   |
| `correlogram`    | `series[].values[]` aligned observations            | Pairwise Pearson correlations (`correlation_matrix`). |
| `adjacency_matrix` | `links[{source,target,value}]`                | Network as a symmetric matrix (`matrix_diagram`).       |
| `parallel_sets` | `links[{source,target,value}]`                     | Categorical co-occurrence ribbons (`parsets`).       |
| `calendar_heatmap` | `values[{label:YYYY-MM-DD,value}]`            | Daily intensities on a calendar grid (`calendar`).      |

## Flow and part-to-whole charts

| Kind        | Payload                             | Notes                                                           |
| ----------- | ----------------------------------- | --------------------------------------------------------------- |
| `waterfall` | `values[{label,value,color?}]`      | Positive and negative contributions to a running total.         |
| `funnel`    | `values[{label,value,color?}]`      | Ordered stage conversion; values must be non-negative.          |
| `gauge`     | one `values[]` item                 | Single percentage from 0 to 100 on a semicircular scale.        |
| `treemap`   | `values[{label,value,color?}]`      | Non-negative proportions as rectangular areas.                  |
| `sunburst`  | `values[{label,value}]` path labels | Hierarchical radial partition; labels use `parent/child` paths. |
| `icicle`    | `values[{label,value}]` path labels | Hierarchical rectangular partition (`partition`).               |
| `tree`     | `values[{label,value}]` path labels | Node-link hierarchy from slash-separated paths.             |
| `circle_packing` | `values[{label,value}]` path labels | Nested circles for hierarchy (`packed_circles`).        |
| `radial_tree` | `values[{label,value}]` path labels    | Node-link hierarchy radiating from the center.          |

## Timeline and financial charts

| Kind          | Payload                                | Notes                                           |
| ------------- | -------------------------------------- | ----------------------------------------------- |
| `gantt`       | `intervals[{label,start,end,group?}]`  | Task bars on a shared timeline (`gantt_chart`). |
| `candlestick` | `candles[{label,open,high,low,close}]` | OHLC price candles.                    |
| `ohlc`        | `candles[{label,open,high,low,close}]` | Ticked open/close bars instead of candle bodies.      |
| `timeline`    | `values[{label,value}]`                | Milestones on a numeric axis with alternating callouts. |

## Flow network charts

| Kind      | Payload                        | Notes                                                   |
| --------- | ------------------------------ | ------------------------------------------------------- |
| `sankey`  | `links[{source,target,value}]` | Weighted flow ribbons between nodes.            |       |
| `arc`     | `links[{source,target,value}]` | Nodes on a baseline joined by arcs (`arc_diagram`).     |
| `network` | `links[{source,target,value}]` | Circular node-link layout by flow volume (`node_link`). |
| `alluvial` | `links[{source,target,value}]`          | Full-height stage columns with redistribution ribbons.   |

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
| `horseshoe`        | `parties[{party,seats,color,abbreviation?}]`             | U-shaped chamber sweeping 270 degrees (`u_shape`).               |
| `seat_grid`        | `parties[{party,seats,color,abbreviation?}]`             | Rectangular dot grid in contiguous party blocks.                 |
| `seat_waffle`      | `parties[{party,seats,color,abbreviation?}]`             | Waffle tile grid, one tile per seat (`chamber_waffle`).          |

For `opposing_benches`, parties with `"government": true` are placed on the
government bench and all others on the opposition bench. When no party declares
the flag, the largest party is treated as the government side.

## Football formations

| Kind       | Payload                                                                   | Notes                                  |
| ---------- | ------------------------------------------------------------------------- | -------------------------------------- |
| `football` | `football{home{formation,color?,name?,players?[11]},away?{…}}`          | One or two formations on a football pitch (`soccer`, `lineup`). |

The `formation` string is classic hyphenated line notation — `4-4-2`,
`4-2-3-1`, `3-5-2` — ordered defense to attack and summing to ten outfield
players; the goalkeeper is implicit. With only a `home` team the formation
attacks left-to-right across the full pitch; with `away` present the pitch
splits into mirrored halves — home defends the left goal, away the right.
`players` is an optional list of exactly eleven labels (shirt numbers or short
names) in goalkeeper-then-lines order. Team `color` defaults to classic red
for the home side and blue for the away side; `name` feeds the legend when
`show_legend` is enabled.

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
`bullet_graph`, `partition`, `balloon`, `balloon_plot`, `bubble_matrix`,
`trajectory`, `connected-scatter`, `percent_stacked_area`, `normalized_area`,
`band`, `confidence_band`, `span_area`, `radial-column`, `circular_barplot`,
`radial_barplot`, `packed-bubble`, `proportional_circles`, `qq`, `q-q`,
`quantile_quantile`, `raincloud_plot`, `trellis`, `small-multiples`, `facets`,
`tree_diagram`, `gantt_chart`, `candles`, `sankey_diagram`,
`scatter_matrix`, `scatterplot_matrix`, `pairs`, `chord_diagram`, `arc_diagram`,
`node_link`, `graph`, `wordcloud`, `tag_cloud`, `venn_diagram`, `bump_chart`,
`ranking`, `difference`, `deviation_area`, `bar-in-bar`, `nested_bar`,
`floating_column`, `span_column`, `floating_bar`, `span_bar`,
`percent_stacked_bar`, `normalized_bar`, `horseshoe_seating`, `u_shape`,
`u-shape`, `seat-grid`, `rectangular_grid`, `seat_rectangle`, `seat-waffle`,
`waffle_seats` and `chamber_waffle` in addition to the canonical names above.

## Picking a kind

- Trend over an ordered domain → `line` or `area`; discrete step changes →
  `step_line`
- Compare one series across categories → `column` / `bar` / `lollipop` /
  `dot_plot`; prioritize contributors → `pareto`
- Compare magnitudes radially → `polar_area`; progress toward a maximum per
  category → `radial_bar`; text frequency emphasis → `word_cloud`; set overlap
  sizes → `venn`
- Compare several series across shared categories → grouped or stacked
  column/bar; emphasize flowing composition over time → `streamgraph`;
  part-to-whole composition over time → `stacked_area`; compare proportional mix
  → `percent_column` / `percent_bar`; pairwise variable relationships → `splom`
- Compare two groups per category back to back → `population_pyramid`; actual
  performance vs target → `bullet`; column width and height both meaningful →
  `marimekko`; dense rows of many overlapping series → `horizon`
- Change between two paired values per category → `dumbbell`; rank change across
  ordered points → `slope`; continuous lower/upper bounds over a domain →
  `range_area`; one panel per series → `small_multiples`; categorical min/max
  spans → `range_column` / `range_bar`; deviation between two series →
  `difference_area`; two nested magnitudes per category → `bar_in_bar`; ranking
  over time → `bump`; proportional mix horizontally → `percent_bar`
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
- Flow quantities between stages or entities → `sankey`; pairwise exchange
  magnitudes → `chord`; relational structure on a baseline → `arc`; general
  node-link relationships → `network`
- Regional numeric or categorical values → `map`
- Legislative seat allocation → `hemicycle` / `opposing_benches`; U-shaped
  chamber → `horseshoe`; rectangular party blocks → `seat_grid`; per-seat tile
  grid → `seat_waffle`
- Smoothed or stepped trends → `spline` / `step_area`; compact inline trend →
  `sparkline`; cyclical time series → `spiral`; angular position data →
  `polar_scatter`
- Half-ring KPI composition → `semi_donut`; inverted funnel hierarchy of
  priorities → `pyramid_chart`; direct area comparison → `proportional_area`;
  directional intensity → `wind_rose`; multi-ring composition → `nested_donut`;
  filled polar profile → `radial_area`
- Signed sentiment/deviation per category → `diverging_bar`
- Distribution shape alternatives → `frequency_polygon` / `stem_leaf` /
  `rug_plot`
- Pairwise correlations → `correlogram`; network as matrix →
  `adjacency_matrix`; category co-occurrence → `parallel_sets`; daily activity
  → `calendar_heatmap`
- Nested hierarchy circles → `circle_packing`; radiating hierarchy →
  `radial_tree`; stage-to-stage redistribution → `alluvial`
- Tick-mark price bars → `ohlc`; milestone events → `timeline`
- Team formations on a pitch → `football`
