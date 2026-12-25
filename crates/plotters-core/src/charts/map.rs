use crate::maps::{self, MapAssetKind};
use crate::model::{ChartSpec, ThemeName};
use crate::render::{begin, draw_legend, extent, finish, scale, validate_size};
use crate::svg::{coord, css_color, fmt_num, hex_color, mix_color};

struct SourceSvg {
    inner: String,
    view_box: String,
    width: f64,
    height: f64,
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let bytes = tag.as_bytes();
    let mut offset = 0usize;
    while let Some(relative) = tag[offset..].find(name) {
        let position = offset + relative;
        let at_attribute_start = position == 0 || bytes[position - 1].is_ascii_whitespace();
        offset = position + name.len();
        if !at_attribute_start {
            continue;
        }
        let rest = tag[position + name.len()..].trim_start();
        let Some(rest) = rest.strip_prefix('=').map(str::trim_start) else {
            continue;
        };
        let quote = rest.chars().next()?;
        if quote != '"' && quote != '\'' {
            continue;
        }
        let rest = &rest[quote.len_utf8()..];
        let end = rest.find(quote)?;
        return Some(&rest[..end]);
    }
    None
}

fn strip_metadata(inner: &str) -> Result<String, String> {
    let mut output = String::with_capacity(inner.len());
    let mut rest = inner;
    loop {
        let lower = rest.to_ascii_lowercase();
        let Some(start) = lower.find("<metadata") else {
            output.push_str(rest);
            return Ok(output);
        };
        output.push_str(&rest[..start]);
        let Some(close) = lower[start..].find("</metadata>") else {
            return Err("map SVG metadata element is malformed".into());
        };
        rest = &rest[start + close + "</metadata>".len()..];
    }
}

fn sanitize_css(css: &str) -> String {
    let mut output = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(open) = rest.find('{') {
        let selector = rest[..open].trim();
        let Some(close) = rest[open..].find('}').map(|offset| open + offset) else {
            output.push_str(rest);
            return output;
        };
        if !selector.to_ascii_lowercase().contains(":hover") {
            let declarations = rest[open + 1..close]
                .split(';')
                .map(str::trim)
                .filter(|declaration| {
                    !declaration.is_empty()
                        && !declaration.to_ascii_lowercase().starts_with("transition")
                })
                .collect::<Vec<_>>()
                .join("; ");
            output.push_str(selector);
            output.push_str(" { ");
            output.push_str(&declarations);
            if !declarations.is_empty() {
                output.push(';');
            }
            output.push_str(" }");
        }
        rest = &rest[close + 1..];
    }
    output.push_str(rest);
    output
}

fn sanitize_style_elements(inner: &str) -> Result<String, String> {
    let mut output = String::with_capacity(inner.len());
    let mut rest = inner;
    loop {
        let lower = rest.to_ascii_lowercase();
        let Some(start) = lower.find("<style") else {
            output.push_str(rest);
            return Ok(output);
        };
        output.push_str(&rest[..start]);
        let Some(open_end) = lower[start..].find('>').map(|offset| start + offset) else {
            return Err("map SVG style element is malformed".into());
        };
        let Some(close) = lower[start..].find("</style>") else {
            return Err("map SVG style element is malformed".into());
        };
        let close = start + close;
        output.push_str(&rest[start..=open_end]);
        output.push_str(&sanitize_css(&rest[open_end + 1..close]));
        output.push_str("</style>");
        rest = &rest[close + "</style>".len()..];
    }
}

fn inspect_svg(source: &str) -> Result<SourceSvg, String> {
    let lower = source.to_ascii_lowercase();
    if lower.contains("<script") || lower.contains("onload=") || lower.contains("onclick=") {
        return Err("embedded map SVG contains active content".into());
    }
    let start = source
        .find("<svg")
        .ok_or_else(|| "map SVG is missing its root element".to_string())?;
    let open_end = source[start..]
        .find('>')
        .map(|offset| start + offset)
        .ok_or_else(|| "map SVG root element is malformed".to_string())?;
    let end = source
        .rfind("</svg>")
        .ok_or_else(|| "map SVG is missing its closing tag".to_string())?;
    if end <= open_end {
        return Err("map SVG root element is malformed".into());
    }
    let tag = &source[start..=open_end];
    let mut width = attribute(tag, "width").and_then(|value| value.parse::<f64>().ok());
    let mut height = attribute(tag, "height").and_then(|value| value.parse::<f64>().ok());
    let view_box = attribute(tag, "viewBox").map(str::to_string);
    if let Some(view_box) = &view_box {
        let numbers = view_box
            .split_whitespace()
            .filter_map(|part| part.parse::<f64>().ok())
            .collect::<Vec<_>>();
        if numbers.len() == 4 {
            width = width.or(Some(numbers[2]));
            height = height.or(Some(numbers[3]));
        }
    }
    let (Some(width), Some(height)) = (width, height) else {
        return Err("map SVG is missing width or height".into());
    };
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err("map SVG has invalid dimensions".into());
    }
    let view_box = view_box.unwrap_or_else(|| format!("0 0 {} {}", coord(width), coord(height)));
    Ok(SourceSvg {
        inner: sanitize_style_elements(&strip_metadata(&source[open_end + 1..end])?)?,
        view_box,
        width,
        height,
    })
}

fn valid_region_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|character| !character.is_control() && !matches!(character, '"' | '\\'))
}

fn region_ids(source: &str, kind: MapAssetKind) -> Vec<String> {
    let mut ids = Vec::new();
    match kind {
        MapAssetKind::Outline => {
            let mut rest = source;
            while let Some(start) = rest.find("<path") {
                let Some(end) = rest[start..].find('>').map(|offset| start + offset) else {
                    break;
                };
                if let Some(id) = attribute(&rest[start..=end], "id") {
                    ids.push(id.to_string());
                }
                rest = &rest[end + 1..];
            }
        }
        MapAssetKind::Variant => {
            let needle = "data-state=\"";
            let mut rest = source;
            while let Some(start) = rest.find(needle) {
                let value_start = start + needle.len();
                let Some(end) = rest[value_start..].find('"') else {
                    break;
                };
                ids.push(rest[value_start..value_start + end].to_string());
                rest = &rest[value_start + end + 1..];
            }
        }
    }
    ids
}

pub fn map(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    let Some(data) = &spec.map else {
        return Err("map charts require a map object".into());
    };
    let Some(entry) = maps::lookup(&data.code) else {
        return Err(format!("unknown map code '{}'", data.code));
    };
    if data
        .regions
        .iter()
        .filter_map(|region| region.value)
        .any(|value| !value.is_finite())
    {
        return Err("map region values must be finite numbers".into());
    }
    let asset = maps::resolve_asset(entry, data.variant.as_deref())?;
    let asset_kind = asset.kind;
    let source = maps::svg_for_asset(asset)?;
    let source_svg = inspect_svg(&source)?;
    let available_ids = region_ids(&source, asset_kind);
    let (mut svg, theme) = begin(spec);

    let numeric_extent = extent(data.regions.iter().filter_map(|region| region.value));
    let low = data
        .min_color
        .as_deref()
        .map(hex_color)
        .transpose()?
        .unwrap_or_else(|| {
            if spec.theme == ThemeName::Dark {
                "#1d2939".to_string()
            } else {
                "#dbeafe".to_string()
            }
        });
    let high = data
        .max_color
        .as_deref()
        .map(hex_color)
        .transpose()?
        .unwrap_or_else(|| "#2563eb".to_string());
    let base = data
        .base_color
        .as_deref()
        .map(css_color)
        .transpose()?
        .unwrap_or_else(|| theme.panel.to_string());
    let border = data
        .border_color
        .as_deref()
        .map(css_color)
        .transpose()?
        .unwrap_or_else(|| theme.axis.to_string());

    let mut selectors = Vec::new();
    let mut unmatched = Vec::new();
    let mut legend_entries = Vec::new();
    for region in &data.regions {
        let requested_id = region.id.trim();
        if !valid_region_id(requested_id) {
            return Err(format!("invalid map region id '{}'", region.id));
        }
        let requested_normalized = requested_id.to_lowercase();
        let Some(id) = available_ids
            .iter()
            .find(|id| id.trim().to_lowercase() == requested_normalized)
            .cloned()
        else {
            unmatched.push(requested_id.to_string());
            continue;
        };
        let color = if let Some(color) = &region.color {
            css_color(color)?
        } else if let (Some(value), Some((min, max))) = (region.value, numeric_extent) {
            let normalized = if (max - min).abs() < f64::EPSILON {
                0.5
            } else {
                scale(value, min, max, 0.0, 1.0)
            };
            mix_color(&low, &high, normalized)
        } else {
            base.clone()
        };
        match asset_kind {
            MapAssetKind::Outline => selectors.push(format!(
                ".plotters-map-content path[id=\"{id}\"]{{fill:{color};}}"
            )),
            MapAssetKind::Variant => selectors.push(format!(
                ".plotters-map-content .state[data-state=\"{id}\"] .tile{{fill:{color};}}"
            )),
        }
        if region.value.is_none() || region.color.is_some() {
            let label = region.label.clone().unwrap_or_else(|| id.clone());
            legend_entries.push((label, color));
        }
    }
    if !unmatched.is_empty() {
        return Err(format!(
            "map '{}' does not contain region id(s): {}",
            data.code,
            unmatched.join(", ")
        ));
    }

    let base_selector = match asset_kind {
        MapAssetKind::Outline => format!(
            ".plotters-map-content path{{fill:{base};stroke:{border};stroke-width:.7;stroke-linejoin:round;}}"
        ),
        MapAssetKind::Variant => format!(
            ".plotters-map-content .tile{{fill:{base};stroke:{border};stroke-width:1.2;stroke-linejoin:round;}}"
        ),
    };
    let label_css = if data.show_labels {
        String::new()
    } else {
        ".plotters-map-content text{display:none;}".to_string()
    };
    svg.raw("<style>");
    svg.raw(".plotters-map-content *{pointer-events:none;}");
    svg.raw(&base_selector);
    svg.raw(&label_css);
    svg.raw(&selectors.concat());
    svg.raw("</style>");

    let legend = spec.show_legend && !legend_entries.is_empty();
    let top = if spec.title.is_some() { 54.0 } else { 24.0 };
    let bottom = if legend || numeric_extent.is_some() {
        46.0
    } else {
        24.0
    };
    let max_width = (spec.width as f64 - 36.0).max(20.0);
    let max_height = (spec.height as f64 - top - bottom).max(20.0);
    let fit = (max_width / source_svg.width).min(max_height / source_svg.height);
    let width = source_svg.width * fit;
    let height = source_svg.height * fit;
    let x = (spec.width as f64 - width) / 2.0;
    let y = top + (max_height - height) / 2.0;
    let xlink_namespace = if source_svg.inner.contains("xlink:") {
        " xmlns:xlink=\"http://www.w3.org/1999/xlink\""
    } else {
        ""
    };
    svg.raw(&format!(
        "<svg class=\"plotters-map-content\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" viewBox=\"{}\" preserveAspectRatio=\"xMidYMid meet\"{}>",
        coord(x),
        coord(y),
        coord(width),
        coord(height),
        source_svg.view_box,
        xlink_namespace
    ));
    svg.raw(&source_svg.inner);
    svg.raw("</svg>");

    if legend {
        draw_legend(&mut svg, theme, spec.width, spec.height, &legend_entries);
    }
    if let Some((min, max)) = numeric_extent {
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
            gradient_y + 8.0,
            &fmt_num(min),
            10.0,
            theme.muted,
            "start",
        );
        svg.text(
            gradient_x + gradient_w,
            gradient_y + 8.0,
            &fmt_num(max),
            10.0,
            theme.muted,
            "end",
        );
    }
    Ok(finish(spec, svg))
}
