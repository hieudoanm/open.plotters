//! Additional distribution and deviation charts: frequency polygon,
//! stem-and-leaf, rug plot and diverging bar.

use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, draw_legend, extent, finish, include_zero, polyline_path,
    require_series, require_values, scale, series_color, ticks, validate_size,
};
use crate::svg::{color_or_default, fmt_num};

fn numeric_values(spec: &ChartSpec) -> Result<Vec<Vec<f64>>, String> {
    if spec.series.is_empty() || spec.series.iter().all(|s| s.values.is_empty()) {
        return Err("distribution charts require at least one series of values".into());
    }
    let datasets: Vec<Vec<f64>> = spec
        .series
        .iter()
        .filter(|series| !series.values.is_empty())
        .map(|series| {
            series
                .values
                .iter()
                .copied()
                .filter(|value| value.is_finite())
                .collect()
        })
        .collect();
    if datasets.iter().any(Vec::is_empty) {
        return Err("distribution values must be finite numbers".into());
    }
    Ok(datasets)
}

type Binning = (f64, f64, usize, Vec<Vec<usize>>);

fn bin_counts(datasets: &[Vec<f64>]) -> Result<Binning, String> {
    let Some((raw_min, raw_max)) = extent(datasets.iter().flatten().copied()) else {
        return Err("distribution charts require numeric values".into());
    };
    if (raw_max - raw_min).abs() < f64::EPSILON {
        return Err("distribution values must not all be identical".into());
    }
    let total_count: usize = datasets.iter().map(Vec::len).sum();
    let bins = ((total_count as f64).sqrt().ceil() as usize).clamp(5, 18);
    let width = (raw_max - raw_min) / bins as f64;
    let counts: Vec<Vec<usize>> = datasets
        .iter()
        .map(|values| {
            let mut bins_count = vec![0usize; bins];
            for value in values {
                let mut index = ((value - raw_min) / width).floor() as usize;
                if index >= bins {
                    index = bins - 1;
                }
                bins_count[index] += 1;
            }
            bins_count
        })
        .collect();
    Ok((raw_min, width, bins, counts))
}

pub fn frequency_polygon(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "frequency_polygon")?;
    let datasets = numeric_values(spec)?;
    let (raw_min, width, bins, counts) = bin_counts(&datasets)?;
    let max_count = counts.iter().flatten().copied().max().unwrap_or(1) as f64;
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && datasets.len() > 1;
    let area = cartesian_area(spec, legend);
    // Frequency polygons anchor at zero one bin beyond each end.
    let x_min = raw_min - width;
    let x_max = raw_min + width * (bins + 1) as f64;
    crate::render::draw_numeric_axes(
        &mut svg,
        &theme,
        area,
        x_min,
        x_max,
        0.0,
        max_count * 1.08,
        spec,
    );
    for (index, series_counts) in counts.iter().enumerate() {
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        let mut coords: Vec<(f64, f64)> = Vec::new();
        coords.push((
            scale(x_min, x_min, x_max, area.x, area.right()),
            scale(0.0, 0.0, max_count * 1.08, area.bottom(), area.y),
        ));
        for (bin, count) in series_counts.iter().enumerate() {
            let center = raw_min + width * (bin as f64 + 0.5);
            coords.push((
                scale(center, x_min, x_max, area.x, area.right()),
                scale(*count as f64, 0.0, max_count * 1.08, area.bottom(), area.y),
            ));
        }
        coords.push((
            scale(x_max, x_min, x_max, area.x, area.right()),
            scale(0.0, 0.0, max_count * 1.08, area.bottom(), area.y),
        ));
        svg.path(&polyline_path(&coords), "none", Some((&color, 2.2)));
        for point in coords.iter().skip(1).take(bins) {
            svg.circle(point.0, point.1, 2.6, &color);
        }
    }
    if legend {
        let entries: Vec<(String, String)> = spec
            .series
            .iter()
            .filter(|series| !series.values.is_empty())
            .enumerate()
            .map(|(index, series)| {
                series_color(series, index, &spec.palette).map(|color| (series.name.clone(), color))
            })
            .collect::<Result<_, String>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn stem_leaf(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "stem_leaf")?;
    let datasets = numeric_values(spec)?;
    let mut values = datasets[0].clone();
    values.sort_by(|a, b| a.total_cmp(b));
    if values.len() < 4 {
        return Err("stem-and-leaf plots require at least four values".into());
    }
    // Stem step: power of ten giving roughly 5-15 stems.
    let span = values.last().unwrap() - values.first().unwrap();
    let mut step = 10f64.powi(span.log10().floor() as i32);
    while span / step > 15.0 {
        step *= 2.0;
    }
    while span / step < 5.0 {
        step /= 2.0;
    }
    let mut rows: Vec<(i64, Vec<i64>)> = Vec::new();
    for value in &values {
        let stem = (value / step).floor() as i64;
        let leaf = ((value - stem as f64 * step) / step * 10.0).round() as i64 % 10;
        match rows.last_mut() {
            Some((s, leaves)) if *s == stem => leaves.push(leaf),
            _ => rows.push((stem, vec![leaf])),
        }
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 58.0 } else { 34.0 };
    let row_height = ((spec.height as f64 - top - 30.0) / rows.len().max(1) as f64).min(26.0);
    let stem_x = spec.width as f64 * 0.3;
    for (row_index, (stem, leaves)) in rows.iter().enumerate() {
        let y = top + row_index as f64 * row_height + row_height * 0.7;
        svg.text(
            stem_x - 14.0,
            y,
            &fmt_num(*stem as f64 * step),
            12.0,
            &theme.foreground,
            "end",
        );
        svg.line(
            stem_x,
            y - row_height * 0.6,
            stem_x,
            y + row_height * 0.2,
            &theme.axis,
            1.2,
        );
        let leaves_text: String = leaves
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        svg.raw(&format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"{}\" font-family=\"ui-monospace, monospace\">{}</text>",
            crate::svg::coord(stem_x + 14.0),
            crate::svg::coord(y),
            theme.foreground,
            crate::svg::escape(&leaves_text)
        ));
    }
    Ok(finish(spec, svg))
}

pub fn rug_plot(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "rug_plot")?;
    let datasets = numeric_values(spec)?;
    let Some((raw_min, raw_max)) = extent(datasets.iter().flatten().copied()) else {
        return Err("rug plots require numeric values".into());
    };
    let (x_min, x_max) = crate::render::pad_range(raw_min, raw_max);
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && datasets.len() > 1;
    let area = cartesian_area(spec, legend);
    crate::render::draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, 0.0, 1.0, spec);
    let lanes = datasets.len().max(1) as f64;
    let mut entries: Vec<(String, String)> = Vec::new();
    for (index, values) in datasets.iter().enumerate() {
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        entries.push((spec.series[index].name.clone(), color.clone()));
        let lane_height = ((area.height * 0.7) / lanes).min(30.0);
        let lane_bottom = area.bottom() - index as f64 * lane_height;
        let tick = lane_height * 0.8;
        for value in values {
            let x = scale(*value, x_min, x_max, area.x, area.right());
            svg.line(x, lane_bottom, x, lane_bottom - tick, &color, 1.3);
        }
    }
    if legend {
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn diverging_bar(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "diverging_bar")?;
    let Some((min, max)) = extent(spec.values.iter().map(|value| value.value)) else {
        return Err("diverging bar values must be finite numbers".into());
    };
    if min >= 0.0 || max <= 0.0 {
        return Err("diverging bar charts require both negative and positive values".into());
    }
    let (min, max) = include_zero(min, max);
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend;
    let label_width = spec
        .values
        .iter()
        .map(|value| value.label.len())
        .max()
        .unwrap_or(0) as f64
        * 6.6
        + 16.0;
    let area_x = label_width.max(60.0);
    let area_right = spec.width as f64 - if legend { 190.0 } else { 24.0 };
    let top = if spec.title.is_some() { 58.0 } else { 28.0 };
    let bottom = spec.height as f64 - if legend { 56.0 } else { 40.0 };
    let rows = spec.values.len();
    let row_height = (bottom - top) / rows as f64;
    let bar_height = (row_height * 0.62).min(30.0);
    let zero_x = scale(0.0, min, max, area_x, area_right);
    // Gridlines.
    for tick in ticks(min, max, 5) {
        let x = scale(tick, min, max, area_x, area_right);
        svg.line(x, top - 6.0, x, bottom, &theme.grid, 1.0);
        svg.text(
            x,
            bottom + 16.0,
            &fmt_num(tick),
            10.0,
            &theme.muted,
            "middle",
        );
    }
    svg.line(zero_x, top - 8.0, zero_x, bottom, &theme.axis, 1.6);
    let mut entries: Vec<(String, String)> = Vec::new();
    for (index, value) in spec.values.iter().enumerate() {
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        let x = scale(value.value, min, max, area_x, area_right);
        let y = top + index as f64 * row_height + (row_height - bar_height) / 2.0;
        let (bar_x, bar_w) = if value.value >= 0.0 {
            (zero_x, x - zero_x)
        } else {
            (x, zero_x - x)
        };
        svg.rect(bar_x, y, bar_w.max(0.5), bar_height, &color, 2.0);
        svg.text(
            area_x - 10.0,
            y + bar_height / 2.0 + 4.0,
            &value.label,
            11.0,
            &theme.muted,
            "end",
        );
        entries.push((format!("{} ({})", value.label, fmt_num(value.value)), color));
    }
    if legend {
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}
