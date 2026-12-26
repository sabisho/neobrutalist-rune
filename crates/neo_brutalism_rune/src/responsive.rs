//! Responsive breakpoints with `±20dp` hysteresis and non-overlapping navigation choreography.

use std::time::Duration;

use rune::Tx;

/// Schedules a continuous ~60–120 Hz display-paced wake whenever `active` is `true`
/// (for looping animations like `Marquee` or active `NavChoreography` transitions).
/// Stops requesting wakes immediately when `active` is `false` so idle CPU/GPU drops to zero.
#[inline]
pub fn schedule_animation_frame(tx: &mut Tx, active: bool) -> bool {
    if active {
        tx.wake_after(Duration::from_millis(16));
        true
    } else {
        false
    }
}

/// Upper bound of `Compact` (phone / narrow) viewport in logical `dp`.
pub const COMPACT_MAX_DP: f32 = 600.0;

/// Upper bound of `Medium` (tablet / half-screen) viewport in logical `dp`.
pub const MEDIUM_MAX_DP: f32 = 1024.0;

/// Hysteresis half-band around each breakpoint threshold in logical `dp`.
pub const HYSTERESIS_DP: f32 = 20.0;

/// Canonical responsive viewport classes matching `layout/responsive-engine.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Breakpoint {
    /// `< 600dp` — Phone / narrow desktop window.
    Compact,
    /// `600dp – 1024dp` — Tablet / split-screen desktop window.
    Medium,
    /// `> 1024dp` — Wide desktop window.
    #[default]
    Expanded,
}

impl Breakpoint {
    /// Returns the preferred navigation surface for this breakpoint.
    #[inline]
    pub const fn nav_surface(self) -> NavSurface {
        match self {
            Self::Expanded => NavSurface::Sidebar,
            Self::Medium => NavSurface::Rail,
            Self::Compact => NavSurface::BottomBar,
        }
    }

    #[inline]
    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }

    #[inline]
    pub const fn is_medium(self) -> bool {
        matches!(self, Self::Medium)
    }

    #[inline]
    pub const fn is_expanded(self) -> bool {
        matches!(self, Self::Expanded)
    }
}

/// Cold classification without prior breakpoint state.
#[inline]
pub fn resolve_breakpoint(width_dp: f32) -> Breakpoint {
    if !width_dp.is_finite() || width_dp < COMPACT_MAX_DP {
        Breakpoint::Compact
    } else if width_dp <= MEDIUM_MAX_DP {
        Breakpoint::Medium
    } else {
        Breakpoint::Expanded
    }
}

/// Classifies `width_dp` relative to `prev` with a `±20dp` hysteresis deadband so resizing near
/// `600dp` or `1024dp` never oscillates rapidly.
#[inline]
pub fn resolve_breakpoint_hysteresis(prev: Breakpoint, width_dp: f32) -> Breakpoint {
    if !width_dp.is_finite() {
        return prev;
    }
    match prev {
        Breakpoint::Compact => {
            if width_dp > MEDIUM_MAX_DP + HYSTERESIS_DP {
                Breakpoint::Expanded
            } else if width_dp >= COMPACT_MAX_DP + HYSTERESIS_DP {
                Breakpoint::Medium
            } else {
                Breakpoint::Compact
            }
        }
        Breakpoint::Medium => {
            if width_dp < COMPACT_MAX_DP - HYSTERESIS_DP {
                Breakpoint::Compact
            } else if width_dp > MEDIUM_MAX_DP + HYSTERESIS_DP {
                Breakpoint::Expanded
            } else {
                Breakpoint::Medium
            }
        }
        Breakpoint::Expanded => {
            if width_dp < COMPACT_MAX_DP - HYSTERESIS_DP {
                Breakpoint::Compact
            } else if width_dp <= MEDIUM_MAX_DP - HYSTERESIS_DP {
                Breakpoint::Medium
            } else {
                Breakpoint::Expanded
            }
        }
    }
}

/// Stateful breakpoint tracker enforcing `±20dp` hysteresis across frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakpointState {
    current: Breakpoint,
}

impl BreakpointState {
    pub fn new(initial_width_dp: f32) -> Self {
        Self {
            current: resolve_breakpoint(initial_width_dp),
        }
    }

    pub const fn from_breakpoint(bp: Breakpoint) -> Self {
        Self { current: bp }
    }

    #[inline]
    pub const fn current(self) -> Breakpoint {
        self.current
    }

    /// Updates from `width_dp` and returns `true` when the breakpoint changed.
    pub fn update(&mut self, width_dp: f32) -> bool {
        let next = resolve_breakpoint_hysteresis(self.current, width_dp);
        if next != self.current {
            self.current = next;
            true
        } else {
            false
        }
    }
}

/// Concrete `AppShell` navigation chrome surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavSurface {
    /// `240dp` left sidebar (icons + labels).
    #[default]
    Sidebar,
    /// `64dp` slim left icon rail (icons + tooltips).
    Rail,
    /// `64dp` bottom navigation bar (+ OS safe-area bottom inset).
    BottomBar,
}

impl NavSurface {
    /// Whether this surface occupies the left edge (`Sidebar` or `Rail`).
    #[inline]
    pub const fn is_side_edge(self) -> bool {
        matches!(self, Self::Sidebar | Self::Rail)
    }

    /// Returns `true` when transitioning between two surfaces on **different screen edges**
    /// (requiring exit-before-enter choreography so two nav bars never overlap).
    #[inline]
    pub const fn crosses_edge(self, other: Self) -> bool {
        self.is_side_edge() != other.is_side_edge()
    }
}

/// Phase of a choreographed `AppShell` navigation transition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavTransitionPhase {
    /// Resting cleanly at `active == target`.
    #[default]
    Stable,
    /// Outgoing surface is sliding out; the incoming surface MUST NOT mount yet.
    Exiting,
    /// Incoming surface is sliding in after the outgoing surface finished exiting.
    Entering,
}

/// State machine guaranteeing non-overlapping Exit → Enter navigation transitions when crossing
/// between Sidebar/Rail (left edge) and Bottom Bar (bottom edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavChoreography {
    pub active: NavSurface,
    pub target: NavSurface,
    pub phase: NavTransitionPhase,
    pub elapsed_ms: u32,
    pub exit_ms: u32,
    pub enter_ms: u32,
}

impl NavChoreography {
    /// Creates a resting choreography state matching `initial`.
    pub const fn new(initial: Breakpoint) -> Self {
        let surface = initial.nav_surface();
        Self {
            active: surface,
            target: surface,
            phase: NavTransitionPhase::Stable,
            elapsed_ms: 0,
            exit_ms: 80,
            enter_ms: 100,
        }
    }

    /// Creates a resting choreography state matching the breakpoint resolved from `width_dp`.
    pub fn from_width(width_dp: f32) -> Self {
        Self::new(resolve_breakpoint(width_dp))
    }

    /// Ensures `self` matches `bp` cleanly inside `view()`: snaps immediately when
    /// `reduced_motion` is `true` OR when no transition is currently animating (e.g., cold launch
    /// or window resize straight to `320dp` / `768dp`), so a stale `240dp` Sidebar never gets
    /// stuck mid-exit on narrow viewports.
    pub fn sync_for_view(&mut self, bp: Breakpoint, reduced_motion: bool) {
        if self.target != bp.nav_surface() {
            let instant = reduced_motion || !self.is_animating();
            self.set_breakpoint(bp, instant);
        } else if self.active != self.target && !self.is_animating() {
            self.active = self.target;
        }
    }

    /// Immediately snaps navigation to `bp` in [`NavTransitionPhase::Stable`] state
    /// (`visibility_factor() == 1.0`, `is_animating() == false`).
    ///
    /// Use this for cold launches, snapshot scenes, and tests that do not drive `poll()` ticks.
    pub const fn snap_to(&mut self, bp: Breakpoint) {
        let surface = bp.nav_surface();
        self.active = surface;
        self.target = surface;
        self.phase = NavTransitionPhase::Stable;
        self.elapsed_ms = 0;
    }

    /// Updates the desired breakpoint, triggering Exit → Enter choreography when crossing edges
    /// (or snapping in `0ms` when `reduced_motion` is `true`).
    ///
    /// **Important:** Apps calling `set_breakpoint(bp, false)` **must** persist `NavChoreography`
    /// in app state and advance [`Self::tick`]`(dt_ms)` + [`schedule_animation_frame`]`(tx,
    /// chor.is_animating())` inside `poll()`. For cold launches, snapshot scenes, or immediate
    /// viewport initialization without a `poll()` loop, call [`Self::snap_to`]`(bp)` instead so
    /// navigation does not stall in `Exiting` or at `visibility_factor() == 0.0`.
    pub fn set_breakpoint(&mut self, bp: Breakpoint, reduced_motion: bool) {
        let next = bp.nav_surface();
        self.target = next;

        if next == self.active {
            if self.phase == NavTransitionPhase::Exiting {
                // Reversed back before outgoing surface finished exiting.
                self.phase = if reduced_motion {
                    NavTransitionPhase::Stable
                } else {
                    NavTransitionPhase::Entering
                };
                self.elapsed_ms = 0;
            }
            return;
        }

        if reduced_motion {
            self.active = next;
            self.phase = NavTransitionPhase::Stable;
            self.elapsed_ms = 0;
            return;
        }

        if self.active.crosses_edge(next) {
            // Exit outgoing surface first so Sidebar/Rail and BottomBar NEVER overlap.
            self.phase = NavTransitionPhase::Exiting;
            self.elapsed_ms = 0;
        } else {
            // Sidebar <-> Rail share the same edge and morph directly.
            self.active = next;
            self.phase = NavTransitionPhase::Entering;
            self.elapsed_ms = 0;
        }
    }

    /// Advances the transition clock by `dt_ms` milliseconds. Returns `true` while still animating.
    pub fn tick(&mut self, dt_ms: u32) -> bool {
        match self.phase {
            NavTransitionPhase::Stable => false,
            NavTransitionPhase::Exiting => {
                self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms);
                if self.elapsed_ms >= self.exit_ms {
                    self.active = self.target;
                    self.phase = NavTransitionPhase::Entering;
                    self.elapsed_ms = 0;
                }
                true
            }
            NavTransitionPhase::Entering => {
                self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms);
                if self.elapsed_ms >= self.enter_ms {
                    self.phase = NavTransitionPhase::Stable;
                    self.elapsed_ms = 0;
                    false
                } else {
                    true
                }
            }
        }
    }

    /// The **single** navigation surface that may be mounted right now (never two at once).
    #[inline]
    pub const fn visible_surface(&self) -> NavSurface {
        self.active
    }

    #[inline]
    pub const fn is_animating(&self) -> bool {
        !matches!(self.phase, NavTransitionPhase::Stable)
    }

    /// Normalized transition progress `0.0..=1.0` (`1.0` when resting / fully visible,
    /// `0.0` when fully exited off-edge).
    #[inline]
    pub fn visibility_factor(&self) -> f32 {
        match self.phase {
            NavTransitionPhase::Stable => 1.0,
            NavTransitionPhase::Exiting => {
                if self.exit_ms == 0 {
                    0.0
                } else {
                    1.0 - (self.elapsed_ms as f32 / self.exit_ms as f32).clamp(0.0, 1.0)
                }
            }
            NavTransitionPhase::Entering => {
                if self.enter_ms == 0 {
                    1.0
                } else {
                    (self.elapsed_ms as f32 / self.enter_ms as f32).clamp(0.0, 1.0)
                }
            }
        }
    }
}
