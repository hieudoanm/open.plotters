use crate::model::ChartSpec;
use crate::render::{begin, draw_legend, finish, require_series, series_color, validate_size};
use crate::svg::{PlotArea, alpha_color, coord};
use std::fmt::Write as _;

fn validate_streamgraph(spec: &ChartSpec) -> Result<(), String> {
    validate_size(spec)?;
    require_series(spec, "streamgraph")?;
    if spec.labels.len() < 2 {
        return Err("streamgraph charts require at least two labels".into());
    }
    for series in &spec.series {
        if series.values.len() != spec.labels.len() {
            return Err("streamgraph series values must match labels[] length".into());
        }
        if series.values.iter().any(|value| !value.is_finite()) {
            return Err("streamgraph chart values must be finite numbers".into());
        }
        if series.values.iter().any(|value| *value < 0.0) {
            return Err("streamgraph charts do not support negative values".into());
        }
    }
    let mut totals = vec![0.0; spec.labels.len()];
    for series in &spec.series {
        for (index, value) in series.values.iter().enumerate() {
            totals[index] += value;
        }
    }
    if totals.iter().any(|total| !total.is_finite()) {
        return Err("streamgraph series totals must remain finite".into());
    }
    if totals.iter().all(|total| *total <= 0.0) {
        return Err("streamgraph charts require at least one positive value".into());
    }
    Ok(())
}

fn stream_area(spec: &ChartSpec, legend: bool) -> PlotArea {
    let top = if spec.title.is_some() { 56.0 } else { 30.0 };
    let mut bottom = if legend { 70.0 } else { 46.0 };
    if spec.labels.len() > 7 {
        bottom += 16.0;
    }
    PlotArea {
        x: 34.0,
        y: top,
        width: (spec.width as f64 - 68.0).max(40.0),
        height: (spec.height as f64 - top - bottom).max(40.0),
    }
}

fn path_commands(points: &[(f64, f64)]) -> String {
    let mut output = String::new();
    if points.len() < 3 {
        for (x, y) in points.iter().skip(1) {
            let _ = write!(output, " L {} {}", coord(*x), coord(*y));
        }
        return output;
    }
    for index in 0..points.len() - 1 {
        let p0 = points[index.saturating_sub(1)];
        let p1 = points[index];
        let p2 = points[index + 1];
        let p3 = points[(index + 2).min(points.len() - 1)];
        let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
        let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
        let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
        let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
        let _ = write!(
            output,
            " C {} {} {} {} {} {}",
            coord(c1x),
            coord(c1y),
            coord(c2x),
            coord(c2y),
            coord(p2.0),
            coord(p2.1)
        );
    }
    output
}

fn layer_path(top: &[(f64, f64)], bottom: &[(f64, f64)]) -> String {
    let mut path = format!("M {} {}", coord(top[0].0), coord(top[0].1));
    path.push_str(&path_commands(top));
    let bottom_reverse: Vec<(f64, f64)> = bottom.iter().rev().copied().collect();
    path.push_str(&format!(
        " L {} {}",
        coord(bottom_reverse[0].0),
        coord(bottom_reverse[0].1)
    ));
    path.push_str(&path_commands(&bottom_reverse));
    path.push_str(" Z");
    path
}

pub fn streamgraph(spec: &ChartSpec) -> Result<String, String> {
    validate_streamgraph(spec)?;
    let legend = spec.show_legend && spec.series.len() > 1;
    let (mut svg, theme) = begin(spec);
    let area = stream_area(spec, legend);
    let label_count = spec.labels.len();
    let xs: Vec<f64> = (0..label_count)
        .map(|index| area.x + area.width * index as f64 / (label_count.saturating_sub(1)) as f64)
        .collect();
    let totals: Vec<f64> = (0..label_count)
        .map(|index| spec.series.iter().map(|series| series.values[index]).sum())
        .collect();
    let max_total = totals.iter().copied().fold(0.0_f64, f64::max);
    let center_y = area.y + area.height / 2.0;
    let max_height = area.height * 0.88;

    svg.dashed_line(
        area.x,
        center_y,
        area.right(),
        center_y,
        &theme.grid,
        0.9,
        "4 5",
    );

    let mut offsets = vec![0.0; label_count];
    for (series_index, series) in spec.series.iter().enumerate() {
        let mut top_points = Vec::with_capacity(label_count);
        let mut bottom_points = Vec::with_capacity(label_count);
        for (index, value) in series.values.iter().enumerate() {
            let before = offsets[index];
            let after = before + value;
            if !after.is_finite() {
                return Err("streamgraph series totals must remain finite".into());
            }
            offsets[index] = after;
            let total_height = totals[index] / max_total * max_height;
            let baseline = center_y - total_height / 2.0;
            let bottom_y = baseline + before / max_total * max_height;
            let top_y = baseline + after / max_total * max_height;
            top_points.push((xs[index], top_y));
            bottom_points.push((xs[index], bottom_y));
        }
        let color = series_color(series, series_index, &spec.palette)?;
        let fill = alpha_color(&color, "cc");
        svg.path(
            &layer_path(&top_points, &bottom_points),
            &fill,
            Some((&theme.background, 0.8)),
        );
    }

    for (index, label) in spec.labels.iter().enumerate() {
        if spec.labels.len() > 7 {
            svg.rotated_text(
                xs[index],
                area.bottom() + 18.0,
                label,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(
                xs[index],
                area.bottom() + 20.0,
                label,
                11.0,
                &theme.muted,
                "middle",
            );
        }
    }
    if let Some(label) = &spec.x_label {
        svg.text(
            area.x + area.width / 2.0,
            spec.height as f64 - if legend { 32.0 } else { 10.0 },
            label,
            12.0,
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
            .collect::<Result<_, _>>()?;
        draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}
