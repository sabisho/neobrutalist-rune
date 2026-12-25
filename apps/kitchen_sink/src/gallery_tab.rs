//! Interactive Component Gallery Tabs exercising all remaining components across all states.

use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CalendarDate, CalendarViewMode, CardConfig,
    DatePickerConfig, DatePickerSelection, DropdownConfig, PaginationConfig, PaginationMode,
    ProgressSegment, Skin, TextInputConfig, ThemeContext, accordion, badge, button, card, checkbox,
    date_picker, dropdown_with_highlight, empty_state, kbd, marquee_with_pause, media_frame, pagination,
    progress_bar_segmented, progress_bar_solid, radio, responsive_stack, slider,
    stacked_progress_bar, starburst, sticker, switch, tabs, text_input, tooltip,
};
use rune::{El, col, el, row, text};

use crate::state::State;

pub fn controls_tab(s: &State, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();

    let buttons_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(text("Buttons & States").font(t.heading_2.to_text_style()).color(c.text_primary))
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .gap(sp.s3)
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-primary", "Primary").variant(ButtonVariant::Primary),
                        |st: &mut State, _| st.action_count += 1,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-secondary", "Secondary")
                            .variant(ButtonVariant::Secondary),
                        |st: &mut State, _| st.action_count += 1,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-destructive", "Destructive")
                            .variant(ButtonVariant::Destructive),
                        |st: &mut State, _| st.action_count += 1,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-ghost", "Ghost").variant(ButtonVariant::Ghost),
                        |st: &mut State, _| st.action_count += 1,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-icon", "+")
                            .variant(ButtonVariant::Icon)
                            .icon("+"),
                        |st: &mut State, _| st.action_count += 1,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-disabled", "Disabled Hatch")
                            .variant(ButtonVariant::Secondary)
                            .disabled(true),
                        |_: &mut State, _| {},
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("btn-loading", "Toggle Loading")
                            .variant(ButtonVariant::Primary)
                            .loading(s.btn_loading),
                        |st: &mut State, _| st.btn_loading = !st.btn_loading,
                    )),
            )
            .child(
                text(format!("Action presses: {}", s.action_count))
                    .font(t.mono_md.to_text_style())
                    .color(c.text_muted),
            ),
    );

    let inputs_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(text("TextInput Variants").font(t.heading_2.to_text_style()).color(c.text_primary))
            .child(responsive_stack(
                bp,
                sp.s4,
                vec![
                    el().grow(1.0).child(text_input(
                        skin,
                        ctx,
                        TextInputConfig::new("inp-name", "Workspace name...")
                            .label("Default")
                            .helper("Native Rune TextEdit"),
                        &s.input_name,
                        |st: &mut State| &mut st.input_name,
                    )),
                    el().grow(1.0).child(text_input(
                        skin,
                        ctx,
                        TextInputConfig::new("inp-err", "name@domain.com")
                            .label("Error State")
                            .error("Invalid email format"),
                        &s.input_error,
                        |st: &mut State| &mut st.input_error,
                    )),
                ],
            ))
            .child(text_input(
                skin,
                ctx,
                TextInputConfig::new("inp-notes", "Multiline notes...")
                    .label("Multiline")
                    .multiline(true),
                &s.input_notes,
                |st: &mut State| &mut st.input_notes,
            ))
            .child(text_input(
                skin,
                ctx,
                TextInputConfig::new("inp-dis", "Disabled input")
                    .label("Disabled (Diagonal Hatch)")
                    .disabled(true),
                &s.input_name,
                |st: &mut State| &mut st.input_name,
            )),
    );

    let opts = ["NeoBrutalism", "SwissGrid", "MonoPoster", "Terminal"];
    let toggles_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(text("Selection Controls").font(t.heading_2.to_text_style()).color(c.text_primary))
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .gap(sp.s5)
                    .child(switch(
                        skin,
                        ctx,
                        "sw-main",
                        "Hardware Acceleration",
                        s.switch_on,
                        false,
                        |st: &mut State, _| st.switch_on = !st.switch_on,
                    ))
                    .child(switch(
                        skin,
                        ctx,
                        "sw-dis",
                        "Disabled Switch",
                        false,
                        true,
                        |_: &mut State, _| {},
                    )),
            )
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .gap(sp.s5)
                    .child(checkbox(
                        skin,
                        ctx,
                        "chk-1",
                        "Pixel Snapping",
                        s.check_primary,
                        false,
                        |st: &mut State, _| st.check_primary = st.check_primary.toggled(),
                    ))
                    .child(checkbox(
                        skin,
                        ctx,
                        "chk-ind",
                        "Indeterminate",
                        s.check_indet,
                        false,
                        |st: &mut State, _| st.check_indet = st.check_indet.toggled(),
                    ))
                    .child(checkbox(
                        skin,
                        ctx,
                        "chk-dis",
                        "Disabled",
                        neo_brutalism_rune::CheckState::Checked,
                        true,
                        |_: &mut State, _| {},
                    )),
            )
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .gap(sp.s5)
                    .child(radio(
                        skin,
                        ctx,
                        "rad-0",
                        "Comfortable",
                        s.radio_choice == 0,
                        false,
                        |st: &mut State, _| st.radio_choice = 0,
                    ))
                    .child(radio(
                        skin,
                        ctx,
                        "rad-1",
                        "Compact",
                        s.radio_choice == 1,
                        false,
                        |st: &mut State, _| st.radio_choice = 1,
                    )),
            )
            .child(slider(
                skin,
                ctx,
                "sld-1",
                "Opacity / Intensity",
                s.slider_value,
                (ctx.viewport_size.0 - 152.0).clamp(120.0, 260.0),
                false,
                |st: &mut State, v, _| st.slider_value = v,
            ))
            .child(slider(
                skin,
                ctx,
                "sld-dis",
                "Disabled Slider",
                0.35,
                (ctx.viewport_size.0 - 152.0).clamp(120.0, 260.0),
                true,
                |_: &mut State, _, _| {},
            ))
            .child(dropdown_with_highlight(
                skin,
                ctx,
                DropdownConfig::new("dd-preset", &opts, s.dropdown_selected, s.dropdown_open)
                    .highlighted(s.dropdown_highlighted)
                    .label("Preset Skin"),
                |st: &mut State, _| {
                    st.dropdown_open = !st.dropdown_open;
                    if st.dropdown_open {
                        st.dropdown_highlighted = st.dropdown_selected;
                    }
                },
                |st: &mut State, idx, _| st.dropdown_highlighted = idx,
                |st: &mut State, idx, _| {
                    st.dropdown_selected = idx;
                    st.dropdown_highlighted = idx;
                    st.dropdown_open = false;
                },
                |st: &mut State, _| {
                    st.dropdown_open = false;
                    st.dropdown_highlighted = st.dropdown_selected;
                },
            )),
    );

    col()
        .w_full()
        .gap(sp.s5)
        .child(buttons_card)
        .child(inputs_card)
        .child(toggles_card)
}

pub fn display_tab(s: &State, skin: &dyn Skin, ctx: ThemeContext, _bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let d = skin.dashboard();

    let overlays_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(text("Overlays & Triggers").font(t.heading_2.to_text_style()).color(c.text_primary))
            .child(
                row()
                    .flex_wrap()
                    .gap(sp.s3)
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("open-modal", "Open Modal (Halftone)"),
                        |st: &mut State, _| st.modal_open = true,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("open-sheet", "Open BottomSheet")
                            .variant(ButtonVariant::Secondary),
                        |st: &mut State, _| st.sheet_open = true,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("open-palette", "CommandPalette")
                            .variant(ButtonVariant::Secondary),
                        |st: &mut State, _| st.palette_open = true,
                    ))
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("show-toast", "Show Toast")
                            .variant(ButtonVariant::Secondary),
                        |st: &mut State, _| st.toast_visible = true,
                    )),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(sp.s3)
                    .center_y()
                    .child(tooltip(skin, ctx, "High-contrast Tier 3 Tooltip"))
                    .child(kbd(skin, ctx, "Ctrl"))
                    .child(kbd(skin, ctx, "K")),
            ),
    );

    let segs = [
        ProgressSegment { label: "Series 1", value: 42.0, color: c.viz_series_1 },
        ProgressSegment { label: "Series 2", value: 28.0, color: c.viz_series_2 },
        ProgressSegment { label: "Series 3", value: 18.0, color: c.viz_series_3 },
        ProgressSegment { label: "Series 4", value: 12.0, color: c.viz_series_4 },
    ];
    let feedback_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s4)
            .child(text("Badges & ProgressBar (3 Variants)").font(t.heading_2.to_text_style()).color(c.text_primary))
            .child(
                row()
                    .flex_wrap()
                    .gap(sp.s2)
                    .child(badge(skin, ctx, "Neutral", BadgeTone::Neutral))
                    .child(badge(skin, ctx, "Accent", BadgeTone::Accent))
                    .child(badge(skin, ctx, "Cyan", BadgeTone::Secondary))
                    .child(badge(skin, ctx, "Pop", BadgeTone::Pop))
                    .child(badge(skin, ctx, "+14.2%", BadgeTone::Positive))
                    .child(badge(skin, ctx, "-2.5%", BadgeTone::Negative))
                    .child(badge(skin, ctx, "Warn", BadgeTone::Warning)),
            )
            .child(progress_bar_solid(
                skin,
                ctx,
                Some("solid chunky (active hatch)"),
                Some("72%"),
                0.72,
                d.progress_height_lg,
                c.accent_primary,
                true,
            ))
            .child(progress_bar_segmented(skin, ctx, 7, 12, Some(7), 20.0))
            .child(stacked_progress_bar(skin, ctx, &segs, true)),
    );

    let nav_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(text("Tabs, Accordion & Brutalist Accents").font(t.heading_2.to_text_style()).color(c.text_primary))
            .child(tabs(
                skin,
                ctx,
                "gal-tabs",
                &["Overview", "Tokens", "Shaders"],
                s.gallery_tab,
                |st: &mut State, idx, _| st.gallery_tab = idx,
            ))
            .child(marquee_with_pause(
                skin,
                ctx,
                "marquee",
                &["NEO-BRUTALISM v3.2", "ZERO BLUR", "PIXEL SNAPPED", "SIL OFL FONTS"],
                s.modal_open || s.sheet_open || s.palette_open,
            ))
            .child(
                row()
                    .flex_wrap()
                    .gap(sp.s5)
                    .center_y()
                    .child(starburst(skin, ctx, 92.0, 12, "NEW!", c.accent_primary))
                    .child(sticker(skin, ctx, "v3.2 GPU", -5.0, c.accent_pop))
                    .child(media_frame(
                        skin,
                        ctx,
                        140.0,
                        84.0,
                        text("MEDIA 16:9")
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )),
            )
            .child(accordion(
                skin,
                ctx,
                "acc-0",
                "Dark Mode Palette & Shadows",
                s.accordion_open[0],
                text("Dark Mode mirrors Light Mode's border == shadow rule using warm-stone #827F77 across #16161A canvas (#52504A dot-grid) and #222228 cards, keeping #09090C for modal halftone scrims.")
                    .wrap()
                    .font(t.body_md.to_text_style())
                    .color(c.text_primary),
                |st: &mut State, _| st.accordion_open[0] = !st.accordion_open[0],
            ))
            .child(empty_state(
                skin,
                ctx,
                "empty-cta",
                "[]",
                "No Records Loaded",
                "Import a dataset or log your first event to populate this view.",
                "Create First Item",
                |st: &mut State, _| st.toast_visible = true,
            )),
    );

    col()
        .w_full()
        .gap(sp.s5)
        .child(overlays_card)
        .child(feedback_card)
        .child(nav_card)
}

pub fn dates_tab(
    s: &State,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> (El, Vec<El>) {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let mut overlay_sheets = Vec::new();
    let today = CalendarDate::new(2026, 12, 25);

    let (dp_single_el, dp_single_sheet) = date_picker(
        skin,
        ctx,
        DatePickerConfig::new(
            "dp-single",
            s.dp_single_sel,
            s.dp_single_ym.0,
            s.dp_single_ym.1,
            today,
            s.dp_single_open,
            bp,
        )
        .label("Single Date (Min/Max Hatch Bounds)")
        .bounds(
            Some(CalendarDate::new(2026, 12, 5)),
            Some(CalendarDate::new(2026, 12, 28)),
        )
        .view_mode(s.dp_single_mode),
        |st: &mut State, _| st.dp_single_open = !st.dp_single_open,
        |st: &mut State, d, _| {
            st.dp_single_sel = DatePickerSelection::Single(d);
            st.dp_single_open = false;
        },
        |st: &mut State, y, m, _| {
            st.dp_single_ym = (y, m);
            st.dp_single_mode = CalendarViewMode::Days;
        },
        |st: &mut State, _| {
            st.dp_single_mode = match st.dp_single_mode {
                CalendarViewMode::Days => CalendarViewMode::Months,
                CalendarViewMode::Months => CalendarViewMode::Days,
            };
        },
    );
    if let Some(sh) = dp_single_sheet {
        overlay_sheets.push(sh);
    }

    let (dp_range_el, dp_range_sheet) = date_picker(
        skin,
        ctx,
        DatePickerConfig::new(
            "dp-range",
            s.dp_range_sel,
            s.dp_range_ym.0,
            s.dp_range_ym.1,
            today,
            s.dp_range_open,
            bp,
        )
        .label("Date Range (Desktop Popover ↔ Compact BottomSheet)")
        .view_mode(s.dp_range_mode),
        |st: &mut State, _| st.dp_range_open = !st.dp_range_open,
        |st: &mut State, d, _| {
            st.dp_range_sel = match st.dp_range_sel {
                DatePickerSelection::Range { start, end: None } => DatePickerSelection::Range {
                    start,
                    end: Some(d),
                },
                _ => DatePickerSelection::Range {
                    start: d,
                    end: None,
                },
            };
        },
        |st: &mut State, y, m, _| {
            st.dp_range_ym = (y, m);
            st.dp_range_mode = CalendarViewMode::Days;
        },
        |st: &mut State, _| {
            st.dp_range_mode = match st.dp_range_mode {
                CalendarViewMode::Days => CalendarViewMode::Months,
                CalendarViewMode::Months => CalendarViewMode::Days,
            };
        },
    );
    if let Some(sh) = dp_range_sheet {
        overlay_sheets.push(sh);
    }

    let dp_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s4)
            .child(
                text("#25 DatePicker (Single & Range)")
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(responsive_stack(
                bp,
                sp.s5,
                vec![el().grow(1.0).child(dp_single_el), el().grow(1.0).child(dp_range_el)],
            )),
    );

    let pager_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s4)
            .child(
                text("#26 Pagination Modes")
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(
                col()
                    .gap(4.0)
                    .child(text("Default").font(t.label_sm.to_text_style()).color(c.text_muted))
                    .child(pagination(
                        skin,
                        ctx,
                        PaginationConfig::new("pg-def", s.pager_default, 12, bp)
                            .mode(PaginationMode::Default),
                        |st: &mut State, p, _| st.pager_default = p,
                    )),
            )
            .child(
                col()
                    .gap(4.0)
                    .child(text("Simple").font(t.label_sm.to_text_style()).color(c.text_muted))
                    .child(pagination(
                        skin,
                        ctx,
                        PaginationConfig::new("pg-smp", s.pager_simple, 8, bp)
                            .mode(PaginationMode::Simple),
                        |st: &mut State, p, _| st.pager_simple = p,
                    )),
            )
            .child(
                col()
                    .gap(4.0)
                    .child(text("Compact (Page X / Y)").font(t.label_sm.to_text_style()).color(c.text_muted))
                    .child(pagination(
                        skin,
                        ctx,
                        PaginationConfig::new("pg-cmp", s.pager_compact, 12, bp)
                            .mode(PaginationMode::Compact),
                        |st: &mut State, p, _| st.pager_compact = p,
                    )),
            ),
    );

    (col().w_full().gap(sp.s5).child(dp_card).child(pager_card), overlay_sheets)
}
