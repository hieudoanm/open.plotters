# 12 — Operations

- CI: `ci-rust.yaml` (fmt/clippy/test + wasm32 build), `ci-python.yaml`
  (maturin/uv consumer tests) and `ci-landing.yaml` (lint/typecheck/test/build
  - Pages deploy).
- Dependency updates: Renovate (`renovate.json`, pinned ranges).
- Issues: https://github.com/hieudoanm/open.plotters/issues — for rendering bugs
  attach the JSON spec; it is the full reproduction case.
- No telemetry, no accounts, no cloud state to operate.
- Licensing: project code is MIT; amCharts-derived embedded SVGs are CC BY 4.0
  and their credit links must be preserved. MapSVG export terms should be
  reviewed before commercial redistribution of the atlas data.
