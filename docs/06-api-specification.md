# 06 — API specification

## Rust (`plot`)

```rust
pub fn render(spec: &ChartSpec) -> Result<String, String>;
pub fn render_json(spec_json: &str) -> Result<RenderOutput, String>;
pub fn example_chart(kind: &str) -> Result<serde_json::Value, String>;
pub fn chart_types() -> Vec<ChartTypeInfo>;
pub fn map_catalog() -> &'static [MapCatalogEntry];
pub fn map_regions(code: &str, variant: Option<&str>) -> Result<Vec<MapRegionInfo>, String>;
pub fn example_map(code: &str, variant: Option<&str>) -> Result<serde_json::Value, String>;
```

## WASM (`@open.plotters/wasm`)

```ts
init(): Promise<InitOutput>                        // call once first
render(specJson: string): string | null            // JSON {kind,width,height,svg}
render_diagnostic(specJson: string): string        // JSON {ok,output|error}
chart_types(): string                              // JSON ChartTypeInfo[]
example_chart(kind: string): string | null         // JSON spec
map_catalog(): string                              // JSON MapCatalogEntry[]
map_regions(code: string, variant: string): string | null   // JSON MapRegionInfo[]; empty variant = default
example_map(code: string, variant: string): string | null   // JSON spec; empty variant = default
```

The callable exports are synchronous; successful return values are JSON
**strings**.

## Python (`open-plotters`, imported as `plotters`)

```python
render(spec: dict | str) -> dict
render_diagnostic(spec: dict | str) -> dict
chart_types() -> list[dict]
example_chart(kind: str) -> dict | None
map_catalog() -> list[dict]
map_regions(code: str, variant: str | None = None) -> list[dict] | None
example_map(code: str, variant: str | None = None) -> dict | None
```

The Python wrapper accepts dicts or JSON strings and converts the native
JSON-string results back to ordinary Python values.
