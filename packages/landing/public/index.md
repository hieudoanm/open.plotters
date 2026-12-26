# OpenPlotters

OpenPlotters is an open-source charting library written in Rust: a JSON chart
specification in, a self-contained SVG document out — natively, in Python, or in
the browser via WebAssembly.

## Pages

- [Home](https://hieudoanm.github.io/open.plotters/)
- [Gallery](https://hieudoanm.github.io/open.plotters/gallery/) — hub for the
  live WASM renderers:
  [charts](https://hieudoanm.github.io/open.plotters/gallery/charts/),
  [legislation](https://hieudoanm.github.io/open.plotters/gallery/legislation/),
  [football](https://hieudoanm.github.io/open.plotters/gallery/football/) and
  [maps](https://hieudoanm.github.io/open.plotters/gallery/maps/)
- [Documentation](https://hieudoanm.github.io/open.plotters/docs/) — guides and
  API references

## Chart types

Seventy-two statistical kinds plus geographic and legislative charts share one
JSON spec format with light and dark themes plus `palette`/`colors` overrides:

- XY: line, area, step_line, stem, connected_scatter, scatter, bubble, hexbin
- Categorical/radial: bar, column, lollipop, dot_plot, pareto, pie, donut,
  polar_area, radial_bar, radial_column, waffle, packed_bubble, word_cloud, venn
- Grouped and stacked: grouped_column, stacked_column, percent_column,
  grouped_bar, stacked_bar, percent_bar, streamgraph, stacked_area,
  percent_area, range_area, small_multiples, population_pyramid, bullet, bump,
  difference_area, bar_in_bar, range_column, range_bar
- Distributions: histogram, boxplot, violin, strip_plot, beeswarm, density,
  ridgeline, ecdf, qq_plot, raincloud
- Matrix and multivariate: heatmap, matrix_bubble, radar, dumbbell, slope,
  parallel_coordinates, horizon, splom, chord
- Flow and part-to-whole: waterfall, funnel, gauge, treemap, sunburst, icicle,
  tree, marimekko, sankey, arc, network
- Timeline/financial: gantt, candlestick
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
