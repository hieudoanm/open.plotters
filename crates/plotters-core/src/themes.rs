//! The thirty-six built-in themes: chart chrome colors plus a data palette each.
//!
//! `light` and `dark` are the original pair — their data palette is the
//! built-in default so existing specs render byte-identically. The other ten
//! are pre-existing named looks familiar from popular charting tools and
//! editors. A spec's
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

const DRACULA_PALETTE: &[&str] = &[
    "#8be9fd", "#ff79c6", "#50fa7b", "#f1fa8c", "#bd93f9", "#ffb86c", "#ff5555", "#f8f8f2",
];
const NORD_PALETTE: &[&str] = &[
    "#88c0d0", "#81a1c1", "#a3be8c", "#ebcb8b", "#d08770", "#bf616a", "#b48ead", "#5e81ac",
];
const GRUVBOX_PALETTE: &[&str] = &[
    "#83a598", "#fb4934", "#b8bb26", "#fabd2f", "#d3869b", "#8ec07c", "#fe8019", "#b16286",
];
const MONOKAI_PALETTE: &[&str] = &[
    "#66d9ef", "#f92672", "#a6e22e", "#e6db74", "#ae81ff", "#fd971f", "#a1efe4", "#f8f8f2",
];
const TOKYO_NIGHT_PALETTE: &[&str] = &[
    "#7aa2f7", "#bb9af7", "#7dcfff", "#9ece6a", "#e0af68", "#ff9e64", "#f7768e", "#73daca",
];
const ROSE_PINE_PALETTE: &[&str] = &[
    "#9ccfd8", "#eb6f92", "#f6c177", "#31748f", "#c4a7e7", "#ebbcba", "#e0def4", "#908caa",
];
const CATPPUCCIN_PALETTE: &[&str] = &[
    "#1e66f5", "#d20f39", "#40a02b", "#fe640b", "#8839ef", "#179299", "#ea76cb", "#df8e1d",
];
const OCEAN_PALETTE: &[&str] = &[
    "#0369a1", "#0891b2", "#0d9488", "#2563eb", "#f97316", "#14b8a6", "#6366f1", "#0284c7",
];
const FOREST_PALETTE: &[&str] = &[
    "#166534", "#15803d", "#65a30d", "#92400e", "#0f766e", "#a16207", "#4d7c0f", "#854d0e",
];
const SUNSET_PALETTE: &[&str] = &[
    "#ea580c", "#dc2626", "#d97706", "#c026d3", "#f97316", "#e11d48", "#9333ea", "#ca8a04",
];
// Okabe–Ito — the reference colorblind-safe categorical palette.
const COLORBLIND_PALETTE: &[&str] = &[
    "#e69f00", "#56b4e9", "#009e73", "#f0e442", "#0072b2", "#d55e00", "#cc79a7", "#000000",
];

const ONE_DARK_PALETTE: &[&str] = &[
    "#61afef", "#e06c75", "#98c379", "#e5c07b", "#c678dd", "#56b6c2", "#d19a66", "#be5046",
];
const KANAGAWA_PALETTE: &[&str] = &[
    "#7e9cd8", "#957fb8", "#98bb6c", "#e6c384", "#ffa066", "#c34043", "#7aa89f", "#d27e99",
];
const EVERFOREST_PALETTE: &[&str] = &[
    "#7fbbb3", "#e67e80", "#a7c080", "#dbbc7f", "#83c092", "#d699b6", "#e69875", "#9da9a0",
];
const PALENIGHT_PALETTE: &[&str] = &[
    "#82aaff", "#f07178", "#c3e88d", "#ffcb6b", "#c792ea", "#89ddff", "#ff869a", "#78b0e8",
];
const GITHUB_DARK_PALETTE: &[&str] = &[
    "#58a6ff", "#f85149", "#3fb950", "#d29922", "#bc8cff", "#39c5cf", "#ff7b72", "#e3b341",
];
const HIGH_CONTRAST_PALETTE: &[&str] = &[
    "#0000cc", "#cc0000", "#007700", "#9900cc", "#cc6600", "#009999", "#000000", "#cc0077",
];
const FT_PALETTE: &[&str] = &[
    "#0f5499", "#990f3d", "#ff8833", "#0d7680", "#593380", "#006633", "#00a5dd", "#cc0000",
];
const ECONOMIST_PALETTE: &[&str] = &[
    "#e3120b", "#006ba2", "#3ebcd2", "#379a8b", "#ebb434", "#9a607f", "#d1b07c", "#758d99",
];
const FIVETHIRTYEIGHT_PALETTE: &[&str] = &[
    "#30a2da", "#fc4f30", "#e5ae10", "#6d904f", "#8b8b8b", "#17a398", "#c2571a", "#4c72b0",
];
const EXCEL_PALETTE: &[&str] = &[
    "#4472c4", "#ed7d31", "#a5a5a5", "#ffc000", "#5b9bd5", "#70ad47", "#264478", "#9e480e",
];
const MATERIAL_PALETTE: &[&str] = &[
    "#f44336", "#2196f3", "#4caf50", "#ff9800", "#9c27b0", "#00bcd4", "#e91e63", "#795548",
];
const CANDY_PALETTE: &[&str] = &[
    "#ff4d8d", "#ffa62b", "#3ec1d3", "#a06cd5", "#ff6f59", "#43aa8b", "#f9c80e", "#f86624",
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
        ThemeName::SolarizedLight => ThemeDefinition {
            chrome: chrome(
                "#fdf6e3", "#657b83", "#93a1a1", "#eee8d5", "#93a1a1", "#eee8d5",
            ),
            palette: SOLARIZED_PALETTE,
        },
        ThemeName::Dracula => ThemeDefinition {
            chrome: chrome(
                "#282a36", "#f8f8f2", "#6272a4", "#44475a", "#6272a4", "#21222c",
            ),
            palette: DRACULA_PALETTE,
        },
        ThemeName::Nord => ThemeDefinition {
            chrome: chrome(
                "#2e3440", "#d8dee9", "#4c566a", "#3b4252", "#4c566a", "#3b4252",
            ),
            palette: NORD_PALETTE,
        },
        ThemeName::Gruvbox => ThemeDefinition {
            chrome: chrome(
                "#282828", "#ebdbb2", "#928374", "#3c3836", "#a89984", "#3c3836",
            ),
            palette: GRUVBOX_PALETTE,
        },
        ThemeName::Monokai => ThemeDefinition {
            chrome: chrome(
                "#272822", "#f8f8f2", "#908e7f", "#3e3d32", "#75715e", "#3e3d32",
            ),
            palette: MONOKAI_PALETTE,
        },
        ThemeName::TokyoNight => ThemeDefinition {
            chrome: chrome(
                "#1a1b26", "#c0caf5", "#565f89", "#292e42", "#565f89", "#24283b",
            ),
            palette: TOKYO_NIGHT_PALETTE,
        },
        ThemeName::RosePine => ThemeDefinition {
            chrome: chrome(
                "#191724", "#e0def4", "#6e6a86", "#26233a", "#6e6a86", "#1f1d2e",
            ),
            palette: ROSE_PINE_PALETTE,
        },
        ThemeName::Catppuccin => ThemeDefinition {
            chrome: chrome(
                "#eff1f5", "#4c4f69", "#6c6f85", "#ccd0da", "#9ca0b0", "#e6e9ef",
            ),
            palette: CATPPUCCIN_PALETTE,
        },
        ThemeName::Ocean => ThemeDefinition {
            chrome: chrome(
                "#f4f9fc", "#0f3644", "#4b7a94", "#dbeaf2", "#7aa5b8", "#e8f2f8",
            ),
            palette: OCEAN_PALETTE,
        },
        ThemeName::Forest => ThemeDefinition {
            chrome: chrome(
                "#f5f9f4", "#1a2e1a", "#527a52", "#dcead9", "#87a987", "#eaf3e7",
            ),
            palette: FOREST_PALETTE,
        },
        ThemeName::Sunset => ThemeDefinition {
            chrome: chrome(
                "#fff7ed", "#3b2417", "#8a5a3b", "#f5e0cc", "#b98a63", "#fdeedd",
            ),
            palette: SUNSET_PALETTE,
        },
        ThemeName::Colorblind => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#1a1a1a", "#555555", "#e5e5e5", "#999999", "#f7f7f7",
            ),
            palette: COLORBLIND_PALETTE,
        },
        ThemeName::OneDark => ThemeDefinition {
            chrome: chrome(
                "#282c34", "#abb2bf", "#5c6370", "#3e4451", "#5c6370", "#21252b",
            ),
            palette: ONE_DARK_PALETTE,
        },
        ThemeName::Kanagawa => ThemeDefinition {
            chrome: chrome(
                "#1f1f28", "#dcd7ba", "#727169", "#2a2a37", "#727169", "#2a2a37",
            ),
            palette: KANAGAWA_PALETTE,
        },
        ThemeName::Everforest => ThemeDefinition {
            chrome: chrome(
                "#2d353b", "#d3c6aa", "#859289", "#3d484f", "#859289", "#343f44",
            ),
            palette: EVERFOREST_PALETTE,
        },
        ThemeName::Palenight => ThemeDefinition {
            chrome: chrome(
                "#292d3e", "#a6accd", "#676e95", "#3b3f51", "#676e95", "#232635",
            ),
            palette: PALENIGHT_PALETTE,
        },
        ThemeName::GithubDark => ThemeDefinition {
            chrome: chrome(
                "#0d1117", "#e6edf3", "#7d8590", "#21262d", "#7d8590", "#161b22",
            ),
            palette: GITHUB_DARK_PALETTE,
        },
        ThemeName::HighContrast => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#000000", "#222222", "#b3b3b3", "#000000", "#f2f2f2",
            ),
            palette: HIGH_CONTRAST_PALETTE,
        },
        ThemeName::Ft => ThemeDefinition {
            chrome: chrome(
                "#fff1e5", "#33302e", "#66605c", "#e8d5c4", "#a89380", "#f7e6d5",
            ),
            palette: FT_PALETTE,
        },
        ThemeName::Economist => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#121212", "#4d4d4d", "#d9e7ec", "#8ba5b3", "#eef5f8",
            ),
            palette: ECONOMIST_PALETTE,
        },
        ThemeName::Fivethirtyeight => ThemeDefinition {
            chrome: chrome(
                "#f0f0f0", "#222222", "#555555", "#ffffff", "#999999", "#e5e5e5",
            ),
            palette: FIVETHIRTYEIGHT_PALETTE,
        },
        ThemeName::Excel => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#262626", "#595959", "#e0e0e0", "#8c8c8c", "#f4f4f4",
            ),
            palette: EXCEL_PALETTE,
        },
        ThemeName::Material => ThemeDefinition {
            chrome: chrome(
                "#ffffff", "#212121", "#616161", "#e0e0e0", "#9e9e9e", "#f5f5f5",
            ),
            palette: MATERIAL_PALETTE,
        },
        ThemeName::Candy => ThemeDefinition {
            chrome: chrome(
                "#fff5f7", "#4a2030", "#96536a", "#f5dbe4", "#c98ba1", "#fdebef",
            ),
            palette: CANDY_PALETTE,
        },
    }
}
