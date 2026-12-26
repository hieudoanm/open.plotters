use serde::{Deserialize, Serialize};

pub const DEFAULT_WIDTH: u32 = 720;
pub const DEFAULT_HEIGHT: u32 = 420;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    Line,
    Area,
    StepLine,
    Stem,
    ConnectedScatter,
    Streamgraph,
    StackedArea,
    PercentArea,
    RangeArea,
    Bar,
    Column,
    Lollipop,
    DotPlot,
    Pareto,
    Waffle,
    GroupedColumn,
    StackedColumn,
    GroupedBar,
    StackedBar,
    Pie,
    Donut,
    PolarArea,
    RadialBar,
    RadialColumn,
    PackedBubble,
    Scatter,
    Hexbin,
    Bubble,
    Histogram,
    Boxplot,
    Violin,
    StripPlot,
    Beeswarm,
    Density,
    Ridgeline,
    Ecdf,
    QqPlot,
    Raincloud,
    Heatmap,
    MatrixBubble,
    Radar,
    Dumbbell,
    Slope,
    ParallelCoordinates,
    PopulationPyramid,
    Marimekko,
    Horizon,
    PercentColumn,
    Bullet,
    Waterfall,
    Funnel,
    Gauge,
    Treemap,
    Sunburst,
    Icicle,
    Tree,
    SmallMultiples,
    Splom,
    Chord,
    Arc,
    Network,
    WordCloud,
    Venn,
    Bump,
    DifferenceArea,
    BarInBar,
    RangeColumn,
    RangeBar,
    PercentBar,
    Gantt,
    Candlestick,
    Sankey,
    Map,
    Hemicycle,
    OpposingBenches,
    Horseshoe,
    SeatGrid,
    SeatWaffle,
    Football,
    Spline,
    StepArea,
    PolarScatter,
    Sparkline,
    Spiral,
    SemiDonut,
    WindRose,
    Pyramid,
    NestedDonut,
    ProportionalArea,
    RadialArea,
    DivergingBar,
    FrequencyPolygon,
    StemLeaf,
    RugPlot,
    Correlogram,
    AdjacencyMatrix,
    ParallelSets,
    CalendarHeatmap,
    CirclePacking,
    RadialTree,
    Alluvial,
    Ohlc,
    Timeline,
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
            Self::StepLine => "step_line",
            Self::Stem => "stem",
            Self::ConnectedScatter => "connected_scatter",
            Self::Streamgraph => "streamgraph",
            Self::StackedArea => "stacked_area",
            Self::PercentArea => "percent_area",
            Self::RangeArea => "range_area",
            Self::Bar => "bar",
            Self::Column => "column",
            Self::Lollipop => "lollipop",
            Self::DotPlot => "dot_plot",
            Self::Pareto => "pareto",
            Self::Waffle => "waffle",
            Self::RadialColumn => "radial_column",
            Self::PackedBubble => "packed_bubble",
            Self::GroupedColumn => "grouped_column",
            Self::StackedColumn => "stacked_column",
            Self::GroupedBar => "grouped_bar",
            Self::StackedBar => "stacked_bar",
            Self::Pie => "pie",
            Self::Donut => "donut",
            Self::PolarArea => "polar_area",
            Self::RadialBar => "radial_bar",
            Self::Scatter => "scatter",
            Self::Hexbin => "hexbin",
            Self::Bubble => "bubble",
            Self::Histogram => "histogram",
            Self::Boxplot => "boxplot",
            Self::Violin => "violin",
            Self::StripPlot => "strip_plot",
            Self::Beeswarm => "beeswarm",
            Self::Density => "density",
            Self::Ridgeline => "ridgeline",
            Self::Ecdf => "ecdf",
            Self::Heatmap => "heatmap",
            Self::MatrixBubble => "matrix_bubble",
            Self::Radar => "radar",
            Self::Dumbbell => "dumbbell",
            Self::Slope => "slope",
            Self::ParallelCoordinates => "parallel_coordinates",
            Self::PopulationPyramid => "population_pyramid",
            Self::Marimekko => "marimekko",
            Self::Horizon => "horizon",
            Self::PercentColumn => "percent_column",
            Self::Bullet => "bullet",
            Self::QqPlot => "qq_plot",
            Self::Raincloud => "raincloud",
            Self::Gantt => "gantt",
            Self::Candlestick => "candlestick",
            Self::Sankey => "sankey",
            Self::Waterfall => "waterfall",
            Self::Funnel => "funnel",
            Self::Gauge => "gauge",
            Self::Treemap => "treemap",
            Self::Sunburst => "sunburst",
            Self::Icicle => "icicle",
            Self::Tree => "tree",
            Self::SmallMultiples => "small_multiples",
            Self::Splom => "splom",
            Self::Chord => "chord",
            Self::Arc => "arc",
            Self::Network => "network",
            Self::WordCloud => "word_cloud",
            Self::Venn => "venn",
            Self::Bump => "bump",
            Self::DifferenceArea => "difference_area",
            Self::BarInBar => "bar_in_bar",
            Self::RangeColumn => "range_column",
            Self::RangeBar => "range_bar",
            Self::PercentBar => "percent_bar",
            Self::Map => "map",
            Self::Hemicycle => "hemicycle",
            Self::OpposingBenches => "opposing_benches",
            Self::Horseshoe => "horseshoe",
            Self::SeatGrid => "seat_grid",
            Self::SeatWaffle => "seat_waffle",
            Self::Football => "football",
            Self::Spline => "spline",
            Self::StepArea => "step_area",
            Self::PolarScatter => "polar_scatter",
            Self::Sparkline => "sparkline",
            Self::Spiral => "spiral",
            Self::SemiDonut => "semi_donut",
            Self::WindRose => "wind_rose",
            Self::Pyramid => "pyramid_chart",
            Self::NestedDonut => "nested_donut",
            Self::ProportionalArea => "proportional_area",
            Self::RadialArea => "radial_area",
            Self::DivergingBar => "diverging_bar",
            Self::FrequencyPolygon => "frequency_polygon",
            Self::StemLeaf => "stem_leaf",
            Self::RugPlot => "rug_plot",
            Self::Correlogram => "correlogram",
            Self::AdjacencyMatrix => "adjacency_matrix",
            Self::ParallelSets => "parallel_sets",
            Self::CalendarHeatmap => "calendar_heatmap",
            Self::CirclePacking => "circle_packing",
            Self::RadialTree => "radial_tree",
            Self::Alluvial => "alluvial",
            Self::Ohlc => "ohlc",
            Self::Timeline => "timeline",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "line" => Some(Self::Line),
            "area" => Some(Self::Area),
            "step_line" | "step" | "step-line" | "stepline" => Some(Self::StepLine),
            "stem" | "stem_plot" | "needle" => Some(Self::Stem),
            "connected_scatter" | "connected-scatter" | "trajectory" => {
                Some(Self::ConnectedScatter)
            }
            "streamgraph" | "stream_graph" | "stream" => Some(Self::Streamgraph),
            "stacked_area" | "stacked-area" => Some(Self::StackedArea),
            "percent_area" | "percent_stacked_area" | "normalized_area" => Some(Self::PercentArea),
            "range_area" | "band" | "confidence_band" | "span_area" => Some(Self::RangeArea),
            "bar" | "horizontal_bar" => Some(Self::Bar),
            "column" | "vertical_bar" => Some(Self::Column),
            "lollipop" | "lollipop_chart" => Some(Self::Lollipop),
            "dot_plot" | "dotplot" | "dot-plot" | "cleveland" => Some(Self::DotPlot),
            "pareto" | "pareto_chart" => Some(Self::Pareto),
            "waffle" | "waffle_chart" | "isotype" => Some(Self::Waffle),
            "radial_column" | "radial-column" | "circular_barplot" | "radial_barplot" => {
                Some(Self::RadialColumn)
            }
            "packed_bubble" | "packed-bubble" | "proportional_circles" => Some(Self::PackedBubble),
            "grouped_column" | "clustered_column" => Some(Self::GroupedColumn),
            "stacked_column" => Some(Self::StackedColumn),
            "grouped_bar" | "clustered_bar" => Some(Self::GroupedBar),
            "stacked_bar" => Some(Self::StackedBar),
            "pie" => Some(Self::Pie),
            "donut" | "doughnut" => Some(Self::Donut),
            "polar_area" | "polar-area" | "rose" | "nightingale" => Some(Self::PolarArea),
            "radial_bar" | "radial-bar" | "circular_bar" => Some(Self::RadialBar),
            "scatter" => Some(Self::Scatter),
            "hexbin" | "hex_bin" | "hexagonal_binning" => Some(Self::Hexbin),
            "bubble" => Some(Self::Bubble),
            "histogram" => Some(Self::Histogram),
            "boxplot" | "box_plot" => Some(Self::Boxplot),
            "violin" | "violin_plot" => Some(Self::Violin),
            "strip_plot" | "strip" | "stripplot" | "jitter" => Some(Self::StripPlot),
            "beeswarm" | "bee_swarm" | "swarm" => Some(Self::Beeswarm),
            "density" | "kde" | "density_plot" => Some(Self::Density),
            "ridgeline" | "ridge" | "ridge_line" | "joyplot" => Some(Self::Ridgeline),
            "ecdf" | "empirical_cdf" => Some(Self::Ecdf),
            "heatmap" | "heat_map" => Some(Self::Heatmap),
            "matrix_bubble" | "balloon" | "balloon_plot" | "bubble_matrix" => {
                Some(Self::MatrixBubble)
            }
            "radar" | "spider" => Some(Self::Radar),
            "dumbbell" | "dumbbell_chart" => Some(Self::Dumbbell),
            "slope" | "slopegraph" | "slope_graph" => Some(Self::Slope),
            "parallel_coordinates" | "parallel" | "parallel_coords" => {
                Some(Self::ParallelCoordinates)
            }
            "population_pyramid" | "pyramid" | "tornado" | "butterfly" => {
                Some(Self::PopulationPyramid)
            }
            "marimekko" | "mosaic" | "mekko" => Some(Self::Marimekko),
            "horizon" | "horizon_chart" => Some(Self::Horizon),
            "percent_column" | "percent_stacked_column" | "normalized_column" => {
                Some(Self::PercentColumn)
            }
            "bullet" | "bullet_chart" | "bullet_graph" => Some(Self::Bullet),
            "qq_plot" | "qq" | "q-q" | "quantile_quantile" => Some(Self::QqPlot),
            "raincloud" | "raincloud_plot" => Some(Self::Raincloud),
            "gantt" | "gantt_chart" => Some(Self::Gantt),
            "candlestick" | "candles" => Some(Self::Candlestick),
            "sankey" | "sankey_diagram" => Some(Self::Sankey),
            "splom" | "scatter_matrix" | "scatterplot_matrix" | "pairs" => Some(Self::Splom),
            "chord" | "chord_diagram" => Some(Self::Chord),
            "arc" | "arc_diagram" => Some(Self::Arc),
            "network" | "node_link" | "graph" => Some(Self::Network),
            "word_cloud" | "wordcloud" | "tag_cloud" => Some(Self::WordCloud),
            "venn" | "venn_diagram" => Some(Self::Venn),
            "bump" | "bump_chart" | "ranking" => Some(Self::Bump),
            "difference_area" | "difference" | "deviation_area" => Some(Self::DifferenceArea),
            "bar_in_bar" | "bar-in-bar" | "nested_bar" => Some(Self::BarInBar),
            "range_column" | "floating_column" | "span_column" => Some(Self::RangeColumn),
            "range_bar" | "floating_bar" | "span_bar" => Some(Self::RangeBar),
            "percent_bar" | "percent_stacked_bar" | "normalized_bar" => Some(Self::PercentBar),
            "waterfall" => Some(Self::Waterfall),
            "funnel" => Some(Self::Funnel),
            "gauge" => Some(Self::Gauge),
            "treemap" => Some(Self::Treemap),
            "sunburst" => Some(Self::Sunburst),
            "icicle" | "partition" => Some(Self::Icicle),
            "tree" | "tree_diagram" => Some(Self::Tree),
            "small_multiples" | "trellis" | "small-multiples" | "facets" => {
                Some(Self::SmallMultiples)
            }
            "map" | "choropleth" => Some(Self::Map),
            "hemicycle" | "semicircle" => Some(Self::Hemicycle),
            "opposing_benches" | "opposing-benches" | "westminster" => Some(Self::OpposingBenches),
            "horseshoe" | "horseshoe_seating" | "u_shape" | "u-shape" => Some(Self::Horseshoe),
            "seat_grid" | "seat-grid" | "rectangular_grid" | "seat_rectangle" => {
                Some(Self::SeatGrid)
            }
            "seat_waffle" | "seat-waffle" | "waffle_seats" | "chamber_waffle" => {
                Some(Self::SeatWaffle)
            }
            "football" | "soccer" | "formation" | "football_formation" | "lineup" => {
                Some(Self::Football)
            }
            "spline" | "smooth_line" | "spline_line" => Some(Self::Spline),
            "step_area" | "step-area" | "stepped_area" => Some(Self::StepArea),
            "polar_scatter" | "polar-scatter" | "polar_plot" => Some(Self::PolarScatter),
            "sparkline" | "spark_line" | "microline" => Some(Self::Sparkline),
            "spiral" | "spiral_plot" | "time_spiral" => Some(Self::Spiral),
            "semi_donut" | "semi-donut" | "half_donut" | "half-donut" | "semicircle_donut" => {
                Some(Self::SemiDonut)
            }
            "wind_rose" | "wind-rose" | "windrose" => Some(Self::WindRose),
            "pyramid_chart" | "inverted_funnel" | "pyramid_slices" => Some(Self::Pyramid),
            "nested_donut" | "nested-donut" | "multi_ring" | "multi-level_donut" => {
                Some(Self::NestedDonut)
            }
            "proportional_area" | "proportional-area" | "area_symbols" | "proportional_squares" => {
                Some(Self::ProportionalArea)
            }
            "radial_area" | "radial-area" | "polar_area_line" | "radar_area" => {
                Some(Self::RadialArea)
            }
            "diverging_bar" | "diverging-bar" | "diverging_column" | "likert" => {
                Some(Self::DivergingBar)
            }
            "frequency_polygon" | "frequency-polygon" | "freq_polygon" => {
                Some(Self::FrequencyPolygon)
            }
            "stem_leaf" | "stem-leaf" | "stem_and_leaf" | "stem-and-leaf" | "stemplot" => {
                Some(Self::StemLeaf)
            }
            "rug_plot" | "rug-plot" | "rug" | "rugplot" => Some(Self::RugPlot),
            "correlogram" | "correlation_matrix" | "correlation-matrix" => Some(Self::Correlogram),
            "adjacency_matrix" | "adjacency-matrix" | "matrix_diagram" => {
                Some(Self::AdjacencyMatrix)
            }
            "parallel_sets" | "parallel-sets" | "parsets" => Some(Self::ParallelSets),
            "calendar_heatmap" | "calendar-heatmap" | "calendar" | "github_heatmap" => {
                Some(Self::CalendarHeatmap)
            }
            "circle_packing" | "circle-packing" | "packed_circles" | "circular_packing" => {
                Some(Self::CirclePacking)
            }
            "radial_tree" | "radial-tree" | "radial_dendrogram" => Some(Self::RadialTree),
            "alluvial" | "alluvial_diagram" => Some(Self::Alluvial),
            "ohlc" | "ohlc_chart" | "open_high_low_close" => Some(Self::Ohlc),
            "timeline" | "milestone" | "milestones" | "event_timeline" => Some(Self::Timeline),
            _ => None,
        }
    }

    pub fn is_basic(self) -> bool {
        matches!(
            self,
            Self::Line
                | Self::Area
                | Self::StepLine
                | Self::Stem
                | Self::ConnectedScatter
                | Self::Streamgraph
                | Self::StackedArea
                | Self::PercentArea
                | Self::RangeArea
                | Self::Bar
                | Self::Column
                | Self::Lollipop
                | Self::DotPlot
                | Self::Pareto
                | Self::Waffle
                | Self::RadialColumn
                | Self::PackedBubble
                | Self::GroupedColumn
                | Self::StackedColumn
                | Self::GroupedBar
                | Self::StackedBar
                | Self::Pie
                | Self::Donut
                | Self::PolarArea
                | Self::RadialBar
                | Self::Scatter
                | Self::Hexbin
                | Self::Bubble
                | Self::Histogram
                | Self::Boxplot
                | Self::Violin
                | Self::StripPlot
                | Self::Beeswarm
                | Self::Density
                | Self::Ridgeline
                | Self::Ecdf
                | Self::Heatmap
                | Self::Radar
                | Self::Dumbbell
                | Self::Slope
                | Self::ParallelCoordinates
                | Self::PopulationPyramid
                | Self::Marimekko
                | Self::Horizon
                | Self::PercentColumn
                | Self::Bullet
                | Self::Waterfall
                | Self::Funnel
                | Self::Gauge
                | Self::Treemap
                | Self::Sunburst
                | Self::Icicle
                | Self::Tree
                | Self::SmallMultiples
                | Self::Splom
                | Self::Chord
                | Self::Arc
                | Self::Network
                | Self::WordCloud
                | Self::Venn
                | Self::Bump
                | Self::DifferenceArea
                | Self::BarInBar
                | Self::RangeColumn
                | Self::RangeBar
                | Self::PercentBar
                | Self::MatrixBubble
                | Self::QqPlot
                | Self::Raincloud
                | Self::Gantt
                | Self::Candlestick
                | Self::Sankey
                | Self::Spline
                | Self::StepArea
                | Self::PolarScatter
                | Self::Sparkline
                | Self::Spiral
                | Self::SemiDonut
                | Self::WindRose
                | Self::Pyramid
                | Self::NestedDonut
                | Self::ProportionalArea
                | Self::RadialArea
                | Self::DivergingBar
                | Self::FrequencyPolygon
                | Self::StemLeaf
                | Self::RugPlot
                | Self::Correlogram
                | Self::AdjacencyMatrix
                | Self::ParallelSets
                | Self::CalendarHeatmap
                | Self::CirclePacking
                | Self::RadialTree
                | Self::Alluvial
                | Self::Ohlc
                | Self::Timeline
        )
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeName {
    #[default]
    Light,
    Dark,
    Solarized,
    Ggplot,
    Tableau,
    Seaborn,
    Vivid,
    Pastel,
    Noir,
    Corporate,
    Retro,
    Neon,
    SolarizedLight,
    Dracula,
    Nord,
    Gruvbox,
    Monokai,
    TokyoNight,
    RosePine,
    Catppuccin,
    Ocean,
    Forest,
    Sunset,
    Colorblind,
    OneDark,
    Kanagawa,
    Everforest,
    Palenight,
    GithubDark,
    HighContrast,
    Ft,
    Economist,
    Fivethirtyeight,
    Excel,
    Material,
    Candy,
}

impl ThemeName {
    pub const ALL: [ThemeName; 36] = [
        ThemeName::Light,
        ThemeName::Dark,
        ThemeName::Solarized,
        ThemeName::Ggplot,
        ThemeName::Tableau,
        ThemeName::Seaborn,
        ThemeName::Vivid,
        ThemeName::Pastel,
        ThemeName::Noir,
        ThemeName::Corporate,
        ThemeName::Retro,
        ThemeName::Neon,
        ThemeName::SolarizedLight,
        ThemeName::Dracula,
        ThemeName::Nord,
        ThemeName::Gruvbox,
        ThemeName::Monokai,
        ThemeName::TokyoNight,
        ThemeName::RosePine,
        ThemeName::Catppuccin,
        ThemeName::Ocean,
        ThemeName::Forest,
        ThemeName::Sunset,
        ThemeName::Colorblind,
        ThemeName::OneDark,
        ThemeName::Kanagawa,
        ThemeName::Everforest,
        ThemeName::Palenight,
        ThemeName::GithubDark,
        ThemeName::HighContrast,
        ThemeName::Ft,
        ThemeName::Economist,
        ThemeName::Fivethirtyeight,
        ThemeName::Excel,
        ThemeName::Material,
        ThemeName::Candy,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ThemeName::Light => "light",
            ThemeName::Dark => "dark",
            ThemeName::Solarized => "solarized",
            ThemeName::Ggplot => "ggplot",
            ThemeName::Tableau => "tableau",
            ThemeName::Seaborn => "seaborn",
            ThemeName::Vivid => "vivid",
            ThemeName::Pastel => "pastel",
            ThemeName::Noir => "noir",
            ThemeName::Corporate => "corporate",
            ThemeName::Retro => "retro",
            ThemeName::Neon => "neon",
            ThemeName::SolarizedLight => "solarized_light",
            ThemeName::Dracula => "dracula",
            ThemeName::Nord => "nord",
            ThemeName::Gruvbox => "gruvbox",
            ThemeName::Monokai => "monokai",
            ThemeName::TokyoNight => "tokyo_night",
            ThemeName::RosePine => "rose_pine",
            ThemeName::Catppuccin => "catppuccin",
            ThemeName::Ocean => "ocean",
            ThemeName::Forest => "forest",
            ThemeName::Sunset => "sunset",
            ThemeName::Colorblind => "colorblind",
            ThemeName::OneDark => "one_dark",
            ThemeName::Kanagawa => "kanagawa",
            ThemeName::Everforest => "everforest",
            ThemeName::Palenight => "palenight",
            ThemeName::GithubDark => "github_dark",
            ThemeName::HighContrast => "high_contrast",
            ThemeName::Ft => "ft",
            ThemeName::Economist => "economist",
            ThemeName::Fivethirtyeight => "fivethirtyeight",
            ThemeName::Excel => "excel",
            ThemeName::Material => "material",
            ThemeName::Candy => "candy",
        }
    }

    /// Whether the theme paints a dark canvas — renderers use this to flip
    /// contrast-sensitive details (overlaid text, blending, alpha overlays).
    pub fn is_dark(self) -> bool {
        matches!(
            self,
            ThemeName::Dark
                | ThemeName::Solarized
                | ThemeName::Neon
                | ThemeName::Dracula
                | ThemeName::Nord
                | ThemeName::Gruvbox
                | ThemeName::Monokai
                | ThemeName::TokyoNight
                | ThemeName::RosePine
                | ThemeName::OneDark
                | ThemeName::Kanagawa
                | ThemeName::Everforest
                | ThemeName::Palenight
                | ThemeName::GithubDark
        )
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ThemeColors {
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub foreground: Option<String>,
    #[serde(default)]
    pub muted: Option<String>,
    #[serde(default)]
    pub grid: Option<String>,
    #[serde(default)]
    pub axis: Option<String>,
    #[serde(default)]
    pub panel: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct FootballTeam {
    /// Hyphenated line notation — "4-4-2", "4-2-3-1" — defense to attack,
    /// summing to ten outfield players.
    pub formation: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    /// Optional 11 labels (numbers or short names) in goalkeeper-then-lines
    /// order.
    #[serde(default)]
    pub players: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct FootballData {
    pub home: FootballTeam,
    #[serde(default)]
    pub away: Option<FootballTeam>,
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
    pub palette: Vec<String>,
    #[serde(default)]
    pub colors: Option<ThemeColors>,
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
    #[serde(default)]
    pub intervals: Vec<Interval>,
    #[serde(default)]
    pub candles: Vec<Candle>,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default)]
    pub football: Option<FootballData>,
    #[serde(default)]
    pub animation: Option<AnimationSpec>,
    /// Internal: set by `render` when the palette was auto-filled from the
    /// theme. Never serialized — renderers use it to preserve custom fallback
    /// colors (e.g. candlestick green/red) for palette-less specs.
    #[serde(skip)]
    pub palette_from_theme: bool,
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

/// Declarative CSS-keyframe animation applied to the chart's graphical
/// marks. Absent means a fully static document — byte-identical to
/// pre-animation output. `effect` defaults to `auto`, which picks the
/// signature effect for the chart kind (draw-in strokes, growing bars,
/// staggered fade for everything else).
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct AnimationSpec {
    #[serde(default)]
    pub effect: AnimationEffect,
    #[serde(default)]
    pub duration_ms: Option<u32>,
    #[serde(default)]
    pub stagger_ms: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimationEffect {
    /// Pick the signature effect for the chart kind.
    #[default]
    Auto,
    /// Staggered opacity fade for every graphical mark.
    Fade,
    /// Bars grow from their baseline (bar/column families only).
    Grow,
    /// Stroked paths draw themselves in; other marks fade.
    Draw,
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

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Interval {
    pub label: String,
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub group: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Candle {
    pub label: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Link {
    pub source: String,
    pub target: String,
    pub value: f64,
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
            StepLine,
            "Step line",
            "XY series with step interpolation for discrete changes.",
            "series[].points[{x,y}]",
        ),
        (
            Stem,
            "Stem",
            "Discrete samples as vertical needles from a zero baseline.",
            "series[].points[{x,y}]",
        ),
        (
            ConnectedScatter,
            "Connected scatter",
            "Scatter points connected in input order showing a trajectory.",
            "series[].points[{x,y}]",
        ),
        (
            Hexbin,
            "Hexbin",
            "Hexagonal density binning for dense scatter data.",
            "series[].points[{x,y}]",
        ),
        (
            QqPlot,
            "QQ plot",
            "Sample quantiles against theoretical normal quantiles.",
            "series[].values[]",
        ),
        (
            Raincloud,
            "Raincloud",
            "Half-violin density, boxplot and jittered samples combined.",
            "series[].values[]",
        ),
        (
            Streamgraph,
            "Streamgraph",
            "Stacked ordered series as a flowing, centrally balanced stream.",
            "labels + series[].values[]",
        ),
        (
            StackedArea,
            "Stacked area",
            "Baseline-zero stacked filled areas showing composition over time.",
            "labels + series[].values[]",
        ),
        (
            PercentArea,
            "Percent area",
            "100%-normalized stacked area comparing proportional composition.",
            "labels + series[].values[]",
        ),
        (
            RangeArea,
            "Range area",
            "Filled band between lower and upper bound series.",
            "labels + exactly two series[].values[]",
        ),
        (
            SmallMultiples,
            "Small multiples",
            "Trellis grid of per-series area panels on a shared scale.",
            "labels + series[].values[]",
        ),
        (
            Splom,
            "SPLOM",
            "Scatter plot matrix of pairwise variable panels.",
            "labels + series[].values[]",
        ),
        (
            Chord,
            "Chord",
            "Radial flow diagram of pairwise exchange magnitudes.",
            "heatmap.rows[].values[]",
        ),
        (
            Arc,
            "Arc diagram",
            "Nodes on a baseline connected by weighted arcs.",
            "links[].source/target/value",
        ),
        (
            Network,
            "Network",
            "Node-link diagram laid out on a circle by flow volume.",
            "links[].source/target/value",
        ),
        (
            WordCloud,
            "Word cloud",
            "Words sized by frequency in a deterministic spiral layout.",
            "values[].value",
        ),
        (
            Venn,
            "Venn",
            "Two- or three-set intersection diagram with region values.",
            "values[].label (sets joined with &) + value",
        ),
        (
            Bump,
            "Bump",
            "Ranking changes across time points.",
            "labels + series[].values[]",
        ),
        (
            DifferenceArea,
            "Difference area",
            "Deviation shading between two series split at crossings.",
            "labels + series[2].values[]",
        ),
        (
            BarInBar,
            "Bar in bar",
            "Nested bars comparing two magnitudes per category.",
            "labels + series[2].values[]",
        ),
        (
            RangeColumn,
            "Range column",
            "Floating vertical spans between lower and upper values.",
            "labels + series[2].values[]",
        ),
        (
            RangeBar,
            "Range bar",
            "Floating horizontal spans between lower and upper values.",
            "labels + series[2].values[]",
        ),
        (
            PercentBar,
            "Percent bar",
            "Horizontal 100%-normalized stacked bars.",
            "labels + series[].values[]",
        ),
        (
            PercentColumn,
            "Percent column",
            "100%-normalized stacked columns comparing proportional mix.",
            "labels + series[].values[]",
        ),
        (
            PopulationPyramid,
            "Population pyramid",
            "Back-to-back horizontal bars comparing two groups per category.",
            "labels + exactly two series[].values[]",
        ),
        (
            Marimekko,
            "Marimekko",
            "Variable-width stacked columns where width and height both encode value.",
            "labels + series[].values[]",
        ),
        (
            Horizon,
            "Horizon",
            "Layered mirror bands compressing series into dense rows.",
            "labels + series[].values[]",
        ),
        (
            Bullet,
            "Bullet",
            "Actual performance bar against a target marker on qualitative bands.",
            "labels + exactly two series[].values[]",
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
            Lollipop,
            "Lollipop",
            "Categorical comparison with thin stems and emphasized endpoint markers.",
            "values[{label,value}]",
        ),
        (
            DotPlot,
            "Dot plot",
            "Cleveland dot plot comparing category values on a shared scale.",
            "values[{label,value}]",
        ),
        (
            Pareto,
            "Pareto",
            "Sorted columns with a cumulative percentage line.",
            "values[{label,value}]",
        ),
        (
            Waffle,
            "Waffle",
            "Grid of unit squares showing proportional composition.",
            "values[{label,value}]",
        ),
        (
            RadialColumn,
            "Radial column",
            "Circular barplot with bars radiating outward.",
            "values[{label,value}]",
        ),
        (
            PackedBubble,
            "Packed bubble",
            "Proportionally sized non-overlapping circles.",
            "values[{label,value}]",
        ),
        (
            GroupedColumn,
            "Grouped column",
            "Vertical comparison of multiple series across shared categories.",
            "labels + series[].values[]",
        ),
        (
            StackedColumn,
            "Stacked column",
            "Vertical part-to-whole comparison across shared categories.",
            "labels + series[].values[]",
        ),
        (
            GroupedBar,
            "Grouped bar",
            "Horizontal comparison of multiple series across shared categories.",
            "labels + series[].values[]",
        ),
        (
            StackedBar,
            "Stacked bar",
            "Horizontal part-to-whole comparison across shared categories.",
            "labels + series[].values[]",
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
            PolarArea,
            "Polar area",
            "Categorical magnitudes as equal-angle radial sectors.",
            "values[{label,value}]",
        ),
        (
            RadialBar,
            "Radial bar",
            "Category values as concentric circular progress rings.",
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
            Violin,
            "Violin",
            "Distribution density and spread for one or more numeric series.",
            "series[].values[]",
        ),
        (
            StripPlot,
            "Strip plot",
            "Raw samples jittered along one axis per group.",
            "series[].values[]",
        ),
        (
            Beeswarm,
            "Beeswarm",
            "Raw samples packed without overlap per group.",
            "series[].values[]",
        ),
        (
            Density,
            "Density",
            "Kernel-density estimate curves for one or more distributions.",
            "series[].values[]",
        ),
        (
            Ridgeline,
            "Ridgeline",
            "Vertically stacked overlapping density curves per group.",
            "series[].values[]",
        ),
        (
            Ecdf,
            "ECDF",
            "Empirical cumulative distribution step curves.",
            "series[].values[]",
        ),
        (
            Heatmap,
            "Heatmap",
            "Matrix intensity encoded with color.",
            "heatmap.columns + heatmap.rows",
        ),
        (
            MatrixBubble,
            "Matrix bubble",
            "Balloon plot with circle size and color encoding matrix values.",
            "heatmap{columns,rows[].values[]}",
        ),
        (
            Gantt,
            "Gantt",
            "Task intervals along a shared timeline.",
            "intervals[{label,start,end,group?}]",
        ),
        (
            Candlestick,
            "Candlestick",
            "Open-high-low-close price movement per period.",
            "candles[{label,open,high,low,close}]",
        ),
        (
            Sankey,
            "Sankey",
            "Flow quantities between nodes as weighted ribbons.",
            "links[{source,target,value}]",
        ),
        (
            Radar,
            "Radar",
            "Multivariate profile over shared axes.",
            "labels + series[].values[]",
        ),
        (
            Dumbbell,
            "Dumbbell",
            "Range between paired values for each category.",
            "labels + two series[].values[]",
        ),
        (
            Slope,
            "Slope",
            "Slopegraph of rank and value change across ordered points.",
            "labels + series[].values[]",
        ),
        (
            ParallelCoordinates,
            "Parallel coordinates",
            "Multivariate profiles across parallel normalized axes.",
            "labels + series[].values[]",
        ),
        (
            Waterfall,
            "Waterfall",
            "Sequential positive and negative contributions to a running total.",
            "values[{label,value}]",
        ),
        (
            Funnel,
            "Funnel",
            "Progressive stage conversion from top to bottom.",
            "values[{label,value}]",
        ),
        (
            Gauge,
            "Gauge",
            "A single percentage value on a semicircular scale.",
            "values[0].value as a percentage from 0 to 100",
        ),
        (
            Treemap,
            "Treemap",
            "Part-to-whole proportions as nested rectangular areas.",
            "values[{label,value}]",
        ),
        (
            Sunburst,
            "Sunburst",
            "Hierarchical radial partition from slash-separated label paths.",
            "values[{label:path/with/slashes,value}]",
        ),
        (
            Icicle,
            "Icicle",
            "Hierarchical rectangular partition from slash-separated label paths.",
            "values[{label:path/with/slashes,value}]",
        ),
        (
            Tree,
            "Tree",
            "Node-link hierarchy diagram from slash-separated label paths.",
            "values[{label:path/with/slashes,value}]",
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
        (
            Horseshoe,
            "Horseshoe",
            "One dot per seat in a U-shaped horseshoe chamber layout.",
            "parties[{party,seats,color}]",
        ),
        (
            SeatGrid,
            "Seat grid",
            "Rectangular grid of per-seat dots in contiguous party blocks.",
            "parties[{party,seats,color}]",
        ),
        (
            SeatWaffle,
            "Seat waffle",
            "Waffle grid of per-seat tiles colored by party.",
            "parties[{party,seats,color}]",
        ),
        (
            Football,
            "Football",
            "One or two team formations positioned on a football pitch.",
            "football{home{formation,color?,players?[11]},away?{...}}",
        ),
        (
            Spline,
            "Spline",
            "Smoothed trends through every point with cubic spline interpolation.",
            "series[].points",
        ),
        (
            StepArea,
            "Step area",
            "Stepwise filled area for piecewise-constant quantities.",
            "series[].points",
        ),
        (
            PolarScatter,
            "Polar scatter",
            "Scatter points positioned by angle and radius on a polar grid.",
            "series[].points (x=angle, y=radius)",
        ),
        (
            Sparkline,
            "Sparkline",
            "Compact axes-free trend line with a subtle area fill.",
            "series[].points",
        ),
        (
            Spiral,
            "Spiral",
            "Cyclical time series wound around a spiral axis.",
            "series[].points",
        ),
        (
            SemiDonut,
            "Semi donut",
            "Part-to-whole composition over a half-circle ring.",
            "values[{label,value}]",
        ),
        (
            WindRose,
            "Wind rose",
            "Stacked radial sectors for directional intensity by category.",
            "labels + series[].values[]",
        ),
        (
            Pyramid,
            "Pyramid",
            "Inverted funnel of centered trapezoid slices tapering to the apex.",
            "values[{label,value}]",
        ),
        (
            NestedDonut,
            "Nested donut",
            "Concentric rings each composing a whole per series.",
            "labels + series[].values[]",
        ),
        (
            ProportionalArea,
            "Proportional area",
            "Squares sized by value for direct area comparison.",
            "values[{label,value}]",
        ),
        (
            RadialArea,
            "Radial area",
            "Filled area wrapped around a polar grid.",
            "labels + series[].values[]",
        ),
        (
            DivergingBar,
            "Diverging bar",
            "Positive and negative values extending from a central baseline.",
            "values[{label,value}] signed",
        ),
        (
            FrequencyPolygon,
            "Frequency polygon",
            "Binned distribution drawn as a closed polyline anchored at zero.",
            "series[].values",
        ),
        (
            StemLeaf,
            "Stem-and-leaf",
            "Tukey stem-and-leaf display of every sample digit.",
            "series[].values",
        ),
        (
            RugPlot,
            "Rug plot",
            "One tick per observation along a numeric axis.",
            "series[].values",
        ),
        (
            Correlogram,
            "Correlogram",
            "Pairwise Pearson correlations as an intensity matrix.",
            "series[].values aligned observations",
        ),
        (
            AdjacencyMatrix,
            "Adjacency matrix",
            "Network structure as a symmetric matrix of link intensities.",
            "links[{source,target,value}]",
        ),
        (
            ParallelSets,
            "Parallel sets",
            "Categorical co-occurrence flows between two axes as ribbons.",
            "links[{source,target,value}]",
        ),
        (
            CalendarHeatmap,
            "Calendar heatmap",
            "Daily intensities on a weeks-by-weekday calendar grid.",
            "values[{label:YYYY-MM-DD,value}]",
        ),
        (
            CirclePacking,
            "Circle packing",
            "Nested circles for hierarchical part-to-whole structure.",
            "values[{label:path/with/slashes,value}]",
        ),
        (
            RadialTree,
            "Radial tree",
            "Node-link hierarchy radiating from the center.",
            "values[{label:path/with/slashes,value}]",
        ),
        (
            Alluvial,
            "Alluvial",
            "Category redistribution across stages as full-height ribbons.",
            "links[{source,target,value}]",
        ),
        (
            Ohlc,
            "OHLC",
            "Open-high-low-close price movement as ticked bars.",
            "candles[{label,open,high,low,close}]",
        ),
        (
            Timeline,
            "Timeline",
            "Events positioned on a numeric time axis with alternating callouts.",
            "values[{label,value}]",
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
