# Rust API

The library crate is `plotters-core`; its library name is `plot`, so imports
read `use plot::...`.

## Entry points

### `render(spec: &ChartSpec) -> Result<String, String>`

Validates an already-parsed spec and returns the SVG document.

### `render_json(spec_json: &str) -> Result<RenderOutput, String>`

Parses JSON and renders in one call — the shortest path for CLI tools and tests.
`RenderOutput` is `{ kind, width, height, svg }`.

### `chart_types() -> Vec<ChartTypeInfo>` / `example_chart(kind)`

Enumerate kinds and fetch built-in example specs. UIs (like the landing gallery)
use these so documentation and pickers stay in sync.

### `map_catalog() -> &'static [MapCatalogEntry]`

Metadata for the embedded world atlas: country/region codes, display names,
dimensions, outline assets and hexagon variants.

## Types

- `ChartSpec` — the deserialized top-level spec (`type`, `theme`, `title`,
  labels, dimensions, payload).
- `ChartKind` — enum of the fifteen kinds; `ChartKind::parse` accepts the
  aliases listed in [chart types](chart-types.md).
- `Series` — XY points and/or numeric samples, depending on the chart kind.
- `CategoryValue` — labelled values for bar, column, pie and donut charts.
- `MapData` / `MapRegionValue` — map selection, variant and regional fills.
- `PartySeats` — party name, seat count, color, optional abbreviation and
  optional government-bench flag for `opposing_benches`.
- `ThemeName` — `light` / `dark`.
- `RenderOutput` — `{ kind, width, height, svg }`.

## Errors

Validation failures are returned as readable `String` errors, never panicked:
empty series, mismatched heatmap rows, non-positive dimensions, unknown map
regions and malformed JSON all produce errors suitable for display to users.

## Testing

The crate ships golden-style tests: every example spec must render, all twelve
basic kinds round-trip, invalid JSON errors cleanly and empty series are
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
