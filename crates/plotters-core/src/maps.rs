//! Embedded SVG map catalog and asset access.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/map_assets.rs"));
}

const CATALOG_JSON: &str = include_str!("../assets/catalog.json");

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
