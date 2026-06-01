pub mod expr;
pub mod plot2d;
pub mod projectile_lab;
pub mod electrostatics;
pub mod kinematics;
pub mod force;
pub mod atwood;
pub mod ramp;
pub mod blocks;
pub mod energy;
pub mod energy_ramp;
pub mod spring_launch;
pub mod momentum;
pub mod rotation;
pub mod rolling_torque;
pub mod inertia_cm;
pub mod angular_lab;
pub mod orbit;
pub mod continuous_charge;
pub mod gauss;
pub mod potential;
pub mod capacitor;
pub mod cap_network;
pub mod circuits;
pub mod mag_charges;
pub mod mag_currents;
pub mod inductors;
pub mod oscillations;

use bevy::prelude::*;

/// Marker to despawn all simulation entities when leaving a sim state.
#[derive(Component)]
pub struct SimEntity;

/// Despawn all SimEntity components — called on_exit for every sim state.
pub fn despawn_sim_entities(mut commands: Commands, query: Query<Entity, With<SimEntity>>) {
    for e in &query {
        commands.entity(e).despawn();
    }
}

/// A lightweight auto-scaling line plot used by the E&M field/potential labs.
/// `samples` are (x, y) data points; `marker` highlights one point. Draws a
/// boxed area with axes, the curve, and axis labels. y-range starts at 0 unless
/// the data goes negative.
pub fn line_plot(
    painter: &bevy_egui::egui::Painter,
    area: bevy_egui::egui::Rect,
    samples: &[(f32, f32)],
    marker: Option<(f32, f32)>,
    color: bevy_egui::egui::Color32,
    x_label: &str,
    y_label: &str,
) {
    use bevy_egui::egui;
    painter.rect_filled(area, 4.0, egui::Color32::from_rgb(14, 14, 22));
    painter.rect_stroke(area, 4.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 90)), egui::StrokeKind::Inside);
    if samples.len() < 2 { return; }

    let (mut x0, mut x1) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut y0, mut y1) = (0.0f32, f32::NEG_INFINITY);
    for &(x, y) in samples {
        x0 = x0.min(x); x1 = x1.max(x);
        y0 = y0.min(y); y1 = y1.max(y);
    }
    if (x1 - x0).abs() < 1e-9 { x1 = x0 + 1.0; }
    if (y1 - y0).abs() < 1e-9 { y1 = y0 + 1.0; }
    let pad = 26.0;
    let plot = egui::Rect::from_min_max(
        area.min + egui::vec2(pad, 8.0),
        area.max - egui::vec2(8.0, pad),
    );
    let to_px = |x: f32, y: f32| egui::pos2(
        plot.left() + (x - x0) / (x1 - x0) * plot.width(),
        plot.bottom() - (y - y0) / (y1 - y0) * plot.height(),
    );
    // Zero line if the data crosses it.
    if y0 < 0.0 && y1 > 0.0 {
        let z = to_px(x0, 0.0).y;
        painter.line_segment([egui::pos2(plot.left(), z), egui::pos2(plot.right(), z)],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 70, 100)));
    }
    let pts: Vec<egui::Pos2> = samples.iter().map(|&(x, y)| to_px(x, y)).collect();
    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, color)));
    if let Some((mx, my)) = marker {
        let p = to_px(mx.clamp(x0, x1), my.clamp(y0, y1));
        painter.circle_filled(p, 4.0, egui::Color32::from_rgb(255, 204, 77));
        painter.line_segment([egui::pos2(p.x, plot.top()), egui::pos2(p.x, plot.bottom())],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 110, 70)));
    }
    let lc = egui::Color32::from_rgb(140, 135, 175);
    painter.text(egui::pos2(plot.center().x, area.bottom() - 4.0), egui::Align2::CENTER_BOTTOM,
        x_label, egui::FontId::proportional(11.0), lc);
    painter.text(egui::pos2(area.left() + 3.0, plot.top()), egui::Align2::LEFT_TOP,
        y_label, egui::FontId::proportional(11.0), lc);
}

/// Shared egui style helper — returns a dark panel fill style.
pub fn dark_style() -> bevy_egui::egui::Style {
    let mut style = bevy_egui::egui::Style::default();
    style.visuals.panel_fill          = bevy_egui::egui::Color32::from_rgba_premultiplied(13, 13, 20, 220);
    style.visuals.window_fill         = bevy_egui::egui::Color32::from_rgb(18, 16, 32);
    style.visuals.override_text_color = Some(bevy_egui::egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing        = bevy_egui::egui::vec2(8.0, 6.0);
    style
}
