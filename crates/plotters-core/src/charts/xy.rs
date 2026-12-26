use crate::model::ChartSpec;
use crate::render::{
    cartesian_area, draw_legend, draw_numeric_axes, extent, finish, finite_points, include_zero,
    pad_range, polyline_path, require_series, scale, series_color, validate_size,
};
use crate::svg::{coord, fmt_num};

fn xy_ranges(spec: &ChartSpec) -> Result<(f64, f64, f64, f64), String> {
    let x_extent = extent(
        spec.series
            .iter()
            .flat_map(|series| finite_points(series).into_iter().map(|point| point.x)),
    );
    let y_extent = extent(
        spec.series
            .iter()
            .flat_map(|series| finite_points(series).into_iter().map(|point| point.y)),
    );
    let Some((x_min, x_max)) = x_extent else {
        return Err("xy charts require finite point x values".into());
    };
    let Some((y_min, y_max)) = y_extent else {
        return Err("xy charts require finite point y values".into());
    };
    let (x_min, x_max) = pad_range(x_min, x_max);
    let (y_min, y_max) = pad_range(y_min, y_max);
    Ok((x_min, x_max, y_min, y_max))
}

fn validate_xy_points(spec: &ChartSpec, validate_point_sizes: bool) -> Result<(), String> {
    if spec
        .series
        .iter()
        .flat_map(|series| series.points.iter())
        .any(|point| !point.x.is_finite() || !point.y.is_finite())
    {
        return Err("xy chart points must have finite x and y values".into());
    }
    if validate_point_sizes
        && spec
            .series
            .iter()
            .flat_map(|series| series.points.iter())
            .filter_map(|point| point.size)
            .any(|size| !size.is_finite() || size < 0.0)
    {
        return Err("bubble point sizes must be finite non-negative numbers".into());
    }
    Ok(())
}

fn legend_entries(spec: &ChartSpec) -> Result<Vec<(String, String)>, String> {
    spec.series
        .iter()
        .enumerate()
        .map(|(index, series)| {
            series_color(series, index, &spec.palette).map(|color| (series.name.clone(), color))
        })
        .collect()
}

pub fn line(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "line")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).len() < 2)
    {
        return Err("line charts require at least two points per series".into());
    }
    let (x_min, x_max, y_min, y_max) = xy_ranges(spec)?;
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        let mut points = finite_points(series);
        points.sort_by(|a, b| a.x.total_cmp(&b.x));
        let coords: Vec<(f64, f64)> = points
            .iter()
            .map(|point| {
                (
                    scale(point.x, x_min, x_max, area.x, area.right()),
                    scale(point.y, y_min, y_max, area.bottom(), area.y),
                )
            })
            .collect();
        svg.path(&polyline_path(&coords), "none", Some((&color, 2.4)));
        for (x, y) in coords {
            svg.stroked_circle(x, y, 3.2, &theme.background, &color, 1.8);
        }
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}

pub fn area_chart(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "area")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).len() < 2)
    {
        return Err("area charts require at least two points per series".into());
    }
    let (x_min, x_max, mut y_min, mut y_max) = xy_ranges(spec)?;
    (y_min, y_max) = include_zero(y_min, y_max);
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    let zero_y = scale(
        0.0_f64.clamp(y_min, y_max),
        y_min,
        y_max,
        area.bottom(),
        area.y,
    );
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        let mut points = finite_points(series);
        points.sort_by(|a, b| a.x.total_cmp(&b.x));
        let coords: Vec<(f64, f64)> = points
            .iter()
            .map(|point| {
                (
                    scale(point.x, x_min, x_max, area.x, area.right()),
                    scale(point.y, y_min, y_max, area.bottom(), area.y),
                )
            })
            .collect();
        if let (Some((first_x, _)), Some((last_x, _))) = (coords.first(), coords.last()) {
            let mut fill = polyline_path(&coords);
            fill.push_str(&format!(
                " L {} {} L {} {} Z",
                coord(*last_x),
                coord(zero_y),
                coord(*first_x),
                coord(zero_y)
            ));
            svg.path(&fill, &crate::svg::alpha_color(&color, "33"), None);
        }
        svg.path(&polyline_path(&coords), "none", Some((&color, 2.4)));
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}

pub fn scatter(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "scatter")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).is_empty())
    {
        return Err("scatter charts require at least one point per series".into());
    }
    let (x_min, x_max, y_min, y_max) = xy_ranges(spec)?;
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        for point in finite_points(series) {
            let x = scale(point.x, x_min, x_max, area.x, area.right());
            let y = scale(point.y, y_min, y_max, area.bottom(), area.y);
            svg.stroked_circle(x, y, 4.2, &color, &theme.background, 1.2);
        }
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}

pub fn bubble(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "bubble")?;
    validate_xy_points(spec, true)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).is_empty())
    {
        return Err("bubble charts require at least one point per series".into());
    }
    let (x_min, x_max, y_min, y_max) = xy_ranges(spec)?;
    let size_extent = extent(spec.series.iter().flat_map(|series| {
        finite_points(series)
            .into_iter()
            .filter_map(|point| point.size)
            .filter(|size| size.is_finite() && *size > 0.0)
    }))
    .unwrap_or((1.0, 1.0));
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        for point in finite_points(series) {
            let x = scale(point.x, x_min, x_max, area.x, area.right());
            let y = scale(point.y, y_min, y_max, area.bottom(), area.y);
            let size = point.size.unwrap_or(1.0).max(0.0);
            let normalized = if (size_extent.1 - size_extent.0).abs() < f64::EPSILON {
                0.5
            } else {
                (size - size_extent.0) / (size_extent.1 - size_extent.0)
            };
            let radius = 4.0 + normalized.sqrt() * 15.0;
            svg.stroked_circle(
                x,
                y,
                radius,
                &crate::svg::alpha_color(&color, "88"),
                &color,
                1.4,
            );
        }
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}

fn step_path(points: &[(f64, f64)]) -> String {
    let mut d = String::new();
    for (index, (x, y)) in points.iter().enumerate() {
        if index == 0 {
            d.push_str(&format!("M {} {}", coord(*x), coord(*y)));
        } else {
            let previous = points[index - 1];
            d.push_str(&format!(
                " L {} {} L {} {}",
                coord(*x),
                coord(previous.1),
                coord(*x),
                coord(*y)
            ));
        }
    }
    d
}

pub fn step_line(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "step line")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).len() < 2)
    {
        return Err("step line charts require at least two points per series".into());
    }
    let (x_min, x_max, y_min, y_max) = xy_ranges(spec)?;
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        let mut points = finite_points(series);
        points.sort_by(|a, b| a.x.total_cmp(&b.x));
        let coords: Vec<(f64, f64)> = points
            .iter()
            .map(|point| {
                (
                    scale(point.x, x_min, x_max, area.x, area.right()),
                    scale(point.y, y_min, y_max, area.bottom(), area.y),
                )
            })
            .collect();
        svg.path(&step_path(&coords), "none", Some((&color, 2.4)));
        for (x, y) in coords {
            svg.stroked_circle(x, y, 3.2, &theme.background, &color, 1.8);
        }
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}

pub fn stem(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "stem")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).is_empty())
    {
        return Err("stem charts require at least one point per series".into());
    }
    let (x_min, x_max, mut y_min, mut y_max) = xy_ranges(spec)?;
    (y_min, y_max) = include_zero(y_min, y_max);
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    let zero_y = scale(
        0.0_f64.clamp(y_min, y_max),
        y_min,
        y_max,
        area.bottom(),
        area.y,
    );
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        for point in finite_points(series) {
            let x = scale(point.x, x_min, x_max, area.x, area.right());
            let y = scale(point.y, y_min, y_max, area.bottom(), area.y);
            svg.line(x, zero_y, x, y, &color, 1.6);
            svg.circle(x, y, 3.2, &color);
        }
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}

pub fn hexbin(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "hexbin")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .all(|series| finite_points(series).is_empty())
    {
        return Err("hexbin charts require at least one point".into());
    }
    let (x_min, x_max, y_min, y_max) = xy_ranges(spec)?;
    let points: Vec<(f64, f64)> = spec
        .series
        .iter()
        .flat_map(|series| finite_points(series).into_iter())
        .map(|point| {
            (
                scale(point.x, x_min, x_max, 0.0, 1.0),
                scale(point.y, y_min, y_max, 0.0, 1.0),
            )
        })
        .collect();
    const COLS: usize = 18;
    let hex_w = 1.0 / COLS as f64;
    let hex_h = hex_w * 1.1;
    let mut bins: std::collections::BTreeMap<(i64, i64), usize> = std::collections::BTreeMap::new();
    for (nx, ny) in &points {
        let row = (ny / hex_h).floor() as i64;
        let offset = if row % 2 == 0 { 0.0 } else { hex_w / 2.0 };
        let column = ((nx - offset) / hex_w).floor() as i64;
        *bins.entry((column, row)).or_insert(0) += 1;
    }
    let max_count = *bins.values().max().unwrap_or(&1) as f64;
    let (mut svg, theme) = crate::render::begin(spec);
    let area = cartesian_area(spec, false);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    let accent = crate::svg::palette_color(&spec.palette, 0)
        .unwrap_or_else(|_| crate::svg::color_at(0).to_string());
    let low = crate::svg::mix_color(&theme.background, &accent, 0.18);
    let plot_w = area.right() - area.x;
    let plot_h = area.bottom() - area.y;
    let radius = plot_w / COLS as f64 * 0.55;
    for ((column, row), count) in &bins {
        let offset = if row % 2 == 0 { 0.0 } else { hex_w / 2.0 };
        let cx = area.x + (*column as f64 * hex_w + offset + hex_w / 2.0) * plot_w;
        let cy = area.bottom() - (*row as f64 * hex_h + hex_h / 2.0) * plot_h;
        if cx < area.x - radius
            || cx > area.right() + radius
            || cy < area.y - radius
            || cy > area.bottom() + radius
        {
            continue;
        }
        let fill = crate::svg::mix_color(&low, &accent, (*count as f64 / max_count).powf(0.65));
        let mut vertices = Vec::with_capacity(6);
        for corner in 0..6 {
            let angle = (60.0 * corner as f64 + 30.0).to_radians();
            vertices.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
        }
        let mut d = polyline_path(&vertices);
        d.push_str(" Z");
        svg.path(&d, &fill, None);
    }
    let gradient_y = spec.height as f64 - 12.0;
    let gradient_x = spec.width as f64 - 140.0;
    for step in 0..16 {
        let color = crate::svg::mix_color(&low, &accent, (step as f64 / 15.0).powf(0.65));
        svg.rect(
            gradient_x + step as f64 * 6.0,
            gradient_y - 7.0,
            6.5,
            7.0,
            &color,
            0.0,
        );
    }
    svg.text(
        gradient_x,
        gradient_y - 11.0,
        "1",
        9.5,
        &theme.muted,
        "start",
    );
    svg.text(
        gradient_x + 96.0,
        gradient_y - 11.0,
        &fmt_num(max_count),
        9.5,
        &theme.muted,
        "end",
    );
    Ok(finish(spec, svg))
}

pub fn connected_scatter(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "connected scatter")?;
    validate_xy_points(spec, false)?;
    if spec
        .series
        .iter()
        .any(|series| finite_points(series).len() < 2)
    {
        return Err("connected scatter charts require at least two points per series".into());
    }
    let (x_min, x_max, y_min, y_max) = xy_ranges(spec)?;
    let (mut svg, theme) = crate::render::begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let area = cartesian_area(spec, legend);
    draw_numeric_axes(&mut svg, &theme, area, x_min, x_max, y_min, y_max, spec);
    for (index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, index, &spec.palette)?;
        let coords: Vec<(f64, f64)> = finite_points(series)
            .iter()
            .map(|point| {
                (
                    scale(point.x, x_min, x_max, area.x, area.right()),
                    scale(point.y, y_min, y_max, area.bottom(), area.y),
                )
            })
            .collect();
        svg.path(
            &polyline_path(&coords),
            "none",
            Some((&crate::svg::alpha_color(&color, "99"), 1.6)),
        );
        for (x, y) in coords {
            svg.stroked_circle(x, y, 3.6, &color, &theme.background, 1.4);
        }
    }
    if legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &legend_entries(spec)?,
        );
    }
    Ok(finish(spec, svg))
}
