//! `#25 DatePicker` (with Calendar) — Single Date, Date Range, Month/Year quick-jump,
//! Desktop floating `Tier 3` Popover (raised above all sibling cards) → Mobile `Compact`
//! content-hugging `BottomSheet`, styled with authentic Neo-Brutalist `2dp` hard-shadow tiles
//! and `40ms` mechanical press-slam physics.

use std::sync::Arc;

use rune::{Align, Anim, Color, Cursor, Curve, Easing, El, Key, KeyEvent, Shape, Side, Tx, col, el, row, text};

use crate::controls::{apply_focus_ring, apply_inset_focus_ring};
use crate::elevation::{ElevationTier, ShadowPolarity, elevated_surface, resolve_shadow};
use crate::overlays::bottom_sheet_with_return;
use crate::responsive::Breakpoint;
use crate::shaders::disabled_hatch_overlay;
use crate::skin::{Skin, ThemeContext, tonal_hover_accent, tonal_hover_surface};
use crate::snap::{
    apply_inset_border, apply_inset_border_sides, shadow_gutter_dp, snap_dp,
    with_directional_shadow_gutter,
};

const DAY_LABELS: [&str; 31] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31",
];

/// Crisp `2dp` geometric Rune `Shape` calendar icon matching library `×` and chevron chrome.
fn chrome_calendar_icon(color: Color, scale_factor: f32) -> El {
    let w = snap_dp(2.0, scale_factor);
    let shape = Shape::new()
        .stroke(vec![[2.5, 4.5], [13.5, 4.5], [13.5, 13.5], [2.5, 13.5], [2.5, 4.5]], w, color)
        .stroke(vec![[2.5, 7.5], [13.5, 7.5]], w, color)
        .stroke(vec![[5.5, 2.5], [5.5, 5.5]], w, color)
        .stroke(vec![[10.5, 2.5], [10.5, 5.5]], w, color)
        .view_box(16.0, 16.0);
    el().size(16.0, 16.0).shape(shape)
}

/// Mechanical `40ms` down / `60ms` up press animations honoring `reduced_motion`.
fn tile_press_anims(skin: &dyn Skin, ctx: ThemeContext) -> (Anim, Anim) {
    let m = skin.motion();
    let down_ms = m.effective_ms(m.press_slam_ms, ctx.reduced_motion);
    let up_ms = m.effective_ms(m.release_ms, ctx.reduced_motion);
    let to_anim = |ms: u32| {
        if ms == 0 {
            Anim::INSTANT
        } else {
            Anim::new(Curve::tween(ms as f32 / 1000.0, Easing::EASE_OUT))
        }
    };
    (to_anim(down_ms), to_anim(up_ms))
}

/// Wraps `face` with a crisp solid hard-edge offset shadow (`shadow_dp`, zero blur) matching
/// Light (`#000000`) and Dark (`#827F77`) tokens, slamming flush on press when `slam == true`.
fn hard_tile_shadow(
    skin: &dyn Skin,
    ctx: ThemeContext,
    shadow_dp: f32,
    face: El,
    slam: bool,
) -> El {
    let s = snap_dp(shadow_dp, ctx.scale_factor);
    let c = skin.colors();
    let (down, up) = tile_press_anims(skin, ctx);
    let face_el = if slam {
        face.group_press()
            .press_offset(s, s)
            .press_motion(down, up)
    } else {
        face
    };
    el().child(
        el().absolute(s, s)
            .w_full()
            .h_full()
            .inert()
            .fill(c.shadow_card_fill),
    )
    .child(face_el)
}

/// Plain Gregorian calendar date (zero external date crates needed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    /// `1..=12`
    pub month: u8,
    /// `1..=31`
    pub day: u8,
}

impl CalendarDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn from_month_clamped(year: i32, month: u8, day: u8) -> Self {
        let m = month.clamp(1, 12);
        let d = day.clamp(1, days_in_month(year, m));
        Self {
            year,
            month: m,
            day: d,
        }
    }

    /// Steps date forward/backward by `delta_days` days.
    pub fn add_days(self, delta_days: i32) -> Self {
        let days = to_days_since_epoch(self) + i64::from(delta_days);
        from_days_since_epoch(days)
    }

    /// Steps month forward/backward, clamping the day to the destination month length.
    pub fn add_months(self, delta_months: i32) -> Self {
        let (y, m) = shift_year_month(self.year, self.month, delta_months);
        Self::from_month_clamped(y, m, self.day)
    }
}

/// Returns `true` for Gregorian leap years.
#[inline]
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Returns the number of days in `(year, month)`.
#[inline]
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Shifts `(year, month)` by `delta_months`.
pub fn shift_year_month(year: i32, month: u8, delta_months: i32) -> (i32, u8) {
    let total = year * 12 + (i32::from(month.clamp(1, 12)) - 1) + delta_months;
    let ny = total.div_euclid(12);
    let nm = total.rem_euclid(12) + 1;
    (ny, nm as u8)
}

/// Howard Hinnant's `days_from_civil` (exact proleptic Gregorian day number relative to 1970-01-01).
fn to_days_since_epoch(d: CalendarDate) -> i64 {
    let y = i64::from(d.year) - if d.month <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(d.month);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(d.day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`to_days_since_epoch`].
fn from_days_since_epoch(z: i64) -> CalendarDate {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    CalendarDate::new(year as i32, m as u8, d as u8)
}

/// Weekday index where Sunday = `0`, Monday = `1`, ..., Saturday = `6`.
pub fn weekday_sunday0(date: CalendarDate) -> u8 {
    let z = to_days_since_epoch(date);
    // 1970-01-01 was Thursday (4).
    (z + 4).rem_euclid(7) as u8
}

/// Short English month name for header/quick-jump display.
pub const fn month_name(month: u8) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "???",
    }
}

/// Single cell inside the 7 × 6 calendar day matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarCell {
    pub date: CalendarDate,
    pub in_current_month: bool,
}

/// Generates all **42 cells (7 × 6)** for `(year, month)` including leading/trailing outside days.
pub fn calendar_grid_cells(year: i32, month: u8) -> [CalendarCell; 42] {
    let first = CalendarDate::new(year, month.clamp(1, 12), 1);
    let lead = i32::from(weekday_sunday0(first));
    let start = first.add_days(-lead);
    let mut cells = [CalendarCell {
        date: start,
        in_current_month: false,
    }; 42];
    for (i, slot) in cells.iter_mut().enumerate() {
        let date = start.add_days(i as i32);
        *slot = CalendarCell {
            date,
            in_current_month: date.year == year && date.month == month.clamp(1, 12),
        };
    }
    cells
}

/// Keyboard navigation delta helper for the calendar grid.
pub fn step_date_for_key(date: CalendarDate, ev: &KeyEvent) -> Option<CalendarDate> {
    match ev.key {
        Key::Left => Some(date.add_days(-1)),
        Key::Right => Some(date.add_days(1)),
        Key::Up => Some(date.add_days(-7)),
        Key::Down => Some(date.add_days(7)),
        Key::Home => Some(date.add_days(-i32::from(weekday_sunday0(date)))),
        Key::End => Some(date.add_days(6 - i32::from(weekday_sunday0(date)))),
        Key::PageUp => Some(date.add_months(if ev.mods.shift { -12 } else { -1 })),
        Key::PageDown => Some(date.add_months(if ev.mods.shift { 12 } else { 1 })),
        _ => None,
    }
}

/// Single-date or Range selection mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePickerSelection {
    #[default]
    None,
    Single(CalendarDate),
    Range {
        start: CalendarDate,
        end: Option<CalendarDate>,
    },
}

impl DatePickerSelection {
    pub fn is_endpoint(self, d: CalendarDate) -> bool {
        match self {
            Self::None => false,
            Self::Single(s) => s == d,
            Self::Range { start, end } => start == d || end == Some(d),
        }
    }

    pub fn is_in_range(self, d: CalendarDate) -> bool {
        if let Self::Range {
            start,
            end: Some(end),
        } = self
        {
            let (lo, hi) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            d > lo && d < hi
        } else {
            false
        }
    }

    pub fn display_text(self, placeholder: &str) -> String {
        match self {
            Self::None => placeholder.to_owned(),
            Self::Single(d) => d.format_iso(),
            Self::Range { start, end: None } => format!("{} → ...", start.format_iso()),
            Self::Range {
                start,
                end: Some(end),
            } => {
                let (lo, hi) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                format!("{} → {}", lo.format_iso(), hi.format_iso())
            }
        }
    }
}

/// Active view inside the calendar surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarViewMode {
    #[default]
    Days,
    Months,
}

/// Configuration for [`date_picker`].
#[derive(Clone, Copy, Debug)]
pub struct DatePickerConfig<'a> {
    pub key: &'a str,
    pub label: Option<&'a str>,
    pub placeholder: &'a str,
    pub selection: DatePickerSelection,
    pub visible_year: i32,
    pub visible_month: u8,
    pub today: CalendarDate,
    pub min_date: Option<CalendarDate>,
    pub max_date: Option<CalendarDate>,
    pub open: bool,
    pub view_mode: CalendarViewMode,
    pub disabled: bool,
    pub breakpoint: Breakpoint,
}

impl<'a> DatePickerConfig<'a> {
    pub const fn new(
        key: &'a str,
        selection: DatePickerSelection,
        visible_year: i32,
        visible_month: u8,
        today: CalendarDate,
        open: bool,
        breakpoint: Breakpoint,
    ) -> Self {
        Self {
            key,
            label: None,
            placeholder: "YYYY-MM-DD",
            selection,
            visible_year,
            visible_month,
            today,
            min_date: None,
            max_date: None,
            open,
            view_mode: CalendarViewMode::Days,
            disabled: false,
            breakpoint,
        }
    }

    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub const fn bounds(mut self, min: Option<CalendarDate>, max: Option<CalendarDate>) -> Self {
        self.min_date = min;
        self.max_date = max;
        self
    }

    pub const fn view_mode(mut self, mode: CalendarViewMode) -> Self {
        self.view_mode = mode;
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// `#25 DatePicker` — Single/Range date selector with Month/Year quick-jump. Renders as a
/// floating `Tier 3` anchored popover raised strictly above all sibling cards on `Expanded`/
/// `Medium`, and inside a content-hugging `Tier 4` `BottomSheet` on `Compact` / touch viewports.
pub fn date_picker<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: DatePickerConfig<'_>,
    on_toggle_open: impl Fn(&mut S, &mut Tx) + Clone + 'static,
    on_select_date: impl Fn(&mut S, CalendarDate, &mut Tx) + Clone + 'static,
    on_change_month: impl Fn(&mut S, i32, u8, &mut Tx) + Clone + 'static,
    on_toggle_view_mode: impl Fn(&mut S, &mut Tx) + 'static,
) -> (El, Option<El>) {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let is_compact = cfg.breakpoint.is_compact() || ctx.touch_controls;

    // Gutter-aware tile sizing so 7 shadowed tiles fit cleanly inside `320dp` BottomSheet.
    let tile_shadow = 2.0_f32;
    let cell_gap = if is_compact { 4.0_f32 } else { 5.0_f32 };
    let cell_size = if is_compact {
        let avail = ctx.viewport_size.0 - sp.s8 - b.strong * 2.0 - tile_shadow - cell_gap * 6.0;
        (avail / 7.0).floor().clamp(34.0, 42.0)
    } else {
        36.0
    };

    // Tactile Neo-Brutalist Trigger with crisp `2dp` Shape calendar icon and aligned focus ring.
    let resolved = resolve_shadow(
        skin,
        ElevationTier::Tier1,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
    );
    let icon_color = if cfg.disabled {
        c.text_muted
    } else {
        c.text_primary
    };
    let mut trigger_face = row()
        .min_w(220.0_f32.min((ctx.viewport_size.0 - sp.s8 * 2.0).max(160.0)))
        .min_h(ctx.min_hit_target_dp().max(40.0))
        .px(sp.s3)
        .gap(sp.s3)
        .justify_between()
        .center_y()
        .fill(if cfg.disabled {
            c.surface_subtle
        } else {
            c.surface_card
        })
        .child(
            el().grow(1.0).min_w(0.0).clip_x().child(
                text(cfg.selection.display_text(cfg.placeholder))
                    .single_line()
                    .font(t.mono_md.to_text_style())
                    .color(if matches!(cfg.selection, DatePickerSelection::None) || cfg.disabled {
                        c.text_muted
                    } else {
                        c.text_primary
                    }),
            ),
        )
        .child(chrome_calendar_icon(icon_color, ctx.scale_factor));
    if cfg.disabled {
        trigger_face = trigger_face.child(disabled_hatch_overlay(skin));
    } else if ctx.allow_hover_lift() {
        trigger_face = trigger_face.hover(tonal_hover_surface(skin));
    }
    trigger_face = apply_inset_border(
        trigger_face,
        b.strong,
        resolved.face_border_color,
        ctx.scale_factor,
    );

    let (down_anim, up_anim) = tile_press_anims(skin, ctx);
    let dp_offsets =
        crate::press::compute_press_offsets(skin, ctx, ElevationTier::Tier1, false, cfg.disabled);
    let dp_face = if cfg.disabled {
        trigger_face
    } else {
        trigger_face
            .group_press()
            .press_offset(dp_offsets.slam_dp, dp_offsets.slam_dp)
            .press_motion(down_anim, up_anim)
    };

    // Keep `.key()` + `.focusable()` + `apply_focus_ring()` tightly bound to the trigger face box
    // (OUTSIDE the outer shadow gutter wrapper so the ring never drifts upward or sideways!).
    let mut trigger = el()
        .key(cfg.key)
        .role("button")
        .label(cfg.label.unwrap_or(cfg.placeholder))
        .press_group()
        .focusable(!cfg.disabled)
        .cursor(if cfg.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        })
        .child(elevated_surface(
            skin,
            ElevationTier::Tier1,
            ShadowPolarity::Neutral,
            ctx.scale_factor,
            dp_face,
        ));
    if !cfg.disabled {
        trigger = apply_focus_ring(
            trigger.press_on_return().on_press(on_toggle_open.clone()),
            skin,
            ctx.scale_factor,
        );
    }

    let mut trigger_col = col().gap(sp.s1).items_start();
    if let Some(lbl) = cfg.label {
        trigger_col = trigger_col.child(
            text(t.label_sm.format_text(lbl))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        );
    }
    trigger_col = trigger_col.child(with_directional_shadow_gutter(
        trigger,
        shadow_gutter_dp(skin, ElevationTier::Tier1),
    ));

    if !cfg.open || cfg.disabled {
        return (trigger_col, None);
    }
    trigger_col = trigger_col.on_escape(on_toggle_open.clone());

    // Calendar header: tactile Neo-Brutalist `[<]  [Dec 2026]  [>]` with 2.5dp borders,
    // 2dp hard offset shadows, tonal hover, and 40ms mechanical press slam.
    let (py, pm) = shift_year_month(cfg.visible_year, cfg.visible_month, -1);
    let (ny, nm) = shift_year_month(cfg.visible_year, cfg.visible_month, 1);
    let prev_cb = on_change_month.clone();
    let next_cb = on_change_month.clone();
    let nav_h = if is_compact { 40.0 } else { 32.0 };
    let nav_shadow = snap_dp(tile_shadow, ctx.scale_factor);

    let make_nav_btn = |key_s: String,
                        aria: &'static str,
                        face_inner: El,
                        fill: Color,
                        on_act: Box<dyn Fn(&mut S, &mut Tx)>| {
        let face = apply_inset_border(
            face_inner.fill(fill).hover(tonal_hover_surface(skin)),
            b.strong,
            c.border_strong,
            ctx.scale_factor,
        );
        let hit = el()
            .key(key_s)
            .role("button")
            .label(aria)
            .press_group()
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut S, tx: &mut Tx| on_act(s, tx))
            .child(hard_tile_shadow(skin, ctx, nav_shadow, face, true));
        apply_focus_ring(hit, skin, ctx.scale_factor).pr(nav_shadow).pb(nav_shadow)
    };

    let prev_btn = make_nav_btn(
        format!("{}-prev-m", cfg.key),
        "Previous month",
        el().size(nav_h, nav_h)
            .center()
            .child(text("<").font(t.mono_md.to_text_style()).color(c.text_primary)),
        c.surface_card,
        Box::new(move |s, tx| prev_cb(s, py, pm, tx)),
    );
    let mode_btn = make_nav_btn(
        format!("{}-mode", cfg.key),
        "Switch month/year view",
        el().min_h(nav_h).px(12.0).center().child(
            text(format!(
                "{} {:04}",
                month_name(cfg.visible_month),
                cfg.visible_year
            ))
            .single_line()
            .font(t.label_md.to_text_style())
            .color(c.text_primary),
        ),
        c.surface_subtle,
        Box::new(on_toggle_view_mode),
    );
    let next_btn = make_nav_btn(
        format!("{}-next-m", cfg.key),
        "Next month",
        el().size(nav_h, nav_h)
            .center()
            .child(text(">").font(t.mono_md.to_text_style()).color(c.text_primary)),
        c.surface_card,
        Box::new(move |s, tx| next_cb(s, ny, nm, tx)),
    );

    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .gap(sp.s2)
        .pb(sp.s2)
        .child(prev_btn)
        .child(mode_btn)
        .child(next_btn);

    let calendar_body = match cfg.view_mode {
        CalendarViewMode::Months => {
            let mut grid = col().w_full().gap(6.0).pr(nav_shadow).pb(nav_shadow);
            for r in 0..4 {
                let mut r_el = row().w_full().gap(6.0);
                for col_i in 0..3 {
                    let m = (r * 3 + col_i + 1) as u8;
                    let is_cur = m == cfg.visible_month;
                    let cb = on_change_month.clone();
                    let yr = cfg.visible_year;
                    let face = apply_inset_border(
                        el().w_full()
                            .min_h(40.0)
                            .center()
                            .fill(if is_cur {
                                c.accent_primary
                            } else {
                                c.surface_card
                            })
                            .hover(if is_cur {
                                tonal_hover_accent(skin)
                            } else {
                                tonal_hover_surface(skin)
                            })
                            .child(
                                text(t.label_sm.format_text(month_name(m)))
                                    .single_line()
                                    .font(t.label_sm.to_text_style())
                                    .color(if is_cur {
                                        c.text_on_accent
                                    } else {
                                        c.text_primary
                                    }),
                            ),
                        if is_cur { b.strong } else { b.standard },
                        c.border_strong,
                        ctx.scale_factor,
                    );
                    let tile = if is_cur {
                        face.offset(nav_shadow, nav_shadow)
                    } else {
                        hard_tile_shadow(skin, ctx, nav_shadow, face, true)
                    };
                    let btn = apply_inset_focus_ring(
                        el().key(format!("{}-m-{m}", cfg.key))
                            .role("button")
                            .press_group()
                            .focusable(true)
                            .press_on_return()
                            .grow(1.0)
                            .cursor(Cursor::Pointer)
                            .on_press(move |s: &mut S, tx: &mut Tx| cb(s, yr, m, tx))
                            .child(tile),
                        skin,
                        ctx.scale_factor,
                    );
                    r_el = r_el.child(btn);
                }
                grid = grid.child(r_el);
            }
            col().gap(sp.s2).child(header).child(grid)
        }
        CalendarViewMode::Days => {
            let weekdays = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
            let mut wk_row = row().gap(cell_gap).pb(4.0).pr(nav_shadow);
            for wk in weekdays {
                wk_row = wk_row.child(
                    el().size(cell_size, 22.0).center().child(
                        text(t.label_sm.format_text(wk))
                            .single_line()
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    ),
                );
            }
            wk_row = apply_inset_border_sides(
                wk_row,
                [0.0, 0.0, b.standard, 0.0],
                c.border_strong,
                ctx.scale_factor,
            );

            let range_tint = c.surface_range_tint;
            let cells = calendar_grid_cells(cfg.visible_year, cfg.visible_month);
            let dp_key_shared: Arc<str> = Arc::from(cfg.key);
            let mut grid = col().gap(cell_gap).pt(4.0).pr(nav_shadow).pb(nav_shadow);

            for week in 0..6 {
                let mut r_el = row().gap(cell_gap);
                for day_idx in 0..7 {
                    let cell = cells[week * 7 + day_idx];
                    let out_of_bounds = cfg.min_date.is_some_and(|m| cell.date < m)
                        || cfg.max_date.is_some_and(|m| cell.date > m);
                    let is_selected = cfg.selection.is_endpoint(cell.date);
                    let is_in_range = cfg.selection.is_in_range(cell.date);
                    let is_today = cell.date == cfg.today;
                    let is_outside = !cell.in_current_month;

                    let (fill, fg, border_w, border_c, has_shadow, latched) = if out_of_bounds {
                        (
                            c.surface_subtle,
                            c.text_muted,
                            b.hairline,
                            c.border_subtle,
                            false,
                            false,
                        )
                    } else if is_selected {
                        (
                            c.accent_primary,
                            c.text_on_accent,
                            b.strong,
                            c.border_strong,
                            false,
                            true,
                        )
                    } else if is_today {
                        (
                            c.surface_card,
                            c.text_primary,
                            b.strong,
                            c.accent_secondary,
                            true,
                            false,
                        )
                    } else if is_in_range {
                        (
                            range_tint,
                            c.text_primary,
                            b.standard,
                            c.border_strong,
                            true,
                            false,
                        )
                    } else if is_outside {
                        (
                            c.surface_subtle,
                            c.text_muted,
                            b.hairline,
                            c.border_subtle,
                            false,
                            false,
                        )
                    } else {
                        (
                            c.surface_card,
                            c.text_primary,
                            b.standard,
                            c.border_strong,
                            true,
                            false,
                        )
                    };

                    let mut cell_face = el()
                        .size(cell_size, cell_size)
                        .center()
                        .fill(fill)
                        .child(
                            text(DAY_LABELS[(cell.date.day.clamp(1, 31) - 1) as usize])
                                .single_line()
                                .font(t.mono_md.to_text_style())
                                .color(fg),
                        );
                    if out_of_bounds {
                        cell_face = cell_face.child(disabled_hatch_overlay(skin));
                    } else if is_today && !is_selected {
                        cell_face = cell_face.child(
                            el().absolute(3.5, 3.5)
                                .size(5.0, 5.0)
                                .fill(c.accent_primary),
                        );
                    }
                    cell_face = apply_inset_border(cell_face, border_w, border_c, ctx.scale_factor);

                    let wrapped = if out_of_bounds {
                        el().key(format!("{}-d-{}-{}", cfg.key, week, day_idx))
                            .size(cell_size, cell_size)
                            .cursor(Cursor::NotAllowed)
                            .child(cell_face)
                    } else {
                        let cb = on_select_date.clone();
                        let month_cb = on_change_month.clone();
                        let d = cell.date;
                        let vis_y = cfg.visible_year;
                        let vis_m = cfg.visible_month;
                        let min_d = cfg.min_date;
                        let max_d = cfg.max_date;
                        let dp_key = Arc::clone(&dp_key_shared);

                        let interactive_face = cell_face.hover(if is_selected {
                            tonal_hover_accent(skin)
                        } else {
                            tonal_hover_surface(skin)
                        });
                        let visual = if has_shadow {
                            hard_tile_shadow(skin, ctx, nav_shadow, interactive_face, true)
                        } else if latched {
                            // Slammed-flat selected endpoint matching latched Tabs / Pagination.
                            interactive_face.offset(nav_shadow, nav_shadow)
                        } else {
                            interactive_face
                        };

                        apply_inset_focus_ring(
                            el().key(format!("{}-d-{}-{}", cfg.key, week, day_idx))
                                .size(cell_size, cell_size)
                                .role("button")
                                .label(d.format_iso())
                                .press_group()
                                .focusable(true)
                                .press_on_return()
                                .cursor(Cursor::Pointer)
                                .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                                    let Some(raw_next) = step_date_for_key(d, ev) else {
                                        return false;
                                    };
                                    let mut next = raw_next;
                                    if let Some(min_b) = min_d {
                                        next = next.max(min_b);
                                    }
                                    if let Some(max_b) = max_d {
                                        next = next.min(max_b);
                                    }
                                    if next == d {
                                        return true;
                                    }
                                    let (target_y, target_m) =
                                        if (next.year, next.month) != (vis_y, vis_m) {
                                            month_cb(s, next.year, next.month, tx);
                                            (next.year, next.month)
                                        } else {
                                            (vis_y, vis_m)
                                        };
                                    let next_cells = calendar_grid_cells(target_y, target_m);
                                    if let Some(pos) = next_cells.iter().position(|c| c.date == next)
                                    {
                                        let nw = pos / 7;
                                        let nd = pos % 7;
                                        tx.focus(format!("{dp_key}-d-{nw}-{nd}"), true);
                                    }
                                    true
                                })
                                .on_press(move |s: &mut S, tx: &mut Tx| cb(s, d, tx))
                                .child(visual),
                            skin,
                            ctx.scale_factor,
                        )
                    };
                    r_el = r_el.child(wrapped);
                }
                grid = grid.child(r_el);
            }
            col().gap(4.0).child(header).child(wk_row).child(grid)
        }
    };

    if is_compact {
        let sheet_key = format!("{}-sheet", cfg.key);
        let sheet = bottom_sheet_with_return(
            skin,
            ctx,
            &sheet_key,
            "Select Date",
            el().w_full().center().child(calendar_body),
            Some(cfg.key),
            on_toggle_open,
        );
        (trigger_col, Some(sheet))
    } else {
        let popover_face = apply_inset_border(
            el().padding(sp.s3).fill(c.surface_card).child(calendar_body),
            b.strong,
            c.border_strong,
            ctx.scale_factor,
        );
        let esc_cb = on_toggle_open.clone();
        let outside_cb = on_toggle_open;
        let popover = with_directional_shadow_gutter(
            elevated_surface(
                skin,
                ElevationTier::Tier3,
                ShadowPolarity::Neutral,
                ctx.scale_factor,
                popover_face,
            )
            .self_start()
            .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                if matches!(ev.key, Key::Escape) {
                    esc_cb(s, tx);
                    true
                } else {
                    false
                }
            }),
            shadow_gutter_dp(skin, ElevationTier::Tier3),
        )
        .anchored_fit(cfg.key, Side::Bottom, Align::Start, sp.s1)
        .anchored_flip(true)
        .raise();

        let wrapped_col = trigger_col.child(popover).modal_tx(true, outside_cb);
        (wrapped_col, None)
    }
}
