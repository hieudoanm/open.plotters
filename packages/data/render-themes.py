"""Regenerate the theme showcase figures under figures/svg/themes/.

One multi-series line chart per built-in theme — the series colors come from
the theme palette and the chrome from the theme colors. Usage:

    uv run python render-themes.py
Then convert with ./svg-to-png.sh
"""

from pathlib import Path

import plotters

FIGURES = Path(__file__).parent / "figures" / "svg" / "themes"

# Deterministic showcase data: four series with distinct shapes so four
# palette colors, the grid, the axes and the legend are all visible.
SERIES = [
    ("alpha", [2, 4, 3, 6, 5, 8, 7]),
    ("beta", [5, 3, 6, 4, 7, 5, 8]),
    ("gamma", [1, 3, 5, 4, 6, 8, 9]),
    ("delta", [4, 6, 5, 7, 6, 8, 7]),
]


def main() -> None:
    for theme in plotters.themes():
        name = theme["name"]
        spec = {
            "type": "line",
            "theme": name,
            "title": f'theme: {name}',
            "width": 480,
            "height": 300,
            "series": [
                {
                    "name": label,
                    "points": [{"x": x, "y": y} for x, y in enumerate(values)],
                }
                for label, values in SERIES
            ],
        }
        result = plotters.render(spec)
        path = FIGURES / f"{name}.svg"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(result["svg"], encoding="utf-8")
        print(f"wrote {path}")


if __name__ == "__main__":
    main()
