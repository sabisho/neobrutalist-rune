//! Responsive layout containers: [`bento_grid`], [`adaptive_grid`], and [`responsive_stack`].
//!
//! Powered by Rune's native CSS Grid (`El::grid_columns` + `El::grid_place`) so row heights match
//! cleanly across asymmetric spans with zero manual flex-basis drift.
//!
//! Outer viewport/overlay containers (`app_shell_full`, `modal`, `bottom_sheet`) own paint-bleed
//! shadow gutters; `bento_grid` and `adaptive_grid` do **not** append extra right/bottom padding
//! so rows align flush with sibling standalone `card()` panels and nested grids.

use rune::{El, GridTrack, col, el, row};

use crate::responsive::Breakpoint;
use crate::skin::Skin;

/// Asymmetric column span presets for [`bento_grid`] (12-col Expanded / 6-col Medium / 1-col Compact).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BentoSpan {
    /// `3` on Expanded (4-up KPI row), `3` on Medium (2×2), `1` on Compact.
    Quarter,
    /// `4` on Expanded (3-up), `3` on Medium (2-up), `1` on Compact.
    Third,
    /// `6` on Expanded (2-up), `6` on Medium (full width), `1` on Compact.
    Half,
    /// `8` on Expanded (primary chart panel), `6` on Medium (full width), `1` on Compact.
    TwoThirds,
    /// `12` on Expanded, `6` on Medium, `1` on Compact.
    Full,
    /// Explicit `(expanded, medium, compact)` column span tuple.
    Custom {
        expanded: u8,
        medium: u8,
        compact: u8,
    },
}

impl BentoSpan {
    /// Resolves the clamped column span for `bp` within `max_cols`.
    #[inline]
    pub fn cols_for(self, bp: Breakpoint, max_cols: usize) -> usize {
        let raw = match self {
            Self::Quarter => match bp {
                Breakpoint::Expanded => 3,
                Breakpoint::Medium => 3,
                Breakpoint::Compact => 1,
            },
            Self::Third => match bp {
                Breakpoint::Expanded => 4,
                Breakpoint::Medium => 3,
                Breakpoint::Compact => 1,
            },
            Self::Half => match bp {
                Breakpoint::Expanded => 6,
                Breakpoint::Medium => 6,
                Breakpoint::Compact => 1,
            },
            Self::TwoThirds => match bp {
                Breakpoint::Expanded => 8,
                Breakpoint::Medium => 6,
                Breakpoint::Compact => 1,
            },
            Self::Full => max_cols,
            Self::Custom {
                expanded,
                medium,
                compact,
            } => match bp {
                Breakpoint::Expanded => usize::from(expanded),
                Breakpoint::Medium => usize::from(medium),
                Breakpoint::Compact => usize::from(compact),
            },
        };
        raw.clamp(1, max_cols.max(1))
    }
}

/// Zero-based CSS Grid cell placement produced by [`pack_bento_items`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BentoPlacement {
    pub col: usize,
    pub cols: usize,
    pub row: usize,
    pub rows: usize,
}

/// Returns `(columns, gap_dp)` for a [`BentoGrid`] at `bp`.
pub fn bento_metrics(bp: Breakpoint, skin: &dyn Skin) -> (usize, f32) {
    let d = skin.dashboard();
    match bp {
        Breakpoint::Expanded => (d.bento_columns_expanded.max(1.0) as usize, d.bento_gap),
        Breakpoint::Medium => (d.bento_columns_medium.max(1.0) as usize, d.bento_gap),
        Breakpoint::Compact => (
            d.bento_columns_compact.max(1.0) as usize,
            skin.spacing().s3,
        ),
    }
}

/// Deterministically packs `spans` left-to-right across the grid columns for `bp`, wrapping to
/// the next row whenever an item would overflow the current row.
pub fn pack_bento_items(
    spans: &[BentoSpan],
    bp: Breakpoint,
    skin: &dyn Skin,
) -> (usize, Vec<BentoPlacement>) {
    let (max_cols, _) = bento_metrics(bp, skin);
    let mut placements = Vec::with_capacity(spans.len());
    let mut col_cursor = 0usize;
    let mut row_cursor = 0usize;

    for &span in spans {
        let width = span.cols_for(bp, max_cols);
        if col_cursor > 0 && col_cursor + width > max_cols {
            row_cursor += 1;
            col_cursor = 0;
        }
        placements.push(BentoPlacement {
            col: col_cursor,
            cols: width,
            row: row_cursor,
            rows: 1,
        });
        col_cursor += width;
        if col_cursor >= max_cols {
            row_cursor += 1;
            col_cursor = 0;
        }
    }

    // Expand lone trailing `BentoSpan::Third` items (e.g., after `TwoThirds` on 6-col Medium)
    // to full row width so no dead half-screen orphan hole appears.
    if max_cols > 1 {
        let total_rows = placements.iter().map(|p| p.row + 1).max().unwrap_or(0);
        for r in 0..total_rows {
            let indices: Vec<usize> = placements
                .iter()
                .enumerate()
                .filter_map(|(i, p)| (p.row == r).then_some(i))
                .collect();
            if indices.len() == 1 {
                let idx = indices[0];
                if spans[idx] == BentoSpan::Third && placements[idx].cols < max_cols {
                    placements[idx].col = 0;
                    placements[idx].cols = max_cols;
                }
            }
        }
    }

    (max_cols, placements)
}

/// Asymmetric dashboard layout container collapsing cleanly `12 → 6 → 1` columns with matching
/// row heights. Relies on outer container shadow gutters (e.g. `app_shell_full`) so sibling
/// standalone `card()` panels and nested grids share pixel-identical right edges.
pub fn bento_grid(skin: &dyn Skin, bp: Breakpoint, items: Vec<(BentoSpan, El)>) -> El {
    let spans: Vec<BentoSpan> = items.iter().map(|(s, _)| *s).collect();
    let (max_cols, gap) = bento_metrics(bp, skin);
    let (_, placements) = pack_bento_items(&spans, bp, skin);
    let tracks = vec![GridTrack::fr(1.0); max_cols];

    let mut grid = el()
        .w_full()
        .grid_columns(&tracks)
        .gaps(gap, gap)
        .items_stretch();

    for ((_, child), p) in items.into_iter().zip(placements) {
        grid = grid.child(child.min_w(0.0).grid_place(p.col, p.cols, p.row, p.rows));
    }

    grid
}

/// Computes the uniform column count for [`adaptive_grid`] given container width, minimum item
/// width, and gap (`>= 1`).
#[inline]
pub fn adaptive_grid_columns(container_width_dp: f32, min_item_width_dp: f32, gap_dp: f32) -> usize {
    if !container_width_dp.is_finite()
        || !min_item_width_dp.is_finite()
        || container_width_dp <= 0.0
        || min_item_width_dp <= 0.0
    {
        return 1;
    }
    let g = if gap_dp.is_finite() && gap_dp > 0.0 {
        gap_dp
    } else {
        0.0
    };
    let count = ((container_width_dp + g) / (min_item_width_dp + g)).floor();
    (count as usize).max(1)
}

/// Auto-reflowing uniform grid relying on outer container shadow gutters so right edges align
/// cleanly with sibling `card()` panels and `bento_grid` rows.
pub fn adaptive_grid(
    _skin: &dyn Skin,
    container_width_dp: f32,
    min_item_width_dp: f32,
    gap_dp: f32,
    items: Vec<El>,
) -> El {
    let cols = adaptive_grid_columns(container_width_dp, min_item_width_dp, gap_dp);
    let tracks = vec![GridTrack::fr(1.0); cols];

    let mut grid = el()
        .w_full()
        .grid_columns(&tracks)
        .gaps(gap_dp, gap_dp)
        .items_stretch();

    for item in items {
        grid = grid.child(item.min_w(0.0));
    }

    grid
}

/// Breakpoint-aware stack switching from horizontal (`Expanded` / `Medium`) to vertical
/// (`Compact`) automatically.
pub fn responsive_stack(bp: Breakpoint, gap_dp: f32, items: Vec<El>) -> El {
    let mut container = if bp.is_compact() {
        col().w_full().gap(gap_dp)
    } else {
        row().w_full().gap(gap_dp).items_stretch()
    };
    for item in items {
        container = container.child(item);
    }
    container
}
