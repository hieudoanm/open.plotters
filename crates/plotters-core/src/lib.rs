//! `plotters-core` — chart models, validation, layout, and SVG rendering.
//!
//! The crate is deliberately renderer-agnostic at the boundary: callers supply
//! a JSON-compatible chart specification and receive a self-contained SVG.

pub mod charts;
pub mod maps;
pub mod model;
pub mod render;
pub mod svg;

pub use maps::{MapCatalogEntry, MapVariant, catalog as map_catalog};
pub use model::{
    CategoryValue, ChartKind, ChartSpec, ChartTypeInfo, HeatmapData, HeatmapRow, MapData,
    MapRegionValue, PartySeats, Point, RenderOutput, Series, ThemeName, chart_types,
};

pub fn render(spec: &ChartSpec) -> Result<String, String> {
    match spec.kind {
        ChartKind::Line => charts::xy::line(spec),
        ChartKind::Area => charts::xy::area_chart(spec),
        ChartKind::Bar => charts::categorical::bar(spec),
        ChartKind::Column => charts::categorical::column(spec),
        ChartKind::Pie => charts::circular::circular(spec, false),
        ChartKind::Donut => charts::circular::circular(spec, true),
        ChartKind::Scatter => charts::xy::scatter(spec),
        ChartKind::Bubble => charts::xy::bubble(spec),
        ChartKind::Histogram => charts::distribution::histogram(spec),
        ChartKind::Boxplot => charts::distribution::boxplot(spec),
        ChartKind::Heatmap => charts::heatmap::heatmap(spec),
        ChartKind::Radar => charts::radar::radar(spec),
        ChartKind::Map => charts::map::map(spec),
        ChartKind::Hemicycle | ChartKind::OpposingBenches => charts::assembly::assembly(spec),
    }
}

pub fn render_json(spec_json: &str) -> Result<RenderOutput, String> {
    let spec: ChartSpec =
        serde_json::from_str(spec_json).map_err(|error| format!("invalid chart JSON: {error}"))?;
    let svg = render(&spec)?;
    Ok(RenderOutput {
        kind: spec.kind.as_str().to_string(),
        width: spec.width,
        height: spec.height,
        svg,
    })
}

pub fn example_chart(kind: &str) -> Result<serde_json::Value, String> {
    let Some(kind) = ChartKind::parse(kind) else {
        return Err(format!("unknown chart type '{kind}'"));
    };
    let json = match kind {
        ChartKind::Line => {
            r##"{
          "type":"line","theme":"dark","title":"Weekly active users","x_label":"Week","y_label":"Users",
          "series":[
            {"name":"Web","color":"#22d3ee","points":[{"x":1,"y":120},{"x":2,"y":180},{"x":3,"y":165},{"x":4,"y":240},{"x":5,"y":310},{"x":6,"y":292}]},
            {"name":"Mobile","color":"#a78bfa","points":[{"x":1,"y":80},{"x":2,"y":110},{"x":3,"y":150},{"x":4,"y":190},{"x":5,"y":230},{"x":6,"y":280}]}
          ]
        }"##
        }
        ChartKind::Area => {
            r##"{
          "type":"area","theme":"dark","title":"Revenue over time","x_label":"Month","y_label":"Revenue",
          "series":[{"name":"Revenue","color":"#34d399","points":[{"x":1,"y":18},{"x":2,"y":24},{"x":3,"y":21},{"x":4,"y":34},{"x":5,"y":42},{"x":6,"y":55},{"x":7,"y":49}]}]
        }"##
        }
        ChartKind::Bar => {
            r##"{
          "type":"bar","theme":"dark","title":"Traffic by channel","x_label":"Visits",
          "values":[
            {"label":"Organic","value":4820,"color":"#22d3ee"},{"label":"Referral","value":3160,"color":"#a78bfa"},
            {"label":"Social","value":2540,"color":"#f472b6"},{"label":"Email","value":1730,"color":"#fbbf24"},{"label":"Direct","value":1290,"color":"#34d399"}
          ]
        }"##
        }
        ChartKind::Column => {
            r##"{
          "type":"column","theme":"dark","title":"Quarterly sales","y_label":"Sales",
          "values":[
            {"label":"Q1","value":42,"color":"#22d3ee"},{"label":"Q2","value":58,"color":"#a78bfa"},
            {"label":"Q3","value":49,"color":"#f472b6"},{"label":"Q4","value":74,"color":"#34d399"}
          ]
        }"##
        }
        ChartKind::Pie => {
            r##"{
          "type":"pie","theme":"dark","title":"Market share",
          "values":[
            {"label":"Alpha","value":38,"color":"#22d3ee"},{"label":"Beta","value":27,"color":"#a78bfa"},
            {"label":"Gamma","value":18,"color":"#f472b6"},{"label":"Delta","value":11,"color":"#fbbf24"},{"label":"Other","value":6,"color":"#64748b"}
          ]
        }"##
        }
        ChartKind::Donut => {
            r##"{
          "type":"donut","theme":"dark","title":"Storage usage",
          "values":[
            {"label":"Documents","value":128,"color":"#22d3ee"},{"label":"Media","value":342,"color":"#a78bfa"},
            {"label":"Applications","value":214,"color":"#f472b6"},{"label":"Backups","value":96,"color":"#fbbf24"},{"label":"Free","value":220,"color":"#475569"}
          ]
        }"##
        }
        ChartKind::Scatter => {
            r##"{
          "type":"scatter","theme":"dark","title":"Height versus weight","x_label":"Height (cm)","y_label":"Weight (kg)",
          "series":[
            {"name":"Group A","color":"#22d3ee","points":[{"x":158,"y":54},{"x":164,"y":59},{"x":170,"y":66},{"x":176,"y":71},{"x":182,"y":78},{"x":188,"y":83}]},
            {"name":"Group B","color":"#f472b6","points":[{"x":155,"y":61},{"x":162,"y":57},{"x":168,"y":70},{"x":174,"y":68},{"x":181,"y":82},{"x":186,"y":76}]}
          ]
        }"##
        }
        ChartKind::Bubble => {
            r##"{
          "type":"bubble","theme":"dark","title":"Product performance","x_label":"Adoption","y_label":"Satisfaction",
          "series":[{"name":"Products","color":"#22d3ee","points":[
            {"x":24,"y":68,"size":12},{"x":38,"y":74,"size":24},{"x":52,"y":81,"size":18},
            {"x":61,"y":63,"size":38},{"x":76,"y":86,"size":28},{"x":84,"y":72,"size":46}
          ]}]
        }"##
        }
        ChartKind::Histogram => {
            r##"{
          "type":"histogram","theme":"dark","title":"Response time distribution","x_label":"Milliseconds","y_label":"Frequency",
          "series":[{"name":"API","color":"#22d3ee","values":[42,48,51,55,57,59,61,61,63,64,66,68,69,70,71,72,73,75,76,78,81,84,88,92,97,104,118,126,139]}]
        }"##
        }
        ChartKind::Boxplot => {
            r##"{
          "type":"boxplot","theme":"dark","title":"Latency by service","y_label":"Milliseconds",
          "series":[
            {"name":"Auth","color":"#22d3ee","values":[42,45,49,52,55,58,62,66,71,76,82]},
            {"name":"Search","color":"#a78bfa","values":[58,63,69,74,78,83,88,94,101,112,126]},
            {"name":"Billing","color":"#f472b6","values":[31,35,38,41,44,49,53,59,64,70,78]}
          ]
        }"##
        }
        ChartKind::Heatmap => {
            r##"{
          "type":"heatmap","theme":"dark","title":"Activity by hour and day",
          "heatmap":{
            "columns":["00","04","08","12","16","20"],
            "min_color":"#1d2939","max_color":"#22d3ee",
            "rows":[
              {"label":"Mon","values":[4,2,18,32,27,12]},{"label":"Tue","values":[3,4,21,35,31,15]},
              {"label":"Wed","values":[5,3,24,38,29,14]},{"label":"Thu","values":[4,5,22,34,36,18]},
              {"label":"Fri","values":[6,4,26,41,44,24]},{"label":"Sat","values":[8,5,12,28,39,31]},
              {"label":"Sun","values":[7,3,9,22,33,27]}
            ]
          }
        }"##
        }
        ChartKind::Radar => {
            r##"{
          "type":"radar","theme":"dark","title":"Team capability profile",
          "labels":["Speed","Quality","Reliability","Cost","Coverage","UX"],
          "series":[
            {"name":"Current","color":"#22d3ee","values":[72,84,68,76,62,81]},
            {"name":"Target","color":"#f472b6","values":[86,90,84,80,82,88]}
          ]
        }"##
        }
        ChartKind::Map => {
            r##"{
          "type":"map","theme":"dark","title":"Population by country (millions)",
          "map":{
            "code":"world","min_color":"#164e63","max_color":"#22d3ee",
            "regions":[
              {"id":"CN","label":"China","value":1412},{"id":"IN","label":"India","value":1408},
              {"id":"US","label":"United States","value":334},{"id":"ID","label":"Indonesia","value":277},
              {"id":"BR","label":"Brazil","value":216},{"id":"NG","label":"Nigeria","value":223}
            ]
          }
        }"##
        }
        ChartKind::OpposingBenches => {
            r##"{
          "type":"opposing_benches","theme":"dark","title":"UK House of Commons",
          "parties":[
            {"party":"Labour","abbreviation":"Lab","seats":412,"color":"#ef4444","government":true},
            {"party":"Conservative","abbreviation":"Con","seats":121,"color":"#3b82f6"},
            {"party":"Liberal Democrats","abbreviation":"LD","seats":72,"color":"#f59e0b"},
            {"party":"Scottish National","abbreviation":"SNP","seats":9,"color":"#eab308"},
            {"party":"Others","abbreviation":"Oth","seats":36,"color":"#64748b"}
          ]
        }"##
        }
        ChartKind::Hemicycle => {
            r##"{
          "type":"hemicycle","theme":"dark","title":"US House of Representatives",
          "parties":[
            {"party":"Democrat","abbreviation":"D","seats":213,"color":"#3b82f6"},
            {"party":"Independent","abbreviation":"I","seats":2,"color":"#8b5cf6"},
            {"party":"Republican","abbreviation":"R","seats":220,"color":"#ef4444"}
          ]
        }"##
        }
    };
    serde_json::from_str(json).map_err(|error| format!("invalid built-in example: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_basic_chart_types_are_registered() {
        let basic = chart_types().into_iter().filter(|item| item.basic).count();
        assert_eq!(basic, 12);
    }

    #[test]
    fn every_example_renders_svg() {
        for item in chart_types() {
            let example = example_chart(&item.kind).unwrap();
            let output = render_json(&example.to_string()).unwrap();
            assert!(
                output.svg.starts_with("<svg"),
                "{} did not render",
                item.kind
            );
            assert!(output.svg.contains("</svg>"));
        }
    }

    #[test]
    fn invalid_json_is_an_error() {
        assert!(render_json("not json").is_err());
    }

    #[test]
    fn empty_line_series_is_an_error() {
        let error = render_json(r#"{"type":"line","series":[]}"#).unwrap_err();
        assert!(error.contains("at least one series"));
    }

    #[test]
    fn opposing_benches_examples_have_correct_seat_count() {
        let example = example_chart("opposing_benches").unwrap();
        let svg = render_json(&example.to_string()).unwrap().svg;
        let seats = example["parties"]
            .as_array()
            .unwrap()
            .iter()
            .map(|party| party["seats"].as_u64().unwrap())
            .sum::<u64>();
        let circles = svg.matches("<circle").count() as u64;
        assert!(circles >= seats);
    }
}
