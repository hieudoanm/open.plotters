"""`plotters-data` CLI — thin wrapper over the `plotters` Python SDK.

Commands:

    plotters-data types                      # list chart kinds
    plotters-data example KIND               # print a kind's built-in spec
    plotters-data render KIND -o out.svg     # render a kind's example to SVG
    plotters-data maps                       # list embedded map codes
    plotters-data regions CODE               # list region ids for a map
    plotters-data render-map CODE -o out.svg # render a map example
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import plotters


def _types(args: argparse.Namespace) -> int:
    for info in plotters.chart_types():
        flag = "basic" if info["basic"] else "extended"
        print(f"{info['kind']:<12} {flag:<9} {info['title']} — {info['description']}")
    return 0


def _example(args: argparse.Namespace) -> int:
    spec = plotters.example_chart(args.kind)
    if spec is None:
        print(f"unknown chart kind: {args.kind}", file=sys.stderr)
        return 2
    print(json.dumps(spec, indent=2, ensure_ascii=False))
    return 0


def _render(args: argparse.Namespace) -> int:
    spec = plotters.example_chart(args.kind)
    if spec is None:
        print(f"unknown chart kind: {args.kind}", file=sys.stderr)
        return 2
    result = plotters.render(spec)
    Path(args.output).write_text(result["svg"], encoding="utf-8")
    print(f"wrote {args.output} ({result['width']}x{result['height']})")
    return 0


def _maps(args: argparse.Namespace) -> int:
    catalog = plotters.map_catalog()
    for entry in catalog:
        variants = ",".join(v["label"] for v in entry.get("variants", []))
        print(f"{entry['code']:<8} {entry['name']:<28} {entry.get('region', ''):<12} {variants}")
    return 0


def _regions(args: argparse.Namespace) -> int:
    regions = plotters.map_regions(args.code, args.variant)
    if regions is None:
        print(f"unknown map or variant: {args.code}", file=sys.stderr)
        return 2
    for region in regions:
        print(f"{region['id']:<12} {region['label']}")
    return 0


def _render_map(args: argparse.Namespace) -> int:
    spec = plotters.example_map(args.code, args.variant)
    if spec is None:
        print(f"unknown map or variant: {args.code}", file=sys.stderr)
        return 2
    result = plotters.render(spec)
    Path(args.output).write_text(result["svg"], encoding="utf-8")
    print(f"wrote {args.output} ({result['width']}x{result['height']})")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="plotters-data", description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    sub.add_parser("types", help="list chart kinds").set_defaults(func=_types)

    p_example = sub.add_parser("example", help="print a kind's built-in spec")
    p_example.add_argument("kind")
    p_example.set_defaults(func=_example)

    p_render = sub.add_parser("render", help="render a kind's example spec to SVG")
    p_render.add_argument("kind")
    p_render.add_argument("-o", "--output", required=True)
    p_render.set_defaults(func=_render)

    sub.add_parser("maps", help="list embedded SVG maps").set_defaults(func=_maps)

    p_regions = sub.add_parser("regions", help="list region ids for one map")
    p_regions.add_argument("code")
    p_regions.add_argument("--variant")
    p_regions.set_defaults(func=_regions)

    p_render_map = sub.add_parser("render-map", help="render a map example to SVG")
    p_render_map.add_argument("code")
    p_render_map.add_argument("--variant")
    p_render_map.add_argument("-o", "--output", required=True)
    p_render_map.set_defaults(func=_render_map)
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
