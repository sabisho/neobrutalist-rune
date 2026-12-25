//! Procedural GPU fragment shaders implemented in native WGSL via Rune's [`El::shader`] API.
//!
//! All surface patterns run in a **single GPU shader pass** on a single quad — never by spawning
//! hundreds or thousands of individual UI quads. Zero gradients, zero glassmorphism, zero Gaussian
//! blur.
//!
//! Rune's `El::shader` embeds the WGSL prelude (`u_rune.pixel_size`, `u_rune.scale`, `rune_param`,
//! `rune_from_srgb`) directly onto any `El` without requiring consumer apps to register a custom
//! `Compositor` hook. When `CpuPainter` runs or shaders are unavailable, Rune falls back cleanly
//! to the element's flat `fill` color without panicking.

use std::sync::LazyLock;

use rune::color::srgb_encode;
use rune::{Color, El, ElementShader, ShaderSpec, ShaderUniforms, el};

use crate::skin::{Skin, SurfaceShader};

/// WGSL fragment shader: crisp pixel-snapped `DotGrid` (`1.5dp` dot on `20dp` grid).
///
/// Uniform layout:
/// - `0..3`: background sRGB RGBA
/// - `4..7`: dot sRGB RGBA
/// - `8`: dot diameter (`dp`)
/// - `9`: grid spacing (`dp`)
pub const DOT_GRID_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let bg = vec4<f32>(rune_param(0u), rune_param(1u), rune_param(2u), rune_param(3u));
    let dot = vec4<f32>(rune_param(4u), rune_param(5u), rune_param(6u), rune_param(7u));
    let dot_dp = max(rune_param(8u), 0.5);
    let spacing_dp = max(rune_param(9u), 2.0);

    let scale = max(u_rune.scale, 0.5);
    let spacing_px = max(2.0, round(spacing_dp * scale));
    let dot_px = max(1.0, round(dot_dp * scale));

    let px = in.uv * u_rune.pixel_size;
    let cell = px - floor(px / spacing_px) * spacing_px;
    let center = vec2<f32>(spacing_px * 0.5, spacing_px * 0.5);
    let dist = length(cell - center);
    let hit = dist <= (dot_px * 0.5);

    let out_rgb = select(bg.rgb, mix(bg.rgb, dot.rgb, dot.a), hit);
    let out_a = select(bg.a, max(bg.a, dot.a), hit);
    return rune_from_srgb(vec4<f32>(out_rgb, out_a));
}
"#;

/// WGSL fragment shader: `45deg` diagonal repeating stripes (`2dp` stroke, `8dp` pitch).
///
/// Used for `Disabled` control states (never `opacity: 0.5`), projected/goal chart bars, and
/// active striped progress bars.
///
/// Uniform layout:
/// - `0..3`: background sRGB RGBA
/// - `4..7`: stripe sRGB RGBA
/// - `8`: stripe thickness (`dp`)
/// - `9`: stripe pitch (`dp`)
pub const HATCH_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let bg = vec4<f32>(rune_param(0u), rune_param(1u), rune_param(2u), rune_param(3u));
    let stripe = vec4<f32>(rune_param(4u), rune_param(5u), rune_param(6u), rune_param(7u));
    let stroke_dp = max(rune_param(8u), 0.5);
    let pitch_dp = max(rune_param(9u), 2.0);

    let scale = max(u_rune.scale, 0.5);
    let stroke_px = max(1.0, round(stroke_dp * scale));
    let pitch_px = max(2.0, round(pitch_dp * scale));

    let px = in.uv * u_rune.pixel_size;
    let diag = px.x + px.y;
    let phase = diag - floor(diag / pitch_px) * pitch_px;
    let hit = phase < stroke_px;

    let out_rgb = select(bg.rgb, mix(bg.rgb, stripe.rgb, stripe.a), hit);
    let out_a = select(bg.a, max(bg.a, stripe.a), hit);
    return rune_from_srgb(vec4<f32>(out_rgb, out_a));
}
"#;

/// WGSL fragment shader: intersecting `45deg` and `-45deg` stripes (`1.5dp` stroke, `8dp` pitch)
/// for colorblind-safe secondary chart series.
///
/// Uniform layout:
/// - `0..3`: background sRGB RGBA
/// - `4..7`: stripe sRGB RGBA
/// - `8`: stripe thickness (`dp`)
/// - `9`: stripe pitch (`dp`)
pub const CROSS_HATCH_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let bg = vec4<f32>(rune_param(0u), rune_param(1u), rune_param(2u), rune_param(3u));
    let stripe = vec4<f32>(rune_param(4u), rune_param(5u), rune_param(6u), rune_param(7u));
    let stroke_dp = max(rune_param(8u), 0.5);
    let pitch_dp = max(rune_param(9u), 2.0);

    let scale = max(u_rune.scale, 0.5);
    let stroke_px = max(1.0, round(stroke_dp * scale));
    let pitch_px = max(2.0, round(pitch_dp * scale));

    let px = in.uv * u_rune.pixel_size;
    let d_pos = px.x + px.y;
    let d_neg = px.x - px.y;
    let p1 = d_pos - floor(d_pos / pitch_px) * pitch_px;
    let p2 = d_neg - floor(d_neg / pitch_px) * pitch_px;
    let hit = (p1 < stroke_px) || (p2 < stroke_px);

    let out_rgb = select(bg.rgb, mix(bg.rgb, stripe.rgb, stripe.a), hit);
    let out_a = select(bg.a, max(bg.a, stripe.a), hit);
    return rune_from_srgb(vec4<f32>(out_rgb, out_a));
}
"#;

/// WGSL fragment shader: tight `4dp` repeating halftone dot scrim for `Modal` and `BottomSheet`.
///
/// Uniform layout:
/// - `0..3`: backdrop sRGB RGBA
/// - `4..7`: dot sRGB RGBA
/// - `8`: cell spacing (`dp`)
/// - `9`: dot diameter ratio (`0.0..=1.0` of cell pitch)
pub const HALFTONE_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let bg = vec4<f32>(rune_param(0u), rune_param(1u), rune_param(2u), rune_param(3u));
    let dot = vec4<f32>(rune_param(4u), rune_param(5u), rune_param(6u), rune_param(7u));
    let spacing_dp = max(rune_param(8u), 2.0);
    let ratio = clamp(rune_param(9u), 0.1, 0.95);

    let scale = max(u_rune.scale, 0.5);
    let pitch_px = max(2.0, round(spacing_dp * scale));
    let dot_px = max(1.0, round(pitch_px * ratio));

    let px = in.uv * u_rune.pixel_size;
    let row = floor(px.y / pitch_px);
    let is_odd = (row - floor(row * 0.5) * 2.0) >= 1.0;
    let x_shifted = px.x + select(0.0, pitch_px * 0.5, is_odd);
    let cell = vec2<f32>(
        x_shifted - floor(x_shifted / pitch_px) * pitch_px,
        px.y - row * pitch_px,
    );
    let center = vec2<f32>(pitch_px * 0.5, pitch_px * 0.5);
    let hit = length(cell - center) <= (dot_px * 0.5);

    let out_rgb = select(bg.rgb, mix(bg.rgb, dot.rgb, dot.a), hit);
    let out_a = select(bg.a, max(bg.a, dot.a), hit);
    return rune_from_srgb(vec4<f32>(out_rgb, out_a));
}
"#;

static DOT_GRID_SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(DOT_GRID_WGSL));
static HATCH_SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(HATCH_WGSL));
static CROSS_HATCH_SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(CROSS_HATCH_WGSL));
static HALFTONE_SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(HALFTONE_WGSL));

/// Content-keyed [`ShaderSpec`] for the `DotGrid` shader.
pub fn dot_grid_spec() -> &'static ShaderSpec {
    &DOT_GRID_SPEC
}

/// Content-keyed [`ShaderSpec`] for the `Hatch` shader.
pub fn hatch_spec() -> &'static ShaderSpec {
    &HATCH_SPEC
}

/// Content-keyed [`ShaderSpec`] for the `CrossHatch` shader.
pub fn cross_hatch_spec() -> &'static ShaderSpec {
    &CROSS_HATCH_SPEC
}

/// Content-keyed [`ShaderSpec`] for the `Halftone` shader.
pub fn halftone_spec() -> &'static ShaderSpec {
    &HALFTONE_SPEC
}

/// Converts a Rune linear [`Color`] into straight sRGB `[r, g, b, a]` floats for WGSL uniforms.
///
/// The shader passes the final output through `rune_from_srgb(...)`, guaranteeing exact token
/// hex parity under both sRGB and linear blending pipelines.
#[inline]
pub fn color_to_srgb_vec4(c: Color) -> [f32; 4] {
    [
        srgb_encode(c.r.clamp(0.0, 1.0)),
        srgb_encode(c.g.clamp(0.0, 1.0)),
        srgb_encode(c.b.clamp(0.0, 1.0)),
        c.a.clamp(0.0, 1.0),
    ]
}

fn build_pattern_shader(
    spec: &ShaderSpec,
    bg: Color,
    fg: Color,
    primary_dp: f32,
    secondary_dp: f32,
) -> ElementShader {
    let uniforms = ShaderUniforms::new()
        .vec4(color_to_srgb_vec4(bg))
        .vec4(color_to_srgb_vec4(fg))
        .f32(primary_dp)
        .f32(secondary_dp);
    ElementShader::new(spec).uniforms(uniforms).clock(false)
}

/// Builds a full-bleed, non-interactive `DotGrid` background layer (`1.5dp` dots on `20dp` grid).
pub fn dot_grid_layer(skin: &dyn Skin) -> El {
    let c = skin.colors();
    let p = skin.patterns();
    dot_grid_layer_custom(
        c.surface_canvas,
        c.pattern_dot_grid,
        p.dot_grid_size,
        p.dot_grid_spacing,
    )
}

/// Builds a custom `DotGrid` procedural GPU shader layer anchored to its parent box.
pub fn dot_grid_layer_custom(bg: Color, dot_color: Color, dot_dp: f32, spacing_dp: f32) -> El {
    el().absolute(0.0, 0.0).w_full().h_full().inert().fill(bg).shader(
        build_pattern_shader(dot_grid_spec(), bg, dot_color, dot_dp, spacing_dp),
    )
}

/// Builds a `45deg` diagonal `Hatch` procedural GPU shader layer anchored to its parent box.
pub fn hatch_layer(bg: Color, stripe_color: Color, stroke_dp: f32, spacing_dp: f32) -> El {
    el().absolute(0.0, 0.0).w_full().h_full().inert().fill(bg).shader(
        build_pattern_shader(hatch_spec(), bg, stripe_color, stroke_dp, spacing_dp),
    )
}

/// Centralized procedural hatch & halftone opacity/ratio constants (eliminating scattered magic
/// numbers across widgets).
pub const HATCH_ALPHA_DISABLED_LAYER: f32 = 0.28;
pub const HATCH_ALPHA_DISABLED_OVERLAY: f32 = 0.22;
pub const HATCH_ALPHA_PROGRESS: f32 = 0.28;
pub const HATCH_ALPHA_SEGMENT: f32 = 0.35;
pub const HATCH_ALPHA_CHART: f32 = 0.55;
pub const SCRIM_BG_ALPHA_DARK: f32 = 0.62;
pub const SCRIM_BG_ALPHA_LIGHT: f32 = 0.28;
pub const SCRIM_DOT_ALPHA_DARK: f32 = 0.88;
pub const SCRIM_DOT_ALPHA_LIGHT: f32 = 0.62;
pub const SCRIM_DOT_RATIO_DARK: f32 = 0.56;
pub const SCRIM_DOT_RATIO_LIGHT: f32 = 0.54;

/// Builds the spec-compliant opaque `Disabled` diagonal hatch background (`status.disabled_hatch`
/// over `surface.subtle` — never `opacity: 0.5`).
pub fn disabled_hatch_layer(skin: &dyn Skin) -> El {
    let c = skin.colors();
    let p = skin.patterns();
    hatch_layer(
        c.surface_subtle,
        c.status_disabled_hatch.alpha(HATCH_ALPHA_DISABLED_LAYER),
        p.hatch_stroke,
        p.hatch_spacing,
    )
}

/// Builds a transparent-background diagonal `Hatch` overlay so disabled text/icons remain crisp
/// and legible underneath the `45deg` hatch stripes.
pub fn disabled_hatch_overlay(skin: &dyn Skin) -> El {
    let c = skin.colors();
    let p = skin.patterns();
    hatch_layer(
        Color::TRANSPARENT,
        c.status_disabled_hatch.alpha(HATCH_ALPHA_DISABLED_OVERLAY),
        p.hatch_stroke,
        p.hatch_spacing,
    )
}

/// Builds a colorblind-safe intersecting `CrossHatch` procedural GPU shader layer (`1.5dp` stroke,
/// `8dp` pitch) anchored to its parent box.
pub fn cross_hatch_layer(bg: Color, stripe_color: Color, stroke_dp: f32, spacing_dp: f32) -> El {
    el().absolute(0.0, 0.0).w_full().h_full().inert().fill(bg).shader(
        build_pattern_shader(cross_hatch_spec(), bg, stripe_color, stroke_dp, spacing_dp),
    )
}

/// Builds a `Halftone` procedural GPU dot scrim (`4dp` spacing) anchored to its parent box.
pub fn halftone_layer(bg: Color, dot_color: Color, spacing_dp: f32, dot_ratio: f32) -> El {
    el().absolute(0.0, 0.0).w_full().h_full().inert().fill(bg).shader(
        build_pattern_shader(halftone_spec(), bg, dot_color, spacing_dp, dot_ratio),
    )
}

/// Builds the spec-compliant `Modal` / `BottomSheet` / `CommandPalette` dimmed halftone scrim
/// using `skin` tokens (covers both sidebar and main canvas clearly on frame 0 and in WGSL).
pub fn modal_scrim_layer(skin: &dyn Skin) -> El {
    let c = skin.colors();
    let p = skin.patterns();
    let is_dark = skin.mode().is_dark();
    let bg_alpha = if is_dark {
        SCRIM_BG_ALPHA_DARK
    } else {
        SCRIM_BG_ALPHA_LIGHT
    };
    let dot_alpha = if is_dark {
        SCRIM_DOT_ALPHA_DARK
    } else {
        SCRIM_DOT_ALPHA_LIGHT
    };
    let dot_ratio = if is_dark {
        SCRIM_DOT_RATIO_DARK
    } else {
        SCRIM_DOT_RATIO_LIGHT
    };
    halftone_layer(
        c.scrim_backdrop.alpha(bg_alpha),
        c.scrim_backdrop.alpha(dot_alpha),
        p.halftone_spacing,
        dot_ratio,
    )
}

/// Materializes the procedural GPU background layer requested by [`Skin::surface_shader`].
pub fn pattern_for_shader(shader: SurfaceShader, skin: &dyn Skin) -> Option<El> {
    let c = skin.colors();
    let p = skin.patterns();
    match shader {
        SurfaceShader::None => None,
        SurfaceShader::DotGrid => Some(dot_grid_layer(skin)),
        SurfaceShader::Hatch => Some(hatch_layer(
            c.surface_canvas,
            c.pattern_dot_grid,
            p.hatch_stroke,
            p.hatch_spacing,
        )),
        SurfaceShader::CrossHatch => Some(cross_hatch_layer(
            c.surface_canvas,
            c.pattern_dot_grid,
            1.5,
            p.crosshatch_spacing,
        )),
        SurfaceShader::Halftone => Some(modal_scrim_layer(skin)),
    }
}
