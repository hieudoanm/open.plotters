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
