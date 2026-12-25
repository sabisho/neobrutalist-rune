//! Chunky Neo-Brutalist `12dp` bordered scrollbar and `scroll_area` container.
//!
//! Matches `foundations/accessibility-and-platforms.md`:
//! - `12dp` wide, `0dp` radius, `2dp` solid `border.strong` track & thumb
//! - Thumb fills with `accent.primary` on hover/drag
//! - Thumb height proportional to `viewport / content`, scroll offsets clamped strictly to
//!   `0..=(content - viewport).max(0.0)`.

use rune::{Cursor, Drag, El, Phase, ScrollPos, ScrollSpec, Tx, col, el};

use crate::skin::{Skin, ThemeContext};
use crate::snap::{apply_inset_border, apply_inset_border_sides};

/// Canonical Neo-Brutalist scrollbar rail width in logical `dp`.
pub const SCROLLBAR_WIDTH_DP: f32 = 12.0;

/// Minimum right-side clearance between rightmost content/shadow and the viewport edge so the
/// `12dp` overlay rail never touches card borders or shadows (`>= 16dp` gap past the rail).
#[inline]
pub const fn scroll_right_clearance_dp(gutter_dp: f32) -> f32 {
    let min_gap = if gutter_dp > 16.0 { gutter_dp } else { 16.0 };
    SCROLLBAR_WIDTH_DP + min_gap + 4.0
}

/// Minimum draggable thumb height in logical `dp` so tall documents stay grabbable.
pub const SCROLLBAR_MIN_THUMB_DP: f32 = 28.0;

/// Retained scroll metrics & interaction state for a scrollable viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollState {
    pub offset_y: f32,
    pub max_y: f32,
    pub viewport_h: f32,
    pub content_h: f32,
    pub hovered: bool,
    pub dragging: bool,
}

impl ScrollState {
    /// Updates from Rune's [`ScrollPos`] observer and returns `true` when geometry meaningfully
    /// changed (preventing redundant redraw loops).
    pub fn update_from_pos(&mut self, pos: ScrollPos) -> bool {
        let next_offset = clamp_scroll_offset(pos.offset[1], pos.viewport[1], pos.viewport[1] + pos.max[1]);
        let next_max = if pos.max[1].is_finite() { pos.max[1].max(0.0) } else { 0.0 };
        let next_vp = if pos.viewport[1].is_finite() { pos.viewport[1].max(0.0) } else { 0.0 };
        let next_content = next_vp + next_max;
        let changed = (self.offset_y - next_offset).abs() > 0.5
            || (self.max_y - next_max).abs() > 0.5
            || (self.viewport_h - next_vp).abs() > 0.5;
        self.offset_y = next_offset;
        self.max_y = next_max;
        self.viewport_h = next_vp;
        self.content_h = next_content;
        changed
    }

    #[inline]
    pub fn is_scrollable(&self) -> bool {
        self.content_h > self.viewport_h + 1.0 && self.max_y > 1.0
    }
}

/// Pure thumb geometry computed by [`compute_scrollbar_metrics`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarMetrics {
    pub visible: bool,
    pub max_scroll: f32,
    pub thumb_height_dp: f32,
    pub thumb_offset_dp: f32,
    pub clamped_offset: f32,
}

/// Clamps `offset` strictly to `0.0..=(content_h - viewport_h).max(0.0)`.
#[inline]
pub fn clamp_scroll_offset(offset: f32, viewport_h: f32, content_h: f32) -> f32 {
    if !viewport_h.is_finite() || !content_h.is_finite() {
        return 0.0;
    }
    let max_scroll = (content_h - viewport_h).max(0.0);
    if !offset.is_finite() {
        0.0
    } else {
        offset.clamp(0.0, max_scroll)
    }
}

/// Computes proportional scrollbar thumb size & position along `track_h_dp`.
pub fn compute_scrollbar_metrics(
    viewport_h: f32,
    content_h: f32,
    offset_y: f32,
    track_h_dp: f32,
) -> ScrollbarMetrics {
    let vp = if viewport_h.is_finite() { viewport_h.max(0.0) } else { 0.0 };
    let ct = if content_h.is_finite() { content_h.max(0.0) } else { 0.0 };
    let tr = if track_h_dp.is_finite() { track_h_dp.max(0.0) } else { 0.0 };
    let max_scroll = (ct - vp).max(0.0);
    if max_scroll <= 1.0 || tr <= 1.0 || vp <= 0.0 {
        return ScrollbarMetrics {
            visible: false,
            max_scroll: 0.0,
            thumb_height_dp: 0.0,
            thumb_offset_dp: 0.0,
            clamped_offset: 0.0,
        };
    }

    let clamped = clamp_scroll_offset(offset_y, vp, ct);
    let ratio = (vp / ct).clamp(0.0, 1.0);
    let thumb_h = (tr * ratio).clamp(SCROLLBAR_MIN_THUMB_DP.min(tr), tr);
    let travel = (tr - thumb_h).max(0.0);
    let thumb_y = (clamped / max_scroll) * travel;

    ScrollbarMetrics {
        visible: true,
        max_scroll,
        thumb_height_dp: thumb_h,
        thumb_offset_dp: thumb_y,
        clamped_offset: clamped,
    }
}

/// Maps a pointer Y position on the scrollbar track back into a strictly clamped scroll offset.
pub fn scroll_offset_from_track_y(
    pointer_y: f32,
    track_h_dp: f32,
    thumb_h_dp: f32,
    viewport_h: f32,
    content_h: f32,
) -> f32 {
    let max_scroll = (content_h - viewport_h).max(0.0);
    if max_scroll <= 0.0 || !pointer_y.is_finite() || !track_h_dp.is_finite() {
        return 0.0;
    }
    let travel = (track_h_dp - thumb_h_dp).max(1.0);
    let centered = (pointer_y - thumb_h_dp * 0.5).clamp(0.0, travel);
    clamp_scroll_offset((centered / travel) * max_scroll, viewport_h, content_h)
}

/// Renders a vertical Neo-Brutalist `12dp` bordered scrollbar rail paired with `scroll_key`.
pub fn neo_scrollbar_v<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    scroll_key: &'static str,
    state: ScrollState,
    on_drag_state: impl Fn(&mut S, bool, bool, &mut Tx) + Clone + 'static,
) -> El {
    let track_h = state.viewport_h.max(1.0);
    let metrics = compute_scrollbar_metrics(state.viewport_h, state.content_h, state.offset_y, track_h);
    if !metrics.visible {
        return el().w(0.0).h_full();
    }

    let c = skin.colors();
    let b = skin.border_widths();

    // Drive thumb highlight purely from Rune's native zero-state `hover_group` + `press_group`
    // so releasing outside the rail, cancelling a drag, or clicking without moving can NEVER
    // latch the thumb stuck yellow via stale closure booleans.
    let thumb = apply_inset_border(
        el().key(format!("{scroll_key}-thumb"))
            .absolute(0.0, metrics.thumb_offset_dp)
            .w_full()
            .h(metrics.thumb_height_dp)
            .group_press()
            .fill(c.surface_card)
            .group_fill(c.accent_primary)
            .press_fill(c.accent_primary)
            .group_border(c.border_strong)
            .press_border(c.border_strong)
            .cursor(if state.dragging {
                Cursor::Grabbing
            } else {
                Cursor::Grab
            }),
        b.standard,
        c.border_strong,
        ctx.scale_factor,
    );

    let vp_h = state.viewport_h;
    let ct_h = state.content_h;
    let thumb_h = metrics.thumb_height_dp;
    let drag_cb = on_drag_state;

    let track = el()
        .key(format!("{scroll_key}-scrollbar"))
        .role("scrollbar")
        .hover_group()
        .press_group()
        .pin(None, Some(0.0), Some(0.0), Some(0.0))
        .w(SCROLLBAR_WIDTH_DP)
        .fill(c.surface_subtle)
        .cursor(if state.dragging {
            Cursor::Grabbing
        } else {
            Cursor::Pointer
        })
        .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
            let eff_track = drag.h.max(track_h);
            let next_y = scroll_offset_from_track_y(drag.y, eff_track, thumb_h, vp_h, ct_h);
            let active_drag = matches!(drag.phase, Phase::Down | Phase::Move)
                && !drag.cancelled
                && !drag.escaped;
            tx.set_cursor(if active_drag {
                Some(Cursor::Grabbing)
            } else {
                None
            });
            drag_cb(s, false, active_drag, tx);
            if !drag.cancelled && !drag.escaped {
                tx.scroll_bar_to(scroll_key, 0.0, next_y);
            }
        })
        .child(thumb);

    apply_inset_border_sides(
        track,
        [0.0, 0.0, 0.0, b.standard],
        c.border_strong,
        ctx.scale_factor,
    )
}

/// Reusable Neo-Brutalist `ScrollArea` combining a Rune vertical scroll viewport with the
/// chunky `12dp` bordered scrollbar overlay rail whenever `content_h > viewport_h`.
pub fn scroll_area<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    scroll_key: &'static str,
    state: ScrollState,
    content: El,
    on_scroll_pos: impl Fn(&mut S, ScrollPos, &mut Tx) + 'static,
    on_scrollbar_ui: impl Fn(&mut S, bool, bool, &mut Tx) + Clone + 'static,
) -> El {
    let viewport = col()
        .key(scroll_key)
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .on_scroll_offset_state(on_scroll_pos)
        .child(content);

    let bar = neo_scrollbar_v(skin, ctx, scroll_key, state, on_scrollbar_ui);

    // Out-of-flow right-edge overlay so showing/hiding the scrollbar never reflows page content.
    el().w_full()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .child(viewport)
        .child(bar)
}
