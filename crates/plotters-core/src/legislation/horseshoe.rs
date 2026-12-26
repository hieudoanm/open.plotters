use super::{draw_legend, expanded_colors};
use crate::model::ChartSpec;
use crate::render::{begin, finish};

/// Horseshoe chamber: concentric rows sweeping 270 degrees with the opening at
/// the top, so the shape reads as a U rather than a semicircle.
pub(super) fn horseshoe(spec: &ChartSpec, total: usize) -> String {
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 48.0 } else { 22.0 };
    let bottom = if spec.show_legend { 54.0 } else { 24.0 };
    let cx = spec.width as f64 / 2.0;
    let avail = spec.height as f64 - bottom - top;
    let outer = ((spec.width as f64 / 2.0) - 34.0)
        .min(avail / 1.75)
        .max(30.0);
    let inner = outer * 0.42;
    // the U opens upward: arm tips sit 0.707*outer above center, the bottom of
    // the U reaches one outer radius below center
    let cy = top + (avail - 1.707 * outer).max(0.0) / 2.0 + 0.707 * outer;
    let rows = match total {
        0..=100 => 4,
        101..=250 => 5,
        251..=500 => 7,
        _ => 9,
    };
    // distribute seats across rows weighted by radius so outer rows hold more
    let weights: Vec<f64> = (0..rows)
        .map(|row| {
            let t = if rows == 1 {
                1.0
            } else {
                row as f64 / (rows - 1) as f64
            };
            inner + t * (outer - inner)
        })
        .collect();
    let weight_sum: f64 = weights.iter().sum();
    let raw: Vec<f64> = weights
        .iter()
        .map(|weight| weight / weight_sum * total as f64)
        .collect();
    let mut counts: Vec<usize> = raw.iter().map(|value| value.floor() as usize).collect();
    let mut order: Vec<usize> = (0..rows).collect();
    order.sort_by(|a, b| (raw[*b] - raw[*b].floor()).total_cmp(&(raw[*a] - raw[*a].floor())));
    let mut remainder = total - counts.iter().sum::<usize>();
    for index in order.iter().cycle() {
        if remainder == 0 {
            break;
        }
        counts[*index] += 1;
        remainder -= 1;
    }
    // 270-degree sweep from -45deg through south to 225deg, opening facing north
    let sweep = std::f64::consts::PI * 1.5;
    let start = -std::f64::consts::FRAC_PI_4;
    let radius = (outer * 0.32 / (total as f64).sqrt() + 0.5).clamp(1.4, 5.0);
    let colors = expanded_colors(&spec.parties);
    let mut positions = Vec::with_capacity(total);
    for (row, count) in counts.iter().copied().enumerate() {
        let t = if rows == 1 {
            1.0
        } else {
            row as f64 / (rows - 1) as f64
        };
        let row_radius = inner + t * (outer - inner);
        for index in 0..count {
            let angle = if count == 1 {
                start + sweep / 2.0
            } else {
                start + sweep * index as f64 / (count - 1) as f64
            };
            positions.push((
                angle,
                cx + row_radius * angle.cos(),
                cy + row_radius * angle.sin(),
            ));
        }
    }
    positions.sort_by(|(a, _, _), (b, _, _)| a.total_cmp(b));
    svg.raw("<g id=\"horseshoe-layout\">");
    for ((_, x, y), color) in positions.iter().zip(&colors) {
        svg.circle(*x, *y, radius, color);
    }
    svg.raw("</g>");
    svg.bold_text(
        cx,
        cy - inner * 0.24,
        &total.to_string(),
        24.0,
        &theme.foreground,
        "middle",
    );
    svg.text(
        cx,
        cy - inner * 0.24 + 18.0,
        "seats",
        11.0,
        &theme.muted,
        "middle",
    );
    draw_legend(&mut svg, &theme, spec);
    finish(spec, svg)
}
