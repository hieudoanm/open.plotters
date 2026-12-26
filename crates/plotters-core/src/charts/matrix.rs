use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, draw_legend, extent, finish, include_zero, require_series, scale,
    series_color, ticks, validate_size,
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
