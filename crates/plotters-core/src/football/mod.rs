//! Football (soccer) formation diagrams on a horizontal pitch.
//!
//! One team (`football.home` only) attacks left-to-right across the full
//! pitch; with `football.away` present the pitch splits into mirrored halves
//! — home defends the left goal, away the right. Formations are the classic
//! hyphenated line notation ("4-4-2", "4-2-3-1") and must sum to ten
//! outfield players; the goalkeeper is implicit.

use crate::model::ChartSpec;
use crate::render::{draw_legend, finish, validate_size};
use crate::svg::{Svg, coord, css_color};

const PITCH_LENGTH: f64 = 105.0;
const PITCH_WIDTH: f64 = 68.0;
const PITCH_GREEN: &str = "#35925a";
const PITCH_GREEN_ALT: &str = "#2f8a52";
const LINE: &str = "#ffffffd9";

/// Parse "4-2-3-1" into per-line player counts ordered defense to attack.
fn parse_formation(text: &str) -> Result<Vec<usize>, String> {
    let lines: Result<Vec<usize>, _> = text
        .split('-')
        .map(str::trim)
        .map(str::parse::<usize>)
        .collect();
    let Ok(lines) = lines else {
        return Err(format!(
            "formation '{text}' must be hyphenated numbers like 4-4-2 or 4-2-3-1"
        ));
    };
    if lines.len() < 2 || lines.len() > 5 {
        return Err(format!(
            "formation '{text}' must have between two and five lines"
        ));
    }
    if lines.iter().any(|count| *count == 0 || *count > 6) {
        return Err(format!(
            "formation '{text}' lines must have between one and six players"
        ));
    }
    let total: usize = lines.iter().sum();
    if total != 10 {
        return Err(format!(
            "formation '{text}' sums to {total} outfield players; it must sum to 10"
        ));
    }
    Ok(lines)
}

struct Pitch {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    unit: f64,
}

impl Pitch {
    fn px(&self, length_fraction: f64) -> f64 {
        self.x + length_fraction * self.width
    }
    fn py(&self, width_fraction: f64) -> f64 {
        self.y + width_fraction * self.height
    }
    fn ux(&self, units: f64) -> f64 {
        self.x + units * self.unit
    }
}

fn layout_pitch(spec: &ChartSpec) -> Pitch {
    let top = if spec.title.is_some() { 56.0 } else { 22.0 };
    let legend = spec.show_legend;
    let bottom = if legend { 42.0 } else { 22.0 };
    let avail_w = spec.width as f64 - 44.0;
    let avail_h = spec.height as f64 - top - bottom;
    let aspect = PITCH_LENGTH / PITCH_WIDTH;
    let mut width = avail_w;
    let mut height = width / aspect;
    if height > avail_h {
        height = avail_h;
        width = height * aspect;
    }
    let x = (spec.width as f64 - width) / 2.0;
    let y = top + (avail_h - height) / 2.0;
    Pitch {
        x,
        y,
        width,
        height,
        unit: width / PITCH_LENGTH,
    }
}

fn draw_pitch(svg: &mut Svg, pitch: &Pitch) {
    // Mowing stripes — eight alternating lengthwise bands.
    let stripes = 8;
    for index in 0..stripes {
        let x0 = pitch.ux(index as f64 * PITCH_LENGTH / stripes as f64);
        let w = pitch.width / stripes as f64;
        let color = if index % 2 == 0 {
            PITCH_GREEN
        } else {
            PITCH_GREEN_ALT
        };
        svg.rect(x0, pitch.y, w + 0.5, pitch.height, color, 0.0);
    }
    let line = |svg: &mut Svg, x1, y1, x2, y2| svg.line(x1, y1, x2, y2, LINE, 1.4);
    let left = pitch.x;
    let right = pitch.x + pitch.width;
    let top = pitch.y;
    let bottom = pitch.y + pitch.height;
    let mid_x = pitch.x + pitch.width / 2.0;
    let mid_y = pitch.y + pitch.height / 2.0;
    // Boundary — stroked rect.
    svg.stroked_rect(left, top, pitch.width, pitch.height, "none", LINE);
    // Halfway line and center circle.
    line(svg, mid_x, top, mid_x, bottom);
    let circle_r = 9.15 * pitch.unit;
    svg.stroked_circle(mid_x, mid_y, circle_r, "none", LINE, 1.4);
    svg.circle(mid_x, mid_y, 1.6, LINE);
    // Penalty and goal areas on both ends.
    for flip in [false, true] {
        let sign = if flip { -1.0 } else { 1.0 };
        let edge = if flip { right } else { left };
        let box_x = |units: f64| edge + sign * units * pitch.unit;
        // Penalty area: 16.5 deep, 40.32 wide.
        let pa_depth = box_x(16.5);
        let pa_half = 40.32 / 2.0 * pitch.unit;
        svg.raw(&format!(
            "<path d=\"M {} {} L {} {} L {} {} L {} {}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.4\"/>",
            coord(edge),
            coord(mid_y - pa_half),
            coord(pa_depth),
            coord(mid_y - pa_half),
            coord(pa_depth),
            coord(mid_y + pa_half),
            coord(edge),
            coord(mid_y + pa_half),
            LINE
        ));
        // Goal area: 5.5 deep, 18.32 wide.
        let ga_depth = box_x(5.5);
        let ga_half = 18.32 / 2.0 * pitch.unit;
        svg.raw(&format!(
            "<path d=\"M {} {} L {} {} L {} {} L {} {}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.4\"/>",
            coord(edge),
            coord(mid_y - ga_half),
            coord(ga_depth),
            coord(mid_y - ga_half),
            coord(ga_depth),
            coord(mid_y + ga_half),
            coord(edge),
            coord(mid_y + ga_half),
            LINE
        ));
        // Penalty spot and the arc at the edge of the area.
        svg.circle(box_x(11.0), mid_y, 1.5, LINE);
        let arc_half = (9.15_f64.powi(2) - 5.5_f64.powi(2)).sqrt() * pitch.unit;
        let arc_x = box_x(16.5);
        let r = 9.15 * pitch.unit;
        let sweep = if flip { 0 } else { 1 };
        svg.raw(&format!(
            "<path d=\"M {} {} A {} {} 0 0 {} {} {}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.4\"/>",
            coord(arc_x),
            coord(mid_y - arc_half),
            coord(r),
            coord(r),
            sweep,
            coord(arc_x),
            coord(mid_y + arc_half),
            LINE
        ));
    }
}

/// Evenly-spaced width fractions for `count` players in one line.
fn line_spread(count: usize) -> Vec<f64> {
    if count == 1 {
        return vec![0.5];
    }
    let margin = 0.14;
    (0..count)
        .map(|index| margin + index as f64 * (1.0 - 2.0 * margin) / (count - 1) as f64)
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn draw_team(
    svg: &mut Svg,
    pitch: &Pitch,
    lines: &[usize],
    color: &str,
    players: &[String],
    attack_right: bool,
    full_pitch: bool,
) -> Result<(), String> {
    let radius = (pitch.height * 0.042).max(7.0);
    // X fractions for the goalkeeper and each line, in attacking order.
    let fractions: Vec<f64> = if full_pitch {
        let n = lines.len();
        (0..n)
            .map(|index| 0.20 + index as f64 * 0.68 / (n.max(2) - 1) as f64)
            .collect()
    } else {
        let n = lines.len();
        (0..n)
            .map(|index| 0.13 + index as f64 * 0.30 / (n.max(2) - 1) as f64)
            .collect()
    };
    let orient = |fraction: f64| {
        if attack_right {
            fraction
        } else {
            1.0 - fraction
        }
    };
    let gk_fraction = if full_pitch { 0.05 } else { 0.035 };
    let mut label_index = 0;
    let mut draw_player = |svg: &mut Svg, fx: f64, fy: f64| {
        let x = pitch.px(orient(fx));
        let y = pitch.py(fy);
        svg.stroked_circle(x, y, radius, color, "#ffffff", 1.6);
        if let Some(label) = players.get(label_index)
            && !label.is_empty()
        {
            let size = if label.len() > 2 { 7.5 } else { 9.5 };
            svg.bold_text(x, y + size * 0.36, label, size, "#ffffff", "middle");
        }
        label_index += 1;
    };
    // Goalkeeper on the center line.
    draw_player(svg, gk_fraction, 0.5);
    for (line_index, count) in lines.iter().enumerate() {
        for fy in line_spread(*count) {
            draw_player(svg, fractions[line_index], fy);
        }
    }
    Ok(())
}

pub fn football(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let Some(data) = &spec.football else {
        return Err("football charts require a football payload with a home team".into());
    };
    let home_lines = parse_formation(&data.home.formation)?;
    let away_lines = match &data.away {
        Some(away) => Some(parse_formation(&away.formation)?),
        None => None,
    };
    for (side, team) in [
        ("home", &data.home),
        ("away", data.away.as_ref().unwrap_or(&data.home)),
    ] {
        if !team.players.is_empty() && team.players.len() != 11 {
            return Err(format!(
                "{side} players must list exactly 11 entries when provided"
            ));
        }
        if let Some(color) = &team.color {
            css_color(color)?;
        }
    }
    let (mut svg, theme) = crate::render::begin(spec);
    let pitch = layout_pitch(spec);
    draw_pitch(&mut svg, &pitch);
    let home_color = data
        .home
        .color
        .clone()
        .map(|c| css_color(&c))
        .transpose()?
        .unwrap_or_else(|| "#dc2626".to_string());
    let full_pitch = away_lines.is_none();
    draw_team(
        &mut svg,
        &pitch,
        &home_lines,
        &home_color,
        &data.home.players,
        true,
        full_pitch,
    )?;
    let mut legend: Vec<(String, String)> = Vec::new();
    if let Some(name) = &data.home.name {
        legend.push((name.clone(), home_color.clone()));
    }
    if let (Some(away), Some(lines)) = (&data.away, &away_lines) {
        let away_color = away
            .color
            .clone()
            .map(|c| css_color(&c))
            .transpose()?
            .unwrap_or_else(|| "#2563eb".to_string());
        draw_team(
            &mut svg,
            &pitch,
            lines,
            &away_color,
            &away.players,
            false,
            false,
        )?;
        if let Some(name) = &away.name {
            legend.push((name.clone(), away_color));
        }
    }
    if spec.show_legend && !legend.is_empty() {
        draw_legend(&mut svg, &theme, spec.width, spec.height, &legend);
    }
    Ok(finish(spec, svg))
}
