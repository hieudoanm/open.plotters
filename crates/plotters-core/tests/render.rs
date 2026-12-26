use plot::{
    ChartSpec, chart_types, example_chart, example_map, map_catalog, map_regions, render,
    render_json,
};

#[test]
fn examples_validate_against_declared_kind() {
    assert_eq!(chart_types().len(), 79);
    assert_eq!(chart_types().iter().filter(|item| item.basic).count(), 72);
    for item in chart_types() {
        let example = example_chart(&item.kind).unwrap();
        assert_eq!(example["type"].as_str().unwrap(), item.kind);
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
        (
            r#"{"type":"stream_graph","labels":["a","b"],"series":[{"name":"s","values":[1,2]}]}"#,
            "streamgraph",
        ),
        (
            r#"{"type":"lollipop_chart","values":[{"label":"a","value":1}]}"#,
            "lollipop",
        ),
        (
            r#"{"type":"rose","values":[{"label":"a","value":1}]}"#,
            "polar_area",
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
fn matrix_charts_validate_series_shape() {
    for kind in [
        "grouped_column",
        "stacked_column",
        "grouped_bar",
        "stacked_bar",
    ] {
        let example = example_chart(kind).unwrap();
        let output = render_json(&example.to_string()).unwrap();
        assert!(output.svg.contains("<rect"), "{kind}");
    }

    let input = r#"{
      "type":"grouped_column",
      "labels":["Q1","Q2"],
      "series":[{"name":"A","values":[1]}]
    }"#;
    let error = render_json(input).unwrap_err();
    assert!(error.contains("match labels[] length"), "{error}");
}

#[test]
fn added_chart_validation_is_explicit() {
    let cases = [
        (
            r#"{"type":"funnel","values":[{"label":"a","value":2},{"label":"b","value":-1}]}"#,
            "negative",
        ),
        (
            r#"{"type":"gauge","values":[{"label":"a","value":101}]}"#,
            "between 0 and 100",
        ),
        (
            r#"{"type":"treemap","values":[{"label":"a","value":2},{"label":"b","value":-1}]}"#,
            "negative",
        ),
        (
            r#"{"type":"violin","series":[{"name":"a","values":[2,2,2]}]}"#,
            "identical",
        ),
        (r#"{"type":"waterfall","values":[]}"#, "values[]"),
        (
            r#"{"type":"streamgraph","labels":["a","b"],"series":[{"name":"s","values":[1,-2]}]}"#,
            "negative",
        ),
        (
            r#"{"type":"streamgraph","labels":["a","b"],"series":[{"name":"s","values":[1]}]}"#,
            "match labels[] length",
        ),
        (
            r#"{"type":"polar_area","values":[{"label":"a","value":2},{"label":"b","value":-1}]}"#,
            "negative",
        ),
        (r#"{"type":"lollipop","values":[]}"#, "values[]"),
    ];
    for (input, expected) in cases {
        let error = render_json(input).unwrap_err();
        assert!(error.contains(expected), "{input}: {error}");
    }
}

#[test]
fn added_chart_types_render_distinct_marks() {
    let streamgraph = render_json(&example_chart("streamgraph").unwrap().to_string()).unwrap();
    assert!(streamgraph.svg.contains(" C "), "{}", streamgraph.svg);
    assert!(streamgraph.svg.contains("stroke-dasharray"));
    for path in streamgraph.svg.split("<path").skip(1) {
        let coordinates = path
            .split('"')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .filter_map(|token| token.parse::<f64>().ok())
            .collect::<Vec<_>>();
        for y in coordinates.iter().skip(1).step_by(2) {
            assert!(
                (50.0..=352.0).contains(y),
                "streamgraph y coordinate {y} escaped the plot area"
            );
        }
    }

    let polar_area = render_json(&example_chart("polar_area").unwrap().to_string()).unwrap();
    assert!(polar_area.svg.contains("<path"), "{}", polar_area.svg);
    assert!(polar_area.svg.contains("max</text>"), "{}", polar_area.svg);

    let lollipop = render_json(&example_chart("lollipop").unwrap().to_string()).unwrap();
    assert!(lollipop.svg.contains("<line"), "{}", lollipop.svg);
    assert!(lollipop.svg.contains("<circle"), "{}", lollipop.svg);
}

#[test]
fn map_regions_expose_country_subdivisions() {
    let canada = map_regions("can", None).unwrap();
    assert_eq!(canada.len(), 13);
    assert!(
        canada
            .iter()
            .any(|region| region.id == "CA-ON" && region.label == "Ontario")
    );

    let usa = map_regions("usa", None).unwrap();
    assert_eq!(usa.len(), 51);
    assert!(
        usa.iter()
            .any(|region| region.id == "US-CA" && region.label == "California")
    );

    let usa_hexagon = map_regions("usa", Some("hexagon")).unwrap();
    assert_eq!(usa_hexagon.len(), 51);
    assert!(
        usa_hexagon
            .iter()
            .any(|region| region.id == "CA" && region.label == "California")
    );
}

#[test]
fn country_map_examples_render_subdivision_fills() {
    let canada = example_map("can", None).unwrap();
    assert_eq!(
        canada["title"].as_str().unwrap(),
        "Canada first-level regions"
    );
    let output = render_json(&canada.to_string()).unwrap();
    assert!(output.svg.contains("path[id=\"CA-"), "{}", output.svg);

    let usa = example_map("usa", None).unwrap();
    let output = render_json(&usa.to_string()).unwrap();
    assert!(output.svg.contains("path[id=\"US-"), "{}", output.svg);

    let usa_hexagon = example_map("usa", Some("hexagon")).unwrap();
    let output = render_json(&usa_hexagon.to_string()).unwrap();
    assert!(output.svg.contains(".state[data-state="), "{}", output.svg);

    for code in ["ind", "bra", "jpn", "deu"] {
        let example = example_map(code, None).unwrap();
        render_json(&example.to_string()).unwrap();
    }
}

#[test]
fn every_map_geometry_exposes_regions_and_renders_examples() {
    let mut geometries = 0usize;
    for entry in map_catalog() {
        let mut variants = vec![None];
        variants.extend(
            entry
                .variants
                .iter()
                .map(|variant| Some(variant.id.as_str())),
        );
        for variant in variants {
            geometries += 1;
            let regions = map_regions(&entry.code, variant)
                .unwrap_or_else(|error| panic!("{} {:?}: {error}", entry.code, variant));
            assert!(
                regions
                    .iter()
                    .all(|region| !region.id.is_empty() && !region.label.is_empty()),
                "{} {:?} exposes blank region metadata",
                entry.code,
                variant
            );
            let example = example_map(&entry.code, variant)
                .unwrap_or_else(|error| panic!("{} {:?}: {error}", entry.code, variant));
            render_json(&example.to_string())
                .unwrap_or_else(|error| panic!("{} {:?}: {error}", entry.code, variant));
        }
    }
    assert_eq!(geometries, 421);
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
    assert!(usa.file.is_some());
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
fn usa_hexagon_variant_uses_cartogram_state_ids() {
    let input = r#"{
      "type":"map",
      "map":{"code":"usa","variant":"hexagon","regions":[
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
fn usa_outline_defaults_to_state_geometry() {
    let input = r#"{
      "type":"map",
      "map":{"code":"usa","regions":[
        {"id":"US-CA","value":39},{"id":"US-TX","value":30},{"id":"US-NY","value":20}
      ]}
    }"#;
    let output = render_json(input).unwrap();
    assert!(output.svg.contains("id=\"US-CA\""));
    assert!(
        output
            .svg
            .contains(".plotters-map-content path[id=\"US-CA\"]")
    );
    assert!(output.svg.contains("amcharts-credit"));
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

#[test]
fn palette_overrides_default_data_colors() {
    let svg = render_json(
        r##"{"type":"pie","palette":["#ff0000","#00ff00","#0000ff"],
        "values":[{"label":"a","value":1},{"label":"b","value":2},{"label":"c","value":3},{"label":"d","value":4}]}"##,
    )
    .unwrap()
    .svg;
    assert!(svg.contains("#ff0000"), "{svg}");
    assert!(svg.contains("#00ff00"), "{svg}");
    assert!(svg.contains("#0000ff"), "{svg}");
    // the fourth slice cycles back to the first palette color (slice + legend swatch)
    assert_eq!(svg.matches("#ff0000").count(), 4, "{svg}");
    assert!(!svg.contains("#2563eb"), "{svg}");
}

#[test]
fn palette_applies_to_series_colors() {
    let svg = render_json(
        r##"{"type":"line","palette":["#111111","#222222"],
        "series":[
          {"name":"a","points":[{"x":1,"y":1},{"x":2,"y":2}]},
          {"name":"b","color":"#abcdef","points":[{"x":1,"y":2},{"x":2,"y":1}]}
        ]}"##,
    )
    .unwrap()
    .svg;
    assert!(svg.contains("#111111"), "{svg}");
    // explicit series colors still win over the palette
    assert!(svg.contains("#abcdef"), "{svg}");
    assert!(!svg.contains("#222222"), "{svg}");
}

#[test]
fn theme_color_overrides_restyle_chart_chrome() {
    let svg = render_json(
        r##"{"type":"column","title":"T","colors":{"background":"#000000","foreground":"#eeeeee","grid":"#333333","axis":"#555555","muted":"#777777","panel":"#111111"},
        "values":[{"label":"a","value":1}]}"##,
    )
    .unwrap()
    .svg;
    assert!(svg.contains("fill=\"#000000\""), "{svg}");
    assert!(svg.contains("#eeeeee"), "{svg}");
    assert!(svg.contains("#333333"), "{svg}");
    assert!(svg.contains("#555555"), "{svg}");
}

#[test]
fn invalid_palette_and_theme_colors_are_rejected() {
    for spec in [
        r##"{"type":"pie","palette":["url(evil)"],"values":[{"label":"a","value":1}]}"##,
        r##"{"type":"pie","palette":["red;"],"values":[{"label":"a","value":1}]}"##,
        r##"{"type":"pie","colors":{"background":"<script>"},"values":[{"label":"a","value":1}]}"##,
        r##"{"type":"pie","colors":{"grid":"url(x)"},"values":[{"label":"a","value":1}]}"##,
    ] {
        let error = render_json(spec).unwrap_err();
        assert!(error.contains("invalid color"), "{error}");
    }
}

#[test]
fn empty_palette_falls_back_to_default_colors() {
    let svg = render_json(r##"{"type":"pie","palette":[],"values":[{"label":"a","value":1}]}"##)
        .unwrap()
        .svg;
    assert!(svg.contains("#2563eb"), "{svg}");
}

#[test]
fn new_chart_kind_aliases_are_accepted() {
    let cases = [
        (
            r#"{"type":"step","series":[{"name":"s","points":[{"x":1,"y":1},{"x":2,"y":2}]}]}"#,
            "step_line",
        ),
        (
            r#"{"type":"cleveland","values":[{"label":"a","value":1}]}"#,
            "dot_plot",
        ),
        (
            r#"{"type":"pareto_chart","values":[{"label":"a","value":1}]}"#,
            "pareto",
        ),
        (
            r#"{"type":"radial-bar","values":[{"label":"a","value":1}]}"#,
            "radial_bar",
        ),
        (
            r#"{"type":"jitter","series":[{"name":"s","values":[1,2,3]}]}"#,
            "strip_plot",
        ),
        (
            r#"{"type":"swarm","series":[{"name":"s","values":[1,2,3]}]}"#,
            "beeswarm",
        ),
        (
            r#"{"type":"kde","series":[{"name":"s","values":[1,2,3]}]}"#,
            "density",
        ),
        (
            r#"{"type":"joyplot","series":[{"name":"s","values":[1,2,3]}]}"#,
            "ridgeline",
        ),
        (
            r#"{"type":"empirical_cdf","series":[{"name":"s","values":[1,2,3]}]}"#,
            "ecdf",
        ),
        (
            r#"{"type":"dumbbell_chart","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "dumbbell",
        ),
        (
            r#"{"type":"slopegraph","labels":["a","b"],"series":[{"name":"x","values":[1,2]}]}"#,
            "slope",
        ),
        (
            r#"{"type":"parallel","labels":["a","b"],"series":[{"name":"x","values":[1,2]}]}"#,
            "parallel_coordinates",
        ),
    ];
    for (spec, kind) in cases {
        let output = render_json(spec).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(output.kind, kind);
    }
}

#[test]
fn new_chart_types_validate_their_payloads() {
    let cases = [
        (
            r#"{"type":"step_line","series":[{"name":"s","points":[{"x":1,"y":1}]}]}"#,
            "at least two points",
        ),
        (r#"{"type":"dot_plot","values":[]}"#, "values[]"),
        (
            r#"{"type":"pareto","values":[{"label":"a","value":-1}]}"#,
            "non-negative",
        ),
        (
            r#"{"type":"pareto","values":[{"label":"a","value":0}]}"#,
            "positive",
        ),
        (
            r#"{"type":"radial_bar","values":[{"label":"a","value":-2}]}"#,
            "non-negative",
        ),
        (
            r#"{"type":"radial_bar","values":[{"label":"a","value":0}]}"#,
            "positive",
        ),
        (
            r#"{"type":"strip_plot","series":[{"name":"s","values":[1,1,1]}]}"#,
            "identical",
        ),
        (
            r#"{"type":"beeswarm","series":[{"name":"s","values":[1,1,1]}]}"#,
            "identical",
        ),
        (
            r#"{"type":"density","series":[{"name":"s","values":[1,1,1]}]}"#,
            "identical",
        ),
        (
            r#"{"type":"ridgeline","series":[{"name":"s","values":[1,1,1]}]}"#,
            "identical",
        ),
        (
            r#"{"type":"ecdf","series":[{"name":"s","values":[1,1,1]}]}"#,
            "identical",
        ),
        (
            r#"{"type":"dumbbell","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"slope","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "at least two labels",
        ),
        (
            r#"{"type":"parallel_coordinates","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "at least two labels",
        ),
    ];
    for (spec, expected) in cases {
        let error = render_json(spec).unwrap_err();
        assert!(
            error.contains(expected),
            "{error} should contain {expected}"
        );
    }
}

#[test]
fn new_chart_types_render_distinct_marks() {
    let step = render_json(&example_chart("step_line").unwrap().to_string()).unwrap();
    assert!(step.svg.matches(" L ").count() >= 10, "{}", step.svg);

    let dot_plot = render_json(&example_chart("dot_plot").unwrap().to_string()).unwrap();
    assert!(dot_plot.svg.contains("<circle"), "{}", dot_plot.svg);

    let pareto = render_json(&example_chart("pareto").unwrap().to_string()).unwrap();
    assert!(pareto.svg.contains("100%"), "{}", pareto.svg);
    assert!(pareto.svg.contains("<rect"), "{}", pareto.svg);

    let radial_bar = render_json(&example_chart("radial_bar").unwrap().to_string()).unwrap();
    assert!(
        radial_bar.svg.contains("stroke-linecap=\"round\""),
        "{}",
        radial_bar.svg
    );

    for kind in ["strip_plot", "beeswarm", "density", "ridgeline", "ecdf"] {
        let output = render_json(&example_chart(kind).unwrap().to_string())
            .unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert!(output.svg.starts_with("<svg"), "{kind}");
        assert!(output.svg.len() > 1000, "{kind} output suspiciously small");
    }
    let density = render_json(&example_chart("density").unwrap().to_string()).unwrap();
    assert!(density.svg.contains("<path"), "{}", density.svg);
    let ecdf = render_json(&example_chart("ecdf").unwrap().to_string()).unwrap();
    assert!(ecdf.svg.contains("100%"), "{}", ecdf.svg);

    let dumbbell = render_json(&example_chart("dumbbell").unwrap().to_string()).unwrap();
    assert!(dumbbell.svg.contains("<line"), "{}", dumbbell.svg);
    assert!(
        dumbbell.svg.matches("<circle").count() >= 10,
        "{}",
        dumbbell.svg
    );

    let slope = render_json(&example_chart("slope").unwrap().to_string()).unwrap();
    assert!(slope.svg.contains("Alpha"), "{}", slope.svg);

    let parallel =
        render_json(&example_chart("parallel_coordinates").unwrap().to_string()).unwrap();
    assert!(parallel.svg.contains("Speed"), "{}", parallel.svg);
}

#[test]
fn beeswarm_and_strip_plot_are_deterministic() {
    for kind in ["beeswarm", "strip_plot"] {
        let example = example_chart(kind).unwrap().to_string();
        let first = render_json(&example).unwrap().svg;
        let second = render_json(&example).unwrap().svg;
        assert_eq!(first, second, "{kind} must be deterministic");
    }
}

#[test]
fn round_two_chart_kind_aliases_are_accepted() {
    let cases = [
        (
            r#"{"type":"needle","series":[{"name":"s","points":[{"x":1,"y":1},{"x":2,"y":2}]}]}"#,
            "stem",
        ),
        (
            r#"{"type":"hexagonal_binning","series":[{"name":"s","points":[{"x":1,"y":1},{"x":2,"y":2}]}]}"#,
            "hexbin",
        ),
        (
            r#"{"type":"stacked-area","labels":["a","b"],"series":[{"name":"x","values":[1,2]}]}"#,
            "stacked_area",
        ),
        (
            r#"{"type":"waffle_chart","values":[{"label":"a","value":1}]}"#,
            "waffle",
        ),
        (
            r#"{"type":"tornado","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "population_pyramid",
        ),
        (
            r#"{"type":"mosaic","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "marimekko",
        ),
        (
            r#"{"type":"horizon_chart","labels":["a","b"],"series":[{"name":"x","values":[1,2]}]}"#,
            "horizon",
        ),
        (
            r#"{"type":"percent_stacked_column","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "percent_column",
        ),
        (
            r#"{"type":"bullet_graph","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "bullet",
        ),
        (
            r#"{"type":"sunburst","values":[{"label":"a/b","value":1}]}"#,
            "sunburst",
        ),
        (
            r#"{"type":"partition","values":[{"label":"a/b","value":1}]}"#,
            "icicle",
        ),
        (
            r#"{"type":"balloon","heatmap":{"columns":["a"],"rows":[{"label":"r","values":[1]}]}}"#,
            "matrix_bubble",
        ),
    ];
    for (spec, kind) in cases {
        let output = render_json(spec).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(output.kind, kind);
    }
}

#[test]
fn round_two_chart_types_validate_their_payloads() {
    let cases = [
        (
            r#"{"type":"stacked_area","labels":["a"],"series":[{"name":"x","values":[-1]}]}"#,
            "negative",
        ),
        (
            r#"{"type":"percent_column","labels":["a"],"series":[{"name":"x","values":[0]}]}"#,
            "positive total",
        ),
        (
            r#"{"type":"population_pyramid","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"marimekko","labels":["a"],"series":[{"name":"x","values":[0]}]}"#,
            "positive total",
        ),
        (
            r#"{"type":"horizon","labels":["a"],"series":[{"name":"x","values":[-1]}]}"#,
            "negative",
        ),
        (
            r#"{"type":"bullet","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"waffle","values":[{"label":"a","value":0}]}"#,
            "positive total",
        ),
        (
            r#"{"type":"sunburst","values":[{"label":"/","value":1}]}"#,
            "must not be empty",
        ),
        (
            r#"{"type":"icicle","values":[{"label":"a","value":-1}]}"#,
            "negative",
        ),
        (r#"{"type":"matrix_bubble"}"#, "heatmap object"),
        (
            r#"{"type":"hexbin","series":[{"name":"s","points":[]}]}"#,
            "at least one point",
        ),
    ];
    for (spec, expected) in cases {
        let error = render_json(spec).unwrap_err();
        assert!(
            error.contains(expected),
            "{error} should contain {expected}"
        );
    }
}

#[test]
fn round_two_chart_types_render_distinct_marks() {
    let stem = render_json(&example_chart("stem").unwrap().to_string()).unwrap();
    assert!(stem.svg.matches("<line").count() >= 8, "{}", stem.svg);
    assert!(stem.svg.matches("<circle").count() >= 8, "{}", stem.svg);

    let hexbin = render_json(&example_chart("hexbin").unwrap().to_string()).unwrap();
    assert!(hexbin.svg.matches("<path").count() >= 10, "{}", hexbin.svg);

    let stacked_area = render_json(&example_chart("stacked_area").unwrap().to_string()).unwrap();
    assert!(
        stacked_area.svg.matches(" Z").count() >= 4,
        "{}",
        stacked_area.svg
    );

    let percent_column =
        render_json(&example_chart("percent_column").unwrap().to_string()).unwrap();
    assert!(
        percent_column.svg.contains("100%"),
        "{}",
        percent_column.svg
    );

    let pyramid = render_json(&example_chart("population_pyramid").unwrap().to_string()).unwrap();
    assert!(pyramid.svg.contains("Male"), "{}", pyramid.svg);
    assert!(
        pyramid.svg.matches("<rect").count() >= 12,
        "{}",
        pyramid.svg
    );

    let marimekko = render_json(&example_chart("marimekko").unwrap().to_string()).unwrap();
    assert!(marimekko.svg.contains("Americas"), "{}", marimekko.svg);

    let horizon = render_json(&example_chart("horizon").unwrap().to_string()).unwrap();
    assert!(horizon.svg.contains("API"), "{}", horizon.svg);
    assert!(horizon.svg.matches("<path").count() >= 6, "{}", horizon.svg);

    let bullet = render_json(&example_chart("bullet").unwrap().to_string()).unwrap();
    assert!(bullet.svg.contains("Revenue"), "{}", bullet.svg);

    let waffle = render_json(&example_chart("waffle").unwrap().to_string()).unwrap();
    assert!(waffle.svg.matches("<rect").count() >= 100, "{}", waffle.svg);

    for kind in ["sunburst", "icicle"] {
        let output = render_json(&example_chart(kind).unwrap().to_string())
            .unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert!(
            output.svg.contains("Platform") || output.svg.contains("Media"),
            "{kind}: {}",
            output.svg
        );
    }

    let matrix_bubble = render_json(&example_chart("matrix_bubble").unwrap().to_string()).unwrap();
    assert!(
        matrix_bubble.svg.matches("<circle").count() >= 15,
        "{}",
        matrix_bubble.svg
    );
}

#[test]
fn round_two_charts_are_deterministic() {
    for kind in ["hexbin", "waffle", "horizon", "sunburst", "icicle"] {
        let example = example_chart(kind).unwrap().to_string();
        let first = render_json(&example).unwrap().svg;
        let second = render_json(&example).unwrap().svg;
        assert_eq!(first, second, "{kind} must be deterministic");
        assert!(!first.contains("NaN"), "{kind} emitted NaN");
        assert!(!first.contains("Infinity"), "{kind} emitted Infinity");
    }
}

#[test]
fn round_three_chart_kind_aliases_are_accepted() {
    let cases = [
        (
            r#"{"type":"trajectory","series":[{"name":"s","points":[{"x":1,"y":1},{"x":2,"y":2}]}]}"#,
            "connected_scatter",
        ),
        (
            r#"{"type":"percent_stacked_area","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "percent_area",
        ),
        (
            r#"{"type":"confidence_band","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "range_area",
        ),
        (
            r#"{"type":"trellis","labels":["a","b"],"series":[{"name":"x","values":[1,2]}]}"#,
            "small_multiples",
        ),
        (
            r#"{"type":"circular_barplot","values":[{"label":"a","value":1}]}"#,
            "radial_column",
        ),
        (
            r#"{"type":"proportional_circles","values":[{"label":"a","value":1}]}"#,
            "packed_bubble",
        ),
        (
            r#"{"type":"qq","series":[{"name":"s","values":[1,2,3]}]}"#,
            "qq_plot",
        ),
        (
            r#"{"type":"raincloud_plot","series":[{"name":"s","values":[1,2,3]}]}"#,
            "raincloud",
        ),
        (
            r#"{"type":"tree_diagram","values":[{"label":"a/b","value":1}]}"#,
            "tree",
        ),
        (
            r#"{"type":"gantt_chart","intervals":[{"label":"a","start":1,"end":2}]}"#,
            "gantt",
        ),
        (
            r#"{"type":"ohlc","candles":[{"label":"a","open":1,"high":2,"low":0.5,"close":1.5}]}"#,
            "candlestick",
        ),
        (
            r#"{"type":"alluvial","links":[{"source":"a","target":"b","value":1}]}"#,
            "sankey",
        ),
    ];
    for (spec, kind) in cases {
        let output = render_json(spec).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(output.kind, kind);
    }
}

#[test]
fn round_three_chart_types_validate_their_payloads() {
    let cases = [
        (
            r#"{"type":"range_area","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"percent_area","labels":["a"],"series":[{"name":"x","values":[0]}]}"#,
            "positive total",
        ),
        (
            r#"{"type":"connected_scatter","series":[{"name":"s","points":[{"x":1,"y":1}]}]}"#,
            "at least two points",
        ),
        (
            r#"{"type":"radial_column","values":[{"label":"a","value":-1}]}"#,
            "non-negative",
        ),
        (
            r#"{"type":"packed_bubble","values":[{"label":"a","value":0}]}"#,
            "positive total",
        ),
        (
            r#"{"type":"qq_plot","series":[{"name":"s","values":[1]}]}"#,
            "at least two samples",
        ),
        (
            r#"{"type":"raincloud","series":[{"name":"s","values":[1]}]}"#,
            "at least two samples",
        ),
        (r#"{"type":"gantt"}"#, "intervals[]"),
        (
            r#"{"type":"gantt","intervals":[{"label":"a","start":3,"end":2}]}"#,
            "must not be before start",
        ),
        (r#"{"type":"candlestick"}"#, "candles[]"),
        (
            r#"{"type":"candlestick","candles":[{"label":"a","open":1,"high":1,"low":2,"close":1.5}]}"#,
            "must not be below low",
        ),
        (r#"{"type":"sankey"}"#, "links[]"),
        (
            r#"{"type":"sankey","links":[{"source":"a","target":"a","value":1}]}"#,
            "same node twice",
        ),
        (
            r#"{"type":"sankey","links":[{"source":"a","target":"b","value":1},{"source":"b","target":"a","value":1}]}"#,
            "cycles",
        ),
        (
            r#"{"type":"sankey","links":[{"source":"a","target":"b","value":-1}]}"#,
            "positive",
        ),
    ];
    for (spec, expected) in cases {
        let error = render_json(spec).unwrap_err();
        assert!(
            error.contains(expected),
            "{error} should contain {expected}"
        );
    }
}

#[test]
fn round_three_chart_types_render_distinct_marks() {
    let connected = render_json(&example_chart("connected_scatter").unwrap().to_string()).unwrap();
    assert!(
        connected.svg.matches("<circle").count() >= 8,
        "{}",
        connected.svg
    );

    let range_area = render_json(&example_chart("range_area").unwrap().to_string()).unwrap();
    assert!(range_area.svg.contains(" Z"), "{}", range_area.svg);
    assert!(range_area.svg.contains("Low"), "{}", range_area.svg);

    let percent_area = render_json(&example_chart("percent_area").unwrap().to_string()).unwrap();
    assert!(percent_area.svg.contains("100%"), "{}", percent_area.svg);

    let multiples = render_json(&example_chart("small_multiples").unwrap().to_string()).unwrap();
    assert!(multiples.svg.contains("North"), "{}", multiples.svg);
    assert!(multiples.svg.contains("West"), "{}", multiples.svg);

    let radial_column = render_json(&example_chart("radial_column").unwrap().to_string()).unwrap();
    assert!(
        radial_column.svg.matches("<path").count() >= 5,
        "{}",
        radial_column.svg
    );

    let packed = render_json(&example_chart("packed_bubble").unwrap().to_string()).unwrap();
    assert!(packed.svg.contains("Engineering"), "{}", packed.svg);

    let qq = render_json(&example_chart("qq_plot").unwrap().to_string()).unwrap();
    assert!(qq.svg.contains("stroke-dasharray"), "{}", qq.svg);

    let raincloud = render_json(&example_chart("raincloud").unwrap().to_string()).unwrap();
    assert!(raincloud.svg.contains("v1"), "{}", raincloud.svg);
    assert!(
        raincloud.svg.matches("<path").count() >= 3,
        "{}",
        raincloud.svg
    );

    let tree = render_json(&example_chart("tree").unwrap().to_string()).unwrap();
    assert!(tree.svg.contains("Company"), "{}", tree.svg);
    assert!(tree.svg.contains("Platform"), "{}", tree.svg);

    let gantt = render_json(&example_chart("gantt").unwrap().to_string()).unwrap();
    assert!(gantt.svg.contains("Research"), "{}", gantt.svg);
    assert!(gantt.svg.contains("Discovery"), "{}", gantt.svg);

    let candles = render_json(&example_chart("candlestick").unwrap().to_string()).unwrap();
    assert!(candles.svg.matches("<rect").count() >= 6, "{}", candles.svg);

    let sankey = render_json(&example_chart("sankey").unwrap().to_string()).unwrap();
    assert!(sankey.svg.contains("Visits"), "{}", sankey.svg);
    assert!(sankey.svg.contains("Paying"), "{}", sankey.svg);
    assert!(sankey.svg.matches(" C ").count() >= 6, "{}", sankey.svg);
}

#[test]
fn round_three_charts_are_deterministic() {
    for kind in [
        "packed_bubble",
        "raincloud",
        "tree",
        "sankey",
        "qq_plot",
        "small_multiples",
    ] {
        let example = example_chart(kind).unwrap().to_string();
        let first = render_json(&example).unwrap().svg;
        let second = render_json(&example).unwrap().svg;
        assert_eq!(first, second, "{kind} must be deterministic");
        assert!(!first.contains("NaN"), "{kind} emitted NaN");
        assert!(!first.contains("Infinity"), "{kind} emitted Infinity");
    }
}

#[test]
fn round_four_chart_kind_aliases_are_accepted() {
    let cases = [
        (
            r#"{"type":"scatterplot_matrix","labels":["a","b"],"series":[{"name":"x","values":[1,2]}]}"#,
            "splom",
        ),
        (
            r#"{"type":"chord_diagram","heatmap":{"rows":[{"label":"a","values":[0,1]},{"label":"b","values":[1,0]}]}}"#,
            "chord",
        ),
        (
            r#"{"type":"arc_diagram","links":[{"source":"a","target":"b","value":1}]}"#,
            "arc",
        ),
        (
            r#"{"type":"node_link","links":[{"source":"a","target":"b","value":1}]}"#,
            "network",
        ),
        (
            r#"{"type":"tag_cloud","values":[{"label":"a","value":1}]}"#,
            "word_cloud",
        ),
        (
            r#"{"type":"venn_diagram","values":[{"label":"a","value":1},{"label":"b","value":1}]}"#,
            "venn",
        ),
        (
            r#"{"type":"bump_chart","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "bump",
        ),
        (
            r#"{"type":"deviation_area","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "difference_area",
        ),
        (
            r#"{"type":"nested_bar","labels":["a"],"series":[{"name":"x","values":[2]},{"name":"y","values":[1]}]}"#,
            "bar_in_bar",
        ),
        (
            r#"{"type":"floating_column","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "range_column",
        ),
        (
            r#"{"type":"floating_bar","labels":["a"],"series":[{"name":"x","values":[1]},{"name":"y","values":[2]}]}"#,
            "range_bar",
        ),
        (
            r#"{"type":"normalized_bar","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "percent_bar",
        ),
    ];
    for (spec, kind) in cases {
        let output = render_json(spec).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(output.kind, kind);
    }
}

#[test]
fn round_four_chart_types_validate_their_payloads() {
    let cases = [
        (
            r#"{"type":"splom","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "at least two",
        ),
        (
            r#"{"type":"chord","heatmap":{"rows":[{"label":"a","values":[0,1]},{"label":"b","values":[1]}]}}"#,
            "square",
        ),
        (
            r#"{"type":"chord","heatmap":{"rows":[{"label":"a","values":[0,0]},{"label":"b","values":[0,0]}]}}"#,
            "positive flow",
        ),
        (r#"{"type":"arc"}"#, "links[]"),
        (r#"{"type":"network"}"#, "links[]"),
        (
            r#"{"type":"network","links":[{"source":"a","target":"a","value":1}]}"#,
            "same node twice",
        ),
        (
            r#"{"type":"word_cloud","values":[{"label":"a","value":-1}]}"#,
            "positive",
        ),
        (
            r#"{"type":"venn","values":[{"label":"a","value":1}]}"#,
            "two or three distinct sets",
        ),
        (
            r#"{"type":"venn","values":[{"label":"a","value":1},{"label":"b","value":1},{"label":"c","value":1},{"label":"d","value":1}]}"#,
            "two or three distinct sets",
        ),
        (
            r#"{"type":"difference_area","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"bar_in_bar","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"range_column","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"range_bar","labels":["a"],"series":[{"name":"x","values":[1]}]}"#,
            "exactly two series",
        ),
        (
            r#"{"type":"percent_bar","labels":["a"],"series":[{"name":"x","values":[0]}]}"#,
            "positive total",
        ),
    ];
    for (spec, expected) in cases {
        let error = render_json(spec).unwrap_err();
        assert!(
            error.contains(expected),
            "{error} should contain {expected}"
        );
    }
}

#[test]
fn round_four_chart_types_render_distinct_marks() {
    let chord = render_json(&example_chart("chord").unwrap().to_string()).unwrap();
    assert!(
        chord.svg.matches("<path").count() >= 8,
        "{}",
        chord.svg.len()
    );
    let cloud = render_json(&example_chart("word_cloud").unwrap().to_string()).unwrap();
    assert!(
        cloud.svg.contains("performance") && cloud.svg.contains("embedded"),
        "word cloud should place large and small words"
    );
    let venn = render_json(&example_chart("venn").unwrap().to_string()).unwrap();
    assert_eq!(venn.svg.matches("<circle").count(), 3);
    let bump = render_json(&example_chart("bump").unwrap().to_string()).unwrap();
    assert!(bump.svg.matches("<circle").count() >= 16);
    let network = render_json(&example_chart("network").unwrap().to_string()).unwrap();
    assert!(network.svg.matches("<line").count() >= 8);
}

#[test]
fn round_four_charts_are_deterministic() {
    for kind in [
        "splom",
        "chord",
        "arc",
        "network",
        "word_cloud",
        "venn",
        "bump",
        "difference_area",
        "bar_in_bar",
        "range_column",
        "range_bar",
        "percent_bar",
    ] {
        let example = example_chart(kind).unwrap().to_string();
        let first = render_json(&example).unwrap().svg;
        let second = render_json(&example).unwrap().svg;
        assert_eq!(first, second, "{kind} should be deterministic");
        assert!(!first.contains("NaN"), "{kind} should not emit NaN");
    }
}

#[test]
fn legislative_layouts_render_every_seat() {
    let groups = [
        ("hemicycle", "hemicycle-layout", 435usize),
        ("opposing_benches", "opposing-benches-layout", 650),
        ("horseshoe", "horseshoe-layout", 151),
        ("seat_grid", "seat-grid-layout", 720),
        ("seat_waffle", "seat-waffle-layout", 650),
    ];
    for (kind, group, total) in groups {
        let example = example_chart(kind).unwrap().to_string();
        let output = render_json(&example).unwrap();
        let marker = format!("<g id=\"{group}\">");
        let start = output
            .svg
            .find(&marker)
            .unwrap_or_else(|| panic!("{kind} missing {marker}"));
        let end = output.svg[start..].find("</g>").unwrap() + start;
        let inner = &output.svg[start..end];
        let marks = if kind == "seat_waffle" {
            inner.matches("<rect").count()
        } else {
            inner.matches("<circle").count()
        };
        assert_eq!(marks, total, "{kind} should draw one mark per seat");
        assert!(!output.svg.contains("NaN"), "{kind} should not emit NaN");
    }
}

#[test]
fn legislative_layout_aliases_are_accepted() {
    let cases = [
        (
            r#"{"type":"u_shape","parties":[{"party":"a","seats":3,"color":"red"}]}"#,
            "horseshoe",
        ),
        (
            r#"{"type":"rectangular_grid","parties":[{"party":"a","seats":3,"color":"red"}]}"#,
            "seat_grid",
        ),
        (
            r#"{"type":"chamber_waffle","parties":[{"party":"a","seats":3,"color":"red"}]}"#,
            "seat_waffle",
        ),
    ];
    for (spec, kind) in cases {
        let output = render_json(spec).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(output.kind, kind);
    }
}

#[test]
fn legislative_layouts_are_deterministic() {
    for kind in ["horseshoe", "seat_grid", "seat_waffle"] {
        let example = example_chart(kind).unwrap().to_string();
        let first = render_json(&example).unwrap().svg;
        let second = render_json(&example).unwrap().svg;
        assert_eq!(first, second, "{kind} should be deterministic");
    }
}

// ---- animation ----

fn animated(spec: &str) -> String {
    plot::render_json(spec).expect("animated spec renders").svg
}

#[test]
fn animation_absent_means_no_style_block() {
    let svg = plot::render_json(
        r#"{"type":"line","series":[{"name":"a","points":[{"x":0,"y":1},{"x":1,"y":2}]}]}"#,
    )
    .expect("renders")
    .svg;
    assert!(
        !svg.contains("<style>"),
        "static charts carry no style block"
    );
    assert!(
        !svg.contains("plta"),
        "static charts carry no animation classes"
    );
}

#[test]
fn animation_line_draws_in() {
    let svg = animated(
        r#"{"type":"line","animation":{},"series":[{"name":"a","points":[{"x":0,"y":1},{"x":1,"y":2},{"x":2,"y":3}]}]}"#,
    );
    assert!(svg.contains("<style>"));
    assert!(svg.contains("@keyframes plta-draw"));
    assert!(
        svg.contains("pathLength=\"1\""),
        "stroked paths normalise length"
    );
    assert!(svg.contains("plta-draw"));
    assert!(svg.contains("prefers-reduced-motion"));
}

#[test]
fn animation_injection_is_well_formed() {
    for kind in [
        "line", "column", "bar", "pie", "heatmap", "sankey", "scatter",
    ] {
        let mut spec = plot::example_chart(kind).expect("example");
        spec["animation"] = serde_json::json!({});
        let svg = plot::render_json(&spec.to_string()).expect("renders").svg;
        assert!(
            !svg.contains("/ class") && !svg.contains("/ style"),
            "{kind}: attributes must inject before the self-closing slash"
        );
        assert!(svg.contains("<style>"), "{kind} carries keyframes");
    }
}

#[test]
fn animation_columns_grow_vertical_bars_horizontal() {
    let column = animated(
        r#"{"type":"column","animation":{},"values":[{"label":"A","value":4},{"label":"B","value":7}]}"#,
    );
    assert!(
        column.contains("plta-grow-y"),
        "columns grow from the baseline"
    );
    let bar = animated(
        r#"{"type":"bar","animation":{},"values":[{"label":"A","value":4},{"label":"B","value":7}]}"#,
    );
    assert!(bar.contains("plta-grow-x"), "bars grow horizontally");
    assert!(!bar.contains("plta-grow-y"));
}

#[test]
fn animation_pie_fades() {
    let svg = animated(
        r#"{"type":"pie","animation":{},"values":[{"label":"A","value":4},{"label":"B","value":7}]}"#,
    );
    assert!(svg.contains("plta-fade"));
    assert!(!svg.contains("plta-grow"), "pie never grows");
    assert!(
        !svg.contains("plta-draw\""),
        "pie slices are filled, not drawn"
    );
}

#[test]
fn animation_effect_override() {
    let svg = animated(
        r#"{"type":"column","animation":{"effect":"fade"},"values":[{"label":"A","value":4}]}"#,
    );
    assert!(!svg.contains("plta-grow-y"), "forced fade suppresses grow");
    let svg = animated(
        r#"{"type":"pie","animation":{"effect":"draw"},"values":[{"label":"A","value":4},{"label":"B","value":2}]}"#,
    );
    assert!(
        svg.contains("@keyframes plta-draw"),
        "forced draw emits draw keyframes"
    );
}

#[test]
fn animation_custom_timing() {
    let svg = animated(
        r#"{"type":"column","animation":{"duration_ms":1200,"stagger_ms":80},"values":[{"label":"A","value":4},{"label":"B","value":5},{"label":"C","value":6}]}"#,
    );
    assert!(svg.contains("animation-duration:1200ms"));
    assert!(
        svg.contains("animation-delay:80ms"),
        "second mark staggers by 80ms"
    );
}

#[test]
fn animation_stagger_is_compressed_for_many_marks() {
    let mut values = String::new();
    for index in 0..60 {
        if index > 0 {
            values.push(',');
        }
        values.push_str(&format!(
            r#"{{"label":"L{index}","value":{}}}"#,
            index % 7 + 1
        ));
    }
    let spec = format!(r#"{{"type":"column","animation":{{}},"values":[{values}]}}"#);
    let svg = animated(&spec);
    // 60+ marks must still start within the one-second stagger budget.
    assert!(
        !svg.contains("animation-delay:1500ms"),
        "delays stay within budget"
    );
}

#[test]
fn animation_is_deterministic() {
    let spec = r#"{"type":"line","animation":{},"series":[{"name":"a","points":[{"x":0,"y":1},{"x":1,"y":2}]}]}"#;
    assert_eq!(animated(spec), animated(spec));
}

#[test]
fn animation_background_rect_stays_static() {
    let svg = animated(r#"{"type":"pie","animation":{},"values":[{"label":"A","value":4}]}"#);
    let rect_start = svg.find("<rect").expect("background rect");
    let rect_end = svg[rect_start..].find('>').expect("rect end") + rect_start;
    let first_rect = &svg[rect_start..rect_end];
    assert!(
        !first_rect.contains("plta"),
        "the canvas background must not animate: {first_rect}"
    );
}

// ---- themes ----

#[test]
fn thirty_six_themes_are_registered() {
    let themes = plot::themes();
    let list = themes.as_array().expect("array");
    assert_eq!(list.len(), 36);
    for entry in list {
        assert!(entry["name"].is_string());
        assert!(entry["dark"].is_boolean());
        assert!(entry["palette"].as_array().expect("palette").len() >= 6);
        for key in ["background", "foreground", "muted", "grid", "axis", "panel"] {
            assert!(entry["colors"][key].is_string(), "missing chrome {key}");
        }
    }
}

#[test]
fn every_theme_renders_every_family() {
    for theme in plot::model::ThemeName::ALL {
        for kind in [
            "line",
            "column",
            "pie",
            "heatmap",
            "sankey",
            "candlestick",
            "map",
        ] {
            let mut example = plot::example_chart(kind).expect("example");
            example["theme"] = serde_json::json!(theme.as_str());
            let svg = plot::render_json(&example.to_string())
                .unwrap_or_else(|error| panic!("{kind} in {}: {error}", theme.as_str()))
                .svg;
            assert!(svg.starts_with("<svg"), "{} in {}", kind, theme.as_str());
        }
    }
}

#[test]
fn theme_palette_replaces_default_data_colors() {
    let spec = |theme: &str| {
        format!(r#"{{"type":"column","theme":"{theme}","values":[{{"label":"A","value":4}}]}}"#)
    };
    let light = plot::render_json(&spec("light")).unwrap().svg;
    let noir = plot::render_json(&spec("noir")).unwrap().svg;
    assert!(light.contains("#2563eb"), "light keeps the default palette");
    assert!(!noir.contains("#2563eb"), "noir uses its own palette");
    assert!(noir.contains("#111827"), "noir data ink present");
}

#[test]
fn explicit_palette_still_overrides_theme() {
    let svg = plot::render_json(
        r##"{"type":"column","theme":"noir","palette":["#ff0000"],"values":[{"label":"A","value":4},{"label":"B","value":5}]}"##,
    )
    .unwrap()
    .svg;
    assert!(svg.contains("#ff0000"), "user palette wins over theme");
    assert!(!svg.contains("#111827\"/>") || svg.contains("#ff0000"));
}

#[test]
fn candlestick_keeps_semantic_colors_without_user_palette() {
    for theme in ["light", "noir", "neon"] {
        let mut example = plot::example_chart("candlestick").unwrap();
        example["theme"] = serde_json::json!(theme);
        let svg = plot::render_json(&example.to_string()).unwrap().svg;
        assert!(
            svg.contains("#34d399") && svg.contains("#fb7185"),
            "candles stay green/red in {theme}"
        );
    }
}

#[test]
fn candlestick_user_palette_overrides() {
    let mut example = plot::example_chart("candlestick").unwrap();
    example["palette"] = serde_json::json!(["#111111", "#222222"]);
    let svg = plot::render_json(&example.to_string()).unwrap().svg;
    assert!(svg.contains("#111111") && svg.contains("#222222"));
    assert!(!svg.contains("#34d399"));
}

#[test]
fn light_and_dark_are_byte_compatible_with_builtin_palette() {
    // An explicit copy of the built-in default palette must render exactly
    // like an empty palette in the light theme — the normalization only
    // materializes what the fallback chain already produced.
    let builtin = [
        "#2563eb", "#dc2626", "#16a34a", "#d97706", "#7c3aed", "#0891b2", "#db2777", "#65a30d",
        "#ea580c", "#4f46e5", "#0f766e", "#9333ea",
    ];
    let palette = builtin
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(",");
    let explicit = plot::render_json(&format!(
        r#"{{"type":"line","palette":[{palette}],"series":[{{"name":"a","points":[{{"x":0,"y":1}},{{"x":1,"y":2}}]}}]}}"#
    ))
    .unwrap()
    .svg;
    let empty = plot::render_json(
        r#"{"type":"line","series":[{"name":"a","points":[{"x":0,"y":1},{"x":1,"y":2}]}]}"#,
    )
    .unwrap()
    .svg;
    assert_eq!(explicit, empty);
}

#[test]
fn unknown_theme_is_rejected() {
    let result = plot::render_json(
        r#"{"type":"column","theme":"nonexistent","values":[{"label":"A","value":4}]}"#,
    );
    assert!(result.is_err(), "unknown theme names must not parse");
}

#[test]
fn colors_override_applies_on_every_theme() {
    let svg = plot::render_json(
        r##"{"type":"column","theme":"retro","colors":{"background":"#123456"},"values":[{"label":"A","value":4}]}"##,
    )
    .unwrap()
    .svg;
    assert!(svg.contains("#123456"), "chrome overrides beat the theme");
}

#[test]
fn football_one_and_two_team_formations_render() {
    let one = render_json(
        r#"{"type":"football","football":{"home":{"formation":"4-3-3","players":["1","2","3","4","5","6","7","8","9","10","11"]}}}"#,
    )
    .unwrap()
    .svg;
    assert!(one.starts_with("<svg"));
    assert!(one.contains("</svg>"));
    // One team: eleven players — eleven stroked player circles plus pitch markings.
    assert!(one.matches("stroke=\"#ffffff\"").count() >= 11);

    let two = render_json(
        r##"{"type":"football","title":"Derby","show_legend":true,"football":{
          "home":{"formation":"4-4-2","name":"Reds","color":"#dc2626"},
          "away":{"formation":"5-3-2","name":"Blues","color":"#2563eb"}}}"##,
    )
    .unwrap()
    .svg;
    assert!(two.contains("Reds"));
    assert!(two.contains("Blues"));
    // Mirrored halves: both teams present, legend drawn.
    assert_ne!(one, two);
}

#[test]
fn football_invalid_formations_are_rejected() {
    for bad in ["4-4-3", "4-4", "0-10", "x-y-z", "4-4-2-2-2-2"] {
        let spec =
            format!(r#"{{"type":"football","football":{{"home":{{"formation":"{bad}"}}}}}}"#);
        assert!(
            render_json(&spec).is_err(),
            "formation {bad} must be rejected"
        );
    }
}

#[test]
fn football_requires_payload_and_valid_player_count() {
    let missing = render_json(r#"{"type":"football"}"#);
    assert!(missing.is_err());
    let players = render_json(
        r#"{"type":"football","football":{"home":{"formation":"4-4-2","players":["1","2"]}}}"#,
    );
    assert!(
        players.is_err(),
        "player lists must have exactly 11 entries"
    );
}

#[test]
fn football_renders_for_every_theme_and_is_deterministic() {
    let spec = r#"{"type":"football","theme":"THEME","football":{"home":{"formation":"3-5-2"},"away":{"formation":"4-2-3-1"}}}"#;
    for theme in plot::themes().as_array().unwrap() {
        let themed = spec.replace("THEME", theme["name"].as_str().unwrap());
        let first = render_json(&themed).unwrap().svg;
        let second = render_json(&themed).unwrap().svg;
        assert_eq!(first, second, "rendering must be deterministic");
        assert!(first.contains("</svg>"));
    }
    // Aliases resolve to the football kind.
    let aliased =
        render_json(r#"{"type":"soccer","football":{"home":{"formation":"4-4-2"}}}"#).unwrap();
    assert_eq!(aliased.kind, "football");
}
