//! `AppShell` — Root responsive application frame with procedural `DotGrid` GPU backdrop,
//! choreographed navigation (Sidebar / Icon Rail / Bottom Bar), keyed route isolation (zero
//! tab-switch ghosting), and `>= 8dp` shadow-guttered scrollable content slot with Neo-Brutalist
//! `12dp` bordered scrollbar.

use rune::{
    Anim, Color, Cursor, Drag, El, Phase, ScrollPos, ScrollSpec, Shape, Side, Tx, col, el, row,
    text,
};

use crate::controls::{apply_focus_ring, apply_inset_focus_ring};
use crate::snap::snap_dp;

/// Crisp `2dp` geometric chevron vector owned by `AppShell` collapse/expand chrome.
fn chrome_chevron(left: bool, color: Color, scale_factor: f32) -> El {
    let w = snap_dp(2.0, scale_factor);
    let pts = if left {
        vec![[10.0, 3.5], [5.5, 8.0], [10.0, 12.5]]
    } else {
        vec![[6.0, 3.5], [10.5, 8.0], [6.0, 12.5]]
    };
    el().size(14.0, 14.0)
        .shape(Shape::new().stroke(pts, w, color).view_box(16.0, 16.0))
}

/// Returns the navigation chrome background from the tokenized `surface.chrome` slot
/// (`#FFFFFF` Light Mode / `#121216` Dark Mode).
#[inline]
fn nav_chrome_fill(skin: &dyn Skin) -> Color {
    skin.colors().surface_chrome
}

use crate::elevation::{ElevationTier, ShadowPolarity};
use crate::press::{PressConfig, pressable_surface_native};
use crate::responsive::{NavChoreography, NavSurface};
use crate::scrollbar::{ScrollState, scroll_area, scroll_right_clearance_dp};
use crate::shaders::pattern_for_shader;
use crate::skin::{Skin, SurfaceShader, ThemeContext, tonal_hover_accent, tonal_hover_surface};
use crate::snap::{apply_inset_border, apply_inset_border_sides, shadow_gutter_dp};

/// Visual styling mode for sidebar and icon-rail navigation items inside [`app_shell_full`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavItemStyle {
    /// Default flat navigation items (`Tier 0`, `border.subtle` inactive stroke).
    #[default]
    Flat,
    /// Bordered tactile `Tier 1` buttons (`surface.card`, `border.strong`, `3dp` hard shadow bed,
    /// tonal hover only, inward `40ms` press slam). Active route sits flush (`Tier 0`).
    Tactile,
}

/// Width of the `Expanded` left sidebar in logical `dp`.
pub const SIDEBAR_WIDTH_DP: f32 = 240.0;

/// Minimum allowed width (`dp`) when drag-resizing the `Expanded` sidebar seam.
pub const SIDEBAR_MIN_WIDTH_DP: f32 = 180.0;

/// Maximum allowed width (`dp`) when drag-resizing the `Expanded` sidebar seam.
pub const SIDEBAR_MAX_WIDTH_DP: f32 = 340.0;

/// Clamps an expanded sidebar width strictly to `SIDEBAR_MIN_WIDTH_DP..=SIDEBAR_MAX_WIDTH_DP`.
#[inline]
pub fn clamp_sidebar_width_dp(width_dp: f32) -> f32 {
    if !width_dp.is_finite() {
        SIDEBAR_WIDTH_DP
    } else {
        width_dp.clamp(SIDEBAR_MIN_WIDTH_DP, SIDEBAR_MAX_WIDTH_DP)
    }
}

/// Width of the `Medium` slim icon rail in logical `dp`.
pub const RAIL_WIDTH_DP: f32 = 64.0;

/// Base height of the `Compact` bottom navigation bar (excluding safe-area bottom inset).
pub const BOTTOM_BAR_HEIGHT_DP: f32 = 64.0;

/// Single top-level navigation item passed once into [`app_shell`].
#[derive(Clone, Copy)]
pub struct NavItem<'a> {
    pub key: &'a str,
    pub label: &'a str,
    /// Crisp short glyph or geometric icon label displayed when no custom `icon_shape` is set.
    pub icon: &'a str,
    /// Optional `2dp` geometric Rune `Shape` renderer `(color, scale_factor) -> El`.
    pub icon_shape: Option<fn(Color, f32) -> El>,
    pub active: bool,
}

impl<'a> std::fmt::Debug for NavItem<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NavItem")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("icon", &self.icon)
            .field("active", &self.active)
            .finish()
    }
}

impl<'a> NavItem<'a> {
    pub const fn new(key: &'a str, label: &'a str, icon: &'a str, active: bool) -> Self {
        Self {
            key,
            label,
            icon,
            icon_shape: None,
            active,
        }
    }

    pub const fn with_shape(mut self, renderer: fn(Color, f32) -> El) -> Self {
        self.icon_shape = Some(renderer);
        self
    }

    fn render_icon(&self, fg: Color, t: &crate::tokens::TypographyScale, scale: f32) -> El {
        if let Some(renderer) = self.icon_shape {
            renderer(fg, scale)
        } else {
            text(self.icon)
                .font(t.mono_md.to_text_style())
                .color(fg)
        }
    }
}

/// Configuration for [`app_shell`].
pub struct AppShellConfig<'a> {
    pub title: Option<&'a str>,
    pub subtitle: Option<&'a str>,
    pub items: &'a [NavItem<'a>],
    pub choreography: NavChoreography,
    pub top_bar: Option<El>,
    pub content_key: &'static str,
    /// Unique route/tab key so switching tabs cleanly unmounts the outgoing subtree (zero
    /// ghosting / retained-paint bleeding).
    pub route_key: &'a str,
    pub scroll_state: ScrollState,
    pub shader_override: Option<SurfaceShader>,
    /// When `true` on `Expanded` viewports, collapses the left sidebar into the `64dp` Icon Rail.
    pub sidebar_collapsed: bool,
    /// Preferred width of the `Expanded` left sidebar (clamped to `180dp..=340dp`).
    pub sidebar_width_dp: f32,
    /// Visual style for sidebar and icon-rail navigation items (`Flat` default, `Tactile` opt-in).
    pub nav_item_style: NavItemStyle,
    /// Optional fixed height (`dp`, excluding `safe_area.top`) for the sidebar/rail brand header
    /// band so its bottom `border.strong` rule aligns pixel-for-pixel with an adjacent `TopBar`.
    pub header_height_dp: Option<f32>,
    /// Whether mounting a new `route_key` automatically calls `tx.scroll_to_y(content_key, 0.0)`.
    /// Defaults to `true`; disable when managing explicit scroll restoration (e.g. a back stack).
    pub reset_scroll_on_mount: bool,
}

impl<'a> AppShellConfig<'a> {
    pub const fn new(items: &'a [NavItem<'a>], choreography: NavChoreography) -> Self {
        Self {
            title: None,
            subtitle: None,
            items,
            choreography,
            top_bar: None,
            content_key: "app-shell-content",
            route_key: "route-default",
            scroll_state: ScrollState {
                offset_y: 0.0,
                max_y: 0.0,
                viewport_h: 0.0,
                content_h: 0.0,
                hovered: false,
                dragging: false,
            },
            shader_override: None,
            sidebar_collapsed: false,
            sidebar_width_dp: SIDEBAR_WIDTH_DP,
            nav_item_style: NavItemStyle::Flat,
            header_height_dp: None,
            reset_scroll_on_mount: true,
        }
    }

    pub const fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub const fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    pub fn top_bar(mut self, bar: El) -> Self {
        self.top_bar = Some(bar);
        self
    }

    pub const fn content_key(mut self, key: &'static str) -> Self {
        self.content_key = key;
        self
    }

    pub const fn route_key(mut self, key: &'a str) -> Self {
        self.route_key = key;
        self
    }

    pub const fn scroll_state(mut self, state: ScrollState) -> Self {
        self.scroll_state = state;
        self
    }

    pub const fn shader(mut self, shader: SurfaceShader) -> Self {
        self.shader_override = Some(shader);
        self
    }

    pub const fn sidebar_collapsed(mut self, collapsed: bool) -> Self {
        self.sidebar_collapsed = collapsed;
        self
    }

    pub const fn sidebar_width_dp(mut self, width_dp: f32) -> Self {
        self.sidebar_width_dp = width_dp;
        self
    }

    pub const fn nav_item_style(mut self, style: NavItemStyle) -> Self {
        self.nav_item_style = style;
        self
    }

    pub const fn header_height_dp(mut self, height_dp: f32) -> Self {
        self.header_height_dp = Some(height_dp);
        self
    }

    pub const fn reset_scroll_on_mount(mut self, reset: bool) -> Self {
        self.reset_scroll_on_mount = reset;
        self
    }
}

fn build_sidebar<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: &AppShellConfig<'_>,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_toggle_collapse: Option<impl Fn(&mut S, &mut Tx) + 'static>,
    on_resize_sidebar: Option<impl Fn(&mut S, f32, &mut Tx) + 'static>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let vis = cfg.choreography.visibility_factor();
    let target_w = clamp_sidebar_width_dp(cfg.sidebar_width_dp);
    let visible_w = (target_w * vis).max(0.0);

    let nav_bg = nav_chrome_fill(skin);
    let is_tactile = cfg.nav_item_style == NavItemStyle::Tactile;
    let item_gap = if is_tactile { 10.0 } else { sp.s2 };
    let unified_header = cfg.header_height_dp.filter(|h| h.is_finite() && *h > 0.0);

    // Inner panel stays fixed at target_w and fully populated on frame 0 so returning from
    // Compact -> Expanded never flashes an empty placeholder rectangle.
    let mut inner = col()
        .key("nav-sidebar-inner")
        .w(target_w)
        .h_full()
        .fill(nav_bg);
    if unified_header.is_none() {
        inner = inner
            .pt(sp.s5 + ctx.safe_area.top)
            .pb(sp.s5 + ctx.safe_area.bottom)
            .pl(sp.s4 + ctx.safe_area.left)
            .pr(sp.s4)
            .gap(item_gap);
    }

    if cfg.title.is_some() || on_toggle_collapse.is_some() || unified_header.is_some() {
        let mut title_col = col().grow(1.0).min_w(0.0).gap(2.0);
        if let Some(title) = cfg.title {
            title_col = title_col.child(
                text(title)
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            );
        }
        if let Some(sub) = cfg.subtitle {
            title_col = title_col.child(
                text(t.label_sm.format_text(sub))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            );
        }
        let mut brand_row = row().key("nav-brand").w_full().gap(8.0).center_y();
        if let Some(hh) = unified_header {
            brand_row = brand_row
                .h(hh + ctx.safe_area.top)
                .pt(ctx.safe_area.top)
                .pl(sp.s4 + ctx.safe_area.left)
                .pr(sp.s4)
                .child(title_col);
        } else {
            brand_row = brand_row.pb(sp.s3).child(title_col);
        }
        if let Some(toggle_cb) = on_toggle_collapse {
            let toggle_btn = apply_focus_ring(
                el().key("nav-collapse-btn")
                    .role("button")
                    .label("Collapse sidebar")
                    .help("Collapse sidebar")
                    .help_side(Side::Right)
                    .press_group()
                    .focusable(true)
                    .press_on_return()
                    .min_w(ctx.min_hit_target_dp().max(28.0))
                    .min_h(ctx.min_hit_target_dp().max(28.0))
                    .center()
                    .cursor(Cursor::Pointer)
                    .on_press(toggle_cb)
                    .child(apply_inset_border(
                        el().group_press()
                            .press_offset(1.0, 1.0)
                            .size(28.0, 28.0)
                            .center()
                            .fill(c.surface_card)
                            .hover(tonal_hover_surface(skin))
                            .child(chrome_chevron(true, c.text_primary, ctx.scale_factor)),
                        b.standard,
                        c.border_strong,
                        ctx.scale_factor,
                    )),
                skin,
                ctx.scale_factor,
            );
            brand_row = brand_row.child(toggle_btn);
        }
        brand_row = apply_inset_border_sides(
            brand_row,
            [0.0, 0.0, b.strong, 0.0],
            c.border_strong,
            ctx.scale_factor,
        );
        inner = inner.child(
            apply_inset_border_sides(
                brand_row,
                [0.0, 0.0, b.strong, 0.0],
                c.border_strong,
                ctx.scale_factor,
            )
            .shrink_by(0.0),
        );
    }

    let tactile_bottom = if is_tactile { 6.0 } else { 0.0 };
    let mut list_container = if unified_header.is_some() {
        col()
            .w_full()
            .pt(sp.s3)
            .pb(sp.s5 + ctx.safe_area.bottom + tactile_bottom)
            .pl(sp.s4 + ctx.safe_area.left)
            .pr(sp.s4)
            .gap(item_gap)
    } else {
        col()
            .w_full()
            .pb(tactile_bottom)
            .gap(item_gap)
    };

    for (idx, item) in cfg.items.iter().enumerate() {
        let handler = on_select.clone();
        let btn = if is_tactile {
            let (fill, fg, hover_fill, press_fill, tier, polarity) = if item.active {
                (
                    c.accent_primary,
                    c.text_on_accent,
                    tonal_hover_accent(skin),
                    tonal_hover_accent(skin),
                    ElevationTier::Tier0,
                    ShadowPolarity::Accent,
                )
            } else {
                (
                    c.surface_card,
                    c.text_primary,
                    tonal_hover_surface(skin),
                    c.surface_subtle,
                    ElevationTier::Tier1,
                    ShadowPolarity::Neutral,
                )
            };
            let mut face = row()
                .w_full()
                .min_h(ctx.min_hit_target_dp().max(44.0))
                .px(sp.s3)
                .gap(sp.s3)
                .center_y()
                .fill(fill)
                .press_fill(press_fill)
                .child(item.render_icon(fg, t, ctx.scale_factor))
                .child(
                    el().grow(1.0).min_w(0.0).clip_x().child(
                        text(item.label)
                            .single_line()
                            .font(t.label_md.to_text_style())
                            .color(fg),
                    ),
                );
            if ctx.allow_hover_lift() {
                face = face.group_fill(hover_fill);
            }
            let bordered = apply_inset_border(face, b.strong, c.border_strong, ctx.scale_factor);
            let wrapped = pressable_surface_native(
                skin,
                ctx,
                PressConfig::new(item.key)
                    .label(item.label)
                    .tier(tier)
                    .polarity(polarity),
                bordered,
                move |s: &mut S, tx: &mut Tx| handler(s, idx, tx),
            );
            apply_focus_ring(wrapped.w_full(), skin, ctx.scale_factor)
        } else {
            // Per v3.2 spec (`foundations/elevation-and-layers.md`): docked nav frame is flat
            // (`2.5dp` seam border) and active nav item sits flush (`Tier 0`, matching latched Tabs).
            let (fill, fg, border_c) = if item.active {
                (c.accent_primary, c.text_on_accent, c.border_strong)
            } else {
                (nav_bg, c.text_primary, c.border_subtle)
            };
            let face = apply_inset_border(
                row()
                    .group_press()
                    .press_offset(1.5, 1.5)
                    .w_full()
                    .min_h(ctx.min_hit_target_dp().max(40.0))
                    .px(sp.s3)
                    .gap(sp.s3)
                    .center_y()
                    .fill(fill)
                    .hover(if item.active {
                        tonal_hover_accent(skin)
                    } else {
                        tonal_hover_surface(skin)
                    })
                    .press_fill(if item.active {
                        tonal_hover_accent(skin)
                    } else {
                        c.surface_subtle
                    })
                    .child(item.render_icon(fg, t, ctx.scale_factor))
                    .child(
                        el().grow(1.0).min_w(0.0).clip_x().child(
                            text(item.label)
                                .single_line()
                                .font(t.label_md.to_text_style())
                                .color(fg),
                        ),
                    ),
                if item.active { b.strong } else { b.thin },
                border_c,
                ctx.scale_factor,
            );
            apply_focus_ring(
                el().key(item.key)
                    .role("button")
                    .label(item.label)
                    .press_group()
                    .focusable(true)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .w_full()
                    .on_press(move |s: &mut S, tx: &mut Tx| handler(s, idx, tx))
                    .child(face),
                skin,
                ctx.scale_factor,
            )
        };
        list_container = list_container.child(btn);
    }
    inner = inner.child(
        el().key("nav-sidebar-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .shrink()
            .clip_y()
            .scroll(ScrollSpec { stick_bottom: false })
            .child(list_container),
    );

    let seam = apply_inset_border_sides(
        el().key("nav-sidebar-seam")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert(),
        [0.0, b.strong, 0.0, 0.0],
        c.border_strong,
        ctx.scale_factor,
    );
    let mut sidebar = el()
        .key("nav-sidebar")
        .w(visible_w)
        .h_full()
        .clip_x()
        .fill(nav_bg)
        .child(inner)
        .child(seam);

    if let Some(resize_cb) = on_resize_sidebar {
        let handle = el()
            .key("nav-sidebar-resize")
            .role("separator")
            .label("Resize sidebar")
            .pin(None, Some(0.0), Some(0.0), Some(0.0))
            .w(8.0)
            .cursor(Cursor::ResizeColumn)
            .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
                if matches!(drag.phase, Phase::Down) {
                    drag.data = target_w;
                }
                let active = matches!(drag.phase, Phase::Down | Phase::Move)
                    && !drag.cancelled
                    && !drag.escaped;
                tx.set_cursor(if active {
                    Some(Cursor::ResizeColumn)
                } else {
                    None
                });
                let next_w = if drag.cancelled || drag.escaped {
                    clamp_sidebar_width_dp(drag.data)
                } else {
                    clamp_sidebar_width_dp(drag.data + drag.dx)
                };
                resize_cb(s, next_w, tx);
            });
        sidebar = sidebar.child(handle);
    }
    sidebar
}

fn build_rail<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: &AppShellConfig<'_>,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_toggle_collapse: Option<impl Fn(&mut S, &mut Tx) + 'static>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let vis = cfg.choreography.visibility_factor();
    let visible_w = (RAIL_WIDTH_DP * vis).max(0.0);

    let nav_bg = nav_chrome_fill(skin);
    let is_tactile = cfg.nav_item_style == NavItemStyle::Tactile;
    let item_gap = if is_tactile { 10.0 } else { sp.s2 };
    let unified_header = cfg.header_height_dp.filter(|h| h.is_finite() && *h > 0.0);

    let mut inner = col()
        .key("nav-rail-inner")
        .w(RAIL_WIDTH_DP)
        .h_full()
        .items_center()
        .fill(nav_bg);
    if unified_header.is_none() {
        inner = inner
            .pt(sp.s4 + ctx.safe_area.top)
            .pb(sp.s4 + ctx.safe_area.bottom)
            .gap(item_gap);
    }

    let expand_btn = on_toggle_collapse.map(|toggle_cb| {
        apply_focus_ring(
            el().key("nav-expand-btn")
                .role("button")
                .label("Expand sidebar")
                .help("Expand sidebar")
                .help_side(Side::Right)
                .press_group()
                .focusable(true)
                .press_on_return()
                .min_w(ctx.min_hit_target_dp().max(44.0))
                .min_h(ctx.min_hit_target_dp().max(32.0))
                .center()
                .cursor(Cursor::Pointer)
                .on_press(toggle_cb)
                .child(apply_inset_border(
                    el().group_press()
                        .press_offset(1.0, 1.0)
                        .size(44.0, 32.0)
                        .center()
                        .fill(c.surface_card)
                        .hover(tonal_hover_surface(skin))
                        .child(chrome_chevron(false, c.text_primary, ctx.scale_factor)),
                    b.standard,
                    c.border_strong,
                    ctx.scale_factor,
                )),
            skin,
            ctx.scale_factor,
        )
    });

    if let Some(hh) = unified_header {
        let mut header_band = el()
            .key("nav-rail-brand")
            .w_full()
            .h(hh + ctx.safe_area.top)
            .pt(ctx.safe_area.top)
            .center();
        if let Some(btn) = expand_btn {
            header_band = header_band.child(btn);
        } else if let Some(initial) = cfg.title.and_then(|s| s.chars().next()) {
            let mark = apply_inset_border(
                el().size(36.0, 36.0)
                    .center()
                    .fill(c.accent_primary)
                    .child(
                        text(initial.to_string())
                            .font(t.heading_2.to_text_style())
                            .color(c.text_on_accent),
                    ),
                b.standard,
                c.border_strong,
                ctx.scale_factor,
            );
            header_band = header_band.child(mark);
        }
        inner = inner.child(
            apply_inset_border_sides(
                header_band,
                [0.0, 0.0, b.strong, 0.0],
                c.border_strong,
                ctx.scale_factor,
            )
            .shrink_by(0.0),
        );
    } else if let Some(btn) = expand_btn {
        inner = inner.child(btn.shrink_by(0.0));
    }

    let tactile_bottom = if is_tactile { 6.0 } else { 0.0 };
    let mut rail_items = if unified_header.is_some() {
        col()
            .w_full()
            .pt(sp.s3)
            .pb(sp.s4 + ctx.safe_area.bottom + tactile_bottom)
            .items_center()
            .gap(item_gap)
    } else {
        col()
            .w_full()
            .pb(tactile_bottom)
            .items_center()
            .gap(item_gap)
    };

    for (idx, item) in cfg.items.iter().enumerate() {
        let handler = on_select.clone();
        let btn = if is_tactile {
            let (fill, fg, hover_fill, press_fill, tier, polarity) = if item.active {
                (
                    c.accent_primary,
                    c.text_on_accent,
                    tonal_hover_accent(skin),
                    tonal_hover_accent(skin),
                    ElevationTier::Tier0,
                    ShadowPolarity::Accent,
                )
            } else {
                (
                    c.surface_card,
                    c.text_primary,
                    tonal_hover_surface(skin),
                    c.surface_subtle,
                    ElevationTier::Tier1,
                    ShadowPolarity::Neutral,
                )
            };
            let mut face = el()
                .size(44.0, 44.0)
                .center()
                .fill(fill)
                .press_fill(press_fill)
                .child(item.render_icon(fg, t, ctx.scale_factor));
            if ctx.allow_hover_lift() {
                face = face.group_fill(hover_fill);
            }
            let bordered = apply_inset_border(face, b.strong, c.border_strong, ctx.scale_factor);
            let wrapped = pressable_surface_native(
                skin,
                ctx,
                PressConfig::new(item.key)
                    .label(item.label)
                    .tier(tier)
                    .polarity(polarity),
                bordered,
                move |s: &mut S, tx: &mut Tx| handler(s, idx, tx),
            )
            .help(item.label)
            .help_side(Side::Right);
            apply_focus_ring(wrapped, skin, ctx.scale_factor)
        } else {
            let (fill, fg, border_c) = if item.active {
                (c.accent_primary, c.text_on_accent, c.border_strong)
            } else {
                (nav_bg, c.text_primary, c.border_subtle)
            };
            let face = apply_inset_border(
                el().group_press()
                    .press_offset(1.5, 1.5)
                    .size(44.0, 44.0)
                    .center()
                    .fill(fill)
                    .hover(if item.active {
                        tonal_hover_accent(skin)
                    } else {
                        tonal_hover_surface(skin)
                    })
                    .child(item.render_icon(fg, t, ctx.scale_factor)),
                if item.active { b.strong } else { b.thin },
                border_c,
                ctx.scale_factor,
            );
            apply_focus_ring(
                el().key(item.key)
                    .role("button")
                    .label(item.label)
                    .help(item.label)
                    .help_side(Side::Right)
                    .press_group()
                    .focusable(true)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut S, tx: &mut Tx| handler(s, idx, tx))
                    .child(face),
                skin,
                ctx.scale_factor,
            )
        };
        rail_items = rail_items.child(btn.shrink_by(0.0));
    }
    inner = inner.child(
        el().key("nav-rail-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .shrink()
            .clip_y()
            .scroll(ScrollSpec { stick_bottom: false })
            .child(rail_items),
    );

    let seam = apply_inset_border_sides(
        el().key("nav-rail-seam")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert(),
        [0.0, b.strong, 0.0, 0.0],
        c.border_strong,
        ctx.scale_factor,
    );
    el().key("nav-rail")
        .w(visible_w)
        .h_full()
        .clip_x()
        .fill(nav_bg)
        .child(inner)
        .child(seam)
}

fn build_bottom_bar<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: &AppShellConfig<'_>,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let safe_bottom = ctx.safe_area.bottom;
    let total_h = BOTTOM_BAR_HEIGHT_DP + safe_bottom;
    let vis = cfg.choreography.visibility_factor();
    let visible_h = (total_h * vis).max(0.0);

    let nav_bg = nav_chrome_fill(skin);
    let mut inner = row()
        .key("nav-bottom-inner")
        .w_full()
        .h(total_h)
        .pb(safe_bottom)
        .px(sp.s2)
        .gap(sp.s1)
        .items_center()
        .justify_between()
        .fill(nav_bg);

    for (idx, item) in cfg.items.iter().enumerate() {
        let handler = on_select.clone();
        let (fill, fg, border_c) = if item.active {
            (c.accent_primary, c.text_on_accent, c.border_strong)
        } else {
            (nav_bg, c.text_primary, c.border_subtle)
        };
        let face = apply_inset_border(
            col()
                .group_press()
                .press_offset(1.0, 1.0)
                .w_full()
                .min_h(48.0)
                .center()
                .gap(2.0)
                .fill(fill)
                .hover(if item.active {
                    tonal_hover_accent(skin)
                } else {
                    tonal_hover_surface(skin)
                })
                .child(item.render_icon(fg, t, ctx.scale_factor))
                .child(
                    text(t.micro_axis.format_text(item.label))
                        .font(t.micro_axis.to_text_style())
                        .color(fg),
                ),
            if item.active { b.standard } else { b.hairline },
            border_c,
            ctx.scale_factor,
        );
        let btn = apply_inset_focus_ring(
            el().key(item.key)
                .role("button")
                .label(item.label)
                .press_group()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .grow(1.0)
                .on_press(move |s: &mut S, tx: &mut Tx| handler(s, idx, tx))
                .child(face),
            skin,
            ctx.scale_factor,
        );
        inner = inner.child(btn);
    }

    let seam = apply_inset_border_sides(
        el().key("nav-bottom-seam")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert(),
        [b.strong, 0.0, 0.0, 0.0],
        c.border_strong,
        ctx.scale_factor,
    );
    el().key("nav-bottom-bar")
        .w_full()
        .h(visible_h)
        .clip_y()
        .fill(nav_bg)
        .child(inner)
        .child(seam)
}

/// Full-featured `AppShell` with manual sidebar collapse (`Expanded <-> Rail`), optional seam
/// drag-resize (`180dp..=340dp`, `Cursor::ResizeColumn`), procedural `DotGrid` GPU backdrop,
/// keyed instant route isolation, and `12dp` Neo-Brutalist overlay scrollbar.
#[allow(clippy::too_many_arguments)]
pub fn app_shell_full<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    mut cfg: AppShellConfig<'_>,
    content: El,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_scroll_pos: impl Fn(&mut S, ScrollPos, &mut Tx) + 'static,
    on_scrollbar_ui: impl Fn(&mut S, bool, bool, &mut Tx) + Clone + 'static,
    on_toggle_collapse: Option<impl Fn(&mut S, &mut Tx) + 'static>,
    on_resize_sidebar: Option<impl Fn(&mut S, f32, &mut Tx) + 'static>,
) -> El {
    let c = skin.colors();
    let sp = skin.spacing();
    let gutter = shadow_gutter_dp(skin, ElevationTier::Tier2).max(sp.s4);

    let bg_shader = cfg.shader_override.unwrap_or_else(|| skin.surface_shader());
    let backdrop = pattern_for_shader(bg_shader, skin);

    // Keying the route wrapper inside an `instant_changes` + `Anim::INSTANT` exit slot guarantees
    // 100% opaque, zero-crossfade tab swaps with zero double-exposure ghosting, and `on_mount`
    // resets the scroll container automatically without app-level wiring.
    let content_key = cfg.content_key;
    let right_pad = scroll_right_clearance_dp(gutter) + ctx.safe_area.right;
    let content_safe_top = if cfg.top_bar.is_some() {
        0.0
    } else {
        ctx.safe_area.top
    };
    let mut keyed_content = col()
        .key(cfg.route_key)
        .w_full()
        .pt(gutter + content_safe_top)
        .pl(gutter)
        .pr(right_pad)
        .pb(gutter);
    if cfg.reset_scroll_on_mount {
        keyed_content = keyed_content.on_mount(move |_s: &mut S, tx: &mut Tx| {
            tx.scroll_to_y(content_key, 0.0);
        });
    }
    keyed_content = keyed_content.child(content);

    let route_slot = col()
        .key("app-shell-route-slot")
        .w_full()
        .instant_changes()
        .child_exit_motion(Anim::INSTANT)
        .child_exit_opacity_motion(Anim::INSTANT)
        .child(keyed_content);

    let scroll_viewport = scroll_area(
        skin,
        ctx,
        cfg.content_key,
        cfg.scroll_state,
        route_slot,
        on_scroll_pos,
        on_scrollbar_ui,
    );

    let mut content_column = col().grow(1.0).min_w(0.0).min_h(0.0).h_full();
    if let Some(bar) = cfg.top_bar.take() {
        content_column = content_column.child(bar);
    }
    content_column = content_column.child(scroll_viewport);

    if cfg.choreography.target != cfg.choreography.active && !cfg.choreography.is_animating() {
        cfg.choreography.active = cfg.choreography.target;
    }
    let visible = match cfg.choreography.visible_surface() {
        NavSurface::Sidebar if cfg.sidebar_collapsed => NavSurface::Rail,
        other => other,
    };
    let shell_layout = match visible {
        NavSurface::Sidebar => row()
            .key("shell-row")
            .w_full()
            .h_full()
            .child(build_sidebar(
                skin,
                ctx,
                &cfg,
                on_select,
                on_toggle_collapse,
                on_resize_sidebar,
            ))
            .child(content_column),
        NavSurface::Rail => row()
            .key("shell-row")
            .w_full()
            .h_full()
            .child(build_rail(skin, ctx, &cfg, on_select, on_toggle_collapse))
            .child(content_column),
        NavSurface::BottomBar => col()
            .key("shell-col")
            .w_full()
            .h_full()
            .child(content_column)
            .child(build_bottom_bar(skin, ctx, &cfg, on_select)),
    };

    let mut root = el().w_full().h_full().fill(c.surface_canvas);
    if let Some(layer) = backdrop {
        root = root.child(layer);
    }
    root.child(shell_layout)
}

/// Builds the responsive `AppShell` frame with:
/// - Procedural `DotGrid` GPU backdrop
/// - Exactly one active nav surface (zero overlap during transitions)
/// - Keyed route container (`cfg.route_key`) preventing tab-switch ghosting
/// - Chunky `12dp` Neo-Brutalist scrollbar rail when content overflows
pub fn app_shell_with_scroll<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: AppShellConfig<'_>,
    content: El,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    on_scroll_pos: impl Fn(&mut S, ScrollPos, &mut Tx) + 'static,
    on_scrollbar_ui: impl Fn(&mut S, bool, bool, &mut Tx) + Clone + 'static,
) -> El {
    app_shell_full(
        skin,
        ctx,
        cfg,
        content,
        on_select,
        on_scroll_pos,
        on_scrollbar_ui,
        Option::<fn(&mut S, &mut Tx)>::None,
        Option::<fn(&mut S, f32, &mut Tx)>::None,
    )
}

/// Convenience wrapper for callers that don't store scrollbar state.
pub fn app_shell<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    cfg: AppShellConfig<'_>,
    content: El,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> El {
    app_shell_with_scroll(
        skin,
        ctx,
        cfg,
        content,
        on_select,
        |_, _, _| {},
        |_, _, _, _| {},
    )
}
