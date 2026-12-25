# Agent Instructions — Neo-Brutalism v3.2 Rune App

This app uses `neo_brutalism_rune` (Neo-Brutalism v3.2 on Rune) for all UI, layout, typography, shaders, and motion.

## Required Workflow
1. **Plan from the catalog first:** Before writing or editing UI code, read `COMPONENT_CATALOG.md` from `neo_brutalism_rune` and present a brief screen-by-screen component blueprint (listing which `AppShell`, `BentoGrid`, card, input, overlay, and dashboard widgets you will reuse).
2. **Match existing screens on follow-up features:** When adding features or views later, mirror the existing app's route structure, `route_key` conventions, shortcut bindings (`on_key_capture`), state helpers, and spacing patterns.
3. **Promote new reusable widgets to the library:** If a feature genuinely needs a reusable widget not in `COMPONENT_CATALOG.md`, add it to `crates/neo_brutalism_rune/` (with unit/Runtime tests and catalog entry) instead of hacking one-off custom chrome inside this app.

## Non-Negotiable Rules
- **Zero hardcoded styling:** Never hardcode hex colors, border widths, radii, font names, or shadow offsets in app code. Consume `neo_brutalism_rune` widgets and `skin` tokens (`skin.colors()`, `skin.spacing()`, `skin.border_widths()`, `skin.typography()`) exclusively.
- **No soft effects:** Never add rounded corners, drop-shadow blur, gradients, `truncate_fade()`, or `opacity: 0.5` disabled states. Use `.wrap()` or `.single_line().clip_x()` for overflow and `disabled` flags (diagonal WGSL hatch) for unavailable controls.
- **Shell & performance defaults:**
  - Wrap `AppSpec` with `configure_app_fonts(...)`.
  - Borrow `NeoBrutalismTheme::preset_for_mode(ctx.mode)` inside `view()`.
  - Call `chor.sync_for_view(bp, ctx.reduced_motion)` so narrow cold launches snap cleanly.
  - Mount dialogs/sheets/palettes/toasts inside `overlay_host(shell, overlays)` using `*_with_return` for `Escape` focus return, and pause any `marquee_with_pause` while an overlay is open.
- **Global shortcuts:** Bind `Ctrl+K` (`is_command_palette_shortcut`) and `Alt+<ch>` (`is_alt_shortcut`) inside `App::on_key_capture` — never advertise unbound keys or bare single-character shortcuts next to text inputs.
- **80 / 15 / 5 restraint:** Keep ~80% neutral surfaces, ~15% structural ink/borders, ~5% accent chroma (at most **1** `AccentHero` `StatCard` per screen).
- **Verify:** After UI changes, run `cargo test` and verify desktop + `320dp` compact states (Light & Dark Mode) before finishing.
