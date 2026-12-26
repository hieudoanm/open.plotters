//! `plotters-wasm` — WebAssembly bindings for the `plot` core crate.
//!
//! Exports return `JsValue` strings holding serialized JSON, matching the
//! conventions used by the other hieudoanm Rust/WASM projects.

use wasm_bindgen::prelude::*;

fn to_js<T: serde::Serialize>(value: &T) -> JsValue {
    match serde_json::to_string(value) {
        Ok(json) => JsValue::from_str(&json),
        Err(_) => JsValue::NULL,
    }
}

fn or_null<T: serde::Serialize>(value: Result<T, String>) -> JsValue {
    match value {
        Ok(value) => to_js(&value),
        Err(_) => JsValue::NULL,
    }
}

fn optional_variant(variant: &str) -> Option<&str> {
    let variant = variant.trim();
    (!variant.is_empty()).then_some(variant)
}

pub fn render_result(spec_json: &str) -> Result<plot::RenderOutput, String> {
    plot::render_json(spec_json)
}

/// Render a chart JSON specification. Returns a JSON string containing the
/// SVG and chart metadata, or `null` when the specification is invalid.
#[wasm_bindgen]
pub fn render(spec_json: &str) -> JsValue {
    or_null(render_result(spec_json))
}

/// Render a chart JSON specification and preserve validation errors in the
/// returned JSON object instead of collapsing them to `null`.
#[wasm_bindgen]
pub fn render_diagnostic(spec_json: &str) -> JsValue {
    match render_result(spec_json) {
        Ok(output) => to_js(&serde_json::json!({ "ok": true, "output": output })),
        Err(error) => to_js(&serde_json::json!({ "ok": false, "error": error })),
    }
}

/// Static metadata for every supported chart type.
#[wasm_bindgen]
pub fn chart_types() -> JsValue {
    to_js(&plot::chart_types())
}

/// The twenty-four built-in themes: name, dark flag, chrome colors and palette.
#[wasm_bindgen]
pub fn themes() -> JsValue {
    to_js(&plot::themes())
}

/// A complete example JSON specification for one chart type.
#[wasm_bindgen]
pub fn example_chart(kind: &str) -> JsValue {
    or_null(plot::example_chart(kind))
}

/// Embedded SVG map metadata, including available rendering variants.
#[wasm_bindgen]
pub fn map_catalog() -> JsValue {
    to_js(&plot::map_catalog())
}

/// Region ids and display labels exposed by one embedded map. Pass an empty
/// variant to use the default asset, or `outline`/`hexagon` explicitly.
#[wasm_bindgen]
pub fn map_regions(code: &str, variant: &str) -> JsValue {
    or_null(plot::map_regions(code, optional_variant(variant)))
}

/// A complete example JSON specification for one map, using deterministic
/// mock values across a sample of its first-level regions.
#[wasm_bindgen]
pub fn example_map(code: &str, variant: &str) -> JsValue {
    or_null(plot::example_map(code, optional_variant(variant)))
}
