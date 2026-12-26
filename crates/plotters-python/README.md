# plotters-python

Python SDK for [OpenPlotters](https://github.com/hieudoanm/open.plotters) — PyO3
bindings over `plotters-core`, packaged with maturin as the `plotters` Python
package (`plotters._core` extension + a dict-based wrapper in
`python/plotters/`).

## Build & install

```bash
cd crates/plotters-python
uv tool run maturin build --release --out dist   # or: pip install maturin && maturin build
pip install dist/open_plotters-*.whl
```

Editable/dev install straight from source:

```bash
pip install -e .        # maturin backend builds the extension in place
```

Requires Python 3.11+ and a Rust toolchain. The extension uses the stable ABI
(`abi3-py311`), so one wheel works across supported CPython versions.

## Usage

```python
import plotters

spec = {
    "type": "column",
    "title": "Quarterly revenue",
    "values": [
        {"label": "Q1", "value": 12},
        {"label": "Q2", "value": 18},
        {"label": "Q3", "value": 15},
        {"label": "Q4", "value": 21},
    ],
}

output = plotters.render(spec)          # {"kind", "width", "height", "svg"}
open("chart.svg", "w").write(output["svg"])

# Non-raising variant for UI/form validation:
d = plotters.render_diagnostic(spec)
if d["ok"]:
    ...
else:
    print(d["error"])

plotters.chart_types()                  # metadata for all 63 kinds
plotters.example_chart("line")          # built-in example spec or None
plotters.map_catalog()                  # embedded SVG map metadata
plotters.map_regions("can")             # province/state ids and labels or None
plotters.example_map("usa")             # deterministic region-level map spec or None
```

All exports mirror `@open.plotters/wasm`: specs and results are plain JSON,
parsed into Python dicts by the wrapper.

## Layout

- `src/lib.rs` — `plotters._core`: PyO3 functions, JSON-string FFI boundary.
- `python/plotters/__init__.py` — `render`/`render_diagnostic`/`chart_types`/
  `example_chart`/`map_catalog`/`map_regions`/`example_map`: dict-based Python
  API.
- The `extension-module` cargo feature is enabled only for maturin builds so
  `cargo build/test --workspace` still links libpython for tests.
