//! Display, feedback & brutalist accent widgets:
//! `#16 Badge` (with trend delta `▲`/`▼`), `#17 ProgressBar` (Solid, Segmented, Stacked),
//! `#21 MediaFrame`, `#22 Marquee`, `#23 Kbd`, `#24 Starburst`/`Sticker` & `EmptyState`.

use std::f32::consts::PI;

use rune::{Color, Easing, El, LoopSpec, Shape, Tx, col, el, row, text};

use crate::controls::{ButtonConfig, ButtonVariant, button};
use crate::elevation::{ElevationTier, ShadowPolarity, elevated_surface, resolve_shadow};
use crate::shaders::{HATCH_ALPHA_PROGRESS, HATCH_ALPHA_SEGMENT, hatch_layer};
use crate::skin::{Skin, ThemeContext};
use crate::snap::{
    apply_inset_border, apply_inset_border_sides, shadow_gutter_dp, snap_dp,
    with_directional_shadow_gutter,
};

// ============================================================================
// #16 Badge (including Trend Delta ▲ / ▼)
// ============================================================================

/// Semantic tone for [`badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Accent,
    Secondary,
    Pop,
    Positive,
    Negative,
    Warning,
}

/// `#16 Badge` — Compact uppercase `label_sm` (`JetBrains Mono`, `+0.08em`, `2dp` border, `0dp`
/// radius) with directional trend glyphs (`▲` / `▼`) for colorblind safety.
pub fn badge(skin: &dyn Skin, ctx: ThemeContext, label: &str, tone: BadgeTone) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let (fill, fg, text_out) = match tone {
        BadgeTone::Neutral => (
            c.viz_neutral,
            c.text_primary,
            t.label_sm.format_text(label),
        ),
        BadgeTone::Accent => (
            c.accent_primary,
            c.text_on_accent,
            t.label_sm.format_text(label),
        ),
        BadgeTone::Secondary => (
            c.accent_secondary,
            c.text_on_accent,
            t.label_sm.format_text(label),
        ),
        BadgeTone::Pop => (
            c.accent_pop,
            c.text_on_accent,
            t.label_sm.format_text(label),
        ),
        BadgeTone::Positive => (
            c.viz_positive,
            c.text_on_accent,
            format!("▲ {}", t.label_sm.format_text(label)),
        ),
        BadgeTone::Negative => (
            c.viz_negative,
            c.text_on_accent,
            format!("▼ {}", t.label_sm.format_text(label)),
        ),
        BadgeTone::Warning => (
            c.status_warning,
            c.text_on_accent,
            t.label_sm.format_text(label),
        ),
    };

    apply_inset_border(
        el().px(8.0)
            .py(3.0)
            .clip_x()
            .fill(fill)
            .child(
                text(text_out)
                    .single_line()
                    .font(t.label_sm.to_text_style())
                    .color(fg),
            ),
        b.standard,
        c.border_strong,
        ctx.scale_factor,
    )
}

// ============================================================================
// #17 ProgressBar (Solid Chunky, Segmented Block, Stacked Distribution)
// ============================================================================

/// Segment descriptor for [`stacked_progress_bar`].
#[derive(Clone, Copy, Debug)]
pub struct ProgressSegment<'a> {
    pub label: &'a str,
    pub value: f32,
    pub color: Color,
}

/// Pure helper computing normalized segment fractions (`0.0..=1.0`, sum `<= 1.0`).
pub fn compute_stacked_fractions(segments: &[ProgressSegment<'_>]) -> Vec<f32> {
    let total: f32 = segments
        .iter()
        .map(|s| if s.value.is_finite() && s.value > 0.0 { s.value } else { 0.0 })
        .sum();
    if total <= 0.0 {
        return vec![0.0; segments.len()];
    }
    segments
        .iter()
        .map(|s| {
            let v = if s.value.is_finite() && s.value > 0.0 {
                s.value
            } else {
                0.0
            };
            v / total
        })
        .collect()
}

/// Variant A: **Solid Chunky** `ProgressBar` (`16dp`/`22dp`, flat fill + `2dp` leading divider +
/// optional active GPU diagonal `Hatch` overlay that pauses under Reduced Motion).
pub fn progress_bar_solid(
    skin: &dyn Skin,
    ctx: ThemeContext,
    title: Option<&str>,
    value_label: Option<&str>,
    progress: f32,
    height_dp: f32,
    fill_color: Color,
    active_striped: bool,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let p = skin.patterns();
    let clamped = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };

    let mut fill_el = el().w_frac(clamped).h_full().fill(fill_color);
    if active_striped && !ctx.reduced_motion && clamped > 0.0 {
        fill_el = fill_el.child(hatch_layer(
            Color::TRANSPARENT,
            c.border_strong.alpha(HATCH_ALPHA_PROGRESS),
            p.hatch_stroke,
            p.hatch_spacing,
        ));
    }
    if clamped > 0.0 && clamped < 1.0 {
        fill_el = apply_inset_border_sides(
            fill_el,
            [0.0, b.standard, 0.0, 0.0],
            c.border_strong,
            ctx.scale_factor,
        );
    }

    let mut track = el()
        .w_full()
        .h(height_dp)
        .fill(c.viz_track_bg)
        .child(fill_el);
    if let Some(lbl) = value_label
        && height_dp >= skin.dashboard().progress_height_lg
    {
        let label_color = if clamped < 0.52 {
            c.text_primary
        } else {
            c.text_on_accent
        };
        track = track.child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .center()
                .child(
                    text(lbl)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(label_color),
                ),
        );
    }
    track = apply_inset_border(track, b.strong, c.border_strong, ctx.scale_factor);
    let elevated = with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier1,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            track,
        ),
        shadow_gutter_dp(skin, ElevationTier::Tier1),
    );

    if title.is_some() || (value_label.is_some() && height_dp < skin.dashboard().progress_height_lg)
    {
        let mut head = row().w_full().justify_between().center_y();
        if let Some(ti) = title {
            head = head.child(
                text(t.label_sm.format_text(ti))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            );
        }
        if let Some(vl) = value_label {
            head = head.child(
                text(vl)
                    .font(t.mono_md.to_text_style())
                    .color(c.text_primary),
            );
        }
        col().w_full().gap(6.0).child(head).child(elevated)
    } else {
        elevated
    }
}

/// Variant B: **Segmented Block** `ProgressBar` dividing progress into `total_segments` discrete
/// rectangular blocks (ideal for goals, streaks, episodes, or milestones).
pub fn progress_bar_segmented(
    skin: &dyn Skin,
    ctx: ThemeContext,
    filled_segments: usize,
    total_segments: usize,
    active_index: Option<usize>,
    height_dp: f32,
) -> El {
    let c = skin.colors();
    let b = skin.border_widths();
    let p = skin.patterns();
    let total = total_segments.max(1);
    let mut track = row()
        .w_full()
        .h(height_dp)
        .gap(skin.dashboard().progress_segment_gap);

    for idx in 0..total {
        let is_active = active_index == Some(idx);
        let is_filled = idx < filled_segments;
        let fill = if is_active {
            c.accent_secondary
        } else if is_filled {
            c.accent_primary
        } else {
            c.viz_track_bg
        };
        let mut block = el().grow(1.0).h_full().fill(fill);
        if is_active {
            block = block.child(hatch_layer(
                Color::TRANSPARENT,
                c.border_strong.alpha(HATCH_ALPHA_SEGMENT),
                p.hatch_stroke,
                p.hatch_spacing,
            ));
        }
        track = track.child(apply_inset_border(
            block,
            b.standard,
            c.border_strong,
            ctx.scale_factor,
        ));
    }
    track
}

/// Variant C: **Stacked Distribution** `ProgressBar` (replaces pie/donut charts) with bordered
/// legend swatches and tabular values.
pub fn stacked_progress_bar(
    skin: &dyn Skin,
    ctx: ThemeContext,
    segments: &[ProgressSegment<'_>],
    show_legend: bool,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let fracs = compute_stacked_fractions(segments);
    let bar_h = skin.dashboard().progress_height_lg;

    let mut bar_row = row().w_full().h(bar_h).fill(c.viz_track_bg);
    for (idx, (seg, &frac)) in segments.iter().zip(fracs.iter()).enumerate() {
        if frac <= 0.0 {
            continue;
        }
        let has_next_nonzero = fracs[idx + 1..].iter().any(|&f| f > 0.0);
        let mut piece = el().w_frac(frac).h_full().fill(seg.color);
        if has_next_nonzero {
            piece = apply_inset_border_sides(
                piece,
                [0.0, b.standard, 0.0, 0.0],
                c.border_strong,
                ctx.scale_factor,
            );
        }
        bar_row = bar_row.child(piece);
    }
    bar_row = apply_inset_border(bar_row, b.strong, c.border_strong, ctx.scale_factor);
    let bar = with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier1,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            bar_row,
        ),
        shadow_gutter_dp(skin, ElevationTier::Tier1),
    );

    if !show_legend {
        return bar;
    }

    let mut legend = row().w_full().flex_wrap().gap(12.0);
    for (seg, &frac) in segments.iter().zip(fracs.iter()) {
        let swatch = apply_inset_border(
            el().size(10.0, 10.0).fill(seg.color),
            b.thin,
            c.border_strong,
            ctx.scale_factor,
        );
        legend = legend.child(
            row()
                .gap(6.0)
                .center_y()
                .child(swatch)
                .child(
                    text(seg.label)
                        .font(t.body_sm.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text(format!("{:.0}%", frac * 100.0))
                        .font(t.mono_md.to_text_style())
                        .color(c.text_muted),
                ),
        );
    }

    col().w_full().gap(10.0).child(bar).child(legend)
}

// ============================================================================
// #21 MediaFrame
// ============================================================================

/// `#21 MediaFrame` — Bordered `0dp`-radius image/poster container (`Tier 2` shadow).
pub fn media_frame(
    skin: &dyn Skin,
    ctx: ThemeContext,
    width_dp: f32,
    height_dp: f32,
    child: El,
) -> El {
    let c = skin.colors();
    let b = skin.border_widths();
    let face = apply_inset_border(
        el().size(width_dp, height_dp)
            .center()
            .fill(c.surface_subtle)
            .child(child),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier2,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            face,
        ),
        shadow_gutter_dp(skin, ElevationTier::Tier2),
    )
}

// ============================================================================
// #22 Marquee
// ============================================================================

/// Default duration in seconds for one single item-set cycle inside [`marquee`].
pub const MARQUEE_PERIOD_SECS: f64 = 12.0;

/// Minimum estimated width (`dp`) of each half-track inside [`marquee`] so even wide desktop /
/// ultrawide cards stay 100% filled edge-to-edge on every frame.
pub const MARQUEE_MIN_HALF_WIDTH_DP: f32 = 2200.0;

/// Pure helper computing how many times `items` must repeat inside one half of the seamless
/// double-track marquee so it comfortably exceeds `min_width_dp`.
pub fn marquee_copy_repeats(items: &[&str], min_width_dp: f32) -> usize {
    if items.is_empty() {
        return 1;
    }
    let single_est: f32 = items
        .iter()
        .map(|s| 42.0 + s.chars().count() as f32 * 8.2)
        .sum();
    let base = single_est.max(40.0);
    ((min_width_dp / base).ceil() as usize).clamp(2, 16)
}

/// Builds the native compositor loop spec used by [`marquee`]. Returns `None` under
/// `Reduced Motion` so the strip rests calmly at `0.0`.
pub fn marquee_loop_spec(reduced_motion: bool, period_secs: f64) -> Option<LoopSpec> {
    if reduced_motion || !period_secs.is_finite() || period_secs <= 0.0 {
        None
    } else {
        Some(LoopSpec::slide(period_secs, [0.0, 0.0], [-0.5, 0.0]).easing(Easing::LINEAR))
    }
}

/// `#22 Marquee` with an explicit instance `key` and optional `paused` flag so multiple marquees
/// can coexist safely and callers can omit the compositor loop when occluded (e.g., behind a
/// modal, bottom sheet, or command palette).
pub fn marquee_with_pause(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    items: &[&str],
    paused: bool,
) -> El {
    if items.is_empty() {
        return el().key(key).h(0.0);
    }
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let repeats = marquee_copy_repeats(items, MARQUEE_MIN_HALF_WIDTH_DP);
    let period_secs = MARQUEE_PERIOD_SECS * repeats as f64;

    let build_copy = || {
        let mut copy = row().gap(24.0).pr(24.0).center_y();
        for _ in 0..repeats {
            for item in items {
                copy = copy.child(
                    text(format!("■ {}", t.label_sm.format_text(item)))
                        .single_line()
                        .font(t.label_sm.to_text_style())
                        .color(c.text_on_accent),
                );
            }
        }
        copy
    };

    // Out-of-flow intrinsic-width 2-copy track starting at x=0 so the strip is filled from edge
    // to edge on frame 0 and `-0.5` of its width equals exactly one tiled half-track.
    let mut track = row()
        .key(format!("{key}-track"))
        .absolute(0.0, 0.0)
        .h_full()
        .gap(0.0)
        .center_y()
        .child(build_copy())
        .child(build_copy());

    if let Some(spec) = marquee_loop_spec(paused || ctx.reduced_motion, period_secs) {
        track = track.looping(spec);
    }

    apply_inset_border_sides(
        el().key(key)
            .w_full()
            .h(34.0)
            .clip_x()
            .fill(c.accent_primary)
            .child(track),
        [b.standard, 0.0, b.standard, 0.0],
        c.border_strong,
        ctx.scale_factor,
    )
}

/// `#22 Marquee` with an explicit instance `key` so multiple marquees can coexist safely.
pub fn marquee_keyed(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    items: &[&str],
) -> El {
    marquee_with_pause(skin, ctx, key, items, false)
}

/// `#22 Marquee` — Continuous horizontal ticker strip (`2dp` top/bottom borders) driven by Rune's
/// native compositor [`LoopSpec::slide`] track. Tiles each half of the seamless pair to exceed
/// wide desktop widths (`>= 2200dp`), runs off the `view()` / `poll()` path at native refresh
/// rate (60/120Hz), stops automatically on unmount, and rests at `0.0` under `Reduced Motion`.
pub fn marquee(skin: &dyn Skin, ctx: ThemeContext, items: &[&str]) -> El {
    marquee_keyed(skin, ctx, "marquee", items)
}

// ============================================================================
// #23 Kbd
// ============================================================================

/// `#23 Kbd` — Mechanical keycap badge (`JetBrains Mono`, `2dp` border, `2dp` bottom shadow).
pub fn kbd(skin: &dyn Skin, ctx: ThemeContext, key_label: &str) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let lip = snap_dp(2.0, ctx.scale_factor);
    let cap = apply_inset_border(
        el().px(6.0)
            .py(2.0)
            .fill(c.surface_subtle)
            .child(
                text(key_label)
                    .font(t.micro_axis.to_text_style())
                    .color(c.text_primary),
            ),
        b.standard,
        c.border_strong,
        ctx.scale_factor,
    );
    el().pb(lip).child(
        el().child(
            el().absolute(0.0, lip)
                .w_full()
                .h_full()
                .inert()
                .fill(c.shadow_card_fill),
        )
        .child(cap),
    )
}

// ============================================================================
// #24 Starburst / Sticker & EmptyState
// ============================================================================

/// `#24 Starburst` — Pop-art multi-point callout badge rendered via native `Shape`.
pub fn starburst(
    skin: &dyn Skin,
    ctx: ThemeContext,
    size_dp: f32,
    points: usize,
    label: &str,
    fill: Color,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let n = points.max(6);
    let center = size_dp * 0.5;
    let outer_r = center - 2.0;
    let inner_r = outer_r * 0.72;
    let mut poly = Vec::with_capacity(n * 2);
    for i in 0..(n * 2) {
        let angle = (i as f32) * PI / (n as f32) - PI * 0.5;
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        poly.push([center + r * angle.cos(), center + r * angle.sin()]);
    }
    let mut closed = poly.clone();
    if let Some(&first) = poly.first() {
        closed.push(first);
    }
    let shape = Shape::new()
        .fill(poly, fill)
        .stroke(closed, snap_dp(2.0, ctx.scale_factor), c.border_strong)
        .view_box(size_dp, size_dp);

    el().size(size_dp, size_dp)
        .center()
        .clip_x()
        .clip_y()
        .shape(shape)
        .child(
            text(t.label_sm.format_text(label))
                .single_line()
                .font(t.label_sm.to_text_style())
                .color(c.text_on_accent),
        )
}

/// `#24 Sticker` — Rotated bordered pop-art callout sticker (`accent.pop` / `accent.primary`).
pub fn sticker(
    skin: &dyn Skin,
    ctx: ThemeContext,
    label: &str,
    angle_deg: f32,
    fill: Color,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let resolved = resolve_shadow(
        skin,
        ElevationTier::Tier1,
        ShadowPolarity::Accent,
        ctx.scale_factor,
    );
    let face = apply_inset_border(
        el().px(10.0)
            .py(5.0)
            .fill(fill)
            .child(
                text(t.label_sm.format_text(label))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_on_accent),
            ),
        b.standard,
        resolved.face_border_color,
        ctx.scale_factor,
    );
    elevated_surface(
        skin,
        ElevationTier::Tier1,
        ShadowPolarity::Accent,
        ctx.scale_factor,
        face,
    )
    .rotate(angle_deg.to_radians())
}

/// `#24 EmptyState` — Centered bordered card with icon, heading, helper text, and primary CTA.
pub fn empty_state<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cta_key: &'static str,
    icon: &str,
    heading: &str,
    message: &str,
    cta_label: &str,
    on_cta: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let icon_box = apply_inset_border(
        el().size(48.0, 48.0)
            .center()
            .fill(c.surface_subtle)
            .child(
                text(icon)
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            ),
        b.standard,
        c.border_strong,
        ctx.scale_factor,
    );

    let panel = apply_inset_border(
        col()
            .w_full()
            .padding(sp.s6)
            .gap(sp.s3)
            .items_center()
            .fill(c.surface_card)
            .child(icon_box)
            .child(
                text(heading)
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(
                text(message)
                    .font(t.body_md.to_text_style())
                    .color(c.text_muted),
            )
            .child(button(
                skin,
                ctx,
                ButtonConfig::new(cta_key, cta_label).variant(ButtonVariant::Primary),
                on_cta,
            )),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );

    with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier2,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            panel,
        ),
        shadow_gutter_dp(skin, ElevationTier::Tier2),
    )
}
