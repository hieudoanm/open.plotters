import json

import plotters
from plotters_data.cli import main


def test_chart_types_lists_all_kinds():
    kinds = {info["kind"] for info in plotters.chart_types()}
    assert len(kinds) == 103
    assert {
        "line",
        "column",
        "grouped_column",
        "stacked_bar",
        "streamgraph",
        "lollipop",
        "polar_area",
        "pie",
        "waterfall",
        "treemap",
        "map",
        "hemicycle",
        "opposing_benches",
    } <= kinds


def test_render_example_produces_svg(tmp_path):
    spec = plotters.example_chart("column")
    assert spec is not None
    out = plotters.render(spec)
    assert out["svg"].startswith("<svg")
    assert out["width"] > 0 and out["height"] > 0


def test_chart_kind_alias_renders_canonical_kind():
    out = plotters.render(
        {"type": "doughnut", "values": [{"label": "a", "value": 1}]}
    )
    assert out["kind"] == "donut"


def test_render_diagnostic_never_raises():
    assert plotters.render_diagnostic({"type": "nope"})["ok"] is False


def test_map_catalog_nonempty():
    catalog = plotters.map_catalog()
    assert len(catalog) > 0
    assert all("code" in entry and "name" in entry for entry in catalog)


def test_example_chart_unknown_kind():
    assert plotters.example_chart("bogus") is None


def test_cli_types(capsys):
    assert main(["types"]) == 0
    out = capsys.readouterr().out
    assert "column" in out and "map" in out


def test_cli_example(capsys):
    assert main(["example", "line"]) == 0
    spec = json.loads(capsys.readouterr().out)
    assert spec["type"] == "line"


def test_cli_example_unknown(capsys):
    assert main(["example", "bogus"]) == 2


def test_cli_render(tmp_path, capsys):
    out_file = tmp_path / "chart.svg"
    assert main(["render", "column", "-o", str(out_file)]) == 0
    assert out_file.read_text().startswith("<svg")
    assert "wrote" in capsys.readouterr().out


def test_cli_maps(capsys):
    assert main(["maps"]) == 0
    assert "bdi" in capsys.readouterr().out


def test_cli_render_unknown_kind(tmp_path):
    assert main(["render", "bogus", "-o", str(tmp_path / "x.svg")]) == 2


def test_map_regions_and_country_example():
    regions = plotters.map_regions("can")
    assert regions is not None
    assert any(region["id"] == "CA-ON" for region in regions)
    spec = plotters.example_map("usa")
    assert spec is not None
    out = plotters.render(spec)
    assert 'id="US-CA"' in out["svg"]


def test_cli_regions(capsys):
    assert main(["regions", "can"]) == 0
    assert "CA-ON" in capsys.readouterr().out


def test_cli_render_map(tmp_path):
    out_file = tmp_path / "canada.svg"
    assert main(["render-map", "can", "-o", str(out_file)]) == 0
    assert out_file.read_text().startswith("<svg")


def test_themes_export():
    import plotters

    themes = plotters.themes()
    assert len(themes) == 36
    names = {t["name"] for t in themes}
    assert names == {
        "light", "dark", "solarized", "ggplot", "tableau", "seaborn",
        "vivid", "pastel", "noir", "corporate", "retro", "neon",
        "solarized_light", "dracula", "nord", "gruvbox", "monokai",
        "tokyo_night", "rose_pine", "catppuccin", "ocean", "forest",
        "sunset", "colorblind", "one_dark", "kanagawa", "everforest",
        "palenight", "github_dark", "high_contrast", "ft", "economist",
        "fivethirtyeight", "excel", "material", "candy",
    }
    for theme in themes:
        assert len(theme["palette"]) >= 6
        for key in ("background", "foreground", "muted", "grid", "axis", "panel"):
            assert theme["colors"][key].startswith("#")


def test_every_theme_renders():
    import plotters

    for theme in plotters.themes():
        out = plotters.render({
            "type": "column",
            "theme": theme["name"],
            "values": [{"label": "A", "value": 1}, {"label": "B", "value": 2}],
        })
        assert out["svg"].startswith("<svg"), theme["name"]
