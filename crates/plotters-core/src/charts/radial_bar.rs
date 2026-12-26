use crate::model::ChartSpec;
use crate::render::{begin, extent, finish, require_values, validate_size};
use crate::svg::{arc_path, color_or_default, coord, fmt_num};

pub fn radial_bar(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "radial bar")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("radial bar charts require non-negative values".into());
    }
    let Some((_, max)) = extent(spec.values.iter().map(|value| value.value)) else {
        return Err("radial bar values must be finite numbers".into());
    };
    if max <= 0.0 {
        return Err("radial bar charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let rings = spec.values.len();
    let cx = spec.width as f64 * 0.34;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 14.0 } else { 0.0 };
    let outer = (spec.width as f64 * 0.24)
        .min(spec.height as f64 * 0.38)
        .max(36.0);
    let ring_width = (outer / rings as f64 * 0.72).clamp(4.0, 22.0);
    let gap = outer / rings as f64;
    let span = 300.0;
    let start = -90.0 - (360.0 - span) / 2.0;
    for (index, value) in spec.values.iter().enumerate() {
        let radius = outer - index as f64 * gap - (gap - ring_width) / 2.0 - ring_width / 2.0;
        if radius <= ring_width {
            break;
        }
        let end = start + span;
        svg.raw(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
            arc_path(cx, cy, radius, start, end - 0.01),
            theme.grid,
            coord(ring_width)
        ));
        if value.value > 0.0 {
            let sweep = value.value / max * span;
            let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
            svg.raw(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
                arc_path(cx, cy, radius, start, start + sweep.max(1.5) - 0.01),
                color,
                coord(ring_width)
            ));
        }
    }
    let legend_x = spec.width as f64 * 0.62;
    let start_y = (cy - rings as f64 * 11.0).max(48.0);
    for (index, value) in spec.values.iter().enumerate() {
        let y = start_y + index as f64 * 22.0;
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

pub fn radial_column(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "radial column")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("radial column charts require non-negative values".into());
    }
    let Some((_, max)) = extent(spec.values.iter().map(|value| value.value)) else {
        return Err("radial column values must be finite numbers".into());
    };
    if max <= 0.0 {
        return Err("radial column charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let count = spec.values.len();
    let cx = spec.width as f64 * 0.34;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 14.0 } else { 0.0 };
    let outer = (spec.width as f64 * 0.26)
        .min(spec.height as f64 * 0.4)
        .max(48.0);
    let inner = outer * 0.22;
    for fraction in [0.5, 1.0] {
        let radius = inner + (outer - inner) * fraction;
        svg.raw(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"0.8\"/>",
            coord(cx),
            coord(cy),
            coord(radius),
            theme.grid
        ));
    }
    let slot = std::f64::consts::TAU / count as f64;
    let bar_span = slot * 0.7;
    for (index, value) in spec.values.iter().enumerate() {
        let center = -std::f64::consts::FRAC_PI_2 + index as f64 * slot;
        let start = center - bar_span / 2.0;
        let end = center + bar_span / 2.0;
        if value.value <= 0.0 {
            continue;
        }
        let radius = inner + (outer - inner) * value.value / max;
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.path(
            &crate::svg::sector_path(cx, cy, inner, radius, start, end),
            &color,
            Some((&theme.background, 0.8)),
        );
    }
    svg.circle(cx, cy, inner - 3.0, &theme.panel);
    let legend_x = spec.width as f64 * 0.62;
    let start_y = (cy - count as f64 * 11.0).max(48.0);
    for (index, value) in spec.values.iter().enumerate() {
        let y = start_y + index as f64 * 22.0;
        if y > spec.height as f64 - 12.0 {
            break;
        }
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.circle(legend_x, y - 4.0, 5.0, &color);
        svg.text(
            legend_x + 12.0,
            y,
            &format!("{} · {}", value.label, fmt_num(value.value)),
            11.5,
            &theme.muted,
            "start",
        );
    }
    Ok(finish(spec, svg))
}
