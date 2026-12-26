# OpenPlotters

OpenPlotters is an open-source charting library written in Rust: a JSON chart
specification in, a self-contained SVG document out — natively, in Python, or in
the browser via WebAssembly.

## Pages

- [Home](https://hieudoanm.github.io/open.plotters/)
- [Playground](https://hieudoanm.github.io/open.plotters/playground/) — hub for
  the live WASM renderers:
  [charts](https://hieudoanm.github.io/open.plotters/playground/charts/),
  [legislation](https://hieudoanm.github.io/open.plotters/playground/legislation/)
  and [maps](https://hieudoanm.github.io/open.plotters/playground/maps/)
- [Documentation](https://hieudoanm.github.io/open.plotters/docs/) — guides and
  API references

## Chart types

Seventy-two statistical kinds plus geographic and legislative charts share one
JSON spec format with light and dark themes plus `palette`/`colors` overrides:

- XY: line, area, step_line, scatter, bubble
- Categorical: bar, column, lollipop, dot_plot, pareto, pie, donut, polar_area,
  radial_bar
- Grouped and stacked: grouped_column, stacked_column, grouped_bar, stacked_bar,
  streamgraph
- Distributions: histogram, boxplot, violin, strip_plot, beeswarm, density,
  ridgeline, ecdf
- Matrix and multivariate: heatmap, radar, dumbbell, slope, parallel_coordinates
- Flow and part-to-whole: waterfall, funnel, gauge, treemap
- Geographic: map
- Legislative: hemicycle, opposing_benches, horseshoe, seat_grid, seat_waffle

The map kind renders regional values on a 226-entry embedded atlas of outline
and hexagon maps. Country outline geometry exposes first-level subdivisions —
provinces, states, prefectures and equivalent regions — through exact ids that
can be discovered with `map_regions`.

## Links

- [GitHub repository](https://github.com/hieudoanm/open.plotters)
- [llms.txt](https://hieudoanm.github.io/open.plotters/llms.txt) — LLM-friendly
  site summary
