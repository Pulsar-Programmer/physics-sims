//! Capacitor Geometries — C from Gauss + integration for the three standard
//! shapes (E&M Unit 4 problems 20, 21 & 22). Pick a geometry, set the size and
//! the voltage, and read C, stored charge Q = CV, energy U = ½CV², and the field.
//!
//!  • Parallel plate : C = ε₀A/d,  E = V/d.
//!  • Cylindrical    : C = 2πε₀L / ln(b/a).
//!  • Spherical      : C = 4πε₀ab/(b−a)  → 4πε₀a as b → ∞.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

const EPS0: f64 = 8.854e-12;
const PI: f64 = std::f64::consts::PI;

pub struct CapacitorLabPlugin;

impl Plugin for CapacitorLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CapacitorLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimCapacitor)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Geom { Parallel, Cylindrical, Spherical }

#[derive(Resource)]
pub struct CapacitorLab {
    geom: Geom,
    area: f64,  // plate area A (cm²) — parallel
    gap: f64,   // separation d (mm) — parallel
    a: f64,     // inner radius (cm)
    b: f64,     // outer radius (cm)
    length: f64, // L (cm) — cylindrical
    voltage: f64, // applied V (V)
}

impl Default for CapacitorLab {
    fn default() -> Self {
        Self { geom: Geom::Parallel, area: 100.0, gap: 1.0, a: 1.0, b: 3.0, length: 20.0, voltage: 12.0 }
    }
}

impl CapacitorLab {
    /// Capacitance in farads.
    fn capacitance(&self) -> f64 {
        match self.geom {
            Geom::Parallel => EPS0 * (self.area * 1e-4) / (self.gap * 1e-3),
            Geom::Cylindrical => 2.0 * PI * EPS0 * (self.length * 1e-2) / (self.b / self.a).ln(),
            Geom::Spherical => {
                let (a, b) = (self.a * 1e-2, self.b * 1e-2);
                4.0 * PI * EPS0 * a * b / (b - a)
            }
        }
    }
    fn charge(&self) -> f64 { self.capacitance() * self.voltage }
    fn energy(&self) -> f64 { 0.5 * self.capacitance() * self.voltage * self.voltage }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<CapacitorLab>,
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

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut CapacitorLab) {
    egui::SidePanel::left("capacitor_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Capacitor Geometries").size(18.0)
                .color(egui::Color32::from_rgb(120, 200, 230)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.geom, Geom::Parallel, "Parallel");
                ui.selectable_value(&mut lab.geom, Geom::Cylindrical, "Cylindrical");
                ui.selectable_value(&mut lab.geom, Geom::Spherical, "Spherical");
            });
            ui.add_space(2.0);

            match lab.geom {
                Geom::Parallel => {
                    ui.label(egui::RichText::new("C = ε₀A/d").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.add(egui::Slider::new(&mut lab.area, 1.0..=1000.0).text("plate area A (cm²)"));
                    ui.add(egui::Slider::new(&mut lab.gap, 0.1..=10.0).text("separation d (mm)"));
                }
                Geom::Cylindrical => {
                    ui.label(egui::RichText::new("C = 2πε₀L / ln(b/a)").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.add(egui::Slider::new(&mut lab.a, 0.2..=5.0).text("inner radius a (cm)"));
                    ui.add(egui::Slider::new(&mut lab.b, 0.3..=8.0).text("outer radius b (cm)"));
                    ui.add(egui::Slider::new(&mut lab.length, 1.0..=100.0).text("length L (cm)"));
                    if lab.b <= lab.a { lab.b = lab.a + 0.1; }
                }
                Geom::Spherical => {
                    ui.label(egui::RichText::new("C = 4πε₀ab/(b−a)").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.add(egui::Slider::new(&mut lab.a, 0.2..=5.0).text("inner radius a (cm)"));
                    ui.add(egui::Slider::new(&mut lab.b, 0.3..=8.0).text("outer radius b (cm)"));
                    if lab.b <= lab.a { lab.b = lab.a + 0.1; }
                }
            }
            ui.add(egui::Slider::new(&mut lab.voltage, 0.0..=240.0).text("voltage V (V)"));
            ui.separator();

            let mut rows = vec![
                ("capacitance C", fmt_si(lab.capacitance(), "F")),
                ("charge Q = CV", fmt_si(lab.charge(), "C")),
                ("energy U = ½CV²", fmt_si(lab.energy(), "J")),
            ];
            if lab.geom == Geom::Parallel {
                rows.push(("field E = V/d", format!("{:.0} V/m", lab.voltage / (lab.gap * 1e-3))));
            }
            if lab.geom == Geom::Spherical {
                rows.push(("isolated-sphere limit", fmt_si(4.0 * PI * EPS0 * lab.a * 1e-2, "F")));
            }
            grid_kv(ui, "cap_live", &rows);
        });
}

/// Engineering-suffix formatter for small SI quantities (pF, nF, µF…).
fn fmt_si(x: f64, unit: &str) -> String {
    let a = x.abs();
    let (v, s) = if a >= 1.0 { (x, "") }
        else if a >= 1e-3 { (x * 1e3, "m") }
        else if a >= 1e-6 { (x * 1e6, "µ") }
        else if a >= 1e-9 { (x * 1e9, "n") }
        else { (x * 1e12, "p") };
    format!("{v:.3} {s}{unit}")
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

fn scene(ctx: &egui::Context, lab: &CapacitorLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let c = rect.center();
        let pos = egui::Color32::from_rgb(255, 120, 120);
        let neg = egui::Color32::from_rgb(120, 170, 255);
        let field = egui::Color32::from_rgb(120, 230, 160);

        match lab.geom {
            Geom::Parallel => {
                let gap_px = (lab.gap * 22.0).clamp(20.0, 180.0) as f32;
                let h = (rect.height() * 0.5).min(200.0);
                let lx = c.x - gap_px * 0.5;
                let rx = c.x + gap_px * 0.5;
                painter.line_segment([egui::pos2(lx, c.y - h * 0.5), egui::pos2(lx, c.y + h * 0.5)],
                    egui::Stroke::new(5.0, pos));
                painter.line_segment([egui::pos2(rx, c.y - h * 0.5), egui::pos2(rx, c.y + h * 0.5)],
                    egui::Stroke::new(5.0, neg));
                for k in 0..5 {
                    let y = c.y - h * 0.4 + k as f32 * h * 0.2;
                    painter.arrow(egui::pos2(lx + 6.0, y), egui::vec2(gap_px - 12.0, 0.0), egui::Stroke::new(1.5, field));
                }
            }
            Geom::Cylindrical => {
                let apx = (lab.a * 18.0) as f32;
                let bpx = (lab.b * 18.0) as f32;
                painter.circle_stroke(c, bpx, egui::Stroke::new(3.0, neg));
                painter.circle_stroke(c, apx, egui::Stroke::new(3.0, pos));
                for k in 0..8 {
                    let ang = k as f32 * std::f32::consts::TAU / 8.0;
                    let d = egui::vec2(ang.cos(), ang.sin());
                    painter.arrow(c + d * apx, d * (bpx - apx), egui::Stroke::new(1.5, field));
                }
            }
            Geom::Spherical => {
                let apx = (lab.a * 18.0) as f32;
                let bpx = (lab.b * 18.0) as f32;
                painter.circle_stroke(c, bpx, egui::Stroke::new(3.0, neg));
                painter.circle_filled(c, apx, pos.gamma_multiply(0.3));
                painter.circle_stroke(c, apx, egui::Stroke::new(3.0, pos));
                for k in 0..8 {
                    let ang = k as f32 * std::f32::consts::TAU / 8.0;
                    let d = egui::vec2(ang.cos(), ang.sin());
                    painter.arrow(c + d * apx, d * (bpx - apx), egui::Stroke::new(1.5, field));
                }
            }
        }
        painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
            format!("C = {}   Q = {}   U = {}", fmt_si(lab.capacitance(), "F"),
                fmt_si(lab.charge(), "C"), fmt_si(lab.energy(), "J")),
            egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
    });
}
