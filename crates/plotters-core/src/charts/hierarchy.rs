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
