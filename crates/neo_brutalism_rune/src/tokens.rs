//! Compile-time typed tokens ingested directly from `neo-brutalism-spec/tokens/*.json`.
//!
//! Zero hex values are hardcoded in library or widget source files. Editing any token JSON file
//! under `$NEOBRUTALISM_SPEC_DIR/tokens/` and rebuilding automatically regenerates these values.

use rune::{Color, Family, TextStyle};

/// Light vs Dark polarity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub const fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Logical typography role matching `primitives.json` (`font_display`, `font_body`, `font_mono`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontRole {
    Display,
    Body,
    Mono,
}

impl FontRole {
    /// Primary bundled font family name for this role.
    pub const fn family_name(self) -> &'static str {
        match self {
            Self::Display => crate::fonts::FONT_DISPLAY,
            Self::Body => crate::fonts::FONT_BODY,
            Self::Mono => crate::fonts::FONT_MONO,
        }
    }

    /// Rune [`Family`] targeting the bundled font family for this role.
    pub const fn rune_family(self) -> Family {
        Family::Named(self.family_name())
    }
}

/// Single typographic scale token ingested from `primitives.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeTokenSpec {
    pub role: FontRole,
    pub size_dp: f32,
    pub line_height_dp: f32,
    pub weight: f32,
    pub letter_spacing_em: f32,
    pub tabular_nums: bool,
    pub uppercase: bool,
}

impl TypeTokenSpec {
    /// Converts this token into a Rune [`TextStyle`], applying OpenType tabular numerals (`tnum`)
    /// and slashed zeros (`zero`) for monospace/numeric tokens.
    ///
    /// Note: Rune's `TextStyle::tracking` is expressed in logical points, so `letter_spacing_em`
    /// is converted via `letter_spacing_em * size_dp`.
    pub const fn to_text_style(self) -> TextStyle {
        let features = match (self.role, self.tabular_nums) {
            (FontRole::Mono, true) => "'tnum' 1, 'zero' 1",
            (FontRole::Mono, false) => "'zero' 1",
            (_, true) => "'tnum' 1",
            (_, false) => "",
        };
        TextStyle::new(self.size_dp, self.weight)
            .family(self.role.rune_family())
            .lh(self.line_height_dp)
            .tracking(self.letter_spacing_em * self.size_dp)
            .features(features)
    }

    /// Formats `text` honoring the token's `uppercase` flag (for `label_sm` eyebrows, badges, etc.).
    pub fn format_text(self, text: &str) -> String {
        if self.uppercase {
            text.to_uppercase()
        } else {
            text.to_owned()
        }
    }
}

/// Dark/Light shadow outline policy ingested from `theme-*.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowPolicy {
    /// When `true` (Dark Mode), neutral card/popover/table shadows render an outer stroke so
    /// pure-black shadows never merge into the dark canvas.
    pub outlined_neutral_shadow: bool,
    /// Stroke thickness in logical `dp` for outlined neutral shadows.
    pub neutral_shadow_stroke_dp: f32,
}

include!(concat!(env!("OUT_DIR"), "/generated_tokens.rs"));

/// Helper converting build-time parsed `[r, g, b]` bytes into a Rune [`Color`].
#[inline]
pub fn rgb(bytes: [u8; 3]) -> Color {
    Color::srgb_u8(bytes[0], bytes[1], bytes[2])
}

/// Complete semantic color table for a theme, including all Dashboard / Data Visualization (`viz.*`)
/// and Heatmap (`viz.heatmap_0..4`) tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemanticColors {
    pub surface_canvas: Color,
    pub surface_chrome: Color,
    pub surface_card: Color,
    pub surface_subtle: Color,
    pub surface_range_tint: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub text_on_accent: Color,
    pub border_strong: Color,
    pub border_subtle: Color,
    pub accent_primary: Color,
    pub accent_secondary: Color,
    pub accent_pop: Color,
    pub status_success: Color,
    pub status_warning: Color,
    pub status_danger: Color,
    pub status_disabled_hatch: Color,
    pub shadow_card_fill: Color,
    pub shadow_card_stroke: Color,
    pub shadow_accent_fill: Color,
    pub pattern_dot_grid: Color,
    pub scrim_backdrop: Color,
    pub focus_ring_outer: Color,
    pub focus_ring_inner: Color,
    pub viz_series_1: Color,
    pub viz_series_2: Color,
    pub viz_series_3: Color,
    pub viz_series_4: Color,
    pub viz_series_5: Color,
    pub viz_track_bg: Color,
    pub viz_gridline: Color,
    pub viz_axis_text: Color,
    pub viz_sparkline_stroke: Color,
    pub viz_sparkline_node: Color,
    pub viz_positive: Color,
    pub viz_negative: Color,
    pub viz_neutral: Color,
    pub viz_heatmap_0: Color,
    pub viz_heatmap_1: Color,
    pub viz_heatmap_2: Color,
    pub viz_heatmap_3: Color,
    pub viz_heatmap_4: Color,
}

impl From<RawSemanticColors> for SemanticColors {
    fn from(raw: RawSemanticColors) -> Self {
        Self {
            surface_canvas: rgb(raw.surface_canvas),
            surface_chrome: rgb(raw.surface_chrome),
            surface_card: rgb(raw.surface_card),
            surface_subtle: rgb(raw.surface_subtle),
            surface_range_tint: rgb(raw.surface_range_tint),
            text_primary: rgb(raw.text_primary),
            text_muted: rgb(raw.text_muted),
            text_on_accent: rgb(raw.text_on_accent),
            border_strong: rgb(raw.border_strong),
            border_subtle: rgb(raw.border_subtle),
            accent_primary: rgb(raw.accent_primary),
            accent_secondary: rgb(raw.accent_secondary),
            accent_pop: rgb(raw.accent_pop),
            status_success: rgb(raw.status_success),
            status_warning: rgb(raw.status_warning),
            status_danger: rgb(raw.status_danger),
            status_disabled_hatch: rgb(raw.status_disabled_hatch),
            shadow_card_fill: rgb(raw.shadow_card_fill),
            shadow_card_stroke: rgb(raw.shadow_card_stroke),
            shadow_accent_fill: rgb(raw.shadow_accent_fill),
            pattern_dot_grid: rgb(raw.pattern_dot_grid),
            scrim_backdrop: rgb(raw.scrim_backdrop),
            focus_ring_outer: rgb(raw.focus_ring_outer),
            focus_ring_inner: rgb(raw.focus_ring_inner),
            viz_series_1: rgb(raw.viz_series_1),
            viz_series_2: rgb(raw.viz_series_2),
            viz_series_3: rgb(raw.viz_series_3),
            viz_series_4: rgb(raw.viz_series_4),
            viz_series_5: rgb(raw.viz_series_5),
            viz_track_bg: rgb(raw.viz_track_bg),
            viz_gridline: rgb(raw.viz_gridline),
            viz_axis_text: rgb(raw.viz_axis_text),
            viz_sparkline_stroke: rgb(raw.viz_sparkline_stroke),
            viz_sparkline_node: rgb(raw.viz_sparkline_node),
            viz_positive: rgb(raw.viz_positive),
            viz_negative: rgb(raw.viz_negative),
            viz_neutral: rgb(raw.viz_neutral),
            viz_heatmap_0: rgb(raw.viz_heatmap_0),
            viz_heatmap_1: rgb(raw.viz_heatmap_1),
            viz_heatmap_2: rgb(raw.viz_heatmap_2),
            viz_heatmap_3: rgb(raw.viz_heatmap_3),
            viz_heatmap_4: rgb(raw.viz_heatmap_4),
        }
    }
}

impl SemanticColors {
    /// Neo-Brutalism Light semantic colors generated from `theme-light.json`.
    pub fn light() -> Self {
        Self::from(LIGHT_THEME_RAW_COLORS)
    }

    /// Neo-Brutalism Dark semantic colors generated from `theme-dark.json`.
    pub fn dark() -> Self {
        Self::from(DARK_THEME_RAW_COLORS)
    }

    /// Returns the flat color for a discrete 0..=4 chart series index (wrapping modulo 5).
    pub const fn viz_series(&self, index: usize) -> Color {
        match index % 5 {
            0 => self.viz_series_1,
            1 => self.viz_series_2,
            2 => self.viz_series_3,
            3 => self.viz_series_4,
            _ => self.viz_series_5,
        }
    }

    /// Returns the discrete heatmap color for level `0..=4` (clamped at 4).
    pub const fn viz_heatmap_level(&self, level: u8) -> Color {
        match level {
            0 => self.viz_heatmap_0,
            1 => self.viz_heatmap_1,
            2 => self.viz_heatmap_2,
            3 => self.viz_heatmap_3,
            _ => self.viz_heatmap_4,
        }
    }
}
