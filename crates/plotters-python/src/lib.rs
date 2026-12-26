//! PyO3 bindings for `plotters-core` — the `plotters._core` extension module.
//!
//! All specs and outputs cross the FFI boundary as JSON strings; the
//! `plotters` Python package (`python/plotters/__init__.py`) wraps these with
//! a dict-based API. Mirrors the `@open.plotters/wasm` export surface.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

fn to_json<T: serde::Serialize>(value: &T) -> PyResult<String> {
    serde_json::to_string(value).map_err(|e| PyValueError::new_err(e.to_string()))
}

fn optional_variant(variant: &str) -> Option<&str> {
    let variant = variant.trim();
    (!variant.is_empty()).then_some(variant)
}

/// Render a chart spec JSON string. Returns the `RenderOutput` JSON
/// (`{kind, width, height, svg}`); raises `ValueError` on invalid specs.
#[pyfunction]
fn render(spec_json: &str) -> PyResult<String> {
    plot::render_json(spec_json)
        .map(|output| to_json(&output))
        .unwrap_or_else(|error| Err(PyValueError::new_err(error)))
}

/// Render a chart spec JSON string without raising — returns
/// `{"ok": true, "output": ...}` or `{"ok": false, "error": ...}`.
#[pyfunction]
fn render_diagnostic(spec_json: &str) -> PyResult<String> {
    let diagnostic = match plot::render_json(spec_json) {
        Ok(output) => serde_json::json!({ "ok": true, "output": output }),
        Err(error) => serde_json::json!({ "ok": false, "error": error }),
    };
    to_json(&diagnostic)
}

/// JSON array of `{kind, title, description, data, basic}` for every chart
/// type, matching `chart_types()` in Rust and WASM.
#[pyfunction]
fn chart_types() -> PyResult<String> {
    to_json(&plot::chart_types())
}

/// JSON array of the twenty-four built-in themes (`name`, `dark`, `colors`,
/// `palette`), matching `themes()` in Rust and WASM.
#[pyfunction]
fn themes() -> PyResult<String> {
    to_json(&plot::themes())
}

/// JSON spec for a chart kind's built-in example, or `None` for unknown kinds.
#[pyfunction]
fn example_chart(kind: &str) -> PyResult<Option<String>> {
    match plot::example_chart(kind) {
        Ok(spec) => to_json(&spec).map(Some),
        Err(_) => Ok(None),
    }
}

/// JSON array of embedded SVG map metadata (`code`, `name`, `region`,
/// `variants`, view-box dimensions).
#[pyfunction]
fn map_catalog() -> PyResult<String> {
    to_json(&plot::map_catalog())
}

/// JSON array of `{id, label}` regions exposed by one map. Pass an empty
/// variant for the default asset; returns `None` when the map or variant is
/// unknown.
#[pyfunction]
fn map_regions(code: &str, variant: &str) -> PyResult<Option<String>> {
    match plot::map_regions(code, optional_variant(variant)) {
        Ok(regions) => to_json(&regions).map(Some),
        Err(_) => Ok(None),
    }
}

/// JSON spec for a deterministic region-level map example, or `None` when the
/// map or variant is unknown.
#[pyfunction]
fn example_map(code: &str, variant: &str) -> PyResult<Option<String>> {
    match plot::example_map(code, optional_variant(variant)) {
        Ok(spec) => to_json(&spec).map(Some),
        Err(_) => Ok(None),
    }
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(render, m)?)?;
    m.add_function(wrap_pyfunction!(render_diagnostic, m)?)?;
    m.add_function(wrap_pyfunction!(chart_types, m)?)?;
    m.add_function(wrap_pyfunction!(themes, m)?)?;
    m.add_function(wrap_pyfunction!(example_chart, m)?)?;
    m.add_function(wrap_pyfunction!(map_catalog, m)?)?;
    m.add_function(wrap_pyfunction!(map_regions, m)?)?;
    m.add_function(wrap_pyfunction!(example_map, m)?)?;
    Ok(())
}
