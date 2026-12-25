//! Embedded SVG map catalog and asset access.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub(crate) mod renderer;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/map_assets.rs"));
}

const CATALOG_JSON: &str = include_str!("../../assets/catalog.json");

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MapVariant {
    pub id: String,
    pub label: String,
    pub file: String,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MapCatalogEntry {
    pub code: String,
    pub name: String,
    pub region: String,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub geo_view_box: Option<String>,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub variants: Vec<MapVariant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapAssetKind {
    Outline,
    Variant,
}

#[derive(Clone, Debug)]
pub struct MapAsset {
    pub key: String,
    pub width: f64,
    pub height: f64,
    pub kind: MapAssetKind,
}

#[derive(Clone, Debug, Serialize)]
pub struct MapRegionInfo {
    pub id: String,
    pub label: String,
}

pub fn catalog() -> &'static [MapCatalogEntry] {
    static CATALOG: OnceLock<Vec<MapCatalogEntry>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            serde_json::from_str(CATALOG_JSON).expect("embedded map catalog must be valid JSON")
        })
        .as_slice()
}

pub fn lookup(code: &str) -> Option<&'static MapCatalogEntry> {
    let normalized = code.trim().to_ascii_lowercase();
    catalog().iter().find(|entry| entry.code == normalized)
}

pub fn resolve_asset(
    entry: &MapCatalogEntry,
    requested_variant: Option<&str>,
) -> Result<MapAsset, String> {
    let requested = requested_variant
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase);
    if let Some(requested) = requested {
        if matches!(requested.as_str(), "outline" | "standard" | "default") {
            let Some(file) = &entry.file else {
                return Err(format!(
                    "map '{}' does not have an outline asset; available variant: {}",
                    entry.code,
                    entry
                        .variants
                        .iter()
                        .map(|variant| variant.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            };
            return Ok(MapAsset {
                key: format!("maps/{file}"),
                width: entry.width,
                height: entry.height,
                kind: MapAssetKind::Outline,
            });
        }
        let Some(variant) = entry
            .variants
            .iter()
            .find(|variant| variant.id == requested)
        else {
            return Err(format!(
                "map '{}' does not have variant '{}'",
                entry.code, requested
            ));
        };
        return Ok(MapAsset {
            key: format!("variants/{}", variant.file),
            width: variant.width,
            height: variant.height,
            kind: MapAssetKind::Variant,
        });
    }

    if let Some(file) = &entry.file {
        Ok(MapAsset {
            key: format!("maps/{file}"),
            width: entry.width,
            height: entry.height,
            kind: MapAssetKind::Outline,
        })
    } else if let Some(variant) = entry.variants.first() {
        Ok(MapAsset {
            key: format!("variants/{}", variant.file),
            width: variant.width,
            height: variant.height,
            kind: MapAssetKind::Variant,
        })
    } else {
        Err(format!("map '{}' has no embedded assets", entry.code))
    }
}

pub fn embedded_svg(key: &str) -> Result<String, String> {
    let Some(asset) = embedded::EMBEDDED_MAP_ASSETS
        .iter()
        .find(|asset| asset.key == key)
    else {
        return Err(format!("embedded map asset '{key}' is missing"));
    };
    let bytes = miniz_oxide::inflate::decompress_to_vec(asset.compressed)
        .map_err(|error| format!("failed to decompress map asset '{key}': {error}"))?;
    String::from_utf8(bytes).map_err(|error| format!("map asset '{key}' is not UTF-8: {error}"))
}

pub fn svg_for_asset(asset: MapAsset) -> Result<String, String> {
    embedded_svg(&asset.key)
}

pub(crate) fn xml_attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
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

fn decode_entities(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn push_region(regions: &mut Vec<MapRegionInfo>, id: &str, label: Option<&str>) {
    if regions.iter().any(|region| region.id == id) {
        return;
    }
    regions.push(MapRegionInfo {
        id: id.to_string(),
        label: label.map(decode_entities).unwrap_or_else(|| id.to_string()),
    });
}

fn title_text(element: &str) -> Option<&str> {
    let lower = element.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let open_end = lower[start..].find('>').map(|offset| start + offset)?;
    let close = lower[open_end..].find("</title>")?;
    Some(&element[open_end + 1..open_end + close])
}

pub(crate) fn regions_in_source(source: &str, kind: MapAssetKind) -> Vec<MapRegionInfo> {
    let mut regions = Vec::new();
    match kind {
        MapAssetKind::Outline => {
            let mut rest = source;
            while let Some(start) = rest.find("<path") {
                let Some(end) = rest[start..].find('>').map(|offset| start + offset) else {
                    break;
                };
                let tag = &rest[start..=end];
                if let Some(id) = xml_attribute(tag, "id") {
                    let label =
                        xml_attribute(tag, "title").or_else(|| xml_attribute(tag, "data-name"));
                    push_region(&mut regions, id, label);
                }
                rest = &rest[end + 1..];
            }
        }
        MapAssetKind::Variant => {
            let mut rest = source;
            while let Some(start) = rest.find("<g") {
                let Some(end) = rest[start..].find('>').map(|offset| start + offset) else {
                    break;
                };
                let tag = &rest[start..=end];
                if let Some(id) = xml_attribute(tag, "data-state") {
                    let label = rest[end + 1..]
                        .find("</g>")
                        .map(|close| &rest[end + 1..end + 1 + close])
                        .and_then(title_text);
                    push_region(&mut regions, id, label);
                }
                rest = &rest[end + 1..];
            }
        }
    }
    regions
}

pub fn regions(code: &str, variant: Option<&str>) -> Result<Vec<MapRegionInfo>, String> {
    let Some(entry) = lookup(code) else {
        return Err(format!("unknown map code '{code}'"));
    };
    let asset = resolve_asset(entry, variant)?;
    let source = svg_for_asset(asset.clone())?;
    let regions = regions_in_source(&source, asset.kind);
    if regions.is_empty() {
        return Err(format!("map '{}' does not expose region ids", entry.code));
    }
    Ok(regions)
}
