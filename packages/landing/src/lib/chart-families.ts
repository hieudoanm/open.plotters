/** Chart family grouping mirroring docs/02-features.md — a test asserts every
 * kind is covered so this cannot drift from the engine. */
export const CHART_FAMILIES: Record<string, string[]> = {
  XY: [
    'line',
    'area',
    'step_line',
    'stem',
    'connected_scatter',
    'scatter',
    'bubble',
    'hexbin',
  ],
  'Categorical & radial': [
    'bar',
    'column',
    'lollipop',
    'dot_plot',
    'pareto',
    'pie',
    'donut',
    'polar_area',
    'radial_bar',
    'radial_column',
    'waffle',
    'packed_bubble',
    'word_cloud',
    'venn',
  ],
  'Grouped & stacked': [
    'grouped_column',
    'stacked_column',
    'percent_column',
    'grouped_bar',
    'stacked_bar',
    'percent_bar',
    'streamgraph',
    'stacked_area',
    'percent_area',
    'range_area',
    'small_multiples',
    'population_pyramid',
    'bullet',
    'bump',
    'difference_area',
    'bar_in_bar',
    'range_column',
    'range_bar',
  ],
  Distributions: [
    'histogram',
    'boxplot',
    'violin',
    'strip_plot',
    'beeswarm',
    'density',
    'ridgeline',
    'ecdf',
    'qq_plot',
    'raincloud',
  ],
  'Matrix & multivariate': [
    'radar',
    'heatmap',
    'matrix_bubble',
    'dumbbell',
    'slope',
    'parallel_coordinates',
    'horizon',
    'splom',
    'chord',
  ],
  'Flow & hierarchy': [
    'waterfall',
    'funnel',
    'gauge',
    'treemap',
    'sunburst',
    'icicle',
    'tree',
    'marimekko',
    'sankey',
    'arc',
    'network',
  ],
  'Timeline & financial': ['gantt', 'candlestick'],
  Assembly: [
    'hemicycle',
    'opposing_benches',
    'horseshoe',
    'seat_grid',
    'seat_waffle',
  ],
  Sport: ['football'],
};

const KIND_TO_FAMILY = new Map<string, string>(
  Object.entries(CHART_FAMILIES).flatMap(([family, kinds]) =>
    kinds.map((kind) => [kind, family] as const)
  )
);

export const chartFamily = (kind: string): string =>
  KIND_TO_FAMILY.get(kind) ?? 'Other';
