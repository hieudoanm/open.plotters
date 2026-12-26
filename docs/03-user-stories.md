# 03 — User stories

- As a Rust dev, I want `plot::render_json(spec)` → SVG so I can generate charts
  in CLIs, reports and tests.
- As a Python dev, I want `plotters.render(spec)` so I can use the same engine
  in data pipelines and notebooks.
- As a web dev, I want `@open.plotters/wasm` so I can render charts without a
  charting runtime.
- As a docs author, I want `example_chart(kind)` so I can embed real charts in
  documentation.
- As a maintainer, I want deterministic output so golden tests catch visual
  regressions.
- As a visitor, I want the playground so I can compare built-in chart examples
  without installing anything.
