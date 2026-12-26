use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, extent, finish, include_zero, require_values, scale, ticks,
    validate_size,
};
use crate::svg::{color_or_default, fmt_num};

fn value_extent(spec: &ChartSpec) -> Result<(f64, f64), String> {
    let Some((min, max)) = extent(spec.values.iter().map(|value| value.value)) else {
        return Err("categorical values must be finite numbers".into());
    };
    Ok(include_zero(min, max))
}

pub fn column(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "column")?;
    let (min, max) = value_extent(spec)?;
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
    let zero_y = scale(0.0_f64.clamp(min, max), min, max, area.bottom(), area.y);
    let band = area.width / spec.values.len() as f64;
    let bar_width = (band * 0.68).min(72.0);
    for (index, value) in spec.values.iter().enumerate() {
        let x_center = area.x + band * (index as f64 + 0.5);
        let y_value = scale(value.value, min, max, area.bottom(), area.y);
        let y = y_value.min(zero_y);
        let height = (zero_y - y_value).abs();
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.rect(
            x_center - bar_width / 2.0,
            y,
            bar_width,
            height.max(1.0),
            &color,
            3.0,
        );
        svg.text(
            x_center,
            y - 5.0,
            &fmt_num(value.value),
            10.5,
            &theme.muted,
            "middle",
        );
        if spec.values.len() > 7 {
            svg.rotated_text(
                x_center,
                area.bottom() + 16.0,
                &value.label,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(
                x_center,
                area.bottom() + 19.0,
                &value.label,
                11.0,
                &theme.muted,
                "middle",
            );
        }
    }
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
    Ok(finish(spec, svg))
}

pub fn bar(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "bar")?;
    let (min, max) = value_extent(spec)?;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, false);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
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
    let zero_x = scale(0.0_f64.clamp(min, max), min, max, area.x, area.right());
    let band = area.height / spec.values.len() as f64;
    let bar_height = (band * 0.66).min(42.0);
    for (index, value) in spec.values.iter().enumerate() {
        let y_center = area.y + band * (index as f64 + 0.5);
        let x_value = scale(value.value, min, max, area.x, area.right());
        let x = x_value.min(zero_x);
        let width = (zero_x - x_value).abs();
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.rect(
            x,
            y_center - bar_height / 2.0,
            width.max(1.0),
            bar_height,
            &color,
            3.0,
        );
        svg.text(
            area.x - 9.0,
            y_center + 4.0,
            &value.label,
            11.0,
            &theme.muted,
            "end",
        );
        let label_x = if value.value >= 0.0 {
            x_value + 6.0
        } else {
            x_value - 6.0
        };
        let anchor = if value.value >= 0.0 { "start" } else { "end" };
        svg.text(
            label_x,
            y_center + 4.0,
            &fmt_num(value.value),
            10.5,
            &theme.muted,
            anchor,
        );
    }
    if let Some(label) = &spec.x_label {
        svg.text(
            area.x + area.width / 2.0,
            spec.height as f64 - 20.0,
            label,
            12.0,
            &theme.muted,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}

pub fn dot_plot(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "dot plot")?;
    let (min, max) = value_extent(spec)?;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, false);
    area.x += 54.0;
    area.width = (area.width - 54.0).max(40.0);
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
    let zero_x = scale(0.0_f64.clamp(min, max), min, max, area.x, area.right());
    let band = area.height / spec.values.len() as f64;
    for (index, value) in spec.values.iter().enumerate() {
        let y_center = area.y + band * (index as f64 + 0.5);
        let x_value = scale(value.value, min, max, area.x, area.right());
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.line(zero_x, y_center, x_value, y_center, &color, 1.4);
        svg.circle(x_value, y_center, (band * 0.22).clamp(4.0, 9.0), &color);
        svg.text(
            x_value,
            y_center - band * 0.22 - 6.0,
            &fmt_num(value.value),
            10.5,
            &theme.muted,
            "middle",
        );
        svg.text(
            area.x - 9.0,
            y_center + 4.0,
            &value.label,
            11.0,
            &theme.muted,
            "end",
        );
    }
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
    Ok(finish(spec, svg))
}

pub fn pareto(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "pareto")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("pareto charts require non-negative values".into());
    }
    let mut ranked: Vec<(usize, &crate::model::CategoryValue)> =
        spec.values.iter().enumerate().collect();
    ranked.sort_by(|a, b| b.1.value.total_cmp(&a.1.value));
    let total: f64 = spec.values.iter().map(|value| value.value).sum();
    if total <= 0.0 {
        return Err("pareto charts require at least one positive value".into());
    }
    let max = ranked[0].1.value;
    let (mut svg, theme) = begin(spec);
    let mut area = cartesian_area(spec, false);
    area.width = (area.width - 46.0).max(40.0);
    let (y_min, y_max) = include_zero(0.0, max);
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
    for percent in [0.0, 50.0, 100.0] {
        let y = scale(percent, 0.0, 100.0, area.bottom(), area.y);
        svg.text(
            area.right() + 8.0,
            y + 4.0,
            &format!("{}%", fmt_num(percent)),
            10.5,
            &theme.muted,
            "start",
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
    svg.line(
        area.right(),
        area.y,
        area.right(),
        area.bottom(),
        &theme.axis,
        1.2,
    );
    let band = area.width / ranked.len() as f64;
    let bar_width = (band * 0.72).min(72.0);
    let mut cumulative = 0.0;
    let mut line_points: Vec<(f64, f64)> = Vec::new();
    for (position, (original_index, value)) in ranked.iter().enumerate() {
        let x_center = area.x + band * (position as f64 + 0.5);
        let y_value = scale(value.value, y_min, y_max, area.bottom(), area.y);
        let color = color_or_default(value.color.as_deref(), *original_index, &spec.palette)?;
        svg.rect(
            x_center - bar_width / 2.0,
            y_value,
            bar_width,
            (area.bottom() - y_value).max(1.0),
            &color,
            3.0,
        );
        cumulative += value.value / total * 100.0;
        line_points.push((
            x_center,
            scale(cumulative, 0.0, 100.0, area.bottom(), area.y),
        ));
        if ranked.len() > 7 {
            svg.rotated_text(
                x_center,
                area.bottom() + 16.0,
                &value.label,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(
                x_center,
                area.bottom() + 19.0,
                &value.label,
                11.0,
                &theme.muted,
                "middle",
            );
        }
    }
    let line_color = crate::svg::palette_color(&spec.palette, 1)?;
    svg.path(
        &crate::render::polyline_path(&line_points),
        "none",
        Some((&line_color, 2.2)),
    );
    for (x, y) in line_points {
        svg.stroked_circle(x, y, 3.0, &theme.background, &line_color, 1.6);
    }
    Ok(finish(spec, svg))
}
