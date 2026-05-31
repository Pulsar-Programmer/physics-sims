//! Shared 2D-plane machinery for the Desmos-style labs: a world<->screen
//! transform, pan (drag) + cursor-anchored zoom (scroll), and grid/axis drawing.
//! Used by both the Projectile Lab and the Electrostatics Lab.

use bevy_egui::egui;

/// World <-> screen transform. `center` is the world point shown at `center_px`,
/// `scale` is pixels per world unit (y is flipped so +y is up).
pub struct Plot {
    pub center: egui::Vec2,
    pub scale: f32,
    pub center_px: egui::Pos2,
}

impl Plot {
    pub fn w2s(&self, wx: f32, wy: f32) -> egui::Pos2 {
        egui::pos2(
            self.center_px.x + (wx - self.center.x) * self.scale,
            self.center_px.y - (wy - self.center.y) * self.scale,
        )
    }
    pub fn s2w(&self, p: egui::Pos2) -> egui::Vec2 {
        egui::vec2(
            self.center.x + (p.x - self.center_px.x) / self.scale,
            self.center.y - (p.y - self.center_px.y) / self.scale,
        )
    }
}

/// A "nice" grid step (1/2/5 × 10ⁿ) giving roughly `target_px` spacing.
pub fn nice_step(scale: f32, target_px: f32) -> f32 {
    let raw = target_px / scale;
    let mag = 10f32.powf(raw.log10().floor());
    let norm = raw / mag;
    let n = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    n * mag
}

/// Drag-to-pan + scroll-to-zoom (anchored at the cursor, Desmos-style).
/// Mutates `center`/`scale` in place. Call with the plane's allocated `Response`.
pub fn handle_pan_zoom(
    ctx: &egui::Context,
    resp: &egui::Response,
    rect: egui::Rect,
    center: &mut egui::Vec2,
    scale: &mut f32,
) {
    if resp.dragged() {
        let d = resp.drag_delta();
        center.x -= d.x / *scale;
        center.y += d.y / *scale;
    }
    if resp.hovered() {
        let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.0 {
            if let Some(ptr) = resp.hover_pos() {
                let pre = Plot { center: *center, scale: *scale, center_px: rect.center() };
                let w = pre.s2w(ptr);
                *scale = (*scale * (scroll * 0.0015).exp()).clamp(0.5, 8000.0);
                let post = Plot { center: *center, scale: *scale, center_px: rect.center() };
                let after = post.w2s(w.x, w.y);
                center.x += (after.x - ptr.x) / *scale;
                center.y -= (after.y - ptr.y) / *scale;
            }
        }
    }
}

/// Fills the background and draws the grid, axes, and tick labels.
pub fn draw_grid(painter: &egui::Painter, rect: egui::Rect, plot: &Plot) {
    painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

    let tl = plot.s2w(rect.left_top());
    let br = plot.s2w(rect.right_bottom());
    let (min_x, max_x) = (tl.x, br.x);
    let (min_y, max_y) = (br.y, tl.y);

    let step = nice_step(plot.scale, 72.0);
    let grid = egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 30, 46));
    let axis = egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 90, 130));
    let label_col = egui::Color32::from_rgb(110, 110, 150);

    let mut gx = (min_x / step).floor() * step;
    while gx <= max_x {
        let x_px = plot.w2s(gx, 0.0).x;
        painter.line_segment([egui::pos2(x_px, rect.top()), egui::pos2(x_px, rect.bottom())], grid);
        if gx.abs() > step * 0.5 {
            painter.text(
                egui::pos2(x_px + 2.0, plot.w2s(0.0, 0.0).y.clamp(rect.top(), rect.bottom() - 12.0) + 2.0),
                egui::Align2::LEFT_TOP,
                format!("{gx:.0}"),
                egui::FontId::proportional(10.0),
                label_col,
            );
        }
        gx += step;
    }
    let mut gy = (min_y / step).floor() * step;
    while gy <= max_y {
        let y_px = plot.w2s(0.0, gy).y;
        painter.line_segment([egui::pos2(rect.left(), y_px), egui::pos2(rect.right(), y_px)], grid);
        if gy.abs() > step * 0.5 {
            painter.text(
                egui::pos2(plot.w2s(0.0, 0.0).x.clamp(rect.left() + 2.0, rect.right()) + 2.0, y_px + 2.0),
                egui::Align2::LEFT_TOP,
                format!("{gy:.0}"),
                egui::FontId::proportional(10.0),
                label_col,
            );
        }
        gy += step;
    }

    let origin = plot.w2s(0.0, 0.0);
    if origin.x >= rect.left() && origin.x <= rect.right() {
        painter.line_segment([egui::pos2(origin.x, rect.top()), egui::pos2(origin.x, rect.bottom())], axis);
    }
    if origin.y >= rect.top() && origin.y <= rect.bottom() {
        painter.line_segment([egui::pos2(rect.left(), origin.y), egui::pos2(rect.right(), origin.y)], axis);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_screen_roundtrip() {
        let plot = Plot {
            center: egui::vec2(20.0, 12.0),
            scale: 12.0,
            center_px: egui::pos2(400.0, 300.0),
        };
        let p = plot.w2s(5.0, 7.0);
        let w = plot.s2w(p);
        assert!((w.x - 5.0).abs() < 1e-3 && (w.y - 7.0).abs() < 1e-3, "got {w:?}");
    }
}
