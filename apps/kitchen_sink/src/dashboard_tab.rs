//! Tab 0 — Dashboard Showcase obeying the 80/15/5 Neo-Brutalist visual restraint rule.

use std::sync::LazyLock;

use neo_brutalism_rune::{
    ActivityItem, BadgeTone, BarDatum, BarOrientation, BarStyle, BentoSpan, Breakpoint,
    CalendarDate, CardConfig, HeatmapCell, ProgressSegment, Skin, SortDir, StatCardConfig,
    StatCardVariant, TableColumn, ThemeContext, activity_heatmap, activity_list, bar_chart,
    bento_grid, card, data_table, progress_bar_segmented, progress_bar_solid, sort_row_indices,
    sparkline, stacked_progress_bar, stat_card, tabs, toggle_sort,
};
use rune::{El, col, row, text};

use crate::state::State;

struct ProjectRow {
    name: &'static str,
    category: &'static str,
    throughput: u32,
    latency_ms: u32,
    status: &'static str,
}

const ROWS: &[ProjectRow] = &[
    ProjectRow { name: "Frame Scheduler", category: "Core", throughput: 14820, latency_ms: 8, status: "LIVE" },
    ProjectRow { name: "WGSL DotGrid Pass", category: "GPU", throughput: 12410, latency_ms: 4, status: "LIVE" },
    ProjectRow { name: "Glyph Atlas Packer", category: "Text", throughput: 10940, latency_ms: 11, status: "LIVE" },
    ProjectRow { name: "Bento Grid Solver", category: "Layout", throughput: 9850, latency_ms: 6, status: "OK" },
    ProjectRow { name: "Hatch Shader Batch", category: "GPU", throughput: 8740, latency_ms: 5, status: "OK" },
    ProjectRow { name: "A11y Tree Emitter", category: "Platform", throughput: 7630, latency_ms: 14, status: "WARN" },
    ProjectRow { name: "Input Hit-Test Map", category: "Core", throughput: 11200, latency_ms: 3, status: "LIVE" },
    ProjectRow { name: "Token Build Codegen", category: "Tooling", throughput: 6180, latency_ms: 19, status: "OK" },
];

const TABLE_COLS: &[TableColumn<'static>] = &[
    TableColumn { label: "Subsystem", numeric: false, sortable: true, width_fr: 2.0 },
    TableColumn { label: "Layer", numeric: false, sortable: true, width_fr: 1.0 },
    TableColumn { label: "Ops / s", numeric: true, sortable: true, width_fr: 1.0 },
    TableColumn { label: "P99 ms", numeric: true, sortable: true, width_fr: 0.9 },
    TableColumn { label: "State", numeric: false, sortable: false, width_fr: 0.9 },
];

fn bars_for_period(period: usize) -> Vec<BarDatum<'static>> {
    match period {
        0 => vec![
            BarDatum { label: "Mon", value: 42.0, style: BarStyle::Standard },
            BarDatum { label: "Tue", value: 68.0, style: BarStyle::Standard },
            BarDatum { label: "Wed", value: 54.0, style: BarStyle::SecondaryCrossHatch },
            BarDatum { label: "Thu", value: 94.0, style: BarStyle::Highlight },
            BarDatum { label: "Fri", value: 78.0, style: BarStyle::Standard },
            BarDatum { label: "Sat", value: 48.0, style: BarStyle::Standard },
            BarDatum { label: "Sun", value: 86.0, style: BarStyle::Projected },
        ],
        1 => vec![
            BarDatum { label: "W1", value: 60.0, style: BarStyle::Standard },
            BarDatum { label: "W2", value: 74.0, style: BarStyle::SecondaryCrossHatch },
            BarDatum { label: "W3", value: 89.0, style: BarStyle::Highlight },
            BarDatum { label: "W4", value: 82.0, style: BarStyle::Standard },
            BarDatum { label: "Goal", value: 98.0, style: BarStyle::Projected },
        ],
        _ => vec![
            BarDatum { label: "Q1", value: 55.0, style: BarStyle::Standard },
            BarDatum { label: "Q2", value: 72.0, style: BarStyle::SecondaryCrossHatch },
            BarDatum { label: "Q3", value: 95.0, style: BarStyle::Highlight },
            BarDatum { label: "Q4", value: 88.0, style: BarStyle::Projected },
        ],
    }
}

fn build_heatmap_cells() -> Vec<HeatmapCell<'static>> {
    // 16 weeks * 7 days = 112 deterministic cells with real sequential ISO date labels.
    static DATE_LABELS: LazyLock<Vec<String>> = LazyLock::new(|| {
        let start = CalendarDate::new(2026, 9, 5);
        (0..112_i32)
            .map(|i| start.add_days(i).format_iso())
            .collect()
    });
    let mut cells = Vec::with_capacity(112);
    for i in 0..112usize {
        let wave = (i * 7 + (i / 5) * 3) % 11;
        let level = match wave {
            0 | 1 => 0,
            2 | 3 => 1,
            4 | 5 | 6 => 2,
            7 | 8 => 3,
            _ => 4,
        };
        let count = if level == 0 { 0 } else { (level as u32) * 2 + (i % 3) as u32 };
        cells.push(HeatmapCell {
            date_label: DATE_LABELS[i].as_str(),
            count,
            level,
        });
    }
    cells
}

pub fn view(s: &State, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let d = skin.dashboard();
    let sp = skin.spacing();

    // Row 1 — KPI Strip (strictly 1 AccentHero + 3 Neutral cards)
    let kpi_row = bento_grid(
        skin,
        bp,
        vec![
            (
                BentoSpan::Quarter,
                stat_card(
                    skin,
                    ctx,
                    StatCardConfig::new("active sessions", "14,820")
                        .icon("[]")
                        .variant(StatCardVariant::AccentHero)
                        .delta("+18.4%", BadgeTone::Positive)
                        .comparison("vs last 30d"),
                    None,
                ),
            ),
            (
                BentoSpan::Quarter,
                stat_card(
                    skin,
                    ctx,
                    StatCardConfig::new("avg frame time", "8.2")
                        .unit("ms")
                        .icon("<>")
                        .delta("-4.2%", BadgeTone::Negative)
                        .comparison("p95"),
                    Some(sparkline(
                        skin,
                        ctx,
                        &[11.4, 10.2, 9.8, 10.5, 9.1, 8.6, 8.9, 8.2],
                        180.0,
                        32.0,
                    )),
                ),
            ),
            (
                BentoSpan::Quarter,
                stat_card(
                    skin,
                    ctx,
                    StatCardConfig::new("sprint goals", "9 / 12")
                        .icon("##")
                        .comparison("3 remaining"),
                    Some(progress_bar_segmented(skin, ctx, 9, 12, Some(9), 18.0)),
                ),
            ),
            (
                BentoSpan::Quarter,
                stat_card(
                    skin,
                    ctx,
                    StatCardConfig::new("budget remaining", "74%")
                        .icon("==")
                        .delta("healthy", BadgeTone::Positive),
                    Some(progress_bar_solid(
                        skin,
                        ctx,
                        None,
                        Some("74%"),
                        0.74,
                        d.progress_height_md,
                        c.accent_secondary,
                        true,
                    )),
                ),
            ),
        ],
    );

    // Row 2 — Primary Insight Band (8 + 4 cols on Expanded)
    let chart_data = bars_for_period(s.chart_period);
    let chart_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s4)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .flex_wrap()
                    .gap(8.0)
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(t.label_sm.format_text("throughput & forecast"))
                                    .font(t.label_sm.to_text_style())
                                    .color(c.text_muted),
                            )
                            .child(
                                text("Pipeline Activity")
                                    .font(t.heading_2.to_text_style())
                                    .color(c.text_primary),
                            ),
                    )
                    .child(tabs(
                        skin,
                        ctx,
                        "dash-period-tabs",
                        &["7D", "30D", "1Y"],
                        s.chart_period,
                        |st: &mut State, idx, _| {
                            st.chart_period = idx;
                            st.hovered_bar = None;
                        },
                    )),
            )
            .child(bar_chart(
                skin,
                ctx,
                "dash-bars",
                &chart_data,
                190.0,
                BarOrientation::Vertical,
                s.hovered_bar,
                |st: &mut State, idx, _| st.hovered_bar = idx,
            )),
    );

    let breakdown_segs = [
        ProgressSegment { label: "GPU Pass", value: 44.0, color: c.viz_series_1 },
        ProgressSegment { label: "Layout", value: 24.0, color: c.viz_series_2 },
        ProgressSegment { label: "Text", value: 18.0, color: c.viz_series_3 },
        ProgressSegment { label: "Input", value: 9.0, color: c.viz_series_4 },
        ProgressSegment { label: "Other", value: 5.0, color: c.viz_series_5 },
    ];
    let breakdown_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s4)
            .child(
                col()
                    .gap(2.0)
                    .child(
                        text(t.label_sm.format_text("frame budget split"))
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(
                        text("Workload Mix")
                            .font(t.heading_2.to_text_style())
                            .color(c.text_primary),
                    ),
            )
            .child(stacked_progress_bar(skin, ctx, &breakdown_segs, true))
            .child(
                col()
                    .gap(6.0)
                    .child(
                        text("Peak Frame")
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(
                        text("120 Hz Lock · 0 Dropped")
                            .font(t.mono_md.to_text_style())
                            .color(c.text_primary),
                    ),
            ),
    );

    let insight_row = bento_grid(
        skin,
        bp,
        vec![
            (BentoSpan::TwoThirds, chart_card),
            (BentoSpan::Third, breakdown_card),
        ],
    );

    // Row 3 — ActivityHeatmap (12 cols full width)
    let heat_cells = build_heatmap_cells();
    let heatmap_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                text("Consistency Matrix (16 Weeks)")
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(activity_heatmap(
                skin,
                ctx,
                "dash-heatmap",
                &heat_cells,
                &["Sep", "Oct", "Nov", "Dec"],
                s.hovered_heatmap,
                bp,
                |st: &mut State, idx, _| st.hovered_heatmap = idx,
            )),
    );
    let heatmap_row = bento_grid(skin, bp, vec![(BentoSpan::Full, heatmap_card)]);

    // Row 4 — Sortable DataTable (7 cols) + ActivityList (5 cols)
    let (sort_col, sort_dir) = s.table_sort.unwrap_or((2, SortDir::Desc));
    let sorted_indices = match sort_col {
        0 => sort_row_indices(ROWS, sort_dir, |r| r.name),
        1 => sort_row_indices(ROWS, sort_dir, |r| r.category),
        3 => sort_row_indices(ROWS, sort_dir, |r| r.latency_ms),
        _ => sort_row_indices(ROWS, sort_dir, |r| r.throughput),
    };
    let page_size = 4usize;
    let total_pages = ROWS.len().div_ceil(page_size) as u32;
    let page = s.table_page.clamp(1, total_pages);
    let start = (page as usize - 1) * page_size;
    let page_rows: Vec<Vec<String>> = sorted_indices
        .into_iter()
        .skip(start)
        .take(page_size)
        .map(|i| {
            let r = &ROWS[i];
            vec![
                r.name.to_owned(),
                r.category.to_owned(),
                format!("{}", r.throughput),
                format!("{}", r.latency_ms),
                r.status.to_owned(),
            ]
        })
        .collect();

    let table_el = data_table(
        skin,
        ctx,
        "dash-table",
        TABLE_COLS,
        &page_rows,
        ROWS.len(),
        page,
        total_pages,
        s.table_sort,
        s.table_selected,
        bp,
        |st: &mut State, col_i, _| {
            st.table_sort = toggle_sort(st.table_sort, col_i);
        },
        |st: &mut State, ri, _| st.table_selected = Some(ri),
        |st: &mut State, p, _| {
            st.table_page = p;
            st.table_selected = None;
        },
    );

    let feed_items = [
        ActivityItem {
            icon: "GPU",
            title: "DotGrid Shader Compiled",
            subtitle: "WGSL fragment pipeline cached",
            trailing: "LIVE",
            tone: Some(BadgeTone::Positive),
        },
        ActivityItem {
            icon: "FNT",
            title: "Font Triad Registered",
            subtitle: "Space Grotesk · Public Sans · JetBrains Mono",
            trailing: "2m ago",
            tone: None,
        },
        ActivityItem {
            icon: "BGT",
            title: "BentoGrid Layout Pass",
            subtitle: "12 → 6 → 1 columns verified",
            trailing: "14m ago",
            tone: None,
        },
        ActivityItem {
            icon: "A11",
            title: "Touch Hitbox Warning",
            subtitle: "Check Compact mode >= 48dp targets",
            trailing: "CHECK",
            tone: Some(BadgeTone::Warning),
        },
    ];
    let feed_card = card(
        skin,
        ctx,
        CardConfig::dashboard(skin),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                text("Recent Events")
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(activity_list(skin, ctx, "dash-feed", &feed_items)),
    );

    let bottom_row = bento_grid(
        skin,
        bp,
        vec![
            (
                BentoSpan::Custom {
                    expanded: 7,
                    medium: 6,
                    compact: 1,
                },
                table_el,
            ),
            (
                BentoSpan::Custom {
                    expanded: 5,
                    medium: 6,
                    compact: 1,
                },
                feed_card,
            ),
        ],
    );

    col()
        .w_full()
        .gap(d.section_gap)
        .child(kpi_row)
        .child(insight_row)
        .child(heatmap_row)
        .child(bottom_row)
}
