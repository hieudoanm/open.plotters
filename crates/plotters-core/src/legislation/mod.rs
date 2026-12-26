use crate::model::{ChartKind, ChartSpec, PartySeats};
use crate::render::validate_size;
use crate::svg::{Svg, Theme, css_color};

mod grids;
mod hemicycle;
mod horseshoe;
mod opposing_benches;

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

fn draw_legend(svg: &mut Svg, theme: &Theme, spec: &ChartSpec) {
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
        svg.text(x + 13.0, y, &label, 10.5, &theme.muted, "start");
        x += 29.0 + label.len() as f64 * 6.0;
    }
}

/// Legislative election apportionment diagram. `hemicycle` uses concentric
/// semicircular rows, while `opposing_benches` uses a Westminster-style
/// government/opposition chamber layout.
pub fn assembly(spec: &ChartSpec) -> Result<String, String> {
    let total = validate_assembly(spec)?;
    match spec.kind {
        ChartKind::Hemicycle => Ok(hemicycle::hemicycle(spec, total)),
        ChartKind::OpposingBenches => Ok(opposing_benches::opposing_benches(spec, total)),
        ChartKind::Horseshoe => Ok(horseshoe::horseshoe(spec, total)),
        ChartKind::SeatGrid => Ok(grids::seat_grid(spec, total)),
        ChartKind::SeatWaffle => Ok(grids::seat_waffle(spec, total)),
        _ => Err("assembly renderer requires a legislative chart type".into()),
    }
}
