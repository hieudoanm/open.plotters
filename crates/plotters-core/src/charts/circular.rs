use crate::model::ChartSpec;
use crate::render::{begin, finish, require_values, validate_size};
use crate::svg::{color_at, coord, fmt_num, polar};

fn positive_total(spec: &ChartSpec) -> Result<f64, String> {
    let total: f64 = spec.values.iter().map(|value| value.value).sum();
    if !total.is_finite() || total <= 0.0 {
        return Err("pie and donut charts require positive finite values".into());
    }
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("pie and donut charts do not support negative values".into());
    }
    Ok(total)
}

fn slice_path(cx: f64, cy: f64, outer: f64, inner: f64, start: f64, end: f64) -> String {
    let large = if end - start > 180.0 { 1 } else { 0 };
    let (x1, y1) = polar(cx, cy, outer, start);
    let (x2, y2) = polar(cx, cy, outer, end);
    if inner <= 0.0 {
        format!(
            "M {} {} L {} {} A {} {} 0 {} 1 {} {} Z",
            coord(cx),
            coord(cy),
            coord(x1),
            coord(y1),
            coord(outer),
            coord(outer),
            large,
            coord(x2),
            coord(y2)
        )
    } else {
        let (x3, y3) = polar(cx, cy, inner, end);
        let (x4, y4) = polar(cx, cy, inner, start);
        format!(
            "M {} {} L {} {} A {} {} 0 {} 1 {} {} L {} {} A {} {} 0 {} 0 {} {} Z",
            coord(x4),
            coord(y4),
            coord(x1),
            coord(y1),
            coord(outer),
            coord(outer),
            large,
            coord(x2),
            coord(y2),
            coord(x3),
            coord(y3),
            coord(inner),
            coord(inner),
            large,
            coord(x4),
            coord(y4)
        )
    }
}

pub fn circular(spec: &ChartSpec, donut: bool) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, if donut { "donut" } else { "pie" })?;
    let total = positive_total(spec)?;
    let (mut svg, theme) = begin(spec);
    let title_offset = if spec.title.is_some() { 20.0 } else { 0.0 };
    let cx = spec.width as f64 * 0.35;
    let cy = spec.height as f64 / 2.0 + title_offset / 2.0;
    let radius = (spec.height as f64 * 0.34)
        .min(spec.width as f64 * 0.25)
        .max(30.0);
    let inner = if donut { radius * 0.58 } else { 0.0 };
    let mut angle = -90.0;
    let positive_count = spec.values.iter().filter(|value| value.value > 0.0).count();
    for (index, value) in spec.values.iter().enumerate() {
        if value.value <= 0.0 {
            continue;
        }
        let sweep = value.value / total * 360.0;
        let color = value
            .color
            .clone()
            .unwrap_or_else(|| color_at(index).to_string());
        if positive_count == 1 && sweep >= 359.999 {
            if donut {
                svg.stroked_circle(
                    cx,
                    cy,
                    (radius + inner) / 2.0,
                    "none",
                    &color,
                    radius - inner,
                );
            } else {
                svg.circle(cx, cy, radius, &color);
            }
        } else {
            svg.path(
                &slice_path(cx, cy, radius, inner, angle, angle + sweep),
                &color,
                Some((theme.background, 1.0)),
            );
        }
        if sweep >= 18.0 {
            let label_radius = if donut {
                (radius + inner) / 2.0
            } else {
                radius * 0.68
            };
            let (x, y) = polar(cx, cy, label_radius, angle + sweep / 2.0);
            let percent = format!("{:.0}%", value.value / total * 100.0);
            svg.bold_text(x, y + 4.0, &percent, 11.0, "#ffffff", "middle");
        }
        angle += sweep;
    }
    if donut {
        svg.bold_text(
            cx,
            cy - 2.0,
            &fmt_num(total),
            20.0,
            theme.foreground,
            "middle",
        );
        svg.text(cx, cy + 17.0, "total", 11.0, theme.muted, "middle");
    }
    let legend_x = spec.width as f64 * 0.64;
    let rows = spec.values.len();
    let start_y = (cy - rows as f64 * 11.0).max(48.0);
    for (index, value) in spec.values.iter().enumerate() {
        let y = start_y + index as f64 * 23.0;
        let color = value
            .color
            .clone()
            .unwrap_or_else(|| color_at(index).to_string());
        svg.circle(legend_x, y - 4.0, 5.0, &color);
        svg.text(
            legend_x + 12.0,
            y,
            &value.label,
            12.0,
            theme.foreground,
            "start",
        );
        let detail = format!(
            "{} · {:.1}%",
            fmt_num(value.value),
            value.value / total * 100.0
        );
        svg.text(
            spec.width as f64 - 24.0,
            y,
            &detail,
            11.0,
            theme.muted,
            "end",
        );
    }
    Ok(finish(spec, svg))
}
