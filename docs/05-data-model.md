# 05 — Data model

`ChartSpec` is the only input contract. Key serde types in
`crates/plotters-core/src/model.rs`:

- `ChartKind` — enum of 103 kinds + `parse`/`as_str`/`is_basic`
- `ThemeName` — `light` | `dark`
- `ThemeColors` — optional `colors` overrides for background, foreground, muted,
  grid, axis and panel chrome; `palette` on the spec overrides the default
  data-color cycle
- `Series` — `{name, color?, points[{x,y,size?}], values[]}` for XY,
  grouped/stacked, streamgraph, multivariate, distribution and radar charts
- `CategoryValue` — `{label, value, color?}` for categorical, polar-area,
  waterfall, funnel, gauge and treemap charts
- `HeatmapData`/`HeatmapRow` — grid payload for heatmaps
- `MapData`/`MapRegionValue` — embedded map selection plus regional
  values/colors
- `PartySeats` — `{party, abbreviation?, seats, color, government?}` for
  assemblies
- `Interval` — `{label, start, end, group?}` for gantt timelines
- `Candle` — `{label, open, high, low, close}` for candlestick charts
- `Link` — `{source, target, value}` for sankey flows
- `RenderOutput` — `{kind, width, height, svg}` returned to callers
- `MapCatalogEntry`/`MapVariant` — metadata for `map_catalog()`
- `MapRegionInfo` — `{id,label}` for selectable regions returned by
  `map_regions()`
- `ChartTypeInfo` — metadata for `chart_types()`

JSON field names are `snake_case`; unknown fields are ignored (forward
compatibility). Direct color fields accept plain CSS color strings but reject
markup, quotes, CSS rule syntax, backslashes, entity references and `url()`;
interpolation endpoint colors must be hexadecimal so gradients are well-defined.
