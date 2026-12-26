# Python API

`open-plotters` wraps `plotters-core` with PyO3. The native extension speaks in
JSON strings, while the Python package converts specs and results to ordinary
dicts for you.

## Install

Build a wheel from the source tree:

```bash
cd crates/plotters-python
uv tool run maturin build --release --out dist
pip install dist/open_plotters-*.whl
```

Python 3.11+ is required. The extension uses the stable ABI (`abi3-py311`) and
requires a GIL-enabled interpreter.

## Exports

### `render(spec: dict | str) -> dict`

Validates and renders a chart spec. Returns
`{ "kind", "width", "height", "svg" }`; invalid specs raise `ValueError` with
the engine's readable validation message.

### `render_diagnostic(spec: dict | str) -> dict`

Never raises for validation failures. Returns either
`{ "ok": True, "output": ... }` or `{ "ok": False, "error": ... }`, which is
useful for form validation and batch jobs.

### `themes() -> list[dict]`

The twenty-four built-in themes — `name`, `dark`, chrome `colors` and data
`palette` — for building theme pickers.

### `chart_types() -> list[dict]`

Metadata for all 78 chart kinds: `kind`, `title`, `description`, `data` (a
payload-shape hint) and `basic`. The `basic` flag is true for the 36 general
statistical kinds.

### `example_chart(kind: str) -> dict | None`

Built-in example spec for one chart kind, or `None` when the kind is unknown.
The returned dict can be passed directly to `render`.

### `map_catalog() -> list[dict]`

Embedded atlas metadata: map codes, display names, regions, dimensions, outline
assets and hexagon variants.

### `map_regions(code: str, variant: str | None = None) -> list[dict] | None`

Region ids and display labels exposed by one map geometry, or `None` for an
unknown map or variant. Omit `variant` for the default geometry; pass
`"outline"` or `"hexagon"` to select one explicitly. Country outlines generally
expose first-level administrative subdivisions such as Canadian provinces and US
states.

### `example_map(code: str, variant: str | None = None) -> dict | None`

Deterministic region-level example spec using a sample of the map's region ids.
The values are mock data for demos and smoke tests, not real statistics.

## Example

```python
import plotters

spec = plotters.example_chart("column")
result = plotters.render_diagnostic(spec)

if result["ok"]:
    svg = result["output"]["svg"]
    with open("chart.svg", "w", encoding="utf-8") as f:
        f.write(svg)
else:
    print(result["error"])

regions = plotters.map_regions("can")
ontario = next(region for region in regions or [] if region["id"] == "CA-ON")
canada = plotters.example_map("can")
```

## Notes

- The binding is stateless and deterministic like the Rust core.
- `packages/data` contains a small consumer CLI and pytest suite; it is the
  canonical local-development example
  (`cd packages/data && uv sync --reinstall-package open-plotters && uv run pytest`).
- PyPI publishing is not wired up yet; build from source for now.
