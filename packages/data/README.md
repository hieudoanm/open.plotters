# plotters-data

Data pipeline for [OpenPlotters](https://github.com/hieudoanm/open.plotters):
builds chart specs and renders SVGs through the `plotters` Python SDK
(`crates/plotters-python`, a PyO3/maturin binding over `plotters-core`).

## Setup

```bash
uv sync          # initial install; builds crates/plotters-python via maturin
```

`open-plotters` is consumed as a uv path source pointing at
`../../crates/plotters-python`, so Rust changes are picked up on the next
`uv sync --reinstall-package open-plotters` (path-source builds are cached
otherwise).

## CLI

```bash
uv run plotters-data types                 # chart kinds (basic/extended)
uv run plotters-data example column        # built-in spec as JSON
uv run plotters-data render map -o map.svg # render an example to SVG
uv run plotters-data maps                  # embedded map catalog (226 entries)
uv run plotters-data regions can           # Canada subdivision ids/labels
uv run plotters-data render-map usa -o usa.svg  # deterministic country map example
```

## Python API

```python
import plotters  # provided by the open-plotters path dependency

plotters.render(plotters.example_chart("line"))
```

## Figures

```bash
uv run python render-figures.py   # regenerate every SVG under figures/svg/
uv run python render-themes.py    # regenerate the twelve theme showcase figures
./svg-to-png.sh                   # convert figures/svg/** to figures/png/** (needs rsvg-convert)
```

`figures/svg/` holds the canonical renders — `charts/` (one per statistical
kind), `legislation/`, `maps/` (one per catalog code) and `maps/hexagon/`
(hexagon variants). `figures/png/` mirrors the same tree as raster output.

## Development

```bash
uv sync --reinstall-package open-plotters  # refresh the Rust extension after core changes
uv run pytest
```
