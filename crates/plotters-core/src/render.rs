use crate::model::{ChartSpec, ThemeName};
use crate::svg::{PlotArea, Svg, Theme, coord, fmt_num};

pub fn theme_for(spec: &ChartSpec) -> Theme {
    let mut theme = match spec.theme {
        ThemeName::Light => Theme::light(),
        ThemeName::Dark => Theme::dark(),
    };
    if let Some(colors) = &spec.colors {
        apply_color(colors.background.as_deref(), &mut theme.background);
        apply_color(colors.foreground.as_deref(), &mut theme.foreground);
        apply_color(colors.muted.as_deref(), &mut theme.muted);
        apply_color(colors.grid.as_deref(), &mut theme.grid);
        apply_color(colors.axis.as_deref(), &mut theme.axis);
        apply_color(colors.panel.as_deref(), &mut theme.panel);
    }
    theme
}

fn apply_color(color: Option<&str>, target: &mut String) {
    if let Some(value) = color.and_then(|value| crate::svg::css_color(value).ok()) {
        *target = value;
    }
}

pub fn begin(spec: &ChartSpec) -> (Svg, Theme) {
    let theme = theme_for(spec);
    let mut svg = Svg::default();
    svg.rect(
        0.0,
        0.0,
        spec.width as f64,
        spec.height as f64,
        &theme.background,
        0.0,
    );
    if let Some(title) = &spec.title {
        svg.bold_text(
            spec.width as f64 / 2.0,
            30.0,
            title,
            18.0,
            &theme.foreground,
            "middle",
        );
    }
    (svg, theme)
}

pub fn finish(spec: &ChartSpec, svg: Svg) -> String {
    let body = crate::animation::animate(spec, &svg.body);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"{}\">{}</svg>",
        spec.width,
        spec.height,
        spec.width,
        spec.height,
        crate::svg::escape(spec.title.as_deref().unwrap_or(spec.kind.as_str())),
        body
    )
}

pub fn cartesian_area(spec: &ChartSpec, legend: bool) -> PlotArea {
    let top = if spec.title.is_some() { 54.0 } else { 26.0 };
    let left = if spec.y_label.is_some() { 76.0 } else { 58.0 };
    let mut bottom = if spec.x_label.is_some() { 66.0 } else { 48.0 };
    if legend {
        bottom += 26.0;
    }
    PlotArea {
        x: left,
        y: top,
        width: (spec.width as f64 - left - 28.0).max(40.0),
        height: (spec.height as f64 - top - bottom).max(40.0),
    }
}

pub fn extent(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut seen = false;
    for value in values.filter(|v| v.is_finite()) {
        min = min.min(value);
        max = max.max(value);
        seen = true;
    }
    seen.then_some((min, max))
}

pub fn pad_range(min: f64, max: f64) -> (f64, f64) {
    if (max - min).abs() < f64::EPSILON {
        let pad = if min.abs() < 1.0 {
            1.0
        } else {
            min.abs() * 0.1
        };
        let padded = (min - pad, max + pad);
        if padded.0.is_finite() && padded.1.is_finite() {
            return padded;
        }
        return (min, max);
    }
    let midpoint = min / 2.0 + max / 2.0;
    let padded_half_span = (max / 2.0 - min / 2.0) * 1.1;
    let padded = (midpoint - padded_half_span, midpoint + padded_half_span);
    if padded.0.is_finite() && padded.1.is_finite() {
        padded
    } else {
        (min, max)
    }
}

pub fn include_zero(min: f64, max: f64) -> (f64, f64) {
    if min > 0.0 {
        (0.0, max)
    } else if max < 0.0 {
        (min, 0.0)
    } else {
        (min, max)
    }
}

pub fn ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    if count < 2 || !min.is_finite() || !max.is_finite() {
        return vec![min, max];
    }
    let (min, max) = pad_range(min, max);
    let span = (max - min).abs();
    if !span.is_finite() || span < f64::EPSILON {
        return vec![min, max];
    }
    let rough = span / (count.saturating_sub(1)).max(1) as f64;
    let magnitude = 10_f64.powf(rough.log10().floor());
    let normalized = rough / magnitude;
    let step = if normalized <= 1.0 {
        magnitude
    } else if normalized <= 2.0 {
        2.0 * magnitude
    } else if normalized <= 5.0 {
        5.0 * magnitude
    } else {
        10.0 * magnitude
    };
    let start = (min / step).ceil() * step;
    let mut out = Vec::new();
    let mut value = start;
    for _ in 0..100 {
        if value > max + step * 0.001 {
            break;
        }
        if value >= min - step * 0.001 {
            out.push(if value.abs() < step * 1e-9 {
                0.0
            } else {
                value
            });
        }
        value += step;
    }
    if out.len() < 2 { vec![min, max] } else { out }
}

pub fn scale(value: f64, min: f64, max: f64, start: f64, end: f64) -> f64 {
    let half_span = max / 2.0 - min / 2.0;
    if (max - min).abs() < f64::EPSILON || half_span.abs() < f64::EPSILON {
        return (start + end) / 2.0;
    }
    let midpoint = min / 2.0 + max / 2.0;
    let normalized = (value - midpoint) / half_span * 0.5 + 0.5;
    start + normalized * (end - start)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_numeric_axes(
    svg: &mut Svg,
    theme: &Theme,
    area: PlotArea,
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    spec: &ChartSpec,
) {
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
    for tick in ticks(x_min, x_max, 6) {
        let x = scale(tick, x_min, x_max, area.x, area.right());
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
    svg.line(area.x, area.y, area.x, area.bottom(), &theme.axis, 1.2);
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
}

pub fn draw_legend(
    svg: &mut Svg,
    theme: &Theme,
    width: u32,
    height: u32,
    entries: &[(String, String)],
) {
    if entries.is_empty() {
        return;
    }
    let y = height as f64 - 14.0;
    let estimated: f64 = entries
        .iter()
        .map(|(label, _)| 24.0 + label.len() as f64 * 6.4)
        .sum();
    let mut x = ((width as f64 - estimated) / 2.0).max(12.0);
    for (label, color) in entries.iter().take(8) {
        svg.circle(x + 5.0, y - 4.0, 4.0, color);
        svg.text(x + 13.0, y, label, 11.0, &theme.muted, "start");
        x += 24.0 + label.len() as f64 * 6.4;
    }
}

pub fn polyline_path(points: &[(f64, f64)]) -> String {
    let mut d = String::new();
    for (index, (x, y)) in points.iter().enumerate() {
        if index == 0 {
            d.push_str(&format!("M {} {}", coord(*x), coord(*y)));
        } else {
            d.push_str(&format!(" L {} {}", coord(*x), coord(*y)));
        }
    }
    d
}

pub fn series_color(
    series: &crate::model::Series,
    index: usize,
    palette: &[String],
) -> Result<String, String> {
    crate::svg::color_or_default(series.color.as_deref(), index, palette)
}

pub fn finite_points(series: &crate::model::Series) -> Vec<crate::model::Point> {
    series
        .points
        .iter()
        .copied()
        .filter(|p| p.x.is_finite() && p.y.is_finite())
        .collect()
}

pub fn validate_size(spec: &ChartSpec) -> Result<(), String> {
    if spec.width < 160 || spec.height < 120 {
        return Err("width must be at least 160 and height at least 120".into());
    }
    if spec.width > 4096 || spec.height > 4096 {
        return Err("width and height must not exceed 4096".into());
    }
    Ok(())
}

pub fn require_series(spec: &ChartSpec, what: &str) -> Result<(), String> {
    if spec.series.is_empty() {
        Err(format!("{} charts require at least one series", what))
    } else {
        Ok(())
    }
}

pub fn require_values(spec: &ChartSpec, what: &str) -> Result<(), String> {
    if spec.values.is_empty() {
        return Err(format!("{} charts require values[]", what));
    }
    if spec.values.iter().any(|value| !value.value.is_finite()) {
        return Err(format!("{} chart values must be finite numbers", what));
    }
    Ok(())
}
