//! `#26 Pagination` — Default numbered bar, Simple, and Compact (`Page X / Y`) responsive modes.

use rune::{El, Tx, el, row, text};

use crate::controls::apply_focus_ring;
use crate::elevation::{ElevationTier, ShadowPolarity};
use crate::press::compute_press_offsets;
use crate::responsive::Breakpoint;
use crate::skin::{Skin, ThemeContext, tonal_hover_accent, tonal_hover_surface};
use crate::snap::{apply_inset_border, shadow_gutter_dp, with_directional_shadow_gutter};

/// Display mode for [`pagination`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaginationMode {
    /// `[ < Prev ]  [ 1 ] [ 2 ] [ 3 ] [ ... ] [ 10 ]  [ Next > ]`
    #[default]
    Default,
    /// Numbered page buttons only (omits `Prev`/`Next` labels).
    Simple,
    /// `[ < ]  Page X / Y  [ > ]` (mandatory automatic fallback on `Compact` viewports).
    Compact,
}

impl PaginationMode {
    /// Automatically collapses to `Compact` on narrow/touch viewports (`< 600dp`).
    pub const fn resolve(self, bp: Breakpoint, ctx: ThemeContext) -> Self {
        if bp.is_compact() || ctx.touch_controls || ctx.viewport_size.0 < 600.0 {
            Self::Compact
        } else {
            self
        }
    }
}

/// Token emitted by [`pagination_tokens`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageToken {
    Page(u32),
    Ellipsis,
}

/// Pure windowing algorithm returning page numbers & ellipses around `current` within `1..=total`.
pub fn pagination_tokens(current: u32, total: u32, siblings: u32) -> Vec<PageToken> {
    if total == 0 {
        return Vec::new();
    }
    let cur = current.clamp(1, total);
    let max_inline = 5u32.saturating_add(siblings.saturating_mul(2));
    if total <= max_inline {
        return (1..=total).map(PageToken::Page).collect();
    }

    let left = cur.saturating_sub(siblings).max(2);
    let right = cur.saturating_add(siblings).min(total - 1);

    let mut out = vec![PageToken::Page(1)];
    if left > 2 {
        out.push(PageToken::Ellipsis);
    }
    for p in left..=right {
        out.push(PageToken::Page(p));
    }
    if right < total - 1 {
        out.push(PageToken::Ellipsis);
    }
    out.push(PageToken::Page(total));
    out
}

/// Configuration for [`pagination`].
#[derive(Clone, Copy, Debug)]
pub struct PaginationConfig<'a> {
    pub key: &'a str,
    pub current: u32,
    pub total: u32,
    pub siblings: u32,
    pub mode: PaginationMode,
    pub breakpoint: Breakpoint,
}

impl<'a> PaginationConfig<'a> {
    pub const fn new(key: &'a str, current: u32, total: u32, breakpoint: Breakpoint) -> Self {
        Self {
            key,
            current,
            total,
            siblings: 1,
            mode: PaginationMode::Default,
            breakpoint,
        }
    }

    pub const fn mode(mut self, mode: PaginationMode) -> Self {
        self.mode = mode;
        self
    }

    pub const fn siblings(mut self, siblings: u32) -> Self {
        self.siblings = siblings;
        self
    }
}

fn page_btn<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: String,
    label: String,
    active: bool,
    disabled: bool,
    width_dp: Option<f32>,
    size_dp: f32,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let (fill, fg, border_c, tier, polarity) = if active {
        (
            c.accent_primary,
            c.text_on_accent,
            c.border_strong,
            ElevationTier::Tier0,
            ShadowPolarity::Accent,
        )
    } else if disabled {
        (
            c.surface_subtle,
            c.text_muted,
            c.border_strong,
            ElevationTier::Tier0,
            ShadowPolarity::Neutral,
        )
    } else {
        (
            c.surface_card,
            c.text_primary,
            c.border_strong,
            ElevationTier::Tier1,
            ShadowPolarity::Neutral,
        )
    };

    let mut box_el = el().h(size_dp).center().fill(fill);
    if !disabled && ctx.allow_hover_lift() {
        box_el = box_el.group_fill(if active {
            tonal_hover_accent(skin)
        } else {
            tonal_hover_surface(skin)
        });
    }
    box_el = box_el.child(
        text(label)
            .font(t.mono_md.to_text_style())
            .color(fg),
    );
    if let Some(w) = width_dp {
        box_el = box_el.min_w(w).px(10.0);
    } else {
        box_el = box_el.w(size_dp);
    }
    let face = apply_inset_border(box_el, b.standard, border_c, ctx.scale_factor);

    let mut hit = el()
        .key(key)
        .role("button")
        .hover_group()
        .press_group()
        .focusable(!disabled)
        .cursor(if disabled {
            rune::Cursor::NotAllowed
        } else {
            rune::Cursor::Pointer
        });
    if disabled {
        let hatched = face.inert().child(crate::shaders::disabled_hatch_overlay(skin));
        hit.child(hatched)
    } else {
        let offsets = compute_press_offsets(skin, ctx, tier, false, false);
        let resolved = crate::elevation::resolve_shadow(skin, tier, polarity, ctx.scale_factor);
        let down = if offsets.down_ms == 0 {
            rune::Anim::INSTANT
        } else {
            rune::Anim::new(rune::Curve::tween(
                offsets.down_ms as f32 / 1000.0,
                rune::Easing::EASE_OUT,
            ))
        };
        let up = if offsets.up_ms == 0 {
            rune::Anim::INSTANT
        } else {
            rune::Anim::new(rune::Curve::tween(
                offsets.up_ms as f32 / 1000.0,
                rune::Easing::EASE_OUT,
            ))
        };
        // Do NOT mark `visual_face` as `.inert()`, otherwise Rune skips `group_press` / `press_offset`.
        let visual_face = face
            .group_press()
            .press_offset(offsets.slam_dp, offsets.slam_dp)
            .press_motion(down, up);
        let mut stack = el();
        if resolved.offset_dp > 0.0 {
            stack = stack.child(crate::elevation::hard_shadow_bed(
                resolved,
                skin.radii().none,
                ctx.scale_factor,
            ));
        }
        hit = hit.press_on_return().on_press(on_press);
        apply_focus_ring(hit.child(stack.child(visual_face)), skin, ctx.scale_factor)
    }
}

/// `#26 Pagination` — Responsive pagination bar with `tnum` numerals, `Tier 1` buttons, flush
/// `Tier 0` active page, disabled `Hatch`, and automatic `Compact` (`Page X / Y`) collapse.
pub fn pagination<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: PaginationConfig<'_>,
    on_page: impl Fn(&mut S, u32, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let total = cfg.total;
    let is_empty = total == 0;
    let cur = if is_empty { 0 } else { cfg.current.clamp(1, total) };
    let mode = cfg.mode.resolve(cfg.breakpoint, ctx);
    let is_narrow = cfg.breakpoint.is_compact() || ctx.viewport_size.0 < 600.0;
    let btn_size = if is_narrow || ctx.touch_controls || ctx.hover_none {
        if ctx.viewport_size.0 <= 340.0 {
            40.0
        } else {
            48.0
        }
    } else {
        36.0
    };

    let mut bar = row().key(cfg.key).gap(sp.s2).flex_wrap().center_y();

    match mode {
        PaginationMode::Compact => {
            let prev_cb = on_page.clone();
            let next_cb = on_page;
            bar = bar
                .child(page_btn(
                    skin,
                    ctx,
                    format!("{}-prev", cfg.key),
                    "<".to_owned(),
                    false,
                    is_empty || cur <= 1,
                    None,
                    btn_size,
                    move |s, tx| prev_cb(s, cur.saturating_sub(1).max(1), tx),
                ))
                .child(
                    el().px(if is_narrow { 6.0 } else { 10.0 }).child(
                        text(format!("Page {cur} / {total}"))
                            .font(t.mono_md.to_text_style())
                            .color(c.text_primary),
                    ),
                )
                .child(page_btn(
                    skin,
                    ctx,
                    format!("{}-next", cfg.key),
                    ">".to_owned(),
                    false,
                    is_empty || cur >= total,
                    None,
                    btn_size,
                    move |s, tx| next_cb(s, (cur + 1).min(total), tx),
                ));
        }
        PaginationMode::Default | PaginationMode::Simple => {
            if mode == PaginationMode::Default {
                let prev_cb = on_page.clone();
                bar = bar.child(page_btn(
                    skin,
                    ctx,
                    format!("{}-prev", cfg.key),
                    "< Prev".to_owned(),
                    false,
                    is_empty || cur <= 1,
                    Some(76.0),
                    btn_size,
                    move |s, tx| prev_cb(s, cur.saturating_sub(1).max(1), tx),
                ));
            }
            for (idx, tok) in pagination_tokens(cur, total, cfg.siblings)
                .into_iter()
                .enumerate()
            {
                match tok {
                    PageToken::Ellipsis => {
                        bar = bar.child(
                            el().key(format!("{}-gap-{idx}", cfg.key))
                                .size(btn_size, btn_size)
                                .center()
                                .child(
                                    text("...")
                                        .font(t.mono_md.to_text_style())
                                        .color(c.text_muted),
                                ),
                        );
                    }
                    PageToken::Page(p) => {
                        let cb = on_page.clone();
                        bar = bar.child(page_btn(
                            skin,
                            ctx,
                            format!("{}-p-{p}", cfg.key),
                            p.to_string(),
                            p == cur,
                            false,
                            None,
                            btn_size,
                            move |s, tx| cb(s, p, tx),
                        ));
                    }
                }
            }
            if mode == PaginationMode::Default {
                let next_cb = on_page;
                bar = bar.child(page_btn(
                    skin,
                    ctx,
                    format!("{}-next", cfg.key),
                    "Next >".to_owned(),
                    false,
                    is_empty || cur >= total,
                    Some(76.0),
                    btn_size,
                    move |s, tx| next_cb(s, (cur + 1).min(total), tx),
                ));
            }
        }
    }

    with_directional_shadow_gutter(bar, shadow_gutter_dp(skin, ElevationTier::Tier1))
}
