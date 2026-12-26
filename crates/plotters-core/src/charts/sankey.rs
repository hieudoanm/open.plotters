use crate::model::ChartSpec;
use crate::render::{begin, finish, validate_size};
use crate::svg::{alpha_color, color_at, coord, palette_color};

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
        let color = if spec.palette.is_empty() {
            color_at(*source).to_string()
        } else {
            palette_color(&spec.palette, *source)?
        };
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
        let color = if spec.palette.is_empty() {
            color_at(index).to_string()
        } else {
            palette_color(&spec.palette, index)?
        };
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
