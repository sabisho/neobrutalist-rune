//! Bundled SIL Open Font License 1.1 typography triad (`Space Grotesk`, `Public Sans`,
//! `JetBrains Mono`) embedded at compile time with zero heap copy.
//!
//! Registering these bytes through Rune's native [`AppSpec::fonts`] / [`Tx::add_static_font`] APIs
//! guarantees identical typography across Linux, Windows, macOS, Android, iOS, and Web.
//!
//! ## International / CJK Fallback
//! The bundled triad covers Latin and Cyrillic scripts only (keeping binary size compact).
//! - **Windowed desktop/mobile runs (default):** Rune enables system font lookup so missing
//!   Japanese, Korean, Chinese, and other script glyphs fall back via the OS (Fontconfig on Linux,
//!   DirectWrite on Windows, CoreText on Apple, `font_fallback.xml` on Android).
//! - **Deterministic headless runs (`RUNE_SYSTEM_FONTS=off` / `--snap` in minimal containers):**
//!   Only fonts registered in `AppSpec::fonts` / `Tx::add_static_font` are consulted. Pass extra
//!   static font payloads (e.g., Noto Sans CJK / JP / KR / SC) via
//!   [`configure_app_fonts_with_fallbacks`] or [`register_fonts_with_fallbacks`] so non-Latin
//!   strings render real glyphs instead of missing-glyph tofu boxes (`□`).

use rune::{AppSpec, Tx};

/// Canonical family name for display headers, page titles, and Hero KPIs.
pub const FONT_DISPLAY: &str = "Space Grotesk";

/// Canonical family name for body copy, buttons, tabs, inputs, and UI chrome.
pub const FONT_BODY: &str = "Public Sans";

/// Canonical family name for eyebrows, badges, keycaps, chart axes, and tabular data.
pub const FONT_MONO: &str = "JetBrains Mono";

/// `AppSpec::families` pair assigning `Public Sans` to `Family::Sans` and
/// `JetBrains Mono` to `Family::Mono`.
pub const DEFAULT_FAMILIES: (&str, &str) = (FONT_BODY, FONT_MONO);

/// OpenType features applied to monospace/data text (`tnum` tabular figures, `zero` slashed zero).
pub const MONO_DEFAULT_FEATURES: &str = "'tnum' 1, 'zero' 1";

/// Embedded static TTF bytes for `Space Grotesk Bold` (700).
pub static SPACE_GROTESK_BOLD: &[u8] = include_bytes!("../assets/fonts/SpaceGrotesk-Bold.ttf");

/// Embedded static TTF bytes for `Public Sans Medium` (500).
pub static PUBLIC_SANS_MEDIUM: &[u8] = include_bytes!("../assets/fonts/PublicSans-Medium.ttf");

/// Embedded static TTF bytes for `Public Sans Bold` (700).
pub static PUBLIC_SANS_BOLD: &[u8] = include_bytes!("../assets/fonts/PublicSans-Bold.ttf");

/// Embedded static TTF bytes for `JetBrains Mono SemiBold` (600).
pub static JETBRAINS_MONO_SEMIBOLD: &[u8] =
    include_bytes!("../assets/fonts/JetBrainsMono-SemiBold.ttf");

/// Embedded static TTF bytes for `JetBrains Mono Bold` (700).
pub static JETBRAINS_MONO_BOLD: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");

/// All bundled font files ready to pass directly into [`AppSpec::fonts`].
pub static BUNDLED_FONTS: &[&[u8]] = &[
    SPACE_GROTESK_BOLD,
    PUBLIC_SANS_MEDIUM,
    PUBLIC_SANS_BOLD,
    JETBRAINS_MONO_SEMIBOLD,
    JETBRAINS_MONO_BOLD,
];

/// Configures an [`AppSpec`] with the bundled Neo-Brutalist font triad and default font slots.
///
/// Consumer apps should call this once when constructing their `AppSpec`:
/// ```ignore
/// let spec = neo_brutalism_rune::fonts::configure_app_fonts(
///     AppSpec::new("My App", (1280.0, 800.0), State::default, view),
/// );
/// ```
///
/// Apps displaying CJK or other non-Latin scripts in deterministic/offline environments (where
/// system font lookup is disabled or unavailable) should use
/// [`configure_app_fonts_with_fallbacks`].
pub fn configure_app_fonts<S: 'static>(mut spec: AppSpec<S>) -> AppSpec<S> {
    spec.fonts = BUNDLED_FONTS;
    spec.families = DEFAULT_FAMILIES;
    spec
}

/// Combines [`BUNDLED_FONTS`] with caller-supplied fallback font slices (e.g., Noto Sans CJK)
/// and configures an [`AppSpec`] with the combined list and default font slots.
///
/// Call once at startup when constructing `AppSpec`. When `extra_fonts` is empty, reuses
/// [`BUNDLED_FONTS`] with zero allocation.
pub fn configure_app_fonts_with_fallbacks<S: 'static>(
    mut spec: AppSpec<S>,
    extra_fonts: &[&'static [u8]],
) -> AppSpec<S> {
    if extra_fonts.is_empty() {
        spec.fonts = BUNDLED_FONTS;
    } else {
        let mut combined = Vec::with_capacity(BUNDLED_FONTS.len() + extra_fonts.len());
        combined.extend_from_slice(BUNDLED_FONTS);
        combined.extend_from_slice(extra_fonts);
        spec.fonts = Box::leak(combined.into_boxed_slice());
    }
    spec.families = DEFAULT_FAMILIES;
    spec
}

/// Registers all bundled fonts at runtime through Rune's zero-copy [`Tx::add_static_font`] API,
/// assigns default `Sans`/`Mono` slots, and enables `'tnum' 1, 'zero' 1` on `JetBrains Mono`.
///
/// Returns the deduplicated list of registered font family names in registration order.
pub fn register_fonts(tx: &mut Tx) -> Vec<String> {
    register_fonts_with_fallbacks(tx, &[])
}

/// Like [`register_fonts`], registering additional caller-supplied fallback fonts (e.g., CJK /
/// Hangul / Kana TTF or OTF slices) so missing glyphs resolve deterministically at runtime.
///
/// Returns the deduplicated list of registered font family names in registration order.
pub fn register_fonts_with_fallbacks(
    tx: &mut Tx,
    extra_fonts: &[&'static [u8]],
) -> Vec<String> {
    let mut families = Vec::new();
    for bytes in BUNDLED_FONTS.iter().chain(extra_fonts.iter()) {
        for name in tx.add_static_font(bytes) {
            if !families.contains(&name) {
                families.push(name);
            }
        }
    }
    tx.set_font_families(FONT_BODY, FONT_MONO);
    tx.set_family_features(FONT_MONO, MONO_DEFAULT_FEATURES);
    families
}
