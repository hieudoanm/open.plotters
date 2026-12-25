# 02 — Features

## Chart kinds (27)

Twenty-four general statistical kinds:

- XY: `line`, `area`, `scatter`, `bubble`
- Categorical: `bar`, `column`, `lollipop`, `pie`, `donut`, `polar_area`
- Grouped/stacked categories: `grouped_column`, `stacked_column`, `grouped_bar`,
  `stacked_bar`, `streamgraph`
- Distribution: `histogram`, `boxplot`, `violin`
- Multivariate/grid: `radar`, `heatmap`
- Flow/part-to-whole: `waterfall`, `funnel`, `gauge`, `treemap`

Specialized kinds:

- Geographic: `map`
- Assembly: `hemicycle`, `opposing_benches`

Aliases accepted by `ChartKind::parse`: `horizontal_bar`, `vertical_bar`,
`clustered_column`, `clustered_bar`, `doughnut`, `stream_graph`, `stream`,
`lollipop_chart`, `polar-area`, `rose`, `nightingale`, `box_plot`,
`violin_plot`, `heat_map`, `spider`, `choropleth`, `semicircle`, `westminster`
and `opposing-benches`.

## Spec format

Top-level: `type` (required), `theme`, `title`, `x_label`, `y_label`, `width`,
`height`, plus kind-specific payloads (`series`, `values`, `heatmap`, `map`,
`labels`, `parties`). Unknown fields ignored.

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

`/` home, `/playground/` live renderers split into charts, legislation and maps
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
