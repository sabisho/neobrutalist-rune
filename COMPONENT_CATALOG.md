# Neo-Brutalism v3.2 (`neo_brutalism_rune`) — Component Catalog

Compact lookup of all public components, layout helpers, and shell primitives in `crates/neo_brutalism_rune`. Pick widgets from this table without scanning `src/`.

| Component / Function | When to Use (1-line rule) | Key Props / Config |
|---|---|---|
| `app_shell` / `app_shell_with_scroll` / `app_shell_full` | Root app frame with `DotGrid` backdrop, responsive nav (`Sidebar`/`Rail`/`BottomBar`), keyed route isolation, and `12dp` scrollbar. | `AppShellConfig::new(&nav_items, chor).title().subtitle().route_key().top_bar().scroll_state().sidebar_collapsed().sidebar_width_dp()` |
| `NavItem` | Top-level navigation entry inside `AppShell`. | `NavItem::new(key, label, icon, active).with_shape(fn)` |
| `overlay_host` | Root wrapper mounting instant-exit overlays (`Modal`, `BottomSheet`, `CommandPalette`, `Toast`, compact `DatePicker` sheet) with zero ghosting. | `overlay_host(shell, overlays_iter)` |
| `bento_grid` | Primary dashboard grid (`12 → 6 → 1` cols) with matched row heights and `>= 8dp` shadow gutters. | `bento_grid(skin, bp, vec![(BentoSpan::Quarter/Third/Half/TwoThirds/Full/Custom, el)])` |
| `adaptive_grid` | Uniform multi-column card/gallery grid reflowing by min item width. | `adaptive_grid(skin, viewport_w, min_item_w, gap_dp, items)` |
| `responsive_stack` | Row on `Expanded`/`Medium`, vertical stack on `Compact`. | `responsive_stack(bp, gap_dp, items)` |
| `card` | Primary bordered `Tier 2` container (`2.5dp` stroke, `0dp` radius, hard shadow). | `CardConfig::default_card(skin)` / `::dashboard(skin).tier().polarity().padding().accent_fill()` |
| `button` / `button_stateful` | Mechanical press-slam button (`40ms` slam, `60ms` release); hugs label via `.self_start()`. | `ButtonConfig::new(key, label).variant(Primary/Secondary/Destructive/Ghost/Icon).disabled().loading().icon()` |
| `text_input` | Single/multi-line bordered field with error/disabled diagonal hatch and Dark-safe selection colors. | `TextInputConfig::new(key, &edit).label().placeholder().error().multiline().disabled()` |
| `switch` | Binary on/off toggle with namespaced thumb key (`{key}-thumb`). | `switch(skin, ctx, key, label, on, disabled, on_toggle)` |
| `checkbox` | Tri-state check box (`Unchecked`/`Checked`/`Indeterminate`) with geometric `Shape` glyph. | `checkbox(skin, ctx, key, label, CheckState, disabled, on_toggle)` |
| `radio` | Mutually exclusive option selector. | `radio(skin, ctx, key, label, selected, disabled, on_select)` |
| `slider` | Horizontal range drag input with thumb-center pointer math and viewport clamp. | `slider(skin, ctx, key, label, value_0_1, width_dp, disabled, on_change)` |
| `dropdown` / `dropdown_with_highlight` | Top-layer floating `.anchored_fit().raise()` select menu with full keyboard loop and outside-click close. | `DropdownConfig::new(key, &opts, selected, open).highlighted().label().disabled()` |
| `modal` / `modal_with_return` | Content-hugging centered `Tier 4` dialog over WGSL `Halftone` scrim; traps focus & closes on `Escape`. | `modal_with_return(skin, ctx, key, title, body, footer, width_dp, focus_return_key, on_close)` |
| `bottom_sheet` / `bottom_sheet_with_return` | Content-hugging bottom `Tier 4` sheet over `Halftone` scrim with swipe-down handle & safe-area inset. | `bottom_sheet_with_return(skin, ctx, key, title, body, focus_return_key, on_dismiss)` |
| `command_palette` / `command_palette_nav` / `command_palette_nav_with_return` | `Ctrl+K` / `Cmd+K` searchable launcher (`Arrow`/`Tab`/`Shift+Tab`/`Home`/`End`/`Enter`/`Escape`, scrollable capped list). | `CommandItem { id, label, shortcut }`, `query: &TextEdit`, `active_index`, `focus_return_key` |
| `toast` | Viewport-clamped notification banner with dismiss button and wrapping body. | `toast(skin, ctx, key, title, message, ToastTone, on_dismiss)` |
| `tabs` | Horizontal latched tab switcher (`ArrowLeft`/`Right`/`Home`/`End`, inset focus ring). | `tabs(skin, ctx, key, &labels, active_idx, on_select)` |
| `accordion` | Collapsible bordered section with snapped geometric chevron. | `accordion(skin, ctx, key, title, open, body, on_toggle)` |
| `tooltip` | Inverted high-contrast `Tier 3` hint surface (`#000`/`#FFF` Light, `#E6E4DC`/`#16161A` Dark). | `tooltip(skin, ctx, label)` |
| `badge` | Compact uppercase status/category tag (`border.strong` across both themes). | `badge(skin, ctx, label, BadgeTone::{Neutral,Accent,Secondary,Pop,Positive,Negative,Warning})` |
| `progress_bar_solid` | Solid chunky progress bar with optional `45deg` hatch and auto-contrast centered label. | `progress_bar_solid(skin, ctx, label, value_label, frac_0_1, height_dp, fill, hatched)` |
| `progress_bar_segmented` | Discrete tick-block progress bar (`filled / total`). | `progress_bar_segmented(skin, ctx, filled, total, hatched_idx, height_dp)` |
| `stacked_progress_bar` | Multi-series proportional bar with legend & non-zero-only dividers. | `stacked_progress_bar(skin, ctx, &[ProgressSegment { label, value, color }], show_legend)` |
| `media_frame` | Bordered `Tier 2` container framing media/preview content. | `media_frame(skin, ctx, w_dp, h_dp, child)` |
| `marquee` / `marquee_keyed` / `marquee_with_pause` | Seamless compositor-driven horizontal ticker (`LoopSpec::slide`); pass `paused` when occluded. | `marquee_with_pause(skin, ctx, key, &items, paused)` |
| `kbd` | Mechanical keycap badge (`JetBrains Mono`, `2dp` border, `2dp` bottom lip). | `kbd(skin, ctx, key_label)` |
| `starburst` / `sticker` | Pop-art multi-point badge or rotated callout sticker. | `starburst(skin, ctx, size_dp, points, label, fill)` / `sticker(skin, ctx, label, angle_deg, fill)` |
| `empty_state` | Centered zero-data card with icon, heading, helper copy, and single primary CTA. | `empty_state(skin, ctx, key, icon, title, subtitle, cta_label, on_cta)` |
| `date_picker` | Single/Range date selector with `2dp` vector icon, tiled `2dp` hard-shadow calendar, opaque `surface.range_tint`, floating desktop popover → `320dp`-safe compact `BottomSheet`. | `DatePickerConfig::new(key, sel, year, month, today, open, bp).label().bounds(min, max).view_mode().disabled()` |
| `pagination` | Paged navigation bar (`Default`/`Simple`/`Compact`), auto-collapsing `< 600dp` and safe at `total == 0`. | `PaginationConfig::new(key, page, total, bp).mode().siblings()` |
| `stat_card` | KPI display card with `tnum` hero numeral, optional delta badge & comparison line. | `StatCardConfig::new(eyebrow, value).variant(Neutral/AccentHero).unit().delta((txt, tone)).comparison()` |
| `bar_chart` | Vertical/horizontal bar chart with snapped gridlines, `Hatch`/`CrossHatch`, overlay hover `Tooltip`, and empty state. | `bar_chart(skin, ctx, key, &[BarDatum], height_dp, BarOrientation, hovered_idx, on_hover)` |
| `sparkline` | Compact inline trend polyline with end node; guards `NaN`/empty/non-positive dimensions. | `sparkline(skin, ctx, &values, width_dp, height_dp)` |
| `activity_heatmap` | 5-level discrete square matrix with summary footer, legend, tooltip, and mobile right-auto-scroll. | `activity_heatmap(skin, ctx, key, &[HeatmapCell], &months, hovered_idx, bp, on_hover)` |
| `data_table` | Sortable `tnum` table (desktop grid → mobile card stack) with namespaced pager & empty guards. | `data_table(skin, ctx, key, &[TableColumn], rows, total, page, page_size, sort, selected, bp, ...)` |
| `activity_list` | Non-interactive bordered event feed with hard-clipped titles and empty state. | `activity_list(skin, ctx, key, &[ActivityItem])` |
| `scroll_area` / `neo_scrollbar_v` | Scrollable container with `12dp` bordered Neo-Brutalist vertical scrollbar rail. | `scroll_area(skin, ctx, key, ScrollState, child, on_pos, on_ui)` |
| `NeoBrutalismTheme` | Swappable theme preset (`LazyLock`-cached Light/Dark). Prefer `preset_for_mode` for zero per-frame allocations. | `NeoBrutalismTheme::preset_for_mode(mode)` / `::for_mode(mode).with_colors().with_surface_shader()` |
| `ThemeContext` | Per-frame mode, density, reduced-motion, touch, scale, safe-area, and viewport bundle. | `ThemeContext::from_cx(cx, mode_override, density, reduced_motion_override)` |
| `NavChoreography` / `BreakpointState` | Non-overlapping Exit → Enter nav state machine with `±20dp` resize hysteresis. | `NavChoreography::from_width(w)` / `chor.sync_for_view(bp, ctx.reduced_motion)` |
| `configure_app_fonts` | Bundles SIL OFL `Space Grotesk`, `Public Sans`, and `JetBrains Mono` into `AppSpec`. | `configure_app_fonts(AppSpec::new(...))` |
| `is_command_palette_shortcut` / `is_alt_shortcut` | Cross-platform chord matchers for `Ctrl+K`/`Cmd+K` and `Alt+<ch>` (`on_key_capture`). | `is_command_palette_shortcut(ev)` / `is_alt_shortcut(ev, tx.key_base(), '1')` |
| `apply_focus_ring` / `apply_inset_focus_ring` | Double-stroke offset focus ring (outer for standalone controls; inset inside clipped borders). | `apply_focus_ring(el, skin, ctx.scale_factor)` |
| `apply_inset_border` / `snap_dp` / `shadow_gutter_dp` | Physical-pixel snapping (`max(1, round(dp * scale))`) and `>= 8dp` shadow paint-bleed gutters. | `with_directional_shadow_gutter(el, shadow_gutter_dp(skin, tier))` |
| `dot_grid_layer` / `disabled_hatch_layer` / `modal_scrim_layer` | Single-pass cached WGSL procedural GPU shaders (never spawn dot/stripe quads). | `disabled_hatch_overlay(skin)` / `pattern_for_shader(shader, skin)` |

## Quick Rules

- **Root & Navigation (`AppShell`):** Always call `configure_app_fonts(...)`, pass a unique `route_key` per tab/screen (auto scroll-reset + zero ghosting), wrap the shell + overlays in `overlay_host(shell, overlays)`, and call `chor.sync_for_view(bp, ctx.reduced_motion)` inside `view()` so cold launches at `320dp` snap cleanly to `BottomBar`.
- **Theme Performance:** Borrow `NeoBrutalismTheme::preset_for_mode(ctx.mode)` inside `view()` (zero per-frame `srgb_to_linear` recomputation or `String` clone); use `for_mode(mode)` only when overriding tokens.
- **Grid (`BentoGrid`):** Use `bento_grid` for dashboard rows (`Quarter` 4-up, `Third` 3-up, `TwoThirds + Third` chart split). Never nest `truncate_fade()` or soft gradients — use `.wrap()` or `.single_line().clip_x()`.
- **80 / 15 / 5 Accent Restraint:** ~80% neutral surfaces (`surface.canvas` / `surface.card`), ~15% structural ink (`border.strong` / `text.primary` / `shadow.*`), ~5% high-chroma accents. Use **at most 1** `StatCardVariant::AccentHero` per viewport and reserve `accent.primary` for the single primary CTA or active state.
- **Overlays & `focus_return`:** Use `modal_with_return`, `bottom_sheet_with_return`, and `command_palette_nav_with_return` with the launcher button's `key` so `Escape` restores keyboard focus cleanly. Pass `paused = modal_open || sheet_open || palette_open` to `marquee_with_pause` so covered overlays drop to `0` animating frames at rest.
- **Shortcuts (`on_key_capture`):** Wire global `Ctrl+K`/`Cmd+K` (`is_command_palette_shortcut`) and `Alt+<ch>` (`is_alt_shortcut`) chords in `.on_key_capture(...)` on `rune::App`, never bare single-key badges inside autofocused inputs.
- **Aesthetics (Non-Negotiable):** `0dp` corners, `2.5dp` snapped borders, solid hard offset shadows (`#000000` Light / `#827F77` Dark), opaque `surface.range_tint` (never translucent alpha over hard shadows), procedural hatch for disabled states (never `opacity: 0.5`), and `0ms` instant transitions under `reduced_motion`.
