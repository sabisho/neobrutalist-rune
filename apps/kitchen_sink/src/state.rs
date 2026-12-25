use neo_brutalism_rune::{
    Breakpoint, BreakpointState, CalendarDate, CalendarViewMode, CheckState, CommandItem,
    DatePickerSelection, Density, InputMode, NavChoreography, SIDEBAR_WIDTH_DP, SafeAreaInsets,
    ScrollState, SortDir, ThemeContext, ThemeMode, is_alt_shortcut, is_command_palette_shortcut,
    resolve_breakpoint_hysteresis, schedule_animation_frame,
};
use rune::{Key, KeyEvent, TextEdit, Tx};

pub const COMMANDS: &[CommandItem<'static>] = &[
    CommandItem {
        id: "nav-dashboard",
        label: "Go to Dashboard Showcase",
        shortcut: &["Alt", "1"],
    },
    CommandItem {
        id: "nav-controls",
        label: "Go to Controls & Inputs",
        shortcut: &["Alt", "2"],
    },
    CommandItem {
        id: "nav-display",
        label: "Go to Overlays & Display",
        shortcut: &["Alt", "3"],
    },
    CommandItem {
        id: "nav-dates",
        label: "Go to DatePicker & Pagination",
        shortcut: &["Alt", "4"],
    },
    CommandItem {
        id: "toggle-theme",
        label: "Toggle Light / Dark Theme",
        shortcut: &["Alt", "T"],
    },
    CommandItem {
        id: "toggle-density",
        label: "Toggle Comfortable / Compact Density",
        shortcut: &["Alt", "D"],
    },
    CommandItem {
        id: "toggle-motion",
        label: "Toggle Reduced Motion",
        shortcut: &["Alt", "M"],
    },
    CommandItem {
        id: "toggle-mobile",
        label: "Toggle Simulated Mobile Viewport",
        shortcut: &["Alt", "V"],
    },
];

pub struct State {
    // Global environment overrides
    pub mode_override: Option<ThemeMode>,
    pub density: Density,
    pub reduced_motion_override: Option<bool>,
    pub mobile_sim: bool,

    // AppShell navigation & choreography
    pub active_tab: usize,
    pub sidebar_collapsed: bool,
    pub sidebar_width_dp: f32,
    pub bp_state: BreakpointState,
    pub choreography: NavChoreography,
    pub scroll_state: ScrollState,
    pub last_poll_secs: Option<f64>,

    // Dashboard state
    pub chart_period: usize,
    pub hovered_bar: Option<usize>,
    pub hovered_heatmap: Option<usize>,
    pub table_sort: Option<(usize, SortDir)>,
    pub table_page: u32,
    pub table_selected: Option<usize>,

    // Controls & Inputs gallery
    pub btn_loading: bool,
    pub action_count: u32,
    pub input_name: TextEdit,
    pub input_error: TextEdit,
    pub input_notes: TextEdit,
    pub switch_on: bool,
    pub check_primary: CheckState,
    pub check_indet: CheckState,
    pub radio_choice: usize,
    pub slider_value: f32,
    pub dropdown_open: bool,
    pub dropdown_selected: usize,
    pub dropdown_highlighted: usize,

    // Overlays & Display gallery
    pub modal_open: bool,
    pub sheet_open: bool,
    pub palette_open: bool,
    pub palette_query: TextEdit,
    pub palette_active_idx: usize,
    pub toast_visible: bool,
    pub gallery_tab: usize,
    pub accordion_open: [bool; 2],

    // DatePicker & Pagination gallery
    pub dp_single_sel: DatePickerSelection,
    pub dp_single_open: bool,
    pub dp_single_ym: (i32, u8),
    pub dp_single_mode: CalendarViewMode,
    pub dp_range_sel: DatePickerSelection,
    pub dp_range_open: bool,
    pub dp_range_ym: (i32, u8),
    pub dp_range_mode: CalendarViewMode,
    pub pager_default: u32,
    pub pager_simple: u32,
    pub pager_compact: u32,
}

impl Default for State {
    fn default() -> Self {
        let initial_bp = Breakpoint::Expanded;
        Self {
            mode_override: Some(ThemeMode::Light),
            density: Density::Comfortable,
            reduced_motion_override: None,
            mobile_sim: false,

            active_tab: 0,
            sidebar_collapsed: false,
            sidebar_width_dp: SIDEBAR_WIDTH_DP,
            bp_state: BreakpointState::from_breakpoint(initial_bp),
            choreography: NavChoreography::new(initial_bp),
            scroll_state: ScrollState::default(),
            last_poll_secs: None,

            chart_period: 0,
            hovered_bar: None,
            hovered_heatmap: None,
            table_sort: Some((2, SortDir::Desc)),
            table_page: 1,
            table_selected: Some(0),

            btn_loading: false,
            action_count: 0,
            input_name: TextEdit::new("RuneKit Studio"),
            input_error: TextEdit::new("bad@@domain"),
            input_notes: TextEdit::new("Zero blur. Zero gradients.\nPure hard-edge GPU chrome."),
            switch_on: true,
            check_primary: CheckState::Checked,
            check_indet: CheckState::Indeterminate,
            radio_choice: 0,
            slider_value: 0.68,
            dropdown_open: false,
            dropdown_selected: 1,
            dropdown_highlighted: 1,

            modal_open: false,
            sheet_open: false,
            palette_open: false,
            palette_query: TextEdit::new(""),
            palette_active_idx: 0,
            toast_visible: false,
            gallery_tab: 0,
            accordion_open: [true, false],

            dp_single_sel: DatePickerSelection::Single(CalendarDate::new(2026, 12, 24)),
            dp_single_open: false,
            dp_single_ym: (2026, 12),
            dp_single_mode: CalendarViewMode::Days,
            dp_range_sel: DatePickerSelection::Range {
                start: CalendarDate::new(2026, 12, 10),
                end: Some(CalendarDate::new(2026, 12, 18)),
            },
            dp_range_open: false,
            dp_range_ym: (2026, 12),
            dp_range_mode: CalendarViewMode::Days,
            pager_default: 3,
            pager_simple: 2,
            pager_compact: 4,
        }
    }
}

pub fn effective_ctx(s: &State, mut ctx: ThemeContext) -> ThemeContext {
    if s.mobile_sim {
        ctx.input_mode = InputMode::Touch;
        ctx.hover_none = true;
        ctx.touch_controls = true;
        ctx.safe_area = SafeAreaInsets {
            top: 44.0,
            right: 0.0,
            bottom: 34.0,
            left: 0.0,
        };
    }
    ctx
}

pub fn effective_bp(s: &State, ctx: ThemeContext) -> (Breakpoint, f32) {
    let eff_w = if s.mobile_sim {
        390.0
    } else {
        ctx.viewport_size.0
    };
    let bp = resolve_breakpoint_hysteresis(s.bp_state.current(), eff_w);
    (bp, eff_w)
}

pub fn sync_breakpoint(s: &mut State, width_dp: f32, reduced_motion: bool) {
    let eff_w = if s.mobile_sim { 390.0 } else { width_dp };
    let prev = s.bp_state.current();
    s.bp_state.update(eff_w);
    let next = s.bp_state.current();
    if next != prev || s.choreography.target != next.nav_surface() {
        s.choreography.set_breakpoint(next, reduced_motion);
    }
}

pub fn run_command(s: &mut State, idx: usize) {
    s.palette_open = false;
    s.palette_active_idx = 0;
    match idx {
        0 => s.active_tab = 0,
        1 => s.active_tab = 1,
        2 => s.active_tab = 2,
        3 => s.active_tab = 3,
        4 => s.mode_override = Some(s.mode_override.unwrap_or(ThemeMode::Light).toggled()),
        5 => s.density = s.density.toggled(),
        6 => s.reduced_motion_override = Some(!s.reduced_motion_override.unwrap_or(false)),
        7 => {
            s.mobile_sim = !s.mobile_sim;
            let reduced = s.reduced_motion_override.unwrap_or(false);
            sync_breakpoint(s, 1280.0, reduced);
        }
        _ => {}
    }
}

/// Resolves global `Alt+<key>` shortcut chords matching [`COMMANDS`] badges.
fn match_command_shortcut(ev: &KeyEvent, key_base: Option<char>) -> Option<usize> {
    const BINDINGS: &[(usize, char)] = &[
        (0, '1'),
        (1, '2'),
        (2, '3'),
        (3, '4'),
        (4, 't'),
        (5, 'd'),
        (6, 'm'),
        (7, 'v'),
    ];
    BINDINGS
        .iter()
        .find_map(|&(idx, ch)| is_alt_shortcut(ev, key_base, ch).then_some(idx))
}

/// Window-global capture-phase shortcut handler so `Ctrl+K` / `Cmd+K` and every `Alt+<key>`
/// command chord advertised inside `CommandPalette` work whether the palette is open or closed.
pub fn on_key_capture(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if is_command_palette_shortcut(ev) {
        s.palette_open = !s.palette_open;
        s.palette_active_idx = 0;
        return true;
    }
    if let Some(cmd_idx) = match_command_shortcut(ev, tx.key_base()) {
        run_command(s, cmd_idx);
        return true;
    }
    false
}

pub fn on_key(s: &mut State, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if is_command_palette_shortcut(ev) {
        s.palette_open = !s.palette_open;
        if s.palette_open {
            s.palette_active_idx = 0;
        }
        return true;
    }
    if matches!(ev.key, Key::Escape) {
        if s.palette_open {
            s.palette_open = false;
            return true;
        }
        if s.modal_open {
            s.modal_open = false;
            return true;
        }
        if s.sheet_open {
            s.sheet_open = false;
            return true;
        }
        if s.dp_single_open {
            s.dp_single_open = false;
            return true;
        }
        if s.dp_range_open {
            s.dp_range_open = false;
            return true;
        }
        if s.dropdown_open {
            s.dropdown_open = false;
            return true;
        }
    }
    false
}

pub fn poll(s: &mut State, now_secs: f64, tx: &mut Tx) -> bool {
    let dt_ms = match s.last_poll_secs {
        Some(prev) => ((now_secs - prev).max(0.0) * 1000.0).round() as u32,
        None => 0,
    };
    s.last_poll_secs = Some(now_secs);
    let mut dirty = false;
    if s.choreography.is_animating() && dt_ms > 0 {
        s.choreography.tick(dt_ms);
        dirty = true;
    }
    // Only schedule animation frames during transient breakpoint choreography; marquee runs
    // natively via Rune's compositor `LoopSpec::slide` with zero `poll()` overhead at rest.
    schedule_animation_frame(tx, s.choreography.is_animating());
    dirty
}
