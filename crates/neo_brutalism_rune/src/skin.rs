//! Swappable `Skin` / `Theme` contract, per-app overrides, density, input mode, and safe area.
//!
//! Widgets consume the [`Skin`] trait rather than concrete colors or geometry, allowing future
//! skins (e.g., Cyberpunk) to swap palette, border weights, radii, motion timings, and procedural
//! GPU surface shaders at runtime without changing app code.

use std::sync::LazyLock;

use rune::color::srgb_encode;
use rune::{Color, Cx};

/// Mixes two linear colors in sRGB space so tonal hover shifts feel perceptually uniform.
#[inline]
pub fn mix_srgb(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let mix_ch = |x: f32, y: f32| {
        let sx = srgb_encode(x.clamp(0.0, 1.0));
        let sy = srgb_encode(y.clamp(0.0, 1.0));
        ((sx + (sy - sx) * t) * 255.0).round().clamp(0.0, 255.0) as u8
    };
    Color::srgb_u8(mix_ch(a.r, b.r), mix_ch(a.g, b.g), mix_ch(a.b, b.b))
}

/// Scales a color's sRGB brightness factor while preserving hue and alpha (zero hardcoded hex).
#[inline]
pub fn scale_srgb(c: Color, factor: f32) -> Color {
    let f = factor.max(0.0);
    let ch = |v: f32| (srgb_encode(v.clamp(0.0, 1.0)) * f * 255.0).round().clamp(0.0, 255.0) as u8;
    Color::srgb_u8(ch(c.r), ch(c.g), ch(c.b))
}

/// Shared zero-state tonal hover fill for neutral/card interactive surfaces (`Secondary` / `Icon`
/// buttons, pagination controls, tabs, accordion headers, date-picker cells, table headers, nav).
#[inline]
pub fn tonal_hover_surface(skin: &dyn Skin) -> Color {
    let c = skin.colors();
    if skin.mode().is_dark() {
        scale_srgb(c.surface_subtle, 1.18)
    } else {
        mix_srgb(c.surface_card, c.surface_subtle, 0.85)
    }
}

/// Shared zero-state tonal hover fill for `accent.primary` surfaces (primary/active controls).
#[inline]
pub fn tonal_hover_accent(skin: &dyn Skin) -> Color {
    let c = skin.colors();
    scale_srgb(
        c.accent_primary,
        if skin.mode().is_dark() { 0.89 } else { 0.92 },
    )
}

/// Shared zero-state tonal hover fill for `status.danger` surfaces (`Destructive` buttons).
#[inline]
pub fn tonal_hover_danger(skin: &dyn Skin) -> Color {
    let c = skin.colors();
    scale_srgb(
        c.status_danger,
        if skin.mode().is_dark() { 0.88 } else { 0.84 },
    )
}

use crate::tokens::{
    BORDER_WIDTH_DP, BorderWidthDp, DASHBOARD_DP, DARK_THEME_MODE, DARK_THEME_NAME,
    DARK_THEME_SHADOW_POLICY, DashboardDp, LIGHT_THEME_MODE, LIGHT_THEME_NAME,
    LIGHT_THEME_SHADOW_POLICY, PATTERN_DP, PatternDp, RADIUS_DP, RadiusDp, SHADOW_OFFSET_DP,
    SPACING_DP, SemanticColors, ShadowOffsetDp, ShadowPolicy, SpacingDp, TYPOGRAPHY_SCALE,
    ThemeMode, TypographyScale,
};

/// Procedural GPU surface pattern requested by a [`Skin`].
///
/// Concrete WGSL shaders are implemented in Phase 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceShader {
    None,
    DotGrid,
    Hatch,
    CrossHatch,
    Halftone,
}

/// Mechanical motion timing contract for a [`Skin`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSpec {
    /// Hover lift offset in logical `dp` (pointer-only; disabled when `hover_none`).
    pub hover_lift_dp: f32,
    /// Hard shadow expansion on hover in logical `dp`.
    pub hover_shadow_expand_dp: f32,
    /// Mechanical press slam duration (`ms`).
    pub press_slam_ms: u32,
    /// Release snap-back duration (`ms`).
    pub release_ms: u32,
    /// Overlay / layout transition duration (`ms`).
    pub snappy_ms: u32,
    /// Initial dashboard chart/progress reveal duration (`ms`).
    pub data_reveal_ms: u32,
    /// Per-bar stagger duration on chart reveal (`ms`).
    pub bar_stagger_ms: u32,
}

impl MotionSpec {
    /// Neo-Brutalism v3.2 mechanical press-offset defaults (`40ms` slam, `60ms` release).
    pub const fn neo_brutalism() -> Self {
        Self {
            hover_lift_dp: 1.0,
            hover_shadow_expand_dp: 1.0,
            press_slam_ms: 40,
            release_ms: 60,
            snappy_ms: 100,
            data_reveal_ms: 120,
            bar_stagger_ms: 15,
        }
    }

    /// Resolves a transition duration honoring the user's `reduced_motion` preference.
    #[inline]
    pub const fn effective_ms(self, duration_ms: u32, reduced_motion: bool) -> u32 {
        if reduced_motion { 0 } else { duration_ms }
    }
}

/// Core swappable skin contract consumed by all design-system widgets.
pub trait Skin {
    fn name(&self) -> &str;
    fn mode(&self) -> ThemeMode;
    fn colors(&self) -> &SemanticColors;
    fn shadow_policy(&self) -> ShadowPolicy;
    fn border_widths(&self) -> BorderWidthDp;
    fn radii(&self) -> RadiusDp;
    fn shadow_offsets(&self) -> ShadowOffsetDp;
    fn patterns(&self) -> PatternDp;
    fn spacing(&self) -> SpacingDp;
    fn dashboard(&self) -> DashboardDp;
    fn typography(&self) -> &TypographyScale;
    fn motion(&self) -> MotionSpec;
    fn surface_shader(&self) -> SurfaceShader;
}

/// Cloneable, partially-overridable concrete theme implementing [`Skin`].
///
/// Apps can start from [`NeoBrutalismTheme::light`] or [`NeoBrutalismTheme::dark`] and customize
/// individual fields at startup without modifying `tokens/*.json`:
///
/// ```
/// use neo_brutalism_rune::NeoBrutalismTheme;
/// use rune::Color;
///
/// let custom = NeoBrutalismTheme::light().with_colors(|c| {
///     c.accent_primary = Color::srgb_u8(0, 229, 255);
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct NeoBrutalismTheme {
    pub name: String,
    pub mode: ThemeMode,
    pub colors: SemanticColors,
    pub shadow_policy: ShadowPolicy,
    pub border_widths: BorderWidthDp,
    pub radii: RadiusDp,
    pub shadow_offsets: ShadowOffsetDp,
    pub patterns: PatternDp,
    pub spacing: SpacingDp,
    pub dashboard: DashboardDp,
    pub typography: TypographyScale,
    pub motion: MotionSpec,
    pub surface_shader: SurfaceShader,
}

static LIGHT_THEME_PRESET: LazyLock<NeoBrutalismTheme> = LazyLock::new(|| NeoBrutalismTheme {
    name: LIGHT_THEME_NAME.to_owned(),
    mode: LIGHT_THEME_MODE,
    colors: SemanticColors::light(),
    shadow_policy: LIGHT_THEME_SHADOW_POLICY,
    border_widths: BORDER_WIDTH_DP,
    radii: RADIUS_DP,
    shadow_offsets: SHADOW_OFFSET_DP,
    patterns: PATTERN_DP,
    spacing: SPACING_DP,
    dashboard: DASHBOARD_DP,
    typography: TYPOGRAPHY_SCALE,
    motion: MotionSpec::neo_brutalism(),
    surface_shader: SurfaceShader::DotGrid,
});

static DARK_THEME_PRESET: LazyLock<NeoBrutalismTheme> = LazyLock::new(|| NeoBrutalismTheme {
    name: DARK_THEME_NAME.to_owned(),
    mode: DARK_THEME_MODE,
    colors: SemanticColors::dark(),
    shadow_policy: DARK_THEME_SHADOW_POLICY,
    border_widths: BORDER_WIDTH_DP,
    radii: RADIUS_DP,
    shadow_offsets: SHADOW_OFFSET_DP,
    patterns: PATTERN_DP,
    spacing: SPACING_DP,
    dashboard: DASHBOARD_DP,
    typography: TYPOGRAPHY_SCALE,
    motion: MotionSpec::neo_brutalism(),
    surface_shader: SurfaceShader::DotGrid,
});

impl NeoBrutalismTheme {
    /// Returns the cached static preset for `mode` without cloning or recomputing colors.
    #[inline]
    pub fn preset_for_mode(mode: ThemeMode) -> &'static Self {
        match mode {
            ThemeMode::Light => &LIGHT_THEME_PRESET,
            ThemeMode::Dark => &DARK_THEME_PRESET,
        }
    }

    /// Returns the default `NeoBrutalismLight` theme compiled from `tokens/theme-light.json`
    /// (cloned from a `LazyLock` cache to avoid per-frame `srgb_to_linear` `powf` conversions).
    #[inline]
    pub fn light() -> Self {
        LIGHT_THEME_PRESET.clone()
    }

    /// Returns the default `NeoBrutalismDark` theme compiled from `tokens/theme-dark.json`
    /// (cloned from a `LazyLock` cache to avoid per-frame `srgb_to_linear` `powf` conversions).
    #[inline]
    pub fn dark() -> Self {
        DARK_THEME_PRESET.clone()
    }

    /// Selects the light or dark preset matching `mode`.
    #[inline]
    pub fn for_mode(mode: ThemeMode) -> Self {
        Self::preset_for_mode(mode).clone()
    }

    /// Returns a copy with a renamed theme identifier.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Partially overrides semantic colors on a cloned theme.
    pub fn with_colors(mut self, f: impl FnOnce(&mut SemanticColors)) -> Self {
        f(&mut self.colors);
        self
    }

    /// Partially overrides shadow polarity settings.
    pub fn with_shadow_policy(mut self, f: impl FnOnce(&mut ShadowPolicy)) -> Self {
        f(&mut self.shadow_policy);
        self
    }

    /// Partially overrides border widths (in logical `dp`).
    pub fn with_border_widths(mut self, f: impl FnOnce(&mut BorderWidthDp)) -> Self {
        f(&mut self.border_widths);
        self
    }

    /// Partially overrides radii (in logical `dp`).
    pub fn with_radii(mut self, f: impl FnOnce(&mut RadiusDp)) -> Self {
        f(&mut self.radii);
        self
    }

    /// Partially overrides elevation shadow offsets (in logical `dp`).
    pub fn with_shadow_offsets(mut self, f: impl FnOnce(&mut ShadowOffsetDp)) -> Self {
        f(&mut self.shadow_offsets);
        self
    }

    /// Replaces the motion timing specification.
    pub fn with_motion(mut self, motion: MotionSpec) -> Self {
        self.motion = motion;
        self
    }

    /// Replaces the background procedural GPU surface shader.
    pub fn with_surface_shader(mut self, shader: SurfaceShader) -> Self {
        self.surface_shader = shader;
        self
    }
}

impl Skin for NeoBrutalismTheme {
    fn name(&self) -> &str {
        &self.name
    }

    fn mode(&self) -> ThemeMode {
        self.mode
    }

    fn colors(&self) -> &SemanticColors {
        &self.colors
    }

    fn shadow_policy(&self) -> ShadowPolicy {
        self.shadow_policy
    }

    fn border_widths(&self) -> BorderWidthDp {
        self.border_widths
    }

    fn radii(&self) -> RadiusDp {
        self.radii
    }

    fn shadow_offsets(&self) -> ShadowOffsetDp {
        self.shadow_offsets
    }

    fn patterns(&self) -> PatternDp {
        self.patterns
    }

    fn spacing(&self) -> SpacingDp {
        self.spacing
    }

    fn dashboard(&self) -> DashboardDp {
        self.dashboard
    }

    fn typography(&self) -> &TypographyScale {
        &self.typography
    }

    fn motion(&self) -> MotionSpec {
        self.motion
    }

    fn surface_shader(&self) -> SurfaceShader {
        self.surface_shader
    }
}

/// Alias matching the spec name `NeoBrutalismLight`.
pub type NeoBrutalismLight = NeoBrutalismTheme;

/// Alias matching the spec name `NeoBrutalismDark`.
pub type NeoBrutalismDark = NeoBrutalismTheme;

/// UI density toggle (`Comfortable` default vs `Compact`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

impl Density {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Comfortable => Self::Compact,
            Self::Compact => Self::Comfortable,
        }
    }

    /// Returns the spec table row height in logical `dp`.
    pub const fn table_row_height_dp(self, dashboard: DashboardDp) -> f32 {
        match self {
            Self::Comfortable => dashboard.table_row_height_comfortable,
            Self::Compact => dashboard.table_row_height_compact,
        }
    }
}

/// Primary input posture derived from Rune's `Cx::hover_none()` / `Cx::touch_controls()`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputMode {
    #[default]
    Pointer,
    Touch,
}

impl InputMode {
    pub const fn hover_none(self) -> bool {
        matches!(self, Self::Touch)
    }
}

/// OS safe-area insets in logical `dp`, matching Rune's `[top, right, bottom, left]` order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeAreaInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl SafeAreaInsets {
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    /// Combines hardware bottom safe-area inset with an active software-keyboard overlay inset,
    /// matching Rune's documented pattern `cx.safe_area()[2].max(cx.keyboard_inset())`.
    #[inline]
    pub fn bottom_with_keyboard(self, keyboard_inset: f32) -> f32 {
        self.bottom.max(keyboard_inset)
    }
}

impl From<[f32; 4]> for SafeAreaInsets {
    fn from([top, right, bottom, left]: [f32; 4]) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

/// Per-frame environment snapshot feeding widgets alongside a [`Skin`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeContext {
    pub mode: ThemeMode,
    pub density: Density,
    pub reduced_motion: bool,
    pub input_mode: InputMode,
    pub hover_none: bool,
    pub touch_controls: bool,
    pub safe_area: SafeAreaInsets,
    pub keyboard_inset: f32,
    pub scale_factor: f32,
    pub viewport_size: (f32, f32),
}

impl ThemeContext {
    /// Builds a desktop-default context (useful for unit tests or initial state).
    pub const fn desktop_default(mode: ThemeMode) -> Self {
        Self {
            mode,
            density: Density::Comfortable,
            reduced_motion: false,
            input_mode: InputMode::Pointer,
            hover_none: false,
            touch_controls: false,
            safe_area: SafeAreaInsets::ZERO,
            keyboard_inset: 0.0,
            scale_factor: 1.0,
            viewport_size: (1280.0, 800.0),
        }
    }

    /// Reads live host signals from Rune's [`Cx`] while allowing optional app-level overrides for
    /// light/dark mode, density, and reduced motion.
    pub fn from_cx<S: 'static>(
        cx: &Cx<S>,
        mode_override: Option<ThemeMode>,
        density: Density,
        reduced_motion_override: Option<bool>,
    ) -> Self {
        let system_mode = if cx.system_dark() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let hover_none = cx.hover_none();
        let touch_controls = cx.touch_controls();
        let reduced_motion = reduced_motion_override
            .unwrap_or_else(|| cx.is_reduced_motion() || cx.system_reduced_motion());
        Self {
            mode: mode_override.unwrap_or(system_mode),
            density,
            reduced_motion,
            input_mode: if hover_none || touch_controls {
                InputMode::Touch
            } else {
                InputMode::Pointer
            },
            hover_none,
            touch_controls,
            safe_area: SafeAreaInsets::from(cx.safe_area()),
            keyboard_inset: cx.keyboard_inset(),
            scale_factor: cx.env().scale.max(0.5),
            viewport_size: cx.window_size(),
        }
    }

    /// Whether pointer hover-lift animations are enabled (`false` on touch / `hover_none`).
    #[inline]
    pub const fn allow_hover_lift(self) -> bool {
        !self.hover_none
    }

    /// Minimum interactive hitbox size in logical `dp` (`48dp` in touch mode, `36dp` on pointer).
    #[inline]
    pub const fn min_hit_target_dp(self) -> f32 {
        if self.touch_controls || self.hover_none {
            48.0
        } else {
            36.0
        }
    }

    /// Bottom inset in logical `dp` accounting for both hardware safe area and virtual keyboard.
    #[inline]
    pub fn bottom_inset_dp(self) -> f32 {
        self.safe_area.bottom_with_keyboard(self.keyboard_inset)
    }
}
