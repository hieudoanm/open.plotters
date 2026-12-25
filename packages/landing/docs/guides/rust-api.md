# Rust API

The library crate is `plotters-core`; its library name is `plot`, so imports
read `use plot::...`.

## Entry points

### `render(spec: &ChartSpec) -> Result<RenderOutput, PlotError>`

Validates and renders an already-parsed spec.

### `render_json(spec_json: &str) -> Result<RenderOutput, PlotError>`

Parses JSON and renders in one call — the shortest path for CLI tools and tests.

### `chart_types() -> Vec<ChartTypeInfo>` / `example_chart(kind)`

Enumerate kinds and fetch built-in example specs. UIs (like the landing gallery)
use these so documentation and pickers stay in sync.

## Types

- `ChartSpec` — the deserialized top-level spec (`type`, `theme`, `title`,
  labels, dimensions, payload).
- `ChartKind` — enum of the fourteen kinds; `ChartKind::parse` accepts the
  aliases listed in [chart types](chart-types.md).
- `ThemeName` — `Light` / `Dark`.
- `RenderOutput` — `{ kind, width, height, svg }`.
- `PlotError` — validation and parse failures with readable messages.

## Errors

Validation failures are returned, never panicked: empty series, mismatched label
counts, non-positive dimensions and malformed JSON all produce a `PlotError`.
Match on it or print it — the message is written to be shown to users.

## Testing

The crate ships golden-style tests: every example spec must render, all twelve
basic kinds round-trip, invalid JSON errors cleanly and empty series are
rejected. Because rendering is deterministic, you can snapshot `svg` output in
your own tests.

```rust
#[test]
fn renders_line() {
    let out = plot::render_json(r#"{"type":"line","series":[{"points":[[0,1],[1,2]]}]}"#).unwrap();
    assert!(out.svg.starts_with("<svg"));
}
```
