# 02 — Features

## Chart kinds (79)

Seventy-two general statistical kinds:

- XY: `line`, `area`, `step_line`, `stem`, `connected_scatter`, `scatter`,
  `bubble`, `hexbin`
- Categorical/radial: `bar`, `column`, `lollipop`, `dot_plot`, `pareto`, `pie`,
  `donut`, `polar_area`, `radial_bar`, `radial_column`, `waffle`,
  `packed_bubble`, `word_cloud`, `venn`
- Grouped/stacked categories: `grouped_column`, `stacked_column`,
  `percent_column`, `grouped_bar`, `stacked_bar`, `percent_bar`, `streamgraph`,
  `stacked_area`, `percent_area`, `range_area`, `small_multiples`,
  `population_pyramid`, `bullet`, `bump`, `difference_area`, `bar_in_bar`,
  `range_column`, `range_bar`
- Distribution: `histogram`, `boxplot`, `violin`, `strip_plot`, `beeswarm`,
  `density`, `ridgeline`, `ecdf`, `qq_plot`, `raincloud`
- Multivariate/grid: `radar`, `heatmap`, `matrix_bubble`, `dumbbell`, `slope`,
  `parallel_coordinates`, `horizon`, `splom`, `chord`
- Flow/part-to-whole: `waterfall`, `funnel`, `gauge`, `treemap`, `sunburst`,
  `icicle`, `tree`, `marimekko`, `sankey`, `arc`, `network`
- Timeline/financial: `gantt`, `candlestick`

Specialized kinds:

- Geographic: `map`
- Assembly: `hemicycle`, `opposing_benches`, `horseshoe`, `seat_grid`,
  `seat_waffle`
- Sport: `football` — one or two team formations on a football pitch from
  hyphenated line notation ("4-4-2"), payload `football{home,away?}`

Aliases accepted by `ChartKind::parse`: `horizontal_bar`, `vertical_bar`,
`clustered_column`, `clustered_bar`, `doughnut`, `stream_graph`, `stream`,
`lollipop_chart`, `polar-area`, `rose`, `nightingale`, `step`, `cleveland`,
`pareto_chart`, `radial-bar`, `jitter`, `swarm`, `kde`, `joyplot`,
`empirical_cdf`, `dumbbell_chart`, `slopegraph`, `parallel`, `box_plot`,
`violin_plot`, `heat_map`, `spider`, `choropleth`, `semicircle`, `westminster`,
`opposing-benches`, `needle`, `stem_plot`, `hex_bin`, `hexagonal_binning`,
`stacked-area`, `waffle_chart`, `isotype`, `tornado`, `butterfly`, `pyramid`,
`mosaic`, `mekko`, `horizon_chart`, `percent_stacked_column`,
`normalized_column`, `bullet_chart`, `bullet_graph`, `partition`, `balloon`,
`balloon_plot`, `bubble_matrix`, `trajectory`, `connected-scatter`,
`percent_stacked_area`, `normalized_area`, `band`, `confidence_band`,
`span_area`, `radial-column`, `circular_barplot`, `radial_barplot`,
`packed-bubble`, `proportional_circles`, `qq`, `q-q`, `quantile_quantile`,
`raincloud_plot`, `trellis`, `small-multiples`, `facets`, `tree_diagram`,
`gantt_chart`, `candles`, `ohlc`, `sankey_diagram`, `alluvial`,
`scatter_matrix`, `scatterplot_matrix`, `pairs`, `chord_diagram`, `arc_diagram`,
`node_link`, `graph`, `wordcloud`, `tag_cloud`, `venn_diagram`, `bump_chart`,
`ranking`, `difference`, `deviation_area`, `bar-in-bar`, `nested_bar`,
`floating_column`, `span_column`, `floating_bar`, `span_bar`,
`percent_stacked_bar`, `normalized_bar`, `horseshoe_seating`, `u_shape`,
`u-shape`, `seat-grid`, `rectangular_grid`, `seat_rectangle`, `seat-waffle`,
`waffle_seats` and `chamber_waffle`.

## Spec format

Top-level: `type` (required), `theme`, `palette`, `colors`, `title`, `x_label`,
`y_label`, `width`, `height`, plus kind-specific payloads (`series`, `values`,
`heatmap`, `map`, `labels`, `parties`, `intervals`, `candles`, `links`). Unknown
fields ignored.

## Host APIs

WASM exports `render(specJson)`, `render_diagnostic(specJson)`, `chart_types()`,
`example_chart(kind)`, `map_catalog()`, `map_regions(code, variant)` and
`example_map(code, variant)`. Successful values are JSON strings; fallible
lookup/render helpers may return `null`, while `render_diagnostic` preserves
validation errors.

The Python package exposes the same seven operations as dict-based functions:
`render`, `render_diagnostic`, `chart_types`, `example_chart`, `map_catalog`,
`map_regions` and `example_map`.

## Landing

`/` home, `/gallery/` live renderers split into charts, legislation and maps
sections, `/docs/` documentation with search.

## Maps

`map` charts select an embedded asset with `map.code` (for example `world`,
`usa`, `ind`, `can`) and optional `map.variant` (`outline` or `hexagon` where
available). `map.regions[]` accepts region ids with numeric `value` for a
choropleth or explicit `color` for categorical fills. Region matching is
case-insensitive; ids are the path/state codes embedded in each SVG map. Country
outline assets generally expose first-level administrative subdivisions —
Canadian provinces, US states, Indian states, Brazilian states, Japanese
prefectures and comparable regions — as individual paths. `map_regions` is the
discovery API for exact geometry-dependent ids, and `example_map` constructs a
deterministic mock spec from a sample of them.
