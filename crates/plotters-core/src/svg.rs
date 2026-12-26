use std::fmt::Write as _;

#[derive(Clone, Debug)]
pub struct Theme {
    pub background: String,
    pub foreground: String,
    pub muted: String,
    pub grid: String,
    pub axis: String,
    pub panel: String,
}

impl Theme {
    pub fn light() -> Self {
        Self {
            background: "#ffffff".into(),
            foreground: "#182230".into(),
            muted: "#667085".into(),
            grid: "#e4e7ec".into(),
            axis: "#98a2b3".into(),
            panel: "#f9fafb".into(),
        }
    }

    pub fn dark() -> Self {
        Self {
            background: "#101828".into(),
            foreground: "#f2f4f7".into(),
            muted: "#98a2b3".into(),
            grid: "#344054".into(),
            axis: "#667085".into(),
            panel: "#1d2939".into(),
        }
    }
}

pub const PALETTE: [&str; 12] = [
    "#2563eb", "#dc2626", "#16a34a", "#d97706", "#7c3aed", "#0891b2", "#db2777", "#65a30d",
    "#ea580c", "#4f46e5", "#0f766e", "#9333ea",
];

pub fn color_at(index: usize) -> &'static str {
    PALETTE[index % PALETTE.len()]
}

pub fn css_color(color: &str) -> Result<String, String> {
    let trimmed = color.trim();
    let lowercase = trimmed.to_ascii_lowercase();
    if trimmed.is_empty()
        || trimmed.len() > 80
        || lowercase.contains("url(")
        || trimmed.chars().any(|character| {
            matches!(
                character,
                '<' | '>' | '{' | '}' | ';' | '"' | '\'' | '\\' | '&'
            )
        })
    {
        return Err(format!("invalid color '{color}'"));
    }
    Ok(trimmed.to_string())
}

pub fn hex_color(color: &str) -> Result<String, String> {
    let value = css_color(color)?;
    if parse_hex(&value).is_some() {
        Ok(value)
    } else {
        Err(format!(
            "invalid color '{color}'; interpolation colors must be hexadecimal"
        ))
    }
}

pub fn palette_color(palette: &[String], index: usize) -> Result<String, String> {
    if palette.is_empty() {
        return Ok(color_at(index).to_string());
    }
    css_color(&palette[index % palette.len()])
}

pub fn color_or_default(
    color: Option<&str>,
    index: usize,
    palette: &[String],
) -> Result<String, String> {
    color
        .map(css_color)
        .unwrap_or_else(|| palette_color(palette, index))
}

pub fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn fmt_num(value: f64) -> String {
    if !value.is_finite() {
        return "0".into();
    }
    let abs = value.abs();
    let text = if abs >= 1000.0 || (abs > 0.0 && abs < 0.01) {
        format!("{value:.1e}")
    } else if (value - value.round()).abs() < 1e-9 {
        format!("{value:.0}")
    } else if abs >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    };
    trim_float(text)
}

pub fn trim_float(text: String) -> String {
    if !text.contains('.') || text.contains('e') || text.contains('E') {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn coord(value: f64) -> String {
    trim_float(format!("{value:.2}"))
}

#[derive(Default)]
pub struct Svg {
    pub body: String,
}

impl Svg {
    pub fn raw(&mut self, value: &str) {
        self.body.push_str(value);
    }

    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, stroke: &str, width: f64) {
        let _ = write!(
            self.body,
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>",
            coord(x1),
            coord(y1),
            coord(x2),
            coord(y2),
            stroke,
            coord(width)
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn dashed_line(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stroke: &str,
        width: f64,
        dash: &str,
    ) {
        let _ = write!(
            self.body,
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-dasharray=\"{}\"/>",
            coord(x1),
            coord(y1),
            coord(x2),
            coord(y2),
            stroke,
            coord(width),
            dash
        );
    }

    pub fn rect(&mut self, x: f64, y: f64, width: f64, height: f64, fill: &str, rx: f64) {
        let _ = write!(
            self.body,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" rx=\"{}\"/>",
            coord(x),
            coord(y),
            coord(width.max(0.0)),
            coord(height.max(0.0)),
            fill,
            coord(rx)
        );
    }

    pub fn stroked_rect(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        fill: &str,
        stroke: &str,
    ) {
        let _ = write!(
            self.body,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"{}\"/>",
            coord(x),
            coord(y),
            coord(width.max(0.0)),
            coord(height.max(0.0)),
            fill,
            stroke
        );
    }

    pub fn circle(&mut self, cx: f64, cy: f64, r: f64, fill: &str) {
        let _ = write!(
            self.body,
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
            coord(cx),
            coord(cy),
            coord(r.max(0.0)),
            fill
        );
    }

    pub fn stroked_circle(
        &mut self,
        cx: f64,
        cy: f64,
        r: f64,
        fill: &str,
        stroke: &str,
        width: f64,
    ) {
        let _ = write!(
            self.body,
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>",
            coord(cx),
            coord(cy),
            coord(r.max(0.0)),
            fill,
            stroke,
            coord(width)
        );
    }

    pub fn path(&mut self, d: &str, fill: &str, stroke: Option<(&str, f64)>) {
        let _ = write!(self.body, "<path d=\"{}\" fill=\"{}\"", escape(d), fill);
        if let Some((color, width)) = stroke {
            let _ = write!(
                self.body,
                " stroke=\"{}\" stroke-width=\"{}\"",
                color,
                coord(width)
            );
        }
        self.body.push_str("/>");
    }

    pub fn text(&mut self, x: f64, y: f64, text: &str, size: f64, fill: &str, anchor: &str) {
        let _ = write!(
            self.body,
            "<text x=\"{}\" y=\"{}\" font-family=\"Inter, ui-sans-serif, system-ui, sans-serif\" font-size=\"{}\" fill=\"{}\" text-anchor=\"{}\">{}</text>",
            coord(x),
            coord(y),
            coord(size),
            fill,
            anchor,
            escape(text)
        );
    }

    pub fn bold_text(&mut self, x: f64, y: f64, text: &str, size: f64, fill: &str, anchor: &str) {
        let _ = write!(
            self.body,
            "<text x=\"{}\" y=\"{}\" font-family=\"Inter, ui-sans-serif, system-ui, sans-serif\" font-size=\"{}\" font-weight=\"700\" fill=\"{}\" text-anchor=\"{}\">{}</text>",
            coord(x),
            coord(y),
            coord(size),
            fill,
            anchor,
            escape(text)
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rotated_text(
        &mut self,
        x: f64,
        y: f64,
        text: &str,
        size: f64,
        fill: &str,
        anchor: &str,
        degrees: f64,
    ) {
        let _ = write!(
            self.body,
            "<text x=\"{}\" y=\"{}\" transform=\"rotate({} {} {})\" font-family=\"Inter, ui-sans-serif, system-ui, sans-serif\" font-size=\"{}\" fill=\"{}\" text-anchor=\"{}\">{}</text>",
            coord(x),
            coord(y),
            coord(degrees),
            coord(x),
            coord(y),
            coord(size),
            fill,
            anchor,
            escape(text)
        );
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PlotArea {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl PlotArea {
    pub fn right(self) -> f64 {
        self.x + self.width
    }
    pub fn bottom(self) -> f64 {
        self.y + self.height
    }
}

pub fn polar(cx: f64, cy: f64, radius: f64, angle_degrees: f64) -> (f64, f64) {
    let radians = angle_degrees.to_radians();
    (cx + radius * radians.cos(), cy + radius * radians.sin())
}

pub fn arc_path(cx: f64, cy: f64, radius: f64, start: f64, end: f64) -> String {
    let (x1, y1) = polar(cx, cy, radius, start);
    let (x2, y2) = polar(cx, cy, radius, end);
    let large = if end - start > 180.0 { 1 } else { 0 };
    format!(
        "M {} {} A {} {} 0 {} 1 {} {}",
        coord(x1),
        coord(y1),
        coord(radius),
        coord(radius),
        large,
        coord(x2),
        coord(y2)
    )
}

pub fn alpha_color(color: &str, alpha: &str) -> String {
    let value = color.trim();
    let Some(hex) = value.strip_prefix('#') else {
        return value.to_string();
    };
    if parse_hex(value).is_none() {
        return value.to_string();
    }
    if hex.len() == 6 {
        format!("{value}{alpha}")
    } else if hex.len() == 3 {
        let expanded: String = hex.chars().flat_map(|digit| [digit, digit]).collect();
        format!("#{expanded}{alpha}")
    } else {
        value.to_string()
    }
}

pub fn parse_hex(color: &str) -> Option<(u8, u8, u8)> {
    let hex = color.trim().strip_prefix('#')?;
    let expanded = if hex.len() == 3 {
        hex.chars().flat_map(|digit| [digit, digit]).collect()
    } else {
        hex.to_string()
    };
    if expanded.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(&expanded, 16).ok()?;
    Some(((value >> 16) as u8, (value >> 8) as u8, value as u8))
}

pub fn mix_color(a: &str, b: &str, t: f64) -> String {
    let Some((ar, ag, ab)) = parse_hex(a) else {
        return b.to_string();
    };
    let Some((br, bg, bb)) = parse_hex(b) else {
        return b.to_string();
    };
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    format!("#{:02x}{:02x}{:02x}", mix(ar, br), mix(ag, bg), mix(ab, bb))
}

pub fn sector_path(cx: f64, cy: f64, inner: f64, outer: f64, start: f64, end: f64) -> String {
    let point = |radius: f64, angle: f64| {
        format!(
            "{} {}",
            coord(cx + radius * angle.cos()),
            coord(cy + radius * angle.sin())
        )
    };
    let large = if end - start > std::f64::consts::PI {
        1
    } else {
        0
    };
    format!(
        "M {} A {} {} 0 {} 1 {} L {} A {} {} 0 {} 0 {} Z",
        point(outer, start),
        coord(outer),
        coord(outer),
        large,
        point(outer, end),
        point(inner, end),
        coord(inner),
        coord(inner),
        large,
        point(inner, start),
    )
}
