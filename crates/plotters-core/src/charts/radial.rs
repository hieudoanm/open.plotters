//! Radial and proportional categorical charts: semi donut, wind rose,
//! pyramid, nested donut, proportional area and radial area.

use crate::model::ChartSpec;
use crate::render::{
    begin, draw_legend, extent, finish, polyline_path, require_series, require_values,
    series_color, validate_size,
};
use crate::svg::{alpha_color, color_or_default, coord, fmt_num, polar};

use super::circular::slice_path;

fn positive_total(spec: &ChartSpec, what: &str) -> Result<f64, String> {
    let total: f64 = spec.values.iter().map(|value| value.value).sum();
    if !total.is_finite() || total <= 0.0 {
        return Err(format!("{what} charts require positive finite values"));
    }
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err(format!("{what} charts do not support negative values"));
    }
    Ok(total)
}

pub fn semi_donut(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "semi_donut")?;
    let total = positive_total(spec, "semi donut")?;
    let (mut svg, theme) = begin(spec);
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 * 0.78;
    let radius = (spec.height as f64 * 0.55)
        .min(spec.width as f64 * 0.36)
        .max(30.0);
    let inner = radius * 0.58;
    // slice_path sweeps clockwise in degrees from twelve o'clock via polar();
    // a half donut runs from -180 to 0 hmm — polar uses degrees with -90 at
    // twelve o'clock, so the left-to-right semicircle is -180..0.
    let mut angle = -180.0;
    let positive_count = spec.values.iter().filter(|value| value.value > 0.0).count();
    for (index, value) in spec.values.iter().enumerate() {
        if value.value <= 0.0 {
            continue;
        }
        let sweep = value.value / total * 180.0;
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        if positive_count == 1 && sweep >= 179.999 {
            svg.raw(&format!(
                "<path d=\"M {} {} A {} {} 0 0 1 {} {} L {} {} A {} {} 0 0 0 {} {} Z\" fill=\"{}\"/>",
                coord(cx - radius),
                coord(cy),
                coord(radius),
                coord(radius),
                coord(cx + radius),
                coord(cy),
                coord(cx + inner),
                coord(cy),
                coord(inner),
                coord(inner),
                coord(cx - inner),
                coord(cy),
                color
            ));
        } else {
            svg.path(
                &slice_path(cx, cy, radius, inner, angle, angle + sweep),
                &color,
                None,
            );
        }
        angle += sweep;
    }
    // Baseline closing the semicircle.
    svg.line(
        cx - radius - 8.0,
        cy,
        cx + radius + 8.0,
        cy,
        &theme.grid,
        1.2,
    );
    if spec.show_legend {
        let entries: Vec<(String, String)> = spec
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                color_or_default(value.color.as_deref(), index, &spec.palette)
                    .map(|color| (format!("{} ({})", value.label, fmt_num(value.value)), color))
            })
            .collect::<Result<_, String>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

fn require_labels_series(spec: &ChartSpec, what: &str) -> Result<(), String> {
    require_series(spec, what)?;
    if spec.labels.len() < 2 {
        return Err(format!("{what} charts require at least two labels"));
    }
    if spec
        .series
        .iter()
        .any(|series| series.values.len() != spec.labels.len())
    {
        return Err(format!(
            "every {what} series must contain one value per label"
        ));
    }
    if spec
        .series
        .iter()
        .flat_map(|series| series.values.iter())
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(format!("{what} values must be finite non-negative numbers"));
    }
    Ok(())
}

pub fn wind_rose(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_labels_series(spec, "wind_rose")?;
    let totals: Vec<f64> = (0..spec.labels.len())
        .map(|label| spec.series.iter().map(|series| series.values[label]).sum())
        .collect();
    let max_total = totals.iter().copied().fold(0.0_f64, f64::max);
    if max_total <= 0.0 {
        return Err("wind rose charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 12.0 } else { 0.0 };
    let radius = (spec.width.min(spec.height) as f64 * 0.32).max(40.0);
    let directions = spec.labels.len();
    let sector = 360.0 / directions as f64;
    for ring in 1..=4 {
        svg.stroked_circle(cx, cy, radius * ring as f64 / 4.0, "none", &theme.grid, 1.0);
    }
    for direction in 0..directions {
        let start = -90.0 + direction as f64 * sector + 1.5;
        let end = start + sector - 3.0;
        let mut cumulative = 0.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let value = series.values[direction];
            if value <= 0.0 {
                continue;
            }
            let inner = radius * cumulative / max_total;
            cumulative += value;
            let outer = radius * cumulative / max_total;
            let color = series_color(series, series_index, &spec.palette)?;
            svg.path(&slice_path(cx, cy, outer, inner, start, end), &color, None);
        }
        // Direction label beyond the rim.
        let mid = -90.0 + direction as f64 * sector + sector / 2.0;
        let (lx, ly) = polar(cx, cy, radius + 16.0, mid);
        svg.text(
            lx,
            ly + 4.0,
            &spec.labels[direction],
            10.0,
            &theme.muted,
            "middle",
        );
    }
    if legend {
        let entries: Vec<(String, String)> = spec
            .series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                series_color(series, index, &spec.palette).map(|color| (series.name.clone(), color))
            })
            .collect::<Result<_, String>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn pyramid(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "pyramid")?;
    let total = positive_total(spec, "pyramid")?;
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend;
    let left = if legend { 40.0 } else { 70.0 };
    let right = spec.width as f64 - if legend { 180.0 } else { 70.0 };
    let cx = (left + right) / 2.0;
    let top = if spec.title.is_some() { 58.0 } else { 30.0 };
    let bottom = spec.height as f64 - if legend { 52.0 } else { 28.0 };
    let height = (bottom - top).max(40.0);
    let count = spec.values.iter().filter(|value| value.value > 0.0).count();
    if count == 0 {
        return Err("pyramid charts require at least one positive value".into());
    }
    let slice_height = height / count as f64;
    let half_width = (right - left) / 2.0;
    // Widths shrink toward the apex: the first (largest-position) slice is the
    // base. Width proportional to cumulative remaining share.
    let mut cumulative_before = 0.0;
    let mut y = bottom;
    let mut entries: Vec<(String, String)> = Vec::new();
    let positives: Vec<&crate::model::CategoryValue> = spec
        .values
        .iter()
        .filter(|value| value.value > 0.0)
        .collect();
    for (slice_index, value) in positives.iter().enumerate() {
        let index = spec
            .values
            .iter()
            .position(|candidate| std::ptr::eq(candidate, *value))
            .unwrap_or(slice_index);
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        let bottom_share = (total - cumulative_before) / total;
        cumulative_before += value.value;
        let top_share = (total - cumulative_before) / total;
        let y_bottom = y;
        let y_top = y - slice_height + 2.0;
        let bottom_half = half_width * bottom_share.max(top_share + 0.08);
        let top_half = half_width * top_share;
        let path = format!(
            "M {} {} L {} {} L {} {} L {} {} Z",
            coord(cx - bottom_half),
            coord(y_bottom),
            coord(cx + bottom_half),
            coord(y_bottom),
            coord(cx + top_half),
            coord(y_top),
            coord(cx - top_half),
            coord(y_top)
        );
        svg.path(&path, &color, None);
        entries.push((format!("{} ({})", value.label, fmt_num(value.value)), color));
        y = y_top - 2.0;
    }
    if legend {
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn nested_donut(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "nested_donut")?;
    if spec.labels.is_empty() {
        return Err("nested donut charts require labels for the ring segments".into());
    }
    if spec
        .series
        .iter()
        .any(|series| series.values.len() != spec.labels.len())
    {
        return Err("every nested donut series must contain one value per label".into());
    }
    if spec
        .series
        .iter()
        .flat_map(|series| series.values.iter())
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err("nested donut values must be finite non-negative numbers".into());
    }
    if spec.series.len() > 4 {
        return Err("nested donut charts support at most four rings".into());
    }
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend;
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 12.0 } else { 0.0 };
    let outer_radius = (spec.width.min(spec.height) as f64 * 0.34).max(40.0);
    let rings = spec.series.len();
    let ring_width = outer_radius / (rings as f64 + 0.4);
    for (ring_index, series) in spec.series.iter().enumerate() {
        let total: f64 = series.values.iter().sum();
        if total <= 0.0 {
            return Err("every nested donut ring requires positive values".into());
        }
        let outer = outer_radius - ring_index as f64 * ring_width;
        let inner = outer - ring_width * 0.78;
        let mut angle = -90.0;
        for (segment, value) in series.values.iter().enumerate() {
            if *value <= 0.0 {
                continue;
            }
            let sweep = value / total * 360.0;
            let color = crate::svg::palette_color(&spec.palette, segment)?;
            svg.path(
                &slice_path(cx, cy, outer, inner, angle, angle + sweep),
                &color,
                None,
            );
            angle += sweep;
        }
    }
    if legend {
        let entries: Vec<(String, String)> = spec
            .labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                crate::svg::palette_color(&spec.palette, index).map(|color| (label.clone(), color))
            })
            .collect::<Result<_, String>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn proportional_area(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "proportional_area")?;
    let total = positive_total(spec, "proportional area")?;
    let max = spec
        .values
        .iter()
        .map(|value| value.value)
        .fold(0.0_f64, f64::max);
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend;
    let top = if spec.title.is_some() { 60.0 } else { 30.0 };
    let bottom = spec.height as f64 - if legend { 56.0 } else { 34.0 };
    let count = spec.values.iter().filter(|value| value.value > 0.0).count();
    let columns = (count as f64).sqrt().ceil().max(1.0);
    let rows = (count as f64 / columns).ceil().max(1.0);
    let cell_w = (spec.width as f64 - 60.0) / columns;
    let cell_h = (bottom - top) / rows;
    let max_side = cell_w.min(cell_h) * 0.72;
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut slot = 0usize;
    for (index, value) in spec.values.iter().enumerate() {
        if value.value <= 0.0 {
            continue;
        }
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        let col = slot % columns as usize;
        let row = slot / columns as usize;
        slot += 1;
        let cell_x = 30.0 + col as f64 * cell_w + cell_w / 2.0;
        let cell_y = top + row as f64 * cell_h + cell_h / 2.0;
        let side = max_side * (value.value / max).sqrt();
        svg.rect(
            cell_x - side / 2.0,
            cell_y - side / 2.0,
            side,
            side,
            &alpha_color(&color, "cc"),
            3.0,
        );
        svg.text(
            cell_x,
            cell_y + side / 2.0 + 14.0,
            &format!("{} ({})", value.label, fmt_num(value.value)),
            10.0,
            &theme.muted,
            "middle",
        );
        entries.push((value.label.clone(), color));
    }
    let _ = total;
    if legend {
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn radial_area(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_labels_series(spec, "radial_area")?;
    let max = spec
        .series
        .iter()
        .flat_map(|series| series.values.iter().copied())
        .fold(0.0_f64, f64::max);
    if max <= 0.0 {
        return Err("radial area charts require at least one positive value".into());
    }
    let Some((_, _)) = extent(spec.series.iter().flat_map(|s| s.values.iter().copied())) else {
        return Err("radial area values must be finite numbers".into());
    };
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 12.0 } else { 0.0 };
    let radius = (spec.width.min(spec.height) as f64 * 0.32).max(40.0);
    let axes = spec.labels.len();
    for ring in 1..=4 {
        svg.stroked_circle(cx, cy, radius * ring as f64 / 4.0, "none", &theme.grid, 1.0);
    }
    for (index, label) in spec.labels.iter().enumerate() {
        let angle = -90.0 + index as f64 * 360.0 / axes as f64;
        let (x2, y2) = polar(cx, cy, radius, angle);
        svg.line(cx, cy, x2, y2, &theme.grid, 0.8);
        let (lx, ly) = polar(cx, cy, radius + 16.0, angle);
        svg.text(lx, ly + 4.0, label, 10.0, &theme.muted, "middle");
    }
    let angle_at = |index: usize| -90.0 + index as f64 * 360.0 / axes as f64;
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let points: Vec<(f64, f64)> = (0..axes)
            .map(|index| {
                let r = radius * (series.values[index] / max).clamp(0.0, 1.0);
                polar(cx, cy, r, angle_at(index))
            })
            .collect();
        let mut path = polyline_path(&points);
        path.push_str(" Z");
        svg.path(&path, &alpha_color(&color, "44"), Some((&color, 2.0)));
    }
    if legend {
        let entries: Vec<(String, String)> = spec
            .series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                series_color(series, index, &spec.palette).map(|color| (series.name.clone(), color))
            })
            .collect::<Result<_, String>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}
