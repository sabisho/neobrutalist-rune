//! Dashboard & Data Visualization Suite (v3.2):
//! - `#28 StatCard` (`Neutral` and `AccentHero`, 4:1 typographic contrast, `tnum`)
//! - `#29 BarChart` (vertical/horizontal, snapped gridlines, GPU `Hatch`/`CrossHatch`) + `Sparkline`
//! - `#30 ActivityHeatmap` (5-level discrete bordered square matrix, legend, horizontal scroll)
//! - `#31 DataTable` (sticky sortable header, right-aligned `tnum`, mobile card-stack reflow) +
//!   `ActivityList`

use rune::{Color, Cursor, El, Key, KeyEvent, LineCap, Shape, Tx, col, el, row, text};

use crate::controls::{apply_focus_ring, apply_inset_focus_ring};

use crate::display::{BadgeTone, badge};
use crate::elevation::{ElevationTier, ShadowPolarity, elevated_surface, resolve_shadow};
use crate::overlays::tooltip;
use crate::pagination::{PaginationConfig, PaginationMode, pagination};
use crate::responsive::Breakpoint;
use crate::shaders::{HATCH_ALPHA_CHART, cross_hatch_layer, hatch_layer};
use crate::skin::{Skin, ThemeContext, tonal_hover_surface};
use crate::snap::{apply_inset_border, apply_inset_border_sides, snap_dp};

// ============================================================================
// #28 StatCard
// ============================================================================

/// Visual polarity for [`stat_card`]. Per `dashboard-design-guide.md`, use **at most 1**
/// `AccentHero` card per viewport (80/15/5 rule).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StatCardVariant {
    #[default]
    Neutral,
    AccentHero,
}

/// Configuration for [`stat_card`].
#[derive(Clone, Copy, Debug)]
pub struct StatCardConfig<'a> {
    pub eyebrow: &'a str,
    pub value: &'a str,
    pub unit: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub variant: StatCardVariant,
    pub compact_numeral: bool,
    pub delta: Option<(&'a str, BadgeTone)>,
    pub comparison: Option<&'a str>,
}

impl<'a> StatCardConfig<'a> {
    pub const fn new(eyebrow: &'a str, value: &'a str) -> Self {
        Self {
            eyebrow,
            value,
            unit: None,
            icon: None,
            variant: StatCardVariant::Neutral,
            compact_numeral: false,
            delta: None,
            comparison: None,
        }
    }

    pub const fn variant(mut self, variant: StatCardVariant) -> Self {
        self.variant = variant;
        self
    }

    pub const fn unit(mut self, unit: &'a str) -> Self {
        self.unit = Some(unit);
        self
    }

    pub const fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn compact_numeral(mut self, on: bool) -> Self {
        self.compact_numeral = on;
        self
    }

    pub const fn delta(mut self, label: &'a str, tone: BadgeTone) -> Self {
        self.delta = Some((label, tone));
        self
    }

    pub const fn comparison(mut self, label: &'a str) -> Self {
        self.comparison = Some(label);
        self
    }
}

/// `#28 StatCard` — Signature Neo-Brutalist KPI metric tile (`20dp` minimum padding, 4:1
/// typographic jump pairing `11dp` uppercase `JetBrains Mono` eyebrow with `44dp` `Space Grotesk`
/// tabular hero figure).
pub fn stat_card(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: StatCardConfig<'_>,
    footer_slot: Option<El>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let d = skin.dashboard();
    let is_hero = cfg.variant == StatCardVariant::AccentHero;
    let polarity = if is_hero {
        ShadowPolarity::Accent
    } else {
        ShadowPolarity::Neutral
    };
    let resolved = resolve_shadow(skin, ElevationTier::Tier2, polarity, ctx.scale_factor);
    let (fill, fg, muted) = if is_hero {
        (c.accent_primary, c.text_on_accent, c.text_on_accent)
    } else {
        (c.surface_card, c.text_primary, c.text_muted)
    };

    let mut header = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            text(t.label_sm.format_text(cfg.eyebrow))
                .font(t.label_sm.to_text_style())
                .color(muted),
        );
    if let Some(icon) = cfg.icon {
        header = header.child(apply_inset_border(
            el().size(28.0, 28.0)
                .center()
                .fill(if is_hero {
                    c.accent_primary
                } else {
                    c.surface_subtle
                })
                .child(text(icon).font(t.mono_md.to_text_style()).color(fg)),
            b.standard,
            resolved.face_border_color,
            ctx.scale_factor,
        ));
    }

    let numeral_style = if cfg.compact_numeral {
        t.kpi_md.to_text_style()
    } else {
        t.kpi_hero.to_text_style()
    };
    let mut kpi_row = row().w_full().min_w(0.0).gap(6.0).items_baseline().clip_x().child(
        el().min_w(0.0).shrink().clip_x().child(
            text(cfg.value)
                .single_line()
                .font(numeral_style)
                .color(fg),
        ),
    );
    if let Some(unit) = cfg.unit {
        kpi_row = kpi_row.child(
            text(unit)
                .font(t.mono_md.to_text_style())
                .color(muted),
        );
    }

    let mut body = col()
        .w_full()
        .h_full()
        .padding(d.stat_card_padding)
        .gap(10.0)
        .fill(fill)
        .child(header)
        .child(kpi_row);

    if let Some((delta_lbl, tone)) = cfg.delta {
        let mut meta = row().gap(8.0).center_y().child(badge(skin, ctx, delta_lbl, tone));
        if let Some(cmp) = cfg.comparison {
            meta = meta.child(
                text(cmp)
                    .font(t.body_sm.to_text_style())
                    .color(muted),
            );
        }
        body = body.child(meta);
    }
    if let Some(slot) = footer_slot {
        body = body.child(slot);
    }

    let face = apply_inset_border(body, b.strong, resolved.face_border_color, ctx.scale_factor);
    elevated_surface(skin, ElevationTier::Tier2, polarity, ctx.scale_factor, face)
}

// ============================================================================
// #29 BarChart & Sparkline
// ============================================================================

/// Visual style for an individual [`BarDatum`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BarStyle {
    /// Solid flat fill (`surface.subtle` by default, or explicit series color).
    #[default]
    Standard,
    /// Highlighted active/highest bar (`accent.primary` — enforces 80/15/5 restraint rule).
    Highlight,
    /// Projected/goal bar using procedural GPU `45deg` `Hatch` shader.
    Projected,
    /// Colorblind-safe secondary series using procedural GPU `CrossHatch` shader.
    SecondaryCrossHatch,
}

/// Single category datum inside [`bar_chart`].
#[derive(Clone, Copy, Debug)]
pub struct BarDatum<'a> {
    pub label: &'a str,
    pub value: f32,
    pub style: BarStyle,
}

/// Orientation for [`bar_chart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BarOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Computed safe scaling metrics for bar charts (pure helper for unit tests).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarScale {
    pub max_value: f32,
    pub ticks: [f32; 4],
}

/// Computes a safe non-zero maximum scale and 4 evenly spaced, human-friendly "nice" Y-axis ticks.
///
/// For small integer data (e.g., max `5`), chooses integer step sizes (`[0, 2, 4, 6]`) so
/// rounded tick labels never become uneven (`0 / 2 / 3 / 5`) and bars align strictly with ticks.
/// Returns `max_value = 1.0` for empty, negative, or non-finite input slices.
pub fn compute_bar_scale(data: &[BarDatum<'_>], max_override: Option<f32>) -> BarScale {
    let raw_max = max_override.unwrap_or_else(|| {
        data.iter()
            .map(|d| if d.value.is_finite() && d.value > 0.0 { d.value } else { 0.0 })
            .fold(0.0_f32, f32::max)
    });
    if !raw_max.is_finite() || raw_max <= 0.0 {
        return BarScale {
            max_value: 1.0,
            ticks: [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0],
        };
    }

    let raw_step = raw_max / 3.0;
    let exp = raw_step.log10().floor();
    let mag = 10.0_f32.powf(exp);
    let frac = raw_step / mag;
    let nice_mult = if frac <= 1.0 + 1e-5 {
        1.0
    } else if frac <= 2.0 + 1e-5 {
        2.0
    } else if frac <= 2.5 + 1e-5 && mag >= 10.0 {
        2.5
    } else if frac <= 3.0 + 1e-5 {
        3.0
    } else if frac <= 4.0 + 1e-5 {
        4.0
    } else if frac <= 5.0 + 1e-5 {
        5.0
    } else {
        10.0
    };
    let step = if raw_max >= 1.0 && (raw_max.fract().abs() < 1e-4) {
        (nice_mult * mag).ceil().max(1.0)
    } else {
        nice_mult * mag
    };
    let max_value = step * 3.0;
    BarScale {
        max_value,
        ticks: [0.0, step, step * 2.0, max_value],
    }
}

fn format_bar_tick(tick: f32) -> String {
    if !tick.is_finite() {
        "0".to_owned()
    } else if (tick - tick.round()).abs() < 1e-3 {
        format!("{:.0}", tick.round())
    } else {
        format!("{tick:.1}")
    }
}

/// `#29 BarChart` — Zero-gradient, pixel-snapped bordered bar chart with GPU `Hatch`/`CrossHatch`
/// projected & secondary fills and interactive hover datum `Tooltip`.
#[allow(clippy::too_many_arguments)]
pub fn bar_chart<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    data: &[BarDatum<'_>],
    height_dp: f32,
    orientation: BarOrientation,
    hovered_index: Option<usize>,
    on_hover: impl Fn(&mut S, Option<usize>, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let p = skin.patterns();
    let d = skin.dashboard();
    let scale = compute_bar_scale(data, None);
    let border_w = snap_dp(d.chart_bar_border, ctx.scale_factor);
    let grid_w = snap_dp(d.chart_gridline_stroke, ctx.scale_factor);

    let safe_h = if height_dp.is_finite() {
        height_dp.max(40.0)
    } else {
        160.0
    };
    if data.is_empty() {
        return el()
            .key(key)
            .w_full()
            .h(safe_h)
            .center()
            .fill(c.surface_subtle)
            .child(
                text("No data")
                    .font(t.mono_md.to_text_style())
                    .color(c.text_muted),
            );
    }

    let format_datum = |v: f32, precision: usize| -> String {
        if !v.is_finite() {
            "—".to_owned()
        } else if precision == 0 {
            format!("{:.0}", v)
        } else {
            format!("{:.1}", v)
        }
    };

    let tooltip_overlay = if let Some(hi) = hovered_index
        && let Some(datum) = data.get(hi)
    {
        row()
            .key(format!("{key}-tip"))
            .absolute(0.0, 0.0)
            .w_full()
            .justify_end()
            .inert()
            .child(tooltip(
                skin,
                ctx,
                &format!("{}: {}", datum.label, format_datum(datum.value, 1)),
            ))
    } else {
        row()
            .key(format!("{key}-tip"))
            .absolute(0.0, 0.0)
            .size(0.0, 0.0)
            .inert()
    };

    match orientation {
        BarOrientation::Vertical => {
            let mut y_labels = col()
                .h(safe_h)
                .justify_between()
                .pr(8.0);
            for tick in scale.ticks.iter().rev() {
                y_labels = y_labels.child(
                    text(format_bar_tick(*tick))
                        .font(t.micro_axis.to_text_style())
                        .color(c.viz_axis_text),
                );
            }

            let mut bars_row = row()
                .w_full()
                .h(safe_h)
                .gap(d.chart_bar_gap)
                .items_end()
                .px(4.0);

            for (idx, datum) in data.iter().enumerate() {
                let safe_val = if datum.value.is_finite() {
                    datum.value.max(0.0)
                } else {
                    0.0
                };
                let frac = (safe_val / scale.max_value).clamp(0.0, 1.0);
                let is_hovered = hovered_index == Some(idx);
                let fill = if is_hovered || datum.style == BarStyle::Highlight {
                    c.accent_primary
                } else {
                    match datum.style {
                        BarStyle::Standard => c.viz_series_2,
                        BarStyle::Projected => c.viz_series_1,
                        BarStyle::SecondaryCrossHatch => c.viz_series_2,
                        BarStyle::Highlight => c.accent_primary,
                    }
                };
                let bar_h = if safe_val > 0.0 {
                    (frac * safe_h).max(2.0)
                } else {
                    0.0
                };
                let mut bar_el = el().w_full().h(bar_h).fill(fill);
                if datum.style == BarStyle::Projected {
                    bar_el = bar_el.child(hatch_layer(
                        Color::TRANSPARENT,
                        c.border_strong.alpha(HATCH_ALPHA_CHART),
                        p.hatch_stroke,
                        p.hatch_spacing,
                    ));
                } else if datum.style == BarStyle::SecondaryCrossHatch {
                    bar_el = bar_el.child(cross_hatch_layer(
                        Color::TRANSPARENT,
                        c.border_strong.alpha(HATCH_ALPHA_CHART),
                        1.5,
                        p.crosshatch_spacing,
                    ));
                }
                if bar_h > 0.0 {
                    bar_el = apply_inset_border(bar_el, border_w, c.border_strong, ctx.scale_factor);
                }

                let a11y_label = format!("{}: {}", datum.label, format_datum(datum.value, 1));
                let cb_hover = on_hover.clone();
                let cb_focus = on_hover.clone();
                let cb_press = on_hover.clone();
                let slot = apply_inset_focus_ring(
                    col()
                        .key(format!("{key}-bar-{idx}"))
                        .role("button")
                        .label(a11y_label)
                        .focusable(true)
                        .press_on_return()
                        .grow(1.0)
                        .h_full()
                        .justify_end()
                        .cursor(Cursor::Pointer)
                        .on_hover_change(move |s: &mut S, h, tx: &mut Tx| {
                            cb_hover(s, if h { Some(idx) } else { None }, tx);
                        })
                        .on_focus_change(move |s: &mut S, f, tx: &mut Tx| {
                            cb_focus(s, if f { Some(idx) } else { None }, tx);
                        })
                        .on_press(move |s: &mut S, tx: &mut Tx| {
                            let next = if is_hovered { None } else { Some(idx) };
                            cb_press(s, next, tx);
                        })
                        .child(bar_el),
                    skin,
                    ctx.scale_factor,
                );
                bars_row = bars_row.child(slot);
            }

            let mut grid_bg = col().absolute(0.0, 0.0).w_full().h(safe_h).justify_between().inert();
            for i in 0..4 {
                grid_bg = grid_bg.child(el().w_full().h(if i == 3 {
                    snap_dp(b.standard, ctx.scale_factor)
                } else {
                    grid_w
                }).fill(if i == 3 {
                    c.border_strong
                } else {
                    c.viz_gridline
                }));
            }

            let mut x_labels = row().w_full().gap(d.chart_bar_gap).px(4.0).pt(6.0);
            for datum in data {
                x_labels = x_labels.child(
                    el().grow(1.0).min_w(0.0).center().clip_x().child(
                        text(datum.label)
                            .single_line()
                            .font(t.micro_axis.to_text_style())
                            .color(c.viz_axis_text),
                    ),
                );
            }

            let plot = col()
                .grow(1.0)
                .min_w(0.0)
                .child(el().w_full().h(safe_h).child(grid_bg).child(bars_row))
                .child(x_labels);

            col()
                .w_full()
                .child(tooltip_overlay)
                .child(row().w_full().child(y_labels).child(plot))
        }
        BarOrientation::Horizontal => {
            let mut stack = col().w_full().gap(d.chart_bar_gap);
            for (idx, datum) in data.iter().enumerate() {
                let safe_val = if datum.value.is_finite() {
                    datum.value.max(0.0)
                } else {
                    0.0
                };
                let frac = (safe_val / scale.max_value).clamp(0.0, 1.0);
                let is_hovered = hovered_index == Some(idx);
                let fill = if is_hovered || datum.style == BarStyle::Highlight {
                    c.accent_primary
                } else {
                    match datum.style {
                        BarStyle::Projected => c.viz_series_1,
                        BarStyle::Highlight => c.accent_primary,
                        BarStyle::Standard | BarStyle::SecondaryCrossHatch => c.viz_series_2,
                    }
                };
                let mut bar_el = el().w_frac(frac.max(0.02)).h(22.0).fill(fill);
                if datum.style == BarStyle::Projected {
                    bar_el = bar_el.child(hatch_layer(
                        Color::TRANSPARENT,
                        c.border_strong.alpha(HATCH_ALPHA_CHART),
                        p.hatch_stroke,
                        p.hatch_spacing,
                    ));
                } else if datum.style == BarStyle::SecondaryCrossHatch {
                    bar_el = bar_el.child(cross_hatch_layer(
                        Color::TRANSPARENT,
                        c.border_strong.alpha(HATCH_ALPHA_CHART),
                        1.5,
                        p.crosshatch_spacing,
                    ));
                }
                bar_el = apply_inset_border(bar_el, border_w, c.border_strong, ctx.scale_factor);
                let a11y_label = format!("{}: {}", datum.label, format_datum(datum.value, 1));
                let cb_hover = on_hover.clone();
                let cb_focus = on_hover.clone();
                let cb_press = on_hover.clone();
                stack = stack.child(apply_inset_focus_ring(
                    row()
                        .key(format!("{key}-hbar-{idx}"))
                        .role("button")
                        .label(a11y_label)
                        .focusable(true)
                        .press_on_return()
                        .w_full()
                        .gap(10.0)
                        .center_y()
                        .cursor(Cursor::Pointer)
                        .on_hover_change(move |s: &mut S, h, tx: &mut Tx| {
                            cb_hover(s, if h { Some(idx) } else { None }, tx);
                        })
                        .on_focus_change(move |s: &mut S, f, tx: &mut Tx| {
                            cb_focus(s, if f { Some(idx) } else { None }, tx);
                        })
                        .on_press(move |s: &mut S, tx: &mut Tx| {
                            let next = if is_hovered { None } else { Some(idx) };
                            cb_press(s, next, tx);
                        })
                        .child(
                            el().w(64.0).min_w(0.0).clip_x().child(
                                text(datum.label)
                                    .single_line()
                                    .font(t.micro_axis.to_text_style())
                                    .color(c.viz_axis_text),
                            ),
                        )
                        .child(el().grow(1.0).min_w(0.0).h(22.0).fill(c.viz_track_bg).child(bar_el))
                        .child(
                            el().w(44.0).justify_end().clip_x().child(
                                text(format_datum(datum.value, 0))
                                    .single_line()
                                    .font(t.mono_md.to_text_style())
                                    .color(c.text_primary),
                            ),
                        ),
                    skin,
                    ctx.scale_factor,
                ));
            }
            col().w_full().child(tooltip_overlay).child(stack)
        }
    }
}

/// Surface polarity preset for [`sparkline_with_polarity`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SparklinePolarity {
    /// Standard card surface (`viz.sparkline_stroke` and `viz.sparkline_node`).
    #[default]
    Default,
    /// High-contrast ink on an `AccentHero` card (`text.on_accent` for both stroke and node).
    OnAccent,
}

/// `#29 Sparkline` — Sharp, **angular polyline** (strictly zero Bezier smoothing), `2.5dp` stroke
/// in `viz.sparkline_stroke`, and a `6dp × 6dp` bordered square terminal node.
pub fn sparkline(
    skin: &dyn Skin,
    ctx: ThemeContext,
    values: &[f32],
    width_dp: f32,
    height_dp: f32,
) -> El {
    sparkline_with_polarity(skin, ctx, values, width_dp, height_dp, SparklinePolarity::Default)
}

/// `#29 Sparkline` choosing default or high-contrast `OnAccent` stroke/node tokens.
pub fn sparkline_with_polarity(
    skin: &dyn Skin,
    ctx: ThemeContext,
    values: &[f32],
    width_dp: f32,
    height_dp: f32,
    polarity: SparklinePolarity,
) -> El {
    let c = skin.colors();
    let (stroke, node) = match polarity {
        SparklinePolarity::Default => (c.viz_sparkline_stroke, c.viz_sparkline_node),
        SparklinePolarity::OnAccent => (c.text_on_accent, c.text_on_accent),
    };
    sparkline_colored(skin, ctx, values, width_dp, height_dp, stroke, node)
}

/// `#29 Sparkline` with explicit stroke and terminal-node colors.
pub fn sparkline_colored(
    skin: &dyn Skin,
    ctx: ThemeContext,
    values: &[f32],
    width_dp: f32,
    height_dp: f32,
    stroke_color: Color,
    node_color: Color,
) -> El {
    let c = skin.colors();
    let d = skin.dashboard();
    let b = skin.border_widths();
    let safe_w = if width_dp.is_finite() {
        width_dp.max(0.0)
    } else {
        0.0
    };
    let safe_h = if height_dp.is_finite() {
        height_dp.max(0.0)
    } else {
        0.0
    };
    if values.is_empty() || safe_w <= 0.0 || safe_h <= 0.0 {
        return el().size(safe_w, safe_h);
    }

    let min_v = values
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f32::INFINITY, f32::min);
    let max_v = values
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(f32::NEG_INFINITY, f32::max);
    if !min_v.is_finite() || !max_v.is_finite() {
        return el().size(safe_w, safe_h);
    }
    let span = (max_v - min_v).max(1e-3);
    let pad = d.sparkline_node_size * 0.5 + 1.0;
    let inner_w = (safe_w - pad * 2.0).max(1.0);
    let inner_h = (safe_h - pad * 2.0).max(1.0);
    let denom = (values.len().saturating_sub(1)).max(1) as f32;

    let pts: Vec<[f32; 2]> = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let safe_v = if v.is_finite() { v } else { min_v };
            let x = pad + (i as f32 / denom) * inner_w;
            let norm_y = ((safe_v - min_v) / span).clamp(0.0, 1.0);
            let y = pad + (1.0 - norm_y) * inner_h;
            [x, y]
        })
        .collect();

    let stroke_w = snap_dp(d.sparkline_stroke, ctx.scale_factor);
    let shape = Shape::new()
        .stroke(pts.clone(), stroke_w, stroke_color)
        .view_box(safe_w, safe_h);

    let mut container = el().size(safe_w, safe_h).shape(shape);
    if let Some(&[lx, ly]) = pts.last() {
        let node = d.sparkline_node_size;
        container = container.child(apply_inset_border(
            el().absolute(lx - node * 0.5, ly - node * 0.5)
                .size(node, node)
                .fill(node_color),
            b.standard,
            c.border_strong,
            ctx.scale_factor,
        ));
    }
    container
}

// ============================================================================
// #30 ActivityHeatmap
// ============================================================================

/// Single day cell inside [`activity_heatmap`].
#[derive(Clone, Copy, Debug)]
pub struct HeatmapCell<'a> {
    pub date_label: &'a str,
    pub count: u32,
    /// Discrete intensity level `0..=4`.
    pub level: u8,
}

/// Summary statistics computed from heatmap cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeatmapStats {
    pub active_days: usize,
    pub longest_streak: usize,
    pub total_count: u64,
}

/// Pure helper computing active days, longest consecutive streak, and total count.
pub fn compute_heatmap_stats(cells: &[HeatmapCell<'_>]) -> HeatmapStats {
    let mut active_days = 0usize;
    let mut longest = 0usize;
    let mut current = 0usize;
    let mut total = 0u64;
    for cell in cells {
        total += u64::from(cell.count);
        if cell.count > 0 || cell.level > 0 {
            active_days += 1;
            current += 1;
            if current > longest {
                longest = current;
            }
        } else {
            current = 0;
        }
    }
    HeatmapStats {
        active_days,
        longest_streak: longest,
        total_count: total,
    }
}

/// `#30 ActivityHeatmap` — 5-level discrete square calendar matrix (`14dp` cells, `4dp` gap),
/// summary footer + `Less [0][1][2][3][4] More` legend, hover datum tooltip, and horizontal
/// scroll on `Medium`/`Compact`.
#[allow(clippy::too_many_arguments)]
pub fn activity_heatmap<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    cells: &[HeatmapCell<'_>],
    month_labels: &[&str],
    hovered_index: Option<usize>,
    bp: Breakpoint,
    on_hover: impl Fn(&mut S, Option<usize>, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let d = skin.dashboard();
    if cells.is_empty() {
        return col()
            .key(format!("{key}-root"))
            .w_full()
            .padding(skin.spacing().s4)
            .center()
            .fill(c.surface_subtle)
            .child(
                text("No activity recorded")
                    .font(t.mono_md.to_text_style())
                    .color(c.text_muted),
            );
    }

    let cell_sz = snap_dp(d.heatmap_cell_size, ctx.scale_factor);
    let gap = snap_dp(d.heatmap_cell_gap, ctx.scale_factor);
    let weeks = cells.len().div_ceil(7).max(1);
    let stats = compute_heatmap_stats(cells);

    let weekday_col = col()
        .key(format!("{key}-weekdays"))
        .gap(gap)
        .pr(6.0)
        .pt(if month_labels.is_empty() { 0.0 } else { 18.0 })
        .child(el().h(cell_sz).center_y().child(text("Mon").font(t.micro_axis.to_text_style()).color(c.viz_axis_text)))
        .child(el().h(cell_sz))
        .child(el().h(cell_sz).center_y().child(text("Wed").font(t.micro_axis.to_text_style()).color(c.viz_axis_text)))
        .child(el().h(cell_sz))
        .child(el().h(cell_sz).center_y().child(text("Fri").font(t.micro_axis.to_text_style()).color(c.viz_axis_text)))
        .child(el().h(cell_sz))
        .child(el().h(cell_sz));

    let mut cols_stack = col().key(format!("{key}-cols"));
    if !month_labels.is_empty() {
        let mut months_row = row().key(format!("{key}-months")).h(18.0).gap(gap);
        let step = (weeks / month_labels.len()).max(1);
        for (i, &lbl) in month_labels.iter().enumerate() {
            let w = (step as f32) * (cell_sz + gap) - gap;
            months_row = months_row.child(
                el().key(format!("{key}-m-{i}"))
                    .w(w.max(24.0))
                    .clip_x()
                    .child(
                        text(lbl)
                            .single_line()
                            .font(t.micro_axis.to_text_style())
                            .color(c.viz_axis_text),
                    ),
            );
        }
        cols_stack = cols_stack.child(months_row);
    }

    let mut matrix = row().key(format!("{key}-matrix")).gap(gap);
    for w in 0..weeks {
        let mut wk_col = col().key(format!("{key}-w-{w}")).gap(gap);
        for day in 0..7 {
            let idx = w * 7 + day;
            if let Some(cell) = cells.get(idx) {
                let is_hovered = hovered_index == Some(idx);
                let fill = c.viz_heatmap_level(cell.level);
                let (border_w, border_c) = if is_hovered {
                    (b.standard, c.focus_ring_outer)
                } else if cell.level == 0 {
                    (b.hairline, c.border_subtle)
                } else {
                    (d.heatmap_cell_border, c.border_strong)
                };
                let a11y_label = format!("{}: {} sessions", cell.date_label, cell.count);
                let cb_hover = on_hover.clone();
                let cb_focus = on_hover.clone();
                let cb_press = on_hover.clone();
                let sq = apply_focus_ring(
                    apply_inset_border(
                        el().key(format!("{key}-c-{idx}"))
                            .role("button")
                            .label(a11y_label)
                            .focusable(true)
                            .press_on_return()
                            .size(cell_sz, cell_sz)
                            .fill(fill)
                            .cursor(Cursor::Pointer)
                            .on_hover_change(move |s: &mut S, h, tx: &mut Tx| {
                                cb_hover(s, if h { Some(idx) } else { None }, tx);
                            })
                            .on_focus_change(move |s: &mut S, f, tx: &mut Tx| {
                                cb_focus(s, if f { Some(idx) } else { None }, tx);
                            })
                            .on_press(move |s: &mut S, tx: &mut Tx| {
                                let next = if is_hovered { None } else { Some(idx) };
                                cb_press(s, next, tx);
                            }),
                        border_w,
                        border_c,
                        ctx.scale_factor,
                    ),
                    skin,
                    ctx.scale_factor,
                );
                wk_col = wk_col.child(sq);
            } else {
                wk_col = wk_col.child(el().size(cell_sz, cell_sz));
            }
        }
        matrix = matrix.child(wk_col);
    }

    // Keep `weekday_col` outside the `.scroll_x()` viewport so Mon/Wed/Fri stay pinned/sticky
    // while weeks scroll horizontally on Medium/Compact viewports.
    let matrix_block = cols_stack.child(matrix);
    let vp_key = format!("{key}-viewport");
    let scroll_or_static = if bp.is_expanded() {
        el().key(vp_key).grow(1.0).min_w(0.0).child(matrix_block)
    } else {
        let scroll_target_x = (weeks as f32) * (cell_sz + gap);
        let target_key = vp_key.clone();
        el().key(vp_key)
            .grow(1.0)
            .min_w(0.0)
            .scroll_x()
            .pb(8.0)
            .on_mount(move |_s: &mut S, tx: &mut Tx| {
                tx.scroll_to_x(target_key.clone(), scroll_target_x);
            })
            .child(matrix_block)
    };
    let grid_block = row()
        .key(format!("{key}-grid"))
        .w_full()
        .items_start()
        .child(weekday_col)
        .child(scroll_or_static);

    let mut legend = row().key(format!("{key}-legend")).gap(4.0).center_y().child(
        text("Less")
            .font(t.micro_axis.to_text_style())
            .color(c.viz_axis_text),
    );
    for lv in 0..=4u8 {
        legend = legend.child(apply_inset_border(
            el().size(12.0, 12.0).fill(c.viz_heatmap_level(lv)),
            if lv == 0 { b.hairline } else { b.thin },
            if lv == 0 {
                c.border_subtle
            } else {
                c.border_strong
            },
            ctx.scale_factor,
        ));
    }
    legend = legend.child(
        text("More")
            .font(t.micro_axis.to_text_style())
            .color(c.viz_axis_text),
    );

    let footer = row()
        .key(format!("{key}-footer"))
        .w_full()
        .justify_between()
        .center_y()
        .flex_wrap()
        .gap(8.0)
        .child(
            text(format!(
                "{} active days • {}d longest streak • {} total",
                stats.active_days, stats.longest_streak, stats.total_count
            ))
            .font(t.mono_md.to_text_style())
            .color(c.text_muted),
        )
        .child(legend);

    // Keep tooltip in a fixed `.absolute().inert()` overlay slot so hovering cells NEVER inserts
    // or shifts sibling layout indices (eliminating the horizontal jump & glitch).
    let tooltip_overlay = if let Some(hi) = hovered_index
        && let Some(cell) = cells.get(hi)
    {
        row()
            .key(format!("{key}-tip"))
            .absolute(0.0, 0.0)
            .w_full()
            .justify_end()
            .inert()
            .child(tooltip(
                skin,
                ctx,
                &format!("{} — {} sessions", cell.date_label, cell.count),
            ))
    } else {
        row()
            .key(format!("{key}-tip"))
            .absolute(0.0, 0.0)
            .size(0.0, 0.0)
            .inert()
    };

    col()
        .key(format!("{key}-root"))
        .w_full()
        .gap(10.0)
        .child(tooltip_overlay)
        .child(grid_block)
        .child(footer)
}

// ============================================================================
// #31 DataTable & ActivityList
// ============================================================================

/// Sort direction for [`DataTable`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortDir {
    #[default]
    Asc,
    Desc,
}

impl SortDir {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }

    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Asc => "▲",
            Self::Desc => "▼",
        }
    }
}

/// Column alignment & metadata for [`data_table`].
#[derive(Clone, Copy, Debug)]
pub struct TableColumn<'a> {
    pub label: &'a str,
    pub numeric: bool,
    pub sortable: bool,
    pub width_fr: f32,
}

/// Pure helper computing toggled sort state.
pub fn toggle_sort(current: Option<(usize, SortDir)>, col: usize) -> Option<(usize, SortDir)> {
    match current {
        Some((c, dir)) if c == col => Some((c, dir.toggled())),
        _ => Some((col, SortDir::Asc)),
    }
}

/// Pure helper returning sorted row indices using `key_fn`.
pub fn sort_row_indices<T, K: Ord>(
    rows: &[T],
    dir: SortDir,
    mut key_fn: impl FnMut(&T) -> K,
) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..rows.len()).collect();
    indices.sort_by(|&a, &b| {
        let ord = key_fn(&rows[a]).cmp(&key_fn(&rows[b]));
        if dir == SortDir::Desc {
            ord.reverse()
        } else {
            ord
        }
    });
    indices
}

/// `#31 DataTable` — Bordered `Tier 2` sortable table with sticky header style, right-aligned
/// tabular numerals, `4dp` left accent bar on hover/selected rows, built-in `Pagination` footer,
/// and automatic **card-stack reflow** on `Compact` viewports.
#[allow(clippy::too_many_arguments)]
pub fn data_table<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    columns: &[TableColumn<'_>],
    rows: &[Vec<String>],
    total_items: usize,
    page: u32,
    total_pages: u32,
    sort: Option<(usize, SortDir)>,
    selected_row: Option<usize>,
    bp: Breakpoint,
    on_sort: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_select_row: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_page: impl Fn(&mut S, u32, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let row_h = ctx.density.table_row_height_dp(skin.dashboard());
    let _ = LineCap::Butt;

    let body = if columns.is_empty() || rows.is_empty() {
        el().key(format!("{key}-empty"))
            .w_full()
            .padding(sp.s5)
            .center()
            .child(
                text(if columns.is_empty() {
                    "No columns configured"
                } else {
                    "No records"
                })
                .font(t.mono_md.to_text_style())
                .color(c.text_muted),
            )
    } else if bp.is_compact() {
        // Mobile card-stack reflow: clean bordered key-value card per row.
        let mut stack = col().w_full().gap(sp.s3);
        for (ri, r) in rows.iter().enumerate() {
            let is_sel = selected_row == Some(ri);
            let cb = on_select_row.clone();
            let mut kv_list = col().w_full().fill(if is_sel {
                c.surface_subtle
            } else {
                c.surface_card
            });
            for (ci, col_def) in columns.iter().enumerate() {
                let val = r.get(ci).map(String::as_str).unwrap_or("");
                kv_list = kv_list.child(apply_inset_border_sides(
                    row()
                        .w_full()
                        .px(sp.s3)
                        .py(8.0)
                        .gap(sp.s2)
                        .justify_between()
                        .center_y()
                        .child(
                            text(t.label_sm.format_text(col_def.label))
                                .single_line()
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(
                            el().grow(1.0).min_w(0.0).justify_end().clip_x().child(
                                text(val)
                                    .single_line()
                                    .font(if col_def.numeric {
                                        t.mono_md.to_text_style()
                                    } else {
                                        t.body_md.to_text_style()
                                    })
                                    .color(c.text_primary),
                            ),
                        ),
                    [0.0, 0.0, b.hairline, 0.0],
                    c.border_subtle,
                    ctx.scale_factor,
                ));
            }
            if is_sel {
                kv_list = apply_inset_border_sides(
                    kv_list,
                    [0.0, 0.0, 0.0, 4.0],
                    c.accent_primary,
                    ctx.scale_factor,
                );
            }
            stack = stack.child(apply_focus_ring(
                apply_inset_border(kv_list, b.standard, c.border_strong, ctx.scale_factor)
                    .key(format!("{key}-card-{ri}"))
                    .role("row")
                    .focusable(true)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .hover(tonal_hover_surface(skin))
                    .on_press(move |s: &mut S, tx: &mut Tx| cb(s, ri, tx)),
                skin,
                ctx.scale_factor,
            ));
        }
        el().key(format!("{key}-cards")).w_full().padding(sp.s3).child(stack)
    } else {
        let mut header = row().w_full().h(40.0).fill(c.surface_subtle);
        for (ci, col_def) in columns.iter().enumerate() {
            let arrow = match sort {
                Some((sc, dir)) if sc == ci => format!(" {}", dir.glyph()),
                _ => String::new(),
            };
            let label = format!("{}{arrow}", t.label_sm.format_text(col_def.label));
            let mut cell = row()
                .grow(col_def.width_fr.max(0.5))
                .min_w(0.0)
                .h_full()
                .px(sp.s3)
                .clip_x()
                .center_y()
                .child(
                    text(label)
                        .single_line()
                        .font(t.label_sm.to_text_style())
                        .color(c.text_primary),
                );
            if col_def.numeric {
                cell = cell.justify_end();
            }
            if col_def.sortable {
                let cb = on_sort.clone();
                let key_cb = on_sort.clone();
                cell = apply_inset_focus_ring(
                    cell.key(format!("{key}-col-{ci}"))
                        .role("button")
                        .label(col_def.label)
                        .focusable(true)
                        .cursor(Cursor::Pointer)
                        .hover(tonal_hover_surface(skin))
                        .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                            if matches!(&ev.key, Key::Enter)
                                || matches!(&ev.key, Key::Text(k) if k == " ")
                            {
                                key_cb(s, ci, tx);
                                true
                            } else {
                                false
                            }
                        })
                        .on_press(move |s: &mut S, tx: &mut Tx| cb(s, ci, tx)),
                    skin,
                    ctx.scale_factor,
                );
            }
            header = header.child(cell);
        }
        header = apply_inset_border_sides(
            header,
            [0.0, 0.0, b.strong, 0.0],
            c.border_strong,
            ctx.scale_factor,
        );

        // Paginated table rows size naturally without a nested `.scroll()` inside an unbounded
        // flex parent (preventing `0pt` collapse on Medium/Compact stacked breakpoints).
        let mut list = col().w_full();
        for (ri, r) in rows.iter().enumerate() {
            let is_sel = selected_row == Some(ri);
            let cb = on_select_row.clone();
            let mut r_el = row()
                .key(format!("{key}-row-{ri}"))
                .role("row")
                .focusable(true)
                .press_on_return()
                .w_full()
                .min_h(row_h)
                .center_y()
                .cursor(Cursor::Pointer)
                .fill(if is_sel {
                    c.surface_subtle
                } else {
                    c.surface_card
                })
                .hover(tonal_hover_surface(skin))
                .on_press(move |s: &mut S, tx: &mut Tx| cb(s, ri, tx));
            for (ci, col_def) in columns.iter().enumerate() {
                let val = r.get(ci).map(String::as_str).unwrap_or("");
                let mut cell = row()
                    .grow(col_def.width_fr.max(0.5))
                    .min_w(0.0)
                    .px(sp.s3)
                    .clip_x()
                    .center_y()
                    .child(
                        text(val)
                            .single_line()
                            .font(if col_def.numeric {
                                t.mono_md.to_text_style()
                            } else {
                                t.body_md.to_text_style()
                            })
                            .color(c.text_primary),
                    );
                if col_def.numeric {
                    cell = cell.justify_end();
                }
                r_el = r_el.child(cell);
            }
            // Offset past the 2.5dp outer border so the full 4dp left selection accent remains
            // clearly visible without colliding with or hiding behind the outer frame.
            let left_w = if is_sel { 6.5 } else { 0.0 };
            r_el = apply_inset_border_sides(
                r_el,
                [0.0, 0.0, b.thin, left_w],
                if is_sel {
                    c.accent_primary
                } else {
                    c.border_subtle
                },
                ctx.scale_factor,
            );
            list = list.child(apply_inset_focus_ring(r_el, skin, ctx.scale_factor));
        }
        col().key(format!("{key}-grid")).w_full().child(header).child(list)
    };

    let showing_start = if total_items == 0 || rows.is_empty() {
        0
    } else {
        (page.saturating_sub(1) as usize) * rows.len().max(1) + 1
    };
    let showing_end = if showing_start == 0 {
        0
    } else {
        showing_start
            .saturating_add(rows.len())
            .saturating_sub(1)
            .min(total_items)
    };
    let pager_key = format!("{key}-pager");

    let footer = apply_inset_border_sides(
        row()
            .w_full()
            .px(sp.s4)
            .pt(12.0)
            .pb(6.0)
            .justify_between()
            .center_y()
            .flex_wrap()
            .gap(8.0)
            .fill(c.surface_subtle)
            .child(
                text(format!("Showing {showing_start}–{showing_end} of {total_items}"))
                    .font(t.mono_md.to_text_style())
                    .color(c.text_muted),
            )
            .child(pagination(
                skin,
                ctx,
                PaginationConfig::new(&pager_key, page, total_pages, bp)
                    .mode(if bp.is_compact() {
                        PaginationMode::Compact
                    } else {
                        PaginationMode::Default
                    }),
                on_page,
            )),
        [b.standard, 0.0, 0.0, 0.0],
        c.border_strong,
        ctx.scale_factor,
    );

    // Match Recent Events / Bento card elevation (`Tier 2`) with an overlay border frame painted
    // ABOVE header/row/footer fills so all 4 outer borders stay razor-sharp with zero gaps.
    let outer_frame = apply_inset_border(
        el().absolute(0.0, 0.0).w_full().h_full().inert(),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    let panel = col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .justify_between()
        .fill(c.surface_card)
        .child(body)
        .child(footer)
        .child(outer_frame);
    let elevated = elevated_surface(
        skin,
        ElevationTier::Tier2,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
        panel,
    );
    // Keep outer wrapper locked to exact grid-cell bounds so right/bottom 4dp shadows match
    // sibling `card()` panels identically at every DPI scale.
    elevated.w_full().h_full()
}

/// Entry descriptor for [`activity_list`].
#[derive(Clone, Copy, Debug)]
pub struct ActivityItem<'a> {
    pub icon: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub trailing: &'a str,
    pub tone: Option<BadgeTone>,
}

/// `#31 ActivityList` — Compact scannable dashboard feed with bordered icon squares, title +
/// context subtitle, and trailing tabular timestamp or `Badge`.
pub fn activity_list(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    items: &[ActivityItem<'_>],
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    if items.is_empty() {
        return col()
            .key(format!("{key}-empty"))
            .w_full()
            .padding(sp.s4)
            .center()
            .child(
                text("No recent activity")
                    .font(t.mono_md.to_text_style())
                    .color(c.text_muted),
            );
    }
    let mut list = col().w_full();

    for (idx, item) in items.iter().enumerate() {
        let icon_box = apply_inset_border(
            el().size(28.0, 28.0)
                .center()
                .fill(c.surface_subtle)
                .child(
                    text(item.icon)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(c.text_primary),
                ),
            b.standard,
            c.border_strong,
            ctx.scale_factor,
        );
        let trailing = if let Some(tone) = item.tone {
            badge(skin, ctx, item.trailing, tone)
        } else {
            text(item.trailing)
                .single_line()
                .font(t.mono_md.to_text_style())
                .color(c.text_muted)
        };
        let mut r = row()
            .key(format!("{key}-act-{idx}"))
            .w_full()
            .py(12.0)
            .px(sp.s3)
            .gap(12.0)
            .center_y()
            .fill(c.surface_card)
            .child(icon_box)
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .clip_x()
                    .child(
                        text(item.title)
                            .single_line()
                            .font(t.label_md.to_text_style())
                            .color(c.text_primary),
                    )
                    .child(
                        text(item.subtitle)
                            .wrap()
                            .font(t.body_sm.to_text_style())
                            .color(c.text_muted),
                    ),
            )
            .child(trailing);
        r = apply_inset_border_sides(
            r,
            [0.0, 0.0, b.thin, 0.0],
            c.border_subtle,
            ctx.scale_factor,
        );
        list = list.child(r);
    }

    list
}
