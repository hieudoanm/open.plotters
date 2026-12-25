# 05 — Data model

`ChartSpec` is the only input contract. Key serde types in
`crates/plotters-core/src/model.rs`:

- `ChartKind` — enum of 15 kinds + `parse`/`as_str`/`is_basic`
- `ThemeName` — `light` | `dark`
- `Series` — `{name, color?, points[{x,y,size?}], values[]}` for XY,
  distribution and radar charts
- `CategoryValue` — `{label, value, color?}` for bar, column, pie and donut
  charts
- `HeatmapData`/`HeatmapRow` — grid payload for heatmaps
- `MapData`/`MapRegionValue` — embedded map selection plus regional values/colors
- `PartySeats` — `{party, abbreviation?, seats, color}` for assemblies
- `RenderOutput` — `{kind, width, height, svg}` returned to callers
- `MapCatalogEntry`/`MapVariant` — metadata for `map_catalog()`
- `ChartTypeInfo` — metadata for `chart_types()`

JSON field names are `snake_case`; unknown fields are ignored (forward
compatibility). Direct color fields accept plain CSS color strings but reject
markup, quotes, CSS rule syntax, backslashes, entity references and `url()`;
interpolation endpoint colors must be hexadecimal so gradients are well-defined.
