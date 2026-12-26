use crate::model::ChartSpec;
use crate::render::{
    begin, draw_legend, extent, finish, polyline_path, require_series, series_color, validate_size,
};
use crate::svg::{fmt_num, polar};

pub fn radar(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "radar")?;
    if spec.labels.len() < 3 {
        return Err("radar charts require at least three labels".into());
    }
    if spec
        .series
        .iter()
        .any(|series| series.values.len() != spec.labels.len())
    {
        return Err("every radar series must contain one value per label".into());
    }
    if spec
        .series
        .iter()
        .flat_map(|series| series.values.iter())
        .any(|value| !value.is_finite())
    {
        return Err("radar values must be finite numbers".into());
    }
    let Some((_, raw_max)) = extent(
        spec.series
            .iter()
            .flat_map(|series| series.values.iter().copied()),
    ) else {
        return Err("radar values must be finite numbers".into());
    };
    let max = raw_max.max(0.0);
    if max <= 0.0 {
        return Err("radar charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let legend = spec.show_legend && spec.series.len() > 1;
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 14.0 } else { 0.0 };
    let radius =
        (spec.width.min(spec.height) as f64 * 0.31).max(35.0) - if legend { 8.0 } else { 0.0 };
    let axes = spec.labels.len();
    let angle_at = |index: usize| -90.0 + index as f64 * 360.0 / axes as f64;
    for ring in 1..=4 {
        let ring_radius = radius * ring as f64 / 4.0;
        let points: Vec<(f64, f64)> = (0..axes)
            .map(|index| polar(cx, cy, ring_radius, angle_at(index)))
            .collect();
        let mut path = polyline_path(&points);
        path.push_str(" Z");
        svg.path(&path, "none", Some((&theme.grid, 1.0)));
    }
    for (index, label) in spec.labels.iter().enumerate() {
        let angle = angle_at(index);
        let (x2, y2) = polar(cx, cy, radius, angle);
        svg.line(cx, cy, x2, y2, &theme.grid, 1.0);
        let (lx, ly) = polar(cx, cy, radius + 18.0, angle);
        let anchor = if lx < cx - 4.0 {
            "end"
        } else if lx > cx + 4.0 {
            "start"
        } else {
            "middle"
        };
        svg.text(lx, ly + 4.0, label, 11.0, &theme.muted, anchor);
    }
    for (series_index, series) in spec.series.iter().enumerate() {
        let color = series_color(series, series_index, &spec.palette)?;
        let points: Vec<(f64, f64)> = series
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let scaled = value.max(0.0) / max * radius;
                polar(cx, cy, scaled, angle_at(index))
            })
            .collect();
        let mut path = polyline_path(&points);
        path.push_str(" Z");
        svg.path(
            &path,
            &crate::svg::alpha_color(&color, "2e"),
            Some((&color, 2.0)),
        );
        for (x, y) in points {
            svg.circle(x, y, 3.0, &color);
        }
    }
    svg.text(
        cx,
        cy + radius + 30.0,
        &format!("max {}", fmt_num(max)),
        10.5,
        &theme.muted,
        "middle",
    );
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
