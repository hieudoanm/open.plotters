# Chart specification

Every chart kind shares one top-level JSON shape. Unknown fields are ignored, so
specs stay forward-compatible as the engine grows.

## Common fields

| Field     | Type   | Description                               |
| --------- | ------ | ----------------------------------------- |
| `type`    | string | Chart kind — required (see chart types).  |
| `theme`   | string | `"light"` (default) or `"dark"`.          |
| `title`   | string | Chart title rendered above the plot.      |
| `x_label` | string | X-axis label (XY and categorical charts). |
| `y_label` | string | Y-axis label.                             |
| `width`   | number | SVG width in px (default 640).            |
| `height`  | number | SVG height in px (default 360).           |

## Kind-specific payloads

| Kind group | Kinds                                              | Payload fields               |
| ---------- | -------------------------------------------------- | ---------------------------- |
| XY         | line, area, scatter, bubble                        | `series`, `labels`           |
| Category   | bar, column, pie, donut, histogram, boxplot, radar | `values`, `labels`, `series` |
| Grid       | heatmap                                            | `heatmap`                    |
| Assembly   | parliament, congress                               | `parties`, `title`           |

See [chart types](../guides/chart-types.md) for the exact shape each kind
expects — the engine validates required fields and returns a diagnostic
describing what is missing or inconsistent.

## Aliases

`ChartKind::parse` accepts common synonyms so specs written for other tools
still load: `horizontal_bar`, `vertical_bar`, `doughnut`, `box_plot`,
`heat_map`, `spider` (radar) and `hemicycle` (parliament/congress).

## Example

```json
{
  "type": "parliament",
  "theme": "dark",
  "title": "UK House of Commons",
  "parties": [
    { "party": "Labour", "seats": 412, "color": "#ef4444" },
    { "party": "Conservative", "seats": 121, "color": "#3b82f6" }
  ]
}
```

Render it in the [playground](/playground/) to see the hemicycle layout.
