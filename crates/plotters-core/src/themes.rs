//! The twelve built-in themes: chart chrome colors plus a data palette each.
//!
//! `light` and `dark` are the original pair — their data palette is the
//! built-in default so existing specs render byte-identically. The other ten
//! are pre-existing named looks familiar from popular charting tools. A spec's
//! own `palette`/`colors` always override the theme.

use crate::model::ThemeName;
use crate::svg::{PALETTE, Theme};

pub struct ThemeDefinition {
    pub chrome: Theme,
    pub palette: &'static [&'static str],
}

fn chrome(
    background: &str,
    foreground: &str,
    muted: &str,
    grid: &str,
    axis: &str,
    panel: &str,
) -> Theme {
    Theme {
        background: background.into(),
        foreground: foreground.into(),
        muted: muted.into(),
        grid: grid.into(),
        axis: axis.into(),
        panel: panel.into(),
    }
}

const SOLARIZED_PALETTE: &[&str] = &[
    "#268bd2", "#dc322f", "#859900", "#b58900", "#6c71c4", "#2aa198", "#d33682", "#cb4b16",
];
const GGPLOT_PALETTE: &[&str] = &[
    "#f8766d", "#d89000", "#a3a500", "#39b600", "#00bf7d", "#00bfc4", "#00b0f6", "#c77cff",
];
const TABLEAU_PALETTE: &[&str] = &[
    "#4e79a7", "#f28e2b", "#e15759", "#76b7b2", "#59a14f", "#edc948", "#b07aa1", "#ff9da7",
    "#9c755f", "#bab0ac",
];
const SEABORN_PALETTE: &[&str] = &[
    "#4c72b0", "#dd8452", "#55a868", "#c44e52", "#8172b3", "#937860", "#da8bc3", "#8c8c8c",
    "#ccb974", "#64b5cd",
];
const VIVID_PALETTE: &[&str] = &[
    "#e11d48", "#f97316", "#eab308", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6", "#ec4899",
];
const PASTEL_PALETTE: &[&str] = &[
    "#60a5fa", "#f87171", "#4ade80", "#facc15", "#a78bfa", "#22d3ee", "#f472b6", "#a3e635",
];
const NOIR_PALETTE: &[&str] = &[
    "#111827", "#1f2937", "#374151", "#4b5563", "#6b7280", "#9ca3af",
];
const CORPORATE_PALETTE: &[&str] = &[
    "#1e40af", "#3b82f6", "#0e7490", "#b45309", "#0f766e", "#6d28d9", "#be123c", "#475569",
];
const RETRO_PALETTE: &[&str] = &[
    "#b45309", "#9f1239", "#4d7c0f", "#0e7490", "#6b21a8", "#92400e", "#166534", "#78716c",
];
const NEON_PALETTE: &[&str] = &[
    "#22d3ee", "#a3e635", "#f472b6", "#facc15", "#fb7185", "#818cf8", "#34d399", "#fb923c",
];

pub fn theme_definition(name: ThemeName) -> ThemeDefinition {
    match name {
        ThemeName::Light => ThemeDefinition {
            chrome: Theme::light(),
            palette: &PALETTE,
        },
        ThemeName::Dark => ThemeDefinition {
            chrome: Theme::dark(),
            palette: &PALETTE,
        },
        ThemeName::Solarized => ThemeDefinition {
            chrome: chrome(
                "#002b36", "#93a1a1", "#586e75", "#073642", "#586e75", "#073642",
            ),
            palette: SOLARIZED_PALETTE,
        },
        ThemeName::Ggplot => ThemeDefinition {
            chrome: chrome(
                "#e5e5e5", "#1a1a1a", "#595959", "#ffffff", "#999999", "#ebebeb",
            ),
            palette: GGPLOT_PALETTE,
        },
        ThemeName::Tableau => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#333333", "#6b6b6b", "#e1e1e1", "#9c9c9c", "#f5f5f5",
            ),
            palette: TABLEAU_PALETTE,
        },
        ThemeName::Seaborn => ThemeDefinition {
            chrome: chrome(
                "#eaeaf2", "#262626", "#545454", "#ffffff", "#8a8a8a", "#dcdce8",
            ),
            palette: SEABORN_PALETTE,
        },
        ThemeName::Vivid => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#0f172a", "#64748b", "#e2e8f0", "#94a3b8", "#f8fafc",
            ),
            palette: VIVID_PALETTE,
        },
        ThemeName::Pastel => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#44403c", "#78716c", "#e7e5e4", "#a8a29e", "#fafaf9",
            ),
            palette: PASTEL_PALETTE,
        },
        ThemeName::Noir => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#111827", "#4b5563", "#e5e7eb", "#6b7280", "#f3f4f6",
            ),
            palette: NOIR_PALETTE,
        },
        ThemeName::Corporate => ThemeDefinition {
            chrome: chrome(
                "#f8fafc", "#0f172a", "#475569", "#e2e8f0", "#64748b", "#f1f5f9",
            ),
            palette: CORPORATE_PALETTE,
        },
        ThemeName::Retro => ThemeDefinition {
            chrome: chrome(
                "#faf3e3", "#3f3428", "#8a7a63", "#e8dcc8", "#a89778", "#f4ecd8",
            ),
            palette: RETRO_PALETTE,
        },
        ThemeName::Neon => ThemeDefinition {
            chrome: chrome(
                "#09090b", "#f4f4f5", "#a1a1aa", "#27272a", "#52525b", "#18181b",
            ),
            palette: NEON_PALETTE,
        },
    }
}
