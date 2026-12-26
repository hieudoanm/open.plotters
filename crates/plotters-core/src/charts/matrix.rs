use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, draw_legend, extent, finish, include_zero, pad_range, polyline_path,
    require_series, scale, series_color, ticks, validate_size,
};
use crate::svg::{PlotArea, Svg, Theme, fmt_num};

fn validate_matrix(spec: &ChartSpec, what: &str) -> Result<(), String> {
    validate_size(spec)?;
    require_series(spec, what)?;
    if spec.labels.is_empty() {
        return Err(format!("{what} charts require labels[]"));
    }
    for series in &spec.series {
        if series.values.len() != spec.labels.len() {
            return Err(format!("{what} series values must match labels[] length"));
        }
        if series.values.iter().any(|value| !value.is_finite()) {
            return Err(format!("{what} chart values must be finite numbers"));
        }
    }
    Ok(())
}

fn matrix_extent(spec: &ChartSpec, stacked: bool) -> Result<(f64, f64), String> {
    if !stacked {
        let Some((min, max)) = extent(
            spec.series
                .iter()
                .flat_map(|series| series.values.iter().copied()),
        ) else {
            return Err("matrix chart values must be finite numbers".into());
        };
        return Ok(include_zero(min, max));
    }
    let mut min: f64 = 0.0;
    let mut max: f64 = 0.0;
    for label_index in 0..spec.labels.len() {
        let mut positive = 0.0;
        let mut negative = 0.0;
        for series in &spec.series {
            let value = series.values[label_index];
            if value >= 0.0 {
                positive += value;
            } else {
                negative += value;
            }
        }
        min = min.min(negative);
        max = max.max(positive);
    }
    Ok(include_zero(min, max))
}

fn vertical_grid(svg: &mut Svg, theme: &Theme, area: PlotArea, min: f64, max: f64) {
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
}

fn horizontal_grid(svg: &mut Svg, theme: &Theme, area: PlotArea, min: f64, max: f64) {
    for tick in ticks(min, max, 5) {
        let x = scale(tick, min, max, area.x, area.right());
        svg.line(x, area.y, x, area.bottom(), &theme.grid, 1.0);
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
}

fn vertical_labels(svg: &mut Svg, theme: &Theme, area: PlotArea, labels: &[String]) {
    let band = area.width / labels.len() as f64;
    for (index, label) in labels.iter().enumerate() {
        let x = area.x + band * (index as f64 + 0.5);
        if labels.len() > 7 {
            svg.rotated_text(
                x,
                area.bottom() + 16.0,
                label,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(x, area.bottom() + 19.0, label, 11.0, &theme.muted, "middle");
        }
    }
}

fn horizontal_labels(svg: &mut Svg, theme: &Theme, area: PlotArea, labels: &[String]) {
    let band = area.height / labels.len() as f64;
    for (index, label) in labels.iter().enumerate() {
        let y = area.y + band * (index as f64 + 0.5);
        svg.text(area.x - 9.0, y + 4.0, label, 11.0, &theme.muted, "end");
    }
}

fn legend(spec: &ChartSpec, svg: &mut Svg, theme: &Theme) -> Result<(), String> {
    if !spec.show_legend {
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

fn grouped_vertical(
    spec: &ChartSpec,
    svg: &mut Svg,
    area: PlotArea,
    min: f64,
    max: f64,
) -> Result<(), String> {
    let zero_y = scale(0.0_f64.clamp(min, max), min, max, area.bottom(), area.y);
    let band = area.width / spec.labels.len() as f64;
    let group_width = band * 0.78;
    let bar_width = (group_width / spec.series.len() as f64).min(30.0);
    for (label_index, _) in spec.labels.iter().enumerate() {
        let center = area.x + band * (label_index as f64 + 0.5);
        let start = center - group_width / 2.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let value = series.values[label_index];
            let x = start
                + series_index as f64 * (group_width / spec.series.len() as f64)
                + (group_width / spec.series.len() as f64 - bar_width) / 2.0;
            let value_y = scale(value, min, max, area.bottom(), area.y);
            let color = series_color(series, series_index, &spec.palette)?;
            svg.rect(
                x,
                value_y.min(zero_y),
                bar_width,
                (zero_y - value_y).abs().max(1.0),
                &color,
                2.0,
            );
        }
    }
    Ok(())
}

fn stacked_vertical(
    spec: &ChartSpec,
    svg: &mut Svg,
    area: PlotArea,
    min: f64,
    max: f64,
) -> Result<(), String> {
    let band = area.width / spec.labels.len() as f64;
    let bar_width = (band * 0.62).min(72.0);
    for (label_index, _) in spec.labels.iter().enumerate() {
        let x = area.x + band * (label_index as f64 + 0.5) - bar_width / 2.0;
        let mut positive = 0.0;
        let mut negative = 0.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let value = series.values[label_index];
            if value == 0.0 {
                continue;
            }
            let (start, end) = if value > 0.0 {
                let end = positive + value;
                let start = positive;
                positive = end;
                (start, end)
            } else {
                let end = negative + value;
                let start = negative;
                negative = end;
                (start, end)
            };
            let y1 = scale(start, min, max, area.bottom(), area.y);
            let y2 = scale(end, min, max, area.bottom(), area.y);
            let color = series_color(series, series_index, &spec.palette)?;
            svg.rect(
                x,
                y1.min(y2),
                bar_width,
                (y1 - y2).abs().max(1.0),
                &color,
                1.5,
            );
        }
    }
    Ok(())
}

fn grouped_horizontal(
    spec: &ChartSpec,
    svg: &mut Svg,
    area: PlotArea,
    min: f64,
    max: f64,
) -> Result<(), String> {
    let zero_x = scale(0.0_f64.clamp(min, max), min, max, area.x, area.right());
    let band = area.height / spec.labels.len() as f64;
    let group_height = band * 0.76;
    let bar_height = (group_height / spec.series.len() as f64).min(24.0);
    for (label_index, _) in spec.labels.iter().enumerate() {
        let center = area.y + band * (label_index as f64 + 0.5);
        let start = center - group_height / 2.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let value = series.values[label_index];
            let y = start
                + series_index as f64 * (group_height / spec.series.len() as f64)
                + (group_height / spec.series.len() as f64 - bar_height) / 2.0;
            let value_x = scale(value, min, max, area.x, area.right());
            let color = series_color(series, series_index, &spec.palette)?;
            svg.rect(
                value_x.min(zero_x),
                y,
                (zero_x - value_x).abs().max(1.0),
                bar_height,
                &color,
                2.0,
            );
        }
    }
    Ok(())
}

fn stacked_horizontal(
    spec: &ChartSpec,
    svg: &mut Svg,
    area: PlotArea,
    min: f64,
    max: f64,
) -> Result<(), String> {
    let band = area.height / spec.labels.len() as f64;
    let bar_height = (band * 0.62).min(42.0);
    for (label_index, _) in spec.labels.iter().enumerate() {
        let y = area.y + band * (label_index as f64 + 0.5) - bar_height / 2.0;
        let mut positive = 0.0;
        let mut negative = 0.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let value = series.values[label_index];
            if value == 0.0 {
                continue;
            }
            let (start, end) = if value > 0.0 {
                let end = positive + value;
                let start = positive;
                positive = end;
                (start, end)
            } else {
                let end = negative + value;
                let start = negative;
                negative = end;
                (start, end)
            };
            let x1 = scale(start, min, max, area.x, area.right());
            let x2 = scale(end, min, max, area.x, area.right());
            let color = series_color(series, series_index, &spec.palette)?;
            svg.rect(
                x1.min(x2),
                y,
                (x1 - x2).abs().max(1.0),
                bar_height,
                &color,
                1.5,
            );
        }
    }
    Ok(())
}

fn render_matrix(
    spec: &ChartSpec,
    what: &str,
    vertical: bool,
    stacked: bool,
) -> Result<String, String> {
    validate_matrix(spec, what)?;
    let (min, max) = matrix_extent(spec, stacked)?;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    if vertical {
        vertical_grid(&mut svg, &theme, area, min, max);
        if stacked {
            stacked_vertical(spec, &mut svg, area, min, max)?;
        } else {
            grouped_vertical(spec, &mut svg, area, min, max)?;
        }
        vertical_labels(&mut svg, &theme, area, &spec.labels);
        if let Some(label) = &spec.y_label {
            svg.rotated_text(
                18.0,
                area.y + area.height / 2.0,
                label,
                12.0,
                &theme.muted,
                "middle",
                -90.0,
            );
        }
    } else {
        area.x += 54.0;
        area.width = (area.width - 54.0).max(40.0);
        horizontal_grid(&mut svg, &theme, area, min, max);
        if stacked {
            stacked_horizontal(spec, &mut svg, area, min, max)?;
        } else {
            grouped_horizontal(spec, &mut svg, area, min, max)?;
        }
        horizontal_labels(&mut svg, &theme, area, &spec.labels);
        if let Some(label) = &spec.x_label {
            svg.text(
                area.x + area.width / 2.0,
                spec.height as f64 - 30.0,
                label,
                12.0,
                &theme.muted,
                "middle",
            );
        }
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn grouped_column(spec: &ChartSpec) -> Result<String, String> {
    render_matrix(spec, "grouped column", true, false)
}

pub fn stacked_column(spec: &ChartSpec) -> Result<String, String> {
    render_matrix(spec, "stacked column", true, true)
}

pub fn grouped_bar(spec: &ChartSpec) -> Result<String, String> {
    render_matrix(spec, "grouped bar", false, false)
}

pub fn stacked_bar(spec: &ChartSpec) -> Result<String, String> {
    render_matrix(spec, "stacked bar", false, true)
}

pub fn dumbbell(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "dumbbell")?;
    if spec.series.len() != 2 {
        return Err("dumbbell charts require exactly two series".into());
    }
    let Some((min, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("dumbbell values must be finite numbers".into());
    };
    let (min, max) = include_zero(min, max);
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
    horizontal_grid(&mut svg, &theme, area, min, max);
    let band = area.height / spec.labels.len() as f64;
    let color_a = series_color(&spec.series[0], 0, &spec.palette)?;
    let color_b = series_color(&spec.series[1], 1, &spec.palette)?;
    for (label_index, label) in spec.labels.iter().enumerate() {
        let y = area.y + band * (label_index as f64 + 0.5);
        let x_a = scale(
            spec.series[0].values[label_index],
            min,
            max,
            area.x,
            area.right(),
        );
        let x_b = scale(
            spec.series[1].values[label_index],
            min,
            max,
            area.x,
            area.right(),
        );
        svg.line(x_a, y, x_b, y, &theme.muted, 2.6);
        svg.circle(x_a, y, (band * 0.2).clamp(4.0, 8.0), &color_a);
        svg.circle(x_b, y, (band * 0.2).clamp(4.0, 8.0), &color_b);
        svg.text(area.x - 9.0, y + 4.0, label, 11.0, &theme.muted, "end");
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn slope(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "slope")?;
    if spec.labels.len() < 2 {
        return Err("slope charts require at least two labels".into());
    }
    let Some((min, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("slope values must be finite numbers".into());
    };
    let span = (max - min).max(f64::EPSILON);
    let min = min - span * 0.05;
    let max = max + span * 0.05;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, false);
    area.x += 42.0;
    area.width = (area.width - 84.0).max(40.0);
    for tick in ticks(min, max, 5) {
        let y = scale(tick, min, max, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 0.7);
    }
    let positions = spec.labels.len();
    let x_at = |index: usize| area.x + area.width * index as f64 / (positions - 1).max(1) as f64;
    for (index, label) in spec.labels.iter().enumerate() {
        let x = x_at(index);
        svg.line(x, area.y, x, area.bottom(), &theme.axis, 1.0);
        svg.text(x, area.bottom() + 19.0, label, 11.0, &theme.muted, "middle");
    }
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let coords: Vec<(f64, f64)> = series
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| (x_at(index), scale(*value, min, max, area.bottom(), area.y)))
            .collect();
        svg.path(&polyline_path(&coords), "none", Some((&color, 1.8)));
        if let Some((first_x, first_y)) = coords.first() {
            svg.circle(*first_x, *first_y, 3.0, &color);
            svg.text(
                first_x - 7.0,
                first_y + 4.0,
                &fmt_num(series.values[0]),
                10.0,
                &theme.muted,
                "end",
            );
        }
        if let Some((last_x, last_y)) = coords.last() {
            svg.circle(*last_x, *last_y, 3.0, &color);
            svg.text(
                last_x + 7.0,
                last_y + 4.0,
                &series.name,
                10.0,
                &color,
                "start",
            );
        }
    }
    Ok(finish(spec, svg))
}

pub fn parallel_coordinates(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "parallel coordinates")?;
    if spec.labels.len() < 2 {
        return Err("parallel coordinates charts require at least two labels".into());
    }
    let axes = spec.labels.len();
    // each dimension is normalized independently across all series
    let mut ranges: Vec<(f64, f64)> = Vec::with_capacity(axes);
    for dimension in 0..axes {
        let Some((min, max)) = extent(spec.series.iter().map(|series| series.values[dimension]))
        else {
            return Err("parallel coordinates values must be finite numbers".into());
        };
        ranges.push((min, max));
    }
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend && spec.series.len() > 1);
    let x_at = |index: usize| area.x + area.width * index as f64 / (axes - 1).max(1) as f64;
    for (index, label) in spec.labels.iter().enumerate() {
        let x = x_at(index);
        svg.line(x, area.y, x, area.bottom(), &theme.axis, 1.0);
        svg.text(x, area.bottom() + 19.0, label, 11.0, &theme.muted, "middle");
        let (min, max) = ranges[index];
        svg.text(x, area.y - 8.0, &fmt_num(max), 9.5, &theme.muted, "middle");
        svg.text(
            x,
            area.bottom() + 32.0,
            &fmt_num(min),
            9.5,
            &theme.muted,
            "middle",
        );
    }
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let coords: Vec<(f64, f64)> = series
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let (min, max) = ranges[index];
                let ratio = if (max - min).abs() < f64::EPSILON {
                    0.5
                } else {
                    (value - min) / (max - min)
                };
                (x_at(index), area.bottom() - ratio * area.height)
            })
            .collect();
        svg.path(
            &polyline_path(&coords),
            "none",
            Some((&crate::svg::alpha_color(&color, "b3"), 1.8)),
        );
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

fn require_non_negative(spec: &ChartSpec, what: &str) -> Result<(), String> {
    if spec
        .series
        .iter()
        .flat_map(|series| series.values.iter())
        .any(|value| *value < 0.0)
    {
        return Err(format!("{what} charts do not support negative values"));
    }
    Ok(())
}

pub fn stacked_area(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "stacked area")?;
    require_non_negative(spec, "stacked area")?;
    let (_, max) = matrix_extent(spec, true)?;
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    vertical_grid(&mut svg, &theme, area, 0.0, max);
    let x_at = |index: usize| {
        if spec.labels.len() == 1 {
            area.x + area.width / 2.0
        } else {
            area.x + area.width * index as f64 / (spec.labels.len() - 1) as f64
        }
    };
    let y_at = |value: f64| scale(value, 0.0, max, area.bottom(), area.y);
    let mut lower = vec![0.0_f64; spec.labels.len()];
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let upper: Vec<f64> = lower
            .iter()
            .zip(series.values.iter())
            .map(|(base, value)| base + value)
            .collect();
        let mut forward = String::new();
        let mut back: Vec<String> = Vec::new();
        for (index, _) in spec.labels.iter().enumerate() {
            let x = crate::svg::coord(x_at(index));
            let top_y = crate::svg::coord(y_at(upper[index]));
            let base_y = crate::svg::coord(y_at(lower[index]));
            if index == 0 {
                forward.push_str(&format!("M {x} {top_y}"));
            } else {
                forward.push_str(&format!(" L {x} {top_y}"));
            }
            back.push(format!("L {x} {base_y}"));
        }
        back.reverse();
        let d = format!("{forward} {} Z", back.join(" "));
        svg.path(
            &d,
            &crate::svg::alpha_color(&color, "99"),
            Some((&color, 1.6)),
        );
        lower = upper;
    }
    vertical_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn percent_column(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "percent column")?;
    require_non_negative(spec, "percent column")?;
    for (index, _) in spec.labels.iter().enumerate() {
        let total: f64 = spec.series.iter().map(|series| series.values[index]).sum();
        if total <= 0.0 {
            return Err("percent column charts require a positive total for every label".into());
        }
    }
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    for percent in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let y = scale(percent, 0.0, 100.0, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &format!("{}%", crate::svg::fmt_num(percent)),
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
    let band = area.width / spec.labels.len() as f64;
    let bar_width = (band * 0.62).min(72.0);
    for (label_index, _) in spec.labels.iter().enumerate() {
        let total: f64 = spec
            .series
            .iter()
            .map(|series| series.values[label_index])
            .sum();
        let x = area.x + band * (label_index as f64 + 0.5) - bar_width / 2.0;
        let mut running = 0.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let share = series.values[label_index] / total * 100.0;
            if share <= 0.0 {
                continue;
            }
            let y1 = scale(running, 0.0, 100.0, area.bottom(), area.y);
            let y2 = scale(running + share, 0.0, 100.0, area.bottom(), area.y);
            let color = series_color(series, series_index, &spec.palette)?;
            svg.rect(
                x,
                y2.min(y1),
                bar_width,
                (y1 - y2).abs().max(1.0),
                &color,
                1.5,
            );
            running += share;
        }
    }
    vertical_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn population_pyramid(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "population pyramid")?;
    if spec.series.len() != 2 {
        return Err("population pyramid charts require exactly two series".into());
    }
    require_non_negative(spec, "population pyramid")?;
    let Some((_, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("population pyramid values must be finite numbers".into());
    };
    let max = max.max(f64::EPSILON);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    let label_width = (spec
        .labels
        .iter()
        .map(|label| label.len())
        .max()
        .unwrap_or(3) as f64
        * 6.5
        + 16.0)
        .clamp(48.0, 110.0);
    let center = area.x + area.width / 2.0;
    let half = (area.width - label_width) / 2.0;
    for tick in ticks(0.0, max, 4) {
        if tick <= 0.0 {
            continue;
        }
        let offset = half * tick / max;
        for side in [-1.0_f64, 1.0] {
            let x = center + side * offset;
            svg.line(x, area.y, x, area.bottom(), &theme.grid, 1.0);
            svg.text(
                x,
                area.bottom() + 16.0,
                &fmt_num(tick),
                10.0,
                &theme.muted,
                "middle",
            );
        }
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    svg.line(center, area.y, center, area.bottom(), &theme.axis, 1.2);
    let band = area.height / spec.labels.len() as f64;
    let bar_height = (band * 0.7).min(30.0);
    for (label_index, label) in spec.labels.iter().enumerate() {
        let center_y = area.y + band * (label_index as f64 + 0.5);
        svg.text(center, center_y + 4.0, label, 10.5, &theme.muted, "middle");
        for side in 0..2 {
            let series = &spec.series[side];
            let value = series.values[label_index];
            if value <= 0.0 {
                continue;
            }
            let length = half * value / max;
            let color = series_color(series, side, &spec.palette)?;
            let x = if side == 0 {
                center - label_width / 2.0 - length
            } else {
                center + label_width / 2.0
            };
            svg.rect(
                x,
                center_y - bar_height / 2.0,
                length.max(1.0),
                bar_height,
                &color,
                1.5,
            );
        }
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn marimekko(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "marimekko")?;
    require_non_negative(spec, "marimekko")?;
    let totals: Vec<f64> = (0..spec.labels.len())
        .map(|index| spec.series.iter().map(|series| series.values[index]).sum())
        .collect();
    if totals.iter().any(|total| *total <= 0.0) {
        return Err("marimekko charts require a positive total for every label".into());
    }
    let grand: f64 = totals.iter().sum();
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    svg.rect(area.x, area.y, area.width, area.height, &theme.grid, 0.0);
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    let mut column_x = area.x;
    for (label_index, label) in spec.labels.iter().enumerate() {
        let column_width = area.width * totals[label_index] / grand;
        let mut segment_y = area.bottom();
        for (series_index, series) in spec.series.iter().enumerate() {
            let share = series.values[label_index] / totals[label_index];
            if share <= 0.0 {
                continue;
            }
            let height = area.height * share;
            let color = series_color(series, series_index, &spec.palette)?;
            svg.stroked_rect(
                column_x,
                segment_y - height,
                column_width,
                height,
                &color,
                &theme.background,
            );
            segment_y -= height;
        }
        svg.text(
            column_x + column_width / 2.0,
            area.bottom() + 18.0,
            label,
            10.5,
            &theme.muted,
            "middle",
        );
        column_x += column_width;
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn horizon(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "horizon")?;
    require_non_negative(spec, "horizon")?;
    let Some((_, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("horizon values must be finite numbers".into());
    };
    let max = max.max(f64::EPSILON);
    const BANDS: usize = 3;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.x += 64.0;
    area.width = (area.width - 64.0).max(40.0);
    let row_height = area.height / spec.series.len() as f64;
    let x_at = |index: usize| {
        if spec.labels.len() == 1 {
            area.x + area.width / 2.0
        } else {
            area.x + area.width * index as f64 / (spec.labels.len() - 1) as f64
        }
    };
    let alphas = ["4d", "73", "cc"];
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let row_top = area.y + series_index as f64 * row_height;
        let baseline = row_top + row_height - 4.0;
        let band_height = (row_height - 8.0).max(6.0);
        svg.line(area.x, baseline, area.right(), baseline, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            row_top + row_height / 2.0 + 4.0,
            &series.name,
            10.5,
            &theme.muted,
            "end",
        );
        let normalized: Vec<f64> = series
            .values
            .iter()
            .map(|value| value / max * BANDS as f64)
            .collect();
        for (band, alpha) in alphas.iter().enumerate() {
            let band_floor = band as f64;
            let evaluate = |u: f64| (u - band_floor).clamp(0.0, 1.0);
            let mut samples: Vec<(f64, f64)> = Vec::new();
            for index in 0..normalized.len() {
                let u = normalized[index];
                if index > 0 {
                    let previous = normalized[index - 1];
                    for level in [band_floor, band_floor + 1.0] {
                        let low = previous.min(u);
                        let high = previous.max(u);
                        if level > low && level < high && (u - previous).abs() > f64::EPSILON {
                            let t = (level - previous) / (u - previous);
                            let x = x_at(index - 1) + t * (x_at(index) - x_at(index - 1));
                            samples.push((x, evaluate(level)));
                        }
                    }
                }
                samples.push((x_at(index), evaluate(u)));
            }
            samples.sort_by(|a, b| a.0.total_cmp(&b.0));
            samples.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);
            let coords: Vec<(f64, f64)> = samples
                .iter()
                .map(|(x, u)| (*x, baseline - u * band_height))
                .collect();
            if coords.len() < 2 {
                continue;
            }
            let mut d = polyline_path(&coords);
            let first_x = crate::svg::coord(coords[0].0);
            let last_x = crate::svg::coord(coords[coords.len() - 1].0);
            let base = crate::svg::coord(baseline);
            d.push_str(&format!(" L {last_x} {base} L {first_x} {base} Z"));
            svg.path(&d, &crate::svg::alpha_color(&color, alpha), None);
        }
    }
    vertical_labels(&mut svg, &theme, area, &spec.labels);
    Ok(finish(spec, svg))
}

pub fn bullet(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "bullet")?;
    if spec.series.len() != 2 {
        return Err(
            "bullet charts require exactly two series: the actual values and the target values"
                .into(),
        );
    }
    require_non_negative(spec, "bullet")?;
    let Some((_, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("bullet values must be finite numbers".into());
    };
    let max = max.max(f64::EPSILON);
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.x += 64.0;
    area.width = (area.width - 64.0).max(40.0);
    horizontal_grid(&mut svg, &theme, area, 0.0, max);
    let band = area.height / spec.labels.len() as f64;
    for (label_index, label) in spec.labels.iter().enumerate() {
        let center_y = area.y + band * (label_index as f64 + 0.5);
        svg.text(
            area.x - 9.0,
            center_y + 4.0,
            label,
            11.0,
            &theme.muted,
            "end",
        );
        let row_top = center_y - band * 0.38;
        let row_height = band * 0.76;
        for (shade, fraction) in [("33", 1.0), ("22", 0.75), ("11", 0.5)] {
            let width = area.width * fraction;
            svg.rect(
                area.x,
                row_top,
                width.max(1.0),
                row_height,
                &crate::svg::alpha_color(&theme.muted, shade),
                2.0,
            );
        }
        let actual = spec.series[0].values[label_index];
        let target = spec.series[1].values[label_index];
        let actual_x = area.x + area.width * actual / max;
        let target_x = area.x + area.width * target / max;
        let bar_height = row_height * 0.42;
        let color = series_color(&spec.series[0], 0, &spec.palette)?;
        svg.rect(
            area.x,
            center_y - bar_height / 2.0,
            (actual_x - area.x).max(1.0),
            bar_height,
            &color,
            1.5,
        );
        svg.line(
            target_x,
            center_y - row_height * 0.42,
            target_x,
            center_y + row_height * 0.42,
            &theme.foreground,
            3.0,
        );
        svg.text(
            actual_x.max(area.x + 30.0) + 6.0,
            center_y + 3.5,
            &fmt_num(actual),
            9.5,
            &theme.muted,
            "start",
        );
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn range_area(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "range area")?;
    if spec.series.len() != 2 {
        return Err(
            "range area charts require exactly two series: the lower and upper bounds".into(),
        );
    }
    let Some((min, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("range area values must be finite numbers".into());
    };
    let (min, max) = pad_range(min, max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    vertical_grid(&mut svg, &theme, area, min, max);
    let x_at = |index: usize| {
        if spec.labels.len() == 1 {
            area.x + area.width / 2.0
        } else {
            area.x + area.width * index as f64 / (spec.labels.len() - 1) as f64
        }
    };
    let y_at = |value: f64| scale(value, min, max, area.bottom(), area.y);
    let lower = &spec.series[0];
    let upper = &spec.series[1];
    let color = series_color(upper, 1, &spec.palette)?;
    let mut forward = String::new();
    let mut back: Vec<String> = Vec::new();
    for (index, _) in spec.labels.iter().enumerate() {
        let low = lower.values[index].min(upper.values[index]);
        let high = lower.values[index].max(upper.values[index]);
        let x = crate::svg::coord(x_at(index));
        if index == 0 {
            forward.push_str(&format!("M {x} {}", crate::svg::coord(y_at(high))));
        } else {
            forward.push_str(&format!(" L {x} {}", crate::svg::coord(y_at(high))));
        }
        back.push(format!("L {x} {}", crate::svg::coord(y_at(low))));
    }
    back.reverse();
    svg.path(
        &format!("{forward} {} Z", back.join(" ")),
        &crate::svg::alpha_color(&color, "44"),
        None,
    );
    for (series_index, series) in spec.series.iter().enumerate() {
        let stroke = series_color(series, series_index, &spec.palette)?;
        let coords: Vec<(f64, f64)> = series
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| (x_at(index), y_at(*value)))
            .collect();
        svg.path(&polyline_path(&coords), "none", Some((&stroke, 1.8)));
    }
    vertical_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn percent_area(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "percent area")?;
    require_non_negative(spec, "percent area")?;
    for (index, _) in spec.labels.iter().enumerate() {
        let total: f64 = spec.series.iter().map(|series| series.values[index]).sum();
        if total <= 0.0 {
            return Err("percent area charts require a positive total for every label".into());
        }
    }
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    for percent in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let y = scale(percent, 0.0, 100.0, area.bottom(), area.y);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &format!("{}%", crate::svg::fmt_num(percent)),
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
    let x_at = |index: usize| {
        if spec.labels.len() == 1 {
            area.x + area.width / 2.0
        } else {
            area.x + area.width * index as f64 / (spec.labels.len() - 1) as f64
        }
    };
    let y_at = |value: f64| scale(value, 0.0, 100.0, area.bottom(), area.y);
    let mut lower = vec![0.0_f64; spec.labels.len()];
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let upper: Vec<f64> = lower
            .iter()
            .enumerate()
            .map(|(index, base)| {
                let total: f64 = spec.series.iter().map(|s| s.values[index]).sum();
                base + series.values[index] / total * 100.0
            })
            .collect();
        let mut forward = String::new();
        let mut back: Vec<String> = Vec::new();
        for (index, _) in spec.labels.iter().enumerate() {
            let x = crate::svg::coord(x_at(index));
            if index == 0 {
                forward.push_str(&format!("M {x} {}", crate::svg::coord(y_at(upper[index]))));
            } else {
                forward.push_str(&format!(" L {x} {}", crate::svg::coord(y_at(upper[index]))));
            }
            back.push(format!("L {x} {}", crate::svg::coord(y_at(lower[index]))));
        }
        back.reverse();
        let d = format!("{forward} {} Z", back.join(" "));
        svg.path(
            &d,
            &crate::svg::alpha_color(&color, "99"),
            Some((&color, 1.6)),
        );
        lower = upper;
    }
    vertical_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn small_multiples(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "small multiples")?;
    let Some((min, max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("small multiples values must be finite numbers".into());
    };
    let (min, max) = include_zero(min, max);
    let (mut svg, theme) = begin(spec);
    let count = spec.series.len();
    let columns = (count as f64).sqrt().ceil() as usize;
    let rows = count.div_ceil(columns);
    let top = if spec.title.is_some() { 52.0 } else { 24.0 };
    let grid_x = 30.0;
    let grid_w = spec.width as f64 - grid_x - 24.0;
    let grid_h = spec.height as f64 - top - 40.0;
    let panel_w = grid_w / columns as f64;
    let panel_h = grid_h / rows as f64;
    let inset = 8.0;
    for (series_index, series) in spec.series.iter().enumerate() {
        let row = series_index / columns;
        let column = series_index % columns;
        let px = grid_x + column as f64 * panel_w + inset;
        let py = top + row as f64 * panel_h + inset + 10.0;
        let pw = panel_w - inset * 2.0;
        let ph = panel_h - inset * 2.0 - 10.0;
        let color = series_color(series, series_index, &spec.palette)?;
        svg.text(px, py - 3.0, &series.name, 10.5, &theme.muted, "start");
        svg.line(px, py + ph, px + pw, py + ph, &theme.grid, 1.0);
        let x_at = |index: usize| {
            if spec.labels.len() == 1 {
                px + pw / 2.0
            } else {
                px + pw * index as f64 / (spec.labels.len() - 1) as f64
            }
        };
        let y_at = |value: f64| scale(value, min, max, py + ph, py);
        let coords: Vec<(f64, f64)> = series
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| (x_at(index), y_at(*value)))
            .collect();
        if coords.len() >= 2 {
            let zero_y = y_at(0.0_f64.clamp(min, max));
            let mut fill = polyline_path(&coords);
            fill.push_str(&format!(
                " L {} {} L {} {} Z",
                crate::svg::coord(coords[coords.len() - 1].0),
                crate::svg::coord(zero_y),
                crate::svg::coord(coords[0].0),
                crate::svg::coord(zero_y)
            ));
            svg.path(&fill, &crate::svg::alpha_color(&color, "33"), None);
            svg.path(&polyline_path(&coords), "none", Some((&color, 1.8)));
        }
    }
    let label_step = if spec.labels.len() > 4 {
        (spec.labels.len() as f64 / 4.0).ceil() as usize
    } else {
        1
    };
    for (index, label) in spec.labels.iter().enumerate() {
        if index % label_step != 0 && index + 1 != spec.labels.len() {
            continue;
        }
        let x = grid_x + grid_w * index as f64 / (spec.labels.len() - 1).max(1) as f64;
        svg.text(
            x,
            spec.height as f64 - 18.0,
            label,
            10.0,
            &theme.muted,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}

fn require_two_series(spec: &ChartSpec, what: &str) -> Result<(), String> {
    if spec.series.len() != 2 {
        return Err(format!("{what} charts require exactly two series"));
    }
    Ok(())
}

pub fn percent_bar(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "percent bar")?;
    require_non_negative(spec, "percent bar")?;
    for index in 0..spec.labels.len() {
        let total: f64 = spec.series.iter().map(|series| series.values[index]).sum();
        if total <= 0.0 {
            return Err("percent bar charts require a positive total for every label".into());
        }
    }
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
    for percent in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let x = scale(percent, 0.0, 100.0, area.x, area.right());
        svg.line(x, area.y, x, area.bottom(), &theme.grid, 1.0);
        svg.text(
            x,
            area.bottom() + 16.0,
            &format!("{}%", crate::svg::fmt_num(percent)),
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
    let band = area.height / spec.labels.len() as f64;
    let bar_height = (band * 0.62).min(56.0);
    for label_index in 0..spec.labels.len() {
        let total: f64 = spec
            .series
            .iter()
            .map(|series| series.values[label_index])
            .sum();
        let y = area.y + band * (label_index as f64 + 0.5) - bar_height / 2.0;
        let mut running = 0.0;
        for (series_index, series) in spec.series.iter().enumerate() {
            let share = series.values[label_index] / total * 100.0;
            if share <= 0.0 {
                continue;
            }
            let x1 = scale(running, 0.0, 100.0, area.x, area.right());
            let x2 = scale(running + share, 0.0, 100.0, area.x, area.right());
            let color = series_color(series, series_index, &spec.palette)?;
            svg.rect(x1, y, x2 - x1, bar_height, &color, 1.5);
            running += share;
        }
    }
    horizontal_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

fn range_pairs(spec: &ChartSpec, what: &str) -> Result<(f64, f64), String> {
    validate_matrix(spec, what)?;
    require_two_series(spec, what)?;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for index in 0..spec.labels.len() {
        let low = spec.series[0].values[index].min(spec.series[1].values[index]);
        let high = spec.series[0].values[index].max(spec.series[1].values[index]);
        min = min.min(low);
        max = max.max(high);
    }
    Ok(include_zero(min, max))
}

pub fn range_column(spec: &ChartSpec) -> Result<String, String> {
    let (min, max) = range_pairs(spec, "range column")?;
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    vertical_grid(&mut svg, &theme, area, min, max);
    let band = area.width / spec.labels.len() as f64;
    let bar_width = (band * 0.45).min(48.0);
    for index in 0..spec.labels.len() {
        let low = spec.series[0].values[index].min(spec.series[1].values[index]);
        let high = spec.series[0].values[index].max(spec.series[1].values[index]);
        let x = area.x + band * (index as f64 + 0.5) - bar_width / 2.0;
        let y_low = scale(low, min, max, area.bottom(), area.y);
        let y_high = scale(high, min, max, area.bottom(), area.y);
        let color = series_color(&spec.series[1], 1, &spec.palette)?;
        svg.rect(x, y_high, bar_width, (y_low - y_high).max(1.0), &color, 2.0);
    }
    vertical_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn range_bar(spec: &ChartSpec) -> Result<String, String> {
    let (min, max) = range_pairs(spec, "range bar")?;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
    horizontal_grid(&mut svg, &theme, area, min, max);
    let band = area.height / spec.labels.len() as f64;
    let bar_height = (band * 0.45).min(40.0);
    for index in 0..spec.labels.len() {
        let low = spec.series[0].values[index].min(spec.series[1].values[index]);
        let high = spec.series[0].values[index].max(spec.series[1].values[index]);
        let y = area.y + band * (index as f64 + 0.5) - bar_height / 2.0;
        let x_low = scale(low, min, max, area.x, area.right());
        let x_high = scale(high, min, max, area.x, area.right());
        let color = series_color(&spec.series[1], 1, &spec.palette)?;
        svg.rect(x_low, y, (x_high - x_low).max(1.0), bar_height, &color, 2.0);
    }
    horizontal_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn difference_area(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "difference area")?;
    require_two_series(spec, "difference area")?;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for series in &spec.series {
        for value in &series.values {
            min = min.min(*value);
            max = max.max(*value);
        }
    }
    let (min, max) = include_zero(min, max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
    vertical_grid(&mut svg, &theme, area, min, max);
    let n = spec.labels.len();
    let xs: Vec<f64> = (0..n)
        .map(|index| {
            if n == 1 {
                area.x + area.width / 2.0
            } else {
                area.x + area.width * index as f64 / (n - 1) as f64
            }
        })
        .collect();
    let ys = |series_index: usize| -> Vec<f64> {
        (0..n)
            .map(|index| {
                scale(
                    spec.series[series_index].values[index],
                    min,
                    max,
                    area.bottom(),
                    area.y,
                )
            })
            .collect()
    };
    let first = ys(0);
    let second = ys(1);
    let positive = series_color(&spec.series[0], 0, &spec.palette)?;
    let negative = series_color(&spec.series[1], 1, &spec.palette)?;
    // piecewise segments split at crossings; fill colored by sign of the difference
    let mut knots: Vec<(f64, f64, f64)> = vec![(xs[0], first[0], second[0])];
    for index in 1..n {
        let diff_before = first[index - 1] - second[index - 1];
        let diff_after = first[index] - second[index];
        if diff_before * diff_after < 0.0 {
            let t = diff_before / (diff_before - diff_after);
            knots.push((
                xs[index - 1] + (xs[index] - xs[index - 1]) * t,
                first[index - 1] + (first[index] - first[index - 1]) * t,
                second[index - 1] + (second[index] - second[index - 1]) * t,
            ));
        }
        knots.push((xs[index], first[index], second[index]));
    }
    for window in knots.windows(2) {
        let (x1, f1, s1) = window[0];
        let (x2, f2, s2) = window[1];
        let color = if f1 + f2 <= s1 + s2 {
            &positive
        } else {
            &negative
        };
        let d = format!(
            "M{},{}L{},{}L{},{}L{},{}Z",
            crate::svg::coord(x1),
            crate::svg::coord(f1),
            crate::svg::coord(x2),
            crate::svg::coord(f2),
            crate::svg::coord(x2),
            crate::svg::coord(s2),
            crate::svg::coord(x1),
            crate::svg::coord(s1),
        );
        svg.path(&d, &alpha_fill(color), None);
    }
    svg.path(
        &polyline_path(
            &xs.iter()
                .copied()
                .zip(first.iter().copied())
                .collect::<Vec<_>>(),
        ),
        "none",
        Some((&positive, 1.8)),
    );
    svg.path(
        &polyline_path(
            &xs.iter()
                .copied()
                .zip(second.iter().copied())
                .collect::<Vec<_>>(),
        ),
        "none",
        Some((&negative, 1.8)),
    );
    for (index, label) in spec.labels.iter().enumerate() {
        if n <= 12 || index % 2 == 0 {
            svg.text(
                xs[index],
                area.bottom() + 16.0,
                label,
                11.0,
                &theme.muted,
                "middle",
            );
        }
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

fn alpha_fill(color: &str) -> String {
    crate::svg::alpha_color(color, "55")
}

pub fn bar_in_bar(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "bar in bar")?;
    require_two_series(spec, "bar in bar")?;
    require_non_negative(spec, "bar in bar")?;
    let (_, max) = matrix_extent(spec, false)?;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
    horizontal_grid(&mut svg, &theme, area, 0.0, max);
    let band = area.height / spec.labels.len() as f64;
    let outer_height = (band * 0.62).min(44.0);
    let inner_height = outer_height * 0.45;
    for index in 0..spec.labels.len() {
        let center = area.y + band * (index as f64 + 0.5);
        let outer = spec.series[0].values[index];
        let inner = spec.series[1].values[index];
        let outer_color = series_color(&spec.series[0], 0, &spec.palette)?;
        let inner_color = series_color(&spec.series[1], 1, &spec.palette)?;
        let outer_x = scale(outer, 0.0, max, area.x, area.right());
        let inner_x = scale(inner, 0.0, max, area.x, area.right());
        svg.rect(
            area.x,
            center - outer_height / 2.0,
            (outer_x - area.x).max(0.0),
            outer_height,
            &outer_color,
            2.0,
        );
        svg.rect(
            area.x,
            center - inner_height / 2.0,
            (inner_x - area.x).max(0.0),
            inner_height,
            &inner_color,
            2.0,
        );
    }
    horizontal_labels(&mut svg, &theme, area, &spec.labels);
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}

pub fn bump(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "bump")?;
    for series in &spec.series {
        if series.values.iter().any(|value| !value.is_finite()) {
            return Err("bump chart values must be finite numbers".into());
        }
    }
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, spec.show_legend);
    area.width = (area.width - 110.0).max(40.0);
    let ranks = spec.series.len();
    let n = spec.labels.len();
    let xs: Vec<f64> = (0..n)
        .map(|index| {
            if n == 1 {
                area.x + area.width / 2.0
            } else {
                area.x + area.width * index as f64 / (n - 1) as f64
            }
        })
        .collect();
    let y_for = |rank: usize| -> f64 {
        if ranks == 1 {
            area.y + area.height / 2.0
        } else {
            area.y + area.height * (rank - 1) as f64 / (ranks - 1) as f64
        }
    };
    for rank in 1..=ranks {
        let y = y_for(rank);
        svg.line(area.x, y, area.right(), y, &theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &format!("{rank}"),
            11.0,
            &theme.muted,
            "end",
        );
    }
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
    // rank per label: rank 1 = highest value
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let mut points: Vec<(f64, f64)> = Vec::new();
        for label_index in 0..n {
            let mut rank = 1usize;
            for (other_index, other) in spec.series.iter().enumerate() {
                let higher = other.values[label_index] > series.values[label_index];
                let tied_ahead = other.values[label_index] == series.values[label_index]
                    && other_index < series_index;
                if higher || tied_ahead {
                    rank += 1;
                }
            }
            points.push((xs[label_index], y_for(rank)));
        }
        svg.path(&polyline_path(&points), "none", Some((&color, 2.0)));
        for point in &points {
            svg.circle(point.0, point.1, 3.0, &color);
        }
        if let Some(last) = points.last() {
            svg.text(
                last.0 + 8.0,
                last.1 + 4.0,
                &series.name,
                11.0,
                &theme.muted,
                "start",
            );
        }
    }
    for (index, label) in spec.labels.iter().enumerate() {
        svg.text(
            xs[index],
            area.bottom() + 16.0,
            label,
            11.0,
            &theme.muted,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}

pub fn splom(spec: &ChartSpec) -> Result<String, String> {
    validate_matrix(spec, "splom")?;
    let dimensions = spec.labels.len();
    if dimensions < 2 {
        return Err("splom charts require at least two labels[] dimensions".into());
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 54.0 } else { 24.0 };
    let bottom = if spec.show_legend && !spec.series.is_empty() {
        46.0
    } else {
        24.0
    };
    let size = (spec.height as f64 - top - bottom).min(spec.width as f64 - 48.0);
    let origin_x = (spec.width as f64 - size) / 2.0;
    let origin_y = top;
    let cell = size / dimensions as f64;
    // per-dimension extents across all series
    let mut extents: Vec<(f64, f64)> = Vec::new();
    for dim in 0..dimensions {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for series in &spec.series {
            min = min.min(series.values[dim]);
            max = max.max(series.values[dim]);
        }
        let (min, max) = pad_range(min, max);
        extents.push((min, max));
    }
    for row in 0..dimensions {
        for column in 0..dimensions {
            let x = origin_x + cell * column as f64;
            let y = origin_y + cell * row as f64;
            svg.stroked_rect(
                x + 1.0,
                y + 1.0,
                cell - 2.0,
                cell - 2.0,
                "none",
                &theme.grid,
            );
            if row == column {
                svg.text(
                    x + cell / 2.0,
                    y + cell / 2.0 + 4.0,
                    &spec.labels[row],
                    11.0,
                    &theme.muted,
                    "middle",
                );
                continue;
            }
            let (x_min, x_max) = extents[column];
            let (y_min, y_max) = extents[row];
            for (series_index, series) in spec.series.iter().enumerate() {
                let color = series_color(series, series_index, &spec.palette)?;
                let px = scale(series.values[column], x_min, x_max, x + 4.0, x + cell - 4.0);
                let py = scale(series.values[row], y_min, y_max, y + cell - 4.0, y + 4.0);
                svg.circle(px, py, 2.2, &color);
            }
        }
    }
    legend(spec, &mut svg, &theme)?;
    Ok(finish(spec, svg))
}
