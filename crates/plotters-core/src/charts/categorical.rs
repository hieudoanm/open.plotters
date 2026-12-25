use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, extent, finish, include_zero, require_values, scale, ticks,
    validate_size,
};
use crate::svg::{color_at, fmt_num};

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
        svg.line(area.x, y, area.right(), y, theme.grid, 1.0);
        svg.text(
            area.x - 8.0,
            y + 4.0,
            &fmt_num(tick),
            11.0,
            theme.muted,
            "end",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), theme.axis, 1.2);
    let zero_y = scale(0.0_f64.clamp(min, max), min, max, area.bottom(), area.y);
    let band = area.width / spec.values.len() as f64;
    let bar_width = (band * 0.68).min(72.0);
    for (index, value) in spec.values.iter().enumerate() {
        let x_center = area.x + band * (index as f64 + 0.5);
        let y_value = scale(value.value, min, max, area.bottom(), area.y);
        let y = y_value.min(zero_y);
        let height = (zero_y - y_value).abs();
        let color = value
            .color
            .clone()
            .unwrap_or_else(|| color_at(index).to_string());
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
            theme.muted,
            "middle",
        );
        if spec.values.len() > 7 {
            svg.rotated_text(
                x_center,
                area.bottom() + 16.0,
                &value.label,
                10.5,
                theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(
                x_center,
                area.bottom() + 19.0,
                &value.label,
                11.0,
                theme.muted,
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
            theme.muted,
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
        svg.line(x, area.y, x, area.bottom(), theme.grid, 1.0);
        svg.text(
            x,
            area.bottom() + 18.0,
            &fmt_num(tick),
            11.0,
            theme.muted,
            "middle",
        );
    }
    svg.line(
        area.x,
        area.bottom(),
        area.right(),
        area.bottom(),
        theme.axis,
        1.2,
    );
    svg.line(area.x, area.y, area.x, area.bottom(), theme.axis, 1.2);
    let zero_x = scale(0.0_f64.clamp(min, max), min, max, area.x, area.right());
    let band = area.height / spec.values.len() as f64;
    let bar_height = (band * 0.66).min(42.0);
    for (index, value) in spec.values.iter().enumerate() {
        let y_center = area.y + band * (index as f64 + 0.5);
        let x_value = scale(value.value, min, max, area.x, area.right());
        let x = x_value.min(zero_x);
        let width = (zero_x - x_value).abs();
        let color = value
            .color
            .clone()
            .unwrap_or_else(|| color_at(index).to_string());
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
            theme.muted,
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
            theme.muted,
            anchor,
        );
    }
    if let Some(label) = &spec.x_label {
        svg.text(
            area.x + area.width / 2.0,
            spec.height as f64 - 20.0,
            label,
            12.0,
            theme.muted,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}
