# Chart specification

Every chart kind shares one top-level JSON shape. Unknown fields are ignored, so
specs stay forward-compatible as the engine grows.

## Common fields

| Field     | Type   | Description                               |
| --------- | ------ | ----------------------------------------- |
| `type`    | string | Chart kind — required (see chart types).  |
| `theme`   | string | `"light"` (default) or `"dark"`.          |
| `palette` | array  | Data colors cycled when items have none.  |
| `colors`  | object | Theme color overrides (see below).        |
| `title`   | string | Chart title rendered above the plot.      |
| `x_label` | string | X-axis label (XY and categorical charts). |
| `y_label` | string | Y-axis label.                             |
| `width`   | number | SVG width in px (default 720).            |
| `height`  | number | SVG height in px (default 420).           |

## Kind-specific payloads

| Kind group              | Kinds                                                                                                                                                                                                                                                                                                                 | Payload fields               |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| XY                      | line, area, step_line, stem, connected_scatter, scatter, bubble, hexbin                                                                                                                                                                                                                                               | `series[].points`            |
| Category                | bar, column, lollipop, dot_plot, pareto, pie, donut, polar_area, radial_bar, radial_column, waffle, packed_bubble, word_cloud, venn, waterfall, funnel, gauge, treemap, sunburst, icicle, tree                                                                                                                        | `values[]`                   |
| Multi-series categories | grouped_column, stacked_column, percent_column, grouped_bar, stacked_bar, percent_bar, streamgraph, stacked_area, percent_area, range_area, small_multiples, population_pyramid, bullet, marimekko, horizon, dumbbell, slope, parallel_coordinates, bump, difference_area, bar_in_bar, range_column, range_bar, splom | `labels` + `series[].values` |
| Samples                 | histogram, boxplot, violin, strip_plot, beeswarm, density, ridgeline, ecdf, qq_plot, raincloud                                                                                                                                                                                                                        | `series[].values`            |
| Multivariate            | radar                                                                                                                                                                                                                                                                                                                 | `labels` + `series[].values` |
| Grid                    | heatmap, matrix_bubble                                                                                                                                                                                                                                                                                                | `heatmap`                    |
| Timeline/financial      | gantt, candlestick                                                                                                                                                                                                                                                                                                    | `intervals` / `candles`      |
| Flow networks           | sankey, arc, network                                                                                                                                                                                                                                                                                                  | `links`                      |
| Geographic              | map                                                                                                                                                                                                                                                                                                                   | `map`                        |
| Assembly                | hemicycle, opposing_benches, horseshoe, seat_grid, seat_waffle                                                                                                                                                                                                                                                        | `parties`                    |

See [chart types](../guides/chart-types.md) for the exact shape each kind
expects — the engine validates required fields and returns a diagnostic
describing what is missing or inconsistent.

## Colors

`color` fields accept plain CSS color strings such as hex colors, named colors,
`rgb()` and `hsl()`. Values containing markup, quotes, CSS rule syntax,
backslashes, entity references or `url()` are rejected so user-controlled specs
cannot break out of SVG attributes or embedded styles. Heatmap and choropleth
interpolation endpoints (`min_color`/`max_color`) must be hexadecimal `#rgb` or
`#rrggbb` colors.

### `palette` — data colors

`palette` is an array of CSS colors used for data elements — series, categories,
pie slices, treemap tiles — that do not declare their own `color`. Items cycle
through the palette in order; an explicit per-item `color` always wins. When
`palette` is empty or omitted, the built-in 12-color default applies.

```json
{
  "type": "pie",
  "palette": ["#0ea5e9", "#f97316", "#22c55e"],
  "values": [
    { "label": "A", "value": 4 },
    { "label": "B", "value": 3, "color": "#e11d48" }
  ]
}
```

### `colors` — chart chrome

`colors` restyles the non-data chrome of the chart on top of the light/dark
`theme`. Every key is optional; omitted keys keep the theme default.

| Key          | Paints                                        |
| ------------ | --------------------------------------------- |
| `background` | Chart canvas.                                 |
| `foreground` | Title text.                                   |
| `muted`      | Axis tick labels, axis titles, legend labels. |
| `grid`       | Gridlines.                                    |
| `axis`       | Axis lines.                                   |
| `panel`      | Map base fill and legislative bench chrome.   |

```json
{
  "type": "line",
  "theme": "dark",
  "colors": { "background": "#0f172a", "grid": "#1e293b", "muted": "#94a3b8" }
}
```

## Aliases

`ChartKind::parse` accepts common synonyms so specs written for other tools
still load: `horizontal_bar`, `vertical_bar`, `clustered_column`,
`clustered_bar`, `doughnut`, `stream_graph`, `stream`, `lollipop_chart`,
`polar-area`, `rose`, `nightingale` (polar area), `radial-bar`, `circular_bar`,
`step`, `stepline` (step line), `cleveland`, `dotplot` (dot plot),
`pareto_chart`, `strip`, `jitter` (strip plot), `swarm` (beeswarm), `kde`,
`density_plot` (density), `ridge`, `joyplot` (ridgeline), `empirical_cdf`
(ecdf), `dumbbell_chart`, `slopegraph` (slope), `parallel`, `parallel_coords`
(parallel coordinates), `box_plot`, `violin_plot`, `heat_map`, `spider` (radar),
`choropleth` (map), `semicircle` (hemicycle), `westminster` and
`opposing-benches` (opposing benches), `u_shape` (horseshoe), `seat-grid` (seat
grid) and `chamber_waffle` (seat waffle).

## Example

```json
{
  "type": "opposing_benches",
  "theme": "dark",
  "title": "UK House of Commons",
  "parties": [
    { "party": "Labour", "seats": 412, "color": "#ef4444", "government": true },
    { "party": "Conservative", "seats": 121, "color": "#3b82f6" }
  ]
}
```

Render it in the
[playground](https://hieudoanm.github.io/open.plotters/playground/) to see the
opposing-bench layout.
