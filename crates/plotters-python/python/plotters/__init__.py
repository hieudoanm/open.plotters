"""Python SDK for open.plotters — JSON chart specs rendered to SVG by Rust.

Usage:

    import plotters

    spec = {"type": "column", "title": "Sales", "values": [
        {"label": "Q1", "value": 42}, {"label": "Q2", "value": 58}]}
    output = plotters.render(spec)          # {"kind", "width", "height", "svg"}
    open("chart.svg", "w").write(output["svg"])
"""

import json

from plotters._core import (
    chart_types as _chart_types,
    themes as _themes,
    example_chart as _example_chart,
    example_map as _example_map,
    map_catalog as _map_catalog,
    map_regions as _map_regions,
    render as _render,
    render_diagnostic as _render_diagnostic,
)

__all__ = [
    "chart_types",
    "example_chart",
    "example_map",
    "map_catalog",
    "map_regions",
    "render",
    "render_diagnostic",
]


def _spec_json(spec) -> str:
    """Accept a dict/list or a JSON string; return canonical JSON text."""
    if isinstance(spec, str):
        return spec
    return json.dumps(spec, ensure_ascii=False)


def _loads(s):
    return json.loads(s)


def render(spec) -> dict:
    """Render a chart spec (dict or JSON string) to ``{kind, width, height, svg}``.

    Raises ``ValueError`` with the engine's message when the spec is invalid.
    """
    return _loads(_render(_spec_json(spec)))


def render_diagnostic(spec) -> dict:
    """Render without raising — ``{"ok": True, "output": ...}`` or
    ``{"ok": False, "error": ...}``."""
    return _loads(_render_diagnostic(_spec_json(spec)))


def chart_types() -> list[dict]:
    """Metadata for every chart kind: kind, title, description, data, basic."""
    return _loads(_chart_types())


def example_chart(kind: str) -> dict | None:
    """Built-in example spec for a chart kind, or ``None`` if unknown."""
    out = _example_chart(kind)
    return _loads(out) if out is not None else None


def map_catalog() -> list[dict]:
    """Embedded SVG map metadata (codes, names, variants, view boxes)."""
    return _loads(_map_catalog())


def map_regions(code: str, variant: str | None = None) -> list[dict] | None:
    """Region ids and labels exposed by a map, or ``None`` if unknown.

    ``variant`` may be ``"outline"`` or a catalog variant such as
    ``"hexagon"``; omit it to use the map's default asset.
    """
    out = _map_regions(code, variant or "")
    return _loads(out) if out is not None else None


def example_map(code: str, variant: str | None = None) -> dict | None:
    """Deterministic region-level example spec for a map, or ``None``."""
    out = _example_map(code, variant or "")
    return _loads(out) if out is not None else None


def themes() -> list[dict]:
    """The twenty-four built-in themes: ``name``, ``dark``, chrome ``colors`` and
    data ``palette`` — everything needed to render a theme picker."""
    return _loads(_themes())
