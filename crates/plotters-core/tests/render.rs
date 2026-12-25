use plot::{ChartKind, ChartSpec, example_chart, map_catalog, render, render_json};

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
        ChartKind::Hemicycle,
        ChartKind::OpposingBenches,
    ] {
        let example = example_chart(kind.as_str()).unwrap();
        assert_eq!(example["type"].as_str().unwrap(), kind.as_str());
        let output = render_json(&example.to_string()).unwrap();
        let lowercase = output.svg.to_lowercase();
        assert!(!lowercase.contains("<script"));
        assert!(!lowercase.contains("onload="));
        assert!(!lowercase.contains(":hover"));
        assert!(!lowercase.contains("transition:"));
    }
}

#[test]
fn chart_kind_aliases_are_accepted_in_specs() {
    let cases = [
        (
            r#"{"type":"doughnut","values":[{"label":"a","value":1}]}"#,
            "donut",
        ),
        (
            r#"{"type":"horizontal_bar","values":[{"label":"a","value":1}]}"#,
            "bar",
        ),
        (
            r#"{"type":"semicircle","parties":[{"party":"A","seats":1,"color":"red"}]}"#,
            "hemicycle",
        ),
        (
            r#"{"type":"westminster","parties":[{"party":"A","seats":1,"color":"red"}]}"#,
            "opposing_benches",
        ),
    ];
    for (input, kind) in cases {
        let output = render_json(input).unwrap();
        assert_eq!(output.kind, kind);
    }
}

#[test]
fn removed_assembly_kind_names_are_rejected() {
    for kind in ["parliament", "congress"] {
        let input =
            format!(r#"{{"type":"{kind}","parties":[{{"party":"A","seats":1,"color":"red"}}]}}"#);
        assert!(
            render_json(&input)
                .unwrap_err()
                .contains("unknown chart type")
        );
    }
}

#[test]
fn extreme_finite_numeric_ranges_do_not_emit_non_finite_coordinates() {
    let input = r#"{
      "type":"line",
      "series":[{"name":"a","points":[
        {"x":-1e308,"y":-1e308},{"x":1e308,"y":1e308}
      ]}]
    }"#;
    let output = render_json(input).unwrap();
    let lowercase = output.svg.to_ascii_lowercase();
    assert!(!lowercase.contains("nan"));
    assert!(!lowercase.contains("inf"));
}

#[test]
fn non_finite_numeric_values_are_rejected() {
    let mut xy: ChartSpec = serde_json::from_value(serde_json::json!({
        "type":"line",
        "series":[{"name":"a","points":[{"x":1,"y":2},{"x":2,"y":3}]}]
    }))
    .unwrap();
    xy.series[0].points[0].x = f64::NAN;
    assert!(render(&xy).unwrap_err().contains("finite"));

    let mut categorical: ChartSpec = serde_json::from_value(serde_json::json!({
        "type":"column",
        "values":[{"label":"a","value":2}]
    }))
    .unwrap();
    categorical.values[0].value = f64::INFINITY;
    assert!(render(&categorical).unwrap_err().contains("finite"));

    let mut distribution: ChartSpec = serde_json::from_value(serde_json::json!({
        "type":"histogram",
        "series":[{"name":"a","values":[1,2,3]}]
    }))
    .unwrap();
    distribution.series[0].values[1] = f64::NAN;
    assert!(render(&distribution).unwrap_err().contains("finite"));

    let mut map: ChartSpec = serde_json::from_value(serde_json::json!({
        "type":"map",
        "map":{"code":"world","regions":[{"id":"US","value":1}]}
    }))
    .unwrap();
    map.map.as_mut().unwrap().regions[0].value = Some(f64::INFINITY);
    assert!(render(&map).unwrap_err().contains("finite"));
}

#[test]
fn bubble_sizes_must_be_finite_and_non_negative() {
    let mut spec: ChartSpec = serde_json::from_value(serde_json::json!({
        "type":"bubble",
        "series":[{"name":"a","points":[{"x":1,"y":2,"size":4}]}]
    }))
    .unwrap();
    spec.series[0].points[0].size = Some(-1.0);
    let error = render(&spec).unwrap_err();
    assert!(error.contains("non-negative"), "{error}");

    spec.series[0].points[0].size = Some(f64::NAN);
    assert!(render(&spec).unwrap_err().contains("finite"));
}

#[test]
fn short_hex_colors_receive_alpha_in_filled_xy_charts() {
    let input = r##"{
      "type":"area",
      "series":[{"name":"a","color":"#abc","points":[{"x":1,"y":2},{"x":2,"y":3}]}]
    }"##;
    let output = render_json(input).unwrap();
    assert!(output.svg.contains("#aabbcc33"), "{}", output.svg);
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
fn validation_rejects_unsafe_color_strings() {
    let inputs = [
        r#"{"type":"column","values":[{"label":"a","value":2,"color":"red\" onload=\"alert(1)"}]}"#,
        r#"{"type":"line","series":[{"name":"a","color":"red\" onload=\"alert(1)","points":[{"x":1,"y":2},{"x":2,"y":3}]}]}"#,
        r#"{"type":"heatmap","heatmap":{"columns":["a"],"rows":[{"label":"x","values":[1]}],"max_color":"url(https://evil.example)"}}"#,
        r#"{"type":"opposing_benches","parties":[{"party":"A","seats":1,"color":"red;fill:url(x)"}]} "#,
        r#"{"type":"column","values":[{"label":"a","value":2,"color":"url&#x28https://evil.example"}]}"#,
    ];
    for input in inputs {
        let error = render_json(input).unwrap_err();
        assert!(error.contains("invalid color"), "{input}: {error}");
    }
}

#[test]
fn interpolation_colors_must_be_hexadecimal() {
    let inputs = [
        r#"{"type":"heatmap","heatmap":{"columns":["a"],"rows":[{"label":"x","values":[1]}],"max_color":"red"}}"#,
        r#"{"type":"map","map":{"code":"world","min_color":"red","regions":[{"id":"US","value":1}]}}"#,
    ];
    for input in inputs {
        let error = render_json(input).unwrap_err();
        assert!(error.contains("hexadecimal"), "{input}: {error}");
    }
}

#[test]
fn legislative_seat_totals_are_checked_before_counting() {
    let input = r#"{
      "type":"opposing_benches",
      "parties":[
        {"party":"A","seats":4294967295,"color":"red"},
        {"party":"B","seats":4294967295,"color":"blue"}
      ]
    }"#;
    let error = render_json(input).unwrap_err();
    assert!(error.contains("at most 2000 seats"), "{error}");
}

#[test]
fn legislative_charts_use_distinct_assembly_layouts() {
    let benches = render_json(&example_chart("opposing_benches").unwrap().to_string()).unwrap();
    let hemicycle = render_json(&example_chart("hemicycle").unwrap().to_string()).unwrap();

    assert!(benches.svg.contains("id=\"opposing-benches-layout\""));
    assert!(!benches.svg.contains("id=\"hemicycle-layout\""));
    assert!(hemicycle.svg.contains("id=\"hemicycle-layout\""));
    assert!(!hemicycle.svg.contains("id=\"opposing-benches-layout\""));
    assert_ne!(benches.svg, hemicycle.svg);
}

#[test]
fn hemicycle_renders_majority_threshold() {
    let example = example_chart("hemicycle").unwrap();
    let output = render_json(&example.to_string()).unwrap();
    assert!(output.svg.contains("majority"));
}

#[test]
fn hemicycle_party_order_runs_left_to_right() {
    let input = r#"{
      "type":"hemicycle",
      "parties":[
        {"party":"Left","seats":8,"color":"red"},
        {"party":"Right","seats":8,"color":"blue"}
      ]
    }"#;
    let output = render_json(input).unwrap();
    let layout = output
        .svg
        .split("<g id=\"hemicycle-layout\">")
        .nth(1)
        .and_then(|rest| rest.split("</g>").next())
        .unwrap();
    assert!(
        layout.find("fill=\"red\"").unwrap() < layout.find("fill=\"blue\"").unwrap(),
        "{layout}"
    );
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
    assert!(!output.svg.contains(":hover"));
    assert!(!output.svg.contains("transition:"));
}

#[test]
fn amcharts_credit_is_preserved_in_embedded_maps() {
    let input = r#"{"type":"map","map":{"code":"ecu","regions":[]}}"#;
    let output = render_json(input).unwrap();
    assert!(output.svg.contains("amcharts-credit"));
    assert!(output.svg.contains("https://www.amcharts.com/svg-maps/"));
}

#[test]
fn amcharts_xlink_namespace_is_preserved() {
    let input = r#"{"type":"map","map":{"code":"ecu","regions":[]}}"#;
    let output = render_json(input).unwrap();
    if output.svg.contains("xlink:href") {
        assert!(output.svg.contains("xmlns:xlink="));
    }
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
            assert!(!output.svg.contains(":hover"));
            assert!(!output.svg.contains("transition:"));
            count += 1;
        }
    }
    assert_eq!(count, 421);
}
