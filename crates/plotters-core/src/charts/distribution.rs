use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, draw_legend, extent, finish, include_zero, pad_range, require_series,
    scale, series_color, ticks, validate_size,
};
use crate::svg::{color_or_default, fmt_num};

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
        svg.line(area.x, y, area.right(), y, theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            theme.muted,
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
            theme.muted,
            "middle",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), theme.axis, 1.2);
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
            let color = series_color(&spec.series[series_index], series_index)?;
            svg.rect(x, y, series_width.max(1.0), area.bottom() - y, &color, 2.0);
        }
    }
    if legend {
        let entries: Vec<(String, String)> = spec
            .series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                series_color(series, index).map(|color| (series.name.clone(), color))
            })
            .collect::<Result<_, _>>()?;
        draw_legend(&mut svg, theme, spec.width, spec.height, &entries);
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
        svg.line(area.x, y, area.right(), y, theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            theme.muted,
            "end",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), theme.axis, 1.2);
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
                theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(x, area.bottom() + 19.0, name, 11.0, theme.muted, "middle");
        }
    }
    Ok(finish(spec, svg))
}
