use crate::model::ChartSpec;
use crate::render::{begin, finish, require_values, validate_size};
use crate::svg::{color_or_default, coord, fmt_num};

#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy)]
struct Tile {
    index: usize,
    rect: Rect,
}

fn split_tiles(items: &[(usize, f64)], rect: Rect, out: &mut Vec<Tile>) {
    if items.is_empty() || rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    if items.len() == 1 {
        out.push(Tile {
            index: items[0].0,
            rect,
        });
        return;
    }
    let total: f64 = items.iter().map(|(_, value)| value).sum();
    let mut running = 0.0;
    let mut split = 1;
    for (index, (_, value)) in items.iter().enumerate().take(items.len() - 1) {
        running += value;
        split = index + 1;
        if running >= total / 2.0 {
            break;
        }
    }
    let first_total: f64 = items[..split].iter().map(|(_, value)| value).sum();
    if total <= 0.0 || first_total <= 0.0 || first_total >= total {
        out.push(Tile {
            index: items[0].0,
            rect,
        });
        return;
    }
    let ratio = first_total / total;
    if rect.width >= rect.height {
        let first_width = rect.width * ratio;
        split_tiles(
            &items[..split],
            Rect {
                x: rect.x,
                y: rect.y,
                width: first_width,
                height: rect.height,
            },
            out,
        );
        split_tiles(
            &items[split..],
            Rect {
                x: rect.x + first_width,
                y: rect.y,
                width: rect.width - first_width,
                height: rect.height,
            },
            out,
        );
    } else {
        let first_height = rect.height * ratio;
        split_tiles(
            &items[..split],
            Rect {
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: first_height,
            },
            out,
        );
        split_tiles(
            &items[split..],
            Rect {
                x: rect.x,
                y: rect.y + first_height,
                width: rect.width,
                height: rect.height - first_height,
            },
            out,
        );
    }
}

pub fn treemap(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "treemap")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("treemap charts do not support negative values".into());
    }
    let items: Vec<(usize, f64)> = spec
        .values
        .iter()
        .enumerate()
        .filter(|(_, value)| value.value > 0.0)
        .map(|(index, value)| (index, value.value))
        .collect();
    if items.is_empty() {
        return Err("treemap charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 24.0 };
    let rect = Rect {
        x: 22.0,
        y: top,
        width: spec.width as f64 - 44.0,
        height: spec.height as f64 - top - 24.0,
    };
    let mut tiles = Vec::new();
    split_tiles(&items, rect, &mut tiles);
    for tile in tiles {
        let value = &spec.values[tile.index];
        let color = color_or_default(value.color.as_deref(), tile.index, &spec.palette)?;
        let gap = 1.0;
        let x = tile.rect.x + gap;
        let y = tile.rect.y + gap;
        let width = (tile.rect.width - gap * 2.0).max(0.0);
        let height = (tile.rect.height - gap * 2.0).max(0.0);
        svg.stroked_rect(x, y, width, height, &color, &theme.background);
        if width >= 56.0 && height >= 34.0 {
            svg.bold_text(x + 8.0, y + 17.0, &value.label, 11.5, "#ffffff", "start");
            svg.text(
                x + 8.0,
                y + 33.0,
                &fmt_num(value.value),
                10.5,
                "#ffffff",
                "start",
            );
        }
    }
    Ok(finish(spec, svg))
}

pub fn waffle(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "waffle")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("waffle charts do not support negative values".into());
    }
    let total: f64 = spec.values.iter().map(|value| value.value).sum();
    if total <= 0.0 {
        return Err("waffle charts require a positive total".into());
    }
    const CELLS: usize = 100;
    let mut exact: Vec<f64> = spec
        .values
        .iter()
        .map(|value| value.value / total * CELLS as f64)
        .collect();
    let mut counts: Vec<usize> = exact.iter().map(|cells| cells.floor() as usize).collect();
    let mut assigned: usize = counts.iter().sum();
    while assigned < CELLS {
        let mut best = 0;
        let mut best_fraction = -1.0;
        for (index, cells) in exact.iter().enumerate() {
            let fraction = cells - counts[index] as f64;
            if fraction > best_fraction {
                best_fraction = fraction;
                best = index;
            }
        }
        counts[best] += 1;
        assigned += 1;
        exact[best] = 0.0;
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 24.0 };
    let bottom_reserve = if spec.show_legend { 56.0 } else { 24.0 };
    let available_w = spec.width as f64 - 44.0;
    let available_h = spec.height as f64 - top - bottom_reserve;
    let side = available_w.min(available_h);
    let origin_x = (spec.width as f64 - side) / 2.0;
    let origin_y = top + (available_h - side).max(0.0) / 2.0;
    let cell = side / 10.0;
    let gap = cell * 0.12;
    let mut category = 0usize;
    let mut remaining = counts.first().copied().unwrap_or(0);
    for cell_index in 0..CELLS {
        while remaining == 0 && category + 1 < counts.len() {
            category += 1;
            remaining = counts[category];
        }
        let row = cell_index / 10;
        let column = cell_index % 10;
        let value = &spec.values[category];
        let color = color_or_default(value.color.as_deref(), category, &spec.palette)?;
        svg.rect(
            origin_x + column as f64 * cell + gap / 2.0,
            origin_y + row as f64 * cell + gap / 2.0,
            cell - gap,
            cell - gap,
            &color,
            2.0,
        );
        remaining = remaining.saturating_sub(1);
    }
    if spec.show_legend {
        let entries: Vec<(String, String)> = spec
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                color_or_default(value.color.as_deref(), index, &spec.palette)
                    .map(|color| (value.label.clone(), color))
            })
            .collect::<Result<_, _>>()?;
        crate::render::draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

#[derive(Debug)]
struct TreeNode {
    name: String,
    value: f64,
    children: Vec<TreeNode>,
}

fn insert_path(nodes: &mut Vec<TreeNode>, segments: &[&str], value: f64) {
    if segments.is_empty() {
        return;
    }
    let index = match nodes.iter().position(|node| node.name == segments[0]) {
        Some(index) => index,
        None => {
            nodes.push(TreeNode {
                name: segments[0].to_string(),
                value: 0.0,
                children: Vec::new(),
            });
            nodes.len() - 1
        }
    };
    if segments.len() == 1 {
        nodes[index].value += value;
    } else {
        insert_path(&mut nodes[index].children, &segments[1..], value);
    }
}

fn fill_totals(node: &mut TreeNode) -> f64 {
    if node.children.is_empty() {
        return node.value;
    }
    let mut total = node.value;
    for child in &mut node.children {
        total += fill_totals(child);
    }
    node.value = total;
    total
}

fn build_tree(spec: &ChartSpec, what: &str) -> Result<(Vec<TreeNode>, usize), String> {
    validate_size(spec)?;
    require_values(spec, what)?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err(format!("{what} charts do not support negative values"));
    }
    let mut roots = Vec::new();
    let mut max_depth = 0usize;
    for item in &spec.values {
        let segments: Vec<&str> = item
            .label
            .split('/')
            .map(str::trim)
            .filter(|segment| !segment.is_empty())
            .collect();
        if segments.is_empty() {
            return Err(format!("{what} labels must not be empty"));
        }
        max_depth = max_depth.max(segments.len());
        insert_path(&mut roots, &segments, item.value);
    }
    for root in &mut roots {
        fill_totals(root);
    }
    if roots.iter().map(|node| node.value).sum::<f64>() <= 0.0 {
        return Err(format!("{what} charts require a positive total"));
    }
    Ok((roots, max_depth))
}

fn branch_color(spec: &ChartSpec, branch: usize, depth: usize) -> Result<String, String> {
    let base = crate::svg::palette_color(&spec.palette, branch)
        .unwrap_or_else(|_| crate::svg::color_at(branch).to_string());
    let alphas = ["ff", "d9", "b3", "8c"];
    let alpha = alphas[(depth - 1).min(alphas.len() - 1)];
    Ok(crate::svg::alpha_color(&base, alpha))
}

struct SunburstRenderer<'a> {
    spec: &'a ChartSpec,
    svg: crate::svg::Svg,
    theme: crate::svg::Theme,
    cx: f64,
    cy: f64,
    max_depth: usize,
    ring: f64,
}

impl SunburstRenderer<'_> {
    fn ring(
        &mut self,
        nodes: &[TreeNode],
        branch: usize,
        depth: usize,
        inner_r: f64,
        mut start: f64,
        end: f64,
    ) -> Result<(), String> {
        let (cx, cy, max_depth, ring) = (self.cx, self.cy, self.max_depth, self.ring);
        let total: f64 = nodes.iter().map(|node| node.value).sum();
        if total <= 0.0 {
            return Ok(());
        }
        let outer_r = inner_r + ring;
        for node in nodes {
            let span = (end - start) * node.value / total;
            let node_end = start + span;
            if span > 0.001 && node.value > 0.0 {
                let color = branch_color(self.spec, branch, depth)?;
                self.svg.path(
                    &crate::svg::sector_path(cx, cy, inner_r, outer_r, start, node_end),
                    &color,
                    Some((&self.theme.background.clone(), 1.0)),
                );
                if span > 0.4 {
                    let mid = (start + node_end) / 2.0;
                    let radius = inner_r + ring / 2.0;
                    let x = cx + radius * mid.cos();
                    let y = cy + radius * mid.sin();
                    if ring > 20.0 {
                        self.svg.text(
                            x,
                            y + 3.5,
                            &node.name,
                            9.5,
                            &self.theme.foreground.clone(),
                            "middle",
                        );
                    }
                }
                if !node.children.is_empty() && depth < max_depth {
                    self.ring(&node.children, branch, depth + 1, outer_r, start, node_end)?;
                }
            }
            start = node_end;
        }
        Ok(())
    }
}

pub fn sunburst(spec: &ChartSpec) -> Result<String, String> {
    let (roots, max_depth) = build_tree(spec, "sunburst")?;
    let (mut svg, theme) = begin(spec);
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 12.0 } else { 0.0 };
    let radius = (spec.width.min(spec.height) as f64) / 2.0 - 34.0;
    let root_inner = radius * 0.22;
    let ring = (radius - root_inner) / max_depth as f64;
    svg.circle(cx, cy, root_inner, &theme.grid);
    let total: f64 = roots.iter().map(|node| node.value).sum();
    let mut renderer = SunburstRenderer {
        spec,
        svg,
        theme,
        cx,
        cy,
        max_depth,
        ring,
    };
    let mut angle = -std::f64::consts::FRAC_PI_2;
    for (branch, root) in roots.iter().enumerate() {
        let span = std::f64::consts::TAU * root.value / total;
        let end = angle + span;
        renderer.ring(
            std::slice::from_ref(root),
            branch,
            1,
            root_inner,
            angle,
            end,
        )?;
        angle = end;
    }
    Ok(finish(spec, renderer.svg))
}

struct IcicleRenderer<'a> {
    spec: &'a ChartSpec,
    svg: crate::svg::Svg,
    theme: crate::svg::Theme,
    max_depth: usize,
    row_height: f64,
}

impl IcicleRenderer<'_> {
    fn rows(
        &mut self,
        nodes: &[TreeNode],
        branch: usize,
        depth: usize,
        x: f64,
        width: f64,
        row_top: f64,
    ) -> Result<(), String> {
        let (max_depth, row_height) = (self.max_depth, self.row_height);
        let total: f64 = nodes.iter().map(|node| node.value).sum();
        if total <= 0.0 {
            return Ok(());
        }
        let mut cursor = x;
        for node in nodes {
            let node_width = width * node.value / total;
            if node_width > 0.5 && node.value > 0.0 {
                let color = branch_color(self.spec, branch, depth)?;
                self.svg.stroked_rect(
                    cursor,
                    row_top,
                    node_width - 1.0,
                    row_height - 1.5,
                    &color,
                    &self.theme.background.clone(),
                );
                if node_width > 34.0 {
                    self.svg.text(
                        cursor + 5.0,
                        row_top + row_height / 2.0 + 3.5,
                        &node.name,
                        9.5,
                        &self.theme.foreground.clone(),
                        "start",
                    );
                }
                if !node.children.is_empty() && depth < max_depth {
                    self.rows(
                        &node.children,
                        branch,
                        depth + 1,
                        cursor,
                        node_width,
                        row_top + row_height,
                    )?;
                }
            }
            cursor += node_width;
        }
        Ok(())
    }
}

pub fn icicle(spec: &ChartSpec) -> Result<String, String> {
    let (roots, max_depth) = build_tree(spec, "icicle")?;
    let (svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 24.0 };
    let x = 22.0;
    let width = spec.width as f64 - 44.0;
    let height = spec.height as f64 - top - 24.0;
    let row_height = height / max_depth as f64;
    let total: f64 = roots.iter().map(|node| node.value).sum();
    let mut renderer = IcicleRenderer {
        spec,
        svg,
        theme,
        max_depth,
        row_height,
    };
    let mut cursor = x;
    for (branch, root) in roots.iter().enumerate() {
        let root_width = width * root.value / total;
        renderer.rows(
            std::slice::from_ref(root),
            branch,
            1,
            cursor,
            root_width,
            top,
        )?;
        cursor += root_width;
    }
    Ok(finish(spec, renderer.svg))
}

pub fn packed_bubble(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    require_values(spec, "packed bubble")?;
    if spec.values.iter().any(|value| value.value < 0.0) {
        return Err("packed bubble charts do not support negative values".into());
    }
    let total: f64 = spec.values.iter().map(|value| value.value).sum();
    if total <= 0.0 {
        return Err("packed bubble charts require a positive total".into());
    }
    let mut order: Vec<usize> = (0..spec.values.len()).collect();
    order.sort_by(|a, b| spec.values[*b].value.total_cmp(&spec.values[*a].value));
    let unit = 1.0 / total.sqrt();
    let radius_of = |value: f64| (value / std::f64::consts::PI).sqrt() * unit;
    let mut placed: Vec<(f64, f64, f64)> = Vec::with_capacity(order.len());
    let mut positions: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, 0.0); order.len()];
    for (placement, index) in order.iter().enumerate() {
        let radius = radius_of(spec.values[*index].value.max(0.0));
        if radius <= 0.0 {
            continue;
        }
        if placement == 0 {
            positions[*index] = (0.0, 0.0, radius);
            placed.push((0.0, 0.0, radius));
            continue;
        }
        let mut best = (radius * 2.0, 0.0_f64, radius);
        let mut best_score = f64::MAX;
        let golden = std::f64::consts::TAU / 2.618033988749895_f64;
        for step in 0..720 {
            let angle = step as f64 * golden;
            let distance = radius * 1.6 + step as f64 * radius * 0.02;
            let x = distance * angle.cos();
            let y = distance * angle.sin();
            let overlaps = placed.iter().any(|(px, py, pr)| {
                let dx = x - px;
                let dy = y - py;
                (dx * dx + dy * dy).sqrt() < radius + pr + unit * 0.06
            });
            if overlaps {
                continue;
            }
            let score = (x * x + y * y).sqrt();
            if score < best_score {
                best_score = score;
                best = (x, y, radius);
                if step > 40 {
                    break;
                }
            }
        }
        positions[*index] = best;
        placed.push(best);
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (x, y, radius) in positions.iter().copied().filter(|(_, _, r)| *r > 0.0) {
        min_x = min_x.min(x - radius);
        max_x = max_x.max(x + radius);
        min_y = min_y.min(y - radius);
        max_y = max_y.max(y + radius);
    }
    if !(min_x.is_finite() && max_x > min_x && max_y > min_y) {
        return Err("packed bubble charts require at least one positive value".into());
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 24.0 };
    let legend_w = if spec.show_legend { 150.0 } else { 0.0 };
    let avail_w = spec.width as f64 - 44.0 - legend_w;
    let avail_h = spec.height as f64 - top - 24.0;
    let scale_factor = (avail_w / (max_x - min_x)).min(avail_h / (max_y - min_y));
    let offset_x = 22.0 + (avail_w - (max_x - min_x) * scale_factor) / 2.0 - min_x * scale_factor;
    let offset_y = top + (avail_h - (max_y - min_y) * scale_factor) / 2.0 - min_y * scale_factor;
    for (index, value) in spec.values.iter().enumerate() {
        let (x, y, radius) = positions[index];
        if radius <= 0.0 {
            continue;
        }
        let cx = offset_x + x * scale_factor;
        let cy = offset_y + y * scale_factor;
        let r = radius * scale_factor;
        let color = color_or_default(value.color.as_deref(), index, &spec.palette)?;
        svg.stroked_circle(
            cx,
            cy,
            r.max(2.0),
            &crate::svg::alpha_color(&color, "cc"),
            &color,
            1.2,
        );
        if r > 16.0 {
            svg.text(cx, cy + 3.5, &value.label, 9.5, &theme.foreground, "middle");
        }
    }
    if spec.show_legend {
        let entries: Vec<(String, String)> = spec
            .values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                color_or_default(value.color.as_deref(), index, &spec.palette)
                    .map(|color| (value.label.clone(), color))
            })
            .collect::<Result<_, _>>()?;
        crate::render::draw_legend(&mut svg, &theme, spec.width, spec.height, &entries);
    }
    Ok(finish(spec, svg))
}

pub fn tree(spec: &ChartSpec) -> Result<String, String> {
    let (roots, max_depth) = build_tree(spec, "tree")?;
    struct Node {
        name: String,
        x: f64,
        depth: usize,
    }
    fn layout(
        node: &TreeNode,
        depth: usize,
        leaf_cursor: &mut f64,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<(usize, usize)>,
    ) -> usize {
        let my_index = nodes.len();
        nodes.push(Node {
            name: node.name.clone(),
            x: 0.0,
            depth,
        });
        let mut child_indices = Vec::new();
        for child in &node.children {
            child_indices.push(layout(child, depth + 1, leaf_cursor, nodes, edges));
        }
        let x = if child_indices.is_empty() {
            let x = *leaf_cursor;
            *leaf_cursor += 1.0;
            x
        } else {
            child_indices
                .iter()
                .map(|index| nodes[*index].x)
                .sum::<f64>()
                / child_indices.len() as f64
        };
        nodes[my_index].x = x;
        for child in child_indices {
            edges.push((my_index, child));
        }
        my_index
    }
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut leaf_cursor = 0.0;
    for root in &roots {
        layout(root, 1, &mut leaf_cursor, &mut nodes, &mut edges);
    }
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 56.0 } else { 30.0 };
    let width = spec.width as f64 - 56.0;
    let height = spec.height as f64 - top - 34.0;
    let leaf_span = (leaf_cursor - 1.0).max(1.0);
    let x_at = |x: f64| 28.0 + width * x / leaf_span;
    let y_at = |depth: usize| top + height * (depth - 1) as f64 / (max_depth - 1).max(1) as f64;
    for (parent, child) in &edges {
        let x1 = x_at(nodes[*parent].x);
        let y1 = y_at(nodes[*parent].depth);
        let x2 = x_at(nodes[*child].x);
        let y2 = y_at(nodes[*child].depth);
        let mid_y = (y1 + y2) / 2.0;
        svg.path(
            &format!(
                "M {} {} C {} {} {} {} {} {}",
                coord(x1),
                coord(y1 + 6.0),
                coord(x1),
                coord(mid_y),
                coord(x2),
                coord(mid_y),
                coord(x2),
                coord(y2 - 6.0)
            ),
            "none",
            Some((&theme.grid, 1.4)),
        );
    }
    for node in &nodes {
        let x = x_at(node.x);
        let y = y_at(node.depth);
        let color = crate::svg::palette_color(&spec.palette, node.depth - 1)
            .unwrap_or_else(|_| crate::svg::color_at(node.depth - 1).to_string());
        svg.stroked_circle(x, y, 5.0, &color, &theme.background, 1.4);
        svg.text(x, y + 18.0, &node.name, 9.5, &theme.muted, "middle");
    }
    Ok(finish(spec, svg))
}

pub fn word_cloud(spec: &ChartSpec) -> Result<String, String> {
    crate::render::validate_size(spec)?;
    crate::render::require_values(spec, "word cloud")?;
    for entry in &spec.values {
        if !entry.value.is_finite() || entry.value <= 0.0 {
            return Err("word cloud values must be positive finite numbers".into());
        }
    }
    let (mut svg, theme) = begin(spec);
    let mut entries: Vec<&crate::model::CategoryValue> = spec.values.iter().collect();
    entries.sort_by(|a, b| b.value.total_cmp(&a.value));
    let max = entries[0].value;
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + 6.0;
    let bounds_x = spec.width as f64 - 20.0;
    let bounds_y = spec.height as f64 - 40.0;
    let mut placed: Vec<(f64, f64, f64, f64)> = Vec::new(); // x, y, w, h rectangles centered
    for (index, entry) in entries.iter().enumerate() {
        let size = 12.0 + 36.0 * (entry.value / max).sqrt();
        let width = entry.label.chars().count() as f64 * size * 0.58;
        let height = size;
        let color = crate::svg::color_or_default(entry.color.as_deref(), index, &spec.palette)?;
        // deterministic archimedean spiral search
        let mut chosen: Option<(f64, f64)> = None;
        let mut theta = 0.0_f64;
        let mut radius = 0.0_f64;
        for _ in 0..900 {
            let x = cx + radius * theta.cos();
            let y = cy + radius * theta.sin() * 0.72;
            let fits = (x - width / 2.0) >= cx - bounds_x / 2.0
                && (x + width / 2.0) <= cx + bounds_x / 2.0
                && (y - height / 2.0) >= cy - bounds_y / 2.0
                && (y + height / 2.0) <= cy + bounds_y / 2.0;
            let collides = placed.iter().any(|(px, py, pw, ph)| {
                (x - px).abs() < (width + pw) / 2.0 + 3.0
                    && (y - py).abs() < (height + ph) / 2.0 + 1.5
            });
            if fits && !collides {
                chosen = Some((x, y));
                break;
            }
            theta += 0.35;
            radius = 4.0 * theta;
        }
        let Some((x, y)) = chosen else {
            continue;
        };
        placed.push((x, y, width, height));
        let weight_size = size;
        svg.bold_text(
            x,
            y + size * 0.34,
            &entry.label,
            weight_size,
            &color,
            "middle",
        );
    }
    let _ = theme;
    Ok(finish(spec, svg))
}

pub fn venn(spec: &ChartSpec) -> Result<String, String> {
    crate::render::validate_size(spec)?;
    crate::render::require_values(spec, "venn")?;
    // labels encode membership: "A", "B", "A&B" — 2 or 3 distinct sets
    let mut sets: Vec<String> = Vec::new();
    let mut regions: Vec<(Vec<usize>, f64)> = Vec::new();
    for entry in &spec.values {
        if !entry.value.is_finite() || entry.value < 0.0 {
            return Err("venn values must be non-negative finite numbers".into());
        }
        let mut members: Vec<usize> = Vec::new();
        for part in entry.label.split('&') {
            let name = part.trim();
            if name.is_empty() {
                return Err("venn labels must name sets joined with '&'".into());
            }
            let index = match sets.iter().position(|set| set == name) {
                Some(index) => index,
                None => {
                    sets.push(name.to_string());
                    sets.len() - 1
                }
            };
            if members.contains(&index) {
                return Err("venn labels must not repeat a set".into());
            }
            members.push(index);
        }
        members.sort_unstable();
        regions.push((members, entry.value));
    }
    if !(2..=3).contains(&sets.len()) {
        return Err("venn charts require two or three distinct sets".into());
    }
    let (mut svg, theme) = begin(spec);
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + 8.0;
    let radius = (spec.width as f64).min(spec.height as f64) / 4.6;
    let centers: Vec<(f64, f64)> = if sets.len() == 2 {
        vec![(cx - radius * 0.62, cy), (cx + radius * 0.62, cy)]
    } else {
        vec![
            (cx - radius * 0.58, cy - radius * 0.34),
            (cx + radius * 0.58, cy - radius * 0.34),
            (cx, cy + radius * 0.62),
        ]
    };
    for (index, (x, y)) in centers.iter().enumerate() {
        let color = crate::svg::color_at(index);
        svg.stroked_circle(
            *x,
            *y,
            radius,
            &crate::svg::alpha_color(color, "3c"),
            color,
            1.5,
        );
    }
    // region label positions: exclusive regions sit at circle centers pushed outward,
    // pairwise overlaps at midpoint of the two centers, triple overlap at centroid
    let mut totals = vec![0.0_f64; sets.len()];
    for (members, value) in &regions {
        for member in members {
            totals[*member] += value;
        }
    }
    for (index, name) in sets.iter().enumerate() {
        let (x, y) = centers[index];
        let outward = if sets.len() == 2 {
            if index == 0 { -1.0 } else { 1.0 }
        } else {
            (x - cx).signum()
        };
        svg.bold_text(
            x + outward * radius * 0.9,
            y - radius * 0.52,
            name,
            13.0,
            crate::svg::color_at(index),
            "middle",
        );
        let _ = totals;
    }
    for (members, value) in &regions {
        if *value <= 0.0 {
            continue;
        }
        let (x, y) = if members.len() == sets.len() {
            let sum_x: f64 = members.iter().map(|m| centers[*m].0).sum();
            let sum_y: f64 = members.iter().map(|m| centers[*m].1).sum();
            (sum_x / members.len() as f64, sum_y / members.len() as f64)
        } else if members.len() == 1 {
            let (x, y) = centers[members[0]];
            let push = if sets.len() == 2 {
                if members[0] == 0 { -1.0 } else { 1.0 }
            } else {
                0.0
            };
            let vertical = if sets.len() == 3 {
                if members[0] == 2 { 0.7 } else { -0.5 }
            } else {
                0.0
            };
            (x + push * radius * 0.35, y + vertical * radius * 0.45)
        } else {
            // pairwise overlap: shift toward the pair centroid
            let sum_x: f64 = members.iter().map(|m| centers[*m].0).sum();
            let sum_y: f64 = members.iter().map(|m| centers[*m].1).sum();
            let pair_x = sum_x / members.len() as f64;
            let pair_y = sum_y / members.len() as f64;
            if sets.len() == 3 {
                let others: Vec<usize> = (0..sets.len()).filter(|m| !members.contains(m)).collect();
                let away = centers[others[0]];
                (
                    pair_x + (pair_x - away.0) * 0.18,
                    pair_y + (pair_y - away.1) * 0.18,
                )
            } else {
                (pair_x, pair_y)
            }
        };
        svg.text(
            x,
            y + 4.0,
            &crate::svg::fmt_num(*value),
            12.0,
            &theme.foreground,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}

// ---- circle packing ---------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn pack_children(
    svg: &mut crate::svg::Svg,
    spec: &ChartSpec,
    node: &TreeNode,
    cx: f64,
    cy: f64,
    radius: f64,
    branch: usize,
    depth: usize,
) -> Result<(), String> {
    if node.children.is_empty() || radius < 6.0 {
        return Ok(());
    }
    let total: f64 = node.children.iter().map(|child| child.value).sum();
    if total <= 0.0 {
        return Ok(());
    }
    let count = node.children.len();
    // Child radii proportional to sqrt(value), scaled to fit inside the parent.
    let weights: Vec<f64> = node
        .children
        .iter()
        .map(|child| (child.value / total).sqrt())
        .collect();
    let weight_sum: f64 = weights.iter().sum();
    let ring_radius = radius * 0.45;
    let max_child = if count == 1 {
        radius * 0.8
    } else {
        // Bound child size so circles fit along the inner ring without
        // overlapping the parent rim.
        ((radius - ring_radius) * 0.9).min(ring_radius * std::f64::consts::PI / count as f64) * 0.9
    };
    // Uniformly scale child radii so adjacent circles on the ring do not
    // overlap: the sum of diameters must fit inside the ring circumference.
    let raw: Vec<f64> = weights
        .iter()
        .map(|weight| {
            (weight / weight_sum * count as f64 * max_child).clamp(max_child * 0.45, max_child)
        })
        .collect();
    let diameter_sum: f64 = raw.iter().sum::<f64>() * 2.0;
    let circumference = 2.0 * std::f64::consts::PI * ring_radius;
    let fit = if count > 1 && diameter_sum > circumference * 0.92 {
        circumference * 0.92 / diameter_sum
    } else {
        1.0
    };
    for (index, child) in node.children.iter().enumerate() {
        let child_radius = raw[index] * fit;
        let (child_cx, child_cy) = if count == 1 {
            (cx, cy)
        } else {
            let angle = index as f64 / count as f64 * 360.0 - 90.0;
            let ring = (radius - child_radius).min(ring_radius);
            crate::svg::polar(cx, cy, ring.max(0.0), angle)
        };
        let color = branch_color(spec, branch, depth)?;
        svg.stroked_circle(
            child_cx,
            child_cy,
            child_radius,
            &crate::svg::alpha_color(&color, "99"),
            &color,
            1.2,
        );
        if child_radius > 16.0 {
            svg.text(
                child_cx,
                child_cy + 3.5,
                &child.name,
                (child_radius * 0.34).clamp(7.0, 11.0),
                "#ffffff",
                "middle",
            );
        }
        pack_children(
            svg,
            spec,
            child,
            child_cx,
            child_cy,
            child_radius * 0.86,
            branch,
            depth + 1,
        )?;
    }
    Ok(())
}

pub fn circle_packing(spec: &ChartSpec) -> Result<String, String> {
    let (roots, _) = build_tree(spec, "circle packing")?;
    let (mut svg, theme) = begin(spec);
    let _ = theme;
    let total: f64 = roots.iter().map(|node| node.value).sum();
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 12.0 } else { 0.0 };
    let bounds = (spec.width.min(spec.height) as f64 * 0.42).max(50.0);
    if roots.len() == 1 {
        let root = &roots[0];
        let color = crate::svg::palette_color(&spec.palette, 0)?;
        svg.stroked_circle(
            cx,
            cy,
            bounds,
            &crate::svg::alpha_color(&color, "33"),
            &color,
            1.6,
        );
        pack_children(&mut svg, spec, root, cx, cy, bounds * 0.92, 0, 1)?;
    } else {
        // Multiple roots — one circle per root packed horizontally.
        let weights: Vec<f64> = roots
            .iter()
            .map(|node| (node.value / total).sqrt())
            .collect();
        let weight_sum: f64 = weights.iter().sum();
        let count = roots.len();
        for (index, root) in roots.iter().enumerate() {
            let share = weights[index] / weight_sum;
            let radius = (share * count as f64 * bounds * 0.34).max(bounds * 0.16);
            let angle = index as f64 / count as f64 * 360.0 - 90.0;
            let (rcx, rcy) = if count == 1 {
                (cx, cy)
            } else {
                crate::svg::polar(cx, cy, bounds * 0.4, angle)
            };
            let color = crate::svg::palette_color(&spec.palette, index)?;
            svg.stroked_circle(
                rcx,
                rcy,
                radius,
                &crate::svg::alpha_color(&color, "33"),
                &color,
                1.4,
            );
            svg.text(
                rcx,
                rcy - radius - 6.0,
                &root.name,
                10.5,
                &theme.muted,
                "middle",
            );
            pack_children(&mut svg, spec, root, rcx, rcy, radius * 0.9, index, 1)?;
        }
    }
    Ok(finish(spec, svg))
}

// ---- radial tree ------------------------------------------------------------

fn count_leaves(node: &TreeNode) -> usize {
    if node.children.is_empty() {
        1
    } else {
        node.children.iter().map(count_leaves).sum()
    }
}

pub fn radial_tree(spec: &ChartSpec) -> Result<String, String> {
    let (roots, max_depth) = build_tree(spec, "radial tree")?;
    let (mut svg, theme) = begin(spec);
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + if spec.title.is_some() { 10.0 } else { 0.0 };
    let max_radius = (spec.width.min(spec.height) as f64 * 0.38).max(50.0);
    let depth_step = max_radius / max_depth.max(1) as f64;
    // Assign angular slots to leaves, then center parents over their children.
    let leaf_total: usize = roots.iter().map(count_leaves).sum();
    let mut slot = 0usize;
    // Links need parent angle too — record post-pass. Simpler: second walk storing node positions by identity.
    struct Frame<'a> {
        node: &'a TreeNode,
        depth: usize,
        branch: usize,
    }
    let mut node_positions: Vec<(*const TreeNode, f64, f64, usize)> = Vec::new();
    fn walk2<'a>(
        frame: Frame<'a>,
        slot: &mut usize,
        leaf_total: usize,
        depth_step: f64,
        positions: &mut Vec<(*const TreeNode, f64, f64, usize)>,
    ) -> f64 {
        let radius = depth_step * frame.depth as f64;
        let angle = if frame.node.children.is_empty() {
            let a = *slot as f64 / leaf_total.max(1) as f64 * 360.0 - 90.0;
            *slot += 1;
            a
        } else {
            let mut sum = 0.0;
            let mut count = 0usize;
            for child in &frame.node.children {
                sum += walk2(
                    Frame {
                        node: child,
                        depth: frame.depth + 1,
                        branch: frame.branch,
                    },
                    slot,
                    leaf_total,
                    depth_step,
                    positions,
                );
                count += 1;
            }
            sum / count.max(1) as f64
        };
        positions.push((frame.node as *const TreeNode, angle, radius, frame.branch));
        angle
    }
    let mut root_entries: Vec<(*const TreeNode, f64, f64)> = Vec::new();
    for (branch, root) in roots.iter().enumerate() {
        let angle = walk2(
            Frame {
                node: root,
                depth: 1,
                branch,
            },
            &mut slot,
            leaf_total,
            depth_step,
            &mut node_positions,
        );
        root_entries.push((root as *const TreeNode, angle, depth_step));
    }
    let lookup = |ptr: *const TreeNode| -> Option<(f64, f64, usize)> {
        node_positions
            .iter()
            .find(|(p, _, _, _)| *p == ptr)
            .map(|(_, a, r, b)| (*a, *r, *b))
    };
    // Draw links parent→child with curved connectors.
    fn draw_links(
        svg: &mut crate::svg::Svg,
        node: &TreeNode,
        cx: f64,
        cy: f64,
        lookup: &dyn Fn(*const TreeNode) -> Option<(f64, f64, usize)>,
        color: &str,
    ) {
        if let Some((parent_angle, parent_radius, _)) = lookup(node as *const TreeNode) {
            let (px, py) = crate::svg::polar(cx, cy, parent_radius, parent_angle);
            for child in &node.children {
                if let Some((child_angle, child_radius, _)) = lookup(child as *const TreeNode) {
                    let (cx2, cy2) = crate::svg::polar(cx, cy, child_radius, child_angle);
                    let mid_radius = (parent_radius + child_radius) / 2.0;
                    let (m1x, m1y) = crate::svg::polar(cx, cy, mid_radius, parent_angle);
                    let (m2x, m2y) = crate::svg::polar(cx, cy, mid_radius, child_angle);
                    svg.path(
                        &format!(
                            "M {} {} C {} {} {} {} {} {}",
                            coord(px),
                            coord(py),
                            coord(m1x),
                            coord(m1y),
                            coord(m2x),
                            coord(m2y),
                            coord(cx2),
                            coord(cy2)
                        ),
                        "none",
                        Some((color, 1.3)),
                    );
                    draw_links(svg, child, cx, cy, lookup, color);
                }
            }
        }
    }
    for (branch, root) in roots.iter().enumerate() {
        let color = crate::svg::palette_color(&spec.palette, branch)?;
        draw_links(&mut svg, root, cx, cy, &lookup, &color);
    }
    // Nodes on top.
    fn draw_nodes(
        svg: &mut crate::svg::Svg,
        node: &TreeNode,
        cx: f64,
        cy: f64,
        lookup: &dyn Fn(*const TreeNode) -> Option<(f64, f64, usize)>,
        color: &str,
        theme: &crate::svg::Theme,
    ) {
        if let Some((angle, radius, _)) = lookup(node as *const TreeNode) {
            let (x, y) = crate::svg::polar(cx, cy, radius, angle);
            svg.stroked_circle(x, y, 3.6, color, "#ffffff", 1.2);
            if node.children.is_empty() {
                let anchor = if angle > -80.0 && angle < 100.0 {
                    "start"
                } else {
                    "end"
                };
                let (lx, ly) = crate::svg::polar(cx, cy, radius + 12.0, angle);
                svg.text(lx, ly + 3.0, &node.name, 9.0, &theme.muted, anchor);
            }
            for child in &node.children {
                draw_nodes(svg, child, cx, cy, lookup, color, theme);
            }
        }
    }
    for (branch, root) in roots.iter().enumerate() {
        let color = crate::svg::palette_color(&spec.palette, branch)?;
        svg.stroked_circle(cx, cy, 4.6, &color, "#ffffff", 1.4);
        draw_nodes(&mut svg, root, cx, cy, &lookup, &color, &theme);
    }
    let _ = root_entries;
    Ok(finish(spec, svg))
}
