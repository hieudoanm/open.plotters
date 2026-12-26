use crate::charts::circular::slice_path;
use crate::model::ChartSpec;
use crate::render::{begin, finish, require_values, validate_size};
use crate::svg::{alpha_color, color_or_default, fmt_num};

pub fn polar_area(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "polar area")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("polar area charts do not support negative values".into());
    }
    let max_value = spec
        .values
        .iter()
        .map(|value| value.value)
        .fold(0.0_f64, f64::max);
    if max_value <= 0.0 {
        return Err("polar area charts require at least one positive value".into());
    }

    let (mut svg, theme) = begin(spec);
    let title_offset = if spec.title.is_some() { 20.0 } else { 0.0 };
    let cx = spec.width as f64 * 0.35;
    let cy = spec.height as f64 / 2.0 + title_offset / 2.0;
    let radius = (spec.height as f64 * 0.34)
        .min(spec.width as f64 * 0.25)
        .max(30.0);

    for ring in 1..=3 {
        svg.stroked_circle(cx, cy, radius * ring as f64 / 3.0, "none", &theme.grid, 0.8);
    }

    let sweep = 360.0 / spec.values.len() as f64;
    for (index, value) in spec.values.iter().enumerate() {
        if value.value <= 0.0 {
            continue;
        }
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        let fill = alpha_color(&color, "88");
        let slice_radius = radius * (value.value / max_value).sqrt();
        if spec.values.len() == 1 {
            svg.stroked_circle(cx, cy, slice_radius, &fill, &color, 1.2);
        } else {
            let start = -90.0 + index as f64 * sweep;
            svg.path(
                &slice_path(cx, cy, slice_radius, 0.0, start, start + sweep),
                &fill,
                Some((&color, 1.2)),
            );
        }
    }

    svg.circle(cx, cy, radius * 0.12, &theme.background);
    svg.bold_text(
        cx,
        cy - 1.0,
        &fmt_num(max_value),
        14.0,
        &theme.foreground,
        "middle",
    );
    svg.text(cx, cy + 14.0, "max", 10.0, &theme.muted, "middle");

    let legend_x = spec.width as f64 * 0.64;
    let rows = spec.values.len();
    let start_y = (cy - rows as f64 * 11.0).max(48.0);
    for (index, value) in spec.values.iter().enumerate() {
        let y = start_y + index as f64 * 23.0;
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.circle(legend_x, y - 4.0, 5.0, &color);
        svg.text(
            legend_x + 12.0,
            y,
            &value.label,
            12.0,
            &theme.foreground,
            "start",
        );
        svg.text(
            spec.width as f64 - 24.0,
            y,
            &fmt_num(value.value),
            11.0,
            &theme.muted,
            "end",
        );
    }
    Ok(finish(spec, svg))
}
