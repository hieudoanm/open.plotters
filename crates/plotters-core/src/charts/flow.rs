use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, draw_legend, extent, finish, include_zero, require_values, scale, ticks,
    validate_size,
};
use crate::svg::{color_or_default, coord, fmt_num};

pub fn waterfall(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "waterfall")?;
    let mut running = 0.0;
    let mut positions = Vec::with_capacity(spec.values.len());
    for value in &spec.values {
        let start = running;
        running += value.value;
        positions.push((start, running));
    }
    let Some((raw_min, raw_max)) = extent(
        positions
            .iter()
            .flat_map(|(start, end)| [*start, *end])
            .chain([0.0]),
    ) else {
        return Err("waterfall values must be finite numbers".into());
    };
    let (min, max) = include_zero(raw_min, raw_max);
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, spec.show_legend);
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
    let band = area.width / spec.values.len() as f64;
    let bar_width = (band * 0.68).min(72.0);
    let mut previous: Option<(f64, f64)> = None;
    for (index, value) in spec.values.iter().enumerate() {
        let (start, end) = positions[index];
        let x_center = area.x + band * (index as f64 + 0.5);
        let x = x_center - bar_width / 2.0;
        let y1 = scale(start, min, max, area.bottom(), area.y);
        let y2 = scale(end, min, max, area.bottom(), area.y);
        if let Some((previous_right, previous_y)) = previous {
            svg.dashed_line(previous_right, previous_y, x, y1, &theme.axis, 1.0, "3 3");
        }
        let color = match value.color.as_deref() {
            Some(color) => crate::svg::css_color(color)?,
            None if value.value >= 0.0 => "#16a34a".to_string(),
            None => "#dc2626".to_string(),
        };
        svg.rect(
            x,
            y1.min(y2),
            bar_width,
            (y1 - y2).abs().max(1.0),
            &color,
            2.0,
        );
        svg.text(
            x_center,
            y1.min(y2) - 5.0,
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
        previous = Some((x + bar_width, y2));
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
    if spec.show_legend {
        draw_legend(
            &mut svg,
            &theme,
            spec.width,
            spec.height,
            &[
                ("Increase".to_string(), "#16a34a".to_string()),
                ("Decrease".to_string(), "#dc2626".to_string()),
            ],
        );
    }
    Ok(finish(spec, svg))
}

pub fn funnel(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "funnel")?;
    if spec.values.len() < 2 {
        return Err("funnel charts require at least two stages".into());
    }
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("funnel charts do not support negative values".into());
    }
    let max_value = spec
        .values
        .iter()
        .map(|value| value.value)
        .fold(0.0_f64, f64::max);
    if max_value <= 0.0 {
        return Err("funnel charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let title_offset = if spec.title.is_some() { 30.0 } else { 0.0 };
    let top = 34.0 + title_offset;
    let bottom = spec.height as f64 - 28.0;
    let height = ((bottom - top) / spec.values.len() as f64).max(8.0);
    let cx = spec.width as f64 * 0.36;
    let max_width = spec.width as f64 * 0.52;
    for (index, value) in spec.values.iter().enumerate() {
        let y = top + index as f64 * height;
        let width = (value.value / max_value * max_width).max(2.0);
        let next_value = spec
            .values
            .get(index + 1)
            .map(|next| next.value)
            .unwrap_or(value.value * 0.72);
        let next_width = (next_value / max_value * max_width).max(2.0).min(width);
        let bottom_y = (y + height * 0.86).min(bottom);
        let d = format!(
            "M {} {} L {} {} L {} {} L {} {} Z",
            coord(cx - width / 2.0),
            coord(y),
            coord(cx + width / 2.0),
            coord(y),
            coord(cx + next_width / 2.0),
            coord(bottom_y),
            coord(cx - next_width / 2.0),
            coord(bottom_y)
        );
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.path(&d, &color, Some((&theme.background, 1.0)));
        if height >= 20.0 && width >= 34.0 {
            svg.bold_text(
                cx,
                y + height * 0.48,
                &value.label,
                11.0,
                "#ffffff",
                "middle",
            );
        }
        let detail_x = spec.width as f64 * 0.69;
        let percent = value.value / max_value * 100.0;
        svg.circle(detail_x, y + height * 0.38, 4.0, &color);
        svg.text(
            detail_x + 11.0,
            y + height * 0.42,
            &value.label,
            11.5,
            &theme.foreground,
            "start",
        );
        svg.text(
            spec.width as f64 - 24.0,
            y + height * 0.42,
            &format!("{} · {:.0}%", fmt_num(value.value), percent),
            11.0,
            &theme.muted,
            "end",
        );
    }
    Ok(finish(spec, svg))
}
