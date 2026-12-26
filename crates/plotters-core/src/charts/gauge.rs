use crate::model::ChartSpec;
use crate::render::{begin, finish, require_values, validate_size};
use crate::svg::{arc_path, color_or_default, coord, fmt_num, polar};

pub fn gauge(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "gauge")?;
    if spec.values.len() != 1 {
        return Err("gauge charts require exactly one value".into());
    }
    let item = &spec.values[0];
    if !(0.0..=100.0).contains(&item.value) {
        return Err("gauge chart values must be between 0 and 100".into());
    }
    let (mut svg, theme) = begin(spec);
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 * 0.72;
    let radius = (spec.width as f64 * 0.32)
        .min(spec.height as f64 * 0.48)
        .max(42.0);
    let stroke = (radius * 0.16).max(10.0);
    let track = arc_path(cx, cy, radius, 180.0, 360.0);
    svg.raw(&format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
        track,
        theme.grid,
        coord(stroke)
    ));
    if item.value > 0.0 {
        let color = color_or_default(item.color.as_deref(), 0, &spec.palette)?;
        let progress = arc_path(cx, cy, radius, 180.0, 180.0 + item.value * 1.8);
        svg.raw(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
            progress,
            color,
            coord(stroke)
        ));
    }
    let needle_angle = 180.0 + item.value * 1.8;
    let (needle_x, needle_y) = polar(cx, cy, radius * 0.76, needle_angle);
    let color = color_or_default(item.color.as_deref(), 0, &spec.palette)?;
    svg.line(cx, cy, needle_x, needle_y, &color, 3.0);
    svg.circle(cx, cy, 6.0, &color);
    svg.bold_text(
        cx,
        cy - radius * 0.24,
        &format!("{}%", fmt_num(item.value)),
        26.0,
        &theme.foreground,
        "middle",
    );
    svg.text(
        cx,
        cy - radius * 0.24 + 22.0,
        &item.label,
        12.0,
        &theme.muted,
        "middle",
    );
    svg.text(cx - radius, cy + 24.0, "0", 11.0, &theme.muted, "middle");
    svg.text(cx + radius, cy + 24.0, "100", 11.0, &theme.muted, "middle");
    Ok(finish(spec, svg))
}
