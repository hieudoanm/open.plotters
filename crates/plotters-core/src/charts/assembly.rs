use crate::model::{ChartKind, ChartSpec, PartySeats};
use crate::render::{begin, finish, validate_size};
use crate::svg::{Svg, Theme, css_color};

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

fn validate_assembly(spec: &ChartSpec) -> Result<usize, String> {
    validate_size(spec)?;
    if spec.parties.is_empty() {
        return Err(format!("{} charts require parties[]", spec.kind.as_str()));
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
    let mut total = 0u64;
    for party in &spec.parties {
        total += party.seats as u64;
        if total > 2000 {
            return Err("legislative charts support at most 2000 seats".into());
        }
    }
    if total == 0 {
        return Err(format!(
            "{} charts require at least one seat",
            spec.kind.as_str()
        ));
    }
    Ok(total as usize)
}

fn expanded_colors(parties: &[PartySeats]) -> Vec<String> {
    let mut colors = Vec::new();
    for party in parties {
        for _ in 0..party.seats {
            colors.push(party.color.clone());
        }
    }
    colors
}

fn draw_legend(svg: &mut Svg, theme: Theme, spec: &ChartSpec) {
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

fn hemicycle(spec: &ChartSpec, total: usize) -> String {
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
    let colors = expanded_colors(&spec.parties);
    let mut positions = Vec::with_capacity(total);

    for (row, count) in counts.iter().copied().enumerate() {
        let t = if rows == 1 {
            1.0
        } else {
            row as f64 / (rows - 1) as f64
        };
        let row_radius = inner + t * (outer - inner);
        for index in 0..count {
            let angle = if count == 1 {
                std::f64::consts::PI / 2.0
            } else {
                std::f64::consts::PI * index as f64 / (count - 1) as f64
            };
            positions.push((
                angle,
                cx - row_radius * angle.cos(),
                cy - row_radius * angle.sin(),
            ));
        }
    }
    positions.sort_by(|(a, _, _), (b, _, _)| a.total_cmp(b));

    svg.raw("<g id=\"hemicycle-layout\">");
    for ((_, x, y), color) in positions.iter().zip(&colors) {
        svg.circle(*x, *y, radius, color);
    }
    svg.raw("</g>");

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
    finish(spec, svg)
}

fn bench_row_count(max_side_seats: usize) -> usize {
    match max_side_seats {
        0..=50 => 4,
        51..=150 => 5,
        151..=350 => 6,
        351..=800 => 8,
        _ => 10,
    }
}

fn split_benches(parties: &[PartySeats]) -> (Vec<String>, Vec<String>) {
    let has_government = parties.iter().any(|party| party.government == Some(true));
    let fallback_government = parties
        .iter()
        .enumerate()
        .max_by_key(|(_, party)| party.seats)
        .map(|(index, _)| index);
    let mut government = Vec::new();
    let mut opposition = Vec::new();
    for (index, party) in parties.iter().enumerate() {
        let is_government = party
            .government
            .unwrap_or(!has_government && Some(index) == fallback_government);
        let target = if is_government {
            &mut government
        } else {
            &mut opposition
        };
        for _ in 0..party.seats {
            target.push(party.color.clone());
        }
    }
    (government, opposition)
}

#[derive(Clone, Copy)]
struct BenchGeometry {
    rows: usize,
    columns: usize,
    x_step: f64,
    y_step: f64,
    radius: f64,
}

fn bench_geometry(seats: usize, rows: usize, bench_width: f64, y_step: f64) -> BenchGeometry {
    let columns = seats.div_ceil(rows).max(1);
    let x_step = bench_width / columns as f64;
    BenchGeometry {
        rows,
        columns,
        x_step,
        y_step,
        radius: 0.0,
    }
}

fn draw_bench(svg: &mut Svg, colors: &[String], geometry: BenchGeometry, x: f64, y: f64) {
    for (index, color) in colors.iter().enumerate() {
        let row = index % geometry.rows;
        let column = index / geometry.rows;
        if column >= geometry.columns {
            break;
        }
        let seat_x = x + geometry.x_step * (column as f64 + 0.5);
        let seat_y = y + geometry.y_step * (row as f64 + 0.5);
        svg.circle(seat_x, seat_y, geometry.radius, color);
    }
}

fn opposing_benches(spec: &ChartSpec, total: usize) -> String {
    let (mut svg, theme) = begin(spec);
    let width = spec.width as f64;
    let height = spec.height as f64;
    let top = if spec.title.is_some() { 48.0 } else { 20.0 };
    let bottom = if spec.show_legend { 54.0 } else { 24.0 };
    let margin = 24.0;
    let bench_width = (width - margin * 2.0).max(40.0);
    let bench_top = top + 18.0;
    let available = (height - bottom - bench_top).max(60.0);
    let aisle_height = 34.0;
    let bench_height = ((available - aisle_height) / 2.0).max(24.0);
    let aisle_y = bench_top + bench_height;
    let opposition_top = aisle_y + aisle_height;
    let (government, opposition) = split_benches(&spec.parties);
    let max_side = government.len().max(opposition.len());
    let rows = bench_row_count(max_side);
    let y_step = bench_height / rows as f64;
    let mut government_geometry = bench_geometry(government.len(), rows, bench_width, y_step);
    let mut opposition_geometry = bench_geometry(opposition.len(), rows, bench_width, y_step);
    let densest_x_step = [government_geometry, opposition_geometry]
        .iter()
        .filter(|geometry| geometry.columns > 0)
        .map(|geometry| geometry.x_step)
        .fold(f64::INFINITY, f64::min);
    let radius = (densest_x_step.min(y_step) * 0.33).clamp(0.8, 4.8);
    government_geometry.radius = radius;
    opposition_geometry.radius = radius;

    svg.text(
        margin,
        bench_top - 6.0,
        "government",
        10.0,
        theme.muted,
        "start",
    );
    svg.text(
        margin,
        opposition_top - 6.0,
        "opposition",
        10.0,
        theme.muted,
        "start",
    );

    svg.raw("<g id=\"opposing-benches-layout\">");
    for row in 0..rows {
        let strip_height = (y_step - 3.0).max(1.0);
        let government_y = bench_top + y_step * row as f64 + 1.5;
        let opposition_y = opposition_top + y_step * row as f64 + 1.5;
        svg.rect(
            margin,
            government_y,
            bench_width,
            strip_height,
            theme.panel,
            4.0,
        );
        svg.rect(
            margin,
            opposition_y,
            bench_width,
            strip_height,
            theme.panel,
            4.0,
        );
    }
    draw_bench(
        &mut svg,
        &government,
        government_geometry,
        margin,
        bench_top,
    );
    draw_bench(
        &mut svg,
        &opposition,
        opposition_geometry,
        margin,
        opposition_top,
    );
    svg.raw("</g>");

    let majority = total / 2 + 1;
    let center_x = width / 2.0;
    let aisle_center = aisle_y + aisle_height / 2.0;
    svg.bold_text(
        center_x,
        aisle_center + 3.0,
        &total.to_string(),
        18.0,
        theme.foreground,
        "middle",
    );
    svg.text(
        center_x + 34.0,
        aisle_center + 3.0,
        &format!("seats · majority {majority}"),
        9.5,
        theme.muted,
        "start",
    );
    let speaker_x = width - margin - 34.0;
    svg.stroked_rect(
        speaker_x,
        aisle_y + 7.0,
        30.0,
        14.0,
        theme.panel,
        theme.grid,
    );
    svg.text(
        speaker_x + 15.0,
        aisle_y + 30.0,
        "speaker",
        8.0,
        theme.muted,
        "middle",
    );
    draw_legend(&mut svg, theme, spec);
    finish(spec, svg)
}

/// Legislative election apportionment diagram. `hemicycle` uses concentric
/// semicircular rows, while `opposing_benches` uses a Westminster-style
/// government/opposition chamber layout.
pub fn assembly(spec: &ChartSpec) -> Result<String, String> {
    let total = validate_assembly(spec)?;
    match spec.kind {
        ChartKind::Hemicycle => Ok(hemicycle(spec, total)),
        ChartKind::OpposingBenches => Ok(opposing_benches(spec, total)),
        _ => Err("assembly renderer requires a legislative chart type".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{bench_row_count, distribute_rows, row_count, split_benches};
    use crate::model::PartySeats;

    #[test]
    fn row_distribution_preserves_every_seat_count() {
        for total in 1..=2000 {
            let rows = row_count(total);
            let counts = distribute_rows(total, rows, 80.0, 180.0);
            assert_eq!(counts.len(), rows);
            assert_eq!(counts.iter().sum::<usize>(), total, "total {total}");
        }
    }

    #[test]
    fn bench_layout_defaults_largest_party_to_government() {
        let parties = [
            PartySeats {
                party: "Minority".into(),
                abbreviation: None,
                seats: 120,
                color: "blue".into(),
                government: None,
            },
            PartySeats {
                party: "Largest".into(),
                abbreviation: None,
                seats: 220,
                color: "red".into(),
                government: None,
            },
        ];
        let (government, opposition) = split_benches(&parties);
        assert_eq!(government.len(), 220);
        assert_eq!(opposition.len(), 120);
    }

    #[test]
    fn bench_layout_preserves_every_seat_count() {
        let parties = [
            PartySeats {
                party: "Government".into(),
                abbreviation: None,
                seats: 321,
                color: "red".into(),
                government: Some(true),
            },
            PartySeats {
                party: "Opposition".into(),
                abbreviation: None,
                seats: 279,
                color: "blue".into(),
                government: Some(false),
            },
        ];
        let (government, opposition) = split_benches(&parties);
        assert_eq!(government.len(), 321);
        assert_eq!(opposition.len(), 279);
        let rows = bench_row_count(government.len().max(opposition.len()));
        let columns = government.len().max(opposition.len()).div_ceil(rows);
        assert!(rows * columns >= government.len().max(opposition.len()));
    }
}
