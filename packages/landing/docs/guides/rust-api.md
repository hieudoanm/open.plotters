# Rust API

The library crate is `plotters-core`; its library name is `plot`, so imports
read `use plot::...`.

## Entry points

### `render(spec: &ChartSpec) -> Result<String, String>`

Validates an already-parsed spec and returns the SVG document.

### `render_json(spec_json: &str) -> Result<RenderOutput, String>`

Parses JSON and renders in one call — the shortest path for CLI tools and tests.
`RenderOutput` is `{ kind, width, height, svg }`.

### `themes() -> serde_json::Value`

The twenty-four built-in themes — name, dark flag, chrome colors and data
palette.

### `chart_types() -> Vec<ChartTypeInfo>` / `example_chart(kind)`

Enumerate all 78 kinds and fetch built-in example specs. UIs (like the landing
gallery) use these so documentation and pickers stay in sync.

### `map_catalog() -> &'static [MapCatalogEntry]`

Metadata for the embedded world atlas: country/region codes, display names,
dimensions, outline assets and hexagon variants.

### `map_regions(code, variant) -> Result<Vec<MapRegionInfo>, String>`

Returns the exact region ids and display labels exposed by one map geometry.
Pass `None` for the default asset, `Some("outline")` for outline geometry, or a
catalog variant such as `Some("hexagon")`. Country outlines generally use
first-level administrative subdivision ids (for example `CA-ON` or `US-CA`);
cartogram variants can use different compact ids (for example `CA`).

### `example_map(code, variant) -> Result<serde_json::Value, String>`

Builds a deterministic example map spec using a sample of the regions returned
by `map_regions`. This is intended for demos, smoke tests and documentation —
not as a source of real-world data.

## Types

- `ChartSpec` — the deserialized top-level spec (`type`, `theme`, `title`,
  labels, dimensions, payload).
- `ChartKind` — enum of the 78 kinds; `ChartKind::parse` accepts the aliases
  listed in [chart types](chart-types.md).
- `Series` — XY points and/or numeric samples, depending on the chart kind.
- `CategoryValue` — labelled values for categorical, flow, gauge and treemap
  charts.
- `MapData` / `MapRegionValue` — map selection, variant and regional fills.
- `MapCatalogEntry` / `MapVariant` — embedded atlas metadata.
- `MapRegionInfo` — one selectable map region: `{ id, label }`.
- `PartySeats` — party name, seat count, color, optional abbreviation and
  optional government-bench flag for `opposing_benches`.
- `ThemeName` — `light` / `dark`.
- `RenderOutput` — `{ kind, width, height, svg }`.

## Errors

Validation failures are returned as readable `String` errors, never panicked:
empty series, matrix series whose lengths do not match `labels[]`, mismatched
heatmap rows, non-positive dimensions, unknown map regions and malformed JSON
all produce errors suitable for display to users.

## Testing

The crate ships golden-style tests: every example spec must render, all 36
general kinds round-trip, invalid JSON errors cleanly and empty series are
rejected. Because rendering is deterministic, you can snapshot `svg` output in
your own tests.

```rust
#[test]
fn renders_line() {
    let out = plot::render_json(
        r#"{
          "type":"line",
          "series":[{
            "name":"example",
            "points":[{"x":0,"y":1},{"x":1,"y":2}]
          }]
        }"#,
    ).unwrap();
    assert!(out.svg.starts_with("<svg"));
}
```
