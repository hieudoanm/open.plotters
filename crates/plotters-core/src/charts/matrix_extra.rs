//! Matrix-style additions: correlogram, adjacency matrix, parallel sets and
//! calendar heatmap.

use crate::model::ChartSpec;
use crate::render::{begin, finish, require_series, validate_size};
use crate::svg::{alpha_color, color_or_default, coord, fmt_num};

pub fn correlogram(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_series(spec, "correlogram")?;
    if spec.series.len() < 2 {
        return Err("correlograms require at least two series".into());
    }
    let length = spec.series[0].values.len();
    if length < 3 {
        return Err("correlogram series need at least three observations".into());
    }
    if spec
        .series
        .iter()
        .any(|series| series.values.len() != length)
    {
        return Err("correlogram series must share the same observation count".into());
    }
    if spec
        .series
        .iter()
        .flat_map(|series| series.values.iter())
        .any(|value| !value.is_finite())
    {
        return Err("correlogram values must be finite numbers".into());
    }
    let pearson = |a: &[f64], b: &[f64]| {
        let mean_a = a.iter().sum::<f64>() / a.len() as f64;
        let mean_b = b.iter().sum::<f64>() / b.len() as f64;
        let mut numerator = 0.0;
        let mut var_a = 0.0;
        let mut var_b = 0.0;
        for index in 0..a.len() {
            let da = a[index] - mean_a;
            let db = b[index] - mean_b;
            numerator += da * db;
            var_a += da * da;
            var_b += db * db;
        }
        if var_a <= f64::EPSILON || var_b <= f64::EPSILON {
            0.0
        } else {
            (numerator / (var_a.sqrt() * var_b.sqrt())).clamp(-1.0, 1.0)
        }
    };
    let (mut svg, theme) = begin(spec);
    let size = spec.series.len();
    let top = if spec.title.is_some() { 66.0 } else { 36.0 };
    let left = 96.0f64;
    let bottom = spec.height as f64 - 30.0;
    let cell = ((bottom - top) / size as f64).min((spec.width as f64 - left - 30.0) / size as f64);
    let positive_color = crate::svg::palette_color(&spec.palette, 0)?;
    let negative_color =
        crate::svg::palette_color(&spec.palette, 3).unwrap_or_else(|_| "#dc2626".into());
    for row in 0..size {
        for col in 0..size {
            let correlation = pearson(&spec.series[row].values, &spec.series[col].values);
            let x = left + col as f64 * cell;
            let y = top + row as f64 * cell;
            let base = if correlation >= 0.0 {
                &positive_color
            } else {
                &negative_color
            };
            let intensity = (correlation.abs() * 200.0 + 55.0).round() as u32;
            let alpha = format!("{intensity:02x}");
            svg.rect(
                x + 1.0,
                y + 1.0,
                cell - 2.0,
                cell - 2.0,
                &alpha_color(base, &alpha),
                2.0,
            );
            if row != col {
                svg.text(
                    x + cell / 2.0,
                    y + cell / 2.0 + 4.0,
                    &format!("{correlation:.2}"),
                    (cell * 0.22).clamp(8.0, 13.0),
                    &theme.foreground,
                    "middle",
                );
            }
        }
    }
    for (index, series) in spec.series.iter().enumerate() {
        let name = &series.name;
        svg.text(
            left - 8.0,
            top + index as f64 * cell + cell / 2.0 + 4.0,
            name,
            10.5,
            &theme.muted,
            "end",
        );
        svg.raw(&format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"10.5\" fill=\"{}\" text-anchor=\"middle\" transform=\"rotate(-45 {} {})\">{}</text>",
            coord(left + index as f64 * cell + cell / 2.0),
            coord(top - 10.0),
            theme.muted,
            coord(left + index as f64 * cell + cell / 2.0),
            coord(top - 10.0),
            crate::svg::escape(name)
        ));
    }
    Ok(finish(spec, svg))
}

pub fn adjacency_matrix(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.links.is_empty() {
        return Err("adjacency matrix charts require links".into());
    }
    if spec.links.iter().any(|link| link.value <= 0.0) {
        return Err("adjacency matrix link values must be positive".into());
    }
    let mut nodes: Vec<String> = Vec::new();
    for link in &spec.links {
        for node in [&link.source, &link.target] {
            if !nodes.contains(node) {
                nodes.push(node.clone());
            }
        }
    }
    if nodes.len() > 24 {
        return Err("adjacency matrix charts support at most 24 nodes".into());
    }
    let max_value = spec
        .links
        .iter()
        .map(|link| link.value)
        .fold(0.0_f64, f64::max);
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 96.0 } else { 66.0 };
    let left = 110.0f64;
    let bottom = spec.height as f64 - 24.0;
    let size = nodes.len();
    let cell = ((bottom - top) / size as f64).min((spec.width as f64 - left - 24.0) / size as f64);
    let color = crate::svg::palette_color(&spec.palette, 0)?;
    for link in &spec.links {
        let row = nodes.iter().position(|node| node == &link.source).unwrap();
        let col = nodes.iter().position(|node| node == &link.target).unwrap();
        let alpha = format!(
            "{:02x}",
            (60.0 + link.value / max_value * 195.0).round() as u32
        );
        for (r, c) in [(row, col), (col, row)] {
            svg.rect(
                left + c as f64 * cell + 0.5,
                top + r as f64 * cell + 0.5,
                cell - 1.0,
                cell - 1.0,
                &alpha_color(&color, &alpha),
                1.0,
            );
        }
    }
    // Grid lines.
    for index in 0..=size {
        let x = left + index as f64 * cell;
        let y = top + index as f64 * cell;
        svg.line(x, top, x, top + size as f64 * cell, &theme.grid, 0.6);
        svg.line(left, y, left + size as f64 * cell, y, &theme.grid, 0.6);
    }
    for (index, node) in nodes.iter().enumerate() {
        svg.text(
            left - 6.0,
            top + index as f64 * cell + cell / 2.0 + 3.5,
            node,
            9.5,
            &theme.muted,
            "end",
        );
        svg.raw(&format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"9.5\" fill=\"{}\" text-anchor=\"end\" transform=\"rotate(-45 {} {})\">{}</text>",
            coord(left + index as f64 * cell + cell / 2.0 + 3.0),
            coord(top - 6.0),
            theme.muted,
            coord(left + index as f64 * cell + cell / 2.0 + 3.0),
            coord(top - 6.0),
            crate::svg::escape(&nodes[index])
        ));
    }
    Ok(finish(spec, svg))
}

pub fn parallel_sets(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.links.is_empty() {
        return Err("parallel sets charts require links".into());
    }
    if spec.links.iter().any(|link| link.value <= 0.0) {
        return Err("parallel sets link values must be positive".into());
    }
    // Two categorical axes — source categories left, target categories right —
    // with curved ribbons sized by co-occurrence.
    let mut sources: Vec<String> = Vec::new();
    let mut targets: Vec<String> = Vec::new();
    for link in &spec.links {
        if !sources.contains(&link.source) {
            sources.push(link.source.clone());
        }
        if !targets.contains(&link.target) {
            targets.push(link.target.clone());
        }
    }
    let total: f64 = spec.links.iter().map(|link| link.value).sum();
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 64.0 } else { 34.0 };
    let bottom = spec.height as f64 - 44.0;
    let height = bottom - top;
    let left_x = spec.width as f64 * 0.22;
    let right_x = spec.width as f64 * 0.78;
    // Offsets within each axis.
    let mut source_offsets: Vec<(String, f64, f64)> = Vec::new();
    let mut cursor = 0.0;
    for source in &sources {
        let share: f64 = spec
            .links
            .iter()
            .filter(|link| &link.source == source)
            .map(|link| link.value)
            .sum();
        let length = share / total * height;
        source_offsets.push((source.clone(), cursor, length));
        cursor += length;
    }
    let mut target_offsets: Vec<(String, f64, f64)> = Vec::new();
    let mut cursor = 0.0;
    for target in &targets {
        let share: f64 = spec
            .links
            .iter()
            .filter(|link| &link.target == target)
            .map(|link| link.value)
            .sum();
        let length = share / total * height;
        target_offsets.push((target.clone(), cursor, length));
        cursor += length;
    }
    // Ribbons in link order with per-category running cursors.
    let mut source_cursor: Vec<f64> = source_offsets.iter().map(|(_, o, _)| *o).collect();
    let mut target_cursor: Vec<f64> = target_offsets.iter().map(|(_, o, _)| *o).collect();
    for (index, link) in spec.links.iter().enumerate() {
        let si = sources.iter().position(|s| s == &link.source).unwrap();
        let ti = targets.iter().position(|t| t == &link.target).unwrap();
        let thickness = link.value / total * height;
        let y1 = top + source_cursor[si];
        let y2 = top + target_cursor[ti];
        source_cursor[si] += thickness;
        target_cursor[ti] += thickness;
        let color = crate::svg::palette_color(&spec.palette, si)?;
        let mid_x = (left_x + right_x) / 2.0;
        let path = format!(
            "M {} {} C {} {} {} {} {} {} L {} {} C {} {} {} {} {} {} Z",
            coord(left_x),
            coord(y1),
            coord(mid_x),
            coord(y1),
            coord(mid_x),
            coord(y2),
            coord(right_x),
            coord(y2),
            coord(right_x),
            coord(y2 + thickness),
            coord(mid_x),
            coord(y2 + thickness),
            coord(mid_x),
            coord(y1 + thickness),
            coord(left_x),
            coord(y1 + thickness)
        );
        svg.path(&path, &alpha_color(&color, "66"), None);
        let _ = index;
    }
    // Axis bars and labels — source bars sit just left of the left axis,
    // target bars just right of the right axis.
    for (index, (label, offset, length)) in source_offsets.iter().enumerate() {
        let color = crate::svg::palette_color(&spec.palette, index)?;
        svg.rect(left_x - 5.0, top + offset, 5.0, *length, &color, 0.0);
        svg.text(
            left_x - 10.0,
            top + offset + length / 2.0 + 4.0,
            label,
            11.0,
            &theme.foreground,
            "end",
        );
    }
    for (index, (label, offset, length)) in target_offsets.iter().enumerate() {
        let color = crate::svg::palette_color(&spec.palette, index)?;
        svg.rect(right_x, top + offset, 5.0, *length, &color, 0.0);
        svg.text(
            right_x + 10.0,
            top + offset + length / 2.0 + 4.0,
            label,
            11.0,
            &theme.foreground,
            "start",
        );
    }
    Ok(finish(spec, svg))
}

pub fn calendar_heatmap(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    crate::render::require_values(spec, "calendar_heatmap")?;
    // Labels must be ISO dates; values are intensities.
    let parse = |text: &str| -> Option<(i64, i64, i64)> {
        let parts: Vec<&str> = text.split('-').collect();
        if parts.len() != 3 {
            return None;
        }
        Some((
            parts[0].parse().ok()?,
            parts[1].parse().ok()?,
            parts[2].parse().ok()?,
        ))
    };
    // Days since epoch arithmetic — enough for ordering and weekday math.
    let epoch_days = |y: i64, m: i64, d: i64| -> i64 {
        // Howard Hinnant's days-from-civil algorithm.
        let year = if m <= 2 { y - 1 } else { y };
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let yoe = year - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    };
    let mut entries: Vec<(i64, f64)> = Vec::new();
    for value in &spec.values {
        let Some((y, m, d)) = parse(&value.label) else {
            return Err(format!(
                "calendar heatmap labels must be ISO dates like 2025-01-31, got '{}'",
                value.label
            ));
        };
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return Err(format!("invalid calendar date '{}'", value.label));
        }
        entries.push((epoch_days(y, m, d), value.value));
    }
    entries.sort_by_key(|entry| entry.0);
    let first = entries.first().unwrap().0;
    let last = entries.last().unwrap().0;
    // Week rows: columns are weeks, rows are weekdays — start weeks on Monday.
    // Weekday of epoch day 0 (1970-01-01) was Thursday = 3 (Mon=0).
    let weekday = |day: i64| (day + 3).rem_euclid(7);
    let first_monday = first - weekday(first);
    let weeks = ((last - first_monday) / 7) + 1;
    let max_value = entries.iter().map(|entry| entry.1).fold(0.0_f64, f64::max);
    if max_value <= 0.0 {
        return Err("calendar heatmap values must include positive numbers".into());
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 70.0 } else { 44.0 };
    let left = 56.0f64;
    let available_w = spec.width as f64 - left - 30.0;
    let cell = (available_w / weeks as f64)
        .min((spec.height as f64 - top - 50.0) / 7.0)
        .min(30.0);
    let gap = (cell * 0.16).max(1.0);
    let color = crate::svg::palette_color(&spec.palette, 0)?;
    for (day, value) in &entries {
        if *value <= 0.0 {
            continue;
        }
        let week = (day - first_monday) / 7;
        let weekday_index = weekday(*day);
        let x = left + week as f64 * cell;
        let y = top + weekday_index as f64 * cell;
        let alpha = format!("{:02x}", (40.0 + value / max_value * 215.0).round() as u32);
        svg.rect(
            x + gap / 2.0,
            y + gap / 2.0,
            cell - gap,
            cell - gap,
            &alpha_color(&color, &alpha),
            1.5,
        );
    }
    // Empty cells for the visible range.
    for day in first..=last {
        if entries.iter().any(|entry| entry.0 == day && entry.1 > 0.0) {
            continue;
        }
        let week = (day - first_monday) / 7;
        let weekday_index = weekday(day);
        svg.rect(
            left + week as f64 * cell + gap / 2.0,
            top + weekday_index as f64 * cell + gap / 2.0,
            cell - gap,
            cell - gap,
            &alpha_color(&theme.grid, "55"),
            1.5,
        );
    }
    for (index, name) in ["Mon", "Wed", "Fri"].iter().enumerate() {
        let weekday_row = [0, 2, 4][index] as f64;
        svg.text(
            left - 8.0,
            top + weekday_row * cell + cell / 2.0 + 3.5,
            name,
            9.0,
            &theme.muted,
            "end",
        );
    }
    // Intensity scale hint.
    svg.text(
        left,
        top + 7.0 * cell + 18.0,
        &format!("max {}", fmt_num(max_value)),
        9.5,
        &theme.muted,
        "start",
    );
    let _ = color_or_default;
    Ok(finish(spec, svg))
}
