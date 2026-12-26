//! Overlays & navigation widgets:
//! `#12 Modal`, `#13 BottomSheet`, `#14 CommandPalette`, `#15 Toast`,
//! `#18 Tabs`, `#19 Accordion`, and `#20 Tooltip`.

use rune::{
    Anim, Color, Cursor, Drag, El, Key, KeyEvent, Phase, ScrollSpec, Shape, TextEdit, Tx, col, el,
    row, text,
};

use crate::controls::{apply_focus_ring, apply_inset_focus_ring};
use crate::display::kbd;
use crate::elevation::{ElevationTier, ShadowPolarity, elevated_surface, resolve_shadow};
use crate::shaders::modal_scrim_layer;
use crate::skin::{Skin, ThemeContext, tonal_hover_accent, tonal_hover_surface};
use crate::snap::{
    apply_inset_border, apply_inset_border_sides, shadow_gutter_dp, snap_dp,
    with_directional_shadow_gutter,
};

/// Crisp `2dp` geometric close `×` vector owned by library overlay chrome.
fn chrome_close_icon(color: Color, scale_factor: f32) -> El {
    let w = snap_dp(2.0, scale_factor);
    let shape = Shape::new()
        .stroke(vec![[3.5, 3.5], [12.5, 12.5]], w, color)
        .stroke(vec![[12.5, 3.5], [3.5, 12.5]], w, color)
        .view_box(16.0, 16.0);
    el().size(14.0, 14.0).shape(shape)
}

/// Library-owned root/overlay host container that automatically applies instant opaque overlay
/// mount/unmount transitions (zero fade-in or exit ghosting) so consumer apps never have to wire
/// Rune `instant_entrances` / `child_exit_*` modifiers on their root container.
pub fn overlay_host(app: El, overlays: impl IntoIterator<Item = El>) -> El {
    let mut host = el()
        .w_full()
        .h_full()
        .instant_entrances()
        .child_exit_motion(Anim::INSTANT)
        .child_exit_opacity_motion(Anim::INSTANT)
        .child(app);
    for ov in overlays {
        host = host.child(ov);
    }
    host
}

/// Pure helper computing clamped viewport-centered coordinates `[x, y]` for overlays/modals.
pub fn modal_centered_origin(
    viewport_w: f32,
    viewport_h: f32,
    modal_w: f32,
    modal_h: f32,
    safe_margin: f32,
) -> [f32; 2] {
    let m = if safe_margin.is_finite() {
        safe_margin.max(0.0)
    } else {
        0.0
    };
    let vw = if viewport_w.is_finite() { viewport_w.max(0.0) } else { 0.0 };
    let vh = if viewport_h.is_finite() { viewport_h.max(0.0) } else { 0.0 };
    let x = ((vw - modal_w) * 0.5).max(m);
    let y = ((vh - modal_h) * 0.5).max(m);
    [x, y]
}

// ============================================================================
// #12 Modal (Halftone GPU Scrim)
// ============================================================================

/// `#12 Modal` — Centered `Tier 4` dialog (`8dp` hard shadow) over the procedural WGSL
/// `Halftone` GPU scrim; closes on `Escape` or scrim click. Scrollable body fits short viewports.
#[allow(clippy::too_many_arguments)]
pub fn modal<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    body: El,
    footer: Option<El>,
    width_dp: f32,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    modal_with_return(skin, ctx, key, title, body, footer, width_dp, None, on_close)
}

/// `#12 Modal` with optional native Rune [`El::focus_return`] key so closing restores focus to
/// the launching trigger control.
#[allow(clippy::too_many_arguments)]
pub fn modal_with_return<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    body: El,
    footer: Option<El>,
    width_dp: f32,
    focus_return_key: Option<&'static str>,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let close_scrim = on_close.clone();
    let close_btn = on_close.clone();
    let close_esc = on_close;

    let header = apply_inset_border_sides(
        row()
            .w_full()
            .px(sp.s5)
            .py(sp.s4)
            .gap(sp.s3)
            .justify_between()
            .center_y()
            .fill(c.surface_subtle)
            .child(
                el().grow(1.0).min_w(0.0).child(
                    text(title)
                        .wrap()
                        .font(t.heading_2.to_text_style())
                        .color(c.text_primary),
                ),
            )
            .child(apply_focus_ring(
                el().key(format!("{key}-close"))
                    .role("button")
                    .label("Close dialog")
                    .press_group()
                    .focusable(true)
                    .press_on_return()
                    .min_w(ctx.min_hit_target_dp().max(32.0))
                    .min_h(ctx.min_hit_target_dp().max(32.0))
                    .center()
                    .cursor(Cursor::Pointer)
                    .on_press(close_btn)
                    .child(apply_inset_border(
                        el().group_press()
                            .press_offset(1.5, 1.5)
                            .size(32.0, 32.0)
                            .center()
                            .fill(c.surface_card)
                            .hover(tonal_hover_surface(skin))
                            .child(chrome_close_icon(c.text_primary, ctx.scale_factor)),
                        b.standard,
                        c.border_strong,
                        ctx.scale_factor,
                    )),
                skin,
                ctx.scale_factor,
            )),
        [0.0, 0.0, b.strong, 0.0],
        c.border_strong,
        ctx.scale_factor,
    );

    let panel_w = width_dp.min((ctx.viewport_size.0 - sp.s8).max(240.0));
    let max_body_h = (ctx.viewport_size.1 - 180.0).max(120.0);
    let body_scroll = col()
        .key(format!("{key}-body"))
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        .shrink()
        .max_h(max_body_h)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(sp.s5)
        .gap(sp.s3)
        .child(body);

    let mut panel = col()
        .w(panel_w)
        .fill(c.surface_card)
        .child(header)
        .child(body_scroll);

    if let Some(foot) = footer {
        let foot_bar = apply_inset_border_sides(
            row()
                .w_full()
                .px(sp.s5)
                .py(sp.s3)
                .justify_end()
                .flex_wrap()
                .gap(sp.s3)
                .fill(c.surface_subtle)
                .child(foot),
            [b.standard, 0.0, 0.0, 0.0],
            c.border_strong,
            ctx.scale_factor,
        );
        panel = panel.child(foot_bar);
    }

    let panel_border = apply_inset_border(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert(),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    panel = panel.child(panel_border);
    let g = shadow_gutter_dp(skin, ElevationTier::Tier4);
    let dialog = with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier4,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            panel,
        ),
        g,
    );

    let mut root = col()
        .key(key)
        .role("dialog")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .instant_changes()
        .instant_entrances()
        .modal_trap()
        .a11y_modal()
        .on_escape(close_esc)
        .child(
            el().key(format!("{key}-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(close_scrim)
                .child(modal_scrim_layer(skin)),
        )
        .child(dialog);
    if let Some(ret) = focus_return_key {
        root = root.focus_return(ret);
    }
    root
}

/// `#12 Lightbox` — Full-bleed (`padding: 0`, non-scrolling) media/poster modal preserving
/// `>= 24dp` safe vertical margin (including `Tier 4` shadow gutter), `modal_trap()`,
/// `a11y_modal()`, instant mount/unmount transitions, `Escape` dismissal, and `focus_return()`.
pub fn lightbox_with_return<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    media: El,
    focus_return_key: Option<&'static str>,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let b = skin.border_widths();
    let g = shadow_gutter_dp(skin, ElevationTier::Tier4);
    let safe_margin_v = 24.0_f32;
    let safe_margin_h = 24.0_f32;
    let max_w = (ctx.viewport_size.0 - safe_margin_h * 2.0 - g).max(160.0);
    let max_h = (ctx.viewport_size.1 - safe_margin_v * 2.0 - g).max(160.0);
    let close_scrim = on_close.clone();
    let close_btn = on_close.clone();
    let close_esc = on_close;

    let close_el = apply_inset_focus_ring(
        el().key(format!("{key}-close"))
            .role("button")
            .label("Close lightbox")
            .press_group()
            .focusable(true)
            .press_on_return()
            .pin(None, Some(8.0), Some(8.0), None)
            .min_w(ctx.min_hit_target_dp().max(32.0))
            .min_h(ctx.min_hit_target_dp().max(32.0))
            .center()
            .cursor(Cursor::Pointer)
            .on_press(close_btn)
            .child(apply_inset_border(
                el().group_press()
                    .press_offset(1.5, 1.5)
                    .size(32.0, 32.0)
                    .center()
                    .fill(c.surface_card)
                    .hover(tonal_hover_surface(skin))
                    .child(chrome_close_icon(c.text_primary, ctx.scale_factor)),
                b.standard,
                c.border_strong,
                ctx.scale_factor,
            )),
        skin,
        ctx.scale_factor,
    );

    let panel_border = apply_inset_border(
        el().key(format!("{key}-border"))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .inert(),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    let panel = el()
        .max_w(max_w)
        .max_h(max_h)
        .clip_x()
        .clip_y()
        .fill(c.surface_card)
        .child(media)
        .child(panel_border)
        .child(close_el);

    let dialog = with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier4,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            panel,
        ),
        g,
    );

    let mut root = col()
        .key(key)
        .role("dialog")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .py(safe_margin_v)
        .px(safe_margin_h)
        .center()
        .instant_changes()
        .instant_entrances()
        .modal_trap()
        .a11y_modal()
        .on_escape(close_esc)
        .child(
            el().key(format!("{key}-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(close_scrim)
                .child(modal_scrim_layer(skin)),
        )
        .child(dialog);
    if let Some(ret) = focus_return_key {
        root = root.focus_return(ret);
    }
    root
}

// ============================================================================
// #13 BottomSheet
// ============================================================================

/// `#13 BottomSheet` — Anchored bottom `Tier 4` sheet over `Halftone` scrim with chunky `40dp × 4dp`
/// drag handle and OS safe-area + keyboard bottom inset.
pub fn bottom_sheet<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    body: El,
    on_dismiss: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    bottom_sheet_with_return(skin, ctx, key, title, body, None, on_dismiss)
}

/// `#13 BottomSheet` with optional native Rune [`El::focus_return`] key.
#[allow(clippy::too_many_arguments)]
pub fn bottom_sheet_with_return<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &str,
    title: &str,
    body: El,
    focus_return_key: Option<&str>,
    on_dismiss: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let scrim_cb = on_dismiss.clone();
    let btn_cb = on_dismiss.clone();
    let esc_cb = on_dismiss.clone();

    let drag_dismiss = on_dismiss;
    let handle = el()
        .key(format!("{key}-handle"))
        .w_full()
        .min_h(32.0)
        .py(sp.s2)
        .center()
        .cursor(Cursor::Grab)
        .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
            let active = matches!(drag.phase, Phase::Down | Phase::Move)
                && !drag.cancelled
                && !drag.escaped;
            tx.set_cursor(if active {
                Some(Cursor::Grabbing)
            } else {
                None
            });
            if matches!(drag.phase, Phase::Up)
                && !drag.cancelled
                && !drag.escaped
                && drag.dy >= 64.0
            {
                drag_dismiss(s, tx);
            }
        })
        .child(el().size(40.0, 4.0).fill(c.border_strong));

    let header = row()
        .w_full()
        .px(sp.s4)
        .pb(sp.s3)
        .gap(sp.s2)
        .justify_between()
        .center_y()
        .child(
            el().grow(1.0).min_w(0.0).child(
                text(title)
                    .wrap()
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            ),
        )
        .child(apply_focus_ring(
            el().key(format!("{key}-dismiss"))
                .role("button")
                .label("Dismiss sheet")
                .focusable(true)
                .press_on_return()
                .size(48.0, 48.0)
                .center()
                .cursor(Cursor::Pointer)
                .hover(tonal_hover_surface(skin))
                .on_press(btn_cb)
                .child(chrome_close_icon(c.text_primary, ctx.scale_factor)),
            skin,
            ctx.scale_factor,
        ));

    let max_body_h = (ctx.viewport_size.1 - 140.0 - ctx.bottom_inset_dp()).max(120.0);
    let body_scroll = col()
        .key(format!("{key}-body"))
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        .shrink()
        .max_h(max_body_h)
        .scroll(ScrollSpec { stick_bottom: false })
        .px(sp.s4)
        .pb(shadow_gutter_dp(skin, ElevationTier::Tier1))
        .gap(sp.s3)
        .child(body);

    let sheet = apply_inset_border_sides(
        col()
            .w_full()
            .pb(sp.s4 + ctx.bottom_inset_dp())
            .fill(c.surface_card)
            .child(handle)
            .child(header)
            .child(body_scroll),
        [b.strong, b.strong, 0.0, b.strong],
        c.border_strong,
        ctx.scale_factor,
    );

    // IMPORTANT: `col()` (vertical flex!) so `justify_end()` pins the sheet to the BOTTOM edge.
    let mut root = col()
        .key(key)
        .role("dialog")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .justify_end()
        .instant_changes()
        .instant_entrances()
        .modal_trap()
        .a11y_modal()
        .on_escape(esc_cb)
        .child(
            el().key(format!("{key}-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(scrim_cb)
                .child(modal_scrim_layer(skin)),
        )
        .child(sheet);
    if let Some(ret) = focus_return_key {
        root = root.focus_return(ret);
    }
    root
}

// ============================================================================
// #14 CommandPalette (`Ctrl+K` / `Cmd+K`)
// ============================================================================

/// Single command entry inside [`command_palette`].
#[derive(Clone, Copy, Debug)]
pub struct CommandItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub shortcut: &'a [&'a str],
}

/// Pure case-insensitive filter returning matching indices into `items`.
pub fn filter_commands(items: &[CommandItem<'_>], query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return (0..items.len()).collect();
    }
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            item.label.to_ascii_lowercase().contains(&q)
                || item.id.to_ascii_lowercase().contains(&q)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Returns `true` when `ev` matches `Ctrl+K` or `Cmd+K` across Linux/Wayland, Windows, macOS,
/// Web, and synthetic test events.
///
/// Note: On Linux/Windows/WASM, Rune maps `Ctrl` to `mods.cmd` and emits `Key::Command('k')`
/// rather than `Key::Text("k")`, so all representations are matched here.
pub fn is_command_palette_shortcut(ev: &KeyEvent) -> bool {
    match &ev.key {
        Key::Command(c) => c.eq_ignore_ascii_case(&'k'),
        Key::Text(s) if s.eq_ignore_ascii_case("k") => ev.mods.ctrl || ev.mods.cmd,
        Key::Text(s) if s == "\x0b" => ev.mods.ctrl,
        _ => false,
    }
}

/// Returns `true` when `ev` matches `Alt+<ch>` across Linux/Wayland, X11, Windows, macOS,
/// Web, and synthetic test events (rejecting `Ctrl+Alt` / AltGr, `Cmd`, and `Logo` chords).
///
/// On Linux/Wayland (Rune `fe9b5cf`), `Alt+1` / `Alt+T` arrive with `ev.mods.alt == true` and
/// `ev.key == Key::Text("1")` / `Key::Text("t")` (or uppercase with `Shift`). Passing
/// `tx.key_base()` additionally matches layouts where Option/Alt remaps the emitted character.
pub fn is_alt_shortcut(ev: &KeyEvent, key_base: Option<char>, ch: char) -> bool {
    if !ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || ev.mods.logo {
        return false;
    }
    match &ev.key {
        Key::Text(s) => {
            let mut chars = s.chars();
            if let (Some(c), None) = (chars.next(), chars.next())
                && c.eq_ignore_ascii_case(&ch)
            {
                return true;
            }
            key_base.is_some_and(|b| b.eq_ignore_ascii_case(&ch))
        }
        _ => key_base.is_some_and(|b| b.eq_ignore_ascii_case(&ch)),
    }
}

/// Discrete keyboard transitions produced by [`resolve_palette_key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteKeyAction {
    /// Move the active listbox row index to the given position in the filtered list.
    Move(usize),
    /// Execute the command at the given position in the filtered list.
    Execute(usize),
}

/// Pure keyboard stepping helper for `#14 CommandPalette`.
///
/// Supports `ArrowDown` / `ArrowUp`, `Tab` / `Shift+Tab` (wrapping cleanly without leaving the
/// autofocused search input), `Home` / `End`, and `Enter`.
pub fn resolve_palette_key(
    active: usize,
    len: usize,
    ev: &KeyEvent,
) -> Option<PaletteKeyAction> {
    if len == 0 {
        return None;
    }
    let idx = active.min(len - 1);
    match ev.key {
        Key::Down => Some(PaletteKeyAction::Move((idx + 1) % len)),
        Key::Up => Some(PaletteKeyAction::Move(if idx == 0 { len - 1 } else { idx - 1 })),
        Key::Tab if ev.mods.shift => {
            Some(PaletteKeyAction::Move(if idx == 0 { len - 1 } else { idx - 1 }))
        }
        Key::Tab => Some(PaletteKeyAction::Move((idx + 1) % len)),
        Key::Home => Some(PaletteKeyAction::Move(0)),
        Key::End => Some(PaletteKeyAction::Move(len - 1)),
        Key::Enter => Some(PaletteKeyAction::Execute(idx)),
        _ => None,
    }
}

/// `#14 CommandPalette` with full `ArrowUp`/`ArrowDown`/`Tab`/`Shift+Tab`/`Home`/`End`/`Enter`/`Escape`
/// keyboard navigation, scrollable list capped inside short viewports, and native [`El::modal_trap`]
/// focus containment.
#[allow(clippy::too_many_arguments)]
pub fn command_palette_nav<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    query: &TextEdit,
    items: &[CommandItem<'_>],
    active_index: usize,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    on_active_change: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    command_palette_nav_with_return(
        skin,
        ctx,
        key,
        query,
        items,
        active_index,
        None,
        lens,
        on_active_change,
        on_select,
        on_close,
    )
}

/// `#14 CommandPalette` with optional native Rune [`El::focus_return`] key.
#[allow(clippy::too_many_arguments)]
pub fn command_palette_nav_with_return<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    query: &TextEdit,
    items: &[CommandItem<'_>],
    active_index: usize,
    focus_return_key: Option<&'static str>,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    on_active_change: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let matched = filter_commands(items, &query.text);
    let clamped_active = if matched.is_empty() {
        0
    } else {
        active_index.min(matched.len() - 1)
    };
    let close_scrim = on_close.clone();
    let close_esc = on_close;

    let safe_margin = sp.s4;
    let panel_w = 560.0_f32.min((ctx.viewport_size.0 - safe_margin * 2.0).max(240.0));
    let top_pad = (ctx.viewport_size.1 * 0.12).clamp(safe_margin + ctx.safe_area.top, 96.0);
    let row_h = ctx.min_hit_target_dp().max(42.0);
    let max_list_h = (ctx.viewport_size.1 - top_pad - safe_margin - 72.0).max(row_h * 2.0);
    let scroll_scope = format!("{key}-scroll");

    let matched_for_key = matched.clone();
    let nav_cb = on_active_change;
    let enter_cb = on_select.clone();
    let scroll_scope_for_key = scroll_scope.clone();
    let key_nav = move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
        if let Some(action) = resolve_palette_key(clamped_active, matched_for_key.len(), ev) {
            match action {
                PaletteKeyAction::Move(next) => {
                    nav_cb(s, next, tx);
                    let orig = matched_for_key[next];
                    tx.scroll_into_view_in(
                        scroll_scope_for_key.clone(),
                        format!("{key}-item-{orig}"),
                    );
                    return true;
                }
                PaletteKeyAction::Execute(pos) => {
                    let orig = matched_for_key[pos];
                    enter_cb(s, orig, tx);
                    return true;
                }
            }
        }
        // Always consume Tab/Shift+Tab inside the palette (even with 0 matches) so focus stays
        // cleanly on the autofocused search input instead of jumping to a second focus box.
        if matches!(ev.key, Key::Tab) {
            return true;
        }
        // Reset active selection to the top when editing the search query (plain typing,
        // Backspace, Delete) while letting the TextInput process the edit normally.
        let editing = !ev.mods.ctrl
            && !ev.mods.cmd
            && !ev.mods.alt
            && !ev.mods.logo
            && matches!(ev.key, Key::Text(_) | Key::Backspace | Key::Delete);
        if editing && clamped_active != 0 {
            nav_cb(s, 0, tx);
        }
        false
    };

    let sel_bg = if skin.mode().is_dark() {
        c.surface_subtle
    } else {
        c.accent_primary
    };
    let search = apply_inset_border_sides(
        row()
            .w_full()
            .px(sp.s4)
            .py(sp.s3)
            .gap(sp.s2)
            .center_y()
            .fill(c.surface_subtle)
            .child(
                text(">")
                    .font(t.mono_md.to_text_style())
                    .color(c.text_primary),
            )
            .child(
                rune::text_input(query, t.body_md.to_text_style())
                    .key(format!("{key}-search"))
                    .label("Command search")
                    .grow(1.0)
                    .min_w(0.0)
                    .min_h(28.0)
                    .focusable(true)
                    .autofocus()
                    .no_focus_ring()
                    .single_line()
                    .color(c.text_primary)
                    .caret_color(c.text_primary)
                    .selection_color(sel_bg)
                    .placeholder("Type a command...", c.text_muted)
                    .on_key_preview(key_nav.clone())
                    .on_edit(lens),
            )
            .child(kbd(skin, ctx, "ESC")),
        [0.0, 0.0, b.strong, 0.0],
        c.border_strong,
        ctx.scale_factor,
    );

    let mut list = col().w_full().role("listbox");
    if matched.is_empty() {
        list = list.child(
            el().w_full()
                .padding(sp.s5)
                .center()
                .child(
                    text("No matching commands")
                        .font(t.body_md.to_text_style())
                        .color(c.text_muted),
                ),
        );
    } else {
        for (pos, &orig_idx) in matched.iter().enumerate() {
            let item = items[orig_idx];
            let is_active = pos == clamped_active;
            let cb = on_select.clone();
            let mut keys = row().gap(4.0);
            for k in item.shortcut {
                keys = keys.child(kbd(skin, ctx, k));
            }
            // Rows are non-Tab-stoppable so Tab never creates a competing second highlight box;
            // all keyboard traversal is driven through the autofocused search input / dialog.
            let mut r = row()
                .key(format!("{key}-item-{orig_idx}"))
                .role("option")
                .label(item.label)
                .w_full()
                .min_h(row_h)
                .px(sp.s4)
                .gap(sp.s2)
                .justify_between()
                .center_y()
                .cursor(Cursor::Pointer)
                .fill(if is_active {
                    c.accent_primary
                } else {
                    c.surface_card
                })
                .hover(if is_active {
                    tonal_hover_accent(skin)
                } else {
                    tonal_hover_surface(skin)
                })
                .on_press(move |s: &mut S, tx: &mut Tx| cb(s, orig_idx, tx))
                .child(
                    el().grow(1.0).min_w(0.0).clip_x().child(
                        text(item.label)
                            .single_line()
                            .font(t.label_md.to_text_style())
                            .color(if is_active {
                                c.text_on_accent
                            } else {
                                c.text_primary
                            }),
                    ),
                )
                .child(keys);
            // Crisp inset active bar strictly inside the panel's `2.5dp` outer border (zero bleed).
            if is_active {
                r = apply_inset_border_sides(
                    r,
                    [0.0, 0.0, 0.0, 6.0],
                    c.focus_ring_outer,
                    ctx.scale_factor,
                );
            }
            r = apply_inset_border_sides(
                r,
                [0.0, 0.0, b.hairline, 0.0],
                c.border_subtle,
                ctx.scale_factor,
            );
            list = list.child(r);
        }
    }

    let list_viewport = col()
        .key(scroll_scope)
        .w_full()
        .max_h(max_list_h)
        .min_h(0.0)
        .shrink()
        .scroll(ScrollSpec { stick_bottom: false })
        .child(list);

    let panel_border = apply_inset_border(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert(),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    let panel = col()
        .w(panel_w)
        .fill(c.surface_card)
        .child(search)
        .child(list_viewport)
        .child(panel_border);

    let g = shadow_gutter_dp(skin, ElevationTier::Tier4);
    let dialog = with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier4,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            panel,
        ),
        g,
    );

    let mut root = el()
        .key(key)
        .role("dialog")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .instant_changes()
        .instant_entrances()
        .modal_trap()
        .a11y_modal()
        .on_escape(close_esc)
        .on_key(key_nav)
        .child(
            el().key(format!("{key}-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(close_scrim)
                .child(modal_scrim_layer(skin)),
        )
        .child(
            col()
                .w_full()
                .h_full()
                .pt(top_pad)
                .px(safe_margin)
                .justify_start()
                .items_center()
                .child(dialog),
        );
    if let Some(ret) = focus_return_key {
        root = root.focus_return(ret);
    }
    root
}

/// `#14 CommandPalette` — Viewport-centered `Ctrl+K`/`Cmd+K` `Tier 4` launcher over `Halftone`
/// scrim, clamped safely inside root viewport bounds with trailing `Kbd` shortcut badges.
#[allow(clippy::too_many_arguments)]
pub fn command_palette<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    query: &TextEdit,
    items: &[CommandItem<'_>],
    active_index: usize,
    lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_close: impl Fn(&mut S, &mut Tx) + Clone + 'static,
) -> El {
    command_palette_nav(
        skin,
        ctx,
        key,
        query,
        items,
        active_index,
        lens,
        |_, _, _| {},
        on_select,
        on_close,
    )
}

// ============================================================================
// #15 Toast
// ============================================================================

/// Semantic tone for [`toast`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastTone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

/// `#15 Toast` — Non-blocking `Tier 4` notification banner with colored status strip and dismiss.
pub fn toast<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    message: &str,
    tone: ToastTone,
    on_dismiss: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    toast_with_action(skin, ctx, key, title, message, tone, None, on_dismiss)
}

/// `#15 Toast` with an optional inline action slot (e.g., `Undo`, `Retry`) rendered inside the
/// bordered toast card before the dismiss `×` button.
#[allow(clippy::too_many_arguments)]
pub fn toast_with_action<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    message: &str,
    tone: ToastTone,
    action: Option<El>,
    on_dismiss: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let strip_color = match tone {
        ToastTone::Info => c.accent_secondary,
        ToastTone::Success => c.status_success,
        ToastTone::Warning => c.status_warning,
        ToastTone::Danger => c.status_danger,
    };

    let gutter = shadow_gutter_dp(skin, ElevationTier::Tier4);
    let max_toast_w = (ctx.viewport_size.0 - sp.s4 * 2.0 - gutter).clamp(200.0, 460.0);
    let min_toast_w = 280.0_f32.min(max_toast_w);
    let mut face_row = row()
        .min_w(min_toast_w)
        .max_w(max_toast_w)
        .items_stretch()
        .fill(c.surface_card)
        .child(el().w(8.0).fill(strip_color))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .px(sp.s3)
                .py(sp.s3)
                .gap(2.0)
                .justify_center()
                .child(
                    text(t.label_sm.format_text(title))
                        .wrap()
                        .font(t.label_sm.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text(message)
                        .wrap()
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        );
    if let Some(act) = action {
        face_row = face_row.child(
            row()
                .key(format!("{key}-action"))
                .pr(sp.s2)
                .py(sp.s2)
                .center_y()
                .child(act),
        );
    }
    let dismiss_sz = ctx.min_hit_target_dp().max(36.0);
    face_row = face_row.child(
        el().center_y().child(apply_inset_focus_ring(
            el().key(format!("{key}-dismiss"))
                .role("button")
                .label("Dismiss notification")
                .focusable(true)
                .press_on_return()
                .size(dismiss_sz, dismiss_sz)
                .center()
                .cursor(Cursor::Pointer)
                .hover(tonal_hover_surface(skin))
                .on_press(on_dismiss)
                .child(chrome_close_icon(c.text_primary, ctx.scale_factor)),
            skin,
            ctx.scale_factor,
        )),
    );
    let face = apply_inset_border(face_row, b.strong, c.border_strong, ctx.scale_factor);

    with_directional_shadow_gutter(
        elevated_surface(
            skin,
            ElevationTier::Tier4,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            face,
        ),
        gutter,
    )
}

// ============================================================================
// #18 Tabs
// ============================================================================

/// `#18 Tabs` — Horizontal bordered tab strip with press/hover feedback; active tab fills with
/// `accent.primary` (`#000000` ink) and sits flush (`Tier 0`).
pub fn tabs<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    labels: &[&str],
    active: usize,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let mut strip = row().key(key).role("tablist");
    let count = labels.len();

    for (idx, label) in labels.iter().enumerate() {
        let is_active = idx == active;
        let cb = on_select.clone();
        let key_cb = on_select.clone();
        let side_borders = [
            b.standard,
            b.standard,
            b.standard,
            if idx == 0 { b.standard } else { 0.0 },
        ];
        let face = apply_inset_border_sides(
            el().group_press()
                .press_offset(1.5, 1.5)
                .min_h(ctx.min_hit_target_dp().max(36.0))
                .px(14.0)
                .center()
                .fill(if is_active {
                    c.accent_primary
                } else {
                    c.surface_card
                })
                .hover(if is_active {
                    tonal_hover_accent(skin)
                } else {
                    tonal_hover_surface(skin)
                })
                .clip_x()
                .child(
                    text(t.label_sm.format_text(label))
                        .single_line()
                        .font(t.label_sm.to_text_style())
                        .color(if is_active {
                            c.text_on_accent
                        } else {
                            c.text_primary
                        }),
                ),
            side_borders,
            c.border_strong,
            ctx.scale_factor,
        );
        let tab = el()
            .key(format!("{key}-{idx}"))
            .role("tab")
            .label(*label)
            .press_group()
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                if count == 0 {
                    return false;
                }
                let next = match ev.key {
                    Key::Right => (idx + 1) % count,
                    Key::Left => {
                        if idx == 0 {
                            count - 1
                        } else {
                            idx - 1
                        }
                    }
                    Key::Home => 0,
                    Key::End => count - 1,
                    _ => return false,
                };
                key_cb(s, next, tx);
                tx.focus(format!("{key}-{next}"), true);
                true
            })
            .on_press(move |s: &mut S, tx: &mut Tx| cb(s, idx, tx))
            .child(face);
        strip = strip.child(apply_inset_focus_ring(tab, skin, ctx.scale_factor));
    }
    strip
}

/// `#18 Tabs` wrapped in a horizontal scroll viewport with a crisp non-gradient overflow edge
/// border and right scroll cue (`›`) so narrow viewports scroll cleanly instead of slicing tab
/// labels mid-letter.
pub fn tabs_scrollable<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    labels: &[&str],
    active: usize,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let b = skin.border_widths();
    let t = skin.typography();
    let scroll_key = format!("{key}-scroll");
    let min_h = ctx.min_hit_target_dp().max(36.0);
    let inner = tabs(skin, ctx, key, labels, active, on_select);
    let viewport = el()
        .key(scroll_key.clone())
        .grow(1.0)
        .min_w(0.0)
        .scroll_x()
        .child(inner);
    let scroll_cue = apply_inset_border_sides(
        el().key(format!("{key}-scroll-cue"))
            .role("button")
            .label("Scroll tabs right")
            .focusable(true)
            .press_on_return()
            .w(28.0)
            .min_h(min_h)
            .center()
            .fill(c.surface_subtle)
            .hover(tonal_hover_surface(skin))
            .cursor(Cursor::Pointer)
            .on_press(move |_s: &mut S, tx: &mut Tx| {
                tx.scroll_to_x(scroll_key.clone(), 9999.0);
            })
            .child(
                text("›")
                    .single_line()
                    .font(t.mono_md.to_text_style())
                    .color(c.text_primary),
            ),
        [b.standard, b.standard, b.standard, b.standard],
        c.border_strong,
        ctx.scale_factor,
    );
    row()
        .w_full()
        .min_w(0.0)
        .items_stretch()
        .child(viewport)
        .child(scroll_cue)
}

// ============================================================================
// #19 Accordion
// ============================================================================

/// `#19 Accordion` — Bordered collapsible section (`Tier 2`) with rotating geometric chevron.
pub fn accordion<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    expanded: bool,
    content: El,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let chev_w = snap_dp(b.standard, ctx.scale_factor);
    let chev = if expanded {
        Shape::new()
            .stroke(vec![[3.0, 10.0], [8.0, 5.0], [13.0, 10.0]], chev_w, c.text_primary)
            .view_box(16.0, 16.0)
    } else {
        Shape::new()
            .stroke(vec![[3.0, 6.0], [8.0, 11.0], [13.0, 6.0]], chev_w, c.text_primary)
            .view_box(16.0, 16.0)
    };

    let header = apply_inset_focus_ring(
        row()
            .key(key)
            .role("button")
            .label(title)
            .focusable(true)
            .press_on_return()
            .w_full()
            .min_h(ctx.min_hit_target_dp().max(44.0))
            .px(sp.s4)
            .justify_between()
            .center_y()
            .cursor(Cursor::Pointer)
            .fill(if expanded {
                c.surface_subtle
            } else {
                c.surface_card
            })
            .hover(tonal_hover_surface(skin))
            .on_press(on_toggle)
            .child(
                text(title)
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(el().size(16.0, 16.0).shape(chev)),
        skin,
        ctx.scale_factor,
    );

    let mut panel = col().w_full().fill(c.surface_card).child(header);
    if expanded {
        panel = panel.child(apply_inset_border_sides(
            col().w_full().padding(sp.s4).child(content),
            [b.standard, 0.0, 0.0, 0.0],
            c.border_strong,
            ctx.scale_factor,
        ));
    }
    let panel_border = apply_inset_border(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert(),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    panel = panel.child(panel_border);
    elevated_surface(
        skin,
        ElevationTier::Tier2,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
        panel,
    )
    .w_full()
}

// ============================================================================
// #20 Tooltip
// ============================================================================

/// `#20 Tooltip` — High-contrast inverted `Tier 3` callout (`#000000` fill + `#F4F4F0` text in
/// Light Mode; inverted in Dark Mode, `2dp` border, hard offset shadow).
pub fn tooltip(skin: &dyn Skin, ctx: ThemeContext, text_content: &str) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let resolved = resolve_shadow(
        skin,
        ElevationTier::Tier3,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
    );
    let face = apply_inset_border(
        el().px(10.0)
            .py(6.0)
            .fill(c.text_primary)
            .child(
                text(text_content)
                    .font(t.mono_md.to_text_style())
                    .color(c.surface_canvas),
            ),
        b.standard,
        resolved.face_border_color,
        ctx.scale_factor,
    );
    elevated_surface(
        skin,
        ElevationTier::Tier3,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
        face,
    )
}
