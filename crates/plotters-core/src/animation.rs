//! Declarative CSS-keyframe animation post-processing.
//!
//! When `ChartSpec.animation` is present the finished SVG body is scanned for
//! graphical primitives, which are annotated with a shared class and a
//! per-element `animation-delay` for the staggered cascade, and a `<style>`
//! block with the keyframes is prepended. Everything is deterministic: the
//! same spec produces byte-identical animated output on every platform.
//!
//! Design notes:
//! - End states are the natural element states, so a context that does not
//!   run CSS animations (print, most rasterizers) shows the finished chart.
//! - `prefers-reduced-motion` disables the animation entirely.
//! - Draw-in uses `pathLength="1"` so `stroke-dasharray`/`dashoffset` are
//!   normalized regardless of the path's real length.

use crate::model::{AnimationEffect, AnimationSpec, ChartKind, ChartSpec};

const DEFAULT_DURATION_MS: u32 = 700;
const DEFAULT_STAGGER_MS: u32 = 25;
/// The cascade is compressed so the last element starts within this budget.
const STAGGER_BUDGET_MS: u32 = 1000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Resolved {
    Fade,
    GrowY,
    GrowX,
    Draw,
}

fn resolve(spec: &ChartSpec, animation: &AnimationSpec) -> Resolved {
    let grow_y = matches!(
        spec.kind,
        ChartKind::Column
            | ChartKind::StackedColumn
            | ChartKind::PercentColumn
            | ChartKind::GroupedColumn
            | ChartKind::BarInBar
            | ChartKind::Histogram
            | ChartKind::Waterfall
            | ChartKind::Pareto
    );
    let grow_x = matches!(
        spec.kind,
        ChartKind::Bar
            | ChartKind::StackedBar
            | ChartKind::PercentBar
            | ChartKind::GroupedBar
            | ChartKind::Bullet
    );
    let draw = matches!(
        spec.kind,
        ChartKind::Line
            | ChartKind::StepLine
            | ChartKind::ConnectedScatter
            | ChartKind::Bump
            | ChartKind::Arc
            | ChartKind::Tree
    );
    match animation.effect {
        AnimationEffect::Fade => Resolved::Fade,
        AnimationEffect::Grow => {
            if grow_x {
                Resolved::GrowX
            } else {
                Resolved::GrowY
            }
        }
        AnimationEffect::Draw => Resolved::Draw,
        AnimationEffect::Auto => {
            if grow_y {
                Resolved::GrowY
            } else if grow_x {
                Resolved::GrowX
            } else if draw {
                Resolved::Draw
            } else {
                Resolved::Fade
            }
        }
    }
}

fn is_graphical(tag: &str) -> bool {
    matches!(
        tag,
        "path" | "rect" | "circle" | "ellipse" | "line" | "polygon" | "polyline" | "use"
    )
}

struct Mark {
    /// Byte offset just before the tag's closing `>`.
    inject_at: usize,
    tag: String,
    filled: bool,
    dashed: bool,
}

/// Scan the body for start-tags of graphical primitives. Attribute values in
/// generated output never contain a raw `>` (everything is escaped), so the
/// next `>` after a `<` always terminates that tag.
fn scan(body: &str) -> Vec<Mark> {
    let bytes = body.as_bytes();
    let mut marks = Vec::new();
    let mut cursor = 0;
    let mut skipped_background = false;
    while cursor < bytes.len() {
        if bytes[cursor] != b'<' {
            cursor += 1;
            continue;
        }
        if cursor + 1 < bytes.len() && (bytes[cursor + 1] == b'/' || bytes[cursor + 1] == b'?') {
            cursor += 1;
            continue;
        }
        let Some(end) = body[cursor..].find('>').map(|offset| cursor + offset) else {
            break;
        };
        let tag_text = &body[cursor + 1..end];
        let name_end = tag_text
            .find(|c: char| c.is_whitespace() || c == '/')
            .unwrap_or(tag_text.len());
        let tag = tag_text[..name_end].to_string();
        cursor = end + 1;
        if !is_graphical(&tag) {
            continue;
        }
        // The first full-canvas rect is the document background painted by
        // render::begin — it must stay put or the chart would flash empty.
        if tag == "rect"
            && !skipped_background
            && tag_text.contains("x=\"0\"")
            && tag_text.contains("y=\"0\"")
        {
            skipped_background = true;
            continue;
        }
        // Self-closing tags end in "/>" — attributes must go before the slash.
        let inject_at = if bytes[end - 1] == b'/' { end - 1 } else { end };
        marks.push(Mark {
            inject_at,
            tag,
            filled: !tag_text.contains("fill=\"none\""),
            dashed: tag_text.contains("stroke-dasharray"),
        });
    }
    marks
}

fn style_block(duration: u32, resolved: Resolved) -> String {
    let extra = match resolved {
        Resolved::Fade => "",
        Resolved::GrowY => {
            "@keyframes plta-grow-y{from{transform:scaleY(0)}}.plta-grow-y{animation-name:plta-grow-y;transform-box:fill-box;transform-origin:50% 100%}"
        }
        Resolved::GrowX => {
            "@keyframes plta-grow-x{from{transform:scaleX(0)}}.plta-grow-x{animation-name:plta-grow-x;transform-box:fill-box;transform-origin:0 50%}"
        }
        Resolved::Draw => {
            "@keyframes plta-draw{to{stroke-dashoffset:0}}.plta-draw{animation-name:plta-draw;stroke-dasharray:1;stroke-dashoffset:1}"
        }
    };
    format!(
        "<style>@keyframes plta-fade{{from{{opacity:0}}}}.plta{{animation-duration:{duration}ms;animation-timing-function:ease-out;animation-fill-mode:both}}.plta-fade{{animation-name:plta-fade}}{extra}@media (prefers-reduced-motion:reduce){{.plta{{animation:none}}}}</style>"
    )
}

pub fn animate(spec: &ChartSpec, body: &str) -> String {
    let Some(animation) = &spec.animation else {
        return body.to_string();
    };
    let resolved = resolve(spec, animation);
    let duration = animation.duration_ms.unwrap_or(DEFAULT_DURATION_MS).max(1);
    let stagger = animation.stagger_ms.unwrap_or(DEFAULT_STAGGER_MS);
    let marks = scan(body);
    if marks.is_empty() {
        return body.to_string();
    }
    let count = marks.len() as u32;
    let effective_stagger = stagger.min(STAGGER_BUDGET_MS / count.max(1));
    let mut output = style_block(duration, resolved);
    let mut cursor = 0;
    for (index, mark) in marks.iter().enumerate() {
        output.push_str(&body[cursor..mark.inject_at]);
        let delay = index as u32 * effective_stagger;
        let class = match resolved {
            Resolved::Fade => "plta plta-fade",
            Resolved::GrowY | Resolved::GrowX => {
                if mark.tag == "rect" {
                    if resolved == Resolved::GrowY {
                        "plta plta-grow-y"
                    } else {
                        "plta plta-grow-x"
                    }
                } else {
                    "plta plta-fade"
                }
            }
            Resolved::Draw => {
                if mark.tag == "path" && !mark.filled && !mark.dashed {
                    "plta plta-draw"
                } else {
                    "plta plta-fade"
                }
            }
        };
        if class.contains("plta-draw") {
            output.push_str(" pathLength=\"1\"");
        }
        output.push_str(&format!(
            " class=\"{class}\" style=\"animation-delay:{delay}ms\""
        ));
        cursor = mark.inject_at;
    }
    output.push_str(&body[cursor..]);
    output
}
