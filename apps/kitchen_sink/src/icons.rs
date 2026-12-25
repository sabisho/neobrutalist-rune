//! Crisp `2dp` geometric Rune `Shape` icons used strictly by the Kitchen Sink demo app.

use neo_brutalism_rune::snap_dp;
use rune::{Color, El, Shape, el};

fn icon_box(shape: Shape) -> El {
    el().size(16.0, 16.0).shape(shape.view_box(16.0, 16.0))
}

fn rect_pts(x: f32, y: f32, w: f32, h: f32) -> Vec<[f32; 2]> {
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]]
}

/// 2x2 Bento grid glyph for the Dashboard route.
pub fn dashboard(color: Color, scale: f32) -> El {
    let w = snap_dp(1.75, scale);
    icon_box(
        Shape::new()
            .stroke(rect_pts(2.0, 2.0, 4.75, 4.75), w, color)
            .stroke(rect_pts(9.25, 2.0, 4.75, 4.75), w, color)
            .stroke(rect_pts(2.0, 9.25, 4.75, 4.75), w, color)
            .stroke(rect_pts(9.25, 9.25, 4.75, 4.75), w, color),
    )
}

/// Sliders glyph for the Controls & Inputs route.
pub fn controls(color: Color, scale: f32) -> El {
    let w = snap_dp(1.75, scale);
    icon_box(
        Shape::new()
            .stroke(vec![[2.0, 4.5], [14.0, 4.5]], w, color)
            .stroke(rect_pts(4.5, 2.5, 3.0, 4.0), w, color)
            .stroke(vec![[2.0, 11.5], [14.0, 11.5]], w, color)
            .stroke(rect_pts(9.0, 9.5, 3.0, 4.0), w, color),
    )
}

/// Layered cards glyph for the Overlays & Display route.
pub fn display(color: Color, scale: f32) -> El {
    let w = snap_dp(1.75, scale);
    icon_box(
        Shape::new()
            .stroke(rect_pts(2.0, 2.5, 9.5, 8.0), w, color)
            .stroke(vec![[5.0, 13.5], [14.0, 13.5], [14.0, 5.5]], w, color),
    )
}

/// Calendar glyph for the DatePicker & Pagination route.
pub fn dates(color: Color, scale: f32) -> El {
    let w = snap_dp(1.75, scale);
    icon_box(
        Shape::new()
            .stroke(rect_pts(2.0, 3.5, 12.0, 10.5), w, color)
            .stroke(vec![[2.0, 7.0], [14.0, 7.0]], w, color)
            .stroke(vec![[5.0, 1.5], [5.0, 4.5]], w, color)
            .stroke(vec![[11.0, 1.5], [11.0, 4.5]], w, color),
    )
}
