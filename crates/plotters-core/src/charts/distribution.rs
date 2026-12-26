use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, draw_legend, draw_numeric_axes, extent, finish, include_zero, pad_range,
    polyline_path, require_series, scale, series_color, ticks, validate_size,
};
use crate::svg::{alpha_color, color_or_default, coord, fmt_num};

fn numeric_values(spec: &ChartSpec) -> Result<Vec<Vec<f64>>, String> {
    require_series(spec, "distribution")?;
    if spec
        .series
        .iter()
        .flat_map(|series| series.values.iter())
        .any(|value| !value.is_finite())
    {
        return Err("distribution chart values must be finite numbers".into());
    }
    let values: Vec<Vec<f64>> = spec
        .series
        .iter()
        .map(|series| series.values.clone())
        .collect();
    if values.iter().any(|series| series.is_empty()) {
        return Err("distribution charts require finite series[].values[]".into());
    }
    Ok(values)
}

pub fn histogram(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let Some((raw_min, raw_max)) = extent(datasets.iter().flatten().copied()) else {
        return Err("histogram requires numeric values".into());
    };
    if (raw_max - raw_min).abs() < f64::EPSILON {
        return Err("histogram values must not all be identical".into());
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
    let max_count = counts.iter().flatten().copied().max().unwrap_or(1) as f64;
    let (y_min, y_max) = include_zero(0.0, max_count);
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    for tick in ticks(y_min, y_max, 5) {
        let y = scale(tick, y_min, y_max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "end",
        );
    }
    for tick in ticks(raw_min, raw_max, 6) {
        let x = scale(tick, raw_min, raw_max, area.x, area.right());
        svg.text(
            x,
            area.bottom() + 18.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "middle",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    let bin_width = area.width / bins as f64;
    let series_width = bin_width * 0.82 / datasets.len() as f64;
    for bin in 0..bins {
        for (series_index, series_counts) in counts.iter().enumerate() {
            let count = series_counts[bin] as f64;
            let x = area.x
                + bin as f64 * bin_width
                + bin_width * 0.09
                + series_index as f64 * series_width;
            let y = scale(count, y_min, y_max, area.bottom(), area.y);
            let color = series_color(&spec.series[series_index], series_index, &spec.palette)?;
            svg.rect(x, y, series_width.max(1.0), area.bottom() - y, &color, 2.0);
        }
    }
    if legend {
        let entries: Vec<(String, String)> = spec
            .series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                series_color(series, index, &spec.palette).map(|color| (series.name.clone(), color))
            })
            .collect::<Result<_, _>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let position = (sorted.len() - 1) as f64 * p;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    if lower == upper {
        sorted[lower]
    } else {
        sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f64)
    }
}

struct Stats {
    min: f64,
    q1: f64,
    median: f64,
    q3: f64,
    max: f64,
}

fn stats(mut values: Vec<f64>) -> Stats {
    values.sort_by(f64::total_cmp);
    Stats {
        min: values[0],
        q1: percentile(&values, 0.25),
        median: percentile(&values, 0.5),
        q3: percentile(&values, 0.75),
        max: values[values.len() - 1],
    }
}

pub fn boxplot(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let all_stats: Vec<Stats> = datasets.into_iter().map(stats).collect();
    let Some((raw_min, raw_max)) = extent(all_stats.iter().flat_map(|s| [s.min, s.max])) else {
        return Err("boxplot requires numeric values".into());
    };
    let (min, max) = pad_range(raw_min, raw_max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, false);
    for tick in ticks(min, max, 5) {
        let y = scale(tick, min, max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "end",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    let band = area.width / all_stats.len() as f64;
    let box_width = (band * 0.44).min(72.0);
    for (index, item) in all_stats.iter().enumerate() {
        let x = area.x + band * (index as f64 + 0.5);
        let y = |value: f64| scale(value, min, max, area.bottom(), area.y);
        let color = color_or_default(
            spec.series
                .get(index)
                .and_then(|series| series.color.as_deref()),
            index,
            &spec.palette,
        )?;
        svg.line(x, y(item.min), x, y(item.max), &color, 1.6);
        svg.line(
            x - box_width * 0.25,
            y(item.min),
            x + box_width * 0.25,
            y(item.min),
            &color,
            1.6,
        );
        svg.line(
            x - box_width * 0.25,
            y(item.max),
            x + box_width * 0.25,
            y(item.max),
            &color,
            1.6,
        );
        svg.stroked_rect(
            x - box_width / 2.0,
            y(item.q3),
            box_width,
            (y(item.q1) - y(item.q3)).abs(),
            &crate::svg::alpha_color(&color, "44"),
            &color,
        );
        svg.line(
            x - box_width / 2.0,
            y(item.median),
            x + box_width / 2.0,
            y(item.median),
            &color,
            2.4,
        );
        let name = spec
            .series
            .get(index)
            .map(|series| series.name.as_str())
            .unwrap_or("series");
        if all_stats.len() > 5 {
            svg.rotated_text(
                x,
                area.bottom() + 16.0,
                name,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(x, area.bottom() + 19.0, name, 11.0, &theme.muted, "middle");
        }
    }
    Ok(finish(spec, svg))
}

pub fn violin(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let Some((raw_min, raw_max)) = extent(datasets.iter().flatten().copied()) else {
        return Err("violin requires numeric values".into());
    };
    if (raw_max - raw_min).abs() < f64::EPSILON {
        return Err("violin values must not all be identical".into());
    }
    let (min, max) = pad_range(raw_min, raw_max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, false);
    for tick in ticks(min, max, 5) {
        let y = scale(tick, min, max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "end",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    let band = area.width / datasets.len() as f64;
    let max_half_width = (band * 0.36).min(72.0);
    let range = raw_max - raw_min;
    let bandwidth = (range / 8.0).max(f64::EPSILON);
    let sample_count = 33usize;
    for (index, values) in datasets.iter().enumerate() {
        let mut densities = Vec::with_capacity(sample_count);
        let mut max_density = 0.0_f64;
        for sample in 0..sample_count {
            let ratio = sample as f64 / (sample_count - 1) as f64;
            let center = raw_min + ratio * range;
            let density = if sample == 0 || sample == sample_count - 1 {
                0.0
            } else {
                values
                    .iter()
                    .map(|value| {
                        let distance = (value - center) / bandwidth;
                        (-0.5 * distance * distance).exp()
                    })
                    .sum::<f64>()
            };
            max_density = max_density.max(density);
            densities.push((center, density));
        }
        let center_x = area.x + band * (index as f64 + 0.5);
        let mut right = Vec::with_capacity(sample_count);
        let mut left = Vec::with_capacity(sample_count);
        for (value, density) in densities {
            let y = scale(value, min, max, area.bottom(), area.y);
            let half_width = if max_density > 0.0 {
                density / max_density * max_half_width
            } else {
                0.0
            };
            right.push((center_x + half_width, y));
            left.push((center_x - half_width, y));
        }
        let mut d = String::new();
        for (point_index, (x, y)) in right.iter().enumerate() {
            if point_index == 0 {
                d.push_str(&format!("M {} {}", coord(*x), coord(*y)));
            } else {
                d.push_str(&format!(" L {} {}", coord(*x), coord(*y)));
            }
        }
        for (x, y) in left.iter().rev() {
            d.push_str(&format!(" L {} {}", coord(*x), coord(*y)));
        }
        d.push_str(" Z");
        let color = color_or_default(spec.series[index].color.as_deref(), index, &spec.palette)?;
        svg.path(&d, &alpha_color(&color, "66"), Some((&color, 1.5)));
        let item_stats = stats(values.clone());
        let y = |value: f64| scale(value, min, max, area.bottom(), area.y);
        svg.line(
            center_x,
            y(item_stats.q1),
            center_x,
            y(item_stats.q3),
            &color,
            max_half_width * 0.18,
        );
        svg.line(
            center_x - max_half_width * 0.34,
            y(item_stats.median),
            center_x + max_half_width * 0.34,
            y(item_stats.median),
            &theme.foreground,
            1.5,
        );
        if datasets.len() > 5 {
            svg.rotated_text(
                center_x,
                area.bottom() + 16.0,
                &spec.series[index].name,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(
                center_x,
                area.bottom() + 19.0,
                &spec.series[index].name,
                11.0,
                &theme.muted,
                "middle",
            );
        }
    }
    Ok(finish(spec, svg))
}

fn shared_value_range(datasets: &[Vec<f64>], what: &str) -> Result<(f64, f64), String> {
    let Some((raw_min, raw_max)) = extent(datasets.iter().flatten().copied()) else {
        return Err(format!("{what} requires numeric values"));
    };
    if (raw_max - raw_min).abs() < f64::EPSILON {
        return Err(format!("{what} values must not all be identical"));
    }
    Ok((raw_min, raw_max))
}

fn kernel_densities(values: &[f64], raw_min: f64, range: f64, samples: usize) -> Vec<(f64, f64)> {
    let bandwidth = (range / 8.0).max(f64::EPSILON);
    let normalization = values.len() as f64 * bandwidth * (2.0 * std::f64::consts::PI).sqrt();
    (0..samples)
        .map(|sample| {
            let ratio = sample as f64 / (samples - 1) as f64;
            let center = raw_min + ratio * range;
            let density = values
                .iter()
                .map(|value| {
                    let distance = (value - center) / bandwidth;
                    (-0.5 * distance * distance).exp()
                })
                .sum::<f64>()
                / normalization;
            (center, density)
        })
        .collect()
}

fn horizontal_value_axis(
    svg: &mut crate::svg::Svg,
    theme: &crate::svg::Theme,
    area: crate::svg::PlotArea,
    min: f64,
    max: f64,
) {
    for tick in ticks(min, max, 6) {
        let x = scale(tick, min, max, area.x, area.right());
        svg.line(x, area.y, x, area.bottom(), &theme.grid, 0.7);
        svg.text(
            x,
            area.bottom() + 18.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "middle",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
}

fn sample_legend(
    spec: &ChartSpec,
    svg: &mut crate::svg::Svg,
    theme: &crate::svg::Theme,
) -> Result<(), String> {
    if !spec.show_legend || spec.series.len() < 2 {
        return Ok(());
    }
    let entries: Vec<(String, String)> = spec
        .series
        .iter()
        .enumerate()
        .map(|(index, series)| {
            series_color(series, index, &spec.palette).map(|color| (series.name.clone(), color))
        })
        .collect::<Result<_, _>>()?;
    draw_legend(svg, theme, spec.width, spec.height, &entries);
    Ok(())
}

pub fn strip_plot(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let (raw_min, raw_max) = shared_value_range(&datasets, "strip plot")?;
    let (min, max) = pad_range(raw_min, raw_max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, false);
    for tick in ticks(min, max, 5) {
        let y = scale(tick, min, max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "end",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    let band = area.width / datasets.len() as f64;
    let jitter_width = band * 0.52;
    for (index, values) in datasets.iter().enumerate() {
        let center_x = area.x + band * (index as f64 + 0.5);
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        for (point_index, value) in values.iter().enumerate() {
            // deterministic golden-ratio jitter keeps output byte-stable
            let phase = (point_index as f64 * 0.618_033_988_749_894_9).fract() - 0.5;
            let x = center_x + phase * jitter_width;
            let y = scale(*value, min, max, area.bottom(), area.y);
            svg.stroked_circle(
                x,
                y,
                3.0,
                &alpha_color(&color, "aa"),
                &theme.background,
                0.8,
            );
        }
        series_label(
            spec,
            &mut svg,
            &theme,
            area,
            index,
            center_x,
            datasets.len(),
        );
    }
    Ok(finish(spec, svg))
}

fn series_label(
    spec: &ChartSpec,
    svg: &mut crate::svg::Svg,
    theme: &crate::svg::Theme,
    area: crate::svg::PlotArea,
    index: usize,
    x: f64,
    count: usize,
) {
    let name = spec
        .series
        .get(index)
        .map(|series| series.name.as_str())
        .unwrap_or("series");
    if count > 5 {
        svg.rotated_text(
            x,
            area.bottom() + 16.0,
            name,
            10.5,
            &theme.muted,
            "end",
            -35.0,
        );
    } else {
        svg.text(x, area.bottom() + 19.0, name, 11.0, &theme.muted, "middle");
    }
}

pub fn beeswarm(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let (raw_min, raw_max) = shared_value_range(&datasets, "beeswarm")?;
    let (min, max) = pad_range(raw_min, raw_max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, false);
    for tick in ticks(min, max, 5) {
        let y = scale(tick, min, max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "end",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    let band = area.width / datasets.len() as f64;
    let radius = (band * 0.07).clamp(2.4, 5.0);
    let range = max - min;
    // bin dots vertically, then stack each bin symmetrically around the center
    let bin_count = ((area.height / (radius * 1.7)) as usize).clamp(8, 64);
    for (index, values) in datasets.iter().enumerate() {
        let center_x = area.x + band * (index as f64 + 0.5);
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        let mut bins: Vec<Vec<f64>> = vec![Vec::new(); bin_count];
        for value in values {
            let ratio = (value - min) / range;
            let bin = ((1.0 - ratio) * (bin_count - 1) as f64).round() as usize;
            bins[bin.min(bin_count - 1)].push(*value);
        }
        let max_half = band * 0.42;
        for bin in bins {
            let slots = bin.len();
            for (slot, value) in bin.iter().enumerate() {
                let offset_index = slot as f64 - (slots as f64 - 1.0) / 2.0;
                let offset = (offset_index * radius * 2.3).clamp(-max_half, max_half);
                let y = scale(*value, min, max, area.bottom(), area.y);
                svg.circle(center_x + offset, y, radius, &alpha_color(&color, "cc"));
            }
        }
        series_label(
            spec,
            &mut svg,
            &theme,
            area,
            index,
            center_x,
            datasets.len(),
        );
    }
    Ok(finish(spec, svg))
}

pub fn density(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let (raw_min, raw_max) = shared_value_range(&datasets, "density")?;
    let range = raw_max - raw_min;
    let samples = 61usize;
    let curves: Vec<Vec<(f64, f64)>> = datasets
        .iter()
        .map(|values| kernel_densities(values, raw_min, range, samples))
        .collect();
    let max_density = curves
        .iter()
        .flat_map(|curve| curve.iter().map(|(_, density)| *density))
        .fold(0.0_f64, f64::max);
    if max_density <= 0.0 {
        return Err("density estimation produced no mass".into());
    }
    let (y_min, y_max) = include_zero(0.0, max_density);
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    for tick in ticks(y_min, y_max, 4) {
        let y = scale(tick, y_min, y_max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            &theme.muted,
            "end",
        );
    }
    horizontal_value_axis(&mut svg, &theme, area, raw_min, raw_max);
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    for (index, curve) in curves.iter().enumerate() {
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        let coords: Vec<(f64, f64)> = curve
            .iter()
            .map(|(center, value)| {
                (
                    scale(*center, raw_min, raw_max, area.x, area.right()),
                    scale(*value, y_min, y_max, area.bottom(), area.y),
                )
            })
            .collect();
        if let (Some((first_x, _)), Some((last_x, _))) = (coords.first(), coords.last()) {
            let mut fill = polyline_path(&coords);
            fill.push_str(&format!(
                " L {} {} L {} {} Z",
                coord(*last_x),
                coord(area.bottom()),
                coord(*first_x),
                coord(area.bottom())
            ));
            svg.path(&fill, &alpha_color(&color, "2e"), None);
        }
        svg.path(&polyline_path(&coords), "none", Some((&color, 2.2)));
    }
    sample_legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn ridgeline(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let (raw_min, raw_max) = shared_value_range(&datasets, "ridgeline")?;
    let range = raw_max - raw_min;
    let samples = 61usize;
    let curves: Vec<Vec<(f64, f64)>> = datasets
        .iter()
        .map(|values| kernel_densities(values, raw_min, range, samples))
        .collect();
    let max_density = curves
        .iter()
        .flat_map(|curve| curve.iter().map(|(_, density)| *density))
        .fold(0.0_f64, f64::max);
    if max_density <= 0.0 {
        return Err("ridgeline estimation produced no mass".into());
    }
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, false);
    horizontal_value_axis(&mut svg, &theme, area, raw_min, raw_max);
    let rows = datasets.len();
    let row_height = area.height / rows as f64;
    let overlap = 1.7;
    for (index, curve) in curves.iter().enumerate() {
        let baseline = area.y + row_height * (index as f64 + 1.0);
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        let coords: Vec<(f64, f64)> = curve
            .iter()
            .map(|(center, value)| {
                let ratio = value / max_density;
                (
                    scale(*center, raw_min, raw_max, area.x, area.right()),
                    baseline - ratio * row_height * overlap,
                )
            })
            .collect();
        let mut fill = polyline_path(&coords);
        fill.push_str(&format!(
            " L {} {} L {} {} Z",
            coord(area.right()),
            coord(baseline),
            coord(area.x),
            coord(baseline)
        ));
        svg.path(&fill, &alpha_color(&color, "b3"), None);
        svg.path(&polyline_path(&coords), "none", Some((&color, 1.6)));
        svg.line(area.x, baseline, area.right(), baseline, &theme.grid, 0.7);
        svg.text(
            area.x - 9.0,
            baseline - row_height * 0.28,
            &spec.series[index].name,
            11.0,
            &theme.muted,
            "end",
        );
    }
    Ok(finish(spec, svg))
}

pub fn ecdf(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    let (raw_min, raw_max) = shared_value_range(&datasets, "ecdf")?;
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    for percent in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let y = scale(percent, 0.0, 100.0, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &format!("{}%", fmt_num(percent)),
            10.5,
            &theme.muted,
            "end",
        );
    }
    horizontal_value_axis(&mut svg, &theme, area, raw_min, raw_max);
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    for (index, values) in datasets.iter().enumerate() {
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        let count = sorted.len() as f64;
        let mut d = String::new();
        let first_x = scale(sorted[0], raw_min, raw_max, area.x, area.right());
        d.push_str(&format!(
            "M {} {}",
            coord(area.x.min(first_x)),
            coord(area.bottom())
        ));
        for (position, value) in sorted.iter().enumerate() {
            let x = scale(*value, raw_min, raw_max, area.x, area.right());
            let y_before = scale(
                position as f64 / count * 100.0,
                0.0,
                100.0,
                area.bottom(),
                area.y,
            );
            let y_after = scale(
                (position as f64 + 1.0) / count * 100.0,
                0.0,
                100.0,
                area.bottom(),
                area.y,
            );
            d.push_str(&format!(
                " L {} {} L {} {}",
                coord(x),
                coord(y_before),
                coord(x),
                coord(y_after)
            ));
        }
        svg.path(&d, "none", Some((&color, 2.2)));
    }
    sample_legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

fn inverse_normal_cdf(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.96968302866538e+01,
        2.20946098424521e+02,
        -2.75928510446969e+02,
        1.38357751867269e+02,
        -3.06647980661472e+01,
        2.50662827745924e+00,
    ];
    const B: [f64; 5] = [
        -5.44760987982241e+01,
        1.61585836858041e+02,
        -1.55698979859887e+02,
        6.68013118877197e+01,
        -1.32806815528857e+01,
    ];
    const C: [f64; 6] = [
        -7.78489400243029e-03,
        -3.22396458041137e-01,
        -2.40075827716184e+00,
        -2.54973253934373e+00,
        4.37466414146497e+00,
        2.93816398269878e+00,
    ];
    const D: [f64; 4] = [
        7.78469570904146e-03,
        3.2246712907004e-01,
        2.445134137143e+00,
        3.75440866190742e+00,
    ];
    let p_low = 0.02425;
    let p_high = 1.0 - p_low;
    if p < p_low {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= p_high {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

pub fn qq_plot(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    if datasets.iter().any(|values| values.len() < 2) {
        return Err("qq plot charts require at least two samples per series".into());
    }
    let mut series_quantiles: Vec<Vec<(f64, f64)>> = Vec::new();
    for values in &datasets {
        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len() as f64;
        series_quantiles.push(
            sorted
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    let p = (index as f64 + 0.5) / n;
                    (inverse_normal_cdf(p), *value)
                })
                .collect(),
        );
    }
    let Some((x_min, x_max)) = extent(series_quantiles.iter().flatten().map(|(z, _)| *z)) else {
        return Err("qq plot values must be finite numbers".into());
    };
    let Some((y_min, y_max)) = extent(series_quantiles.iter().flatten().map(|(_, value)| *value))
    else {
        return Err("qq plot values must be finite numbers".into());
    };
    let (x_min, x_max) = pad_range(x_min, x_max);
    let (y_min, y_max) = pad_range(y_min, y_max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend && spec.series.len() > 1);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    for (series_index, quantiles) in series_quantiles.iter().enumerate() {
        let color = series_color(&spec.series[series_index], series_index, &spec.palette)?;
        let mut sorted = datasets[series_index].clone();
        sorted.sort_by(f64::total_cmp);
        let q1 = percentile(&sorted, 0.25);
        let q3 = percentile(&sorted, 0.75);
        let z1 = inverse_normal_cdf(0.25);
        let z3 = inverse_normal_cdf(0.75);
        let slope = if (z3 - z1).abs() > f64::EPSILON {
            (q3 - q1) / (z3 - z1)
        } else {
            0.0
        };
        let intercept = q1 - slope * z1;
        let line_x1 = x_min + (x_max - x_min) * 0.02;
        let line_x2 = x_max - (x_max - x_min) * 0.02;
        let point_at = |z: f64, value: f64| {
            (
                scale(z, x_min, x_max, area.x, area.right()),
                scale(value, y_min, y_max, area.bottom(), area.y),
            )
        };
        let (lx1, ly1) = point_at(line_x1, intercept + slope * line_x1);
        let (lx2, ly2) = point_at(line_x2, intercept + slope * line_x2);
        svg.dashed_line(lx1, ly1, lx2, ly2, &alpha_color(&color, "aa"), 1.4, "5 4");
        for (z, value) in quantiles {
            let (x, y) = point_at(*z, *value);
            svg.circle(x, y, 3.0, &color);
        }
    }
    sample_legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn raincloud(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let datasets = numeric_values(spec)?;
    if datasets.iter().any(|values| values.len() < 2) {
        return Err("raincloud charts require at least two samples per series".into());
    }
    let (raw_min, raw_max) = shared_value_range(&datasets, "raincloud charts")?;
    let range = raw_max - raw_min;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend && spec.series.len() > 1);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
    horizontal_value_axis(&mut svg, &theme, area, raw_min, raw_max);
    let row_height = area.height / datasets.len() as f64;
    let x_at = |value: f64| scale(value, raw_min, raw_max, area.x, area.right());
    for (index, values) in datasets.iter().enumerate() {
        let color = series_color(&spec.series[index], index, &spec.palette)?;
        let center_y = area.y + row_height * (index as f64 + 0.5);
        svg.text(
            area.x - 9.0,
            center_y + 4.0,
            &spec.series[index].name,
            11.0,
            &theme.muted,
            "end",
        );
        svg.line(area.x, center_y, area.right(), center_y, &theme.grid, 0.8);
        let cloud_height = row_height * 0.34;
        let densities = kernel_densities(values, raw_min, range, 60);
        let max_density = densities
            .iter()
            .map(|(_, density)| *density)
            .fold(0.0_f64, f64::max)
            .max(f64::EPSILON);
        let mut forward = String::new();
        for (sample, (center, density)) in densities.iter().enumerate() {
            let x = coord(x_at(*center));
            let y = coord(center_y - density / max_density * cloud_height);
            if sample == 0 {
                forward.push_str(&format!("M {x} {}", coord(center_y)));
                forward.push_str(&format!(" L {x} {y}"));
            } else {
                forward.push_str(&format!(" L {x} {y}"));
            }
        }
        if let Some((last_center, _)) = densities.last() {
            forward.push_str(&format!(
                " L {} {} Z",
                coord(x_at(*last_center)),
                coord(center_y)
            ));
        }
        svg.path(&forward, &alpha_color(&color, "55"), Some((&color, 1.2)));
        let summary = stats(values.clone());
        let box_height = (row_height * 0.1).clamp(3.0, 8.0);
        let box_y = center_y + row_height * 0.08;
        svg.line(
            x_at(summary.min),
            box_y + box_height / 2.0,
            x_at(summary.max),
            box_y + box_height / 2.0,
            &color,
            1.2,
        );
        svg.rect(
            x_at(summary.q1),
            box_y,
            (x_at(summary.q3) - x_at(summary.q1)).max(1.0),
            box_height,
            &alpha_color(&color, "88"),
            1.0,
        );
        svg.line(
            x_at(summary.median),
            box_y - 1.0,
            x_at(summary.median),
            box_y + box_height + 1.0,
            &theme.foreground,
            1.6,
        );
        let rain_height = row_height * 0.3;
        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        for (sample, value) in sorted.iter().enumerate() {
            let fraction = (sample as f64 + 0.5) / sorted.len() as f64;
            let jitter = ((fraction * 7.13) % 1.0 - 0.5) * rain_height;
            let y = center_y + row_height * 0.22 + rain_height / 2.0 + jitter;
            svg.circle(x_at(*value), y, 1.8, &alpha_color(&color, "aa"));
        }
    }
    sample_legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}
