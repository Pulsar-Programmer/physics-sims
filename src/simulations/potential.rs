//! Electric Potential — V from a charge distribution, and recovering E = −dV/dr
//! (E&M Unit 3 problems 16 & 18).
//!
//!  • Ring on axis : every dq is the same distance √(z²+R²) away, so the scalar
//!    V = kQ/√(z²+R²) is a one-line integral. Differentiate to get back the
//!    axial field E_z = kQz/(z²+R²)^{3/2}.
//!  • Charged sphere : integrate E·dr from infinity. Conductor — V = kQ/r
//!    outside, constant kQ/R inside. Insulating solid — V = kQ(3R²−r²)/2R³ inside.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::line_plot;
use crate::state::AppState;

const K: f32 = 8.99e9;

pub struct PotentialLabPlugin;

impl Plugin for PotentialLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PotentialLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimPotential)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Ring, Sphere }

#[derive(Resource)]
pub struct PotentialLab {
    mode: Mode,
    q: f32,      // total charge (nC)
    radius: f32, // R (m)
    dist: f32,   // z (ring) or r (sphere)
    conductor: bool, // sphere: conductor vs. insulating solid
}

impl Default for PotentialLab {
    fn default() -> Self {
        Self { mode: Mode::Ring, q: 25.0, radius: 0.4, dist: 0.6, conductor: false }
    }
}

impl PotentialLab {
    fn v(&self, d: f32) -> f32 {
        let q = self.q * 1e-9;
        match self.mode {
            Mode::Ring => K * q / (d * d + self.radius * self.radius).sqrt(),
            Mode::Sphere => {
                let r = d.max(1e-4);
                if r >= self.radius { K * q / r }
                else if self.conductor { K * q / self.radius }
                else { K * q * (3.0 * self.radius * self.radius - r * r) / (2.0 * self.radius.powi(3)) }
            }
        }
    }
    /// E from −dV/dr (numeric central difference).
    fn e(&self, d: f32) -> f32 {
        let h = 1e-3;
        -(self.v(d + h) - self.v(d - h)) / (2.0 * h)
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<PotentialLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut PotentialLab) {
    egui::SidePanel::left("potential_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Electric Potential").size(18.0)
                .color(egui::Color32::from_rgb(255, 170, 90)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Ring, "Ring on axis");
                ui.selectable_value(&mut lab.mode, Mode::Sphere, "Charged sphere");
            });
            ui.add_space(2.0);

            ui.add(egui::Slider::new(&mut lab.q, -100.0..=100.0).text("charge Q (nC)"));
            ui.add(egui::Slider::new(&mut lab.radius, 0.1..=1.2).text("radius R (m)"));

            match lab.mode {
                Mode::Ring => {
                    ui.add(egui::Slider::new(&mut lab.dist, 0.0..=3.0).text("axial point z (m)"));
                    ui.separator();
                    ui.label(egui::RichText::new("V = kQ/√(z²+R²)").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label(egui::RichText::new("E_z = −dV/dz = kQz/(z²+R²)^{3/2}").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    grid_kv(ui, "ring_v", &[
                        ("V at z", fmt_v(lab.v(lab.dist))),
                        ("E_z = −dV/dz", fmt_e(lab.e(lab.dist))),
                        ("V at center", fmt_v(lab.v(0.0))),
                    ]);
                }
                Mode::Sphere => {
                    ui.add(egui::Slider::new(&mut lab.dist, 0.0..=3.0).text("distance r (m)"));
                    ui.checkbox(&mut lab.conductor, "conductor (else insulating solid)");
                    ui.separator();
                    ui.label(egui::RichText::new("outside:  V = kQ/r").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label(egui::RichText::new(if lab.conductor { "inside:  V = kQ/R (constant)" }
                        else { "inside:  V = kQ(3R²−r²)/2R³" }).italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    grid_kv(ui, "sph_v", &[
                        ("V at r", fmt_v(lab.v(lab.dist))),
                        ("E = −dV/dr", fmt_e(lab.e(lab.dist))),
                        ("V at surface", fmt_v(lab.v(lab.radius))),
                        ("V at center", fmt_v(lab.v(0.0))),
                    ]);
                    ui.label(egui::RichText::new(if lab.conductor {
                        "Conductor: V flat inside ⇒ E = 0 inside, jumps at the surface." }
                        else { "Insulator: V curves inside, E falls to 0 at the center." })
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                }
            }
        });
}

fn fmt_v(v: f32) -> String {
    let a = v.abs();
    let (val, s) = if a >= 1e6 { (v / 1e6, "M") } else if a >= 1e3 { (v / 1e3, "k") } else { (v, "") };
    format!("{val:.2} {s}V")
}
fn fmt_e(e: f32) -> String {
    let a = e.abs();
    let (v, s) = if a >= 1e6 { (e / 1e6, "M") } else if a >= 1e3 { (e / 1e3, "k") } else { (e, "") };
    format!("{v:.2} {s}N/C")
}

fn grid_kv(ui: &mut egui::Ui, id: &str, rows: &[(&str, String)]) {
    egui::Grid::new(id).num_columns(2).striped(true).show(ui, |ui| {
        for (k, v) in rows {
            ui.label(egui::RichText::new(*k).size(11.5).color(egui::Color32::from_rgb(150, 145, 185)));
            ui.label(egui::RichText::new(v).size(11.5).color(egui::Color32::from_rgb(210, 206, 240)));
            ui.end_row();
        }
    });
}

fn scene(ctx: &egui::Context, lab: &PotentialLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        // Top band: a small diagram of the source + field point.
        let diag = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.top() + 150.0));
        draw_diagram(&painter, diag, lab);

        let top = diag.bottom();
        let half = (rect.bottom() - top) * 0.5;
        let v_area = egui::Rect::from_min_max(egui::pos2(rect.left() + 34.0, top + 4.0),
            egui::pos2(rect.right() - 16.0, top + half - 6.0));
        let e_area = egui::Rect::from_min_max(egui::pos2(rect.left() + 34.0, top + half + 6.0),
            rect.max - egui::vec2(16.0, 22.0));

        let (d0, d1) = (0.0f32, 3.0f32);
        let n = 220;
        let vs: Vec<(f32, f32)> = (0..=n).map(|i| { let d = d0 + (d1 - d0) * i as f32 / n as f32; (d, lab.v(d)) }).collect();
        let es: Vec<(f32, f32)> = (0..=n).map(|i| { let d = d0 + (d1 - d0) * i as f32 / n as f32; (d, lab.e(d)) }).collect();
        let xlbl = if lab.mode == Mode::Ring { "z (m)" } else { "r (m)" };
        line_plot(&painter, v_area, &vs, Some((lab.dist, lab.v(lab.dist))),
            egui::Color32::from_rgb(255, 170, 90), xlbl, "V (V)");
        line_plot(&painter, e_area, &es, Some((lab.dist, lab.e(lab.dist))),
            egui::Color32::from_rgb(255, 120, 120), xlbl, "E = −dV/dr (N/C)");
    });
}

fn draw_diagram(painter: &egui::Painter, area: egui::Rect, lab: &PotentialLab) {
    painter.rect_filled(area, 0.0, egui::Color32::from_rgb(12, 12, 20));
    let c = egui::pos2(area.left() + area.width() * 0.32, area.center().y);
    let orange = egui::Color32::from_rgb(255, 170, 90);
    let ppm = 70.0;
    match lab.mode {
        Mode::Ring => {
            let rpx = lab.radius * ppm;
            painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                center: c, radius: egui::vec2(rpx * 0.32, rpx.min(area.height() * 0.4)),
                fill: egui::Color32::TRANSPARENT, stroke: egui::Stroke::new(3.0, orange),
            }));
            let fp = c + egui::vec2(lab.dist * ppm, 0.0);
            painter.line_segment([c, fp], egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 110)));
            painter.circle_filled(fp, 4.0, egui::Color32::from_rgb(255, 204, 77));
            painter.text(fp + egui::vec2(0.0, -10.0), egui::Align2::CENTER_BOTTOM, "P (z)",
                egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 204, 77));
        }
        Mode::Sphere => {
            let rpx = (lab.radius * ppm).min(area.height() * 0.4);
            let fill = if lab.conductor { egui::Color32::from_rgb(60, 60, 80) } else { orange.gamma_multiply(0.25) };
            painter.circle_filled(c, rpx, fill);
            painter.circle_stroke(c, rpx, egui::Stroke::new(2.0, orange));
            let fp = c + egui::vec2(lab.dist * ppm, 0.0);
            painter.circle_filled(fp, 4.0, egui::Color32::from_rgb(255, 204, 77));
            painter.text(fp + egui::vec2(0.0, -10.0), egui::Align2::CENTER_BOTTOM, "P (r)",
                egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 204, 77));
        }
    }
    painter.text(area.left_top() + egui::vec2(10.0, 8.0), egui::Align2::LEFT_TOP,
        format!("V here = {}", fmt_v(lab.v(lab.dist))),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}
