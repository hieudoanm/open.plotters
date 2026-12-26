use crate::model::ChartSpec;
use crate::render::{begin, extent, finish, scale, validate_size};
use crate::svg::{fmt_num, hex_color, mix_color};

pub fn heatmap(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let Some(data) = &spec.heatmap else {
        return Err("heatmap charts require a heatmap object".into());
    };
    if data.rows.is_empty() {
        return Err("heatmap.rows must not be empty".into());
    }
    let columns = if data.columns.is_empty() {
        (0..data.rows[0].values.len())
            .map(|index| (index + 1).to_string())
            .collect::<Vec<_>>()
    } else {
        data.columns.clone()
    };
    if columns.is_empty() {
        return Err("heatmap rows must contain values".into());
    }
    if data
        .rows
        .iter()
        .any(|row| row.values.len() != columns.len())
    {
        return Err("every heatmap row must have the same length as heatmap.columns".into());
    }
    if data
        .rows
        .iter()
        .flat_map(|row| row.values.iter())
        .any(|value| !value.is_finite())
    {
        return Err("heatmap values must be finite numbers".into());
    }
    let Some((min, max)) = extent(data.rows.iter().flat_map(|row| row.values.iter().copied()))
    else {
        return Err("heatmap values must be finite numbers".into());
    };
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 58.0 } else { 34.0 };
    let left = (data
        .rows
        .iter()
        .map(|row| row.label.len())
        .max()
        .unwrap_or(4) as f64
        * 6.5
        + 34.0)
        .clamp(70.0, 150.0);
    let bottom = if columns.len() > 8 { 58.0 } else { 42.0 };
    let width = spec.width as f64 - left - 34.0;
    let height = spec.height as f64 - top - bottom;
    let cell_w = width / columns.len() as f64;
    let cell_h = height / data.rows.len() as f64;
    let low = data
        .min_color
        .as_deref()
        .map(hex_color)
        .transpose()?
        .unwrap_or_else(|| {
            if spec.theme == crate::model::ThemeName::Dark {
                "#1d2939".to_string()
            } else {
                "#f2f4f7".to_string()
            }
        });
    let high = data
        .max_color
        .as_deref()
        .map(hex_color)
        .transpose()?
        .unwrap_or_else(|| "#2563eb".to_string());
    for (row_index, row) in data.rows.iter().enumerate() {
        let y = top + row_index as f64 * cell_h;
        svg.text(
            left - 9.0,
            y + cell_h / 2.0 + 4.0,
            &row.label,
            11.0,
            &theme.muted,
            "end",
        );
        for (column_index, value) in row.values.iter().enumerate() {
            let normalized = if (max - min).abs() < f64::EPSILON {
                0.5
            } else {
                scale(*value, min, max, 0.0, 1.0)
            };
            let fill = mix_color(&low, &high, normalized);
            let x = left + column_index as f64 * cell_w;
            svg.rect(x + 1.0, y + 1.0, cell_w - 2.0, cell_h - 2.0, &fill, 3.0);
            if cell_w > 38.0 && cell_h > 22.0 {
                svg.text(
                    x + cell_w / 2.0,
                    y + cell_h / 2.0 + 4.0,
                    &fmt_num(*value),
                    10.0,
                    &theme.foreground,
                    "middle",
                );
            }
        }
    }
    for (index, label) in columns.iter().enumerate() {
        let x = left + (index as f64 + 0.5) * cell_w;
        if columns.len() > 8 {
            svg.rotated_text(
                x,
                top + height + 14.0,
                label,
                10.0,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(x, top + height + 18.0, label, 10.5, &theme.muted, "middle");
        }
    }
    let gradient_w = 110.0;
    let gradient_x = spec.width as f64 - gradient_w - 30.0;
    let gradient_y = spec.height as f64 - 16.0;
    for step in 0..20 {
        let color = mix_color(&low, &high, step as f64 / 19.0);
        svg.rect(
            gradient_x + step as f64 * gradient_w / 20.0,
            gradient_y - 7.0,
            gradient_w / 20.0 + 0.5,
            7.0,
            &color,
            0.0,
        );
    }
    svg.text(
        gradient_x,
        gradient_y - 11.0,
        &fmt_num(min),
        9.5,
        &theme.muted,
        "start",
    );
    svg.text(
        gradient_x + gradient_w,
        gradient_y - 11.0,
        &fmt_num(max),
        9.5,
        &theme.muted,
        "end",
    );
    Ok(finish(spec, svg))
}

pub fn matrix_bubble(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let Some(data) = &spec.heatmap else {
        return Err("matrix bubble charts require a heatmap object".into());
    };
    if data.rows.is_empty() {
        return Err("heatmap.rows must not be empty".into());
    }
    let columns = if data.columns.is_empty() {
        (0..data.rows[0].values.len())
            .map(|index| (index + 1).to_string())
            .collect::<Vec<_>>()
    } else {
        data.columns.clone()
    };
    if columns.is_empty() {
        return Err("matrix bubble rows must contain values".into());
    }
    if data
        .rows
        .iter()
        .any(|row| row.values.len() != columns.len())
    {
        return Err("every matrix bubble row must have the same length as heatmap.columns".into());
    }
    if data
        .rows
        .iter()
        .flat_map(|row| row.values.iter())
        .any(|value| !value.is_finite())
    {
        return Err("matrix bubble values must be finite numbers".into());
    }
    let Some((min, max)) = extent(data.rows.iter().flat_map(|row| row.values.iter().copied()))
    else {
        return Err("matrix bubble values must be finite numbers".into());
    };
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 58.0 } else { 34.0 };
    let left = (data
        .rows
        .iter()
        .map(|row| row.label.len())
        .max()
        .unwrap_or(4) as f64
        * 6.5
        + 34.0)
        .clamp(70.0, 150.0);
    let bottom = if columns.len() > 8 { 58.0 } else { 42.0 };
    let width = spec.width as f64 - left - 34.0;
    let height = spec.height as f64 - top - bottom;
    let cell_w = width / columns.len() as f64;
    let cell_h = height / data.rows.len() as f64;
    let low = data
        .min_color
        .as_deref()
        .map(hex_color)
        .transpose()?
        .unwrap_or_else(|| {
            if spec.theme == crate::model::ThemeName::Dark {
                "#1d2939".to_string()
            } else {
                "#f2f4f7".to_string()
            }
        });
    let high = data
        .max_color
        .as_deref()
        .map(hex_color)
        .transpose()?
        .unwrap_or_else(|| "#2563eb".to_string());
    let max_radius = cell_w.min(cell_h) / 2.0 - 2.0;
    for (row_index, row) in data.rows.iter().enumerate() {
        let y = top + row_index as f64 * cell_h;
        svg.text(
            left - 9.0,
            y + cell_h / 2.0 + 4.0,
            &row.label,
            11.0,
            &theme.muted,
            "end",
        );
        svg.line(left, y, left + width, y, &theme.grid, 0.6);
        for (column_index, value) in row.values.iter().enumerate() {
            let normalized = if (max - min).abs() < f64::EPSILON {
                0.5
            } else {
                scale(*value, min, max, 0.0, 1.0)
            };
            let fill = mix_color(&low, &high, normalized);
            let x = left + (column_index as f64 + 0.5) * cell_w;
            let radius = (0.12 + normalized.sqrt() * 0.88) * max_radius;
            svg.circle(x, y + cell_h / 2.0, radius.max(1.2), &fill);
        }
    }
    svg.line(
        left,
        top + height,
        left + width,
        top + height,
        &theme.axis,
        1.2,
    );
    for (index, label) in columns.iter().enumerate() {
        let x = left + (index as f64 + 0.5) * cell_w;
        if columns.len() > 8 {
            svg.rotated_text(
                x,
                top + height + 14.0,
                label,
                10.0,
                &theme.muted,
                "end",
                -35.0,
            );
        } else {
            svg.text(x, top + height + 18.0, label, 10.5, &theme.muted, "middle");
        }
    }
    let gradient_w = 110.0;
    let gradient_x = spec.width as f64 - gradient_w - 30.0;
    let gradient_y = spec.height as f64 - 16.0;
    for step in 0..20 {
        let color = mix_color(&low, &high, step as f64 / 19.0);
        svg.rect(
            gradient_x + step as f64 * gradient_w / 20.0,
            gradient_y - 7.0,
            gradient_w / 20.0 + 0.5,
            7.0,
            &color,
            0.0,
        );
    }
    svg.text(
        gradient_x,
        gradient_y - 11.0,
        &fmt_num(min),
        9.5,
        &theme.muted,
        "start",
    );
    svg.text(
        gradient_x + gradient_w,
        gradient_y - 11.0,
        &fmt_num(max),
        9.5,
        &theme.muted,
        "end",
    );
    Ok(finish(spec, svg))
}

pub fn chord(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let Some(data) = &spec.heatmap else {
        return Err("chord charts require a heatmap object".into());
    };
    let n = data.rows.len();
    if n < 2 {
        return Err("chord charts require at least two heatmap rows".into());
    }
    if data.rows.iter().any(|row| row.values.len() != n) {
        return Err("chord charts require a square heatmap matrix".into());
    }
    if data
        .rows
        .iter()
        .flat_map(|row| row.values.iter())
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err("chord values must be non-negative finite numbers".into());
    }
    let names: Vec<String> = data.rows.iter().map(|row| row.label.clone()).collect();
    let mut flows: Vec<(usize, usize, f64)> = Vec::new();
    for a in 0..n {
        for b in (a + 1)..n {
            let value = data.rows[a].values[b] + data.rows[b].values[a];
            if value > 0.0 {
                flows.push((a, b, value));
            }
        }
    }
    if flows.is_empty() {
        return Err("chord charts require at least one positive flow".into());
    }
    let mut totals = vec![0.0; n];
    for (a, b, value) in &flows {
        totals[*a] += value;
        totals[*b] += value;
    }
    let grand: f64 = totals.iter().sum();
    let (mut svg, theme) = begin(spec);
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + 8.0;
    let radius = (spec.width as f64).min(spec.height as f64) / 2.0 - 56.0;
    let inner = radius - 14.0;
    let gap = 0.02_f64;
    let usable = std::f64::consts::TAU - gap * n as f64;
    let mut arcs: Vec<(f64, f64)> = vec![(0.0, 0.0); n];
    let mut angle = -std::f64::consts::FRAC_PI_2;
    for (entity, total) in totals.iter().enumerate() {
        let span = usable * total / grand;
        arcs[entity] = (angle, angle + span);
        angle += span + gap;
    }
    use crate::svg::{alpha_color, coord, polar, sector_path};
    let colors: Vec<String> = (0..n)
        .map(|index| crate::svg::color_at(index).to_string())
        .collect();
    for entity in 0..n {
        let (start, end) = arcs[entity];
        if end > start {
            svg.path(
                &sector_path(cx, cy, inner, radius, start, end),
                &colors[entity],
                None,
            );
        }
    }
    // subarc spans per flow endpoint, allocated in partner order within each entity arc
    type PairSpans = ((f64, f64), (f64, f64));
    let mut spans: std::collections::HashMap<(usize, usize), PairSpans> =
        std::collections::HashMap::new();
    let mut cursors: Vec<f64> = arcs.iter().map(|arc| arc.0).collect();
    for (a, b, value) in &flows {
        for entity in [*a, *b] {
            let (start, end) = arcs[entity];
            let subspan = (end - start) * value / totals[entity];
            let entry = spans.entry((*a, *b)).or_insert(((0.0, 0.0), (0.0, 0.0)));
            let slot = if entity == *a {
                &mut entry.0
            } else {
                &mut entry.1
            };
            *slot = (cursors[entity], cursors[entity] + subspan);
            cursors[entity] += subspan;
        }
    }
    for (a, b, _) in &flows {
        let Some((sa, sb)) = spans.get(&(*a, *b)) else {
            continue;
        };
        let point = |radians: f64| polar(cx, cy, inner, radians.to_degrees());
        let (a0, a1) = (point(sa.0), point(sa.1));
        let (b0, b1) = (point(sb.0), point(sb.1));
        let large_a = usize::from(sa.1 - sa.0 > std::f64::consts::PI);
        let large_b = usize::from(sb.1 - sb.0 > std::f64::consts::PI);
        let r = coord(inner);
        let d = format!(
            "M{},{}A{},{} 0 {} 1 {},{}Q{},{} {},{}A{},{} 0 {} 1 {},{}Q{},{} {},{}Z",
            coord(a0.0),
            coord(a0.1),
            r,
            r,
            large_a,
            coord(a1.0),
            coord(a1.1),
            coord(cx),
            coord(cy),
            coord(b0.0),
            coord(b0.1),
            r,
            r,
            large_b,
            coord(b1.0),
            coord(b1.1),
            coord(cx),
            coord(cy),
            coord(a0.0),
            coord(a0.1),
        );
        svg.path(&d, &alpha_color(&colors[*a], "88"), None);
    }
    for entity in 0..n {
        let (start, end) = arcs[entity];
        if end <= start {
            continue;
        }
        let mid = (start + end) / 2.0;
        let degrees = mid.to_degrees();
        let (x, y) = polar(cx, cy, radius + 14.0, degrees);
        let cosine = mid.cos();
        let anchor = if cosine < -0.01 {
            "end"
        } else if cosine > 0.01 {
            "start"
        } else {
            "middle"
        };
        svg.text(x, y + 4.0, &names[entity], 11.0, &theme.muted, anchor);
    }
    Ok(finish(spec, svg))
}
