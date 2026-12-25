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

Python 3.11+ is required. The extension uses the stable ABI (`abi3-py311`).

## Exports

### `render(spec: dict | str) -> dict`

Validates and renders a chart spec. Returns
`{ "kind", "width", "height", "svg" }`; invalid specs raise `ValueError` with
the engine's readable validation message.

### `render_diagnostic(spec: dict | str) -> dict`

Never raises for validation failures. Returns either
`{ "ok": True, "output": ... }` or `{ "ok": False, "error": ... }`, which is
useful for form validation and batch jobs.

### `chart_types() -> list[dict]`

Metadata for all fifteen chart kinds: `kind`, `title`, `description`, `data` (a
payload-shape hint) and `basic`.

### `example_chart(kind: str) -> dict | None`

Built-in example spec for one chart kind, or `None` when the kind is unknown.
The returned dict can be passed directly to `render`.

### `map_catalog() -> list[dict]`

Embedded atlas metadata: map codes, display names, regions, dimensions, outline
assets and hexagon variants.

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
```

## Notes

- The binding is stateless and deterministic like the Rust core.
- `packages/data` contains a small consumer CLI and pytest suite; it is the
  canonical local-development example
  (`cd packages/data && uv sync --reinstall-package open-plotters && uv run pytest`).
- PyPI publishing is not wired up yet; build from source for now.
