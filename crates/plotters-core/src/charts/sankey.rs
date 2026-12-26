use crate::model::ChartSpec;
use crate::render::{begin, finish, validate_size};
use crate::svg::{alpha_color, coord, palette_color};

struct Node {
    name: String,
    depth: usize,
    inflow: f64,
    outflow: f64,
}

pub fn sankey(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.links.is_empty() {
        return Err("sankey charts require links[]".into());
    }
    for link in &spec.links {
        if link.source.trim().is_empty() || link.target.trim().is_empty() {
            return Err("sankey link source/target must not be empty".into());
        }
        if link.source == link.target {
            return Err("sankey links must not reference the same node twice".into());
        }
        if !link.value.is_finite() || link.value <= 0.0 {
            return Err("sankey link values must be positive finite numbers".into());
        }
    }
    let mut names: Vec<String> = Vec::new();
    for link in &spec.links {
        if !names.contains(&link.source) {
            names.push(link.source.clone());
        }
        if !names.contains(&link.target) {
            names.push(link.target.clone());
        }
    }
    let index_of = |name: &str| names.iter().position(|n| n == name).unwrap();
    let mut nodes: Vec<Node> = names
        .iter()
        .map(|name| Node {
            name: name.clone(),
            depth: 0,
            inflow: 0.0,
            outflow: 0.0,
        })
        .collect();
    let mut edges: Vec<(usize, usize, f64)> = Vec::new();
    for link in &spec.links {
        let source = index_of(&link.source);
        let target = index_of(&link.target);
        nodes[source].outflow += link.value;
        nodes[target].inflow += link.value;
        edges.push((source, target, link.value));
    }
    // longest-path layering with cycle detection (Kahn)
    let mut indegree: Vec<usize> = vec![0; nodes.len()];
    for (_, target, _) in &edges {
        indegree[*target] += 1;
    }
    let mut queue: Vec<usize> = (0..nodes.len()).filter(|i| indegree[*i] == 0).collect();
    queue.sort_unstable();
    let mut processed = 0usize;
    let mut depth: Vec<usize> = vec![0; nodes.len()];
    while let Some(node) = queue.first().copied() {
        queue.remove(0);
        processed += 1;
        for (source, target, _) in &edges {
            if *source == node {
                depth[*target] = depth[*target].max(depth[node] + 1);
                indegree[*target] -= 1;
                if indegree[*target] == 0 {
                    queue.push(*target);
                }
            }
        }
    }
    if processed < nodes.len() {
        return Err("sankey links must not contain cycles".into());
    }
    for (i, node) in nodes.iter_mut().enumerate() {
        node.depth = depth[i];
    }
    let max_depth = depth.iter().copied().max().unwrap_or(0);
    let columns = max_depth + 1;
    let node_value: Vec<f64> = nodes
        .iter()
        .map(|node| node.inflow.max(node.outflow))
        .collect();
    let (mut svg, theme) = begin(spec);
    let top = if spec.title.is_some() { 52.0 } else { 24.0 };
    let bottom = 24.0;
    let usable_h = spec.height as f64 - top - bottom;
    let gap = 14.0;
    let mut column_nodes: Vec<Vec<usize>> = vec![Vec::new(); columns];
    for (index, node) in nodes.iter().enumerate() {
        column_nodes[node.depth].push(index);
    }
    let pixel_per_unit = column_nodes
        .iter()
        .map(|column| {
            let total: f64 = column.iter().map(|i| node_value[*i]).sum();
            let gaps = gap * column.len().saturating_sub(1) as f64;
            if total <= 0.0 {
                f64::MAX
            } else {
                (usable_h - gaps) / total
            }
        })
        .fold(f64::MAX, f64::min);
    if !pixel_per_unit.is_finite() || pixel_per_unit <= 0.0 {
        return Err("sankey layout is degenerate".into());
    }
    let node_width = 14.0;
    let x_at = |depth: usize| {
        if columns == 1 {
            spec.width as f64 / 2.0
        } else {
            90.0 + (spec.width as f64 - 180.0 - node_width) * depth as f64 / (columns - 1) as f64
        }
    };
    // y positions per column, centered
    let mut node_y: Vec<f64> = vec![0.0; nodes.len()];
    let mut node_h: Vec<f64> = vec![0.0; nodes.len()];
    for column in &column_nodes {
        let total: f64 = column.iter().map(|i| node_value[*i]).sum();
        let gaps = gap * column.len().saturating_sub(1) as f64;
        let column_height = total * pixel_per_unit + gaps;
        let mut y = top + (usable_h - column_height).max(0.0) / 2.0;
        for i in column {
            let height = (node_value[*i] * pixel_per_unit).max(3.0);
            node_y[*i] = y;
            node_h[*i] = height;
            y += height + gap;
        }
    }
    // links: track cumulative offsets per node
    let mut out_offset: Vec<f64> = vec![0.0; nodes.len()];
    let mut in_offset: Vec<f64> = vec![0.0; nodes.len()];
    for (source, target, value) in &edges {
        let thickness = (value * pixel_per_unit).max(1.0);
        let x1 = x_at(nodes[*source].depth) + node_width;
        let x2 = x_at(nodes[*target].depth);
        let y1 = node_y[*source] + out_offset[*source] + thickness / 2.0;
        let y2 = node_y[*target] + in_offset[*target] + thickness / 2.0;
        out_offset[*source] += thickness;
        in_offset[*target] += thickness;
        let color = palette_color(&spec.palette, *source)?;
        let mid = (x1 + x2) / 2.0;
        svg.path(
            &format!(
                "M {} {} C {} {} {} {} {} {}",
                coord(x1),
                coord(y1),
                coord(mid),
                coord(y1),
                coord(mid),
                coord(y2),
                coord(x2),
                coord(y2)
            ),
            "none",
            Some((&alpha_color(&color, "55"), thickness)),
        );
    }
    for (index, node) in nodes.iter().enumerate() {
        let x = x_at(node.depth);
        let color = palette_color(&spec.palette, index)?;
        svg.rect(x, node_y[index], node_width, node_h[index], &color, 2.0);
        let (label_x, anchor) = if node.depth == columns - 1 && columns > 1 {
            (x - 6.0, "end")
        } else {
            (x + node_width + 6.0, "start")
        };
        svg.text(
            label_x,
            node_y[index] + node_h[index] / 2.0 + 3.5,
            &node.name,
            10.5,
            &theme.muted,
            anchor,
        );
    }
    Ok(finish(spec, svg))
}

type LinkGraph = (Vec<String>, Vec<(usize, usize, f64)>);

fn collect_links(spec: &ChartSpec, what: &str) -> Result<LinkGraph, String> {
    validate_size(spec)?;
    if spec.links.is_empty() {
        return Err(format!("{what} charts require links[]"));
    }
    for link in &spec.links {
        if link.source.trim().is_empty() || link.target.trim().is_empty() {
            return Err(format!("{what} link source/target must not be empty"));
        }
        if link.source == link.target {
            return Err(format!(
                "{what} links must not reference the same node twice"
            ));
        }
        if !link.value.is_finite() || link.value <= 0.0 {
            return Err(format!(
                "{what} link values must be positive finite numbers"
            ));
        }
    }
    let mut names: Vec<String> = Vec::new();
    for link in &spec.links {
        if !names.contains(&link.source) {
            names.push(link.source.clone());
        }
        if !names.contains(&link.target) {
            names.push(link.target.clone());
        }
    }
    let index_of = |name: &str| names.iter().position(|n| n == name).unwrap();
    let edges = spec
        .links
        .iter()
        .map(|link| (index_of(&link.source), index_of(&link.target), link.value))
        .collect();
    Ok((names, edges))
}

pub fn arc(spec: &ChartSpec) -> Result<String, String> {
    let (names, edges) = collect_links(spec, "arc")?;
    let (mut svg, theme) = begin(spec);
    let count = names.len();
    let left = 48.0;
    let right = spec.width as f64 - 48.0;
    let baseline = spec.height as f64 - 56.0;
    let xs: Vec<f64> = (0..count)
        .map(|index| {
            if count == 1 {
                (left + right) / 2.0
            } else {
                left + (right - left) * index as f64 / (count - 1) as f64
            }
        })
        .collect();
    let max_value = edges
        .iter()
        .map(|(_, _, value)| *value)
        .fold(0.0_f64, f64::max);
    let max_width = xs
        .windows(2)
        .map(|w| w[1] - w[0])
        .fold(f64::INFINITY, f64::min);
    let mut sorted = edges.clone();
    sorted.sort_by(|a, b| {
        let span_a = (a.1 as isize - a.0 as isize).unsigned_abs();
        let span_b = (b.1 as isize - b.0 as isize).unsigned_abs();
        span_b.cmp(&span_a)
    });
    for (source, target, value) in &sorted {
        let (x1, x2) = (xs[*source].min(xs[*target]), xs[*source].max(xs[*target]));
        let radius = (x2 - x1) / 2.0;
        let width = 1.0 + 5.0 * value / max_value;
        let color = crate::svg::alpha_color(crate::svg::color_at(source % 12), "aa");
        let d = format!(
            "M{},{}A{},{} 0 0 1 {},{}",
            crate::svg::coord(x1),
            crate::svg::coord(baseline),
            crate::svg::coord(radius),
            crate::svg::coord(radius),
            crate::svg::coord(x2),
            crate::svg::coord(baseline),
        );
        svg.path(&d, "none", Some((&color, width)));
    }
    let _ = max_width;
    for (index, name) in names.iter().enumerate() {
        svg.circle(xs[index], baseline, 4.0, crate::svg::color_at(index % 12));
        svg.text(
            xs[index],
            baseline + 18.0,
            name,
            11.0,
            &theme.muted,
            "middle",
        );
    }
    Ok(finish(spec, svg))
}

pub fn network(spec: &ChartSpec) -> Result<String, String> {
    let (names, edges) = collect_links(spec, "network")?;
    let (mut svg, theme) = begin(spec);
    let count = names.len();
    let cx = spec.width as f64 / 2.0;
    let cy = spec.height as f64 / 2.0 + 6.0;
    let radius = (spec.width as f64).min(spec.height as f64) / 2.0 - 64.0;
    // order nodes by descending total flow around the circle for a deterministic, legible layout
    let mut weight = vec![0.0_f64; count];
    for (source, target, value) in &edges {
        weight[*source] += value;
        weight[*target] += value;
    }
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|a, b| weight[*b].total_cmp(&weight[*a]));
    let mut position = vec![0usize; count];
    for (slot, node) in order.iter().enumerate() {
        position[*node] = slot;
    }
    let coords: Vec<(f64, f64)> = (0..count)
        .map(|node| {
            let angle = -90.0 + 360.0 * position[node] as f64 / count as f64;
            crate::svg::polar(cx, cy, radius, angle)
        })
        .collect();
    let max_value = edges
        .iter()
        .map(|(_, _, value)| *value)
        .fold(0.0_f64, f64::max);
    let max_weight = weight.iter().copied().fold(0.0_f64, f64::max);
    for (source, target, value) in &edges {
        let width = 0.8 + 4.2 * value / max_value;
        svg.line(
            coords[*source].0,
            coords[*source].1,
            coords[*target].0,
            coords[*target].1,
            &crate::svg::alpha_color(&theme.muted, "66"),
            width,
        );
    }
    for (node, name) in names.iter().enumerate() {
        let (x, y) = coords[node];
        let r = 4.0 + 9.0 * weight[node] / max_weight;
        svg.circle(x, y, r, crate::svg::color_at(node % 12));
        let angle = (-90.0 + 360.0 * position[node] as f64 / count as f64).to_radians();
        let anchor = if angle.cos() < -0.01 {
            "end"
        } else if angle.cos() > 0.01 {
            "start"
        } else {
            "middle"
        };
        let (lx, ly) = crate::svg::polar(cx, cy, radius + r + 8.0, angle.to_degrees());
        svg.text(lx, ly + 4.0, name, 11.0, &theme.muted, anchor);
    }
    Ok(finish(spec, svg))
}

/// Alluvial diagram — sankey-style flows where every stage column spans the
/// full plot height, emphasizing how categories redistribute across stages.
pub fn alluvial(spec: &ChartSpec) -> Result<String, String> {
    validate_size(spec)?;
    if spec.links.is_empty() {
        return Err("alluvial charts require links[]".into());
    }
    for link in &spec.links {
        if link.source.trim().is_empty() || link.target.trim().is_empty() {
            return Err("alluvial link source/target must not be empty".into());
        }
        if link.source == link.target {
            return Err("alluvial links must not reference the same node twice".into());
        }
        if !link.value.is_finite() || link.value <= 0.0 {
            return Err("alluvial link values must be positive finite numbers".into());
        }
    }
    let mut names: Vec<String> = Vec::new();
    for link in &spec.links {
        if !names.contains(&link.source) {
            names.push(link.source.clone());
        }
        if !names.contains(&link.target) {
            names.push(link.target.clone());
        }
    }
    let index_of = |name: &str| names.iter().position(|n| n == name).unwrap();
    let mut edges: Vec<(usize, usize, f64)> = Vec::new();
    let mut flow: Vec<f64> = vec![0.0; names.len()];
    for link in &spec.links {
        let source = index_of(&link.source);
        let target = index_of(&link.target);
        edges.push((source, target, link.value));
        flow[source] += link.value;
        flow[target] += link.value;
    }
    // Depth layering by longest path.
    let mut indegree: Vec<usize> = vec![0; names.len()];
    for (_, target, _) in &edges {
        indegree[*target] += 1;
    }
    let mut depth: Vec<usize> = vec![0; names.len()];
    let mut queue: Vec<usize> = (0..names.len()).filter(|i| indegree[*i] == 0).collect();
    queue.sort_unstable();
    let mut processed = 0usize;
    while let Some(node) = queue.first().copied() {
        queue.remove(0);
        processed += 1;
        for (source, target, _) in &edges {
            if *source == node {
                depth[*target] = depth[*target].max(depth[node] + 1);
                indegree[*target] -= 1;
                if indegree[*target] == 0 {
                    queue.push(*target);
                }
            }
        }
    }
    if processed < names.len() {
        return Err("alluvial links must not contain cycles".into());
    }
    let stages = depth.iter().copied().max().unwrap_or(0) + 1;
    if stages < 2 {
        return Err("alluvial charts require at least two stages".into());
    }
    let (mut svg, theme) = crate::render::begin(spec);
    let top = if spec.title.is_some() { 64.0 } else { 36.0 };
    let bottom = spec.height as f64 - 40.0;
    let height = bottom - top;
    let left = 70.0f64;
    let right = spec.width as f64 - 90.0;
    let column_x = |stage: usize| left + (right - left) * stage as f64 / (stages - 1) as f64;
    // Each column spans the full height — node length proportional to share of
    // the total flow passing through it.
    let mut spans: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, 0.0); names.len()]; // x, y_offset, length
    let mut cursors: Vec<f64> = vec![0.0; stages];
    for (stage, cursor) in cursors.iter_mut().enumerate() {
        let stage_flow: f64 = (0..names.len())
            .filter(|i| depth[*i] == stage)
            .map(|i| flow[i])
            .sum();
        for node in 0..names.len() {
            if depth[node] != stage {
                continue;
            }
            // Share of this stage's flow mapped onto the full height.
            let length = flow[node] / stage_flow * height;
            spans[node] = (column_x(stage), *cursor, length);
            *cursor += length;
        }
    }
    // Ribbons — track running offsets per node.
    let mut source_used: Vec<f64> = vec![0.0; names.len()];
    let mut target_used: Vec<f64> = vec![0.0; names.len()];
    for (source, target, value) in &edges {
        let (x1, y1off, len1) = spans[*source];
        let (x2, y2off, len2) = spans[*target];
        let thickness1 = value / flow[*source] * len1;
        let thickness2 = value / flow[*target] * len2;
        let thickness = thickness1.min(thickness2);
        let y1 = top + y1off + source_used[*source];
        let y2 = top + y2off + target_used[*target];
        source_used[*source] += thickness1;
        target_used[*target] += thickness2;
        let color = palette_color(&spec.palette, *source)?;
        let bar_x1 = x1 + 12.0;
        let bar_x2 = x2 - 12.0;
        let mid = (bar_x1 + bar_x2) / 2.0;
        svg.path(
            &format!(
                "M {} {} C {} {} {} {} {} {} L {} {} C {} {} {} {} {} {} Z",
                coord(bar_x1),
                coord(y1),
                coord(mid),
                coord(y1),
                coord(mid),
                coord(y2),
                coord(bar_x2),
                coord(y2),
                coord(bar_x2),
                coord(y2 + thickness),
                coord(mid),
                coord(y2 + thickness),
                coord(mid),
                coord(y1 + thickness),
                coord(bar_x1),
                coord(y1 + thickness)
            ),
            &alpha_color(&color, "59"),
            None,
        );
    }
    // Node bars and labels.
    for node in 0..names.len() {
        let (x, offset, length) = spans[node];
        let color = palette_color(&spec.palette, node)?;
        svg.rect(x - 12.0, top + offset, 24.0, length.max(2.0), &color, 2.0);
        let anchor = if depth[node] == 0 { "start" } else { "end" };
        let label_x = if depth[node] == 0 { x - 18.0 } else { x + 18.0 };
        svg.text(
            if depth[node] == 0 { x - 18.0 } else { x + 18.0 },
            top + offset + length / 2.0 + 4.0,
            &names[node],
            10.5,
            &theme.foreground,
            if depth[node] == 0 {
                "end"
            } else if depth[node] == stages - 1 {
                "start"
            } else {
                anchor
            },
        );
        let _ = label_x;
    }
    Ok(finish(spec, svg))
}
