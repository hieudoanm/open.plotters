use crate::model::ChartSpec;
use crate::render::{
    cartesian_area, draw_legend, draw_numeric_axes, extent, finish, finite_points, include_zero,
    pad_range, polyline_path, require_series, scale, series_color, validate_size,
};
use crate::svg::coord;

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
