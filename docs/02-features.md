# 02 — Features

## Chart kinds (15)

XY: `line`, `area`, `scatter`, `bubble`
Category: `bar`, `column`, `pie`, `donut`, `histogram`, `boxplot`, `radar`
Special: `heatmap`, `map`, `parliament`, `congress`

Aliases accepted by `ChartKind::parse`: `horizontal_bar`, `vertical_bar`,
`doughnut`, `box_plot`, `heat_map`, `spider`, `choropleth`, `hemicycle`.

## Spec format

Top-level: `type` (required), `theme`, `title`, `x_label`, `y_label`,
`width`, `height`, plus kind-specific payloads (`series`, `values`,
`heatmap`, `map`, `labels`, `parties`). Unknown fields ignored.

## WASM API

`render(specJson)`, `render_diagnostic(specJson)`, `chart_types()`,
`example_chart(kind)`, `map_catalog()` — all return JSON strings.

## Landing

`/` home, `/playground/` live renderer, `/docs/` documentation with search.

## Maps

`map` charts select an embedded asset with `map.code` (for example `world`,
`usa`, `ind`) and optional `map.variant` (`hexagon` where available).
`map.regions[]` accepts region ids with numeric `value` for a choropleth or
explicit `color` for categorical fills. Region matching is case-insensitive;
ids are the path/state codes embedded in each SVG map.
