# neo_brutalism_rune

A **Neo-Brutalism v3.2** native GPU UI design system library for Rust built on [`anomalyco/rune`](https://github.com/anomalyco/rune) (pinned to `fe9b5cf`).

Self-contained for Cargo Git dependencies — includes bundled SIL OFL 1.1 fonts, in-crate design tokens, single-pass WGSL procedural shaders, full keyboard interaction contracts, and a kitchen-sink demo app.

## Highlights

- **Strict Neo-Brutalism v3.2 Aesthetics:** `0dp` corners, physical-pixel-snapped `2.5dp` borders, solid `0dp`-blur hard offset shadows across 5 elevation tiers, opaque `surface.range_tint` (`#B3F7FF` Light / `#2F4A52` Dark), and instant zero-bounce mechanical press physics (`40ms` slam / `60ms` release, `0ms` under Reduced Motion).
- **Light & Warm-Stone Dark Mode:** Light Mode (`#F4F4F0` paper canvas, `#000000` ink, `#FFE600` acid yellow) and Dark Mode (`#16161A` void charcoal, `#827F77` warm-stone `border == shadow` ink, `#E5C947` yellow).
- **Single-Pass Procedural WGSL Shaders:** Cached `DotGrid`, `Hatch`, `CrossHatch`, and `Halftone` scrim shaders via `El::shader` — zero multi-quad pattern spam.
- **31+ Responsive Widgets & Dashboard Suite:** `AppShell` (`Sidebar` → `Rail` → `BottomBar` with `±20dp` hysteresis and non-overlapping transitions), `BentoGrid` (`12 → 6 → 1`), inputs, floating top-layer `Dropdown` & redesigned tiled `DatePicker`, content-hugging `Modal`/`BottomSheet`/`CommandPalette` (`Ctrl+K`), `StatCard`, `BarChart`, `Sparkline`, `ActivityHeatmap`, `DataTable`, `Pagination`, `Toast`, `Tabs`, `Accordion`, `Marquee`, and more.
- **Self-Contained Tokens & Fonts:** `crates/neo_brutalism_rune/tokens/*.json` bundles the spec tokens inside the crate so Git checkouts build standalone (with optional `NEOBRUTALISM_SPEC_DIR` override and local sibling-spec drift warning). Fonts (`Space Grotesk`, `Public Sans`, `JetBrains Mono`) are embedded with full SIL OFL 1.1 license files.
- **Performance & Accessibility:** `LazyLock`-cached theme presets (`NeoBrutalismTheme::preset_for_mode`), pausable compositor `Marquee` (`marquee_with_pause`), modal focus trapping, `focus_return` on `Escape`, inset focus rings inside clipped containers, and diagonal WGSL hatch for disabled states (never `opacity: 0.5`).

## Using as a Cargo Git Dependency

Add `rune` (matching the pinned revision) and `neo_brutalism_rune` to your app's `Cargo.toml`:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
neo_brutalism_rune = { git = "https://github.com/sabisho/neobrutalist-rune.git", tag = "v1.0.0" }
```

Minimal app wiring:

```rust
use neo_brutalism_rune::{
    NeoBrutalismTheme, ThemeContext, configure_app_fonts, overlay_host,
};
use rune::{App, AppSpec, Cx, El};

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let ctx = ThemeContext::from_cx(cx, state.mode_override, state.density, state.reduced_motion);
    let skin = NeoBrutalismTheme::preset_for_mode(ctx.mode); // zero per-frame allocation
    let mut chor = state.choreography;
    chor.sync_for_view(bp, ctx.reduced_motion); // snaps cleanly on narrow cold launch

    let shell = /* app_shell_full(skin, ctx, cfg, content, ...) */;
    overlay_host(shell, overlays)
}

fn main() {
    let spec = configure_app_fonts(AppSpec::new("My App", (1280.0, 800.0), State::default, view));
    App::new(spec).on_key_capture(on_key_capture).run();
}
```

> See [`COMPONENT_CATALOG.md`](./COMPONENT_CATALOG.md) for the complete lookup table and [`APP_AGENTS_TEMPLATE.md`](./APP_AGENTS_TEMPLATE.md) for a drop-in `AGENTS.md` template for building new apps consistently.

## Development & Verification

If you use [devenv](https://devenv.sh/) / Nix, enter the environment first (`devenv shell`).

```bash
# Run all library, runtime, and kitchen_sink tests (43 tests total)
cargo test --workspace

# Run the Kitchen Sink demo app
cargo run --release -p kitchen_sink

# Capture headless offscreen PNG snapshots (debug binary; release disables devtools flags)
cargo build -p kitchen_sink
./target/debug/kitchen_sink --snap out.png --scene dates --size 1280x800 --at 0.2
```

## Repository Layout

| Path | Description |
|---|---|
| `crates/neo_brutalism_rune/` | Design system library crate (widgets, shaders, layout, tokens, bundled fonts) |
| `crates/neo_brutalism_rune/tokens/` | In-crate `primitives.json`, `theme-light.json`, `theme-dark.json` |
| `crates/neo_brutalism_rune/assets/fonts/` | Bundled SIL OFL 1.1 fonts & license texts |
| `apps/kitchen_sink/` | Interactive 4-tab showcase & headless `Runtime` integration test harness |
| `COMPONENT_CATALOG.md` | Concise 1-page component & layout lookup table |
| `APP_AGENTS_TEMPLATE.md` | Copy-paste `AGENTS.md` instructions for downstream apps |

## Customizing Tokens

Default builds read `crates/neo_brutalism_rune/tokens/*.json` automatically. To build against a custom spec directory, set:

```bash
NEOBRUTALISM_SPEC_DIR=/path/to/neo-brutalism-spec cargo build
```

When co-developing alongside a sibling `../neo-brutalism-spec/tokens/` directory, `build.rs` emits a `cargo:warning=` if any bundled JSON differs from the sibling copy.

## License

- Library & demo source code: **MIT**
- Bundled fonts (`Space Grotesk`, `Public Sans`, `JetBrains Mono`): **SIL Open Font License 1.1** (see `crates/neo_brutalism_rune/assets/fonts/OFL-*.txt`)
