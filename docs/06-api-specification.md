# 06 — API specification

## Rust (`plot`)

```rust
pub fn render(spec: &ChartSpec) -> Result<String, String>;
pub fn render_json(spec_json: &str) -> Result<RenderOutput, String>;
pub fn example_chart(kind: &str) -> Result<serde_json::Value, String>;
pub fn chart_types() -> Vec<ChartTypeInfo>;
pub fn map_catalog() -> &'static [MapCatalogEntry];
```

## WASM (`@open.plotters/wasm`)

```ts
render(specJson: string): string | null            // JSON {kind,width,height,svg}
render_diagnostic(specJson: string): string        // JSON {ok,output|error}
chart_types(): string                              // JSON ChartTypeInfo[]
example_chart(kind: string): string | null         // JSON spec object
map_catalog(): string                              // JSON MapCatalogEntry[]
```

All exports are synchronous; return values are JSON **strings**.
