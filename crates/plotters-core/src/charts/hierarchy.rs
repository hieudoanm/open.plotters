use crate::model::ChartSpec;
use crate::render::{begin, finish, require_values, validate_size};
use crate::svg::{color_or_default, fmt_num};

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

fn sector_path(cx: f64, cy: f64, inner: f64, outer: f64, start: f64, end: f64) -> String {
    let point = |radius: f64, angle: f64| {
        format!(
            "{} {}",
            crate::svg::coord(cx + radius * angle.cos()),
            crate::svg::coord(cy + radius * angle.sin())
        )
    };
    let large = if end - start > std::f64::consts::PI {
        1
    } else {
        0
    };
    format!(
        "M {} A {} {} 0 {} 1 {} L {} A {} {} 0 {} 0 {} Z",
        point(outer, start),
        crate::svg::coord(outer),
        crate::svg::coord(outer),
        large,
        point(outer, end),
        point(inner, end),
        crate::svg::coord(inner),
        crate::svg::coord(inner),
        large,
        point(inner, start),
    )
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
                    &sector_path(cx, cy, inner_r, outer_r, start, node_end),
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
