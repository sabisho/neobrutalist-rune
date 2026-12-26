//! Core layout surface & input controls:
//! `#4 Card`, `#5 Button`, `#6 TextInput`, `#7 Switch`, `#8 Checkbox`, `#9 Radio`, `#10 Slider`,
//! `#11 Dropdown`, plus shared double-stroke offset `focus-visible` ring helper.

use rune::{
    Align, Color, Cursor, Drag, El, Key, KeyEvent, LineCap, Phase, Shape, Side, TextEdit, Tx, col,
    el, row, text,
};

use crate::elevation::{ElevationTier, ShadowPolarity, elevated_surface, resolve_shadow};
use crate::press::{PressConfig, pressable_surface_native, pressable_surface_stateful};
use crate::shaders::disabled_hatch_overlay;
use crate::skin::{
    Skin, ThemeContext, tonal_hover_accent, tonal_hover_danger, tonal_hover_surface,
};
use crate::snap::{
    apply_inset_border, apply_inset_border_sides, shadow_gutter_dp, snap_dp,
    with_directional_shadow_gutter,
};

/// Applies Neo-Brutalism's offset double-stroke keyboard focus ring (`focus.ring_outer` +
/// `focus.ring_inner`) outside the control's border on `:focus-visible`.
#[inline]
pub fn apply_focus_ring(el: El, skin: &dyn Skin, scale_factor: f32) -> El {
    let c = skin.colors();
    let w = snap_dp(2.0, scale_factor);
    let offset = snap_dp(2.0, scale_factor);
    el.focus_ring(w, offset, c.focus_ring_outer)
        .focus_border(c.focus_ring_inner)
}

/// Applies an **inset** Neo-Brutalist keyboard focus ring strictly inside a control's bounds
/// (clearing an enclosing container's `2.5dp` outer border) so full-width flush rows inside
/// bordered menus, modals, or tables never bleed outside or get sliced by outer borders.
#[inline]
pub fn apply_inset_focus_ring(el: El, skin: &dyn Skin, scale_factor: f32) -> El {
    let c = skin.colors();
    let w = snap_dp(2.0, scale_factor);
    let clearance = snap_dp(skin.border_widths().strong, scale_factor);
    el.focus_ring(w, -(clearance + w), c.focus_ring_outer)
}

// ============================================================================
// #4 Card
// ============================================================================

/// Configuration for [`card`].
#[derive(Clone, Copy, Debug)]
pub struct CardConfig {
    pub padding_dp: f32,
    pub tier: ElevationTier,
    pub polarity: ShadowPolarity,
    pub accent_fill: bool,
}

impl CardConfig {
    pub fn default_card(skin: &dyn Skin) -> Self {
        Self {
            padding_dp: skin.spacing().s4,
            tier: ElevationTier::Tier2,
            polarity: ShadowPolarity::Neutral,
            accent_fill: false,
        }
    }

    /// Dashboard panel preset (`20dp` minimum internal air per `dashboard-design-guide.md`).
    pub fn dashboard(skin: &dyn Skin) -> Self {
        Self {
            padding_dp: skin.dashboard().stat_card_padding,
            tier: ElevationTier::Tier2,
            polarity: ShadowPolarity::Neutral,
            accent_fill: false,
        }
    }

    pub const fn padding(mut self, dp: f32) -> Self {
        self.padding_dp = dp;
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

    pub const fn accent_fill(mut self, on: bool) -> Self {
        self.accent_fill = on;
        if on {
            self.polarity = ShadowPolarity::Accent;
        }
        self
    }
}

/// `#4 Card` — Primary bordered surface container (`2.5dp` `border.strong`, `0dp` radius,
/// `Tier 2` hard offset shadow outlined in Dark Mode).
pub fn card(skin: &dyn Skin, ctx: ThemeContext, cfg: CardConfig, child: El) -> El {
    let c = skin.colors();
    let b = skin.border_widths();
    let resolved = resolve_shadow(skin, cfg.tier, cfg.polarity, ctx.scale_factor);
    let fill = if cfg.accent_fill {
        c.accent_primary
    } else {
        c.surface_card
    };
    let face = apply_inset_border(
        col()
            .w_full()
            .h_full()
            .padding(cfg.padding_dp)
            .fill(fill)
            .child(child),
        b.strong,
        resolved.face_border_color,
        ctx.scale_factor,
    );
    elevated_surface(skin, cfg.tier, cfg.polarity, ctx.scale_factor, face)
}

// ============================================================================
// #5 Button
// ============================================================================

/// Visual variants for [`button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Ghost,
    Icon,
}

/// Configuration for [`button`].
pub struct ButtonConfig<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub variant: ButtonVariant,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
    pub loading: bool,
    pub full_width: bool,
    pub icon: Option<&'a str>,
    /// Optional custom vector `Shape` / `El` icon rendered instead of `icon` when not loading.
    pub icon_el: Option<El>,
}

impl<'a> std::fmt::Debug for ButtonConfig<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ButtonConfig")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("variant", &self.variant)
            .field("hovered", &self.hovered)
            .field("pressed", &self.pressed)
            .field("disabled", &self.disabled)
            .field("loading", &self.loading)
            .field("full_width", &self.full_width)
            .field("icon", &self.icon)
            .field("has_icon_el", &self.icon_el.is_some())
            .finish()
    }
}

impl<'a> ButtonConfig<'a> {
    pub const fn new(key: &'a str, label: &'a str) -> Self {
        Self {
            key,
            label,
            variant: ButtonVariant::Primary,
            hovered: false,
            pressed: false,
            disabled: false,
            loading: false,
            full_width: false,
            icon: None,
            icon_el: None,
        }
    }

    pub const fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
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

    pub const fn state(mut self, st: crate::press::PressState) -> Self {
        self.hovered = st.hovered;
        self.pressed = st.pressed;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Stretches the button face and hitbox to fill the parent width instead of `.self_start()`.
    pub const fn full_width(mut self, on: bool) -> Self {
        self.full_width = on;
        self
    }

    pub const fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a custom vector `Shape` / `El` icon slot (takes precedence over [`Self::icon`]).
    pub fn icon_el(mut self, icon: El) -> Self {
        self.icon_el = Some(icon);
        self
    }
}

/// `#5 Button` — Static-hitbox mechanical button with unified `PressState` physics
/// (`Hover (-1dp, -1dp)` expanding shadow `+1dp`; `Pressed (+tier, +tier)` slamming flush to `0dp`
/// shadow in `40ms`, taking strict priority over `Hover`).
pub fn button_stateful<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: ButtonConfig<'_>,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
    on_hover: impl Fn(&mut S, bool, &mut Tx) + 'static,
    on_pressing: impl Fn(&mut S, bool, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let is_disabled = cfg.disabled || cfg.loading;
    let is_ghost = cfg.variant == ButtonVariant::Ghost;
    let polarity = match cfg.variant {
        ButtonVariant::Primary | ButtonVariant::Destructive => ShadowPolarity::Accent,
        _ => ShadowPolarity::Neutral,
    };
    let tier = if is_ghost {
        ElevationTier::Tier0
    } else {
        ElevationTier::Tier1
    };
    let (fill, fg, border_c) = if is_disabled {
        (c.surface_subtle, c.text_muted, c.border_strong)
    } else {
        match cfg.variant {
            ButtonVariant::Primary => (c.accent_primary, c.text_on_accent, c.border_strong),
            ButtonVariant::Secondary | ButtonVariant::Icon => {
                (c.surface_card, c.text_primary, c.border_strong)
            }
            ButtonVariant::Destructive => (c.status_danger, c.text_on_accent, c.border_strong),
            ButtonVariant::Ghost => (
                if cfg.hovered && ctx.allow_hover_lift() {
                    c.surface_subtle
                } else {
                    Color::TRANSPARENT
                },
                c.text_primary,
                if cfg.hovered && ctx.allow_hover_lift() {
                    c.border_strong
                } else {
                    Color::TRANSPARENT
                },
            ),
        }
    };

    let min_h = ctx.min_hit_target_dp().max(40.0);
    let content = match cfg.variant {
        ButtonVariant::Icon => {
            let icon_content = if cfg.loading {
                text("...")
                    .single_line()
                    .font(t.mono_md.to_text_style())
                    .color(fg)
            } else if let Some(icon_el) = cfg.icon_el {
                icon_el
            } else {
                text(cfg.icon.unwrap_or(cfg.label))
                    .single_line()
                    .font(t.mono_md.to_text_style())
                    .color(fg)
            };
            el().size(min_h, min_h).center().fill(fill).child(icon_content)
        }
        _ => {
            let mut r = row()
                .min_h(min_h)
                .max_w_full()
                .px(if cfg.variant == ButtonVariant::Ghost {
                    10.0
                } else {
                    16.0
                })
                .gap(8.0)
                .center()
                .clip_x()
                .fill(fill);
            if cfg.loading {
                r = r.child(
                    text("...")
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg),
                );
            } else if let Some(icon_el) = cfg.icon_el {
                r = r.child(icon_el);
            } else if let Some(icon) = cfg.icon {
                r = r.child(
                    text(icon)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg),
                );
            }
            r.child(
                text(if cfg.loading { "Loading" } else { cfg.label })
                    .single_line()
                    .font(t.label_md.to_text_style())
                    .color(fg),
            )
        }
    };

    let mut face = if border_c == Color::TRANSPARENT {
        content
    } else {
        apply_inset_border(content, b.strong, border_c, ctx.scale_factor)
    };
    if cfg.full_width {
        face = face.w_full();
    }

    let mut wrapped = pressable_surface_stateful(
        skin,
        ctx,
        PressConfig::new(cfg.key)
            .label(cfg.label)
            .tier(tier)
            .polarity(polarity)
            .hovered(cfg.hovered)
            .pressed(cfg.pressed)
            .disabled(is_disabled),
        face,
        on_press,
        on_hover,
        on_pressing,
    );
    if cfg.full_width {
        wrapped = wrapped.w_full();
        apply_focus_ring(wrapped, skin, ctx.scale_factor)
    } else {
        apply_focus_ring(wrapped, skin, ctx.scale_factor).self_start()
    }
}

/// `#5 Button` — Zero-state retained mechanical button driven purely by Rune's native
/// `hover_group` + `press_group` + `group_press` + `press_offset` (`40ms` slam flush into the
/// shadow bed, `60ms` snap-back). Uses tonal, family-consistent hover fills and `border.strong`
/// consistently across both themes (zero rainbow meaning swaps, zero app `State`).
pub fn button<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: ButtonConfig<'_>,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let is_disabled = cfg.disabled || cfg.loading;
    let is_ghost = cfg.variant == ButtonVariant::Ghost;
    let polarity = match cfg.variant {
        ButtonVariant::Primary | ButtonVariant::Destructive => ShadowPolarity::Accent,
        _ => ShadowPolarity::Neutral,
    };
    let tier = if is_ghost {
        ElevationTier::Tier0
    } else {
        ElevationTier::Tier1
    };
    let (fill, fg, border_c, hover_fill, hover_fg, hover_border) = if is_disabled {
        (
            c.surface_subtle,
            c.text_muted,
            c.border_strong,
            None,
            None,
            None,
        )
    } else {
        match cfg.variant {
            ButtonVariant::Primary => (
                c.accent_primary,
                c.text_on_accent,
                c.border_strong,
                Some(tonal_hover_accent(skin)),
                Some(c.text_on_accent),
                Some(c.border_strong),
            ),
            ButtonVariant::Secondary | ButtonVariant::Icon => (
                c.surface_card,
                c.text_primary,
                c.border_strong,
                Some(tonal_hover_surface(skin)),
                Some(c.text_primary),
                Some(c.border_strong),
            ),
            ButtonVariant::Destructive => (
                c.status_danger,
                c.text_on_accent,
                c.border_strong,
                Some(tonal_hover_danger(skin)),
                Some(c.text_on_accent),
                Some(c.border_strong),
            ),
            ButtonVariant::Ghost => (
                Color::TRANSPARENT,
                c.text_primary,
                Color::TRANSPARENT,
                Some(tonal_hover_surface(skin)),
                Some(c.text_primary),
                Some(c.border_strong),
            ),
        }
    };

    let apply_hover_fg = |label_el: El| -> El {
        if !is_disabled
            && ctx.allow_hover_lift()
            && let Some(hfg) = hover_fg
        {
            return label_el.group_color(hfg);
        }
        label_el
    };

    let min_h = ctx.min_hit_target_dp().max(40.0);
    let mut inner = match cfg.variant {
        ButtonVariant::Icon => {
            let icon_content = if cfg.loading {
                apply_hover_fg(
                    text("...")
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg),
                )
            } else if let Some(icon_el) = cfg.icon_el {
                icon_el
            } else {
                apply_hover_fg(
                    text(cfg.icon.unwrap_or(cfg.label))
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg),
                )
            };
            el().size(min_h, min_h).center().fill(fill).child(icon_content)
        }
        _ => {
            let mut r = row()
                .min_h(min_h)
                .max_w_full()
                .px(if is_ghost { 10.0 } else { 16.0 })
                .gap(8.0)
                .center()
                .clip_x()
                .fill(fill);
            if cfg.loading {
                r = r.child(apply_hover_fg(
                    text("...")
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg),
                ));
            } else if let Some(icon_el) = cfg.icon_el {
                r = r.child(icon_el);
            } else if let Some(icon) = cfg.icon {
                r = r.child(apply_hover_fg(
                    text(icon)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg),
                ));
            }
            r.child(apply_hover_fg(
                text(if cfg.loading { "Loading" } else { cfg.label })
                    .single_line()
                    .font(t.label_md.to_text_style())
                    .color(fg),
            ))
        }
    };

    if !is_disabled && ctx.allow_hover_lift() {
        if let Some(hf) = hover_fill {
            inner = inner.group_fill(hf);
        }
        if let Some(hb) = hover_border {
            inner = inner.group_border(hb);
        }
    }
    if cfg.full_width {
        inner = inner.w_full();
    }

    let face = if border_c == Color::TRANSPARENT && hover_border.is_none() {
        inner
    } else {
        apply_inset_border(inner, b.strong, border_c, ctx.scale_factor)
    };

    let mut wrapped = pressable_surface_native(
        skin,
        ctx,
        PressConfig::new(cfg.key)
            .label(cfg.label)
            .tier(tier)
            .polarity(polarity)
            .disabled(is_disabled),
        face,
        on_press,
    );
    if cfg.full_width {
        wrapped = wrapped.w_full();
        apply_focus_ring(wrapped, skin, ctx.scale_factor)
    } else {
        apply_focus_ring(wrapped, skin, ctx.scale_factor).self_start()
    }
}

// ============================================================================
// #6 TextInput
// ============================================================================

/// Configuration for [`text_input`].
#[derive(Clone, Copy, Debug)]
pub struct TextInputConfig<'a> {
    pub key: &'a str,
    pub label: Option<&'a str>,
    pub placeholder: &'a str,
    pub helper: Option<&'a str>,
    pub error: Option<&'a str>,
    pub disabled: bool,
    pub multiline: bool,
}

impl<'a> TextInputConfig<'a> {
    pub const fn new(key: &'a str, placeholder: &'a str) -> Self {
        Self {
            key,
            label: None,
            placeholder,
            helper: None,
            error: None,
            disabled: false,
            multiline: false,
        }
    }

    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub const fn helper(mut self, helper: &'a str) -> Self {
        self.helper = Some(helper);
        self
    }

    pub const fn error(mut self, error: &'a str) -> Self {
        self.error = Some(error);
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }
}

/// `#6 TextInput` — Single-line or multi-line native Rune `TextEdit` field with `2.5dp` border,
/// `Tier 1` shadow, `Error` state border + message, and GPU `Hatch` when disabled.
pub fn text_input<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: TextInputConfig<'_>,
    edit: &TextEdit,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let has_error = cfg.error.is_some();
    let border_c = if has_error {
        c.status_danger
    } else {
        c.border_strong
    };
    let fill = if cfg.disabled {
        c.surface_subtle
    } else {
        c.surface_card
    };

    let min_h = if cfg.multiline {
        92.0
    } else {
        ctx.min_hit_target_dp().max(40.0)
    };

    let sel_bg = if skin.mode().is_dark() {
        // Rune fe9b5cf exposes `selection_color` without a separate `selection_text_color`,
        // so keep Dark Mode selection readable against `#E6E4DC` foreground text.
        c.surface_subtle
    } else {
        c.accent_primary
    };
    let mut field = rune::text_input(edit, t.body_md.to_text_style())
        .key(cfg.key)
        .w_full()
        .min_h(min_h)
        .px(sp.s3)
        .py(sp.s2)
        .fill(fill)
        .color(if cfg.disabled {
            c.text_muted
        } else {
            c.text_primary
        })
        .caret_color(c.text_primary)
        .selection_color(sel_bg)
        .placeholder(cfg.placeholder, c.text_muted)
        .cursor(if cfg.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Text
        });

    if !cfg.disabled {
        if let Some(lbl) = cfg.label {
            field = field.label(lbl);
        } else {
            field = field.label(cfg.placeholder);
        }
        field = field.focusable(true).on_edit(lens);
        if !cfg.multiline {
            field = field.single_line();
        }
        field = apply_focus_ring(field, skin, ctx.scale_factor);
    } else {
        field = field
            .disabled(true)
            .focusable(false)
            .no_focus_ring()
            .child(disabled_hatch_overlay(skin));
    }

    let bordered = apply_inset_border(field, b.strong, border_c, ctx.scale_factor);
    let elevated = elevated_surface(
        skin,
        ElevationTier::Tier1,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
        bordered,
    )
    .w_full();

    let mut stack = col().w_full().gap(sp.s1);
    if let Some(label) = cfg.label {
        stack = stack.child(
            text(t.label_sm.format_text(label))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        );
    }
    // No inner `pr(8).pb(8)` gutter so `row().center_y()` aligns `text_input`, `button`,
    // and `dropdown` on identical top/bottom border baselines.
    stack = stack.child(elevated);
    if let Some(err) = cfg.error {
        stack = stack.child(
            el().pt(3.0).child(
                text(err)
                    .font(t.body_sm.to_text_style())
                    .color(c.status_danger),
            ),
        );
    } else if let Some(helper) = cfg.helper {
        stack = stack.child(
            el().pt(3.0).child(
                text(helper)
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            ),
        );
    }
    stack
}

// ============================================================================
// #7 Switch
// ============================================================================

/// `#7 Switch` — Chunky `48dp × 26dp` `0dp`-radius mechanical toggle switch (`80ms` slide).
pub fn switch<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    label: &str,
    on: bool,
    disabled: bool,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let track_w = 48.0;
    let track_h = 26.0;
    let thumb_size = 18.0;
    let thumb_x = if on {
        track_w - thumb_size - 4.0
    } else {
        4.0
    };
    let track_fill = if disabled {
        c.surface_subtle
    } else if on {
        c.accent_primary
    } else {
        c.surface_card
    };
    let border_c = c.border_strong;

    let thumb = apply_inset_border(
        el().key(format!("{key}-thumb"))
            .size(thumb_size, thumb_size)
            .absolute(thumb_x, 4.0)
            .fill(if disabled {
                c.surface_subtle
            } else {
                c.surface_card
            })
            .offset_motion(if ctx.reduced_motion {
                rune::Anim::INSTANT
            } else {
                rune::Anim::new(rune::Curve::tween(0.08, rune::Easing::EASE_OUT))
            }),
        b.standard,
        border_c,
        ctx.scale_factor,
    );

    let mut track = el()
        .size(track_w, track_h)
        .fill(track_fill)
        .child(thumb);
    if disabled {
        track = track.child(disabled_hatch_overlay(skin));
    }
    track = apply_inset_border(track, b.strong, border_c, ctx.scale_factor);

    let mut hit = row()
        .key(key)
        .role("switch")
        .label(label)
        .checked(on)
        .min_h(ctx.min_hit_target_dp().max(track_h))
        .gap(10.0)
        .center_y()
        .cursor(if disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        })
        .child(track)
        .child(
            text(label)
                .font(t.label_md.to_text_style())
                .color(if disabled {
                    c.text_muted
                } else {
                    c.text_primary
                }),
        );

    if !disabled {
        hit = apply_focus_ring(
            hit.focusable(true).press_on_return().on_press(on_toggle),
            skin,
            ctx.scale_factor,
        );
    }
    hit
}

// ============================================================================
// #8 Checkbox (with Indeterminate)
// ============================================================================

/// Tri-state for [`checkbox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

impl CheckState {
    pub const fn is_checked(self) -> bool {
        matches!(self, Self::Checked)
    }

    /// Standard click transition (`Indeterminate` resolves to `Checked`).
    pub const fn toggled(self) -> Self {
        match self {
            Self::Checked => Self::Unchecked,
            Self::Unchecked | Self::Indeterminate => Self::Checked,
        }
    }
}

/// `#8 Checkbox` — `22dp × 22dp` visual square (expanded to `>= 48dp` touch hitbox when
/// `hover_none()`), supporting `Checked`, `Unchecked`, `Indeterminate`, and `Disabled` hatch.
pub fn checkbox<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    label: &str,
    state: CheckState,
    disabled: bool,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let filled = matches!(state, CheckState::Checked | CheckState::Indeterminate);
    let box_fill = if disabled {
        c.surface_subtle
    } else if filled {
        c.accent_primary
    } else {
        c.surface_card
    };
    let ink = if disabled {
        c.text_muted
    } else if filled {
        c.text_on_accent
    } else {
        c.border_strong
    };

    let mark = match state {
        CheckState::Unchecked => Shape::new().view_box(22.0, 22.0),
        CheckState::Checked => Shape::new()
            .stroke(
                vec![[5.0, 11.5], [9.5, 16.0], [17.0, 6.5]],
                2.8,
                ink,
            )
            .view_box(22.0, 22.0),
        CheckState::Indeterminate => Shape::new()
            .line([5.0, 11.0], [17.0, 11.0], 2.8, LineCap::Butt, ink)
            .view_box(22.0, 22.0),
    };

    let mut square = el().size(22.0, 22.0).fill(box_fill).shape(mark);
    if disabled {
        square = square.child(disabled_hatch_overlay(skin));
    }
    square = apply_inset_border(square, b.strong, ink, ctx.scale_factor);

    let min_hit = if ctx.touch_controls || ctx.hover_none {
        48.0
    } else {
        28.0
    };
    let mut hit = row()
        .key(key)
        .role("checkbox")
        .label(label)
        .checked(state.is_checked())
        .min_w(min_hit)
        .min_h(min_hit)
        .gap(10.0)
        .center_y()
        .cursor(if disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        })
        .child(square)
        .child(
            text(label)
                .font(t.body_md.to_text_style())
                .color(if disabled {
                    c.text_muted
                } else {
                    c.text_primary
                }),
        );

    if !disabled {
        hit = apply_focus_ring(
            hit.focusable(true).press_on_return().on_press(on_toggle),
            skin,
            ctx.scale_factor,
        );
    }
    hit
}

// ============================================================================
// #9 Radio
// ============================================================================

/// `#9 Radio` — `22dp × 22dp` bordered square radio control with crisp solid inner core.
pub fn radio<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    label: &str,
    selected: bool,
    disabled: bool,
    on_select: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let outer_fill = if disabled {
        c.surface_subtle
    } else {
        c.surface_card
    };
    let border_c = if disabled {
        c.text_muted
    } else {
        c.border_strong
    };

    let mut box_el = el().size(22.0, 22.0).center().fill(outer_fill);
    if selected {
        box_el = box_el.child(el().size(10.0, 10.0).fill(if disabled {
            c.text_muted
        } else {
            c.accent_primary
        }).border(
            snap_dp(1.5, ctx.scale_factor),
            if disabled {
                c.text_muted
            } else {
                c.text_on_accent
            },
        ));
    }
    if disabled {
        box_el = box_el.child(disabled_hatch_overlay(skin));
    }
    box_el = apply_inset_border(box_el, b.strong, border_c, ctx.scale_factor);

    let min_hit = if ctx.touch_controls || ctx.hover_none {
        48.0
    } else {
        28.0
    };
    let mut hit = row()
        .key(key)
        .role("radio")
        .label(label)
        .checked(selected)
        .min_w(min_hit)
        .min_h(min_hit)
        .gap(10.0)
        .center_y()
        .cursor(if disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        })
        .child(box_el)
        .child(
            text(label)
                .font(t.body_md.to_text_style())
                .color(if disabled {
                    c.text_muted
                } else {
                    c.text_primary
                }),
        );

    if !disabled {
        hit = apply_focus_ring(
            hit.focusable(true).press_on_return().on_press(on_select),
            skin,
            ctx.scale_factor,
        );
    }
    hit
}

// ============================================================================
// #10 Slider
// ============================================================================

/// Pure helper clamping a slider value ratio `0.0..=1.0` from `(pos_x, track_width)`.
#[inline]
pub fn slider_ratio_from_x(pos_x: f32, track_width: f32) -> f32 {
    if !pos_x.is_finite() || !track_width.is_finite() || track_width <= 0.0 {
        return 0.0;
    }
    (pos_x / track_width).clamp(0.0, 1.0)
}

/// Pure helper mapping pointer `pos_x` against the thumb's actual travel range
/// `[thumb_w * 0.5, track_width - thumb_w * 0.5]` so the thumb center tracks the pointer exactly.
#[inline]
pub fn slider_ratio_from_x_with_thumb(pos_x: f32, track_width: f32, thumb_w: f32) -> f32 {
    if !pos_x.is_finite() || !track_width.is_finite() || !thumb_w.is_finite() || track_width <= 0.0 {
        return 0.0;
    }
    let usable = track_width - thumb_w.max(0.0);
    if usable <= 0.0 {
        return slider_ratio_from_x(pos_x, track_width);
    }
    ((pos_x - thumb_w.max(0.0) * 0.5) / usable).clamp(0.0, 1.0)
}

/// `#10 Slider` — `8dp` bordered track with `accent.primary` active fill and `20dp × 24dp` square
/// bordered thumb (`Tier 1` shadow, `Grab`/`Grabbing` cursor, keyboard `ArrowLeft`/`ArrowRight`).
#[allow(clippy::too_many_arguments)]
pub fn slider<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    label: &str,
    value: f32,
    width_dp: f32,
    disabled: bool,
    on_change: impl Fn(&mut S, f32, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let clamped = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_w = 20.0;
    let thumb_h = 24.0;
    let max_track_w = (ctx.viewport_size.0 - 120.0).max(80.0);
    let eff_width = if width_dp.is_finite() {
        width_dp.max(thumb_w).min(max_track_w)
    } else {
        max_track_w.min(200.0)
    };
    let usable = (eff_width - thumb_w).max(1.0);
    let thumb_x = clamped * usable;
    let fill_w = (thumb_x + thumb_w * 0.5).clamp(0.0, eff_width);

    let active_fill = if disabled {
        c.surface_subtle
    } else {
        c.accent_primary
    };
    let mut track = el()
        .w(eff_width)
        .h(10.0)
        .absolute(0.0, (thumb_h - 10.0) * 0.5)
        .fill(c.viz_track_bg)
        .child(el().w(fill_w).h_full().fill(active_fill));
    if disabled {
        track = track.child(disabled_hatch_overlay(skin));
    }
    track = apply_inset_border(track, b.standard, c.border_strong, ctx.scale_factor);

    let thumb_resolved = resolve_shadow(
        skin,
        ElevationTier::Tier1,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
    );
    let thumb_face = apply_inset_border(
        el().size(thumb_w, thumb_h)
            .inert()
            .fill(if disabled {
                c.surface_subtle
            } else {
                c.surface_card
            }),
        b.strong,
        thumb_resolved.face_border_color,
        ctx.scale_factor,
    );
    let thumb = el()
        .absolute(thumb_x, 0.0)
        .size(thumb_w, thumb_h)
        .inert()
        .child(elevated_surface(
            skin,
            ElevationTier::Tier1,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            thumb_face,
        ));

    let mut hit = el()
        .key(key)
        .role("slider")
        .label(label)
        .size(eff_width, thumb_h.max(if ctx.hover_none { 48.0 } else { 28.0 }))
        .cursor(if disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Grab
        })
        .child(track)
        .child(thumb);

    if !disabled {
        let on_drag = on_change.clone();
        let on_key_cb = on_change;
        hit = apply_focus_ring(
            hit.focusable(true)
                .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
                    let active_drag = matches!(drag.phase, Phase::Down | Phase::Move)
                        && !drag.cancelled
                        && !drag.escaped;
                    tx.set_cursor(if active_drag {
                        Some(Cursor::Grabbing)
                    } else {
                        None
                    });
                    if !drag.cancelled && !drag.escaped {
                        let ratio = slider_ratio_from_x_with_thumb(drag.x, eff_width, thumb_w);
                        on_drag(s, ratio, tx);
                    }
                })
                .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| match ev.key {
                    Key::Left | Key::Down => {
                        on_key_cb(s, (clamped - 0.05).clamp(0.0, 1.0), tx);
                        true
                    }
                    Key::Right | Key::Up => {
                        on_key_cb(s, (clamped + 0.05).clamp(0.0, 1.0), tx);
                        true
                    }
                    Key::Home => {
                        on_key_cb(s, 0.0, tx);
                        true
                    }
                    Key::End => {
                        on_key_cb(s, 1.0, tx);
                        true
                    }
                    _ => false,
                }),
            skin,
            ctx.scale_factor,
        );
    }

    row()
        .gap(12.0)
        .center_y()
        .child(hit)
        .child(
            text(format!("{:.0}%", clamped * 100.0))
                .font(t.mono_md.to_text_style())
                .color(if disabled {
                    c.text_muted
                } else {
                    c.text_primary
                }),
        )
}

// ============================================================================
// #11 Dropdown
// ============================================================================

/// Discrete keyboard transitions produced by [`resolve_dropdown_key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownKeyAction {
    /// Open the menu and initialize the highlighted row to the given index.
    Open(usize),
    /// Move the highlighted row while keeping the menu open (does NOT commit).
    Highlight(usize),
    /// Commit the highlighted row and close the menu.
    Select(usize),
    /// Close the menu without changing the committed selection.
    Close,
}

/// Pure keyboard state transition helper for `#11 Dropdown` (WAI-ARIA 1.2 combobox):
/// - **Closed:** `ArrowDown`, `ArrowUp`, `Enter`, or `Space` opens the menu at `selected`.
/// - **Open:** `ArrowDown`/`ArrowUp`/`Home`/`End` move highlight only; `Enter` or `Space`
///   commits the highlighted option and closes; `Escape` or `Tab` closes without committing.
pub fn resolve_dropdown_key(
    open: bool,
    selected: usize,
    highlighted: usize,
    len: usize,
    ev: &KeyEvent,
) -> Option<DropdownKeyAction> {
    if len == 0 {
        return None;
    }
    let is_space = matches!(&ev.key, Key::Text(k) if k == " ");
    let is_enter = matches!(&ev.key, Key::Enter);
    if !open {
        if matches!(ev.key, Key::Down | Key::Up) || is_enter || is_space {
            return Some(DropdownKeyAction::Open(selected.min(len - 1)));
        }
        return None;
    }
    let hi = highlighted.min(len - 1);
    match ev.key {
        Key::Down => Some(DropdownKeyAction::Highlight((hi + 1) % len)),
        Key::Up => Some(DropdownKeyAction::Highlight(if hi == 0 {
            len - 1
        } else {
            hi - 1
        })),
        Key::Home => Some(DropdownKeyAction::Highlight(0)),
        Key::End => Some(DropdownKeyAction::Highlight(len - 1)),
        Key::Escape | Key::Tab => Some(DropdownKeyAction::Close),
        _ if is_enter || is_space => Some(DropdownKeyAction::Select(hi)),
        _ => None,
    }
}

/// Configuration for [`dropdown`] / [`dropdown_with_highlight`].
pub struct DropdownConfig<'a> {
    pub key: &'a str,
    pub label: Option<&'a str>,
    pub options: &'a [&'a str],
    pub selected: usize,
    pub highlighted: Option<usize>,
    pub open: bool,
    pub disabled: bool,
    pub width_dp: f32,
}

impl<'a> DropdownConfig<'a> {
    pub const fn new(key: &'a str, options: &'a [&'a str], selected: usize, open: bool) -> Self {
        Self {
            key,
            label: None,
            options,
            selected,
            highlighted: None,
            open,
            disabled: false,
            width_dp: 220.0,
        }
    }

    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub const fn highlighted(mut self, idx: usize) -> Self {
        self.highlighted = Some(idx);
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn width(mut self, width_dp: f32) -> Self {
        self.width_dp = width_dp;
        self
    }
}

/// `#11 Dropdown` — `Button::Secondary`-styled trigger + `Tier 3` anchored menu popover.
/// Prefer [`dropdown_with_highlight`] when supporting full keyboard navigation so highlighting
/// remains separate from committing a selection.
pub fn dropdown<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: DropdownConfig<'_>,
    on_toggle: impl Fn(&mut S, &mut Tx) + Clone + 'static,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> El {
    let close_cb = on_toggle.clone();
    let highlight_cb = on_select.clone();
    dropdown_with_highlight(
        skin,
        ctx,
        cfg,
        on_toggle,
        highlight_cb,
        on_select,
        close_cb,
    )
}

/// `#11 Dropdown` with separated `highlighted` index and committed `selected` value:
/// - Single combobox focus stop on the trigger (option rows are non-Tab-stoppable).
/// - `ArrowDown`/`ArrowUp`/`Home`/`End` move the highlight without committing/closing.
/// - `Enter` or `Space` commits the highlighted option and closes.
/// - `Escape` closes without committing; `Tab` closes the menu and lets focus advance cleanly.
/// - Inset highlight framing inside the `2.5dp` outer border (zero bleed outside the menu).
#[allow(clippy::too_many_arguments)]
pub fn dropdown_with_highlight<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: DropdownConfig<'_>,
    on_toggle: impl Fn(&mut S, &mut Tx) + Clone + 'static,
    on_highlight: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let len = cfg.options.len();
    let highlighted = cfg.highlighted.unwrap_or(cfg.selected).min(len.saturating_sub(1));
    let current = cfg
        .options
        .get(cfg.selected)
        .copied()
        .unwrap_or("Select...");

    let eff_w = cfg.width_dp.min((ctx.viewport_size.0 - sp.s8 * 2.0).max(160.0));
    let mut trigger_face = row()
        .w(eff_w)
        .min_h(ctx.min_hit_target_dp().max(40.0))
        .px(sp.s3)
        .gap(sp.s2)
        .justify_between()
        .center_y()
        .fill(if cfg.disabled {
            c.surface_subtle
        } else {
            c.surface_card
        })
        .child(
            el().grow(1.0).min_w(0.0).clip_x().child(
                text(current)
                    .single_line()
                    .font(t.body_md.to_text_style())
                    .color(if cfg.disabled {
                        c.text_muted
                    } else {
                        c.text_primary
                    }),
            ),
        )
        .child(
            text(if cfg.open { "▲" } else { "▼" })
                .single_line()
                .font(t.micro_axis.to_text_style())
                .color(c.text_primary),
        );
    if cfg.disabled {
        trigger_face = trigger_face.child(disabled_hatch_overlay(skin));
    } else {
        if ctx.allow_hover_lift() {
            trigger_face = trigger_face.group_fill(tonal_hover_surface(skin));
        }
        trigger_face = trigger_face.press_fill(c.surface_subtle);
    }
    trigger_face = apply_inset_border(trigger_face, b.strong, c.border_strong, ctx.scale_factor);

    let toggle_press = on_toggle.clone();
    let trigger = pressable_surface_native(
        skin,
        ctx,
        PressConfig::new(cfg.key)
            .role("combobox")
            .tier(ElevationTier::Tier1)
            .polarity(ShadowPolarity::Neutral)
            .disabled(cfg.disabled),
        trigger_face,
        toggle_press,
    );

    let on_toggle_key_cb = {
        let sel = cfg.selected;
        let is_open = cfg.open;
        let open_toggle = on_toggle;
        let hi_cb = on_highlight.clone();
        let sel_cb = on_select.clone();
        let close_cb = on_close.clone();
        move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            let Some(action) = resolve_dropdown_key(is_open, sel, highlighted, len, ev) else {
                return false;
            };
            match action {
                DropdownKeyAction::Open(idx) => {
                    hi_cb(s, idx, tx);
                    open_toggle(s, tx);
                    true
                }
                DropdownKeyAction::Highlight(idx) => {
                    hi_cb(s, idx, tx);
                    true
                }
                DropdownKeyAction::Select(idx) => {
                    sel_cb(s, idx, tx);
                    true
                }
                DropdownKeyAction::Close => {
                    close_cb(s, tx);
                    // On Tab, return `false` so Rune closes the menu AND advances focus cleanly.
                    !matches!(ev.key, Key::Tab)
                }
            }
        }
    };

    let mut wrap = col().gap(sp.s1).items_start();
    if let Some(label) = cfg.label {
        wrap = wrap.child(
            text(t.label_sm.format_text(label))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        );
    }
    let trigger_el = if cfg.disabled {
        trigger
    } else {
        trigger.on_key(on_toggle_key_cb)
    };
    wrap = wrap.child(apply_focus_ring(trigger_el, skin, ctx.scale_factor));

    if cfg.open && !cfg.disabled {
        let mut menu_list = col().w(eff_w).role("listbox").fill(c.surface_card);
        for (idx, opt) in cfg.options.iter().enumerate() {
            let is_hi = idx == highlighted;
            let is_sel = idx == cfg.selected;
            let cb = on_select.clone();
            let mut item = row()
                .key(format!("{}-opt-{idx}", cfg.key))
                .role("option")
                .label(*opt)
                .w_full()
                .min_h(ctx.min_hit_target_dp().max(38.0))
                .px(sp.s3)
                .gap(sp.s2)
                .center_y()
                .justify_between()
                .cursor(Cursor::Pointer)
                .fill(if is_hi {
                    c.accent_primary
                } else {
                    c.surface_card
                })
                .hover(if is_hi {
                    tonal_hover_accent(skin)
                } else {
                    tonal_hover_surface(skin)
                })
                .on_press(move |s: &mut S, tx: &mut Tx| cb(s, idx, tx))
                .child(
                    el().grow(1.0).min_w(0.0).clip_x().child(
                        text(*opt)
                            .single_line()
                            .font(t.body_md.to_text_style())
                            .color(if is_hi {
                                c.text_on_accent
                            } else {
                                c.text_primary
                            }),
                    ),
                );
            if is_sel && !is_hi {
                item = item.child(
                    text("✓")
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(c.text_primary),
                );
            }
            // Inset highlight indicator strictly inside the menu's `2.5dp` outer border.
            let left_w = if is_hi { 5.5 } else { 0.0 };
            let bottom_w = if idx + 1 < len { b.hairline } else { 0.0 };
            if left_w > 0.0 {
                item = apply_inset_border_sides(
                    item,
                    [0.0, 0.0, 0.0, left_w],
                    c.focus_ring_outer,
                    ctx.scale_factor,
                );
            }
            if bottom_w > 0.0 {
                item = apply_inset_border_sides(
                    item,
                    [0.0, 0.0, bottom_w, 0.0],
                    c.border_subtle,
                    ctx.scale_factor,
                );
            }
            menu_list = menu_list.child(item);
        }
        let border_overlay = apply_inset_border(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert(),
            b.strong,
            c.border_strong,
            ctx.scale_factor,
        );
        let outside_close = on_close.clone();
        menu_list = menu_list.child(border_overlay).on_escape(on_close);
        let menu_g = shadow_gutter_dp(skin, ElevationTier::Tier3);
        let floating_menu = with_directional_shadow_gutter(
            elevated_surface(
                skin,
                ElevationTier::Tier3,
                ShadowPolarity::Neutral,
                ctx.scale_factor,
                menu_list,
            ),
            menu_g,
        )
        .anchored_fit(cfg.key, Side::Bottom, Align::Start, sp.s1)
        .anchored_flip(true)
        .raise();
        wrap = wrap
            .child(floating_menu)
            .modal_tx(true, outside_close);
    }

    wrap
}

// ============================================================================
// SearchInput & NumericStepper (promoted reusable controls)
// ============================================================================

/// Configuration for [`search_input`].
#[derive(Clone, Copy, Debug)]
pub struct SearchInputConfig<'a> {
    pub key: &'a str,
    pub clear_key: &'a str,
    pub placeholder: &'a str,
    pub has_query: bool,
    pub disabled: bool,
    pub autofocus: bool,
}

impl<'a> SearchInputConfig<'a> {
    pub const fn new(
        key: &'a str,
        clear_key: &'a str,
        placeholder: &'a str,
        has_query: bool,
    ) -> Self {
        Self {
            key,
            clear_key,
            placeholder,
            has_query,
            disabled: false,
            autofocus: false,
        }
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }
}

/// Bordered live search field paired with a persistent clear `×` icon button that stays mounted
/// while typing so IME & cursor focus never break during partial filtering.
pub fn search_input<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: SearchInputConfig<'_>,
    edit: &TextEdit,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    on_clear: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let sp = skin.spacing();
    let mut input_el = text_input(
        skin,
        ctx,
        TextInputConfig::new(cfg.key, cfg.placeholder).disabled(cfg.disabled),
        edit,
        lens,
    );
    if cfg.autofocus && !cfg.disabled {
        input_el = input_el.autofocus();
    }
    row()
        .w_full()
        .gap(sp.s2)
        .center_y()
        .child(el().grow(1.0).min_w(0.0).child(input_el))
        .child(button(
            skin,
            ctx,
            ButtonConfig::new(cfg.clear_key, "×")
                .variant(ButtonVariant::Icon)
                .disabled(cfg.disabled || !cfg.has_query),
            on_clear,
        ))
}

/// Configuration for [`numeric_stepper`] / [`numeric_stepper_editable`].
#[derive(Clone, Copy, Debug)]
pub struct NumericStepperConfig<'a> {
    pub key_prefix: &'a str,
    pub value: i32,
    pub min: i32,
    pub max: Option<i32>,
    pub step: i32,
    pub unit: &'a str,
    pub disabled: bool,
}

impl<'a> NumericStepperConfig<'a> {
    pub const fn new(key_prefix: &'a str, value: i32, max: Option<i32>, unit: &'a str) -> Self {
        Self {
            key_prefix,
            value,
            min: 0,
            max,
            step: 1,
            unit,
            disabled: false,
        }
    }

    pub const fn min(mut self, min: i32) -> Self {
        self.min = min;
        self
    }

    pub const fn step(mut self, step: i32) -> Self {
        self.step = step;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Mechanical `− / tnum readout / +1` stepper with disabled diagonal-hatch bounds.
pub fn numeric_stepper<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: NumericStepperConfig<'_>,
    on_dec: impl Fn(&mut S, &mut Tx) + 'static,
    on_inc: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let step = cfg.step.max(1);
    let at_min = cfg.disabled || cfg.value <= cfg.min;
    let at_max = cfg.disabled || cfg.max.is_some_and(|m| m > cfg.min && cfg.value >= m);
    let readout = if cfg.unit.is_empty() {
        match cfg.max {
            Some(m) => format!("{:02} / {:02}", cfg.value, m),
            None => format!("{:02}", cfg.value),
        }
    } else {
        match cfg.max {
            Some(m) => format!("{:02} / {:02} {}", cfg.value, m, cfg.unit),
            None => format!("{:02} / ? {}", cfg.value, cfg.unit),
        }
    };
    let dec_key = format!("{}-dec", cfg.key_prefix);
    let inc_key = format!("{}-inc", cfg.key_prefix);
    let inc_label = format!("+{step}");

    let pill = apply_inset_border(
        el().grow(1.0)
            .min_w(0.0)
            .min_h(ctx.min_hit_target_dp().max(40.0))
            .px(sp.s3)
            .center()
            .fill(c.surface_subtle)
            .child(
                text(readout)
                    .single_line()
                    .font(t.mono_md.to_text_style())
                    .color(if cfg.disabled {
                        c.text_muted
                    } else {
                        c.text_primary
                    }),
            ),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );

    row()
        .w_full()
        .gap(sp.s2)
        .center_y()
        .child(button(
            skin,
            ctx,
            ButtonConfig::new(&dec_key, "−")
                .variant(ButtonVariant::Secondary)
                .disabled(at_min),
            on_dec,
        ))
        .child(pill)
        .child(button(
            skin,
            ctx,
            ButtonConfig::new(&inc_key, &inc_label)
                .variant(ButtonVariant::Primary)
                .disabled(at_max),
            on_inc,
        ))
}

/// Editable mechanical `− / [numeric TextEdit] / +1` stepper allowing direct keyboard entry
/// alongside increment/decrement buttons.
pub fn numeric_stepper_editable<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: NumericStepperConfig<'_>,
    edit: &TextEdit,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    on_dec: impl Fn(&mut S, &mut Tx) + 'static,
    on_inc: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let sp = skin.spacing();
    let step = cfg.step.max(1);
    let at_min = cfg.disabled || cfg.value <= cfg.min;
    let at_max = cfg.disabled || cfg.max.is_some_and(|m| m > cfg.min && cfg.value >= m);
    let dec_key = format!("{}-dec", cfg.key_prefix);
    let input_key = format!("{}-input", cfg.key_prefix);
    let inc_key = format!("{}-inc", cfg.key_prefix);
    let inc_label = format!("+{step}");
    let placeholder = match cfg.max {
        Some(m) if !cfg.unit.is_empty() => format!("0–{m} {}", cfg.unit),
        Some(m) => format!("0–{m}"),
        None if !cfg.unit.is_empty() => cfg.unit.to_owned(),
        None => "0".to_owned(),
    };

    row()
        .w_full()
        .gap(sp.s2)
        .center_y()
        .child(button(
            skin,
            ctx,
            ButtonConfig::new(&dec_key, "−")
                .variant(ButtonVariant::Secondary)
                .disabled(at_min),
            on_dec,
        ))
        .child(el().grow(1.0).min_w(0.0).child(text_input(
            skin,
            ctx,
            TextInputConfig::new(&input_key, &placeholder).disabled(cfg.disabled),
            edit,
            lens,
        )))
        .child(button(
            skin,
            ctx,
            ButtonConfig::new(&inc_key, &inc_label)
                .variant(ButtonVariant::Primary)
                .disabled(at_max),
            on_inc,
        ))
}
