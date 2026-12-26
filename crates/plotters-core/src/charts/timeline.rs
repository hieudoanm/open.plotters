use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, extent, finish, require_values, scale, ticks, validate_size,
};
use crate::svg::{alpha_color, color_at, color_or_default, fmt_num, palette_color};

pub fn gantt(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.intervals.is_empty() {
        return Err("gantt charts require intervals[]".into());
    }
    if spec
        .intervals
        .iter()
        .any(|interval| !interval.start.is_finite() || !interval.end.is_finite())
    {
        return Err("gantt interval start/end must be finite numbers".into());
    }
    if spec
        .intervals
        .iter()
        .any(|interval| interval.end < interval.start)
    {
        return Err("gantt interval end must not be before start".into());
    }
    if spec
        .intervals
        .iter()
        .any(|interval| interval.label.trim().is_empty())
    {
        return Err("gantt interval labels must not be empty".into());
    }
    let Some((min, max)) = extent(
        spec.intervals
            .iter()
            .flat_map(|interval| [interval.start, interval.end]),
    ) else {
        return Err("gantt intervals must be finite numbers".into());
    };
    let span = (max - min).max(f64::EPSILON);
    let min = min - span * 0.02;
    let max = max + span * 0.02;
    let mut groups: Vec<String> = Vec::new();
    for interval in &spec.intervals {
        if let Some(group) = &interval.group
            && !groups.contains(group)
        {
            groups.push(group.clone());
        }
    }
    let (mut svg, theme) = begin(spec);
    let area = cartesian_area(spec, false);
    let label_w = (spec
        .intervals
        .iter()
        .map(|interval| interval.label.len())
        .max()
        .unwrap_or(4) as f64
        * 6.5
        + 20.0)
        .clamp(70.0, 150.0);
    let x0 = area.x + label_w;
    let width = (area.width - label_w).max(60.0);
    for tick in ticks(min, max, 6) {
        let x = x0 + width * (tick - min) / (max - min);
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
        x0,
        area.bottom(),
        x0 + width,
        area.bottom(),
        &theme.axis,
        1.2,
    );
    let band = area.height / spec.intervals.len() as f64;
    let bar_height = (band * 0.55).min(24.0);
    for (index, interval) in spec.intervals.iter().enumerate() {
        let center_y = area.y + band * (index as f64 + 0.5);
        svg.text(
            x0 - 10.0,
            center_y + 4.0,
            &interval.label,
            11.0,
            &theme.muted,
            "end",
        );
        let color = match &interval.group {
            Some(group) => {
                let group_index = groups.iter().position(|name| name == group).unwrap_or(0);
                if spec.palette.is_empty() {
                    color_at(group_index).to_string()
                } else {
                    palette_color(&spec.palette, group_index)?
                }
            }
            None => {
                if spec.palette.is_empty() {
                    color_at(0).to_string()
                } else {
                    palette_color(&spec.palette, 0)?
                }
            }
        };
        let x1 = x0 + width * (interval.start - min) / (max - min);
        let x2 = x0 + width * (interval.end - min) / (max - min);
        svg.rect(
            x1,
            center_y - bar_height / 2.0,
            (x2 - x1).max(2.0),
            bar_height,
            &color,
            2.5,
        );
        if interval.end > interval.start && x2 - x1 > 52.0 {
            svg.text(
                x1 + 8.0,
                center_y + 3.5,
                &format!("{} – {}", fmt_num(interval.start), fmt_num(interval.end)),
                9.0,
                &theme.background,
                "start",
            );
        }
    }
    if !groups.is_empty() && spec.show_legend {
        let entries: Vec<(String, String)> = groups
            .iter()
            .enumerate()
            .map(|(index, group)| {
                let color = if spec.palette.is_empty() {
                    color_at(index).to_string()
                } else {
                    palette_color(&spec.palette, index)?
                };
                Ok((group.clone(), color))
            })
            .collect::<Result<_, String>>()?;
        crate::render::draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn candlestick(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.candles.is_empty() {
        return Err("candlestick charts require candles[]".into());
    }
    for candle in &spec.candles {
        if ![candle.open, candle.high, candle.low, candle.close]
            .iter()
            .all(|value| value.is_finite())
        {
            return Err("candlestick values must be finite numbers".into());
        }
        if candle.high < candle.low {
            return Err("candlestick high must not be below low".into());
        }
    }
    let Some((min, max)) = extent(
        spec.candles
            .iter()
            .flat_map(|candle| [candle.low, candle.high]),
    ) else {
        return Err("candlestick values must be finite numbers".into());
    };
    let span = (max - min).max(f64::EPSILON);
    let min = min - span * 0.05;
    let max = max + span * 0.05;
    let user_palette = !spec.palette.is_empty() && !spec.palette_from_theme;
    let up_color = if user_palette {
        palette_color(&spec.palette, 0)?
    } else {
        "#34d399".to_string()
    };
    let down_color = if user_palette && spec.palette.len() > 1 {
        palette_color(&spec.palette, 1)?
    } else {
        "#fb7185".to_string()
    };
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
    let band = area.width / spec.candles.len() as f64;
    let body_width = (band * 0.55).min(26.0);
    let y_at = |value: f64| scale(value, min, max, area.bottom(), area.y);
    for (index, candle) in spec.candles.iter().enumerate() {
        let center_x = area.x + band * (index as f64 + 0.5);
        let rising = candle.close >= candle.open;
        let color = if rising { &up_color } else { &down_color };
        svg.line(
            center_x,
            y_at(candle.high),
            center_x,
            y_at(candle.low),
            color,
            1.6,
        );
        let top = y_at(candle.open.max(candle.close));
        let bottom = y_at(candle.open.min(candle.close));
        let height = (bottom - top).max(1.5);
        let fill = if rising {
            alpha_color(color, "cc")
        } else {
            color.clone()
        };
        svg.stroked_rect(
            center_x - body_width / 2.0,
            top,
            body_width,
            height,
            &fill,
            color,
        );
        let label_every = (spec.candles.len() as f64 / 8.0).ceil() as usize;
        if index % label_every == 0 || index + 1 == spec.candles.len() {
            svg.text(
                center_x,
                area.bottom() + 18.0,
                &candle.label,
                10.0,
                &theme.muted,
                "middle",
            );
        }
    }
    Ok(finish(spec, svg))
}

pub fn ohlc(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.candles.is_empty() {
        return Err("ohlc charts require candles[]".into());
    }
    for candle in &spec.candles {
        if ![candle.open, candle.high, candle.low, candle.close]
            .iter()
            .all(|value| value.is_finite())
        {
            return Err("ohlc values must be finite numbers".into());
        }
        if candle.high < candle.low {
            return Err("ohlc high must not be below low".into());
        }
    }
    let Some((min, max)) = extent(
        spec.candles
            .iter()
            .flat_map(|candle| [candle.low, candle.high]),
    ) else {
        return Err("ohlc values must be finite numbers".into());
    };
    let span = (max - min).max(f64::EPSILON);
    let min = min - span * 0.05;
    let max = max + span * 0.05;
    let user_palette = !spec.palette.is_empty() && !spec.palette_from_theme;
    let up_color = if user_palette {
        palette_color(&spec.palette, 0)?
    } else {
        "#34d399".to_string()
    };
    let down_color = if user_palette && spec.palette.len() > 1 {
        palette_color(&spec.palette, 1)?
    } else {
        "#fb7185".to_string()
    };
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
    let band = area.width / spec.candles.len() as f64;
    let tick_width = (band * 0.28).min(12.0);
    let y_at = |value: f64| scale(value, min, max, area.bottom(), area.y);
    for (index, candle) in spec.candles.iter().enumerate() {
        let center_x = area.x + band * (index as f64 + 0.5);
        let rising = candle.close >= candle.open;
        let color = if rising { &up_color } else { &down_color };
        // Vertical high-low bar with open tick left and close tick right.
        svg.line(
            center_x,
            y_at(candle.high),
            center_x,
            y_at(candle.low),
            color,
            1.8,
        );
        svg.line(
            center_x - tick_width,
            y_at(candle.open),
            center_x,
            y_at(candle.open),
            color,
            2.2,
        );
        svg.line(
            center_x,
            y_at(candle.close),
            center_x + tick_width,
            y_at(candle.close),
            color,
            2.2,
        );
        if index % (spec.candles.len() / 6).max(1) == 0 {
            svg.text(
                center_x,
                area.bottom() + 18.0,
                &candle.label,
                10.0,
                &theme.muted,
                "middle",
            );
        }
    }
    Ok(finish(spec, svg))
}

pub fn timeline(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "timeline")?;
    if spec.values.len() < 2 {
        return Err("timeline charts require at least two events".into());
    }
    if spec.values.iter().any(|value| !value.value.is_finite()) {
        return Err("timeline event positions must be finite numbers".into());
    }
    let Some((min, max)) = extent(spec.values.iter().map(|value| value.value)) else {
        return Err("timeline event positions must be finite numbers".into());
    };
    if (max - min).abs() < f64::EPSILON {
        return Err("timeline events must not all share one position".into());
    }
    let (mut svg, theme) = begin(spec);
    let mid_y = spec.height as f64 / 2.0 + if spec.title.is_some() { 14.0 } else { 0.0 };
    let left = 56.0f64;
    let right = spec.width as f64 - 40.0;
    // Axis with ticks.
    svg.line(left, mid_y, right, mid_y, &theme.axis, 1.6);
    for tick in ticks(min, max, 5) {
        let x = scale(tick, min, max, left, right);
        svg.line(x, mid_y - 4.0, x, mid_y + 4.0, &theme.axis, 1.2);
        svg.text(
            x,
            mid_y + 18.0,
            &fmt_num(tick),
            10.0,
            &theme.muted,
            "middle",
        );
    }
    // Events alternate above and below the axis.
    let mut events: Vec<&crate::model::CategoryValue> = spec.values.iter().collect();
    events.sort_by(|a, b| a.value.total_cmp(&b.value));
    for (index, event) in events.iter().enumerate() {
        let x = scale(event.value, min, max, left, right);
        let above = index % 2 == 0;
        let stem = 34.0 + (index % 3) as f64 * 16.0;
        let end_y = if above { mid_y - stem } else { mid_y + stem };
        let color = color_or_default(event.color.as_deref(), index, &spec.palette)?;
        svg.line(x, mid_y, x, end_y, &color, 1.4);
        svg.stroked_circle(x, mid_y, 4.0, &color, &theme.background, 1.4);
        let label_y = if above { end_y - 6.0 } else { end_y + 12.0 };
        svg.text(
            x,
            label_y,
            &format!("{} ({})", event.label, fmt_num(event.value)),
            10.0,
            &theme.foreground,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}
