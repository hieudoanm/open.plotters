use crate::model::ChartSpec;
use crate::render::{
    begin, cartesian_area, extent, finish, include_zero, require_values, scale, ticks,
    validate_size,
};
use crate::svg::{color_or_default, fmt_num};

fn value_extent(spec: &ChartSpec) -> Result<(f64, f64), String> {
    let Some((min, max)) = extent(spec.values.iter().map(|value| value.value)) else {
        return Err("lollipop values must be finite numbers".into());
    };
    Ok(include_zero(min, max))
}

pub fn lollipop(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "lollipop")?;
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
    for (index, value) in spec.values.iter().enumerate() {
        let x = area.x + band * (index as f64 + 0.5);
        let y = scale(value.value, min, max, area.bottom(), area.y);
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.line(x, zero_y, x, y, &color, 2.6);
        svg.stroked_circle(x, y, 5.2, &color, &theme.background, 1.4);
        let label_y = if value.value >= 0.0 {
            y - 10.0
        } else {
            y + 16.0
        };
        svg.text(
            x,
            label_y,
            &fmt_num(value.value),
            10.5,
            &theme.muted,
            "middle",
        );
        if spec.values.len() > 7 {
            svg.rotated_text(
                x,
                area.bottom() + 16.0,
                &value.label,
                10.5,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(
                x,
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
