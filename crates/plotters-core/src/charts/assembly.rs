use crate::model::ChartSpec;
use crate::render::{begin, finish, validate_size};
use crate::svg::{Theme, css_color};

fn row_count(total: usize) -> usize {
    match total {
        0..=100 => 5,
        101..=250 => 6,
        251..=500 => 8,
        _ => 10,
    }
}

fn distribute_rows(total: usize, rows: usize, inner: f64, outer: f64) -> Vec<usize> {
    if rows == 0 || total == 0 {
        return Vec::new();
    }
    let weights: Vec<f64> = (0..rows)
        .map(|row| {
            let t = if rows == 1 {
                1.0
            } else {
                row as f64 / (rows - 1) as f64
            };
            inner + t * (outer - inner)
        })
        .collect();
    let weight_sum: f64 = weights.iter().sum();
    let raw: Vec<f64> = weights
        .iter()
        .map(|weight| weight / weight_sum * total as f64)
        .collect();
    let mut counts: Vec<usize> = raw.iter().map(|value| value.floor() as usize).collect();
    let mut order: Vec<usize> = (0..rows).collect();
    order.sort_by(|a, b| {
        let fa = raw[*a] - raw[*a].floor();
        let fb = raw[*b] - raw[*b].floor();
        fb.total_cmp(&fa)
    });
    let assigned = counts.iter().sum::<usize>();
    if assigned < total {
        let mut remainder = total - assigned;
        for index in order.iter().cycle() {
            if remainder == 0 {
                break;
            }
            counts[*index] += 1;
            remainder -= 1;
        }
    } else if assigned > total {
        let mut excess = assigned - total;
        for index in order.iter().rev().cycle() {
            if excess == 0 {
                break;
            }
            if counts[*index] > 0 {
                counts[*index] -= 1;
                excess -= 1;
            }
        }
    }
    counts
}

fn draw_legend(svg: &mut crate::svg::Svg, theme: Theme, spec: &ChartSpec) {
    if !spec.show_legend {
        return;
    }
    let y = spec.height as f64 - 16.0;
    let labels: Vec<String> = spec
        .parties
        .iter()
        .map(|party| {
            let name = party.abbreviation.as_deref().unwrap_or(&party.party);
            format!("{name} {}", party.seats)
        })
        .collect();
    let estimated: f64 = labels
        .iter()
        .map(|label| 29.0 + label.len() as f64 * 6.0)
        .sum();
    let mut x = ((spec.width as f64 - estimated) / 2.0).max(10.0);
    for (party, label) in spec.parties.iter().zip(labels).take(9) {
        svg.circle(x + 5.0, y - 4.0, 4.0, &party.color);
        svg.text(x + 13.0, y, &label, 10.5, theme.muted, "start");
        x += 29.0 + label.len() as f64 * 6.0;
    }
}

/// Election apportionment diagram: one dot per seat in a hemicycle. Congress
/// and parliament share this geometry; the input order should reflect the
/// chamber's political left-to-right seating order.
pub fn assembly(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.parties.is_empty() {
        return Err("parliament and congress charts require parties[]".into());
    }
    if spec
        .parties
        .iter()
        .any(|party| party.color.trim().is_empty())
    {
        return Err("every party requires a color".into());
    }
    for party in &spec.parties {
        css_color(&party.color)?;
    }
    let mut total_u64 = 0u64;
    for party in &spec.parties {
        total_u64 += party.seats as u64;
        if total_u64 > 2000 {
            return Err("legislative charts support at most 2000 seats".into());
        }
    }
    if total_u64 == 0 {
        return Err("parliament and congress charts require at least one seat".into());
    }
    let total = total_u64 as usize;
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 48.0 } else { 22.0 };
    let bottom = if spec.show_legend { 54.0 } else { 24.0 };
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 - bottom;
    let outer = ((spec.width as f64 / 2.0) - 34.0).min(cy - top).max(45.0);
    let inner = outer * 0.43;
    let rows = row_count(total);
    let counts = distribute_rows(total, rows, inner, outer);
    let radius = (outer * 0.35 / (total as f64).sqrt() + 0.5).clamp(1.4, 5.2);
    let mut colors = Vec::with_capacity(total);
    for party in &spec.parties {
        for _ in 0..party.seats {
            colors.push(party.color.clone());
        }
    }
    let mut seat = 0usize;
    for (row, count) in counts.iter().copied().enumerate() {
        let t = if rows == 1 {
            1.0
        } else {
            row as f64 / (rows - 1) as f64
        };
        let row_radius = inner + t * (outer - inner);
        for index in 0..count {
            if seat >= colors.len() {
                break;
            }
            let angle = if count == 1 {
                std::f64::consts::PI / 2.0
            } else {
                std::f64::consts::PI * index as f64 / (count - 1) as f64
            };
            let x = cx - row_radius * angle.cos();
            let y = cy - row_radius * angle.sin();
            svg.circle(x, y, radius, &colors[seat]);
            seat += 1;
        }
    }
    let majority = total / 2 + 1;
    svg.dashed_line(cx, cy - outer - 3.0, cx, cy + 2.0, theme.axis, 1.2, "4 4");
    svg.text(
        cx + 5.0,
        cy - outer - 7.0,
        &format!("majority {majority}"),
        10.5,
        theme.muted,
        "start",
    );
    svg.bold_text(
        cx,
        cy - inner * 0.48,
        &total.to_string(),
        24.0,
        theme.foreground,
        "middle",
    );
    svg.text(
        cx,
        cy - inner * 0.48 + 18.0,
        "seats",
        11.0,
        theme.muted,
        "middle",
    );
    svg.line(cx - outer - 8.0, cy, cx + outer + 8.0, cy, theme.axis, 1.1);
    draw_legend(&mut svg, theme, spec);
    Ok(finish(spec, svg))
}

#[cfg(test)]
mod tests {
    use super::{distribute_rows, row_count};

    #[test]
    fn row_distribution_preserves_every_seat_count() {
        for total in 1..=2000 {
            let rows = row_count(total);
            let counts = distribute_rows(total, rows, 80.0, 180.0);
            assert_eq!(counts.len(), rows);
            assert_eq!(counts.iter().sum::<usize>(), total, "total {total}");
        }
    }
}
