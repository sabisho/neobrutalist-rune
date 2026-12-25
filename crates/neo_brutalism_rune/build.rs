use std::collections::BTreeMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
struct PrimitivesJson {
    meta: MetaJson,
    palette: BTreeMap<String, String>,
    spacing_dp: BTreeMap<String, f32>,
    dashboard_dp: BTreeMap<String, f32>,
    border_width_dp: BTreeMap<String, f32>,
    radius_dp: BTreeMap<String, f32>,
    shadow_offset_dp: BTreeMap<String, f32>,
    pattern_dp: BTreeMap<String, f32>,
    typography: TypographyJson,
}

#[derive(Deserialize)]
struct MetaJson {
    spec_version: String,
    unit: String,
    font_license: String,
}

#[derive(Deserialize)]
struct TypographyJson {
    font_display: Vec<String>,
    font_body: Vec<String>,
    font_mono: Vec<String>,
    scale_dp: BTreeMap<String, TypeScaleEntryJson>,
}

#[derive(Deserialize)]
struct TypeScaleEntryJson {
    font: String,
    size: f32,
    line_height: f32,
    weight: f32,
    letter_spacing_em: f32,
    #[serde(default)]
    tabular_nums: bool,
    #[serde(default)]
    uppercase: bool,
}

#[derive(Deserialize)]
struct ThemeJson {
    name: String,
    mode: String,
    colors: BTreeMap<String, String>,
    shadow_policy: ShadowPolicyJson,
}

#[derive(Deserialize)]
struct ShadowPolicyJson {
    outlined_neutral_shadow: bool,
    neutral_shadow_stroke_dp: f32,
}

const TOKEN_FILES: &[&str] = &["primitives.json", "theme-light.json", "theme-dark.json"];

fn resolve_tokens_dir() -> PathBuf {
    println!("cargo:rerun-if-env-changed=NEOBRUTALISM_SPEC_DIR");
    if let Ok(raw) = env::var("NEOBRUTALISM_SPEC_DIR")
        && !raw.trim().is_empty()
    {
        return PathBuf::from(raw).join("tokens");
    }

    let manifest_dir = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set by Cargo"),
    );
    let bundled = manifest_dir.join("tokens");
    warn_if_sibling_spec_drifted(&manifest_dir, &bundled);
    bundled
}

fn warn_if_sibling_spec_drifted(manifest_dir: &Path, bundled_dir: &Path) {
    // Local co-development layout:
    //   <parent>/Rust-Library(RuneKit)/crates/neo_brutalism_rune
    //   <parent>/neo-brutalism-spec/tokens
    let sibling_tokens = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .join("neo-brutalism-spec")
        .join("tokens");
    if !sibling_tokens.is_dir() {
        return;
    }
    for file in TOKEN_FILES {
        let bundled_path = bundled_dir.join(file);
        let sibling_path = sibling_tokens.join(file);
        if !sibling_path.is_file() {
            continue;
        }
        println!("cargo:rerun-if-changed={}", sibling_path.display());
        if let (Ok(bundled_bytes), Ok(sibling_bytes)) =
            (fs::read(&bundled_path), fs::read(&sibling_path))
            && bundled_bytes != sibling_bytes
        {
            println!(
                "cargo:warning=Bundled token file '{}' differs from sibling '{}'. \
                 Copy the updated spec JSON into crates/neo_brutalism_rune/tokens/ before tagging a release.",
                bundled_path.display(),
                sibling_path.display()
            );
        }
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> T {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(path).unwrap_or_else(|err| {
        panic!(
            "Failed to read Neo-Brutalism token file '{}': {err}. \
             Set NEOBRUTALISM_SPEC_DIR to your neo-brutalism-spec directory.",
            path.display()
        )
    });
    serde_json::from_str(&text)
        .unwrap_or_else(|err| panic!("Failed to parse JSON '{}': {err}", path.display()))
}

fn parse_hex_rgb(hex: &str, key: &str, file: &str) -> [u8; 3] {
    let trimmed = hex.trim();
    let body = trimmed.strip_prefix('#').unwrap_or_else(|| {
        panic!("Token '{key}' in {file} must start with '#', got '{trimmed}'");
    });
    if body.len() != 6 || !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        panic!("Token '{key}' in {file} must be #RRGGBB, got '{trimmed}'");
    }
    let r = u8::from_str_radix(&body[0..2], 16).expect("validated hex");
    let g = u8::from_str_radix(&body[2..4], 16).expect("validated hex");
    let b = u8::from_str_radix(&body[4..6], 16).expect("validated hex");
    [r, g, b]
}

fn req_f32(map: &BTreeMap<String, f32>, key: &str, section: &str) -> f32 {
    *map.get(key)
        .unwrap_or_else(|| panic!("Missing required token '{section}.{key}' in primitives.json"))
}

fn req_rgb(map: &BTreeMap<String, String>, key: &str, file: &str) -> [u8; 3] {
    let raw = map
        .get(key)
        .unwrap_or_else(|| panic!("Missing required color token '{key}' in {file}"));
    parse_hex_rgb(raw, key, file)
}

fn fmt_rgb([r, g, b]: [u8; 3]) -> String {
    format!("[{r}u8, {g}u8, {b}u8]")
}

fn fmt_f32(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{v:.1}_f32")
    } else {
        format!("{v}_f32")
    }
}

fn fmt_str_slice(values: &[String]) -> String {
    let quoted: Vec<String> = values.iter().map(|s| format!("{s:?}")).collect();
    format!("&[{}]", quoted.join(", "))
}

fn emit_font_role(font_key: &str) -> &'static str {
    match font_key {
        "font_display" => "FontRole::Display",
        "font_body" => "FontRole::Body",
        "font_mono" => "FontRole::Mono",
        other => panic!("Unknown typography font role '{other}' in primitives.json"),
    }
}

fn emit_type_entry(out: &mut String, field: &str, map: &BTreeMap<String, TypeScaleEntryJson>) {
    let e = map
        .get(field)
        .unwrap_or_else(|| panic!("Missing typography.scale_dp.{field} in primitives.json"));
    let _ = writeln!(
        out,
        "    {field}: TypeTokenSpec {{\n\
             role: {role},\n\
             size_dp: {size},\n\
             line_height_dp: {lh},\n\
             weight: {weight},\n\
             letter_spacing_em: {ls},\n\
             tabular_nums: {tnum},\n\
             uppercase: {upper},\n\
         }},",
        role = emit_font_role(&e.font),
        size = fmt_f32(e.size),
        lh = fmt_f32(e.line_height),
        weight = fmt_f32(e.weight),
        ls = fmt_f32(e.letter_spacing_em),
        tnum = e.tabular_nums,
        upper = e.uppercase,
    );
}

const SEMANTIC_COLOR_KEYS: &[(&str, &str)] = &[
    ("surface_canvas", "surface.canvas"),
    ("surface_chrome", "surface.chrome"),
    ("surface_card", "surface.card"),
    ("surface_subtle", "surface.subtle"),
    ("surface_range_tint", "surface.range_tint"),
    ("text_primary", "text.primary"),
    ("text_muted", "text.muted"),
    ("text_on_accent", "text.on_accent"),
    ("border_strong", "border.strong"),
    ("border_subtle", "border.subtle"),
    ("accent_primary", "accent.primary"),
    ("accent_secondary", "accent.secondary"),
    ("accent_pop", "accent.pop"),
    ("status_success", "status.success"),
    ("status_warning", "status.warning"),
    ("status_danger", "status.danger"),
    ("status_disabled_hatch", "status.disabled_hatch"),
    ("shadow_card_fill", "shadow.card_fill"),
    ("shadow_card_stroke", "shadow.card_stroke"),
    ("shadow_accent_fill", "shadow.accent_fill"),
    ("pattern_dot_grid", "pattern.dot_grid"),
    ("scrim_backdrop", "scrim.backdrop"),
    ("focus_ring_outer", "focus.ring_outer"),
    ("focus_ring_inner", "focus.ring_inner"),
    ("viz_series_1", "viz.series_1"),
    ("viz_series_2", "viz.series_2"),
    ("viz_series_3", "viz.series_3"),
    ("viz_series_4", "viz.series_4"),
    ("viz_series_5", "viz.series_5"),
    ("viz_track_bg", "viz.track_bg"),
    ("viz_gridline", "viz.gridline"),
    ("viz_axis_text", "viz.axis_text"),
    ("viz_sparkline_stroke", "viz.sparkline_stroke"),
    ("viz_sparkline_node", "viz.sparkline_node"),
    ("viz_positive", "viz.positive"),
    ("viz_negative", "viz.negative"),
    ("viz_neutral", "viz.neutral"),
    ("viz_heatmap_0", "viz.heatmap_0"),
    ("viz_heatmap_1", "viz.heatmap_1"),
    ("viz_heatmap_2", "viz.heatmap_2"),
    ("viz_heatmap_3", "viz.heatmap_3"),
    ("viz_heatmap_4", "viz.heatmap_4"),
];

fn emit_theme_const(out: &mut String, prefix: &str, theme: &ThemeJson, file: &str) {
    let mode_variant = match theme.mode.as_str() {
        "light" => "ThemeMode::Light",
        "dark" => "ThemeMode::Dark",
        other => panic!("Unsupported mode '{other}' in {file}"),
    };
    let _ = writeln!(out, "pub const {prefix}_NAME: &str = {:?};", theme.name);
    let _ = writeln!(out, "pub const {prefix}_MODE: ThemeMode = {mode_variant};");
    let _ = writeln!(
        out,
        "pub const {prefix}_SHADOW_POLICY: ShadowPolicy = ShadowPolicy {{\n\
             outlined_neutral_shadow: {outlined},\n\
             neutral_shadow_stroke_dp: {stroke},\n\
         }};",
        outlined = theme.shadow_policy.outlined_neutral_shadow,
        stroke = fmt_f32(theme.shadow_policy.neutral_shadow_stroke_dp),
    );
    let _ = writeln!(
        out,
        "pub const {prefix}_RAW_COLORS: RawSemanticColors = RawSemanticColors {{"
    );
    for (field, json_key) in SEMANTIC_COLOR_KEYS {
        let rgb = req_rgb(&theme.colors, json_key, file);
        let _ = writeln!(out, "    {field}: {},", fmt_rgb(rgb));
    }
    let _ = writeln!(out, "}};\n");
}

fn main() {
    let tokens_dir = resolve_tokens_dir();
    println!("cargo:rerun-if-changed={}", tokens_dir.display());

    let primitives: PrimitivesJson = read_json(&tokens_dir.join("primitives.json"));
    let light: ThemeJson = read_json(&tokens_dir.join("theme-light.json"));
    let dark: ThemeJson = read_json(&tokens_dir.join("theme-dark.json"));

    let mut out = String::with_capacity(8192);
    out.push_str("// @generated by build.rs directly from neo-brutalism-spec/tokens/*.json\n");
    out.push_str("// Do NOT edit by hand; modify tokens/*.json and rebuild.\n\n");

    let _ = writeln!(
        out,
        "pub const SPEC_VERSION: &str = {:?};",
        primitives.meta.spec_version
    );
    let _ = writeln!(
        out,
        "pub const SPEC_UNIT: &str = {:?};",
        primitives.meta.unit
    );
    let _ = writeln!(
        out,
        "pub const FONT_LICENSE: &str = {:?};\n",
        primitives.meta.font_license
    );

    // Palette
    let palette_keys = [
        "ink_black",
        "paper_white",
        "pure_white",
        "surface_warm",
        "range_tint_light",
        "range_tint_dark",
        "void_charcoal",
        "chrome_charcoal",
        "card_charcoal",
        "subtle_charcoal",
        "muted_light",
        "muted_dark",
        "warm_stone",
        "dark_dot_grid",
        "dark_scrim",
        "acid_yellow",
        "electric_cyan",
        "hot_magenta",
        "signal_green",
        "vivid_violet",
        "danger_red",
        "warning_orange",
        "heatmap_light_0",
        "heatmap_light_1",
        "heatmap_light_2",
        "heatmap_light_3",
        "heatmap_light_4",
        "heatmap_dark_0",
        "heatmap_dark_1",
        "heatmap_dark_2",
        "heatmap_dark_3",
        "heatmap_dark_4",
    ];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct RawPalette {\n");
    for key in palette_keys {
        let _ = writeln!(out, "    pub {key}: [u8; 3],");
    }
    out.push_str("}\n\npub const RAW_PALETTE: RawPalette = RawPalette {\n");
    for key in palette_keys {
        let rgb = req_rgb(&primitives.palette, key, "primitives.json");
        let _ = writeln!(out, "    {key}: {},", fmt_rgb(rgb));
    }
    out.push_str("};\n\n");

    // Spacing
    let spacing_keys = ["0", "1", "2", "3", "4", "5", "6", "8", "10", "12", "16"];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct SpacingDp {\n");
    for key in spacing_keys {
        let _ = writeln!(out, "    pub s{key}: f32,");
    }
    out.push_str("}\n\npub const SPACING_DP: SpacingDp = SpacingDp {\n");
    for key in spacing_keys {
        let _ = writeln!(
            out,
            "    s{key}: {},",
            fmt_f32(req_f32(&primitives.spacing_dp, key, "spacing_dp"))
        );
    }
    out.push_str("};\n\n");

    // Dashboard metrics
    let dashboard_keys = [
        "bento_columns_expanded",
        "bento_columns_medium",
        "bento_columns_compact",
        "bento_gap",
        "section_gap",
        "stat_card_padding",
        "chart_bar_border",
        "chart_bar_gap",
        "chart_gridline_stroke",
        "sparkline_stroke",
        "sparkline_node_size",
        "heatmap_cell_size",
        "heatmap_cell_gap",
        "heatmap_cell_border",
        "table_row_height_comfortable",
        "table_row_height_compact",
        "progress_height_md",
        "progress_height_lg",
        "progress_segment_gap",
    ];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct DashboardDp {\n");
    for key in dashboard_keys {
        let _ = writeln!(out, "    pub {key}: f32,");
    }
    out.push_str("}\n\npub const DASHBOARD_DP: DashboardDp = DashboardDp {\n");
    for key in dashboard_keys {
        let _ = writeln!(
            out,
            "    {key}: {},",
            fmt_f32(req_f32(&primitives.dashboard_dp, key, "dashboard_dp"))
        );
    }
    out.push_str("};\n\n");

    // Border widths
    let border_keys = ["hairline", "thin", "standard", "strong", "heavy"];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct BorderWidthDp {\n");
    for key in border_keys {
        let _ = writeln!(out, "    pub {key}: f32,");
    }
    out.push_str("}\n\npub const BORDER_WIDTH_DP: BorderWidthDp = BorderWidthDp {\n");
    for key in border_keys {
        let _ = writeln!(
            out,
            "    {key}: {},",
            fmt_f32(req_f32(&primitives.border_width_dp, key, "border_width_dp"))
        );
    }
    out.push_str("};\n\n");

    // Radii
    let radius_keys = ["none", "pill"];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct RadiusDp {\n");
    for key in radius_keys {
        let _ = writeln!(out, "    pub {key}: f32,");
    }
    out.push_str("}\n\npub const RADIUS_DP: RadiusDp = RadiusDp {\n");
    for key in radius_keys {
        let _ = writeln!(
            out,
            "    {key}: {},",
            fmt_f32(req_f32(&primitives.radius_dp, key, "radius_dp"))
        );
    }
    out.push_str("};\n\n");

    // Shadow offsets
    let shadow_keys = [
        "tier_0",
        "tier_1",
        "tier_2",
        "tier_3",
        "tier_4",
        "gutter_min",
    ];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct ShadowOffsetDp {\n");
    for key in shadow_keys {
        let _ = writeln!(out, "    pub {key}: f32,");
    }
    out.push_str("}\n\npub const SHADOW_OFFSET_DP: ShadowOffsetDp = ShadowOffsetDp {\n");
    for key in shadow_keys {
        let _ = writeln!(
            out,
            "    {key}: {},",
            fmt_f32(req_f32(
                &primitives.shadow_offset_dp,
                key,
                "shadow_offset_dp"
            ))
        );
    }
    out.push_str("};\n\n");

    // Pattern geometry
    let pattern_keys = [
        "dot_grid_size",
        "dot_grid_spacing",
        "halftone_spacing",
        "hatch_angle_deg",
        "hatch_stroke",
        "hatch_spacing",
        "crosshatch_spacing",
    ];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct PatternDp {\n");
    for key in pattern_keys {
        let _ = writeln!(out, "    pub {key}: f32,");
    }
    out.push_str("}\n\npub const PATTERN_DP: PatternDp = PatternDp {\n");
    for key in pattern_keys {
        let _ = writeln!(
            out,
            "    {key}: {},",
            fmt_f32(req_f32(&primitives.pattern_dp, key, "pattern_dp"))
        );
    }
    out.push_str("};\n\n");

    // Typography families & scale
    let _ = writeln!(
        out,
        "pub const FONT_DISPLAY_STACK: &[&str] = {};",
        fmt_str_slice(&primitives.typography.font_display)
    );
    let _ = writeln!(
        out,
        "pub const FONT_BODY_STACK: &[&str] = {};",
        fmt_str_slice(&primitives.typography.font_body)
    );
    let _ = writeln!(
        out,
        "pub const FONT_MONO_STACK: &[&str] = {};\n",
        fmt_str_slice(&primitives.typography.font_mono)
    );

    let type_keys = [
        "kpi_hero",
        "kpi_md",
        "display",
        "heading_1",
        "heading_2",
        "body_md",
        "body_sm",
        "label_md",
        "label_sm",
        "mono_md",
        "micro_axis",
    ];
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct TypographyScale {\n");
    for key in type_keys {
        let _ = writeln!(out, "    pub {key}: TypeTokenSpec,");
    }
    out.push_str("}\n\npub const TYPOGRAPHY_SCALE: TypographyScale = TypographyScale {\n");
    for key in type_keys {
        emit_type_entry(&mut out, key, &primitives.typography.scale_dp);
    }
    out.push_str("};\n\n");

    // Raw semantic color struct
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct RawSemanticColors {\n");
    for (field, _) in SEMANTIC_COLOR_KEYS {
        let _ = writeln!(out, "    pub {field}: [u8; 3],");
    }
    out.push_str("}\n\n");

    // Light & Dark themes
    emit_theme_const(&mut out, "LIGHT_THEME", &light, "theme-light.json");
    emit_theme_const(&mut out, "DARK_THEME", &dark, "theme-dark.json");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be set"));
    let dest = out_dir.join("generated_tokens.rs");
    fs::write(&dest, out).expect("Failed to write generated_tokens.rs");
}
