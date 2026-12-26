//! RuneKit Neo-Brutalism v3.2 — Kitchen Sink Demo App.
//!
//! Consumes `neo_brutalism_rune` solely through its public API:
//! - Tab 0: Dashboard Showcase (80/15/5 restraint rule)
//! - Tab 1: Controls & Inputs
//! - Tab 2: Overlays, Nav & Display
//! - Tab 3: DatePicker & Pagination

#![forbid(unsafe_code)]

mod dashboard_tab;
mod gallery_tab;
mod icons;
mod state;

use neo_brutalism_rune::{
    AppShellConfig, ButtonConfig, ButtonVariant, NavItem, NeoBrutalismTheme, SPEC_VERSION, Skin,
    ThemeContext, ThemeMode, ToastTone, app_shell_full, apply_inset_border_sides,
    bottom_sheet_with_return, button, command_palette_nav_with_return, configure_app_fonts, kbd,
    modal_with_return, overlay_host, schedule_animation_frame, toast,
};
use rune::{AppSpec, Cx, El, ScrollPos, Tx, col, row, text};

use state::{
    COMMANDS, State, effective_bp, effective_ctx, on_key, on_key_capture, poll, run_command,
    sync_breakpoint,
};

/// Zero-state retained button shorthand delegating hover & 40ms press physics straight to Rune.
fn ks_button(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    label: &str,
    variant: ButtonVariant,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    button(
        skin,
        ctx,
        ButtonConfig::new(key, label).variant(variant),
        on_press,
    )
}

fn global_top_bar(s: &State, skin: &dyn Skin, ctx: ThemeContext, bp_label: &str) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();

    let bar = row()
        .w_full()
        .px(sp.s4)
        .pt(sp.s2)
        .pb(sp.s3)
        .gap(sp.s2)
        .center_y()
        .justify_between()
        .flex_wrap()
        .fill(c.surface_card)
        .child(
            row()
                .gap(sp.s2)
                .center_y()
                .child(
                    text(t.label_sm.format_text(&format!("v{SPEC_VERSION} · {bp_label}")))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                ),
        )
        .child(
            row()
                .gap(sp.s2)
                .flex_wrap()
                .max_w_full()
                .pb(4.0)
                .center_y()
                .child(ks_button(
                    skin,
                    ctx,
                    "top-theme",
                    if ctx.mode.is_dark() { "Dark" } else { "Light" },
                    ButtonVariant::Primary,
                    |st, _| {
                        st.mode_override =
                            Some(st.mode_override.unwrap_or(ThemeMode::Light).toggled());
                    },
                ))
                .child(ks_button(
                    skin,
                    ctx,
                    "top-density",
                    &format!("{:?}", ctx.density),
                    ButtonVariant::Secondary,
                    |st, _| st.density = st.density.toggled(),
                ))
                .child(ks_button(
                    skin,
                    ctx,
                    "top-motion",
                    if ctx.reduced_motion {
                        "Reduced"
                    } else {
                        "Motion On"
                    },
                    ButtonVariant::Secondary,
                    |st, _| {
                        let next = !st.reduced_motion_override.unwrap_or(false);
                        st.reduced_motion_override = Some(next);
                    },
                ))
                .child(ks_button(
                    skin,
                    ctx,
                    "top-mobile",
                    if s.mobile_sim { "Mobile ON" } else { "Mobile Sim" },
                    if s.mobile_sim {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                    |st, tx| {
                        st.mobile_sim = !st.mobile_sim;
                        let rm = st.reduced_motion_override.unwrap_or(false);
                        sync_breakpoint(st, 1280.0, rm);
                        schedule_animation_frame(tx, st.choreography.is_animating());
                    },
                ))
                .child(
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(ks_button(
                            skin,
                            ctx,
                            "top-palette",
                            "Search",
                            ButtonVariant::Secondary,
                            |st, _| {
                                st.palette_open = true;
                                st.palette_active_idx = 0;
                            },
                        ))
                        .child(kbd(skin, ctx, "Ctrl+K")),
                ),
        );

    apply_inset_border_sides(
        bar,
        [0.0, 0.0, b.strong, 0.0],
        c.border_strong,
        ctx.scale_factor,
    )
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let raw_ctx = ThemeContext::from_cx(cx, s.mode_override, s.density, s.reduced_motion_override);
    let ctx = effective_ctx(s, raw_ctx);
    let skin = NeoBrutalismTheme::preset_for_mode(ctx.mode);
    let (bp, _) = effective_bp(s, ctx);
    let mut chor = s.choreography;
    chor.sync_for_view(bp, ctx.reduced_motion);

    let nav_items = [
        NavItem::new("nav-0", "Dashboard", "[]", s.active_tab == 0).with_shape(icons::dashboard),
        NavItem::new("nav-1", "Controls", "##", s.active_tab == 1).with_shape(icons::controls),
        NavItem::new("nav-2", "Display", "==", s.active_tab == 2).with_shape(icons::display),
        NavItem::new("nav-3", "Dates", "<>", s.active_tab == 3).with_shape(icons::dates),
    ];

    let mut extra_overlays = Vec::new();
    let content = match s.active_tab {
        0 => dashboard_tab::view(s, skin, ctx, bp),
        1 => gallery_tab::controls_tab(s, skin, ctx, bp),
        2 => gallery_tab::display_tab(s, skin, ctx, bp),
        _ => {
            let (el_body, sheets) = gallery_tab::dates_tab(s, skin, ctx, bp);
            extra_overlays = sheets;
            el_body
        }
    };

    let route_key = match s.active_tab {
        0 => "route-dashboard",
        1 => "route-controls",
        2 => "route-display",
        _ => "route-dates",
    };
    let shell_cfg = AppShellConfig::new(&nav_items, chor)
        .title("RuneKit")
        .subtitle("Neo-Brutalism v3.2")
        .route_key(route_key)
        .scroll_state(s.scroll_state)
        .sidebar_collapsed(s.sidebar_collapsed)
        .sidebar_width_dp(s.sidebar_width_dp)
        .top_bar(global_top_bar(s, skin, ctx, &format!("{bp:?}")));

    let shell = app_shell_full(
        skin,
        ctx,
        shell_cfg,
        content,
        |st: &mut State, idx, _tx: &mut Tx| {
            // Scroll reset on route change is handled automatically by `AppShell` (`route_key`).
            st.active_tab = idx;
        },
        |st: &mut State, pos: ScrollPos, _tx: &mut Tx| {
            st.scroll_state.update_from_pos(pos);
        },
        |st: &mut State, _hovered, _dragging, _tx: &mut Tx| {
            let _ = st;
        },
        Some(|st: &mut State, _tx: &mut Tx| {
            st.sidebar_collapsed = !st.sidebar_collapsed;
        }),
        Some(|st: &mut State, next_w: f32, _tx: &mut Tx| {
            st.sidebar_width_dp = next_w;
        }),
    );

    let mut overlays = extra_overlays;
    if s.modal_open {
        let c = skin.colors();
        let t = skin.typography();
        overlays.push(modal_with_return(
            skin,
            ctx,
            "ks-modal",
            "Halftone Modal Dialog",
            text("This Tier 4 modal sits over the full-viewport procedural WGSL Halftone GPU scrim with a solid 8dp hard offset shadow.")
                .wrap()
                .font(t.body_md.to_text_style())
                .color(c.text_primary),
            Some(ks_button(
                skin,
                ctx,
                "modal-ok",
                "Close",
                ButtonVariant::Primary,
                |st, _| st.modal_open = false,
            )),
            460.0,
            Some("open-modal"),
            |st: &mut State, _| st.modal_open = false,
        ));
    }
    if s.sheet_open {
        let c = skin.colors();
        let t = skin.typography();
        overlays.push(bottom_sheet_with_return(
            skin,
            ctx,
            "ks-sheet",
            "Mobile BottomSheet",
            col()
                .gap(12.0)
                .child(
                    text("Respects OS safe-area bottom insets and virtual keyboard height.")
                        .wrap()
                        .font(t.body_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(ks_button(
                    skin,
                    ctx,
                    "sheet-ok",
                    "Done",
                    ButtonVariant::Primary,
                    |st, _| st.sheet_open = false,
                )),
            Some("open-sheet"),
            |st: &mut State, _| st.sheet_open = false,
        ));
    }
    if s.palette_open {
        overlays.push(command_palette_nav_with_return(
            skin,
            ctx,
            "ks-palette",
            &s.palette_query,
            COMMANDS,
            s.palette_active_idx,
            Some("top-palette"),
            |st: &mut State| &mut st.palette_query,
            |st: &mut State, idx, _| st.palette_active_idx = idx,
            |st: &mut State, idx, _| run_command(st, idx),
            |st: &mut State, _| st.palette_open = false,
        ));
    }
    if s.toast_visible {
        let toast_pad = if bp.is_compact() { 8.0 } else { 20.0 };
        overlays.push(
            col()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .justify_end()
                .items_end()
                .pt(toast_pad)
                .px(toast_pad)
                .pb(toast_pad + ctx.bottom_inset_dp())
                .child(toast(
                    skin,
                    ctx,
                    "ks-toast",
                    "Saved",
                    "Neo-Brutalist tokens applied across all 31 widgets.",
                    ToastTone::Success,
                    |st: &mut State, _| st.toast_visible = false,
                )),
        );
    }

    overlay_host(shell, overlays)
}

fn main() {
    let spec = configure_app_fonts(AppSpec::<State> {
        scenes: &[
            ("dark", |s| s.mode_override = Some(ThemeMode::Dark)),
            ("compact", |s| {
                s.mobile_sim = true;
                sync_breakpoint(s, 390.0, true);
            }),
            ("compact-dark", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.mobile_sim = true;
                sync_breakpoint(s, 390.0, true);
            }),
            ("dark-controls", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.active_tab = 1;
            }),
            ("dark-display", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.active_tab = 2;
            }),
            ("dark-dates", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.active_tab = 3;
                s.dp_range_open = true;
            }),
            ("dark-modal", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.active_tab = 2;
                s.modal_open = true;
            }),
            ("rail", |s| s.sidebar_collapsed = true),
            ("dark-rail", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.sidebar_collapsed = true;
            }),
            ("controls", |s| s.active_tab = 1),
            ("display", |s| s.active_tab = 2),
            ("dates", |s| {
                s.active_tab = 3;
                s.dp_range_open = true;
            }),
            ("modal", |s| {
                s.active_tab = 2;
                s.modal_open = true;
            }),
            ("palette", |s| {
                s.palette_open = true;
            }),
            ("palette-dark", |s| {
                s.mode_override = Some(ThemeMode::Dark);
                s.palette_open = true;
            }),
        ],
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new(
            "RuneKit Neo-Brutalism v3.2 — Kitchen Sink",
            (1360.0, 860.0),
            State::default,
            view,
        )
    });
    rune::App::new(spec).on_key_capture(on_key_capture).run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn dashboard_switches_tabs_theme_and_mobile_sim() {
        let env = Env {
            system_dark: false,
            scale: 2.0,
        };
        let mut rt = Runtime::new(State::default(), view, (1360.0, 1600.0), env);
        rt.frame(0.0);

        // Toggle Dark Mode
        let (tx, ty) = rt.find("top-theme").expect("theme button");
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.0);
        assert_eq!(rt.state.mode_override, Some(ThemeMode::Dark));

        // Enable Reduced Motion so breakpoint switches snap in 0ms in this frame test.
        let (rx, ry) = rt.find("top-motion").expect("motion button");
        rt.pointer_down(rx, ry);
        rt.pointer_up(rx, ry);
        rt.frame(0.0);
        assert_eq!(rt.state.reduced_motion_override, Some(true));

        // Toggle Mobile Sim -> BottomBar mounts cleanly with zero overlap.
        let (mx, my) = rt.find("top-mobile").expect("mobile sim button");
        rt.pointer_down(mx, my);
        rt.pointer_up(mx, my);
        rt.frame(0.0);
        assert!(rt.state.mobile_sim);
        assert!(rt.find("nav-bottom-bar").is_some());
        assert!(rt.find("nav-sidebar").is_none());

        // Navigate across all 4 tabs
        for idx in 1..=3 {
            let (nx, ny) = rt.find(&format!("nav-{idx}")).expect("nav item");
            rt.pointer_down(nx, ny);
            rt.pointer_up(nx, ny);
            rt.frame(0.0);
            assert_eq!(rt.state.active_tab, idx);
        }
    }

    #[test]
    fn table_sort_and_pagination_update_state() {
        let env = Env {
            system_dark: false,
            scale: 2.0,
        };
        let mut rt = Runtime::new(State::default(), view, (1360.0, 1600.0), env);
        rt.frame(0.0);

        let (sx, sy) = rt.find("dash-table-col-0").expect("sortable column 0");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(0.0);
        assert_eq!(rt.state.table_sort, Some((0, neo_brutalism_rune::SortDir::Asc)));

        let (px, py) = rt.find("dash-table-pager-next").expect("next page button");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.0);
        assert_eq!(rt.state.table_page, 2);
    }

    #[test]
    fn modal_and_command_palette_render_cleanly() {
        let s = State {
            active_tab: 2,
            modal_open: true,
            ..Default::default()
        };
        let mut rt = Runtime::new(s, view, (1360.0, 860.0), Env::default());
        rt.frame(0.0);
        assert!(rt.find("ks-modal").is_some());

        let (cx, cy) = rt.find("modal-ok").expect("modal close btn");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.0);
        assert!(!rt.state.modal_open);

        // Ctrl+K (`Key::Command('k')`) opens palette globally via `on_key_capture`.
        let s2 = State::default();
        let mut rt2 = Runtime::new(s2, view, (1360.0, 860.0), Env::default());
        rt2.hooks.on_key_capture = Some(on_key_capture);
        rt2.frame(0.0);
        assert!(!rt2.state.palette_open);
        rt2.key(rune::KeyEvent {
            key: rune::Key::Command('k'),
            mods: rune::Mods {
                ctrl: true,
                cmd: true,
                ..rune::Mods::default()
            },
        });
        rt2.frame(0.0);
        assert!(rt2.state.palette_open);
        assert_eq!(rt2.state.palette_active_idx, 0);

        let focused_key = |rt: &Runtime<State>| {
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
        };
        assert_eq!(focused_key(&rt2).as_deref(), Some("ks-palette-search"));

        // Down -> Tab -> Shift+Tab step active_idx cleanly while keeping focus on search input.
        rt2.key(rune::Key::Down.into());
        rt2.frame(0.0);
        assert_eq!(rt2.state.palette_active_idx, 1);
        rt2.key(rune::Key::Tab.into());
        rt2.frame(0.0);
        assert_eq!(rt2.state.palette_active_idx, 2);
        assert_eq!(focused_key(&rt2).as_deref(), Some("ks-palette-search"));
        rt2.key(rune::KeyEvent {
            key: rune::Key::Tab,
            mods: rune::Mods { shift: true, ..rune::Mods::default() },
        });
        rt2.frame(0.0);
        assert_eq!(rt2.state.palette_active_idx, 1);
        assert_eq!(focused_key(&rt2).as_deref(), Some("ks-palette-search"));

        // Enter executes command 1 ("Go to Controls & Inputs") and closes the palette.
        rt2.key(rune::Key::Enter.into());
        rt2.frame(0.0);
        assert!(!rt2.state.palette_open);
        assert_eq!(rt2.state.active_tab, 1);
    }

    #[test]
    fn command_palette_filter_tab_enter_and_empty_query() {
        let mut rt = Runtime::new(State::default(), view, (1360.0, 860.0), Env::default());
        rt.hooks.on_key_capture = Some(on_key_capture);
        rt.frame(0.0);

        // Open palette via Ctrl+K.
        rt.key(rune::KeyEvent {
            key: rune::Key::Command('k'),
            mods: rune::Mods { ctrl: true, cmd: true, ..rune::Mods::default() },
        });
        rt.frame(0.0);
        assert!(rt.state.palette_open);

        // Advance active index first, then type "toggle" -> resets active_idx to 0!
        rt.key(rune::Key::Down.into());
        rt.key(rune::Key::Down.into());
        rt.frame(0.0);
        assert_eq!(rt.state.palette_active_idx, 2);

        for ch in ["t", "o", "g", "g", "l", "e"] {
            rt.key(rune::Key::Text(ch.into()).into());
            rt.frame(0.0);
        }
        // Typing 't' must NOT invoke theme toggle (bare shortcut removed!).
        assert_eq!(rt.state.mode_override, Some(ThemeMode::Light));
        assert_eq!(rt.state.palette_query.text, "toggle");
        assert_eq!(rt.state.palette_active_idx, 0);

        // Filtered matches for "toggle": [4: Theme, 5: Density, 6: Motion, 7: Mobile]
        // Tab -> 1 (Density), Tab -> 2 (Motion), Shift+Tab -> 1 (Density).
        rt.key(rune::Key::Tab.into());
        rt.frame(0.0);
        assert_eq!(rt.state.palette_active_idx, 1);
        rt.key(rune::Key::Tab.into());
        rt.frame(0.0);
        assert_eq!(rt.state.palette_active_idx, 2);
        rt.key(rune::KeyEvent {
            key: rune::Key::Tab,
            mods: rune::Mods { shift: true, ..rune::Mods::default() },
        });
        rt.frame(0.0);
        assert_eq!(rt.state.palette_active_idx, 1);
        assert_eq!(
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).as_deref(),
            Some("ks-palette-search")
        );

        // Enter executes filtered item #1 -> original index 5 ("Toggle Density")!
        assert_eq!(rt.state.density, neo_brutalism_rune::Density::Comfortable);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert!(!rt.state.palette_open);
        assert_eq!(rt.state.density, neo_brutalism_rune::Density::Compact);

        // Reopen with zero matches: Tab/Shift+Tab/Enter do not panic or execute anything.
        rt.update(|s, _| {
            s.palette_open = true;
            s.palette_query = rune::TextEdit::new("zzzzzz");
            s.palette_active_idx = 4;
        });
        rt.frame(0.0);
        rt.key(rune::Key::Tab.into());
        rt.key(rune::KeyEvent {
            key: rune::Key::Tab,
            mods: rune::Mods { shift: true, ..rune::Mods::default() },
        });
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert!(rt.state.palette_open);
        assert_eq!(rt.state.active_tab, 0);
        assert_eq!(
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).as_deref(),
            Some("ks-palette-search")
        );
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.palette_open);
    }

    #[test]
    fn alt_shortcuts_work_open_and_closed() {
        let mut rt = Runtime::new(State::default(), view, (1360.0, 860.0), Env::default());
        rt.hooks.on_key_capture = Some(on_key_capture);
        rt.frame(0.0);
        let alt = rune::Mods { alt: true, ..rune::Mods::default() };

        // Closed palette: Alt+2 -> Controls tab, Alt+T -> Dark Mode, Alt+D -> Compact.
        rt.key(rune::KeyEvent { key: rune::Key::Text("2".into()), mods: alt });
        rt.frame(0.0);
        assert_eq!(rt.state.active_tab, 1);

        rt.key(rune::KeyEvent { key: rune::Key::Text("t".into()), mods: alt });
        rt.frame(0.0);
        assert_eq!(rt.state.mode_override, Some(ThemeMode::Dark));

        rt.key(rune::KeyEvent { key: rune::Key::Text("d".into()), mods: alt });
        rt.frame(0.0);
        assert_eq!(rt.state.density, neo_brutalism_rune::Density::Compact);

        // Open palette: Alt+1 switches to Dashboard & closes palette; Alt+M toggles motion.
        rt.update(|s, _| s.palette_open = true);
        rt.frame(0.0);
        rt.key(rune::KeyEvent { key: rune::Key::Text("1".into()), mods: alt });
        rt.frame(0.0);
        assert!(!rt.state.palette_open);
        assert_eq!(rt.state.active_tab, 0);

        rt.key(rune::KeyEvent { key: rune::Key::Text("m".into()), mods: alt });
        rt.frame(0.0);
        assert_eq!(rt.state.reduced_motion_override, Some(true));

        rt.key(rune::KeyEvent { key: rune::Key::Text("v".into()), mods: alt });
        rt.frame(0.0);
        assert!(rt.state.mobile_sim);

        // Plain '1' / 't' do NOT trigger shortcuts.
        rt.key(rune::Key::Text("4".into()).into());
        rt.key(rune::Key::Text("t".into()).into());
        rt.frame(0.0);
        assert_eq!(rt.state.active_tab, 0);
        assert_eq!(rt.state.mode_override, Some(ThemeMode::Dark));
    }

    #[test]
    fn dropdown_keyboard_highlight_commit_escape_and_tab() {
        let s = State {
            active_tab: 1,
            dropdown_selected: 1,
            dropdown_highlighted: 1,
            ..Default::default()
        };
        let mut rt = Runtime::new(s, view, (1360.0, 1400.0), Env::default());
        rt.on_key = Some(on_key);
        rt.frame(0.0);

        // Focus trigger directly and test full live keyboard loop:
        rt.update(|_, tx| tx.focus("dd-preset", true));
        rt.frame(0.0);

        // Closed -> Enter opens at selected (1).
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert!(rt.state.dropdown_open);
        assert_eq!(rt.state.dropdown_selected, 1);
        assert_eq!(rt.state.dropdown_highlighted, 1);

        // ArrowDown highlights 2 WITHOUT committing selection.
        rt.key(rune::Key::Down.into());
        rt.frame(0.0);
        assert!(rt.state.dropdown_open);
        assert_eq!(rt.state.dropdown_highlighted, 2);
        assert_eq!(rt.state.dropdown_selected, 1);

        // End highlights 3, Space commits 3 & closes.
        rt.key(rune::Key::End.into());
        rt.frame(0.0);
        assert_eq!(rt.state.dropdown_highlighted, 3);
        rt.key(rune::Key::Text(" ".into()).into());
        rt.frame(0.0);
        assert!(!rt.state.dropdown_open);
        assert_eq!(rt.state.dropdown_selected, 3);

        // Reopen with Space, move Up, Escape closes without committing.
        rt.key(rune::Key::Text(" ".into()).into());
        rt.frame(0.0);
        assert!(rt.state.dropdown_open);
        rt.key(rune::Key::Up.into());
        rt.frame(0.0);
        assert_eq!(rt.state.dropdown_highlighted, 2);
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.dropdown_open);
        assert_eq!(rt.state.dropdown_selected, 3);

        // Reopen, click outside (top-left of content area well away from dropdown) -> closes!
        rt.key(rune::Key::Down.into());
        rt.frame(0.0);
        assert!(rt.state.dropdown_open);
        rt.pointer_down(10.0, 10.0);
        rt.pointer_up(10.0, 10.0);
        rt.frame(0.0);
        assert!(!rt.state.dropdown_open);

        // Reopen via focus + Down, then Tab closes without committing.
        rt.update(|_, tx| tx.focus("dd-preset", true));
        rt.frame(0.0);
        rt.key(rune::Key::Down.into());
        rt.frame(0.0);
        assert!(rt.state.dropdown_open);
        rt.key(rune::Key::Tab.into());
        rt.frame(0.0);
        assert!(!rt.state.dropdown_open);
        assert_eq!(rt.state.dropdown_selected, 3);
    }

    #[test]
    fn modal_and_bottom_sheet_trap_focus_and_escape() {
        let s = State {
            active_tab: 2,
            modal_open: true,
            ..Default::default()
        };
        let mut rt = Runtime::new(s, view, (1360.0, 860.0), Env::default());
        rt.frame(0.0);
        let focused_key = |rt: &Runtime<State>| {
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
        };

        // Tab stays trapped inside modal controls (ks-modal-close <-> modal-ok).
        for _ in 0..4 {
            rt.key(rune::Key::Tab.into());
            rt.frame(0.0);
            let k = focused_key(&rt).expect("focus inside modal");
            assert!(
                k == "ks-modal-close" || k == "modal-ok",
                "focus escaped modal to {k}"
            );
        }
        // Escape closes modal without needing app on_key.
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.modal_open);

        // BottomSheet trap + Escape.
        rt.update(|s, _| s.sheet_open = true);
        rt.frame(0.0);
        for _ in 0..4 {
            rt.key(rune::Key::Tab.into());
            rt.frame(0.0);
            let k = focused_key(&rt).expect("focus inside sheet");
            assert!(
                k == "ks-sheet-dismiss" || k == "sheet-ok",
                "focus escaped bottom sheet to {k}"
            );
        }
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.sheet_open);
    }

    #[test]
    fn datatable_and_datepicker_and_controls_keyboard_contracts() {
        // 1. DataTable keyboard sort & row selection via Enter and Space
        let mut rt = Runtime::new(State::default(), view, (1360.0, 1600.0), Env::default());
        rt.frame(0.0);
        rt.update(|_, tx| tx.focus("dash-table-col-0", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert_eq!(rt.state.table_sort, Some((0, neo_brutalism_rune::SortDir::Asc)));
        rt.key(rune::Key::Text(" ".into()).into());
        rt.frame(0.0);
        assert_eq!(rt.state.table_sort, Some((0, neo_brutalism_rune::SortDir::Desc)));

        rt.update(|_, tx| tx.focus("dash-table-row-2", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert_eq!(rt.state.table_selected, Some(2));

        // 2. DatePicker trigger Enter, day arrow navigation across month boundary, and Escape
        rt.update(|s, _| s.active_tab = 3);
        rt.frame(0.0);
        rt.update(|_, tx| tx.focus("dp-range", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert!(rt.state.dp_range_open);
        assert_eq!(rt.state.dp_range_ym, (2026, 12));

        // Focus Dec 31, 2026 (Thu -> week 4, col 4 in Dec 2026 grid) and press Right -> Jan 1, 2027!
        let dec_cells = neo_brutalism_rune::calendar_grid_cells(2026, 12);
        let pos_31 = dec_cells
            .iter()
            .position(|c| c.date == neo_brutalism_rune::CalendarDate::new(2026, 12, 31))
            .expect("Dec 31 cell");
        let key_31 = format!("dp-range-d-{}-{}", pos_31 / 7, pos_31 % 7);
        rt.update(move |_, tx| tx.focus(key_31, true));
        rt.frame(0.0);
        rt.key(rune::Key::Right.into());
        rt.frame(0.0);
        assert_eq!(rt.state.dp_range_ym, (2027, 1));

        // Escape closes popover and keeps app usable.
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.dp_range_open);

        // DatePicker min/max keyboard bounds clamp focus onto Dec 28 instead of dropping focus.
        rt.update(|s, _| s.dp_single_open = true);
        rt.frame(0.0);
        let dec_cells2 = neo_brutalism_rune::calendar_grid_cells(2026, 12);
        let pos_28 = dec_cells2
            .iter()
            .position(|c| c.date == neo_brutalism_rune::CalendarDate::new(2026, 12, 28))
            .expect("Dec 28 cell");
        let key_28 = format!("dp-single-d-{}-{}", pos_28 / 7, pos_28 % 7);
        let key_28_cmp = key_28.clone();
        rt.update(move |_, tx| tx.focus(key_28, true));
        rt.frame(0.0);
        rt.key(rune::Key::Right.into());
        rt.frame(0.0);
        assert_eq!(
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).as_deref(),
            Some(key_28_cmp.as_str())
        );
        rt.update(|s, _| s.dp_single_open = false);
        rt.frame(0.0);

        // 3. Controls: Enter activates Button, Switch, Checkbox, Radio; disabled TextInput not focusable
        rt.update(|s, _| s.active_tab = 1);
        rt.frame(0.0);
        let before_actions = rt.state.action_count;
        rt.update(|_, tx| tx.focus("btn-primary", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert_eq!(rt.state.action_count, before_actions + 1);

        let before_sw = rt.state.switch_on;
        rt.update(|_, tx| tx.focus("sw-main", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert_eq!(rt.state.switch_on, !before_sw);

        rt.update(|_, tx| tx.focus("inp-dis", true));
        rt.frame(0.0);
        assert_ne!(
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).as_deref(),
            Some("inp-dis")
        );

        // 4. Tabs arrow navigation & Accordion Enter toggle
        rt.update(|s, _| s.active_tab = 2);
        rt.frame(0.0);
        rt.update(|_, tx| tx.focus("gal-tabs-0", true));
        rt.frame(0.0);
        rt.key(rune::Key::Right.into());
        rt.frame(0.0);
        assert_eq!(rt.state.gallery_tab, 1);
        rt.key(rune::Key::Left.into());
        rt.frame(0.0);
        assert_eq!(rt.state.gallery_tab, 0);

        let acc_before = rt.state.accordion_open[0];
        rt.update(|_, tx| tx.focus("acc-0", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert_eq!(rt.state.accordion_open[0], !acc_before);

        // 5. focus_return restores focus to launching button on Escape (Modal & CommandPalette)
        rt.update(|_, tx| tx.focus("open-modal", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert!(rt.state.modal_open);
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.modal_open);
        assert_eq!(
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).as_deref(),
            Some("open-modal")
        );

        rt.update(|_, tx| tx.focus("top-palette", true));
        rt.frame(0.0);
        rt.key(rune::Key::Enter.into());
        rt.frame(0.0);
        assert!(rt.state.palette_open);
        rt.key(rune::Key::Escape.into());
        rt.frame(0.0);
        assert!(!rt.state.palette_open);
        assert_eq!(
            rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).as_deref(),
            Some("top-palette")
        );
    }

    #[test]
    fn modal_sheet_shrinkwrap_datepicker_overlay_hit_test_and_focus_box() {
        // 1. Modal & BottomSheet shrink-wrap to short content on 1280x800 (no full-screen stretch).
        let mut rt = Runtime::new(State::default(), view, (1280.0, 800.0), Env::default());
        rt.update(|s, _| {
            s.active_tab = 2;
            s.modal_open = true;
        });
        rt.frame(0.0);
        let modal_body = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ks-modal-body"))
            .expect("ks-modal-body");
        assert!(
            modal_body.rect[3] < 220.0,
            "expected compact modal body height, got {}",
            modal_body.rect[3]
        );
        rt.update(|s, _| {
            s.modal_open = false;
            s.sheet_open = true;
        });
        rt.frame(0.0);
        let sheet_body = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ks-sheet-body"))
            .expect("ks-sheet-body");
        assert!(
            sheet_body.rect[3] < 220.0,
            "expected compact sheet body height, got {}",
            sheet_body.rect[3]
        );
        let sheet_btn = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("sheet-ok"))
            .expect("sheet-ok button");
        assert!(
            sheet_btn.rect[2] < 200.0,
            "expected Done button to hug label, not stretch across sheet: w={}",
            sheet_btn.rect[2]
        );

        // 2. DatePicker trigger box matches button height (excludes eyebrow label above it).
        rt.update(|s, _| {
            s.sheet_open = false;
            s.active_tab = 3;
            s.dp_single_open = false;
            s.dp_range_open = false;
        });
        rt.frame(0.0);
        let dp_rect = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dp-single"))
            .expect("dp-single")
            .rect;
        assert!(
            dp_rect[3] <= 48.0,
            "dp-single focus rect should match trigger box, not include label: h={}",
            dp_rect[3]
        );

        // 3. Open desktop DatePicker overlapping #26 Pagination Modes receives clicks first.
        let pager_before = rt.state.pager_default;
        rt.update(|s, _| s.dp_single_open = true);
        rt.frame(0.0);
        let dec_cells = neo_brutalism_rune::calendar_grid_cells(2026, 12);
        let target_date = neo_brutalism_rune::CalendarDate::new(2026, 12, 22);
        let pos = dec_cells
            .iter()
            .position(|c| c.date == target_date)
            .expect("Dec 22 cell");
        let day_key = format!("dp-single-d-{}-{}", pos / 7, pos % 7);
        let (dx, dy) = rt.find(&day_key).expect("Dec 22 coordinates");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.dp_single_sel,
            neo_brutalism_rune::DatePickerSelection::Single(target_date)
        );
        assert!(!rt.state.dp_single_open);
        assert_eq!(rt.state.pager_default, pager_before);

        // 4. Open Dropdown raised above sibling Controls card commits click cleanly.
        rt.update(|s, tx| {
            s.active_tab = 1;
            s.dropdown_open = true;
            tx.scroll_into_view("dd-preset");
        });
        rt.frame(0.0);
        rt.update(|_, tx| tx.scroll_into_view("dd-preset-opt-2"));
        rt.frame(0.0);
        let opt_el = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dd-preset-opt-2"))
            .expect("dropdown option 2");
        let (ox, oy) = (
            opt_el.rect[0] + opt_el.rect[2] * 0.5,
            opt_el.rect[1] + opt_el.rect[3] * 0.5,
        );
        rt.pointer_down(ox, oy);
        rt.pointer_up(ox, oy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.dropdown_selected, 2,
            "dropdown click failed at ({ox}, {oy}), open={}",
            rt.state.dropdown_open
        );
        assert!(!rt.state.dropdown_open);
    }
}
