//! Logical `dp` → physical pixel snapping, inset stroke helpers, and paint-bleed gutters.
//!
//! Enforces the Neo-Brutalism v3.2 rendering rule:
//! ```text
//! snap_px(dp, scale_factor) = max(1, round(dp * scale_factor))
//! ```
//! so borders, hard shadow offsets, chart bar edges, progress dividers, gridlines, and dot-grid
//! coordinates stay razor-sharp across 1080p, 4K/Retina, and fractional DPI scaling (125%, 150%,
//! 175%).

use rune::{Color, El};

use crate::elevation::ElevationTier;
use crate::skin::Skin;

/// Sanitizes a display scale factor so snapping math never divides by zero or produces `NaN`.
#[inline]
pub fn safe_scale(scale_factor: f32) -> f32 {
    if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    }
}

/// Converts a positive logical `dp` dimension into physical pixels using the mandatory spec
/// formula: `max(1, round(dp * scale_factor))`.
#[inline]
pub fn snap_px(dp: f32, scale_factor: f32) -> f32 {
    let s = safe_scale(scale_factor);
    let clean_dp = if dp.is_finite() { dp.max(0.0) } else { 0.0 };
    (clean_dp * s).round().max(1.0)
}

/// Integer variant of [`snap_px`].
#[inline]
pub fn snap_px_u32(dp: f32, scale_factor: f32) -> u32 {
    snap_px(dp, scale_factor) as u32
}

/// Converts a positive logical `dp` dimension to a physical-pixel-aligned logical `dp` value
/// suitable for Rune layout/paint APIs (`snap_px(dp, scale) / scale`).
#[inline]
pub fn snap_dp(dp: f32, scale_factor: f32) -> f32 {
    let s = safe_scale(scale_factor);
    snap_px(dp, s) / s
}

/// Variant of [`snap_dp`] that preserves exact `0.0` (e.g., `Tier 0` shadow offsets).
#[inline]
pub fn snap_dp_allow_zero(dp: f32, scale_factor: f32) -> f32 {
    if !dp.is_finite() || dp <= 0.0 {
        0.0
    } else {
        snap_dp(dp, scale_factor)
    }
}

/// Snaps a signed logical coordinate to the nearest physical pixel boundary.
#[inline]
pub fn snap_coord_dp(dp: f32, scale_factor: f32) -> f32 {
    let s = safe_scale(scale_factor);
    if !dp.is_finite() {
        0.0
    } else {
        (dp * s).round() / s
    }
}

/// Computes an inset content rectangle `[x, y, width, height]` inside a `(width, height)` box
/// after subtracting a pixel-snapped inset stroke on all four sides.
#[inline]
pub fn inset_rect_dp(width_dp: f32, height_dp: f32, stroke_dp: f32, scale_factor: f32) -> [f32; 4] {
    let b = snap_dp_allow_zero(stroke_dp, scale_factor);
    let inner_w = (width_dp - 2.0 * b).max(0.0);
    let inner_h = (height_dp - 2.0 * b).max(0.0);
    [b, b, inner_w, inner_h]
}

/// Applies a razor-sharp, physical-pixel-snapped **inset** border to `el`.
///
/// Rune's `El::border` draws *inside* the border box by default (matching `box-sizing:
/// border-box`), so adjacent borders never bleed outside layout bounds or blur on fractional DPI.
#[inline]
pub fn apply_inset_border(el: El, width_dp: f32, color: Color, scale_factor: f32) -> El {
    let w = snap_dp_allow_zero(width_dp, scale_factor);
    if w > 0.0 { el.border(w, color) } else { el }
}

/// Applies independent per-side snapped inset borders `[top, right, bottom, left]`.
#[inline]
pub fn apply_inset_border_sides(
    el: El,
    widths_dp: [f32; 4],
    color: Color,
    scale_factor: f32,
) -> El {
    let snapped = widths_dp.map(|w| snap_dp_allow_zero(w, scale_factor));
    el.border_sides(snapped, color)
}

/// Minimum paint-bleed / shadow gutter (in logical `dp`) required for `tier`, always guaranteeing
/// at least `shadow_offset_dp.gutter_min` (`8.0dp`).
///
/// **Shadow-gutter ownership rule (v1.1+):**
/// Outer viewport and floating overlay containers (`app_shell_full`, `modal`, `command_palette`,
/// `bottom_sheet`, `toast`, floating `dropdown` menus, and floating `date_picker` popovers) own
/// paint-bleed gutters. In-flow layout containers (`bento_grid`, `adaptive_grid`) and leaf
/// controls (`text_input`, `progress_bar_solid`, `stacked_progress_bar`, `media_frame`,
/// `accordion`, `empty_state`, `pagination`, `date_picker` triggers) do **not** double-pad with
/// `pr(8).pb(8)` so sibling cards, grids, and inline control rows share pixel-identical right
/// edges and vertical baselines.
#[inline]
pub fn shadow_gutter_dp(skin: &dyn Skin, tier: ElevationTier) -> f32 {
    let offsets = skin.shadow_offsets();
    let tier_off = tier.offset_dp(skin);
    let hover_extra = skin.motion().hover_lift_dp + skin.motion().hover_shadow_expand_dp;
    let stroke_extra = if skin.shadow_policy().outlined_neutral_shadow {
        skin.shadow_policy().neutral_shadow_stroke_dp
    } else {
        0.0
    };
    offsets
        .gutter_min
        .max(tier_off + hover_extra.max(stroke_extra))
}

/// Reserves uniform `>= 8dp` gutter padding around `el` so hard offset shadows and offset
/// double-stroke focus rings are never clipped by scroll/clipped ancestors.
#[inline]
pub fn with_shadow_gutter(el: El, gutter_dp: f32) -> El {
    let g = gutter_dp.max(8.0);
    el.padding(g)
}

/// Reserves right/bottom paint-bleed padding (at least `8dp`) so hard shadows cast toward
/// `(+dx, +dy)` are never sliced off inside a clipped container.
#[inline]
pub fn with_directional_shadow_gutter(el: El, gutter_dp: f32) -> El {
    let g = gutter_dp.max(8.0);
    el.pr(g).pb(g)
}
