# Chart specification

Every chart kind shares one top-level JSON shape. Unknown fields are ignored, so
specs stay forward-compatible as the engine grows.

## Common fields

| Field     | Type   | Description                               |
| --------- | ------ | ----------------------------------------- |
| `type`    | string | Chart kind — required (see chart types).  |
| `theme`   | string | `"light"` (default) or `"dark"`.          |
| `title`   | string | Chart title rendered above the plot.      |
| `x_label` | string | X-axis label (XY and categorical charts). |
| `y_label` | string | Y-axis label.                             |
| `width`   | number | SVG width in px (default 720).            |
| `height`  | number | SVG height in px (default 420).           |

## Kind-specific payloads

| Kind group              | Kinds                                                                            | Payload fields               |
| ----------------------- | -------------------------------------------------------------------------------- | ---------------------------- |
| XY                      | line, area, scatter, bubble                                                      | `series[].points`            |
| Category                | bar, column, lollipop, pie, donut, polar_area, waterfall, funnel, gauge, treemap | `values[]`                   |
| Multi-series categories | grouped_column, stacked_column, grouped_bar, stacked_bar, streamgraph            | `labels` + `series[].values` |
| Samples                 | histogram, boxplot, violin                                                       | `series[].values`            |
| Multivariate            | radar                                                                            | `labels` + `series[].values` |
| Grid                    | heatmap                                                                          | `heatmap`                    |
| Geographic              | map                                                                              | `map`                        |
| Assembly                | hemicycle, opposing_benches                                                      | `parties`                    |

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

## Aliases

`ChartKind::parse` accepts common synonyms so specs written for other tools
still load: `horizontal_bar`, `vertical_bar`, `clustered_column`,
`clustered_bar`, `doughnut`, `stream_graph`, `stream`, `lollipop_chart`,
`polar-area`, `rose`, `nightingale` (polar area), `box_plot`, `violin_plot`,
`heat_map`, `spider` (radar), `choropleth` (map), `semicircle` (hemicycle),
`westminster` and `opposing-benches` (opposing benches).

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
