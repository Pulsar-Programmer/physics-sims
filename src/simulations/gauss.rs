//! Gauss's Law Lab — one symmetry at a time (E&M Unit 2 problems 8–13). Pick a
//! charge geometry and see the Gaussian surface, the enclosed charge argument,
//! and the resulting E(distance) profile.
//!
//!  • Solid sphere     : inside E = kQr/R³ (grows linearly, Q_enc = Q(r/R)³),
//!                       outside E = kQ/r² (shell theorem).
//!  • Spherical shell  : inside E = 0, outside E = kQ/r².
//!  • Solid cylinder   : inside E = 2kλr/R², outside E = 2kλ/r.
//!  • Infinite plane   : E = σ/2ε₀ everywhere (independent of distance).
//!  • Parallel plates  : between E = σ/ε₀, outside E = 0 (fields superpose).
//!  • Conductor        : E = 0 inside, surface E = σ/ε₀ = kQ/R², outside kQ/r².
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::line_plot;
use crate::state::AppState;

const K: f32 = 8.99e9;
const EPS0: f32 = 8.854e-12;

pub struct GaussLabPlugin;

impl Plugin for GaussLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GaussLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimGauss)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Geom { SolidSphere, Shell, SolidCylinder, Plane, Plates, Conductor }

impl Geom {
    fn name(self) -> &'static str {
        match self {
            Geom::SolidSphere => "Solid sphere",
            Geom::Shell => "Spherical shell",
            Geom::SolidCylinder => "Solid cylinder",
            Geom::Plane => "Infinite plane",
            Geom::Plates => "Parallel plates",
            Geom::Conductor => "Conductor",
        }
    }
    fn radial(self) -> bool { !matches!(self, Geom::Plane | Geom::Plates) }
}

#[derive(Resource)]
pub struct GaussLab {
    geom: Geom,
    q: f32,      // total charge (nC) — spheres / conductor
    lambda: f32, // λ (nC/m) — cylinder
    sigma: f32,  // surface density (nC/m²) — plane / plates
    radius: f32, // R (m)
    dist: f32,   // field-point distance from center / sheet (m)
}

impl Default for GaussLab {
    fn default() -> Self {
        Self { geom: Geom::SolidSphere, q: 25.0, lambda: 15.0, sigma: 50.0, radius: 0.5, dist: 0.8 }
    }
}

impl GaussLab {
    fn field(&self, r: f32) -> f32 {
        let r = r.max(1e-4);
        match self.geom {
            Geom::SolidSphere => {
                let q = self.q * 1e-9;
                if r < self.radius { K * q * r / self.radius.powi(3) } else { K * q / (r * r) }
            }
            Geom::Shell | Geom::Conductor => {
                let q = self.q * 1e-9;
                if r < self.radius { 0.0 } else { K * q / (r * r) }
            }
            Geom::SolidCylinder => {
                let lam = self.lambda * 1e-9;
                if r < self.radius { 2.0 * K * lam * r / (self.radius * self.radius) }
                else { 2.0 * K * lam / r }
            }
            Geom::Plane => self.sigma * 1e-9 / (2.0 * EPS0),
            Geom::Plates => {
                // Treat |x| < R as "between the plates".
                if r < self.radius { self.sigma * 1e-9 / EPS0 } else { 0.0 }
            }
        }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<GaussLab>,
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

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut GaussLab) {
    egui::SidePanel::left("gauss_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Gauss's Law Lab").size(18.0)
                .color(egui::Color32::from_rgb(255, 120, 120)));
            ui.label(egui::RichText::new("∮E·dA = Q_enc/ε₀").italics()
                .color(egui::Color32::from_rgb(130, 120, 200)));
            ui.separator();

            ui.label("Geometry");
            egui::ComboBox::from_id_salt("geom")
                .selected_text(lab.geom.name())
                .show_ui(ui, |ui| {
                    for g in [Geom::SolidSphere, Geom::Shell, Geom::SolidCylinder,
                              Geom::Plane, Geom::Plates, Geom::Conductor] {
                        ui.selectable_value(&mut lab.geom, g, g.name());
                    }
                });
            ui.add_space(4.0);

            // Charge source slider depends on the geometry.
            match lab.geom {
                Geom::SolidSphere | Geom::Shell | Geom::Conductor =>
                    { ui.add(egui::Slider::new(&mut lab.q, -100.0..=100.0).text("charge Q (nC)")); }
                Geom::SolidCylinder =>
                    { ui.add(egui::Slider::new(&mut lab.lambda, -100.0..=100.0).text("λ (nC/m)")); }
                Geom::Plane | Geom::Plates =>
                    { ui.add(egui::Slider::new(&mut lab.sigma, -200.0..=200.0).text("σ (nC/m²)")); }
            }
            if lab.geom.radial() || lab.geom == Geom::Plates {
                let label = if lab.geom == Geom::Plates { "half-gap (m)" } else { "radius R (m)" };
                ui.add(egui::Slider::new(&mut lab.radius, 0.1..=1.5).text(label));
            }
            ui.add(egui::Slider::new(&mut lab.dist, 0.0..=3.0)
                .text(if lab.geom.radial() { "distance r (m)" } else { "distance from sheet (m)" }));
            ui.separator();

            // Key results.
            ui.label(egui::RichText::new("Result").strong());
            let inside = lab.dist < lab.radius;
            let rows: Vec<(&str, String)> = match lab.geom {
                Geom::SolidSphere => vec![
                    ("inside  (r<R)", "E = kQr/R³".into()),
                    ("outside (r>R)", "E = kQ/r²".into()),
                    ("Q_enc inside", format!("{:.2} nC", lab.q * (lab.dist / lab.radius).min(1.0).powi(3))),
                    ("E here", fmt_e(lab.field(lab.dist))),
                ],
                Geom::Shell => vec![
                    ("inside", "E = 0".into()),
                    ("outside", "E = kQ/r²".into()),
                    ("E here", fmt_e(lab.field(lab.dist))),
                ],
                Geom::Conductor => vec![
                    ("inside", "E = 0 (all charge on surface)".into()),
                    ("just outside", "E = σ/ε₀ = kQ/R²".into()),
                    ("E here", fmt_e(lab.field(lab.dist))),
                ],
                Geom::SolidCylinder => vec![
                    ("inside", "E = 2kλr/R²".into()),
                    ("outside", "E = 2kλ/r".into()),
                    ("E here", fmt_e(lab.field(lab.dist))),
                ],
                Geom::Plane => vec![
                    ("everywhere", "E = σ/2ε₀ (uniform)".into()),
                    ("E", fmt_e(lab.field(lab.dist))),
                ],
                Geom::Plates => vec![
                    ("between", "E = σ/ε₀ (fields add)".into()),
                    ("outside", "E = 0 (fields cancel)".into()),
                    ("E here", fmt_e(lab.field(lab.dist))),
                ],
            };
            grid_kv(ui, "gauss_live", &rows);
            if lab.geom.radial() {
                ui.label(egui::RichText::new(if inside { "Field point is INSIDE the surface." }
                    else { "Field point is OUTSIDE the surface." })
                    .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
            }
        });
}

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

fn scene(ctx: &egui::Context, lab: &GaussLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        let diagram = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.center().y + 16.0));
        let plot = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 30.0, rect.center().y + 32.0),
            rect.max - egui::vec2(24.0, 24.0));
        draw_diagram(&painter, diagram, lab);

        let n = 200;
        let dmax = 3.0;
        let samples: Vec<(f32, f32)> = (0..=n).map(|i| {
            let d = dmax * i as f32 / n as f32;
            (d, lab.field(d).abs())
        }).collect();
        line_plot(&painter, plot, &samples, Some((lab.dist, lab.field(lab.dist).abs())),
            egui::Color32::from_rgb(255, 120, 120),
            if lab.geom.radial() { "r (m)" } else { "distance (m)" }, "|E| (N/C)");
    });
}

fn draw_diagram(painter: &egui::Painter, area: egui::Rect, lab: &GaussLab) {
    let c = area.center();
    let red = egui::Color32::from_rgb(255, 120, 120);
    let green = egui::Color32::from_rgb(120, 230, 160);
    let ppm = 80.0;
    match lab.geom {
        Geom::SolidSphere | Geom::Conductor => {
            let rpx = lab.radius * ppm;
            let fill = if lab.geom == Geom::Conductor { egui::Color32::from_rgb(60, 60, 80) }
                else { red.gamma_multiply(0.25) };
            painter.circle_filled(c, rpx, fill);
            painter.circle_stroke(c, rpx, egui::Stroke::new(2.0, red));
            // Gaussian sphere at the field point.
            painter.circle_stroke(c, lab.dist * ppm, egui::Stroke::new(1.5, green));
        }
        Geom::Shell => {
            let rpx = lab.radius * ppm;
            painter.circle_stroke(c, rpx, egui::Stroke::new(3.0, red));
            painter.circle_stroke(c, lab.dist * ppm, egui::Stroke::new(1.5, green));
        }
        Geom::SolidCylinder => {
            let rpx = lab.radius * ppm;
            let h = area.height() * 0.6;
            painter.rect_filled(egui::Rect::from_center_size(c, egui::vec2(rpx * 2.0, h)), 0.0, red.gamma_multiply(0.25));
            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(rpx * 2.0, h)), 0.0,
                egui::Stroke::new(2.0, red), egui::StrokeKind::Inside);
            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(lab.dist * ppm * 2.0, h * 0.8)), 0.0,
                egui::Stroke::new(1.5, green), egui::StrokeKind::Inside);
        }
        Geom::Plane => {
            painter.line_segment([egui::pos2(c.x, area.top() + 20.0), egui::pos2(c.x, area.bottom() - 20.0)],
                egui::Stroke::new(4.0, red));
            // Pillbox.
            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(lab.dist * ppm * 2.0, 60.0)), 0.0,
                egui::Stroke::new(1.5, green), egui::StrokeKind::Inside);
            for s in [-1.0, 1.0] {
                painter.arrow(c + egui::vec2(s * 20.0, 0.0), egui::vec2(s * 36.0, 0.0), egui::Stroke::new(2.0, green));
            }
        }
        Geom::Plates => {
            let gap = lab.radius * ppm;
            for (s, col) in [(-1.0, red), (1.0, egui::Color32::from_rgb(120, 170, 255))] {
                let x = c.x + s * gap;
                painter.line_segment([egui::pos2(x, area.top() + 20.0), egui::pos2(x, area.bottom() - 20.0)],
                    egui::Stroke::new(4.0, col));
            }
            // Uniform field between.
            for k in 0..5 {
                let y = area.top() + 30.0 + k as f32 * (area.height() - 60.0) / 4.0;
                painter.arrow(egui::pos2(c.x - gap + 6.0, y), egui::vec2(2.0 * gap - 12.0, 0.0),
                    egui::Stroke::new(1.5, green));
            }
        }
    }
    painter.text(area.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("{}:  E here = {}", lab.geom.name(), fmt_e(lab.field(lab.dist))),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}
