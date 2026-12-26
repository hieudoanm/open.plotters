use crate::model::{ChartSpec, PartySeats};
use crate::render::{begin, finish};
use crate::svg::Svg;

use super::draw_legend;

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

pub(super) fn opposing_benches(spec: &ChartSpec, total: usize) -> String {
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
        &theme.muted,
        "start",
    );
    svg.text(
        margin,
        opposition_top - 6.0,
        "opposition",
        10.0,
        &theme.muted,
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
            &theme.panel,
            4.0,
        );
        svg.rect(
            margin,
            opposition_y,
            bench_width,
            strip_height,
            &theme.panel,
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
        &theme.foreground,
        "middle",
    );
    svg.text(
        center_x + 34.0,
        aisle_center + 3.0,
        &format!("seats · majority {majority}"),
        9.5,
        &theme.muted,
        "start",
    );
    let speaker_x = width - margin - 34.0;
    svg.stroked_rect(
        speaker_x,
        aisle_y + 7.0,
        30.0,
        14.0,
        &theme.panel,
        &theme.grid,
    );
    svg.text(
        speaker_x + 15.0,
        aisle_y + 30.0,
        "speaker",
        8.0,
        &theme.muted,
        "middle",
    );
    draw_legend(&mut svg, &theme, spec);
    finish(spec, svg)
}

#[cfg(test)]
mod tests {
    use super::{bench_row_count, split_benches};
    use crate::model::PartySeats;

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
