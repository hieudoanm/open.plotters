# 02 — Features

## Chart kinds (15)

- XY: `line`, `area`, `scatter`, `bubble`
- Categorical: `bar`, `column`, `pie`, `donut`
- Distribution: `histogram`, `boxplot`
- Multivariate/grid: `radar`, `heatmap`
- Geographic: `map`
- Assembly: `hemicycle`, `opposing_benches`

Aliases accepted by `ChartKind::parse`: `horizontal_bar`, `vertical_bar`,
`doughnut`, `box_plot`, `heat_map`, `spider`, `choropleth`, `semicircle`,
`westminster`.

## Spec format

Top-level: `type` (required), `theme`, `title`, `x_label`, `y_label`,
`width`, `height`, plus kind-specific payloads (`series`, `values`,
`heatmap`, `map`, `labels`, `parties`). Unknown fields ignored.

## Host APIs

WASM exports `render(specJson)`, `render_diagnostic(specJson)`,
`chart_types()`, `example_chart(kind)` and `map_catalog()`. Successful values
are JSON strings; fallible lookup/render helpers may return `null`, while
`render_diagnostic` preserves validation errors.

The Python package exposes the same five operations as dict-based functions:
`render`, `render_diagnostic`, `chart_types`, `example_chart`, `map_catalog`.

## Landing

`/` home, `/playground/` live renderers split into charts, legislation and
maps sections, `/docs/` documentation with search.

## Maps

`map` charts select an embedded asset with `map.code` (for example `world`,
`usa`, `ind`) and optional `map.variant` (`hexagon` where available).
`map.regions[]` accepts region ids with numeric `value` for a choropleth or
explicit `color` for categorical fills. Region matching is case-insensitive;
ids are the path/state codes embedded in each SVG map.
