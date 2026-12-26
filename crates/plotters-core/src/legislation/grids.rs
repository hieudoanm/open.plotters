use super::{draw_legend, expanded_colors};
use crate::model::ChartSpec;
use crate::render::{begin, finish};

fn grid_dimensions(total: usize, width: f64, height: f64) -> (usize, usize) {
    // pick columns/rows closest to the available aspect ratio
    let aspect = (width / height).max(0.5);
    let mut best = (1usize, total);
    let mut best_score = f64::INFINITY;
    for columns in 1..=total {
        let rows = total.div_ceil(columns);
        let score =
            (columns as f64 / rows as f64 - aspect).abs() + (columns * rows - total) as f64 * 0.02;
        if score < best_score {
            best_score = score;
            best = (columns, rows);
        }
    }
    best
}

/// Rectangular seat grid: one dot per seat in a row-major rectangle, colored in
/// contiguous party blocks like a parliamentary seating plan printout.
pub(super) fn seat_grid(spec: &ChartSpec, total: usize) -> String {
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 26.0 };
    let bottom = if spec.show_legend { 56.0 } else { 28.0 };
    let width = spec.width as f64 - 56.0;
    let height = spec.height as f64 - top - bottom;
    let (columns, rows) = grid_dimensions(total, width, height);
    let gap_x = width / columns as f64;
    let gap_y = height / rows as f64;
    let radius = (gap_x.min(gap_y) * 0.32).clamp(1.6, 8.0);
    let colors = expanded_colors(&spec.parties);
    svg.raw("<g id=\"seat-grid-layout\">");
    for (index, color) in colors.iter().enumerate() {
        let row = index / columns;
        let column = index % columns;
        // center the final partial row
        let in_row = if row == rows - 1 {
            total - row * columns
        } else {
            columns
        };
        let offset = (columns - in_row) as f64 * gap_x / 2.0;
        let x = 28.0 + offset + gap_x * (column as f64 + 0.5);
        let y = top + gap_y * (row as f64 + 0.5);
        svg.circle(x, y, radius, color);
    }
    svg.raw("</g>");
    draw_legend(&mut svg, &theme, spec);
    finish(spec, svg)
}

/// Waffle chamber layout: one square tile per seat in a fixed 10-column grid,
/// filled row by row in contiguous party blocks.
pub(super) fn seat_waffle(spec: &ChartSpec, total: usize) -> String {
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 26.0 };
    let bottom = if spec.show_legend { 56.0 } else { 28.0 };
    let avail_w = spec.width as f64 - 120.0;
    let avail_h = spec.height as f64 - top - bottom;
    let (columns, rows) = grid_dimensions(total, avail_w, avail_h);
    let width = spec.width as f64 - 120.0;
    let height = spec.height as f64 - top - bottom;
    let cell = (width / columns as f64).min(height / rows as f64);
    let tile = cell * 0.82;
    let origin_x = (spec.width as f64 - cell * columns as f64) / 2.0;
    let origin_y = top + (height - cell * rows as f64).max(0.0) / 2.0;
    let colors = expanded_colors(&spec.parties);
    svg.raw("<g id=\"seat-waffle-layout\">");
    for (index, color) in colors.iter().enumerate() {
        let row = index / columns;
        let column = index % columns;
        let x = origin_x + cell * column as f64 + (cell - tile) / 2.0;
        let y = origin_y + cell * row as f64 + (cell - tile) / 2.0;
        svg.rect(x, y, tile, tile, color, 1.5);
    }
    svg.raw("</g>");
    draw_legend(&mut svg, &theme, spec);
    finish(spec, svg)
}
