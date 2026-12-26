//! `plotters-core` — chart models, validation, layout, and SVG rendering.
//!
//! The crate is deliberately renderer-agnostic at the boundary: callers supply
//! a JSON-compatible chart specification and receive a self-contained SVG.

pub mod animation;
pub mod charts;
pub mod football;
pub mod legislation;
pub mod maps;
pub mod model;
pub mod render;
pub mod svg;
pub mod themes;

pub use maps::{
    MapCatalogEntry, MapRegionInfo, MapVariant, catalog as map_catalog, regions as map_regions,
};
pub use model::{
    CategoryValue, ChartKind, ChartSpec, ChartTypeInfo, HeatmapData, HeatmapRow, MapData,
    MapRegionValue, PartySeats, Point, RenderOutput, Series, ThemeColors, ThemeName, chart_types,
};

fn validate_style(spec: &ChartSpec) -> Result<(), String> {
    for color in &spec.palette {
        svg::css_color(color)?;
    }
    if let Some(colors) = &spec.colors {
        for value in [
            colors.background.as_deref(),
            colors.foreground.as_deref(),
            colors.muted.as_deref(),
            colors.grid.as_deref(),
            colors.axis.as_deref(),
            colors.panel.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            svg::css_color(value)?;
        }
    }
    Ok(())
}

pub fn render(spec: &ChartSpec) -> Result<String, String> {
    validate_style(spec)?;
    // Resolve the effective palette once: an empty spec palette inherits the
    // theme's data colors, so all renderers read `spec.palette` unchanged.
    let resolved;
    let spec = if spec.palette.is_empty() {
        let mut cloned = spec.clone();
        cloned.palette = crate::themes::theme_definition(spec.theme)
            .palette
            .iter()
            .map(|color| color.to_string())
            .collect();
        cloned.palette_from_theme = true;
        resolved = cloned;
        &resolved
    } else {
        spec
    };
    match spec.kind {
        ChartKind::Line => charts::xy::line(spec),
        ChartKind::Area => charts::xy::area_chart(spec),
        ChartKind::StepLine => charts::xy::step_line(spec),
        ChartKind::Stem => charts::xy::stem(spec),
        ChartKind::ConnectedScatter => charts::xy::connected_scatter(spec),
        ChartKind::Hexbin => charts::xy::hexbin(spec),
        ChartKind::Streamgraph => charts::streamgraph::streamgraph(spec),
        ChartKind::StackedArea => charts::matrix::stacked_area(spec),
        ChartKind::PercentArea => charts::matrix::percent_area(spec),
        ChartKind::RangeArea => charts::matrix::range_area(spec),
        ChartKind::SmallMultiples => charts::matrix::small_multiples(spec),
        ChartKind::Splom => charts::matrix::splom(spec),
        ChartKind::Chord => charts::heatmap::chord(spec),
        ChartKind::Arc => charts::sankey::arc(spec),
        ChartKind::Network => charts::sankey::network(spec),
        ChartKind::WordCloud => charts::hierarchy::word_cloud(spec),
        ChartKind::Venn => charts::hierarchy::venn(spec),
        ChartKind::Bump => charts::matrix::bump(spec),
        ChartKind::DifferenceArea => charts::matrix::difference_area(spec),
        ChartKind::BarInBar => charts::matrix::bar_in_bar(spec),
        ChartKind::RangeColumn => charts::matrix::range_column(spec),
        ChartKind::RangeBar => charts::matrix::range_bar(spec),
        ChartKind::PercentBar => charts::matrix::percent_bar(spec),
        ChartKind::PercentColumn => charts::matrix::percent_column(spec),
        ChartKind::PopulationPyramid => charts::matrix::population_pyramid(spec),
        ChartKind::Marimekko => charts::matrix::marimekko(spec),
        ChartKind::Horizon => charts::matrix::horizon(spec),
        ChartKind::Bullet => charts::matrix::bullet(spec),
        ChartKind::Bar => charts::categorical::bar(spec),
        ChartKind::Column => charts::categorical::column(spec),
        ChartKind::Lollipop => charts::lollipop::lollipop(spec),
        ChartKind::DotPlot => charts::categorical::dot_plot(spec),
        ChartKind::Pareto => charts::categorical::pareto(spec),
        ChartKind::Waffle => charts::hierarchy::waffle(spec),
        ChartKind::GroupedColumn => charts::matrix::grouped_column(spec),
        ChartKind::StackedColumn => charts::matrix::stacked_column(spec),
        ChartKind::GroupedBar => charts::matrix::grouped_bar(spec),
        ChartKind::StackedBar => charts::matrix::stacked_bar(spec),
        ChartKind::Pie => charts::circular::circular(spec, false),
        ChartKind::Donut => charts::circular::circular(spec, true),
        ChartKind::PolarArea => charts::polar_area::polar_area(spec),
        ChartKind::RadialBar => charts::radial_bar::radial_bar(spec),
        ChartKind::RadialColumn => charts::radial_bar::radial_column(spec),
        ChartKind::Scatter => charts::xy::scatter(spec),
        ChartKind::Bubble => charts::xy::bubble(spec),
        ChartKind::Histogram => charts::distribution::histogram(spec),
        ChartKind::Boxplot => charts::distribution::boxplot(spec),
        ChartKind::Violin => charts::distribution::violin(spec),
        ChartKind::StripPlot => charts::distribution::strip_plot(spec),
        ChartKind::Beeswarm => charts::distribution::beeswarm(spec),
        ChartKind::Density => charts::distribution::density(spec),
        ChartKind::Ridgeline => charts::distribution::ridgeline(spec),
        ChartKind::Ecdf => charts::distribution::ecdf(spec),
        ChartKind::QqPlot => charts::distribution::qq_plot(spec),
        ChartKind::Raincloud => charts::distribution::raincloud(spec),
        ChartKind::Heatmap => charts::heatmap::heatmap(spec),
        ChartKind::MatrixBubble => charts::heatmap::matrix_bubble(spec),
        ChartKind::Radar => charts::radar::radar(spec),
        ChartKind::Dumbbell => charts::matrix::dumbbell(spec),
        ChartKind::Slope => charts::matrix::slope(spec),
        ChartKind::ParallelCoordinates => charts::matrix::parallel_coordinates(spec),
        ChartKind::Waterfall => charts::flow::waterfall(spec),
        ChartKind::Funnel => charts::flow::funnel(spec),
        ChartKind::Gauge => charts::gauge::gauge(spec),
        ChartKind::Treemap => charts::hierarchy::treemap(spec),
        ChartKind::Sunburst => charts::hierarchy::sunburst(spec),
        ChartKind::Icicle => charts::hierarchy::icicle(spec),
        ChartKind::Tree => charts::hierarchy::tree(spec),
        ChartKind::PackedBubble => charts::hierarchy::packed_bubble(spec),
        ChartKind::Gantt => charts::timeline::gantt(spec),
        ChartKind::Candlestick => charts::timeline::candlestick(spec),
        ChartKind::Sankey => charts::sankey::sankey(spec),
        ChartKind::Map => maps::renderer::map(spec),
        ChartKind::Hemicycle
        | ChartKind::OpposingBenches
        | ChartKind::Horseshoe
        | ChartKind::SeatGrid
        | ChartKind::SeatWaffle => legislation::assembly(spec),
        ChartKind::Football => football::football(spec),
        ChartKind::Spline => charts::xy::spline(spec),
        ChartKind::StepArea => charts::xy::step_area(spec),
        ChartKind::PolarScatter => charts::xy::polar_scatter(spec),
        ChartKind::Sparkline => charts::xy::sparkline(spec),
        ChartKind::Spiral => charts::xy::spiral(spec),
        ChartKind::SemiDonut => charts::radial::semi_donut(spec),
        ChartKind::WindRose => charts::radial::wind_rose(spec),
        ChartKind::Pyramid => charts::radial::pyramid(spec),
        ChartKind::NestedDonut => charts::radial::nested_donut(spec),
        ChartKind::ProportionalArea => charts::radial::proportional_area(spec),
        ChartKind::RadialArea => charts::radial::radial_area(spec),
        ChartKind::DivergingBar => charts::dist_extra::diverging_bar(spec),
        ChartKind::FrequencyPolygon => charts::dist_extra::frequency_polygon(spec),
        ChartKind::StemLeaf => charts::dist_extra::stem_leaf(spec),
        ChartKind::RugPlot => charts::dist_extra::rug_plot(spec),
        ChartKind::Correlogram => charts::matrix_extra::correlogram(spec),
        ChartKind::AdjacencyMatrix => charts::matrix_extra::adjacency_matrix(spec),
        ChartKind::ParallelSets => charts::matrix_extra::parallel_sets(spec),
        ChartKind::CalendarHeatmap => charts::matrix_extra::calendar_heatmap(spec),
        ChartKind::CirclePacking => charts::hierarchy::circle_packing(spec),
        ChartKind::RadialTree => charts::hierarchy::radial_tree(spec),
        ChartKind::Alluvial => charts::sankey::alluvial(spec),
        ChartKind::Ohlc => charts::timeline::ohlc(spec),
        ChartKind::Timeline => charts::timeline::timeline(spec),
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

pub fn example_map(code: &str, variant: Option<&str>) -> Result<serde_json::Value, String> {
    let normalized_variant = variant
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase);
    let Some(entry) = maps::lookup(code) else {
        return Err(format!("unknown map code '{code}'"));
    };
    let regions = maps::regions(code, normalized_variant.as_deref())?;
    let sample_count = regions.len().min(8);
    let indices: Vec<usize> = if regions.len() <= sample_count {
        (0..regions.len()).collect()
    } else {
        (0..sample_count)
            .map(|position| position * (regions.len() - 1) / (sample_count - 1))
            .collect()
    };
    let region_values: Vec<serde_json::Value> = indices
        .iter()
        .enumerate()
        .map(|(position, index)| {
            let region = &regions[*index];
            serde_json::json!({
                "id": region.id,
                "label": region.label,
                "value": 92.0 - position as f64 * 8.0
            })
        })
        .collect();
    let mut map = serde_json::json!({
        "code": entry.code,
        "min_color": "#1d2939",
        "max_color": "#22d3ee",
        "regions": region_values
    });
    if let Some(variant) = normalized_variant
        && !matches!(variant.as_str(), "outline" | "standard" | "default")
    {
        map["variant"] = serde_json::Value::String(variant);
    }
    let subject = if entry.group.is_some() {
        format!("{} first-level regions", entry.name)
    } else {
        format!("{} regions", entry.name)
    };
    Ok(serde_json::json!({
        "type": "map",
        "theme": "dark",
        "title": subject,
        "map": map
    }))
}

/// The thirty-six built-in themes: name, dark flag, chrome colors and data
/// palette — everything a consumer needs to render a theme picker.
pub fn themes() -> serde_json::Value {
    serde_json::Value::Array(
        ThemeName::ALL
            .iter()
            .map(|name| {
                let definition = crate::themes::theme_definition(*name);
                serde_json::json!({
                    "name": name.as_str(),
                    "dark": name.is_dark(),
                    "colors": {
                        "background": definition.chrome.background,
                        "foreground": definition.chrome.foreground,
                        "muted": definition.chrome.muted,
                        "grid": definition.chrome.grid,
                        "axis": definition.chrome.axis,
                        "panel": definition.chrome.panel,
                    },
                    "palette": definition.palette,
                })
            })
            .collect(),
    )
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
        ChartKind::StepLine => {
            r##"{
          "type":"step_line","theme":"dark","title":"Subscription price over time","x_label":"Month","y_label":"Price",
          "series":[{"name":"Price","color":"#22d3ee","points":[{"x":1,"y":12},{"x":2,"y":12},{"x":3,"y":15},{"x":4,"y":15},{"x":5,"y":19},{"x":6,"y":19},{"x":7,"y":24}]}]
        }"##
        }
        ChartKind::Stem => {
            r##"{
          "type":"stem","theme":"dark","title":"Discrete event magnitudes","x_label":"Sample","y_label":"Amplitude",
          "series":[{"name":"Amplitude","color":"#22d3ee","points":[{"x":1,"y":4},{"x":2,"y":9},{"x":3,"y":6},{"x":4,"y":12},{"x":5,"y":7},{"x":6,"y":14},{"x":7,"y":10},{"x":8,"y":16}]}]
        }"##
        }
        ChartKind::ConnectedScatter => {
            r##"{
          "type":"connected_scatter","theme":"dark","title":"Engine operating trajectory","x_label":"RPM (k)","y_label":"Torque",
          "series":[{"name":"Warmup cycle","color":"#22d3ee","points":[
            {"x":1.2,"y":40},{"x":2.0,"y":85},{"x":2.6,"y":70},{"x":3.4,"y":120},{"x":4.1,"y":105},
            {"x":4.8,"y":150},{"x":5.3,"y":132},{"x":5.9,"y":168},{"x":6.4,"y":155},{"x":7.0,"y":190}
          ]}]
        }"##
        }
        ChartKind::Hexbin => {
            r##"{
          "type":"hexbin","theme":"dark","title":"Measurement density","x_label":"Width","y_label":"Height",
          "series":[{"name":"Samples","points":[
            {"x":2.1,"y":3.2},{"x":2.4,"y":3.6},{"x":2.8,"y":3.1},{"x":3.1,"y":4.2},{"x":3.4,"y":3.8},{"x":2.6,"y":4.0},
            {"x":3.8,"y":4.6},{"x":4.2,"y":4.1},{"x":4.6,"y":5.0},{"x":5.0,"y":4.5},{"x":5.4,"y":5.4},{"x":4.4,"y":4.8},
            {"x":5.8,"y":5.8},{"x":6.2,"y":5.5},{"x":6.6,"y":6.2},{"x":7.0,"y":5.9},{"x":7.4,"y":6.6},{"x":6.8,"y":6.0},
            {"x":3.0,"y":3.5},{"x":4.8,"y":4.9},{"x":5.6,"y":5.2},{"x":6.4,"y":6.4},{"x":4.0,"y":4.4},{"x":5.2,"y":5.0},
            {"x":2.2,"y":3.4},{"x":6.0,"y":5.6},{"x":7.2,"y":6.3},{"x":3.6,"y":4.3},{"x":4.6,"y":4.6},{"x":5.8,"y":6.0}
          ]}]
        }"##
        }
        ChartKind::QqPlot => {
            r##"{
          "type":"qq_plot","theme":"dark","title":"Residual normality check","x_label":"Theoretical quantile","y_label":"Sample quantile",
          "series":[{"name":"Residuals","color":"#22d3ee","values":[
            -1.8,-1.2,-0.9,-0.6,-0.45,-0.3,-0.2,-0.12,-0.05,0.02,
            0.08,0.15,0.22,0.3,0.42,0.55,0.7,0.9,1.3,2.2
          ]}]
        }"##
        }
        ChartKind::Raincloud => {
            r##"{
          "type":"raincloud","theme":"dark","title":"Response time by release","x_label":"Latency (ms)",
          "series":[
            {"name":"v1","color":"#22d3ee","values":[42,45,47,48,50,52,54,55,58,61,63,67]},
            {"name":"v2","color":"#a78bfa","values":[38,40,41,44,45,47,49,50,52,55,57,60]},
            {"name":"v3","color":"#f472b6","values":[30,32,35,36,38,40,41,43,46,48,52,58]}
          ]
        }"##
        }
        ChartKind::Area => {
            r##"{
          "type":"area","theme":"dark","title":"Revenue over time","x_label":"Month","y_label":"Revenue",
          "series":[{"name":"Revenue","color":"#34d399","points":[{"x":1,"y":18},{"x":2,"y":24},{"x":3,"y":21},{"x":4,"y":34},{"x":5,"y":42},{"x":6,"y":55},{"x":7,"y":49}]}]
        }"##
        }
        ChartKind::Streamgraph => {
            r##"{
          "type":"streamgraph","theme":"dark","title":"Content consumption by format","x_label":"Month",
          "labels":["Jan","Feb","Mar","Apr","May","Jun"],
          "series":[
            {"name":"Video","color":"#22d3ee","values":[22,28,35,44,52,58]},
            {"name":"Audio","color":"#a78bfa","values":[16,19,25,29,34,39]},
            {"name":"Articles","color":"#f472b6","values":[28,25,23,20,18,16]},
            {"name":"Live","color":"#fbbf24","values":[4,7,11,15,20,26]}
          ]
        }"##
        }
        ChartKind::StackedArea => {
            r##"{
          "type":"stacked_area","theme":"dark","title":"Energy generation by source","x_label":"Year","y_label":"TWh",
          "labels":["2019","2020","2021","2022","2023","2024"],
          "series":[
            {"name":"Solar","color":"#fbbf24","values":[12,18,26,38,52,68]},
            {"name":"Wind","color":"#22d3ee","values":[28,34,41,49,56,64]},
            {"name":"Hydro","color":"#a78bfa","values":[44,45,43,46,47,48]},
            {"name":"Gas","color":"#f472b6","values":[58,52,47,42,38,34]}
          ]
        }"##
        }
        ChartKind::PercentArea => {
            r##"{
          "type":"percent_area","theme":"dark","title":"Traffic share by channel","x_label":"Quarter",
          "labels":["Q1","Q2","Q3","Q4","Q5","Q6"],
          "series":[
            {"name":"Organic","color":"#22d3ee","values":[40,42,44,46,48,50]},
            {"name":"Paid","color":"#a78bfa","values":[35,33,30,28,26,24]},
            {"name":"Social","color":"#f472b6","values":[15,15,16,16,16,16]},
            {"name":"Referral","color":"#fbbf24","values":[10,10,10,10,10,10]}
          ]
        }"##
        }
        ChartKind::RangeArea => {
            r##"{
          "type":"range_area","theme":"dark","title":"Temperature range by month","y_label":"Temperature (°C)",
          "labels":["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug"],
          "series":[
            {"name":"Low","color":"#22d3ee","values":[2,3,6,10,14,18,21,20]},
            {"name":"High","color":"#f472b6","values":[8,10,14,19,24,28,31,30]}
          ]
        }"##
        }
        ChartKind::SmallMultiples => {
            r##"{
          "type":"small_multiples","theme":"dark","title":"Regional sales trends",
          "labels":["Jan","Feb","Mar","Apr","May","Jun"],
          "series":[
            {"name":"North","color":"#22d3ee","values":[12,15,14,19,23,28]},
            {"name":"South","color":"#a78bfa","values":[18,16,17,15,18,21]},
            {"name":"East","color":"#f472b6","values":[8,11,15,18,17,22]},
            {"name":"West","color":"#fbbf24","values":[15,14,16,19,22,20]}
          ]
        }"##
        }
        ChartKind::Splom => {
            r##"{
          "type":"splom","theme":"dark","title":"Iris measurements",
          "labels":["Sepal L","Sepal W","Petal L","Petal W"],
          "series":[
            {"name":"Setosa","color":"#22d3ee","values":[5.1,3.5,1.4,0.2]},
            {"name":"Setosa 2","color":"#22d3ee","values":[4.9,3.0,1.4,0.2]},
            {"name":"Versicolor","color":"#a78bfa","values":[7.0,3.2,4.7,1.4]},
            {"name":"Versicolor 2","color":"#a78bfa","values":[6.4,3.2,4.5,1.5]},
            {"name":"Virginica","color":"#f472b6","values":[6.3,3.3,6.0,2.5]},
            {"name":"Virginica 2","color":"#f472b6","values":[5.8,2.7,5.1,1.9]}
          ]
        }"##
        }
        ChartKind::Chord => {
            r##"{
          "type":"chord","theme":"dark","title":"Migration flows",
          "heatmap":{
            "rows":[
              {"label":"Asia","values":[0,12,8,5]},
              {"label":"Europe","values":[10,0,6,7]},
              {"label":"Africa","values":[7,9,0,3]},
              {"label":"Americas","values":[6,8,4,0]}
            ]
          }
        }"##
        }
        ChartKind::Arc => {
            r##"{
          "type":"arc","theme":"dark","title":"Citation network",
          "links":[
            {"source":"Alpha","target":"Beta","value":4},
            {"source":"Beta","target":"Gamma","value":3},
            {"source":"Alpha","target":"Gamma","value":2},
            {"source":"Gamma","target":"Delta","value":5},
            {"source":"Beta","target":"Delta","value":2},
            {"source":"Alpha","target":"Delta","value":1},
            {"source":"Epsilon","target":"Gamma","value":3}
          ]
        }"##
        }
        ChartKind::Network => {
            r##"{
          "type":"network","theme":"dark","title":"Trade relationships",
          "links":[
            {"source":"USA","target":"China","value":8},
            {"source":"USA","target":"Germany","value":5},
            {"source":"China","target":"Germany","value":6},
            {"source":"USA","target":"Japan","value":4},
            {"source":"China","target":"Japan","value":5},
            {"source":"Germany","target":"Japan","value":3},
            {"source":"USA","target":"Brazil","value":2},
            {"source":"China","target":"Brazil","value":3}
          ]
        }"##
        }
        ChartKind::WordCloud => {
            r##"{
          "type":"word_cloud","theme":"dark","title":"Survey keywords",
          "values":[
            {"label":"performance","value":92},{"label":"usability","value":74},{"label":"rust","value":68},
            {"label":"charts","value":61},{"label":"svg","value":52},{"label":"wasm","value":44},
            {"label":"deterministic","value":36},{"label":"portable","value":30},{"label":"fast","value":26},
            {"label":"embedded","value":20},{"label":"simple","value":16},{"label":"open","value":12}
          ]
        }"##
        }
        ChartKind::Venn => {
            r##"{
          "type":"venn","theme":"dark","title":"Language adoption",
          "values":[
            {"label":"Rust","value":48},{"label":"Python","value":62},{"label":"TypeScript","value":55},
            {"label":"Rust&Python","value":18},{"label":"Rust&TypeScript","value":12},
            {"label":"Python&TypeScript","value":24},{"label":"Rust&Python&TypeScript","value":8}
          ]
        }"##
        }
        ChartKind::Bump => {
            r##"{
          "type":"bump","theme":"dark","title":"Product ranking over time",
          "labels":["Q1","Q2","Q3","Q4"],
          "series":[
            {"name":"Alpha","color":"#22d3ee","values":[42,58,49,74]},
            {"name":"Beta","color":"#a78bfa","values":[58,49,62,55]},
            {"name":"Gamma","color":"#f472b6","values":[35,44,58,49]},
            {"name":"Delta","color":"#fbbf24","values":[49,35,42,40]}
          ]
        }"##
        }
        ChartKind::DifferenceArea => {
            r##"{
          "type":"difference_area","theme":"dark","title":"Revenue vs target",
          "labels":["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug"],
          "series":[
            {"name":"Actual","color":"#22d3ee","values":[42,58,49,74,68,82,77,91]},
            {"name":"Target","color":"#a78bfa","values":[50,52,55,60,65,70,75,80]}
          ]
        }"##
        }
        ChartKind::BarInBar => {
            r##"{
          "type":"bar_in_bar","theme":"dark","title":"Revenue vs cost by region",
          "labels":["North","South","East","West"],
          "series":[
            {"name":"Revenue","color":"#22d3ee","values":[82,64,91,58]},
            {"name":"Cost","color":"#f472b6","values":[54,41,62,44]}
          ]
        }"##
        }
        ChartKind::RangeColumn => {
            r##"{
          "type":"range_column","theme":"dark","title":"Daily temperature range","y_label":"°C",
          "labels":["Mon","Tue","Wed","Thu","Fri","Sat","Sun"],
          "series":[
            {"name":"Low","color":"#22d3ee","values":[8,10,7,9,12,14,11]},
            {"name":"High","color":"#f472b6","values":[18,21,16,19,24,27,22]}
          ]
        }"##
        }
        ChartKind::RangeBar => {
            r##"{
          "type":"range_bar","theme":"dark","title":"Salary bands by level","x_label":"k$",
          "labels":["Junior","Mid","Senior","Staff","Principal"],
          "series":[
            {"name":"Min","color":"#22d3ee","values":[55,75,105,135,165]},
            {"name":"Max","color":"#f472b6","values":[85,115,150,185,225]}
          ]
        }"##
        }
        ChartKind::PercentBar => {
            r##"{
          "type":"percent_bar","theme":"dark","title":"Channel mix by segment",
          "labels":["Enterprise","SMB","Startup"],
          "series":[
            {"name":"Organic","color":"#22d3ee","values":[40,55,70]},
            {"name":"Paid","color":"#a78bfa","values":[35,30,18]},
            {"name":"Referral","color":"#f472b6","values":[25,15,12]}
          ]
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
        ChartKind::Lollipop => {
            r##"{
          "type":"lollipop","theme":"dark","title":"Feature adoption","y_label":"Adoption (%)",
          "values":[
            {"label":"Analytics","value":68,"color":"#22d3ee"},{"label":"Automation","value":54,"color":"#a78bfa"},
            {"label":"Integrations","value":76,"color":"#f472b6"},{"label":"Mobile","value":43,"color":"#fbbf24"},
            {"label":"Reporting","value":61,"color":"#34d399"},{"label":"Security","value":82,"color":"#fb7185"}
          ]
        }"##
        }
        ChartKind::DotPlot => {
            r##"{
          "type":"dot_plot","theme":"dark","title":"Revenue per region","x_label":"Revenue ($k)",
          "values":[
            {"label":"North","value":68,"color":"#22d3ee"},{"label":"South","value":45,"color":"#a78bfa"},
            {"label":"East","value":82,"color":"#f472b6"},{"label":"West","value":57,"color":"#fbbf24"},{"label":"Central","value":38,"color":"#34d399"}
          ]
        }"##
        }
        ChartKind::Pareto => {
            r##"{
          "type":"pareto","theme":"dark","title":"Defects by cause",
          "values":[
            {"label":"Documentation","value":18,"color":"#34d399"},{"label":"Hardware","value":64,"color":"#22d3ee"},
            {"label":"Software","value":47,"color":"#a78bfa"},{"label":"Training","value":29,"color":"#f472b6"},{"label":"Process","value":12,"color":"#fbbf24"}
          ]
        }"##
        }
        ChartKind::Waffle => {
            r##"{
          "type":"waffle","theme":"dark","title":"Survey responses",
          "values":[
            {"label":"Promoters","value":46,"color":"#22d3ee"},{"label":"Passives","value":32,"color":"#a78bfa"},
            {"label":"Detractors","value":22,"color":"#f472b6"}
          ]
        }"##
        }
        ChartKind::RadialColumn => {
            r##"{
          "type":"radial_column","theme":"dark","title":"Score by category",
          "values":[
            {"label":"Speed","value":72,"color":"#22d3ee"},{"label":"Quality","value":88,"color":"#a78bfa"},
            {"label":"Cost","value":54,"color":"#f472b6"},{"label":"Reach","value":66,"color":"#fbbf24"},
            {"label":"Impact","value":81,"color":"#34d399"},{"label":"Adoption","value":47,"color":"#fb7185"}
          ]
        }"##
        }
        ChartKind::PackedBubble => {
            r##"{
          "type":"packed_bubble","theme":"dark","title":"Budget allocation",
          "values":[
            {"label":"Engineering","value":420,"color":"#22d3ee"},{"label":"Sales","value":260,"color":"#a78bfa"},
            {"label":"Marketing","value":180,"color":"#f472b6"},{"label":"Operations","value":120,"color":"#fbbf24"},
            {"label":"Support","value":85,"color":"#34d399"},{"label":"Research","value":64,"color":"#fb7185"}
          ]
        }"##
        }
        ChartKind::GroupedColumn => {
            r##"{
          "type":"grouped_column","theme":"dark","title":"Revenue by segment","y_label":"Revenue ($k)",
          "labels":["Q1","Q2","Q3","Q4"],
          "series":[
            {"name":"Enterprise","color":"#22d3ee","values":[120,145,162,190]},
            {"name":"SMB","color":"#a78bfa","values":[86,102,118,137]},
            {"name":"Self-serve","color":"#f472b6","values":[42,55,68,82]}
          ]
        }"##
        }
        ChartKind::StackedColumn => {
            r##"{
          "type":"stacked_column","theme":"dark","title":"Cloud spend composition","y_label":"Spend ($k)",
          "labels":["Q1","Q2","Q3","Q4"],
          "series":[
            {"name":"Compute","color":"#22d3ee","values":[34,39,44,52]},
            {"name":"Storage","color":"#a78bfa","values":[18,21,24,29]},
            {"name":"Network","color":"#f472b6","values":[9,11,13,16]}
          ]
        }"##
        }
        ChartKind::PercentColumn => {
            r##"{
          "type":"percent_column","theme":"dark","title":"Revenue mix by year","y_label":"Share",
          "labels":["2021","2022","2023","2024"],
          "series":[
            {"name":"Product","color":"#22d3ee","values":[58,54,49,44]},
            {"name":"Services","color":"#a78bfa","values":[30,34,38,42]},
            {"name":"Licensing","color":"#f472b6","values":[12,12,13,14]}
          ]
        }"##
        }
        ChartKind::GroupedBar => {
            r##"{
          "type":"grouped_bar","theme":"dark","title":"Hiring pipeline by stage","x_label":"Candidates",
          "labels":["Applied","Screened","Interviewed","Offered","Hired"],
          "series":[
            {"name":"2024","color":"#22d3ee","values":[820,310,128,42,28]},
            {"name":"2025","color":"#f472b6","values":[940,356,151,49,34]}
          ]
        }"##
        }
        ChartKind::StackedBar => {
            r##"{
          "type":"stacked_bar","theme":"dark","title":"Traffic source by device","x_label":"Visits",
          "labels":["Mobile","Desktop","Tablet"],
          "series":[
            {"name":"Organic","color":"#22d3ee","values":[2380,1620,240]},
            {"name":"Referral","color":"#a78bfa","values":[920,1040,130]},
            {"name":"Social","color":"#f472b6","values":[1180,620,210]},
            {"name":"Email","color":"#fbbf24","values":[420,510,70]}
          ]
        }"##
        }
        ChartKind::PopulationPyramid => {
            r##"{
          "type":"population_pyramid","theme":"dark","title":"Population by age group",
          "labels":["0-14","15-29","30-44","45-59","60-74","75+"],
          "series":[
            {"name":"Male","color":"#22d3ee","values":[46,52,58,49,38,21]},
            {"name":"Female","color":"#f472b6","values":[44,50,57,51,43,29]}
          ]
        }"##
        }
        ChartKind::Marimekko => {
            r##"{
          "type":"marimekko","theme":"dark","title":"Market segments by region",
          "labels":["Americas","Europe","Asia"],
          "series":[
            {"name":"Enterprise","color":"#22d3ee","values":[42,36,28]},
            {"name":"SMB","color":"#a78bfa","values":[28,30,34]},
            {"name":"Consumer","color":"#f472b6","values":[18,16,42]}
          ]
        }"##
        }
        ChartKind::Horizon => {
            r##"{
          "type":"horizon","theme":"dark","title":"Server load bands",
          "labels":["00:00","04:00","08:00","12:00","16:00","20:00","24:00"],
          "series":[
            {"name":"API","color":"#22d3ee","values":[2,1,4,7,5,3,2]},
            {"name":"Worker","color":"#a78bfa","values":[3,2,3,5,8,6,4]},
            {"name":"Cache","color":"#f472b6","values":[1,1,2,4,4,3,2]}
          ]
        }"##
        }
        ChartKind::Bullet => {
            r##"{
          "type":"bullet","theme":"dark","title":"KPI attainment","x_label":"Value",
          "labels":["Revenue","Retention","NPS","Uptime"],
          "series":[
            {"name":"Actual","color":"#22d3ee","values":[72,58,64,91]},
            {"name":"Target","color":"#f472b6","values":[80,65,60,95]}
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
        ChartKind::PolarArea => {
            r##"{
          "type":"polar_area","theme":"dark","title":"Impact by initiative",
          "values":[
            {"label":"Research","value":42,"color":"#22d3ee"},{"label":"Design","value":68,"color":"#a78bfa"},
            {"label":"Engineering","value":86,"color":"#f472b6"},{"label":"Marketing","value":57,"color":"#fbbf24"},
            {"label":"Support","value":35,"color":"#34d399"}
          ]
        }"##
        }
        ChartKind::RadialBar => {
            r##"{
          "type":"radial_bar","theme":"dark","title":"Goal completion by team",
          "values":[
            {"label":"Engineering","value":82,"color":"#22d3ee"},{"label":"Design","value":64,"color":"#a78bfa"},
            {"label":"Marketing","value":45,"color":"#f472b6"},{"label":"Support","value":71,"color":"#fbbf24"}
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
        ChartKind::Violin => {
            r##"{
          "type":"violin","theme":"dark","title":"Latency distribution by service","y_label":"Milliseconds",
          "series":[
            {"name":"Auth","color":"#22d3ee","values":[42,45,48,49,52,55,58,62,66,71,76,82,89]},
            {"name":"Search","color":"#a78bfa","values":[58,63,66,69,74,78,83,88,94,101,112,126,139]},
            {"name":"Billing","color":"#f472b6","values":[31,35,37,38,41,44,49,53,59,64,70,78,86]}
          ]
        }"##
        }
        ChartKind::StripPlot => {
            r##"{
          "type":"strip_plot","theme":"dark","title":"Response times by service","y_label":"Milliseconds",
          "series":[
            {"name":"Auth","color":"#22d3ee","values":[42,45,49,44,52,55,48,62,46,71,51,58,47,66]},
            {"name":"Search","color":"#a78bfa","values":[58,63,69,61,74,78,66,88,72,101,68,83,75,94]},
            {"name":"Billing","color":"#f472b6","values":[31,35,38,34,41,44,37,53,39,64,42,49,36,59]}
          ]
        }"##
        }
        ChartKind::Beeswarm => {
            r##"{
          "type":"beeswarm","theme":"dark","title":"Session duration by platform","y_label":"Minutes",
          "series":[
            {"name":"Web","color":"#22d3ee","values":[12,14,15,13,18,21,16,24,15,29,17,22,14,26,19,15,23,17]},
            {"name":"iOS","color":"#a78bfa","values":[22,25,28,24,31,34,27,38,29,42,31,36,26,44,33,28,39,30]},
            {"name":"Android","color":"#f472b6","values":[18,21,24,19,27,29,23,33,25,37,27,31,22,39,28,24,34,26]}
          ]
        }"##
        }
        ChartKind::Density => {
            r##"{
          "type":"density","theme":"dark","title":"Latency density by service","x_label":"Milliseconds",
          "series":[
            {"name":"Auth","color":"#22d3ee","values":[42,45,49,44,52,55,48,62,46,71,51,58,47,66,53,57]},
            {"name":"Search","color":"#a78bfa","values":[58,63,69,61,74,78,66,88,72,101,68,83,75,94,79,86]},
            {"name":"Billing","color":"#f472b6","values":[31,35,38,34,41,44,37,53,39,64,42,49,36,59,46,51]}
          ]
        }"##
        }
        ChartKind::Ridgeline => {
            r##"{
          "type":"ridgeline","theme":"dark","title":"Score distribution by class","x_label":"Score",
          "series":[
            {"name":"Class A","color":"#22d3ee","values":[62,65,69,64,72,75,68,82,66,81,71,78,67,86,73,77]},
            {"name":"Class B","color":"#a78bfa","values":[58,63,69,61,74,78,66,88,72,91,68,83,75,94,79,86]},
            {"name":"Class C","color":"#f472b6","values":[48,55,58,54,61,64,57,73,59,74,62,69,56,79,66,71]},
            {"name":"Class D","color":"#fbbf24","values":[38,45,48,44,51,54,47,63,49,64,52,59,46,69,56,61]}
          ]
        }"##
        }
        ChartKind::Ecdf => {
            r##"{
          "type":"ecdf","theme":"dark","title":"Cumulative latency distribution","x_label":"Milliseconds",
          "series":[
            {"name":"Auth","color":"#22d3ee","values":[42,45,49,44,52,55,48,62,46,71,51,58,47,66,53,57]},
            {"name":"Search","color":"#a78bfa","values":[58,63,69,61,74,78,66,88,72,101,68,83,75,94,79,86]}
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
        ChartKind::MatrixBubble => {
            r##"{
          "type":"matrix_bubble","theme":"dark","title":"Incident volume by service and weekday",
          "heatmap":{
            "columns":["Mon","Tue","Wed","Thu","Fri"],
            "rows":[
              {"label":"API","values":[12,18,26,22,15]},
              {"label":"Worker","values":[8,14,19,31,24]},
              {"label":"Cache","values":[5,9,12,16,28]},
              {"label":"Database","values":[14,11,17,13,20]}
            ]
          }
        }"##
        }
        ChartKind::Gantt => {
            r##"{
          "type":"gantt","theme":"dark","title":"Release schedule","x_label":"Week",
          "intervals":[
            {"label":"Research","start":1,"end":4,"group":"Discovery"},
            {"label":"Design","start":3,"end":7,"group":"Discovery"},
            {"label":"Prototype","start":6,"end":10,"group":"Build"},
            {"label":"Implementation","start":8,"end":16,"group":"Build"},
            {"label":"Testing","start":14,"end":19,"group":"Validate"},
            {"label":"Launch","start":19,"end":20,"group":"Validate"}
          ]
        }"##
        }
        ChartKind::Candlestick => {
            r##"{
          "type":"candlestick","theme":"dark","title":"Daily price movement","y_label":"Price",
          "candles":[
            {"label":"Mon","open":42,"high":46,"low":41,"close":45},
            {"label":"Tue","open":45,"high":48,"low":44,"close":47},
            {"label":"Wed","open":47,"high":49,"low":43,"close":44},
            {"label":"Thu","open":44,"high":46,"low":42,"close":43},
            {"label":"Fri","open":43,"high":49,"low":43,"close":48},
            {"label":"Mon2","open":48,"high":52,"low":47,"close":51}
          ]
        }"##
        }
        ChartKind::Sankey => {
            r##"{
          "type":"sankey","theme":"dark","title":"User journey funnel",
          "links":[
            {"source":"Visits","target":"Signups","value":420},
            {"source":"Visits","target":"Bounces","value":580},
            {"source":"Signups","target":"Activated","value":260},
            {"source":"Signups","target":"Dormant","value":160},
            {"source":"Activated","target":"Paying","value":120},
            {"source":"Activated","target":"Free","value":140}
          ]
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
        ChartKind::Dumbbell => {
            r##"{
          "type":"dumbbell","theme":"dark","title":"Revenue 2024 vs 2025","x_label":"Revenue ($k)",
          "labels":["North","South","East","West","Central"],
          "series":[
            {"name":"2024","color":"#98a2b3","values":[52,41,63,44,35]},
            {"name":"2025","color":"#22d3ee","values":[68,45,82,57,38]}
          ]
        }"##
        }
        ChartKind::Slope => {
            r##"{
          "type":"slope","theme":"dark","title":"Market share shift","x_label":"Year",
          "labels":["2023","2025"],
          "series":[
            {"name":"Alpha","color":"#22d3ee","values":[34,41]},
            {"name":"Beta","color":"#a78bfa","values":[28,24]},
            {"name":"Gamma","color":"#f472b6","values":[19,26]},
            {"name":"Delta","color":"#fbbf24","values":[12,7]}
          ]
        }"##
        }
        ChartKind::ParallelCoordinates => {
            r##"{
          "type":"parallel_coordinates","theme":"dark","title":"Model comparison across metrics",
          "labels":["Speed","Accuracy","Memory","Cost","Coverage"],
          "series":[
            {"name":"Model A","color":"#22d3ee","values":[82,74,55,68,71]},
            {"name":"Model B","color":"#a78bfa","values":[64,88,72,45,83]},
            {"name":"Model C","color":"#f472b6","values":[75,69,84,79,62]}
          ]
        }"##
        }
        ChartKind::Waterfall => {
            r##"{
          "type":"waterfall","theme":"dark","title":"ARR bridge","y_label":"ARR ($k)",
          "values":[
            {"label":"Start","value":120},{"label":"New","value":42},{"label":"Expansion","value":18},
            {"label":"Contraction","value":-9},{"label":"Churn","value":-16},{"label":"Pricing","value":7}
          ]
        }"##
        }
        ChartKind::Funnel => {
            r##"{
          "type":"funnel","theme":"dark","title":"Signup conversion funnel",
          "values":[
            {"label":"Visited","value":12800,"color":"#22d3ee"},{"label":"Signed up","value":8400,"color":"#a78bfa"},
            {"label":"Activated","value":5200,"color":"#f472b6"},{"label":"Subscribed","value":2800,"color":"#fbbf24"},
            {"label":"Expanded","value":1400,"color":"#34d399"}
          ]
        }"##
        }
        ChartKind::Gauge => {
            r##"{
          "type":"gauge","theme":"dark","title":"Activation health",
          "values":[{"label":"Activation","value":72,"color":"#22d3ee"}]
        }"##
        }
        ChartKind::Treemap => {
            r##"{
          "type":"treemap","theme":"dark","title":"Storage by workspace",
          "values":[
            {"label":"Media","value":342,"color":"#a78bfa"},{"label":"Applications","value":214,"color":"#f472b6"},
            {"label":"Documents","value":128,"color":"#22d3ee"},{"label":"Backups","value":96,"color":"#fbbf24"},
            {"label":"Logs","value":54,"color":"#34d399"},{"label":"Other","value":28,"color":"#64748b"}
          ]
        }"##
        }
        ChartKind::Sunburst => {
            r##"{
          "type":"sunburst","theme":"dark","title":"Storage by category",
          "values":[
            {"label":"Media/Photos","value":140},{"label":"Media/Videos","value":210},
            {"label":"Media/Music","value":90},{"label":"Documents/Work","value":120},
            {"label":"Documents/Personal","value":64},{"label":"Applications/Desktop","value":180},
            {"label":"Applications/Mobile","value":96},{"label":"System","value":70}
          ]
        }"##
        }
        ChartKind::Icicle => {
            r##"{
          "type":"icicle","theme":"dark","title":"Org headcount breakdown",
          "values":[
            {"label":"Engineering/Platform","value":34},{"label":"Engineering/Product","value":52},
            {"label":"Engineering/Infrastructure","value":26},{"label":"Sales/Domestic","value":28},
            {"label":"Sales/International","value":19},{"label":"Operations/Support","value":22},
            {"label":"Operations/Logistics","value":14}
          ]
        }"##
        }
        ChartKind::Tree => {
            r##"{
          "type":"tree","theme":"dark","title":"Organization structure",
          "values":[
            {"label":"Company/Engineering/Platform","value":34},{"label":"Company/Engineering/Product","value":52},
            {"label":"Company/Sales/Domestic","value":28},{"label":"Company/Sales/International","value":19},
            {"label":"Company/Operations","value":36}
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
        ChartKind::Horseshoe => {
            r##"{
          "type":"horseshoe","theme":"dark","title":"Australian House of Representatives",
          "parties":[
            {"party":"Labor","abbreviation":"ALP","seats":94,"color":"#ef4444"},
            {"party":"Coalition","abbreviation":"L/NP","seats":43,"color":"#3b82f6"},
            {"party":"Greens","abbreviation":"GRN","seats":1,"color":"#22c55e"},
            {"party":"Crossbench","abbreviation":"XB","seats":13,"color":"#a3a3a3"}
          ]
        }"##
        }
        ChartKind::SeatGrid => {
            r##"{
          "type":"seat_grid","theme":"dark","title":"European Parliament",
          "parties":[
            {"party":"EPP","abbreviation":"EPP","seats":188,"color":"#3b82f6"},
            {"party":"S&D","abbreviation":"S&D","seats":136,"color":"#ef4444"},
            {"party":"Renew","abbreviation":"RE","seats":77,"color":"#facc15"},
            {"party":"Greens/EFA","abbreviation":"G/EFA","seats":53,"color":"#22c55e"},
            {"party":"Others","abbreviation":"OTH","seats":266,"color":"#a3a3a3"}
          ]
        }"##
        }
        ChartKind::SeatWaffle => {
            r##"{
          "type":"seat_waffle","theme":"dark","title":"UK House of Commons",
          "parties":[
            {"party":"Labour","abbreviation":"LAB","seats":403,"color":"#ef4444"},
            {"party":"Conservative","abbreviation":"CON","seats":121,"color":"#3b82f6"},
            {"party":"Liberal Democrat","abbreviation":"LD","seats":72,"color":"#facc15"},
            {"party":"Others","abbreviation":"OTH","seats":54,"color":"#a3a3a3"}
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
        ChartKind::Football => {
            r##"{
          "type":"football","title":"Derby night — starting formations","show_legend":true,
          "football":{
            "home":{"formation":"4-3-3","name":"Reds","color":"#dc2626",
              "players":["1","2","3","4","5","6","7","8","9","10","11"]},
            "away":{"formation":"4-4-2","name":"Blues","color":"#2563eb",
              "players":["1","2","3","4","5","6","7","8","9","10","11"]}
          }
        }"##
        }
        ChartKind::Spline => {
            r##"{"type":"spline","title":"Smoothed conversion trend","series":[{"name":"signups","points":[{"x":0,"y":12},{"x":1,"y":30},{"x":2,"y":22},{"x":3,"y":48},{"x":4,"y":41},{"x":5,"y":64}]}]}"##
        }
        ChartKind::StepArea => {
            r##"{"type":"step_area","title":"Units in stock","series":[{"name":"stock","points":[{"x":0,"y":40},{"x":1,"y":55},{"x":2,"y":38},{"x":3,"y":62},{"x":4,"y":50},{"x":5,"y":71}]}]}"##
        }
        ChartKind::PolarScatter => {
            r##"{"type":"polar_scatter","title":"Sightings by direction and distance","series":[{"name":"north","points":[{"x":0,"y":4},{"x":45,"y":7},{"x":90,"y":3},{"x":135,"y":8},{"x":180,"y":5},{"x":225,"y":9},{"x":270,"y":6},{"x":315,"y":4}]}]}"##
        }
        ChartKind::Sparkline => {
            r##"{"type":"sparkline","title":"Revenue pulse","series":[{"name":"revenue","points":[{"x":0,"y":10},{"x":1,"y":18},{"x":2,"y":14},{"x":3,"y":26},{"x":4,"y":22},{"x":5,"y":34},{"x":6,"y":30},{"x":7,"y":42}]}]}"##
        }
        ChartKind::Spiral => {
            r##"{"type":"spiral","title":"Seasonal cycle","series":[{"name":"temperature","points":[{"x":0,"y":4},{"x":1,"y":7},{"x":2,"y":13},{"x":3,"y":19},{"x":4,"y":24},{"x":5,"y":27},{"x":6,"y":26},{"x":7,"y":21},{"x":8,"y":15},{"x":9,"y":9},{"x":10,"y":5},{"x":11,"y":3},{"x":12,"y":4},{"x":13,"y":8},{"x":14,"y":14},{"x":15,"y":20},{"x":16,"y":25},{"x":17,"y":28},{"x":18,"y":26},{"x":19,"y":20},{"x":20,"y":14},{"x":21,"y":8},{"x":22,"y":5},{"x":23,"y":3}]}]}"##
        }
        ChartKind::SemiDonut => {
            r##"{"type":"semi_donut","title":"Storage used","show_legend":true,"values":[{"label":"Photos","value":46},{"label":"Apps","value":32},{"label":"Documents","value":14},{"label":"Other","value":8}]}"##
        }
        ChartKind::WindRose => {
            r##"{"type":"wind_rose","title":"Wind frequency by direction","labels":["N","NE","E","SE","S","SW","W","NW"],"series":[{"name":"calm","values":[2,3,1,2,4,5,3,2]},{"name":"moderate","values":[4,2,3,2,3,4,5,3]},{"name":"strong","values":[1,1,2,1,2,2,3,4]}]}"##
        }
        ChartKind::Pyramid => {
            r##"{"type":"pyramid_chart","title":"Decision funnel inverted","show_legend":true,"values":[{"label":"Vision","value":40},{"label":"Strategy","value":28},{"label":"Tactics","value":20},{"label":"Execution","value":12}]}"##
        }
        ChartKind::NestedDonut => {
            r##"{"type":"nested_donut","title":"Budget composition, two years","show_legend":true,"labels":["Product","Growth","Operations"],"series":[{"name":"2024","values":[40,35,25]},{"name":"2025","values":[48,30,22]}]}"##
        }
        ChartKind::ProportionalArea => {
            r##"{"type":"proportional_area","title":"Market footprint","values":[{"label":"Alpha","value":52},{"label":"Beta","value":31},{"label":"Gamma","value":17}]}"##
        }
        ChartKind::RadialArea => {
            r##"{"type":"radial_area","title":"Activity through the week","labels":["Mon","Tue","Wed","Thu","Fri","Sat","Sun"],"series":[{"name":"sessions","values":[12,18,15,22,26,14,8]}]}"##
        }
        ChartKind::DivergingBar => {
            r##"{"type":"diverging_bar","title":"Sentiment by feature","values":[{"label":"Speed","value":42},{"label":"Design","value":28},{"label":"Pricing","value":-18},{"label":"Support","value":-31},{"label":"Reliability","value":12}]}"##
        }
        ChartKind::FrequencyPolygon => {
            r##"{"type":"frequency_polygon","title":"Response time shape","series":[{"name":"ms","values":[42,51,48,55,61,44,49,53,58,66,47,52,50,45,59,63,54,46,57,60,43,51,56,62,48]}]}"##
        }
        ChartKind::StemLeaf => {
            r##"{"type":"stem_leaf","title":"Test scores","series":[{"name":"scores","values":[62,65,68,71,73,74,75,77,78,80,81,82,83,85,86,88,90,91,93,95]}]}"##
        }
        ChartKind::RugPlot => {
            r##"{"type":"rug_plot","title":"Observed event times","series":[{"name":"events","values":[1.2,1.8,2.4,2.9,3.1,3.6,4.0,4.4,4.8,5.5,6.1,6.7,7.2]}]}"##
        }
        ChartKind::Correlogram => {
            r##"{"type":"correlogram","title":"Metric correlations","series":[{"name":"height","values":[150,160,170,165,180,155,175,168]},{"name":"weight","values":[55,65,72,68,82,58,78,70]},{"name":"age","values":[25,32,41,36,52,28,47,39]},{"name":"income","values":[42,55,61,58,88,47,79,66]}]}"##
        }
        ChartKind::AdjacencyMatrix => {
            r##"{"type":"adjacency_matrix","title":"Collaboration matrix","links":[{"source":"ana","target":"bo","value":4},{"source":"ana","target":"cy","value":2},{"source":"bo","target":"cy","value":6},{"source":"bo","target":"di","value":1},{"source":"cy","target":"di","value":3}]}"##
        }
        ChartKind::ParallelSets => {
            r##"{"type":"parallel_sets","title":"Signup source by plan","links":[{"source":"ads","target":"free","value":30},{"source":"ads","target":"pro","value":12},{"source":"organic","target":"free","value":42},{"source":"organic","target":"pro","value":28},{"source":"referral","target":"free","value":14},{"source":"referral","target":"pro","value":22}]}"##
        }
        ChartKind::CalendarHeatmap => {
            r##"{"type":"calendar_heatmap","title":"Commit activity","values":[{"label":"2025-01-06","value":3},{"label":"2025-01-07","value":7},{"label":"2025-01-08","value":2},{"label":"2025-01-09","value":9},{"label":"2025-01-10","value":5},{"label":"2025-01-13","value":6},{"label":"2025-01-14","value":1},{"label":"2025-01-15","value":8},{"label":"2025-01-16","value":4},{"label":"2025-01-17","value":7},{"label":"2025-01-20","value":2},{"label":"2025-01-21","value":5},{"label":"2025-01-22","value":9},{"label":"2025-01-23","value":3},{"label":"2025-01-24","value":6},{"label":"2025-01-28","value":4},{"label":"2025-01-29","value":7},{"label":"2025-01-30","value":2}]}"##
        }
        ChartKind::CirclePacking => {
            r##"{"type":"circle_packing","title":"Org size","values":[{"label":"core/frontend","value":12},{"label":"core/backend","value":18},{"label":"core/platform","value":8},{"label":"growth/ads","value":6},{"label":"growth/content","value":5}]}"##
        }
        ChartKind::RadialTree => {
            r##"{"type":"radial_tree","title":"Site structure","values":[{"label":"home/product/features","value":1},{"label":"home/product/pricing","value":1},{"label":"home/product/roadmap","value":1},{"label":"home/docs/guides","value":1},{"label":"home/docs/api","value":1},{"label":"home/docs/examples","value":1},{"label":"home/docs/faq","value":1},{"label":"home/blog/engineering","value":1},{"label":"home/blog/releases","value":1},{"label":"home/about/team","value":1},{"label":"home/about/contact","value":1}]}"##
        }
        ChartKind::Alluvial => {
            r##"{"type":"alluvial","title":"Plan migration across quarters","links":[{"source":"free-q1","target":"free-q2","value":22},{"source":"free-q1","target":"pro-q2","value":9},{"source":"pro-q1","target":"pro-q2","value":18},{"source":"pro-q1","target":"enterprise-q2","value":4}]}"##
        }
        ChartKind::Ohlc => {
            r##"{"type":"ohlc","title":"Weekly price bars","candles":[{"label":"W1","open":42,"high":47,"low":40,"close":45},{"label":"W2","open":45,"high":49,"low":43,"close":44},{"label":"W3","open":44,"high":51,"low":44,"close":50},{"label":"W4","open":50,"high":53,"low":46,"close":47},{"label":"W5","open":47,"high":52,"low":45,"close":51},{"label":"W6","open":51,"high":56,"low":50,"close":55}]}"##
        }
        ChartKind::Timeline => {
            r##"{"type":"timeline","title":"Product milestones","values":[{"label":"alpha","value":1.5},{"label":"beta","value":3.2},{"label":"launch","value":5.0},{"label":"v2","value":8.4},{"label":"intl","value":11.0}]}"##
        }
    };
    serde_json::from_str(json).map_err(|error| format!("invalid built-in example: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ninety_six_general_chart_types_are_registered() {
        let basic = chart_types().into_iter().filter(|item| item.basic).count();
        assert_eq!(basic, 96);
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
