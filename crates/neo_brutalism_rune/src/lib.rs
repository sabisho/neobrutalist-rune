//! Neo-Brutalism v3.2 native GPU design system library built on `anomalyco/rune`.
//!
//! **Phase 1 modules:**
//! - [`tokens`] — Compile-time typed tokens ingested directly from `tokens/*.json`
//! - [`fonts`] — Bundled SIL OFL font triad (`Space Grotesk`, `Public Sans`, `JetBrains Mono`)
//! - [`skin`] — Swappable [`Skin`] trait, overridable [`NeoBrutalismTheme`], [`Density`],
//!   [`InputMode`], [`SafeAreaInsets`], and [`ThemeContext`]
//!
//! **Phase 2 modules:**
//! - [`snap`] — `dp` → physical pixel snapping, inset strokes, and `>= 8dp` shadow gutters
//! - [`shaders`] — Procedural WGSL GPU fragment shaders (`DotGrid`, `Hatch`, `CrossHatch`, `Halftone`)
//! - [`elevation`] — 5-tier hard-edge shadows with non-merging Dark Mode polarity
//! - [`press`] — Decoupled static-hitbox press-offset wrapper (`40ms` slam, pointer-only lift)
//!
//! **Phase 3 modules:**
//! - [`responsive`] — Breakpoints with `±20dp` hysteresis & non-overlapping `NavChoreography`
//! - [`app_shell`] — Responsive `AppShell` (`Sidebar` / `Rail` / `BottomBar` + `DotGrid` + gutter)
//! - [`layout`] — `BentoGrid` (`12 → 6 → 1`), `AdaptiveGrid`, and `ResponsiveStack`
//!
//! **Phase 4 modules (All 31 Components):**
//! - [`controls`] — `Card`, `Button`, `TextInput`, `Switch`, `Checkbox`, `Radio`, `Slider`, `Dropdown`
//! - [`overlays`] — `Modal`, `BottomSheet`, `CommandPalette`, `Toast`, `Tabs`, `Accordion`, `Tooltip`
//! - [`display`] — `Badge`, `ProgressBar` (Solid / Segmented / Stacked), `MediaFrame`, `Marquee`, `Kbd`, `Starburst`, `Sticker`, `EmptyState`
//! - [`date_picker`] — `#25 DatePicker` (Single / Range / Month-Year / Popover → BottomSheet)
//! - [`pagination`] — `#26 Pagination` (Default / Simple / Compact)
//! - [`dashboard`] — `#28 StatCard`, `#29 BarChart` + `Sparkline`, `#30 ActivityHeatmap`, `#31 DataTable` + `ActivityList`

pub mod app_shell;
pub mod controls;
pub mod dashboard;
pub mod date_picker;
pub mod display;
pub mod elevation;
pub mod fonts;
pub mod layout;
pub mod overlays;
pub mod pagination;
pub mod press;
pub mod responsive;
pub mod scrollbar;
pub mod shaders;
pub mod skin;
pub mod snap;
pub mod tokens;

pub use app_shell::{
    AppShellConfig, BOTTOM_BAR_HEIGHT_DP, NavItem, NavItemStyle, RAIL_WIDTH_DP,
    SIDEBAR_MAX_WIDTH_DP, SIDEBAR_MIN_WIDTH_DP, SIDEBAR_WIDTH_DP, app_shell, app_shell_full,
    app_shell_with_scroll, clamp_sidebar_width_dp,
};
pub use controls::{
    ButtonConfig, ButtonVariant, CardConfig, CheckState, DropdownConfig, DropdownKeyAction,
    NumericStepperConfig, SearchInputConfig, TextInputConfig, apply_focus_ring,
    apply_inset_focus_ring, button, button_stateful, card, checkbox, dropdown,
    dropdown_with_highlight, numeric_stepper, numeric_stepper_editable, radio,
    resolve_dropdown_key, search_input, slider, slider_ratio_from_x, slider_ratio_from_x_with_thumb,
    switch, text_input,
};
pub use dashboard::{
    ActivityItem, BarDatum, BarOrientation, BarScale, BarStyle, HeatmapCell, HeatmapStats,
    SortDir, SparklinePolarity, StatCardConfig, StatCardVariant, TableColumn, activity_heatmap,
    activity_list, bar_chart, compute_bar_scale, compute_heatmap_stats, data_table,
    sort_row_indices, sparkline, sparkline_colored, sparkline_with_polarity, stat_card,
    toggle_sort,
};
pub use date_picker::{
    CalendarCell, CalendarDate, CalendarViewMode, DatePickerConfig,
    DatePickerSelection, calendar_grid_cells, date_picker, days_in_month, is_leap_year,
    month_name, shift_year_month, step_date_for_key, weekday_sunday0,
};
pub use display::{
    BadgeTone, MARQUEE_MIN_HALF_WIDTH_DP, MARQUEE_PERIOD_SECS, ProgressSegment, badge,
    compute_stacked_fractions, empty_state, kbd, marquee, marquee_copy_repeats, marquee_keyed,
    marquee_loop_spec, marquee_with_pause, media_frame, progress_bar_segmented, progress_bar_solid,
    stacked_progress_bar, starburst, sticker,
};
pub use elevation::{
    ElevationTier, ResolvedShadow, ShadowPolarity, elevated_surface, hard_shadow_bed,
    resolve_shadow,
};
pub use fonts::{
    BUNDLED_FONTS, DEFAULT_FAMILIES, FONT_BODY, FONT_DISPLAY, FONT_MONO, MONO_DEFAULT_FEATURES,
    configure_app_fonts, configure_app_fonts_with_fallbacks, register_fonts,
    register_fonts_with_fallbacks,
};
pub use layout::{
    BentoPlacement, BentoSpan, adaptive_grid, adaptive_grid_columns, bento_grid, bento_metrics,
    pack_bento_items, responsive_stack,
};
pub use overlays::{
    CommandItem, PaletteKeyAction, ToastTone, accordion, bottom_sheet, bottom_sheet_with_return,
    command_palette, command_palette_nav, command_palette_nav_with_return, filter_commands,
    is_alt_shortcut, is_command_palette_shortcut, lightbox_with_return, modal,
    modal_centered_origin, modal_with_return, overlay_host, resolve_palette_key, tabs,
    tabs_scrollable, toast, toast_with_action, tooltip,
};
pub use pagination::{
    PageToken, PaginationConfig, PaginationMode, pagination, pagination_tokens,
};
pub use press::{
    PressConfig, PressOffsets, PressState, ResolvedPressPose, compute_press_offsets,
    pressable_surface, pressable_surface_native, pressable_surface_stateful, resolve_press_pose,
};
pub use responsive::{
    Breakpoint, BreakpointState, COMPACT_MAX_DP, HYSTERESIS_DP, MEDIUM_MAX_DP, NavChoreography,
    NavSurface, NavTransitionPhase, resolve_breakpoint, resolve_breakpoint_hysteresis,
    schedule_animation_frame,
};
pub use scrollbar::{
    SCROLLBAR_MIN_THUMB_DP, SCROLLBAR_WIDTH_DP, ScrollState, ScrollbarMetrics, clamp_scroll_offset,
    compute_scrollbar_metrics, neo_scrollbar_v, scroll_area, scroll_offset_from_track_y,
    scroll_right_clearance_dp,
};
pub use shaders::{
    CROSS_HATCH_WGSL, DOT_GRID_WGSL, HALFTONE_WGSL, HATCH_ALPHA_CHART, HATCH_ALPHA_DISABLED_LAYER,
    HATCH_ALPHA_DISABLED_OVERLAY, HATCH_ALPHA_PROGRESS, HATCH_ALPHA_SEGMENT, HATCH_WGSL,
    SCRIM_BG_ALPHA_DARK, SCRIM_BG_ALPHA_LIGHT, SCRIM_DOT_ALPHA_DARK, SCRIM_DOT_ALPHA_LIGHT,
    SCRIM_DOT_RATIO_DARK, SCRIM_DOT_RATIO_LIGHT, color_to_srgb_vec4, cross_hatch_layer,
    cross_hatch_spec, disabled_hatch_layer, disabled_hatch_overlay, dot_grid_layer,
    dot_grid_layer_custom, dot_grid_spec, halftone_layer, halftone_spec, hatch_layer, hatch_spec,
    modal_scrim_layer, pattern_for_shader,
};
pub use skin::{
    Density, InputMode, MotionSpec, NeoBrutalismDark, NeoBrutalismLight, NeoBrutalismTheme,
    SafeAreaInsets, Skin, SurfaceShader, ThemeContext, mix_srgb, scale_srgb, tonal_hover_accent,
    tonal_hover_danger, tonal_hover_surface,
};
pub use snap::{
    apply_inset_border, apply_inset_border_sides, inset_rect_dp, safe_scale, shadow_gutter_dp,
    snap_coord_dp, snap_dp, snap_dp_allow_zero, snap_px, snap_px_u32,
    with_directional_shadow_gutter, with_shadow_gutter,
};
pub use tokens::{
    BORDER_WIDTH_DP, BorderWidthDp, DARK_THEME_MODE, DARK_THEME_NAME, DARK_THEME_SHADOW_POLICY,
    DASHBOARD_DP, DashboardDp, FONT_BODY_STACK, FONT_DISPLAY_STACK, FONT_LICENSE, FONT_MONO_STACK,
    FontRole, LIGHT_THEME_MODE, LIGHT_THEME_NAME, LIGHT_THEME_SHADOW_POLICY, PATTERN_DP, PatternDp,
    RADIUS_DP, RAW_PALETTE, RadiusDp, RawPalette, RawSemanticColors, SHADOW_OFFSET_DP, SPACING_DP,
    SPEC_UNIT, SPEC_VERSION, SemanticColors, ShadowOffsetDp, ShadowPolicy, SpacingDp,
    TYPOGRAPHY_SCALE, ThemeMode, TypeTokenSpec, TypographyScale,
};

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Color;

    #[test]
    fn tokens_match_spec_metadata_and_palette() {
        assert_eq!(SPEC_VERSION, "3.2.0");
        assert_eq!(SPEC_UNIT, "dp");
        assert_eq!(RAW_PALETTE.ink_black, [0, 0, 0]);
        assert_eq!(RAW_PALETTE.acid_yellow, [255, 230, 0]);
        assert_eq!(DASHBOARD_DP.bento_columns_expanded, 12.0);
        assert_eq!(DASHBOARD_DP.bento_columns_medium, 6.0);
        assert_eq!(DASHBOARD_DP.bento_columns_compact, 1.0);
        assert_eq!(SHADOW_OFFSET_DP.gutter_min, 8.0);
        assert_eq!(BORDER_WIDTH_DP.strong, 2.5);
    }

    #[test]
    fn light_and_dark_themes_enforce_shadow_polarity_and_viz_tokens() {
        let light = NeoBrutalismTheme::light();
        let dark = NeoBrutalismTheme::dark();

        assert_eq!(light.name(), "NeoBrutalismLight");
        assert_eq!(light.mode(), ThemeMode::Light);
        assert!(!light.shadow_policy().outlined_neutral_shadow);
        assert_eq!(light.shadow_policy().neutral_shadow_stroke_dp, 0.0);

        assert_eq!(dark.name(), "NeoBrutalismDark");
        assert_eq!(dark.mode(), ThemeMode::Dark);
        assert!(!dark.shadow_policy().outlined_neutral_shadow);
        assert_eq!(dark.shadow_policy().neutral_shadow_stroke_dp, 0.0);

        // Dark mode uses warm-charcoal surfaces with muted warm-stone #827F77 border == shadow.
        assert_eq!(dark.colors().surface_canvas, Color::srgb_u8(22, 22, 26));
        assert_eq!(dark.colors().surface_card, Color::srgb_u8(34, 34, 40));
        assert_eq!(dark.colors().pattern_dot_grid, Color::srgb_u8(82, 80, 74));
        assert_eq!(dark.colors().border_strong, Color::srgb_u8(130, 127, 119));
        assert_eq!(dark.colors().shadow_card_fill, Color::srgb_u8(130, 127, 119));
        assert_eq!(dark.colors().shadow_accent_fill, Color::srgb_u8(130, 127, 119));
        assert_eq!(dark.colors().scrim_backdrop, Color::srgb_u8(9, 9, 12));
        assert_eq!(dark.colors().accent_primary, Color::srgb_u8(229, 201, 71));

        // Ensure all viz series and heatmap discrete levels are distinct.
        assert_ne!(light.colors().viz_series(0), light.colors().viz_series(1));
        assert_ne!(light.colors().viz_series(1), light.colors().viz_series(2));
        assert_ne!(
            light.colors().viz_heatmap_level(0),
            light.colors().viz_heatmap_level(4)
        );
        assert_ne!(
            dark.colors().viz_heatmap_level(0),
            dark.colors().viz_heatmap_level(4)
        );
    }

    #[test]
    fn theme_override_clones_without_mutating_preset() {
        let base = NeoBrutalismTheme::light();
        let override_color = Color::srgb_u8(0, 229, 255);
        let custom = NeoBrutalismTheme::light()
            .with_name("CustomBrand")
            .with_colors(|c| {
                c.accent_primary = override_color;
            })
            .with_surface_shader(SurfaceShader::Hatch);

        assert_eq!(custom.name(), "CustomBrand");
        assert_eq!(custom.colors().accent_primary, override_color);
        assert_eq!(custom.surface_shader(), SurfaceShader::Hatch);
        assert_ne!(base.colors().accent_primary, override_color);
        assert_eq!(base.surface_shader(), SurfaceShader::DotGrid);
    }

    #[test]
    fn typography_tokens_enable_tabular_nums_and_tracking() {
        let kpi = TYPOGRAPHY_SCALE.kpi_hero.to_text_style();
        assert_eq!(kpi.size, 44.0);
        assert_eq!(kpi.line_height, 48.0);
        assert_eq!(kpi.features, "'tnum' 1");
        assert!((kpi.tracking - (-0.03 * 44.0)).abs() < 1e-4);

        let eyebrow = TYPOGRAPHY_SCALE.label_sm;
        assert_eq!(eyebrow.format_text("active users"), "ACTIVE USERS");
        assert_eq!(eyebrow.to_text_style().features, "'tnum' 1, 'zero' 1");
    }

    #[test]
    fn bundled_fonts_are_non_empty_sfnt_binaries() {
        assert_eq!(BUNDLED_FONTS.len(), 5);
        for bytes in BUNDLED_FONTS {
            assert!(bytes.len() > 10_000, "unexpectedly small font payload");
            // Standard TrueType SFNT magic (`0x00010000`)
            assert_eq!(&bytes[..4], &[0x00, 0x01, 0x00, 0x00]);
        }
    }

    #[test]
    fn theme_context_handles_density_motion_and_safe_area() {
        let mut ctx = ThemeContext::desktop_default(ThemeMode::Light);
        assert_eq!(
            ctx.density.table_row_height_dp(DASHBOARD_DP),
            DASHBOARD_DP.table_row_height_comfortable
        );
        ctx.density = Density::Compact;
        assert_eq!(
            ctx.density.table_row_height_dp(DASHBOARD_DP),
            DASHBOARD_DP.table_row_height_compact
        );

        let motion = MotionSpec::neo_brutalism();
        assert_eq!(motion.effective_ms(motion.press_slam_ms, false), 40);
        assert_eq!(motion.effective_ms(motion.press_slam_ms, true), 0);

        let insets = SafeAreaInsets::from([44.0, 0.0, 34.0, 0.0]);
        assert_eq!(insets.bottom_with_keyboard(0.0), 34.0);
        assert_eq!(insets.bottom_with_keyboard(290.0), 290.0);
    }

    #[test]
    fn pixel_snapping_and_gutters_hold_across_dpi_scales() {
        // Formula: snap_px(dp, scale) = max(1, round(dp * scale))
        assert_eq!(snap_px(0.25, 1.0), 1.0);
        assert_eq!(snap_px(1.5, 1.0), 2.0);
        assert_eq!(snap_px(1.5, 2.0), 3.0);
        assert_eq!(snap_px(2.5, 1.25), 3.0);
        assert_eq!(snap_px(2.5, 1.5), 4.0);
        assert_eq!(snap_px(2.5, 1.75), 4.0);
        assert_eq!(snap_px_u32(2.0, 3.0), 6);

        assert_eq!(snap_dp_allow_zero(0.0, 2.0), 0.0);
        assert!((snap_dp(2.5, 1.5) - (4.0 / 1.5)).abs() < 1e-5);
        assert_eq!(snap_coord_dp(-1.2, 2.0), -1.0);

        let rect = inset_rect_dp(100.0, 40.0, 2.5, 2.0);
        assert_eq!(rect, [2.5, 2.5, 95.0, 35.0]);

        let light = NeoBrutalismTheme::light();
        let dark = NeoBrutalismTheme::dark();
        assert!(shadow_gutter_dp(&light, ElevationTier::Tier0) >= 8.0);
        assert!(shadow_gutter_dp(&light, ElevationTier::Tier1) >= 8.0);
        assert!(shadow_gutter_dp(&light, ElevationTier::Tier2) >= 8.0);
        assert!(shadow_gutter_dp(&light, ElevationTier::Tier3) >= 8.0);
        assert!(shadow_gutter_dp(&dark, ElevationTier::Tier4) >= 10.0);
    }

    #[test]
    fn elevation_tiers_and_dark_mode_shadow_polarity() {
        let light = NeoBrutalismTheme::light();
        let dark = NeoBrutalismTheme::dark();

        assert_eq!(ElevationTier::Tier0.offset_dp(&light), 0.0);
        assert_eq!(ElevationTier::Tier1.offset_dp(&light), 3.0);
        assert_eq!(ElevationTier::Tier2.offset_dp(&light), 4.0);
        assert_eq!(ElevationTier::Tier3.offset_dp(&light), 6.0);
        assert_eq!(ElevationTier::Tier4.offset_dp(&light), 8.0);

        // Light mode neutral: solid black fill, no stroke.
        let l_neutral = resolve_shadow(&light, ElevationTier::Tier2, ShadowPolarity::Neutral, 2.0);
        assert_eq!(l_neutral.fill, Color::srgb_u8(0, 0, 0));
        assert!(l_neutral.stroke.is_none());

        // Dark mode neutral: solid warm-stone #827F77 fill == border.strong, no outline stroke.
        let d_neutral = resolve_shadow(&dark, ElevationTier::Tier2, ShadowPolarity::Neutral, 2.0);
        assert_eq!(d_neutral.fill, Color::srgb_u8(130, 127, 119));
        assert_eq!(d_neutral.face_border_color, Color::srgb_u8(130, 127, 119));
        assert!(d_neutral.stroke.is_none());

        // Dark mode accent: matching solid warm-stone shadow & border (no black moat).
        let d_accent = resolve_shadow(&dark, ElevationTier::Tier1, ShadowPolarity::Accent, 2.0);
        assert_eq!(d_accent.fill, Color::srgb_u8(130, 127, 119));
        assert_eq!(d_accent.face_border_color, Color::srgb_u8(130, 127, 119));
        assert!(d_accent.stroke.is_none());

        // Right-edge clearance leaves >= 16dp gap past the 12dp overlay rail + 4dp Tier 2 shadow.
        assert!(scroll_right_clearance_dp(16.0) >= SCROLLBAR_WIDTH_DP + 20.0);
    }

    #[test]
    fn shader_specs_have_distinct_keys_and_valid_srgb_conversion() {
        let keys = [
            dot_grid_spec().content_hash(),
            hatch_spec().content_hash(),
            cross_hatch_spec().content_hash(),
            halftone_spec().content_hash(),
        ];
        for i in 0..keys.len() {
            for j in (i + 1)..keys.len() {
                assert_ne!(keys[i], keys[j]);
            }
        }
        assert!(DOT_GRID_WGSL.contains("fn fs_main"));
        assert!(HATCH_WGSL.contains("fn fs_main"));
        assert!(CROSS_HATCH_WGSL.contains("fn fs_main"));
        assert!(HALFTONE_WGSL.contains("fn fs_main"));

        let yellow = color_to_srgb_vec4(Color::srgb_u8(255, 230, 0));
        assert!((yellow[0] - 1.0).abs() < 1e-3);
        assert!((yellow[1] - (230.0 / 255.0)).abs() < 1e-2);
        assert!(yellow[2].abs() < 1e-3);
        assert_eq!(yellow[3], 1.0);
    }

    #[test]
    fn press_offsets_honor_hover_none_disabled_and_reduced_motion() {
        let light = NeoBrutalismTheme::light();
        let mut ctx = ThemeContext::desktop_default(ThemeMode::Light);

        // Pointer hover lifts (-1, -1) and press slams flush to tier offset (3.0).
        let hovered = compute_press_offsets(&light, ctx, ElevationTier::Tier1, true, false);
        assert_eq!(hovered.lift_dp, -1.0);
        assert_eq!(hovered.slam_dp, 4.0);
        assert_eq!(hovered.pressed_visual_dp, 3.0);
        assert_eq!(hovered.down_ms, 40);
        assert_eq!(hovered.up_ms, 60);

        // Touch mode (hover_none) suppresses hover lift but keeps press slam.
        ctx.hover_none = true;
        let touch = compute_press_offsets(&light, ctx, ElevationTier::Tier1, true, false);
        assert_eq!(touch.lift_dp, 0.0);
        assert_eq!(touch.slam_dp, 3.0);
        assert_eq!(touch.pressed_visual_dp, 3.0);

        // Disabled suppresses both lift and slam.
        ctx.hover_none = false;
        let disabled = compute_press_offsets(&light, ctx, ElevationTier::Tier1, true, true);
        assert_eq!(disabled.lift_dp, 0.0);
        assert_eq!(disabled.slam_dp, 0.0);

        // Reduced motion snaps instantaneously (0ms).
        ctx.reduced_motion = true;
        let reduced = compute_press_offsets(&light, ctx, ElevationTier::Tier1, true, false);
        assert_eq!(reduced.down_ms, 0);
        assert_eq!(reduced.up_ms, 0);
    }

    #[test]
    fn breakpoint_hysteresis_prevents_boundary_oscillation() {
        // Compact <-> Medium boundary at 600dp (+/- 20dp => [580, 620]).
        let mut bp = BreakpointState::from_breakpoint(Breakpoint::Compact);
        assert!(!bp.update(600.0));
        assert!(!bp.update(619.9));
        assert_eq!(bp.current(), Breakpoint::Compact);
        assert!(bp.update(620.0));
        assert_eq!(bp.current(), Breakpoint::Medium);

        assert!(!bp.update(600.0));
        assert!(!bp.update(580.0));
        assert_eq!(bp.current(), Breakpoint::Medium);
        assert!(bp.update(579.9));
        assert_eq!(bp.current(), Breakpoint::Compact);

        // Medium <-> Expanded boundary at 1024dp (+/- 20dp => [1004, 1044]).
        assert!(bp.update(1050.0));
        assert_eq!(bp.current(), Breakpoint::Expanded);
        assert!(!bp.update(1024.0));
        assert!(!bp.update(1004.1));
        assert_eq!(bp.current(), Breakpoint::Expanded);
        assert!(bp.update(1004.0));
        assert_eq!(bp.current(), Breakpoint::Medium);
    }

    #[test]
    fn nav_choreography_never_overlaps_cross_edge_surfaces() {
        let mut nav = NavChoreography::new(Breakpoint::Expanded);
        assert_eq!(nav.visible_surface(), NavSurface::Sidebar);
        assert_eq!(nav.phase, NavTransitionPhase::Stable);

        // Crossing from left edge (Sidebar) to bottom edge (BottomBar): exits Sidebar FIRST.
        nav.set_breakpoint(Breakpoint::Compact, false);
        assert_eq!(nav.phase, NavTransitionPhase::Exiting);
        assert_eq!(nav.visible_surface(), NavSurface::Sidebar);
        assert!(nav.is_animating());

        // Mid-exit: still Sidebar only.
        assert!(nav.tick(40));
        assert_eq!(nav.phase, NavTransitionPhase::Exiting);
        assert_eq!(nav.visible_surface(), NavSurface::Sidebar);

        // Exit completes -> switches to BottomBar and enters.
        assert!(nav.tick(40));
        assert_eq!(nav.phase, NavTransitionPhase::Entering);
        assert_eq!(nav.visible_surface(), NavSurface::BottomBar);

        // Enter completes -> settles to Stable.
        assert!(!nav.tick(100));
        assert_eq!(nav.phase, NavTransitionPhase::Stable);
        assert_eq!(nav.visibility_factor(), 1.0);

        // Reduced motion snaps instantaneously.
        nav.set_breakpoint(Breakpoint::Expanded, true);
        assert_eq!(nav.visible_surface(), NavSurface::Sidebar);
        assert_eq!(nav.phase, NavTransitionPhase::Stable);
        assert!(!nav.is_animating());

        // Same-edge Sidebar <-> Rail swaps directly into Entering without Exiting.
        nav.set_breakpoint(Breakpoint::Medium, false);
        assert_eq!(nav.visible_surface(), NavSurface::Rail);
        assert_eq!(nav.phase, NavTransitionPhase::Entering);
    }

    #[test]
    fn bento_grid_packing_and_adaptive_columns_reflow() {
        let light = NeoBrutalismTheme::light();
        let spans = [
            BentoSpan::Quarter,
            BentoSpan::Quarter,
            BentoSpan::Quarter,
            BentoSpan::Quarter,
            BentoSpan::TwoThirds,
            BentoSpan::Third,
            BentoSpan::Full,
        ];

        // Expanded: 12 columns -> [3+3+3+3], [8+4], [12]
        let (cols_e, p_e) = pack_bento_items(&spans, Breakpoint::Expanded, &light);
        assert_eq!(cols_e, 12);
        assert_eq!(p_e[0], BentoPlacement { col: 0, cols: 3, row: 0, rows: 1 });
        assert_eq!(p_e[3], BentoPlacement { col: 9, cols: 3, row: 0, rows: 1 });
        assert_eq!(p_e[4], BentoPlacement { col: 0, cols: 8, row: 1, rows: 1 });
        assert_eq!(p_e[5], BentoPlacement { col: 8, cols: 4, row: 1, rows: 1 });
        assert_eq!(p_e[6], BentoPlacement { col: 0, cols: 12, row: 2, rows: 1 });

        // Medium: 6 columns -> [3+3], [3+3], [6], [6] (lone trailing Third expands to full 6), [6]
        let (cols_m, p_m) = pack_bento_items(&spans, Breakpoint::Medium, &light);
        assert_eq!(cols_m, 6);
        assert_eq!(p_m[0].cols, 3);
        assert_eq!(p_m[2].row, 1);
        assert_eq!(p_m[4].cols, 6);
        assert_eq!(p_m[5].cols, 6);
        assert_eq!(p_m[6].cols, 6);

        // Compact: 1 column -> stacked rows 0..7
        let (cols_c, p_c) = pack_bento_items(&spans, Breakpoint::Compact, &light);
        assert_eq!(cols_c, 1);
        for (i, item) in p_c.iter().enumerate() {
            assert_eq!(*item, BentoPlacement { col: 0, cols: 1, row: i, rows: 1 });
        }

        // AdaptiveGrid uniform column math
        assert_eq!(adaptive_grid_columns(250.0, 280.0, 16.0), 1);
        assert_eq!(adaptive_grid_columns(576.0, 280.0, 16.0), 2);
        assert_eq!(adaptive_grid_columns(900.0, 280.0, 16.0), 3);
        assert_eq!(adaptive_grid_columns(0.0, 280.0, 16.0), 1);
    }

    #[test]
    fn checkbox_slider_commands_and_stacked_progress_helpers() {
        assert_eq!(CheckState::Unchecked.toggled(), CheckState::Checked);
        assert_eq!(CheckState::Indeterminate.toggled(), CheckState::Checked);
        assert_eq!(CheckState::Checked.toggled(), CheckState::Unchecked);

        assert_eq!(slider_ratio_from_x(-10.0, 200.0), 0.0);
        assert_eq!(slider_ratio_from_x(100.0, 200.0), 0.5);
        assert_eq!(slider_ratio_from_x(999.0, 200.0), 1.0);
        assert_eq!(slider_ratio_from_x(50.0, 0.0), 0.0);

        let cmds = [
            CommandItem {
                id: "theme",
                label: "Toggle Theme",
                shortcut: &["Ctrl", "T"],
            },
            CommandItem {
                id: "density",
                label: "Switch Density",
                shortcut: &["Ctrl", "D"],
            },
        ];
        assert_eq!(filter_commands(&cmds, ""), vec![0, 1]);
        assert_eq!(filter_commands(&cmds, "THEME"), vec![0]);
        assert_eq!(filter_commands(&cmds, "missing"), Vec::<usize>::new());

        let c = Color::srgb_u8(255, 230, 0);
        let segs = [
            ProgressSegment { label: "A", value: 30.0, color: c },
            ProgressSegment { label: "B", value: 70.0, color: c },
        ];
        let fracs = compute_stacked_fractions(&segs);
        assert!((fracs[0] - 0.3).abs() < 1e-4);
        assert!((fracs[1] - 0.7).abs() < 1e-4);

        let zero_segs = [ProgressSegment { label: "Z", value: 0.0, color: c }];
        assert_eq!(compute_stacked_fractions(&zero_segs), vec![0.0]);
    }

    #[test]
    fn calendar_math_ranges_and_grid_cells() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2026));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(shift_year_month(2026, 12, 1), (2027, 1));
        assert_eq!(shift_year_month(2026, 1, -1), (2025, 12));

        // 2026-12-25 is a Friday (5).
        assert_eq!(weekday_sunday0(CalendarDate::new(2026, 12, 25)), 5);

        let cells = calendar_grid_cells(2026, 12);
        assert_eq!(cells.len(), 42);
        let in_month_count = cells.iter().filter(|c| c.in_current_month).count();
        assert_eq!(in_month_count, 31);

        let clamped = CalendarDate::new(2024, 1, 31).add_months(1);
        assert_eq!(clamped, CalendarDate::new(2024, 2, 29));

        let range = DatePickerSelection::Range {
            start: CalendarDate::new(2026, 12, 10),
            end: Some(CalendarDate::new(2026, 12, 15)),
        };
        assert!(range.is_endpoint(CalendarDate::new(2026, 12, 10)));
        assert!(range.is_in_range(CalendarDate::new(2026, 12, 12)));
        assert!(!range.is_in_range(CalendarDate::new(2026, 12, 10)));
        assert!(!range.is_in_range(CalendarDate::new(2026, 12, 20)));
    }

    #[test]
    fn pagination_windowing_and_compact_collapse() {
        assert_eq!(
            pagination_tokens(1, 5, 1),
            vec![
                PageToken::Page(1),
                PageToken::Page(2),
                PageToken::Page(3),
                PageToken::Page(4),
                PageToken::Page(5),
            ]
        );
        let mid = pagination_tokens(5, 12, 1);
        assert_eq!(
            mid,
            vec![
                PageToken::Page(1),
                PageToken::Ellipsis,
                PageToken::Page(4),
                PageToken::Page(5),
                PageToken::Page(6),
                PageToken::Ellipsis,
                PageToken::Page(12),
            ]
        );
        assert_eq!(pagination_tokens(1, 0, 1), Vec::<PageToken>::new());

        let ctx_ptr = ThemeContext::desktop_default(ThemeMode::Light);
        assert_eq!(
            PaginationMode::Default.resolve(Breakpoint::Expanded, ctx_ptr),
            PaginationMode::Default
        );
        assert_eq!(
            PaginationMode::Default.resolve(Breakpoint::Compact, ctx_ptr),
            PaginationMode::Compact
        );
        let mut ctx_touch = ctx_ptr;
        ctx_touch.touch_controls = true;
        assert_eq!(
            PaginationMode::Default.resolve(Breakpoint::Expanded, ctx_touch),
            PaginationMode::Compact
        );
    }

    #[test]
    fn chart_scaling_heatmap_stats_and_table_sorting() {
        let bars = [
            BarDatum { label: "Mon", value: 30.0, style: BarStyle::Standard },
            BarDatum { label: "Tue", value: 90.0, style: BarStyle::Highlight },
            BarDatum { label: "Wed", value: 60.0, style: BarStyle::Projected },
        ];
        let scale = compute_bar_scale(&bars, None);
        assert_eq!(scale.max_value, 90.0);
        assert_eq!(scale.ticks[0], 0.0);
        assert_eq!(scale.ticks[3], 90.0);
        assert_eq!(compute_bar_scale(&[], None).max_value, 1.0);

        let heat = [
            HeatmapCell { date_label: "D1", count: 2, level: 1 },
            HeatmapCell { date_label: "D2", count: 5, level: 3 },
            HeatmapCell { date_label: "D3", count: 0, level: 0 },
            HeatmapCell { date_label: "D4", count: 8, level: 4 },
            HeatmapCell { date_label: "D5", count: 3, level: 2 },
            HeatmapCell { date_label: "D6", count: 1, level: 1 },
        ];
        let stats = compute_heatmap_stats(&heat);
        assert_eq!(
            stats,
            HeatmapStats {
                active_days: 5,
                longest_streak: 3,
                total_count: 19,
            }
        );

        assert_eq!(toggle_sort(None, 2), Some((2, SortDir::Asc)));
        assert_eq!(toggle_sort(Some((2, SortDir::Asc)), 2), Some((2, SortDir::Desc)));
        assert_eq!(toggle_sort(Some((2, SortDir::Desc)), 0), Some((0, SortDir::Asc)));

        let items = [42_u32, 7, 19];
        assert_eq!(sort_row_indices(&items, SortDir::Asc, |x| *x), vec![1, 2, 0]);
        assert_eq!(sort_row_indices(&items, SortDir::Desc, |x| *x), vec![0, 2, 1]);
    }

    #[test]
    fn regression_press_state_priority_and_reduced_motion() {
        let light = NeoBrutalismTheme::light();
        let mut ctx = ThemeContext::desktop_default(ThemeMode::Light);

        // Rest: (0, 0), full Tier 1 shadow (3dp).
        let rest = resolve_press_pose(&light, ctx, ElevationTier::Tier1, PressState::REST, false);
        assert_eq!(rest.face_offset_dp, 0.0);
        assert_eq!(rest.visible_shadow_dp, 3.0);

        // Hover (pointer): lifts (-1, -1), shadow expands (+1dp => 4dp).
        let hover = resolve_press_pose(
            &light,
            ctx,
            ElevationTier::Tier1,
            PressState::new(true, false),
            false,
        );
        assert_eq!(hover.face_offset_dp, -1.0);
        assert_eq!(hover.visible_shadow_dp, 4.0);

        // Pressed strictly overrides Hover: slams (+3, +3), collapses shadow to 0dp in 40ms.
        let both = resolve_press_pose(
            &light,
            ctx,
            ElevationTier::Tier1,
            PressState::new(true, true),
            false,
        );
        assert_eq!(both.face_offset_dp, 3.0);
        assert_eq!(both.visible_shadow_dp, 0.0);
        assert_eq!(both.duration_ms, 40);

        // Reduced Motion snaps in 0ms while preserving press displacement and 0dp shadow.
        ctx.reduced_motion = true;
        let reduced_press = resolve_press_pose(
            &light,
            ctx,
            ElevationTier::Tier1,
            PressState::new(true, true),
            false,
        );
        assert_eq!(reduced_press.face_offset_dp, 3.0);
        assert_eq!(reduced_press.visible_shadow_dp, 0.0);
        assert_eq!(reduced_press.duration_ms, 0);

        // Touch mode (hover_none) suppresses hover lift.
        ctx.reduced_motion = false;
        ctx.hover_none = true;
        let touch_hover = resolve_press_pose(
            &light,
            ctx,
            ElevationTier::Tier1,
            PressState::new(true, false),
            false,
        );
        assert_eq!(touch_hover.face_offset_dp, 0.0);
        assert_eq!(touch_hover.visible_shadow_dp, 3.0);
    }

    #[test]
    fn regression_modal_viewport_centering_and_clamping() {
        let origin = modal_centered_origin(1360.0, 860.0, 560.0, 320.0, 16.0);
        assert_eq!(origin, [400.0, 270.0]);

        // Small viewport clamps strictly inside safe margin.
        let clamped = modal_centered_origin(390.0, 400.0, 560.0, 500.0, 16.0);
        assert_eq!(clamped, [16.0, 16.0]);
    }

    #[test]
    fn regression_scrollbar_clamping_and_thumb_metrics() {
        // Non-overflowing viewport hides scrollbar.
        let hidden = compute_scrollbar_metrics(800.0, 600.0, 0.0, 800.0);
        assert!(!hidden.visible);
        assert_eq!(hidden.max_scroll, 0.0);

        // Clamps out-of-range offsets strictly to 0..=(content - viewport).
        assert_eq!(clamp_scroll_offset(-120.0, 500.0, 1200.0), 0.0);
        assert_eq!(clamp_scroll_offset(9999.0, 500.0, 1200.0), 700.0);

        let m = compute_scrollbar_metrics(500.0, 1000.0, 250.0, 500.0);
        assert!(m.visible);
        assert_eq!(m.max_scroll, 500.0);
        assert_eq!(m.thumb_height_dp, 250.0);
        assert_eq!(m.thumb_offset_dp, 125.0);

        // Track drag mapping clamps cleanly at top and bottom.
        assert_eq!(scroll_offset_from_track_y(-50.0, 500.0, 250.0, 500.0, 1000.0), 0.0);
        assert_eq!(scroll_offset_from_track_y(999.0, 500.0, 250.0, 500.0, 1000.0), 500.0);
    }

    #[test]
    fn regression_continuous_animation_signaling() {
        let mut nav = NavChoreography::new(Breakpoint::Expanded);
        assert!(!nav.is_animating());

        nav.set_breakpoint(Breakpoint::Compact, false);
        assert!(nav.is_animating());

        nav.tick(80);
        assert!(nav.is_animating());
        assert_eq!(nav.visible_surface(), NavSurface::BottomBar);
        assert_eq!(nav.phase, NavTransitionPhase::Entering);

        nav.tick(100);
        assert!(!nav.is_animating());
    }

    #[test]
    fn regression_marquee_native_loop_spec_and_reduced_motion() {
        assert!(marquee_loop_spec(true, MARQUEE_PERIOD_SECS).is_none());
        assert!(marquee_loop_spec(false, 0.0).is_none());
        assert!(marquee_loop_spec(false, f64::NAN).is_none());

        let spec = marquee_loop_spec(false, 10.0).expect("native compositor slide spec");
        assert_eq!(spec.period, 10.0);
        assert!(!spec.essential);
        assert_eq!(
            spec.kind,
            rune::LoopKind::SlideEased {
                from: [0.0, 0.0],
                to: [-0.5, 0.0],
                easing: rune::Easing::LINEAR,
            }
        );

        let items = ["NEO-BRUTALISM v3.2", "ZERO BLUR", "PIXEL SNAPPED", "SIL OFL FONTS"];
        let reps = marquee_copy_repeats(&items, MARQUEE_MIN_HALF_WIDTH_DP);
        assert!(reps >= 3, "expected tiled repeats >= 3, got {reps}");
    }

    #[test]
    fn regression_sidebar_width_clamping_and_tier2_shadow_parity() {
        assert_eq!(clamp_sidebar_width_dp(50.0), SIDEBAR_MIN_WIDTH_DP);
        assert_eq!(clamp_sidebar_width_dp(260.0), 260.0);
        assert_eq!(clamp_sidebar_width_dp(999.0), SIDEBAR_MAX_WIDTH_DP);
        assert_eq!(clamp_sidebar_width_dp(f32::NAN), SIDEBAR_WIDTH_DP);

        let light = NeoBrutalismTheme::light();
        let dark = NeoBrutalismTheme::dark();
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let l = resolve_shadow(&light, ElevationTier::Tier2, ShadowPolarity::Neutral, scale);
            let d = resolve_shadow(&dark, ElevationTier::Tier2, ShadowPolarity::Neutral, scale);
            assert_eq!(l.offset_dp, d.offset_dp);
            assert!(l.offset_dp >= 3.5);
        }
    }

    #[test]
    fn regression_ctrl_k_shortcut_matching() {
        use rune::{Key, KeyEvent, Mods};
        let plain = Mods::default();
        let ctrl = Mods { ctrl: true, ..Mods::default() };
        let cmd = Mods { cmd: true, ..Mods::default() };
        let linux_ctrl = Mods { ctrl: true, cmd: true, ..Mods::default() };

        // Real Linux/Windows/macOS payload emitted by Rune: Key::Command('k')
        assert!(is_command_palette_shortcut(&KeyEvent { key: Key::Command('k'), mods: linux_ctrl }));
        assert!(is_command_palette_shortcut(&KeyEvent { key: Key::Command('K'), mods: cmd }));
        // Synthetic / fallback representations
        assert!(is_command_palette_shortcut(&KeyEvent { key: Key::Text("k".into()), mods: ctrl }));
        assert!(is_command_palette_shortcut(&KeyEvent { key: Key::Text("K".into()), mods: cmd }));
        assert!(is_command_palette_shortcut(&KeyEvent { key: Key::Text("\x0b".into()), mods: ctrl }));

        // Non-matching keys
        assert!(!is_command_palette_shortcut(&KeyEvent { key: Key::Text("k".into()), mods: plain }));
        assert!(!is_command_palette_shortcut(&KeyEvent { key: Key::Command('j'), mods: linux_ctrl }));
        assert!(!is_command_palette_shortcut(&KeyEvent { key: Key::Enter, mods: ctrl }));
    }

    #[test]
    fn regression_dropdown_keyboard_state_machine() {
        use rune::{Key, KeyEvent, Mods};
        let ev = |key| KeyEvent { key, mods: Mods::default() };
        let space = || ev(Key::Text(" ".into()));

        // Closed: Down/Up/Enter/Space open at committed selection (never commit/change it).
        assert_eq!(resolve_dropdown_key(false, 2, 0, 4, &ev(Key::Down)), Some(DropdownKeyAction::Open(2)));
        assert_eq!(resolve_dropdown_key(false, 2, 0, 4, &ev(Key::Up)), Some(DropdownKeyAction::Open(2)));
        assert_eq!(resolve_dropdown_key(false, 1, 0, 4, &ev(Key::Enter)), Some(DropdownKeyAction::Open(1)));
        assert_eq!(resolve_dropdown_key(false, 1, 0, 4, &space()), Some(DropdownKeyAction::Open(1)));
        assert_eq!(resolve_dropdown_key(false, 1, 0, 4, &ev(Key::Escape)), None);

        // Open: arrows/Home/End move highlight ONLY (never Select/Close).
        assert_eq!(resolve_dropdown_key(true, 1, 1, 4, &ev(Key::Down)), Some(DropdownKeyAction::Highlight(2)));
        assert_eq!(resolve_dropdown_key(true, 1, 3, 4, &ev(Key::Down)), Some(DropdownKeyAction::Highlight(0)));
        assert_eq!(resolve_dropdown_key(true, 1, 0, 4, &ev(Key::Up)), Some(DropdownKeyAction::Highlight(3)));
        assert_eq!(resolve_dropdown_key(true, 1, 2, 4, &ev(Key::Home)), Some(DropdownKeyAction::Highlight(0)));
        assert_eq!(resolve_dropdown_key(true, 1, 1, 4, &ev(Key::End)), Some(DropdownKeyAction::Highlight(3)));

        // Open: both Enter and Space commit the highlighted option.
        assert_eq!(resolve_dropdown_key(true, 0, 3, 4, &ev(Key::Enter)), Some(DropdownKeyAction::Select(3)));
        assert_eq!(resolve_dropdown_key(true, 0, 2, 4, &space()), Some(DropdownKeyAction::Select(2)));

        // Open: Escape and Tab close without committing.
        assert_eq!(resolve_dropdown_key(true, 0, 3, 4, &ev(Key::Escape)), Some(DropdownKeyAction::Close));
        assert_eq!(resolve_dropdown_key(true, 0, 3, 4, &ev(Key::Tab)), Some(DropdownKeyAction::Close));

        // Empty options list safely yields None.
        assert_eq!(resolve_dropdown_key(false, 0, 0, 0, &ev(Key::Down)), None);
    }

    #[test]
    fn regression_command_palette_keyboard_stepping() {
        use rune::{Key, KeyEvent, Mods};
        let ev = |key| KeyEvent { key, mods: Mods::default() };
        let shift_tab = KeyEvent {
            key: Key::Tab,
            mods: Mods { shift: true, ..Mods::default() },
        };

        assert_eq!(resolve_palette_key(0, 5, &ev(Key::Down)), Some(PaletteKeyAction::Move(1)));
        assert_eq!(resolve_palette_key(4, 5, &ev(Key::Down)), Some(PaletteKeyAction::Move(0)));
        assert_eq!(resolve_palette_key(0, 5, &ev(Key::Up)), Some(PaletteKeyAction::Move(4)));
        assert_eq!(resolve_palette_key(0, 5, &ev(Key::Tab)), Some(PaletteKeyAction::Move(1)));
        assert_eq!(resolve_palette_key(4, 5, &ev(Key::Tab)), Some(PaletteKeyAction::Move(0)));
        assert_eq!(resolve_palette_key(0, 5, &shift_tab), Some(PaletteKeyAction::Move(4)));
        assert_eq!(resolve_palette_key(2, 5, &shift_tab), Some(PaletteKeyAction::Move(1)));
        assert_eq!(resolve_palette_key(2, 5, &ev(Key::Home)), Some(PaletteKeyAction::Move(0)));
        assert_eq!(resolve_palette_key(1, 5, &ev(Key::End)), Some(PaletteKeyAction::Move(4)));
        assert_eq!(resolve_palette_key(3, 5, &ev(Key::Enter)), Some(PaletteKeyAction::Execute(3)));
        assert_eq!(resolve_palette_key(0, 0, &ev(Key::Down)), None);
        assert_eq!(resolve_palette_key(0, 0, &ev(Key::Tab)), None);
        assert_eq!(resolve_palette_key(0, 0, &ev(Key::Enter)), None);
    }

    #[test]
    fn regression_alt_shortcut_matching() {
        use rune::{Key, KeyEvent, Mods};
        let alt = Mods { alt: true, ..Mods::default() };
        let plain = Mods::default();
        let ctrl_alt = Mods { ctrl: true, alt: true, ..Mods::default() };
        let alt_shift = Mods { alt: true, shift: true, ..Mods::default() };

        // Linux/Wayland encoding: Key::Text with mods.alt = true
        assert!(is_alt_shortcut(&KeyEvent { key: Key::Text("1".into()), mods: alt }, Some('1'), '1'));
        assert!(is_alt_shortcut(&KeyEvent { key: Key::Text("t".into()), mods: alt }, Some('t'), 't'));
        assert!(is_alt_shortcut(&KeyEvent { key: Key::Text("T".into()), mods: alt_shift }, Some('t'), 't'));
        // macOS Option-remapped glyph resolved through tx.key_base()
        assert!(is_alt_shortcut(&KeyEvent { key: Key::Text("∂".into()), mods: alt }, Some('d'), 'd'));

        // Reject plain typing, AltGr (Ctrl+Alt), and mismatched keys
        assert!(!is_alt_shortcut(&KeyEvent { key: Key::Text("1".into()), mods: plain }, Some('1'), '1'));
        assert!(!is_alt_shortcut(&KeyEvent { key: Key::Text("t".into()), mods: plain }, Some('t'), 't'));
        assert!(!is_alt_shortcut(&KeyEvent { key: Key::Text("t".into()), mods: ctrl_alt }, Some('t'), 't'));
        assert!(!is_alt_shortcut(&KeyEvent { key: Key::Text("x".into()), mods: alt }, Some('x'), 't'));
    }

    #[test]
    fn harden_pagination_overflow_and_zero_total() {
        // Must not panic or wrap on extreme siblings values.
        assert_eq!(pagination_tokens(1, 10, u32::MAX).len(), 10);
        assert_eq!(pagination_tokens(1, 0, u32::MAX), Vec::<PageToken>::new());
        assert_eq!(pagination_tokens(0, 0, 1), Vec::<PageToken>::new());
    }

    #[test]
    fn harden_surface_chrome_token_and_palette_keys() {
        let light = NeoBrutalismTheme::light();
        let dark = NeoBrutalismTheme::dark();
        assert_eq!(light.colors().surface_chrome, Color::srgb_u8(255, 255, 255));
        assert_eq!(dark.colors().surface_chrome, Color::srgb_u8(18, 18, 22));
        assert_eq!(RAW_PALETTE.warm_stone, [130, 127, 119]);
        assert_eq!(RAW_PALETTE.dark_dot_grid, [82, 80, 74]);
        assert_eq!(RAW_PALETTE.dark_scrim, [9, 9, 12]);
        assert_eq!(RAW_PALETTE.chrome_charcoal, [18, 18, 22]);
        assert_eq!(RAW_PALETTE.range_tint_light, [0xB3, 0xF7, 0xFF]);
        assert_eq!(RAW_PALETTE.range_tint_dark, [0x2F, 0x4A, 0x52]);
        assert_eq!(light.colors().surface_range_tint, Color::srgb_u8(0xB3, 0xF7, 0xFF));
        assert_eq!(dark.colors().surface_range_tint, Color::srgb_u8(0x2F, 0x4A, 0x52));
    }

    #[test]
    fn nav_choreography_sync_for_view_snaps_on_cold_launch() {
        // Cold launch initialized at Expanded (Sidebar) rendered at 320dp (Compact) snaps
        // directly to BottomBar instead of lingering in Exiting with a stale Sidebar.
        let mut chor = NavChoreography::new(Breakpoint::Expanded);
        chor.sync_for_view(Breakpoint::Compact, false);
        assert_eq!(chor.visible_surface(), NavSurface::BottomBar);
        assert!(!chor.is_animating());

        // `from_width` resolves directly to BottomBar on narrow widths.
        let narrow = NavChoreography::from_width(320.0);
        assert_eq!(narrow.visible_surface(), NavSurface::BottomBar);
        assert!(!narrow.is_animating());

        // While an active Exit transition IS running, `sync_for_view` preserves it.
        let mut mid = NavChoreography::new(Breakpoint::Expanded);
        mid.set_breakpoint(Breakpoint::Compact, false);
        assert!(mid.is_animating());
        mid.sync_for_view(Breakpoint::Medium, false);
        assert_eq!(mid.target, NavSurface::Rail);
        assert!(mid.is_animating());
    }

    #[test]
    fn optimize_cached_presets_and_marquee_pause() {
        assert!(std::ptr::eq(
            NeoBrutalismTheme::preset_for_mode(ThemeMode::Light),
            NeoBrutalismTheme::preset_for_mode(ThemeMode::Light),
        ));
        assert!(std::ptr::eq(
            NeoBrutalismTheme::preset_for_mode(ThemeMode::Dark),
            NeoBrutalismTheme::preset_for_mode(ThemeMode::Dark),
        ));
        // Overriding a returned owned clone never mutates the cached preset.
        let mut custom = NeoBrutalismTheme::for_mode(ThemeMode::Light);
        custom.name = "Mutated".to_owned();
        assert_eq!(
            NeoBrutalismTheme::preset_for_mode(ThemeMode::Light).name(),
            "NeoBrutalismLight"
        );
        // Paused marquee mounts cleanly without loop animation.
        use rune::{Cx, Env, Runtime};
        fn v(_: &(), _: &mut Cx<()>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Light);
            let ctx = ThemeContext::desktop_default(ThemeMode::Light);
            marquee_with_pause(skin, ctx, "mq-paused", &["A", "B"], true)
        }
        let mut rt = Runtime::new((), v, (800.0, 120.0), Env::default());
        rt.frame(0.0);
        assert!(rt.find("mq-paused").is_some());
    }

    #[test]
    fn harden_slider_thumb_center_math() {
        // Track width 200dp, thumb width 20dp => centers live at 10dp (0.0) and 190dp (1.0).
        assert_eq!(slider_ratio_from_x_with_thumb(0.0, 200.0, 20.0), 0.0);
        assert_eq!(slider_ratio_from_x_with_thumb(10.0, 200.0, 20.0), 0.0);
        assert!((slider_ratio_from_x_with_thumb(100.0, 200.0, 20.0) - 0.5).abs() < 1e-5);
        assert_eq!(slider_ratio_from_x_with_thumb(190.0, 200.0, 20.0), 1.0);
        assert_eq!(slider_ratio_from_x_with_thumb(999.0, 200.0, 20.0), 1.0);
        assert_eq!(slider_ratio_from_x_with_thumb(f32::NAN, 200.0, 20.0), 0.0);
    }

    #[test]
    fn harden_empty_and_nan_widgets_multi_instance_runtime() {
        use rune::{Cx, Env, Runtime, col, el};

        #[derive(Default)]
        struct S {
            sw: [bool; 2],
            pages: [u32; 2],
            slider_v: f32,
        }

        fn v(s: &S, _cx: &mut Cx<S>) -> rune::El {
            let skin = NeoBrutalismTheme::dark();
            let ctx = ThemeContext::desktop_default(ThemeMode::Dark);
            let cols = [TableColumn {
                label: "Name",
                numeric: false,
                sortable: false,
                width_fr: 1.0,
            }];
            let empty_rows: &[Vec<String>] = &[];
            col()
                .w_full()
                .child(switch(&skin, ctx, "sw-a", "A", s.sw[0], false, |st: &mut S, _| st.sw[0] = !st.sw[0]))
                .child(switch(&skin, ctx, "sw-b", "B", s.sw[1], false, |st: &mut S, _| st.sw[1] = !st.sw[1]))
                .child(el().w_full().h(180.0).child(data_table(&skin, ctx, "tbl-a", &cols, empty_rows, 0, 0, 0, None, None, Breakpoint::Expanded, |_, _, _| {}, |_, _, _| {}, |st: &mut S, p, _| st.pages[0] = p)))
                .child(el().w_full().h(180.0).child(data_table(&skin, ctx, "tbl-b", &cols, empty_rows, 8, 1, 2, None, None, Breakpoint::Expanded, |_, _, _| {}, |_, _, _| {}, |st: &mut S, p, _| st.pages[1] = p)))
                .child(bar_chart(&skin, ctx, "bc-empty", &[], 120.0, BarOrientation::Vertical, None, |_: &mut S, _, _| {}))
                .child(sparkline(&skin, ctx, &[f32::NAN, f32::INFINITY, f32::NEG_INFINITY], 100.0, 24.0))
                .child(sparkline(&skin, ctx, &[5.0], 100.0, 24.0))
                .child(sparkline(&skin, ctx, &[5.0, 5.0], 0.0, -10.0))
                .child(activity_heatmap(&skin, ctx, "hm-empty", &[], &[], None, Breakpoint::Expanded, |_: &mut S, _, _| {}))
                .child(activity_list(&skin, ctx, "al-empty", &[]))
                .child(marquee_keyed(&skin, ctx, "mq-empty", &[]))
                .child(slider(&skin, ctx, "sld-t", "Test", s.slider_v, 200.0, false, |st: &mut S, val, _| st.slider_v = val))
        }

        let mut rt = Runtime::new(S::default(), v, (1024.0, 1400.0), Env::default());
        rt.frame(0.0);

        // Two switches have distinct namespaced thumb keys (no collision).
        assert!(rt.find("sw-a-thumb").is_some());
        assert!(rt.find("sw-b-thumb").is_some());
        // Two tables have distinct namespaced pager keys (no collision).
        assert!(rt.find("tbl-a-pager-next").is_some());
        assert!(rt.find("tbl-b-pager-next").is_some());
        assert!(rt.find("tbl-a-empty").is_some());
        assert!(rt.find("tbl-b-empty").is_some());
        // Empty widgets mount cleanly.
        assert!(rt.find("bc-empty").is_some());
        assert!(rt.find("hm-empty-root").is_some());
        assert!(rt.find("al-empty-empty").is_some());
        assert!(rt.find("mq-empty").is_some());

        // Clicking tbl-b-pager-next advances only tbl-b's page!
        let (bx, by) = rt.find("tbl-b-pager-next").expect("tbl-b next");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.0);
        assert_eq!(rt.state.pages, [0, 2]);

        // Dragging Slider thumb centers yields exact 0.0 and 1.0 endpoints.
        let sld_rect = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("sld-t"))
            .expect("slider rect")
            .rect;
        let cy = sld_rect[1] + sld_rect[3] * 0.5;
        rt.pointer_down(sld_rect[0] + 10.0, cy);
        rt.pointer_up(sld_rect[0] + 10.0, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.slider_v, 0.0);
        rt.pointer_down(sld_rect[0] + sld_rect[2] - 10.0, cy);
        rt.pointer_up(sld_rect[0] + sld_rect[2] - 10.0, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.slider_v, 1.0);
    }

    #[test]
    fn app_shell_tactile_nav_unified_header_safe_area_and_scroll_reset() {
        use rune::{Cx, Env, Runtime, el, text};

        #[derive(Default)]
        struct S {
            route: usize,
            top_bar: bool,
            reset_scroll: bool,
            rail: bool,
            safe_top: f32,
        }

        fn v(s: &S, _cx: &mut Cx<S>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Light);
            let mut ctx = ThemeContext::desktop_default(ThemeMode::Light);
            ctx.safe_area.top = s.safe_top;
            let items = [
                NavItem::new("nav-0", "My List", "L", s.route == 0),
                NavItem::new("nav-1", "Browse", "B", s.route == 1),
            ];
            let chor = if s.rail {
                NavChoreography::new(Breakpoint::Medium)
            } else {
                NavChoreography::new(Breakpoint::Expanded)
            };
            let mut cfg = AppShellConfig::new(&items, chor)
                .title("ANIMO")
                .route_key(if s.route == 0 { "r0" } else { "r1" })
                .nav_item_style(NavItemStyle::Tactile)
                .header_height_dp(60.0)
                .reset_scroll_on_mount(s.reset_scroll);
            if s.top_bar {
                cfg = cfg.top_bar(el().key("tb").w_full().h(60.0 + s.safe_top));
            }
            app_shell(skin, ctx, cfg, text("body"), |st: &mut S, i, _| st.route = i)
        }

        let mut rt = Runtime::new(
            S {
                route: 0,
                top_bar: true,
                reset_scroll: false,
                rail: false,
                safe_top: 24.0,
            },
            v,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        let brand = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("nav-brand"))
            .expect("nav-brand rect")
            .rect;
        let tb = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tb"))
            .expect("top bar rect")
            .rect;
        assert!((brand[3] - tb[3]).abs() < 0.5, "brand h={} tb h={}", brand[3], tb[3]);

        // With top_bar set, keyed content starts right below top_bar (no double safe_area.top).
        let r0_with_tb = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("r0"))
            .expect("r0 rect")
            .rect;
        assert!((r0_with_tb[1] - tb[3]).abs() < 0.5, "r0 y={} tb h={}", r0_with_tb[1], tb[3]);

        // Clicking tactile nav item switches route cleanly.
        let (nx, ny) = rt.find("nav-1").expect("nav-1");
        rt.pointer_down(nx, ny);
        rt.pointer_up(nx, ny);
        rt.frame(0.0);
        assert_eq!(rt.state.route, 1);

        // Rail mode also renders nav-rail-brand matching unified header height.
        let mut rt_rail = Runtime::new(
            S {
                route: 0,
                top_bar: true,
                reset_scroll: false,
                rail: true,
                safe_top: 24.0,
            },
            v,
            (768.0, 1024.0),
            Env::default(),
        );
        rt_rail.frame(0.0);
        let rail_brand = rt_rail
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("nav-rail-brand"))
            .expect("nav-rail-brand rect")
            .rect;
        let rail_tb = rt_rail
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tb"))
            .expect("rail tb rect")
            .rect;
        assert!((rail_brand[3] - rail_tb[3]).abs() < 0.5, "rail_brand h={} tb h={}", rail_brand[3], rail_tb[3]);

        // Without top_bar, keyed content retains safe_area.top clearance.
        let mut rt_no_tb = Runtime::new(
            S {
                route: 0,
                top_bar: false,
                reset_scroll: true,
                rail: false,
                safe_top: 24.0,
            },
            v,
            (1280.0, 800.0),
            Env::default(),
        );
        rt_no_tb.frame(0.0);
        let r0_no_tb = rt_no_tb
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("r0"))
            .expect("r0 no-tb rect")
            .rect;
        assert!((r0_no_tb[1] - 0.0).abs() < 0.5, "r0 no-tb y={}", r0_no_tb[1]);
        assert!(r0_no_tb[3] > 24.0, "r0 no-tb should include top safe-area padding");
    }

    #[test]
    fn bar_scale_nice_integer_ticks_and_edge_guards() {
        let small = [
            BarDatum { label: "60", value: 1.0, style: BarStyle::Standard },
            BarDatum { label: "80", value: 4.0, style: BarStyle::Standard },
            BarDatum { label: "90", value: 5.0, style: BarStyle::Highlight },
        ];
        let s_small = compute_bar_scale(&small, None);
        assert_eq!(s_small.ticks, [0.0, 2.0, 4.0, 6.0]);
        assert_eq!(s_small.max_value, 6.0);

        let large = [BarDatum { label: "All", value: 1234.0, style: BarStyle::Highlight }];
        let s_large = compute_bar_scale(&large, None);
        assert_eq!(s_large.ticks, [0.0, 500.0, 1000.0, 1500.0]);
        assert_eq!(s_large.max_value, 1500.0);

        let step = s_large.ticks[1] - s_large.ticks[0];
        for w in s_large.ticks.windows(2) {
            assert!((w[1] - w[0] - step).abs() < 1e-4);
            assert!(w[1] > w[0]);
        }

        let bad = [
            BarDatum { label: "NaN", value: f32::NAN, style: BarStyle::Standard },
            BarDatum { label: "Neg", value: -5.0, style: BarStyle::Standard },
        ];
        assert_eq!(compute_bar_scale(&bad, None).max_value, 1.0);
        assert_eq!(compute_bar_scale(&[], None).max_value, 1.0);
    }

    #[test]
    fn nav_choreography_snap_to_resets_stalled_transition() {
        let mut chor = NavChoreography::new(Breakpoint::Expanded);
        chor.set_breakpoint(Breakpoint::Compact, false);
        assert_eq!(chor.phase, NavTransitionPhase::Exiting);
        assert_eq!(chor.visible_surface(), NavSurface::Sidebar);

        chor.snap_to(Breakpoint::Medium);
        assert_eq!(chor.visible_surface(), NavSurface::Rail);
        assert_eq!(chor.target, NavSurface::Rail);
        assert_eq!(chor.phase, NavTransitionPhase::Stable);
        assert!(!chor.is_animating());
        assert_eq!(chor.visibility_factor(), 1.0);
    }

    #[test]
    fn configure_app_fonts_with_fallbacks_appends_extra_slices() {
        use rune::{AppSpec, Cx, el};
        fn view(_: &(), _: &mut Cx<()>) -> rune::El {
            el()
        }
        static EXTRA: &[u8] = b"FAKEFONT";
        let spec_default = configure_app_fonts(AppSpec::new("T", (800.0, 600.0), || (), view));
        assert_eq!(spec_default.fonts.len(), BUNDLED_FONTS.len());
        assert_eq!(spec_default.families, DEFAULT_FAMILIES);

        let spec_empty =
            configure_app_fonts_with_fallbacks(AppSpec::new("T", (800.0, 600.0), || (), view), &[]);
        assert_eq!(spec_empty.fonts.len(), BUNDLED_FONTS.len());

        let spec_extra = configure_app_fonts_with_fallbacks(
            AppSpec::new("T", (800.0, 600.0), || (), view),
            &[EXTRA],
        );
        assert_eq!(spec_extra.fonts.len(), BUNDLED_FONTS.len() + 1);
        assert_eq!(spec_extra.fonts.last().copied(), Some(EXTRA));
        assert_eq!(spec_extra.families, DEFAULT_FAMILIES);
    }

    #[test]
    fn rail_scrolls_six_tactile_items_on_short_landscape_viewport() {
        use rune::{Cx, Env, Runtime, text};
        struct S {
            route: usize,
        }
        fn v(s: &S, _cx: &mut Cx<S>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Light);
            let ctx = ThemeContext::desktop_default(ThemeMode::Light);
            let items = [
                NavItem::new("rail-0", "Home", "H", s.route == 0),
                NavItem::new("rail-1", "List", "L", s.route == 1),
                NavItem::new("rail-2", "Browse", "B", s.route == 2),
                NavItem::new("rail-3", "Stats", "S", s.route == 3),
                NavItem::new("rail-4", "Sync", "Y", s.route == 4),
                NavItem::new("rail-5", "Settings", "G", s.route == 5),
            ];
            let chor = NavChoreography::new(Breakpoint::Medium);
            let cfg = AppShellConfig::new(&items, chor)
                .title("ANIMO")
                .route_key("r")
                .nav_item_style(NavItemStyle::Tactile)
                .header_height_dp(52.0);
            app_shell(skin, ctx, cfg, text("body"), |st: &mut S, i, _| st.route = i)
        }
        let mut rt = Runtime::new(S { route: 0 }, v, (844.0, 390.0), Env::default());
        rt.frame(0.0);
        let elems = rt.elements();
        let rail = elems.iter().find(|e| e.key.as_deref() == Some("nav-rail")).expect("nav-rail");
        let scroll = elems
            .iter()
            .find(|e| e.key.as_deref() == Some("nav-rail-scroll"))
            .expect("nav-rail-scroll");
        let brand = elems
            .iter()
            .find(|e| e.key.as_deref() == Some("nav-rail-brand"))
            .expect("nav-rail-brand");
        assert!(rail.rect[3] <= 390.5, "rail height {} exceeds 390", rail.rect[3]);
        assert!(
            scroll.rect[1] >= brand.rect[1] + brand.rect[3] - 0.5,
            "rail scroll y={} overlaps brand bottom={}",
            scroll.rect[1],
            brand.rect[1] + brand.rect[3]
        );
        assert!(scroll.rect[1] + scroll.rect[3] <= 390.5, "scroll container exceeds viewport");
        for i in 0..6 {
            let k = format!("rail-{i}");
            assert!(
                elems.iter().any(|e| e.key.as_deref() == Some(k.as_str())),
                "missing {k}"
            );
        }
    }

    #[test]
    fn unified_shadow_gutters_align_bento_card_and_inline_controls() {
        use rune::{Cx, Env, Runtime, TextEdit, col, el, row, text};
        #[derive(Default)]
        struct S {
            query: TextEdit,
        }
        fn v(s: &S, _cx: &mut Cx<S>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Dark);
            let ctx = ThemeContext::desktop_default(ThemeMode::Dark);
            col()
                .w_full()
                .gap(16.0)
                .child(el().key("bento-wrap").w_full().child(bento_grid(
                    skin,
                    Breakpoint::Expanded,
                    vec![(
                        BentoSpan::Full,
                        el().key("bento-card").w_full().child(card(
                            skin,
                            ctx,
                            CardConfig::default_card(skin),
                            text("Bento"),
                        )),
                    )],
                )))
                .child(el().key("solo-card").w_full().child(card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin),
                    text("Solo"),
                )))
                .child(
                    row()
                        .key("ctrl-row")
                        .w_full()
                        .gap(8.0)
                        .center_y()
                        .child(el().key("ti-wrap").grow(1.0).min_w(0.0).child(text_input(
                            skin,
                            ctx,
                            TextInputConfig::new("ti", "Search..."),
                            &s.query,
                            |st: &mut S| &mut st.query,
                        )))
                        .child(button(
                            skin,
                            ctx,
                            ButtonConfig::new("btn-clear", "×").variant(ButtonVariant::Icon),
                            |_: &mut S, _| {},
                        ))
                        .child(dropdown(
                            skin,
                            ctx,
                            DropdownConfig::new("dd", &["A", "B"], 0, false),
                            |_: &mut S, _| {},
                            |_: &mut S, _, _| {},
                        )),
                )
        }
        let mut rt = Runtime::new(S::default(), v, (1280.0, 800.0), Env::default());
        rt.frame(0.0);
        let elems = rt.elements();
        let rect_of = |k: &str| {
            elems
                .iter()
                .find(|e| e.key.as_deref() == Some(k))
                .unwrap_or_else(|| panic!("missing {k}"))
                .rect
        };
        let bc = rect_of("bento-card");
        let sc = rect_of("solo-card");
        assert!(
            ((bc[0] + bc[2]) - (sc[0] + sc[2])).abs() < 0.5,
            "bento right={} solo right={}",
            bc[0] + bc[2],
            sc[0] + sc[2]
        );
        let ti = rect_of("ti");
        let btn = rect_of("btn-clear");
        let dd = rect_of("dd");
        // Verify top and bottom edges of text_input, button, and dropdown match identically.
        assert!((ti[1] - btn[1]).abs() < 0.5, "ti={ti:?} btn={btn:?}");
        assert!((ti[1] - dd[1]).abs() < 0.5, "ti={ti:?} dd={dd:?}");
        assert!(
            ((ti[1] + ti[3]) - (btn[1] + btn[3])).abs() < 0.5,
            "ti={ti:?} btn={btn:?} dd={dd:?}"
        );
        assert!(
            ((ti[1] + ti[3]) - (dd[1] + dd[3])).abs() < 0.5,
            "ti={ti:?} btn={btn:?} dd={dd:?}"
        );
    }

    #[test]
    fn v11_widgets_media_frame_controls_charts_overlays_and_promoted_components() {
        use rune::{Cx, Env, Pixels, Runtime, SurfaceFit, TextEdit, col, el, text};
        #[derive(Default)]
        struct S {
            query: TextEdit,
            step_edit: TextEdit,
            step_val: i32,
            on: bool,
            bar_idx: Option<usize>,
            hm_idx: Option<usize>,
            tab: usize,
        }
        fn v(s: &S, _cx: &mut Cx<S>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Dark);
            let ctx = ThemeContext::desktop_default(ThemeMode::Dark);
            let bars = [
                BarDatum { label: "60", value: 1.0, style: BarStyle::Standard },
                BarDatum { label: "90", value: 5.0, style: BarStyle::Highlight },
            ];
            let cells = [
                HeatmapCell { date_label: "D1", count: 2, level: 2 },
                HeatmapCell { date_label: "D2", count: 0, level: 0 },
            ];
            let px = Pixels::from_rgba(4, 4, vec![255u8; 4 * 4 * 4]);
            let body = col()
                .w_full()
                .gap(12.0)
                .child(el().key("mf-solid").child(media_frame(
                    skin,
                    ctx,
                    64.0,
                    64.0,
                    el().w_full().h_full().fill(skin.colors().accent_primary),
                )))
                .child(el().key("mf-raster").child(media_frame(
                    skin,
                    ctx,
                    64.0,
                    64.0,
                    el().w_full().h_full().pixels_fit(&px, SurfaceFit::Fill),
                )))
                .child(switch(skin, ctx, "sw-on", "Active", s.on, false, |st: &mut S, _| {
                    st.on = !st.on;
                }))
                .child(button(
                    skin,
                    ctx,
                    ButtonConfig::new("fw-btn", "Full Width").full_width(true),
                    |_: &mut S, _| {},
                ))
                .child(sparkline_with_polarity(
                    skin,
                    ctx,
                    &[1.0, 4.0, 2.0, 5.0],
                    120.0,
                    32.0,
                    SparklinePolarity::OnAccent,
                ))
                .child(bar_chart(
                    skin,
                    ctx,
                    "bc",
                    &bars,
                    120.0,
                    BarOrientation::Vertical,
                    s.bar_idx,
                    |st: &mut S, i, _| st.bar_idx = i,
                ))
                .child(activity_heatmap(
                    skin,
                    ctx,
                    "hm",
                    &cells,
                    &["Dec"],
                    s.hm_idx,
                    Breakpoint::Medium,
                    |st: &mut S, i, _| st.hm_idx = i,
                ))
                .child(tabs_scrollable(
                    skin,
                    ctx,
                    "ts",
                    &["WATCHING", "PLANNING", "COMPLETED", "DROPPED", "REWATCHING"],
                    s.tab,
                    |st: &mut S, i, _| st.tab = i,
                ))
                .child(search_input(
                    skin,
                    ctx,
                    SearchInputConfig::new("si", "si-clear", "Search...", !s.query.text.is_empty()),
                    &s.query,
                    |st: &mut S| &mut st.query,
                    |st: &mut S, _| st.query.text.clear(),
                ))
                .child(numeric_stepper(
                    skin,
                    ctx,
                    NumericStepperConfig::new("ns", s.step_val, Some(12), "EP"),
                    |st: &mut S, _| st.step_val = (st.step_val - 1).max(0),
                    |st: &mut S, _| st.step_val = (st.step_val + 1).min(12),
                ))
                .child(numeric_stepper_editable(
                    skin,
                    ctx,
                    NumericStepperConfig::new("nse", s.step_val, Some(12), "EP"),
                    &s.step_edit,
                    |st: &mut S| &mut st.step_edit,
                    |st: &mut S, _| st.step_val = (st.step_val - 1).max(0),
                    |st: &mut S, _| st.step_val = (st.step_val + 1).min(12),
                ))
                .child(toast_with_action(
                    skin,
                    ctx,
                    "toast-act",
                    "Saved",
                    "Entry updated with a long wrapping message to test strip stretch.",
                    ToastTone::Success,
                    Some(button(
                        skin,
                        ctx,
                        ButtonConfig::new("undo-btn", "Undo").variant(ButtonVariant::Secondary),
                        |_: &mut S, _| {},
                    )),
                    |_: &mut S, _| {},
                ));
            overlay_host(body, Vec::new())
        }
        let mut rt = Runtime::new(
            S {
                step_val: 7,
                on: true,
                ..S::default()
            },
            v,
            (768.0, 1024.0),
            Env::default(),
        );
        rt.frame(0.0);
        let elems = rt.elements();
        // Verify full-width button stretches across 768dp viewport.
        let fw = elems.iter().find(|e| e.key.as_deref() == Some("fw-btn")).expect("fw-btn").rect;
        assert!(fw[2] > 700.0, "expected full-width button, got w={}", fw[2]);

        // Verify heatmap weekday column is outside horizontal scroll viewport.
        let wd = elems
            .iter()
            .find(|e| e.key.as_deref() == Some("hm-weekdays"))
            .expect("hm-weekdays")
            .rect;
        let vp = elems
            .iter()
            .find(|e| e.key.as_deref() == Some("hm-viewport"))
            .expect("hm-viewport")
            .rect;
        assert!(vp[0] >= wd[0] + wd[2] - 0.5, "vp x={} wd right={}", vp[0], wd[0] + wd[2]);

        // Verify toast action, tabs scroll cue, search_input, numeric_stepper, bar & hm buttons.
        for k in [
            "mf-solid",
            "mf-raster",
            "sw-on",
            "bc-bar-0",
            "bc-bar-1",
            "hm-c-0",
            "ts-scroll-cue",
            "si",
            "si-clear",
            "ns-dec",
            "ns-inc",
            "nse-input",
            "toast-act-action",
            "undo-btn",
        ] {
            assert!(elems.iter().any(|e| e.key.as_deref() == Some(k)), "missing {k}");
        }

        // Pressing bar button toggles tooltip datum index.
        let (bx, by) = rt.find("bc-bar-1").expect("bc-bar-1");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.0);
        assert_eq!(rt.state.bar_idx, Some(1));

        // Pressing heatmap cell toggles tooltip datum index.
        let (hx, hy) = rt.find("hm-c-0").expect("hm-c-0");
        rt.pointer_down(hx, hy);
        rt.pointer_up(hx, hy);
        rt.frame(0.0);
        assert_eq!(rt.state.hm_idx, Some(0));

        // Verify lightbox safe vertical margins and close dismissal in its own Runtime.
        struct LbState {
            open: bool,
        }
        fn lb_view(s: &LbState, _cx: &mut Cx<LbState>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Dark);
            let ctx = ThemeContext::desktop_default(ThemeMode::Dark);
            let base = el().key("lb-launcher").size(40.0, 40.0);
            let overlays = if s.open {
                vec![lightbox_with_return(
                    skin,
                    ctx,
                    "lb",
                    el().size(400.0, 900.0).fill(skin.colors().accent_primary),
                    Some("lb-launcher"),
                    |st: &mut LbState, _| st.open = false,
                )]
            } else {
                Vec::new()
            };
            overlay_host(base, overlays)
        }
        let mut lb_rt = Runtime::new(LbState { open: true }, lb_view, (768.0, 800.0), Env::default());
        lb_rt.frame(0.0);
        let lb_elems = lb_rt.elements();
        assert!(lb_elems.iter().any(|e| e.key.as_deref() == Some("lb")));
        let lb_border = lb_elems
            .iter()
            .find(|e| e.key.as_deref() == Some("lb-border"))
            .expect("lb-border")
            .rect;
        let lb_close = lb_elems
            .into_iter()
            .find(|e| e.key.as_deref() == Some("lb-close"))
            .expect("lb-close")
            .rect;
        assert!(lb_close[1] >= 24.0 - 0.5, "lightbox top margin violated: y={}", lb_close[1]);
        // Close button must sit in the top-right corner of the lightbox panel, not left-middle.
        let panel_mid_x = lb_border[0] + lb_border[2] * 0.5;
        assert!(
            lb_close[0] > panel_mid_x,
            "lb-close x={} should be right of panel center {}",
            lb_close[0],
            panel_mid_x
        );
        assert!(
            (lb_close[1] - (lb_border[1] + 8.0)).abs() < 1.0,
            "lb-close y={} should be pinned near panel top {}",
            lb_close[1],
            lb_border[1] + 8.0
        );
        assert!(
            ((lb_close[0] + lb_close[2]) - (lb_border[0] + lb_border[2] - 8.0)).abs() < 1.0,
            "lb-close right={} should be pinned near panel right {}",
            lb_close[0] + lb_close[2],
            lb_border[0] + lb_border[2] - 8.0
        );
        assert!(lb_border[2] > 100.0 && lb_border[3] > 100.0, "lb-border rect={lb_border:?}");
        let (lx, ly) = lb_rt.find("lb-close").expect("lb-close hit");
        lb_rt.pointer_down(lx, ly);
        lb_rt.pointer_up(lx, ly);
        lb_rt.frame(0.0);
        assert!(!lb_rt.state.open, "lightbox should close on close button press");
        let _ = text("");
    }

    #[test]
    fn button_config_supports_custom_vector_icon_el() {
        use rune::{Cx, Env, Runtime, Shape, col, el};
        fn v(_: &(), _cx: &mut Cx<()>) -> rune::El {
            let skin = NeoBrutalismTheme::preset_for_mode(ThemeMode::Light);
            let ctx = ThemeContext::desktop_default(ThemeMode::Light);
            let mk_icon = |k: &'static str| {
                el().key(k).size(14.0, 14.0).shape(
                    Shape::new()
                        .stroke(vec![[2.0, 7.0], [12.0, 7.0]], 2.0, skin.colors().text_primary)
                        .view_box(14.0, 14.0),
                )
            };
            col()
                .gap(8.0)
                .child(button(
                    skin,
                    ctx,
                    ButtonConfig::new("vec-icon-btn", "Plus")
                        .variant(ButtonVariant::Icon)
                        .icon_el(mk_icon("vec-icon-glyph")),
                    |_: &mut (), _| {},
                ))
                .child(button(
                    skin,
                    ctx,
                    ButtonConfig::new("vec-label-btn", "Add")
                        .variant(ButtonVariant::Secondary)
                        .icon_el(mk_icon("vec-label-glyph")),
                    |_: &mut (), _| {},
                ))
        }
        let mut rt = Runtime::new((), v, (400.0, 200.0), Env::default());
        rt.frame(0.0);
        assert!(rt.find("vec-icon-glyph").is_some());
        assert!(rt.find("vec-label-glyph").is_some());
    }
}
