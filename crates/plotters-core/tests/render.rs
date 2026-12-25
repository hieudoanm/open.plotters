use plot::{ChartKind, example_chart, map_catalog, render_json};

#[test]
fn examples_validate_against_declared_kind() {
    for kind in [
        ChartKind::Line,
        ChartKind::Area,
        ChartKind::Bar,
        ChartKind::Column,
        ChartKind::Pie,
        ChartKind::Donut,
        ChartKind::Scatter,
        ChartKind::Bubble,
        ChartKind::Histogram,
        ChartKind::Boxplot,
        ChartKind::Heatmap,
        ChartKind::Radar,
        ChartKind::Map,
        ChartKind::Parliament,
        ChartKind::Congress,
    ] {
        let example = example_chart(kind.as_str()).unwrap();
        assert_eq!(example["type"].as_str().unwrap(), kind.as_str());
    }
}

#[test]
fn validation_rejects_bad_heatmap_shape() {
    let input = r#"{
      "type":"heatmap",
      "heatmap":{"columns":["a","b"],"rows":[{"label":"x","values":[1.0]}]}
    }"#;
    let error = render_json(input).unwrap_err();
    assert!(error.contains("same length"));
}

#[test]
fn validation_rejects_negative_pie_values() {
    let input = r#"{"type":"pie","values":[{"label":"a","value":2},{"label":"b","value":-1}]}"#;
    assert!(render_json(input).is_err());
}

#[test]
fn congress_alias_renders_hemicycle() {
    let example = example_chart("congress").unwrap();
    let output = render_json(&example.to_string()).unwrap();
    assert!(output.svg.contains("majority"));
}

#[test]
fn map_catalog_contains_outline_and_variant_assets() {
    assert_eq!(map_catalog().len(), 226);
    let world = map_catalog()
        .iter()
        .find(|entry| entry.code == "world")
        .unwrap();
    assert!(world.file.is_some());
    let usa = map_catalog()
        .iter()
        .find(|entry| entry.code == "usa")
        .unwrap();
    assert!(usa.file.is_none());
    assert!(usa.variants.iter().any(|variant| variant.id == "hexagon"));
}

#[test]
fn world_map_example_renders_region_fill_rules() {
    let example = example_chart("map").unwrap();
    let output = render_json(&example.to_string()).unwrap();
    assert!(output.svg.contains("path[id=\"US\"]"));
    assert!(output.svg.contains("class=\"plotters-map-content\""));
    assert!(output.svg.matches("<svg").count() >= 2);
}

#[test]
fn variant_only_usa_map_defaults_to_hexagon() {
    let input = r#"{
      "type":"map",
      "map":{"code":"usa","regions":[
        {"id":"CA","value":39},{"id":"TX","value":30},{"id":"NY","value":20}
      ]}
    }"#;
    let output = render_json(input).unwrap();
    assert!(output.svg.contains("data-state=\"CA\""));
    assert!(output.svg.contains(".state[data-state=\"CA\"] .tile"));
}

#[test]
fn map_validation_rejects_unknown_regions() {
    let input = r#"{
      "type":"map",
      "map":{"code":"world","regions":[{"id":"XX","value":1}]}
    }"#;
    let error = render_json(input).unwrap_err();
    assert!(error.contains("does not contain region"));
}

#[test]
fn map_region_matching_is_case_insensitive_and_unicode_aware() {
    let input = r#"{
      "type":"map",
      "map":{"code":"vnm","variant":"hexagon","regions":[{"id":"đl","value":1}]}
    }"#;
    let output = render_json(input).unwrap();
    assert!(output.svg.contains(".state[data-state=\"ĐL\"] .tile"));

    let input = r#"{
      "type":"map",
      "map":{"code":"slv","regions":[{"id":"sv-ah","value":1}]}
    }"#;
    let output = render_json(input).unwrap();
    assert!(output.svg.contains("path[id=\"SV-Ah\"]"));
}

#[test]
fn every_embedded_map_asset_renders() {
    let mut count = 0usize;
    for entry in map_catalog() {
        let mut variants = vec![None];
        variants.extend(
            entry
                .variants
                .iter()
                .map(|variant| Some(variant.id.as_str())),
        );
        for variant in variants {
            let input = serde_json::json!({
                "type": "map",
                "width": 160,
                "height": 120,
                "map": {
                    "code": entry.code,
                    "variant": variant,
                    "regions": []
                }
            });
            let output = render_json(&input.to_string()).unwrap_or_else(|error| {
                panic!(
                    "map {} variant {:?} failed to render: {error}",
                    entry.code, variant
                )
            });
            assert!(output.svg.contains("plotters-map-content"));
            count += 1;
        }
    }
    assert_eq!(count, 421);
}
