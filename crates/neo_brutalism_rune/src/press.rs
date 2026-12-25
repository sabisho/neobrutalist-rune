//! Unified decoupled static-hitbox press-offset wrapper with mechanical `40ms` slam physics.
//!
//! **Neo-Brutalism v3.2 Exact Physics (`motion/motion-and-physics.md`):**
//! - **Rest:** Paint layer `(0dp, 0dp)`; hard shadow visible at `(+tier_offset, +tier_offset)`.
//! - **Hover (Pointer Only, disabled when `hover_none()`):** Paint layer lifts `(-1dp, -1dp)`;
//!   hard shadow expands by `+1dp`.
//! - **Pressed (`40ms` slam, takes priority over Hover):** Paint layer translates
//!   `(+tier_offset, +tier_offset)` flush into its shadow bed (`0dp` visible shadow).
//! - **Release (`60ms`):** Snaps back to resting/hovered position.
//! - **Reduced Motion:** Instant `0ms` snap while preserving displacement & shadow-depth feedback.
//! - **Zero Cursor Flicker:** Hit-test bounds remain strictly locked to the static outer hitbox.

use rune::{Anim, Curve, Cursor, Easing, El, Tx, el};

use crate::elevation::{ElevationTier, ShadowPolarity, hard_shadow_bed, resolve_shadow};
use crate::shaders::disabled_hatch_overlay;
use crate::skin::{Skin, ThemeContext};
use crate::snap::snap_dp_allow_zero;

/// Live interaction flags for a single interactive widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PressState {
    pub hovered: bool,
    pub pressed: bool,
}

impl PressState {
    pub const REST: Self = Self {
        hovered: false,
        pressed: false,
    };

    pub const fn new(hovered: bool, pressed: bool) -> Self {
        Self { hovered, pressed }
    }
}

/// Visual displacement resolved from [`PressState`] (`Pressed` strictly beats `Hover`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedPressPose {
    /// Absolute paint-layer `(x, y)` offset in logical `dp` relative to the static hitbox.
    pub face_offset_dp: f32,
    /// Remaining visible hard-shadow depth in logical `dp` (`0.0` when pressed flush).
    pub visible_shadow_dp: f32,
    /// Transition duration in milliseconds (`0` under Reduced Motion).
    pub duration_ms: u32,
}

/// Resolves exact v3.2 `Rest` / `Hover` / `Pressed` pose with strict `Pressed > Hover > Rest`
/// priority, honoring `hover_none`, `disabled`, `reduced_motion`, and physical pixel snapping.
pub fn resolve_press_pose(
    skin: &dyn Skin,
    ctx: ThemeContext,
    tier: ElevationTier,
    state: PressState,
    disabled: bool,
) -> ResolvedPressPose {
    let motion = skin.motion();
    let tier_off = tier.snapped_offset_dp(skin, ctx.scale_factor);

    if disabled || tier_off <= 0.0 {
        return ResolvedPressPose {
            face_offset_dp: 0.0,
            visible_shadow_dp: 0.0,
            duration_ms: 0,
        };
    }

    if state.pressed {
        // Pressed strictly takes priority over Hover: slams flush into shadow bed (0dp visible).
        return ResolvedPressPose {
            face_offset_dp: tier_off,
            visible_shadow_dp: 0.0,
            duration_ms: motion.effective_ms(motion.press_slam_ms, ctx.reduced_motion),
        };
    }

    if state.hovered && ctx.allow_hover_lift() {
        let lift = snap_dp_allow_zero(motion.hover_lift_dp, ctx.scale_factor);
        return ResolvedPressPose {
            face_offset_dp: -lift,
            visible_shadow_dp: tier_off + lift,
            duration_ms: motion.effective_ms(motion.release_ms, ctx.reduced_motion),
        };
    }

    ResolvedPressPose {
        face_offset_dp: 0.0,
        visible_shadow_dp: tier_off,
        duration_ms: motion.effective_ms(motion.release_ms, ctx.reduced_motion),
    }
}

/// Configuration for [`pressable_surface`] / [`pressable_surface_stateful`].
#[derive(Clone, Debug)]
pub struct PressConfig<'a> {
    pub key: &'a str,
    pub role: &'static str,
    pub label: Option<&'a str>,
    pub tier: ElevationTier,
    pub polarity: ShadowPolarity,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
    pub focusable: bool,
    pub cursor: Cursor,
}

impl<'a> PressConfig<'a> {
    pub const fn new(key: &'a str) -> Self {
        Self {
            key,
            role: "button",
            label: None,
            tier: ElevationTier::Tier1,
            polarity: ShadowPolarity::Neutral,
            hovered: false,
            pressed: false,
            disabled: false,
            focusable: true,
            cursor: Cursor::Pointer,
        }
    }

    pub const fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }

    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub const fn tier(mut self, tier: ElevationTier) -> Self {
        self.tier = tier;
        self
    }

    pub const fn polarity(mut self, polarity: ShadowPolarity) -> Self {
        self.polarity = polarity;
        self
    }

    pub const fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub const fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub const fn state(mut self, st: PressState) -> Self {
        self.hovered = st.hovered;
        self.pressed = st.pressed;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub const fn cursor(mut self, cursor: Cursor) -> Self {
        self.cursor = cursor;
        self
    }
}

/// Computed paint-layer hover-lift and press-slam geometry (pure helper for testing).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressOffsets {
    pub lift_dp: f32,
    pub slam_dp: f32,
    pub pressed_visual_dp: f32,
    pub down_ms: u32,
    pub up_ms: u32,
}

/// Computes exact hover-lift and mechanical press-slam offsets honoring `hover_none`,
/// `disabled`, `reduced_motion`, and physical pixel snapping.
pub fn compute_press_offsets(
    skin: &dyn Skin,
    ctx: ThemeContext,
    tier: ElevationTier,
    hovered: bool,
    disabled: bool,
) -> PressOffsets {
    let motion = skin.motion();
    let tier_off = tier.snapped_offset_dp(skin, ctx.scale_factor);
    let can_lift = hovered && ctx.allow_hover_lift() && !disabled && tier_off > 0.0;
    let lift_mag = if can_lift {
        snap_dp_allow_zero(motion.hover_lift_dp, ctx.scale_factor)
    } else {
        0.0
    };
    let slam_dp = if disabled { 0.0 } else { tier_off + lift_mag };
    let lift_dp = -lift_mag;
    PressOffsets {
        lift_dp,
        slam_dp,
        pressed_visual_dp: lift_dp + slam_dp,
        down_ms: motion.effective_ms(motion.press_slam_ms, ctx.reduced_motion),
        up_ms: motion.effective_ms(motion.release_ms, ctx.reduced_motion),
    }
}

fn anim_from_ms(ms: u32) -> Anim {
    if ms == 0 {
        Anim::INSTANT
    } else {
        Anim::new(Curve::tween(ms as f32 / 1000.0, Easing::EASE_OUT))
    }
}

/// Unified pressable surface using Rune's native `press_group` + `group_press` + explicit
/// `on_pressing_change` state override so `PointerDown` ALWAYS slams flush into the shadow bed
/// (`0dp` visible shadow), `Hover` lifts `(-1dp, -1dp)` on pointer only, and `Reduced Motion`
/// snaps instantaneously in `0ms` while preserving press displacement.
pub fn pressable_surface_stateful<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: PressConfig<'_>,
    face: El,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
    on_hover: impl Fn(&mut S, bool, &mut Tx) + 'static,
    on_pressing: impl Fn(&mut S, bool, &mut Tx) + 'static,
) -> El {
    let resolved = resolve_shadow(skin, cfg.tier, cfg.polarity, ctx.scale_factor);
    let radius = skin.radii().none;
    let pose = resolve_press_pose(
        skin,
        ctx,
        cfg.tier,
        PressState::new(cfg.hovered, cfg.pressed),
        cfg.disabled,
    );
    let motion_anim = anim_from_ms(pose.duration_ms);
    let down_anim = anim_from_ms(skin.motion().effective_ms(
        skin.motion().press_slam_ms,
        ctx.reduced_motion,
    ));
    let up_anim = anim_from_ms(skin.motion().effective_ms(
        skin.motion().release_ms,
        ctx.reduced_motion,
    ));

    // IMPORTANT: Do NOT set `.inert()` on `visual_face`! Rune's `press_down_node` skips
    // `inert()` descendants when driving `group_press` / `press_offset`. Because `visual_face`
    // registers NO `on_press`/`focusable`/`cursor`, all input still lands cleanly on `hitbox`.
    let mut visual_face = face.group_press();
    if cfg.disabled {
        visual_face = visual_face.child(disabled_hatch_overlay(skin));
    } else {
        // Explicit `offset` guarantees exact v3.2 displacement even under Reduced Motion or
        // keyboard Space/Enter activation when driven by `on_pressing_change`.
        let slam_delta = if cfg.pressed {
            0.0
        } else {
            resolved.offset_dp - pose.face_offset_dp
        };
        visual_face = visual_face
            .offset(pose.face_offset_dp, pose.face_offset_dp)
            .offset_motion(motion_anim)
            .press_offset(slam_delta, slam_delta)
            .press_motion(down_anim, up_anim);
    }

    let mut hitbox = el()
        .key(cfg.key)
        .role(cfg.role)
        .press_group()
        .cursor(if cfg.disabled {
            Cursor::NotAllowed
        } else {
            cfg.cursor
        });

    if let Some(label) = cfg.label {
        hitbox = hitbox.label(label);
    }

    if cfg.disabled {
        hitbox = hitbox.focusable(false);
    } else {
        hitbox = hitbox
            .focusable(cfg.focusable)
            .press_on_return()
            .on_hover_change(on_hover)
            .on_pressing_change(on_pressing)
            .on_press(on_press);
    }

    if !cfg.disabled && resolved.offset_dp > 0.0 {
        hitbox
            .child(hard_shadow_bed(resolved, radius, ctx.scale_factor))
            .child(visual_face)
    } else {
        hitbox.child(visual_face)
    }
}

/// Zero-state pressable surface driven purely by Rune's retained `press_group` + `group_press` +
/// `press_offset` (`40ms` slam into the shadow bed, `60ms` snap-back) and `hover_group` hooks —
/// zero app-level `btn_states`, zero `on_hover_change` / `on_pressing_change`, and zero `view()`
/// diffs on hover or press.
///
/// Note on Rune `fe9b5cf`: `rune-el` exposes native zero-state `press_offset` for mechanical press
/// slam and `group_fill`/`group_border`/`press_fill`/`press_border` for hover/press styling, but
/// has no `hover_offset(dx, dy)` / `group_hover_offset(dx, dy)`. Callers that explicitly want
/// v3.2 `(-1dp, -1dp)` hover-lift translation can opt in to [`pressable_surface_stateful`].
pub fn pressable_surface_native<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: PressConfig<'_>,
    face: El,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let resolved = resolve_shadow(skin, cfg.tier, cfg.polarity, ctx.scale_factor);
    let radius = skin.radii().none;
    let down_anim = anim_from_ms(skin.motion().effective_ms(
        skin.motion().press_slam_ms,
        ctx.reduced_motion,
    ));
    let up_anim = anim_from_ms(skin.motion().effective_ms(
        skin.motion().release_ms,
        ctx.reduced_motion,
    ));

    // Do NOT set `.inert()` on `visual_face` — Rune's `press_down_node` skips inert descendants
    // when driving `group_press` / `press_offset`.
    let mut visual_face = face.group_press();
    if cfg.disabled {
        visual_face = visual_face.child(disabled_hatch_overlay(skin));
    } else if resolved.offset_dp > 0.0 {
        visual_face = visual_face
            .press_offset(resolved.offset_dp, resolved.offset_dp)
            .press_motion(down_anim, up_anim);
    }

    let mut hitbox = el()
        .key(cfg.key)
        .role(cfg.role)
        .hover_group()
        .press_group()
        .cursor(if cfg.disabled {
            Cursor::NotAllowed
        } else {
            cfg.cursor
        });

    if let Some(label) = cfg.label {
        hitbox = hitbox.label(label);
    }

    if cfg.disabled {
        hitbox = hitbox.focusable(false);
    } else {
        hitbox = hitbox.focusable(cfg.focusable).press_on_return().on_press(on_press);
    }

    if !cfg.disabled && resolved.offset_dp > 0.0 {
        hitbox
            .child(hard_shadow_bed(resolved, radius, ctx.scale_factor))
            .child(visual_face)
    } else {
        hitbox.child(visual_face)
    }
}

/// Convenience wrapper for callers that track hover state (or rely on Rune's built-in
/// `group_press` + `press_offset` for press slam).
pub fn pressable_surface<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: PressConfig<'_>,
    face: El,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
    on_hover: impl Fn(&mut S, bool, &mut Tx) + 'static,
) -> El {
    pressable_surface_stateful(skin, ctx, cfg, face, on_press, on_hover, |_, _, _| {})
}
