use serde::{Deserialize, Serialize};

pub const DEFAULT_WIDTH: u32 = 720;
pub const DEFAULT_HEIGHT: u32 = 420;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    Line,
    Area,
    Bar,
    Column,
    Pie,
    Donut,
    Scatter,
    Bubble,
    Histogram,
    Boxplot,
    Heatmap,
    Radar,
    Map,
    Hemicycle,
    OpposingBenches,
}

impl<'de> Deserialize<'de> for ChartKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::parse(&value)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown chart type '{value}'")))
    }
}

impl ChartKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Area => "area",
            Self::Bar => "bar",
            Self::Column => "column",
            Self::Pie => "pie",
            Self::Donut => "donut",
            Self::Scatter => "scatter",
            Self::Bubble => "bubble",
            Self::Histogram => "histogram",
            Self::Boxplot => "boxplot",
            Self::Heatmap => "heatmap",
            Self::Radar => "radar",
            Self::Map => "map",
            Self::Hemicycle => "hemicycle",
            Self::OpposingBenches => "opposing_benches",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "line" => Some(Self::Line),
            "area" => Some(Self::Area),
            "bar" | "horizontal_bar" => Some(Self::Bar),
            "column" | "vertical_bar" => Some(Self::Column),
            "pie" => Some(Self::Pie),
            "donut" | "doughnut" => Some(Self::Donut),
            "scatter" => Some(Self::Scatter),
            "bubble" => Some(Self::Bubble),
            "histogram" => Some(Self::Histogram),
            "boxplot" | "box_plot" => Some(Self::Boxplot),
            "heatmap" | "heat_map" => Some(Self::Heatmap),
            "radar" | "spider" => Some(Self::Radar),
            "map" | "choropleth" => Some(Self::Map),
            "hemicycle" | "semicircle" => Some(Self::Hemicycle),
            "opposing_benches" | "opposing-benches" | "westminster" => Some(Self::OpposingBenches),
            _ => None,
        }
    }

    pub fn is_basic(self) -> bool {
        matches!(
            self,
            Self::Line
                | Self::Area
                | Self::Bar
                | Self::Column
                | Self::Pie
                | Self::Donut
                | Self::Scatter
                | Self::Bubble
                | Self::Histogram
                | Self::Boxplot
                | Self::Heatmap
                | Self::Radar
        )
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeName {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChartSpec {
    #[serde(rename = "type")]
    pub kind: ChartKind,
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default)]
    pub theme: ThemeName,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub x_label: Option<String>,
    #[serde(default)]
    pub y_label: Option<String>,
    #[serde(default = "default_true")]
    pub show_legend: bool,
    #[serde(default)]
    pub series: Vec<Series>,
    #[serde(default)]
    pub values: Vec<CategoryValue>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub parties: Vec<PartySeats>,
    #[serde(default)]
    pub heatmap: Option<HeatmapData>,
    #[serde(default)]
    pub map: Option<MapData>,
}

fn default_width() -> u32 {
    DEFAULT_WIDTH
}
fn default_height() -> u32 {
    DEFAULT_HEIGHT
}
fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Series {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub points: Vec<Point>,
    #[serde(default)]
    pub values: Vec<f64>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub size: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CategoryValue {
    pub label: String,
    pub value: f64,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HeatmapData {
    #[serde(default)]
    pub columns: Vec<String>,
    #[serde(default)]
    pub rows: Vec<HeatmapRow>,
    #[serde(default)]
    pub min_color: Option<String>,
    #[serde(default)]
    pub max_color: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HeatmapRow {
    pub label: String,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MapData {
    pub code: String,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub regions: Vec<MapRegionValue>,
    #[serde(default)]
    pub min_color: Option<String>,
    #[serde(default)]
    pub max_color: Option<String>,
    #[serde(default)]
    pub base_color: Option<String>,
    #[serde(default)]
    pub border_color: Option<String>,
    #[serde(default = "default_true")]
    pub show_labels: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MapRegionValue {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PartySeats {
    pub party: String,
    #[serde(default)]
    pub abbreviation: Option<String>,
    pub seats: u32,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub government: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RenderOutput {
    pub kind: String,
    pub width: u32,
    pub height: u32,
    pub svg: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChartTypeInfo {
    pub kind: String,
    pub title: String,
    pub description: String,
    pub data: String,
    pub basic: bool,
}

pub fn chart_types() -> Vec<ChartTypeInfo> {
    use ChartKind::*;
    [
        (
            Line,
            "Line",
            "Trends across an ordered numeric x axis.",
            "series[].points[{x,y}]",
        ),
        (
            Area,
            "Area",
            "A line chart with the region below the line filled.",
            "series[].points[{x,y}]",
        ),
        (
            Bar,
            "Bar",
            "Horizontal categorical comparison.",
            "values[{label,value}]",
        ),
        (
            Column,
            "Column",
            "Vertical categorical comparison.",
            "values[{label,value}]",
        ),
        (
            Pie,
            "Pie",
            "Part-to-whole proportions as circular slices.",
            "values[{label,value}]",
        ),
        (
            Donut,
            "Donut",
            "Part-to-whole proportions with a center total.",
            "values[{label,value}]",
        ),
        (
            Scatter,
            "Scatter",
            "Relationship between two numeric variables.",
            "series[].points[{x,y}]",
        ),
        (
            Bubble,
            "Bubble",
            "Scatter plot with a third numeric value encoded as area.",
            "series[].points[{x,y,size}]",
        ),
        (
            Histogram,
            "Histogram",
            "Distribution of numeric values in automatic bins.",
            "series[].values[]",
        ),
        (
            Boxplot,
            "Boxplot",
            "Median, quartiles, and range for one or more distributions.",
            "series[].values[]",
        ),
        (
            Heatmap,
            "Heatmap",
            "Matrix intensity encoded with color.",
            "heatmap.columns + heatmap.rows",
        ),
        (
            Radar,
            "Radar",
            "Multivariate profile over shared axes.",
            "labels + series[].values[]",
        ),
        (
            Map,
            "Map",
            "Outline or hexagon map with categorical or numeric region fills.",
            "map.code + map.regions[{id,value,color}]",
        ),
        (
            Hemicycle,
            "Hemicycle",
            "One dot per legislative seat in a semicircular chamber layout.",
            "parties[{party,seats,color}]",
        ),
        (
            OpposingBenches,
            "Opposing benches",
            "Government and opposition benches in a Westminster-style chamber.",
            "parties[{party,seats,color,government?}]",
        ),
    ]
    .into_iter()
    .map(|(kind, title, description, data)| ChartTypeInfo {
        kind: kind.as_str().to_string(),
        title: title.to_string(),
        description: description.to_string(),
        data: data.to_string(),
        basic: kind.is_basic(),
    })
    .collect()
}
