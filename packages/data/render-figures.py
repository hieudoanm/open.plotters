"""Regenerate every figure under figures/svg/ from the built-in examples.

Usage: uv run python render-figures.py
Then convert with ./svg-to-png.sh
"""

from pathlib import Path

import plotters

FIGURES = Path(__file__).parent / "figures" / "svg"
LEGISLATION_KINDS = {"hemicycle", "opposing_benches", "horseshoe", "seat_grid", "seat_waffle"}


def write(group: str, name: str, spec: dict) -> None:
    result = plotters.render(spec)
    path = FIGURES / group / f"{name}.svg"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(result["svg"], encoding="utf-8")
    print(f"wrote {path}")


def main() -> None:
    for info in plotters.chart_types():
        kind = info["kind"]
        if kind == "map":
            continue
        group = "legislation" if kind in LEGISLATION_KINDS else "charts"
        spec = plotters.example_chart(kind)
        if spec is not None:
            write(group, kind, spec)

    for entry in plotters.map_catalog():
        code = entry["code"]
        spec = plotters.example_map(code)
        if spec is not None:
            write("maps", code, spec)
        for variant in entry.get("variants", []):
            variant_id = variant.get("id")
            spec = plotters.example_map(code, variant_id)
            if spec is not None:
                write(f"maps/{variant_id}", code, spec)


if __name__ == "__main__":
    main()
