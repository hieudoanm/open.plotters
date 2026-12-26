# Chart specification

Every chart kind shares one top-level JSON shape. Unknown fields are ignored, so
specs stay forward-compatible as the engine grows.

## Common fields

| Field       | Type   | Description                                     |
| ----------- | ------ | ----------------------------------------------- |
| `type`      | string | Chart kind — required (see chart types).        |
| `theme`     | string | One of twelve built-in themes — see below.      |
| `palette`   | array  | Data colors cycled when items have none.        |
| `colors`    | object | Theme color overrides (see below).              |
| `title`     | string | Chart title rendered above the plot.            |
| `x_label`   | string | X-axis label (XY and categorical charts).       |
| `y_label`   | string | Y-axis label.                                   |
| `width`     | number | SVG width in px (default 720).                  |
| `height`    | number | SVG height in px (default 420).                 |
| `animation` | object | Declarative CSS-keyframe animation (see below). |

## Kind-specific payloads

| Kind group              | Kinds                                                                                                                                                                                                                                                                                                                 | Payload fields               |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| XY                      | line, area, step_line, stem, connected_scatter, scatter, bubble, hexbin, spline, step_area, polar_scatter, sparkline, spiral                                                                                                                                                                                                                                               | `series[].points`            |
| Category                | bar, column, lollipop, dot_plot, pareto, pie, donut, polar_area, radial_bar, radial_column, waffle, packed_bubble, word_cloud, venn, waterfall, funnel, gauge, treemap, sunburst, icicle, tree, semi_donut, pyramid_chart, proportional_area, diverging_bar, circle_packing, radial_tree, timeline, calendar_heatmap                                                                                                                        | `values[]`                   |
| Multi-series categories | grouped_column, stacked_column, percent_column, grouped_bar, stacked_bar, percent_bar, streamgraph, stacked_area, percent_area, range_area, small_multiples, population_pyramid, bullet, marimekko, horizon, dumbbell, slope, parallel_coordinates, bump, difference_area, bar_in_bar, range_column, range_bar, splom, wind_rose, nested_donut, radial_area, correlogram | `labels` + `series[].values` |
| Samples                 | histogram, boxplot, violin, strip_plot, beeswarm, density, ridgeline, ecdf, qq_plot, raincloud, frequency_polygon, stem_leaf, rug_plot                                                                                                                                                                                                                        | `series[].values`            |
| Multivariate            | radar                                                                                                                                                                                                                                                                                                                 | `labels` + `series[].values` |
| Grid                    | heatmap, matrix_bubble                                                                                                                                                                                                                                                                                                | `heatmap`                    |
| Timeline/financial      | gantt, candlestick, ohlc                                                                                                                                                                                                                                                                                                    | `intervals` / `candles`      |
| Flow networks           | sankey, arc, network, adjacency_matrix, parallel_sets, alluvial                                                                                                                                                                                                                                                                                                  | `links`                      |
| Geographic              | map                                                                                                                                                                                                                                                                                                                   | `map`                        |
| Assembly                | hemicycle, opposing_benches, horseshoe, seat_grid, seat_waffle                                                                                                                                                                                                                                                        | `parties`                    |
| Sport                   | football                                                                                                                                                                                                                                                                                                              | `football`                   |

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

### `theme` — 36 built-in looks

`theme` restyles both the chart chrome (canvas, text, gridlines, axes) and the
data palette in one step:

| Theme             | Look                                                          |
| ----------------- | ------------------------------------------------------------- |
| `light`           | The default — white canvas, neutral chrome (default palette). |
| `dark`            | Deep navy canvas for dark surfaces (default palette).         |
| `solarized`       | Solarized dark — teal canvas, Ethan Schoonover's accents.     |
| `ggplot`          | The R look — grey panel canvas, white gridlines, hue palette. |
| `tableau`         | Tableau 10 categorical palette on white.                      |
| `seaborn`         | seaborn's darkgrid style — blue-grey canvas, deep palette.    |
| `vivid`           | High-saturation palette on white.                             |
| `pastel`          | Soft pastel palette, warm neutral chrome.                     |
| `noir`            | Grayscale monochrome ink on white.                            |
| `corporate`       | Business navy/steel palette on a cool canvas.                 |
| `retro`           | Vintage palette on warm paper.                                |
| `neon`            | Fluorescent palette on near-black.                            |
| `solarized_light` | Solarized light — cream canvas, same accents.                 |
| `dracula`         | The editor theme — purple-dark canvas, candy accents.         |
| `nord`            | Arctic bluish-dark canvas, frost palette.                     |
| `gruvbox`         | Warm retro dark canvas, groovy palette.                       |
| `monokai`         | The editor theme — warm dark canvas, vivid accents.           |
| `tokyo_night`     | Deep blue night canvas, cool neon accents.                    |
| `rose_pine`       | Rosé Pine — muted purple-dark canvas, soft floral palette.    |
| `catppuccin`      | Catppuccin Latte — soft light canvas, soothing palette.       |
| `ocean`           | Aquatic blues with a coral accent on a cool light canvas.     |
| `forest`          | Greens and earth tones on a light green-tinted canvas.        |
| `sunset`          | Warm oranges, reds and purples on a peach canvas.             |
| `colorblind`      | Okabe–Ito — the reference colorblind-safe palette.            |
| `one_dark`        | Atom One Dark — the editor theme.                             |
| `kanagawa`        | Kanagawa — Japanese-ink-inspired dark canvas.                 |
| `everforest`      | Green-tinted dark forest canvas, soft palette.                |
| `palenight`       | Material Palenight — deep indigo canvas.                      |
| `github_dark`     | GitHub's dark canvas and accent palette.                      |
| `high_contrast`   | Maximum ink separation for accessibility.                     |
| `ft`              | Financial Times — pink paper, oxford blue and claret.         |
| `economist`       | The Economist — signature red with blues and teals.           |
| `fivethirtyeight` | The matplotlib classic — grey canvas, bold primaries.         |
| `excel`           | Microsoft Office categorical palette.                         |
| `material`        | Material Design colors on white.                              |
| `candy`           | Playful sweet-shop colors on pink-tinted white.               |

```json
{ "type": "line", "theme": "retro", "series": [] }
```

Renderers flip contrast-sensitive details on the fourteen dark themes (`dark`,
`solarized`, `neon`, `dracula`, `nord`, `gruvbox`, `monokai`, `tokyo_night`,
`rose_pine`, `one_dark`, `kanagawa`, `everforest`, `palenight`, `github_dark`).
A spec's own `palette` and `colors` always override the theme, and candlesticks
keep their semantic green/red unless a palette is explicitly provided. The
engine exposes the full theme metadata — names, dark flags, chrome colors and
palettes — through `themes()` in Rust, WASM and Python for building theme
pickers.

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

## Animation

`animation` animates the chart's graphical marks with declarative CSS keyframes
embedded in the SVG — no JavaScript, so the document stays self-contained and
script-free, and the animation plays even when the SVG is embedded as an
`<img>`. The field is optional; omitting it renders a fully static chart
byte-identical to pre-animation output.

| Key           | Type   | Description                                                                                            |
| ------------- | ------ | ------------------------------------------------------------------------------------------------------ |
| `effect`      | string | `"auto"` (default), `"fade"`, `"grow"` or `"draw"`.                                                    |
| `duration_ms` | number | Per-element animation length in ms (default 700).                                                      |
| `stagger_ms`  | number | Delay between consecutive marks in ms (default 25, compressed so the cascade fits roughly one second). |

`auto` picks the signature effect for the chart kind: stroked paths in line,
step-line, connected-scatter, bump, arc and tree charts **draw themselves in**
(normalised with `pathLength`, so dash timing is independent of path length);
columns, histograms, waterfalls and pareto bars **grow** from the baseline
(horizontal bars grow horizontally); everything else **fades** in with a
staggered document-order cascade. Gridlines, axes and legend join the fade — the
canvas background never animates.

```json
{
  "type": "line",
  "animation": { "effect": "auto", "duration_ms": 900, "stagger_ms": 20 },
  "series": [
    {
      "name": "a",
      "points": [
        { "x": 0, "y": 1 },
        { "x": 1, "y": 3 }
      ]
    }
  ]
}
```

End states are the natural element states, so contexts that do not run CSS
animations (print, most SVG rasterisers) show the finished chart. Users who
prefer reduced motion get the static chart via `prefers-reduced-motion`.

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

Render it in the [gallery](https://hieudoanm.github.io/open.plotters/gallery/)
to see the opposing-bench layout.
