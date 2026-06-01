//! Continuous Charge Distributions — building E by integrating dq (E&M
//! Electrostatics problems 5, 6 & 7).
//!
//!  • Ring on axis : dE from each dq, the perpendicular parts cancel by symmetry
//!    and only the axial part survives ⇒ E = kQz /(z²+R²)^{3/2}.
//!  • Finite line (perp. bisector) : dq = λdx, decompose dE into x/y; the x-parts
//!    cancel, leaving E_y = kλL /(y·√((L/2)²+y²)).
//!  • Infinite line : Gauss's law on a cylinder ⇒ E = λ /(2πε₀r) = 2kλ/r.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::line_plot;
use crate::state::AppState;

const K: f32 = 8.99e9;
const EPS0: f32 = 8.854e-12;

pub struct ContinuousChargePlugin;

impl Plugin for ContinuousChargePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ContinuousCharge>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimContinuousCharge)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Ring, FiniteLine, InfiniteLine }

#[derive(Resource)]
pub struct ContinuousCharge {
    mode: Mode,
    q: f32,      // total charge (nC) — ring & finite line
    radius: f32, // ring radius R (m)
    length: f32, // rod length L (m)
    lambda: f32, // linear density (nC/m) — lines
    dist: f32,   // field point distance (z for ring, y for lines) (m)
}

impl Default for ContinuousCharge {
    fn default() -> Self {
        Self { mode: Mode::Ring, q: 20.0, radius: 0.3, length: 1.0, lambda: 15.0, dist: 0.5 }
    }
}

impl ContinuousCharge {
    /// Field magnitude (N/C) at the current field point.
    fn field(&self, d: f32) -> f32 {
        match self.mode {
            Mode::Ring => {
                let q = self.q * 1e-9;
                K * q * d / (d * d + self.radius * self.radius).powf(1.5)
            }
            Mode::FiniteLine => {
                let lam = self.q * 1e-9 / self.length; // λ from total Q over L
                let half = self.length * 0.5;
                K * lam * self.length / (d * (half * half + d * d).sqrt())
            }
            Mode::InfiniteLine => {
                let lam = self.lambda * 1e-9;
                lam / (2.0 * std::f32::consts::PI * EPS0 * d)
            }
        }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<ContinuousCharge>,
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

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut ContinuousCharge) {
    egui::SidePanel::left("cont_charge_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Continuous Charge").size(18.0)
                .color(egui::Color32::from_rgb(255, 120, 120)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Ring, "Ring");
                ui.selectable_value(&mut lab.mode, Mode::FiniteLine, "Finite line");
                ui.selectable_value(&mut lab.mode, Mode::InfiniteLine, "Infinite line");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Ring => {
                    ui.label(egui::RichText::new("Each dq contributes dE; the perpendicular components cancel by symmetry, \
                        only the axial part adds.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("E = kQz /(z²+R²)^{3/2}").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.q, -100.0..=100.0).text("total Q (nC)"));
                    ui.add(egui::Slider::new(&mut lab.radius, 0.05..=1.0).text("ring radius R (m)"));
                    ui.add(egui::Slider::new(&mut lab.dist, 0.0..=2.5).text("axial point z (m)"));
                    ui.separator();
                    let zmax = lab.radius / 2.0_f32.sqrt();
                    grid_kv(ui, "ring_live", &[
                        ("E at z", fmt_e(lab.field(lab.dist))),
                        ("E peaks at z", format!("{:.3} m  (= R/√2)", zmax)),
                        ("E_max", fmt_e(lab.field(zmax))),
                    ]);
                }
                Mode::FiniteLine => {
                    ui.label(egui::RichText::new("Perpendicular bisector of a rod: dq = λdx, the x-components of \
                        dE cancel, leaving only E_y.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("E = kλL /(y·√((L/2)²+y²))").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.q, -100.0..=100.0).text("total Q (nC)"));
                    ui.add(egui::Slider::new(&mut lab.length, 0.2..=3.0).text("rod length L (m)"));
                    ui.add(egui::Slider::new(&mut lab.dist, 0.05..=2.5).text("perp. distance y (m)"));
                    ui.separator();
                    let lam = lab.q / lab.length;
                    grid_kv(ui, "fline_live", &[
                        ("λ = Q/L", format!("{:.1} nC/m", lam)),
                        ("E at y", fmt_e(lab.field(lab.dist))),
                        ("far-field ~kQ/y²", fmt_e(K * (lab.q * 1e-9) / (lab.dist * lab.dist))),
                    ]);
                    ui.label(egui::RichText::new("Far away (y ≫ L) it looks like a point charge kQ/y².")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                }
                Mode::InfiniteLine => {
                    ui.label(egui::RichText::new("Gauss's law on a coaxial cylinder: flux only through the side, \
                        E·(2πrL) = λL/ε₀.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("E = λ /(2πε₀r) = 2kλ/r").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.lambda, -100.0..=100.0).text("λ (nC/m)"));
                    ui.add(egui::Slider::new(&mut lab.dist, 0.05..=2.5).text("distance r (m)"));
                    ui.separator();
                    grid_kv(ui, "iline_live", &[
                        ("E at r", fmt_e(lab.field(lab.dist))),
                        ("falls off as", "1/r".to_string()),
                    ]);
                }
            }
        });
}

/// Formats a field magnitude in N/C with an engineering suffix.
fn fmt_e(e: f32) -> String {
    let a = e.abs();
    let (v, s) = if a >= 1e9 { (e / 1e9, "G") }
        else if a >= 1e6 { (e / 1e6, "M") }
        else if a >= 1e3 { (e / 1e3, "k") } else { (e, "") };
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

fn scene(ctx: &egui::Context, lab: &ContinuousCharge) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        // Split: diagram on top, E(distance) plot on the bottom.
        let diagram = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.center().y + 20.0));
        let plot = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 30.0, rect.center().y + 36.0),
            rect.max - egui::vec2(24.0, 24.0));
        draw_diagram(&painter, diagram, lab);

        // Build the E(d) samples.
        let (d0, d1) = match lab.mode {
            Mode::Ring => (0.0, 2.5),
            _ => (0.05, 2.5),
        };
        let n = 160;
        let samples: Vec<(f32, f32)> = (0..=n).map(|i| {
            let d = d0 + (d1 - d0) * i as f32 / n as f32;
            (d, lab.field(d.max(1e-3)).abs())
        }).collect();
        let xlbl = if lab.mode == Mode::Ring { "z (m)" } else { "distance (m)" };
        line_plot(&painter, plot, &samples, Some((lab.dist, lab.field(lab.dist.max(1e-3)).abs())),
            egui::Color32::from_rgb(255, 120, 120), xlbl, "|E| (N/C)");
    });
}

fn draw_diagram(painter: &egui::Painter, area: egui::Rect, lab: &ContinuousCharge) {
    let c = egui::pos2(area.center().x, area.center().y);
    let red = egui::Color32::from_rgb(255, 120, 120);
    let ppm = 90.0;
    match lab.mode {
        Mode::Ring => {
            // Ring seen edge-on as an ellipse; axis points right to the field point.
            let rpx = lab.radius * ppm;
            painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                center: c, radius: egui::vec2(rpx * 0.35, rpx), fill: egui::Color32::TRANSPARENT,
                stroke: egui::Stroke::new(3.0, red),
            }));
            // Axis + field point.
            let fp = c + egui::vec2(lab.dist * ppm, 0.0);
            painter.line_segment([c, fp], egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 110)));
            painter.circle_filled(fp, 4.0, egui::Color32::from_rgb(255, 204, 77));
            painter.text(fp + egui::vec2(0.0, -10.0), egui::Align2::CENTER_BOTTOM, "P",
                egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 204, 77));
            // Resultant axial E arrow.
            let e_len = (lab.field(lab.dist).signum() * 40.0).clamp(-60.0, 60.0);
            painter.arrow(fp, egui::vec2(e_len, 0.0), egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
        }
        Mode::FiniteLine => {
            let half = lab.length * 0.5 * ppm;
            painter.line_segment([c - egui::vec2(half, 0.0), c + egui::vec2(half, 0.0)],
                egui::Stroke::new(4.0, red));
            let fp = c - egui::vec2(0.0, lab.dist * ppm);
            painter.line_segment([c, fp], egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 110)));
            painter.circle_filled(fp, 4.0, egui::Color32::from_rgb(255, 204, 77));
            // dE contributions from the two ends (show x-cancel, y-add).
            for end in [-half, half] {
                let src = c + egui::vec2(end, 0.0);
                let dir = (fp - src).normalized();
                painter.arrow(fp, dir * 26.0, egui::Stroke::new(1.5, egui::Color32::from_rgb(150, 150, 210)));
            }
            painter.arrow(fp, egui::vec2(0.0, -38.0), egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
        }
        Mode::InfiniteLine => {
            painter.line_segment([egui::pos2(area.left() + 20.0, c.y), egui::pos2(area.right() - 20.0, c.y)],
                egui::Stroke::new(4.0, red));
            // Gaussian cylinder (a rectangle around the line) + radial field point.
            let r = lab.dist * ppm;
            let gx = 60.0;
            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(gx * 2.0, r * 2.0)), 0.0,
                egui::Stroke::new(1.5, egui::Color32::from_rgb(120, 230, 160)), egui::StrokeKind::Inside);
            let fp = c + egui::vec2(0.0, -r);
            painter.circle_filled(fp, 4.0, egui::Color32::from_rgb(255, 204, 77));
            painter.arrow(fp, egui::vec2(0.0, -32.0), egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
        }
    }
}
