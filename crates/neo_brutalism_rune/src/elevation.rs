//! 5-tier hard-edge elevation scale and non-merging Dark Mode shadow polarity renderer.
//!
//! All shadows are **`0dp` blur hard offset rectangles** — zero drop-shadow blur, zero gradients.
//!
//! Dark Mode warm-stone shadow & border invariants:
//! - Mirrors Light Mode's `border == shadow` rule using muted warm-stone `#827F77` across
//!   `border.strong`, `shadow.card_fill`, and `shadow.accent_fill` (`outlined_neutral_shadow = false`)
//!   on `#16161A` canvas (`#52504A` dot-grid) and `#222228` cards (`4.51:1` shadow contrast,
//!   zero pure-white glare, zero black-border moat).

use rune::{Color, El, el};

use crate::skin::Skin;
use crate::snap::{apply_inset_border, snap_dp_allow_zero};

/// Five-tier elevation scale matching `foundations/elevation-and-layers.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ElevationTier {
    /// `0dp` — Flat canvas, latched/active tabs, active pagination page, depressed controls.
    Tier0,
    /// `3dp` — Standard interactive controls (`Button`, `TextInput`, `ProgressBar`, `Badge`).
    Tier1,
    /// `4dp` — `Card`, `StatCard`, `DataTable`, `Accordion`, `MediaFrame`, Bento panels.
    #[default]
    Tier2,
    /// `6dp` — Popovers & menus (`Dropdown`, `Tooltip`, chart tooltips, `DatePicker` popover).
    Tier3,
    /// `8dp` — Top-level overlays (`Modal`, `CommandPalette`, `BottomSheet`, `Toast`).
    Tier4,
}

impl ElevationTier {
    /// Looks up the raw logical `dp` offset from the active [`Skin`].
    #[inline]
    pub fn offset_dp(self, skin: &dyn Skin) -> f32 {
        let s = skin.shadow_offsets();
        match self {
            Self::Tier0 => s.tier_0,
            Self::Tier1 => s.tier_1,
            Self::Tier2 => s.tier_2,
            Self::Tier3 => s.tier_3,
            Self::Tier4 => s.tier_4,
        }
    }

    /// Physical-pixel-snapped offset in logical `dp` (preserving `0.0` for `Tier0`).
    #[inline]
    pub fn snapped_offset_dp(self, skin: &dyn Skin, scale_factor: f32) -> f32 {
        snap_dp_allow_zero(self.offset_dp(skin), scale_factor)
    }
}

/// Shadow & border polarity distinguishing neutral containers from bright pop-art accent controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShadowPolarity {
    /// Neutral containers (`Card`, `StatCard::Neutral`, `DataTable`, `Modal`, `Dropdown`).
    /// Receives an outlined `2dp` stroke in Dark Mode so black shadows never disappear into `#121212`.
    #[default]
    Neutral,
    /// High-chroma accent surfaces (`Button::Primary`, `StatCard::AccentHero`, active states).
    /// Always pairs with `text.on_accent` (`#000000`) border and `shadow.accent_fill`.
    Accent,
}

/// Resolved, pixel-snapped hard shadow geometry and colors ready to paint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedShadow {
    pub offset_dp: f32,
    pub fill: Color,
    /// Optional inset outline rendered on the shadow rectangle (Dark Mode neutral polarity).
    pub stroke: Option<(f32, Color)>,
    /// Matching border color for the elevated face element itself.
    pub face_border_color: Color,
}

/// Resolves exact hard-shadow colors, Dark Mode outline stroke, and face border color from `skin`.
pub fn resolve_shadow(
    skin: &dyn Skin,
    tier: ElevationTier,
    polarity: ShadowPolarity,
    scale_factor: f32,
) -> ResolvedShadow {
    let c = skin.colors();
    let policy = skin.shadow_policy();
    let offset_dp = tier.snapped_offset_dp(skin, scale_factor);

    match polarity {
        ShadowPolarity::Neutral => {
            let stroke = if offset_dp > 0.0 && policy.outlined_neutral_shadow {
                let w = snap_dp_allow_zero(policy.neutral_shadow_stroke_dp, scale_factor);
                (w > 0.0).then_some((w, c.shadow_card_stroke))
            } else {
                None
            };
            ResolvedShadow {
                offset_dp,
                fill: c.shadow_card_fill,
                stroke,
                face_border_color: c.border_strong,
            }
        }
        ShadowPolarity::Accent => ResolvedShadow {
            offset_dp,
            fill: c.shadow_accent_fill,
            stroke: None,
            // Matches `#000000` in Light Mode (unchanged) and muted slate `#6E6E80` in Dark Mode
            // so accent cards never show a black-border moat slicing them from their shadow.
            face_border_color: c.border_strong,
        },
    }
}

/// Builds a razor-sharp `0dp`-blur hard shadow bed positioned at `(+offset, +offset)`.
///
/// Always `.inert()` so shadows never intercept pointer events or steal focus.
pub fn hard_shadow_bed(resolved: ResolvedShadow, radius_dp: f32, scale_factor: f32) -> El {
    let base = el()
        .absolute(resolved.offset_dp, resolved.offset_dp)
        .w_full()
        .h_full()
        .radius(radius_dp)
        .inert()
        .fill(resolved.fill);
    if let Some((stroke_w, stroke_color)) = resolved.stroke {
        apply_inset_border(base, stroke_w, stroke_color, scale_factor)
    } else {
        base
    }
}

/// Wraps `face` inside a static container with its hard-edge offset shadow bed underneath.
///
/// Note: callers placing this inside a clipped or scrollable container should reserve at least
/// `crate::snap::shadow_gutter_dp(skin, tier)` (`>= 8dp`) of paint-bleed padding.
pub fn elevated_surface(
    skin: &dyn Skin,
    tier: ElevationTier,
    polarity: ShadowPolarity,
    scale_factor: f32,
    face: El,
) -> El {
    let resolved = resolve_shadow(skin, tier, polarity, scale_factor);
    let radius = skin.radii().none;
    let container = el();
    if resolved.offset_dp > 0.0 {
        container
            .child(hard_shadow_bed(resolved, radius, scale_factor))
            .child(face)
    } else {
        container.child(face)
    }
}
