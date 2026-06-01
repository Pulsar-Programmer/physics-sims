//! Currents & Fields — magnetism of current-carrying conductors (E&M Magnetism
//! problems 36, 37 & 38).
//!
//!  • Force on a wire : F = IL × B, |F| = BIL·sinθ.
//!  • Torque on a loop : τ = NIAB·sinθ = μ × B with μ = NIA — how a motor works.
//!  • Wire field : B = μ₀I/2πr around a long straight wire; two parallel wires
//!    exert F/L = μ₀I₁I₂/2πd (parallel currents attract).
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

const MU0: f32 = 1.25663706e-6; // μ₀ (T·m/A)

pub struct MagCurrentsPlugin;

impl Plugin for MagCurrentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MagCurrents>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimMagCurrents)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { ForceWire, TorqueLoop, WireField }

#[derive(Resource)]
pub struct MagCurrents {
    mode: Mode,
    current: f32, // I (A)
    b: f32,       // B (T)
    length: f32,  // wire length L (m)
    theta: f32,   // angle (deg)
    // Loop.
    turns: f32,   // N
    area: f32,    // A (cm²)
    // Two wires.
    i2: f32,      // second wire current (A)
    dist: f32,    // separation d (cm)
}

impl Default for MagCurrents {
    fn default() -> Self {
        Self {
            mode: Mode::ForceWire,
            current: 5.0, b: 0.4, length: 0.5, theta: 90.0,
            turns: 20.0, area: 50.0, i2: 5.0, dist: 5.0,
        }
    }
}

impl MagCurrents {
    fn force_wire(&self) -> f32 { self.b * self.current * self.length * self.theta.to_radians().sin() }
    fn moment(&self) -> f32 { self.turns * self.current * (self.area * 1e-4) }
    fn torque(&self) -> f32 { self.moment() * self.b * self.theta.to_radians().sin() }
    fn b_at(&self, r: f32) -> f32 { MU0 * self.current / (std::f32::consts::TAU * r) }
    fn force_per_len(&self) -> f32 { MU0 * self.current * self.i2 / (std::f32::consts::TAU * self.dist * 1e-2) }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<MagCurrents>,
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

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut MagCurrents) {
    egui::SidePanel::left("mag_currents_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Currents & Fields").size(18.0)
                .color(egui::Color32::from_rgb(150, 170, 255)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::ForceWire, "Force on wire");
                ui.selectable_value(&mut lab.mode, Mode::TorqueLoop, "Loop torque");
                ui.selectable_value(&mut lab.mode, Mode::WireField, "Wire field");
            });
            ui.add_space(2.0);

            ui.add(egui::Slider::new(&mut lab.current, 0.1..=50.0).text("current I (A)"));

            match lab.mode {
                Mode::ForceWire => {
                    ui.add(egui::Slider::new(&mut lab.b, 0.05..=2.0).text("field B (T)"));
                    ui.add(egui::Slider::new(&mut lab.length, 0.05..=2.0).text("length L (m)"));
                    ui.add(egui::Slider::new(&mut lab.theta, 0.0..=180.0).text("angle (I,B) (°)"));
                    ui.separator();
                    ui.label(egui::RichText::new("F = IL × B,  |F| = BIL·sinθ").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    grid_kv(ui, "fw_live", &[("|F|", fmt_si(lab.force_wire(), "N"))]);
                }
                Mode::TorqueLoop => {
                    ui.add(egui::Slider::new(&mut lab.b, 0.05..=2.0).text("field B (T)"));
                    ui.add(egui::Slider::new(&mut lab.turns, 1.0..=200.0).text("turns N"));
                    ui.add(egui::Slider::new(&mut lab.area, 1.0..=200.0).text("loop area A (cm²)"));
                    ui.add(egui::Slider::new(&mut lab.theta, 0.0..=180.0).text("angle (μ,B) (°)"));
                    ui.separator();
                    ui.label(egui::RichText::new("τ = NIAB·sinθ = μ × B").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    grid_kv(ui, "tl_live", &[
                        ("magnetic moment μ", fmt_si(lab.moment(), "A·m²")),
                        ("torque τ", fmt_si(lab.torque(), "N·m")),
                        ("max torque (θ=90°)", fmt_si(lab.moment() * lab.b, "N·m")),
                    ]);
                    ui.label(egui::RichText::new("Torque drives the loop toward μ ∥ B the motor principle.")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                }
                Mode::WireField => {
                    ui.add(egui::Slider::new(&mut lab.dist, 0.5..=20.0).text("distance / separation (cm)"));
                    ui.add(egui::Slider::new(&mut lab.i2, -50.0..=50.0).text("2nd wire I₂ (A)"));
                    ui.separator();
                    ui.label(egui::RichText::new("B = μ₀I/2πr,   F/L = μ₀I₁I₂/2πd").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    grid_kv(ui, "wf_live", &[
                        ("B at distance", fmt_si(lab.b_at(lab.dist * 1e-2), "T")),
                        ("force per length", fmt_si(lab.force_per_len(), "N/m")),
                        ("interaction", if lab.i2 * lab.current >= 0.0 { "attract (same dir)".into() } else { "repel (opposite)".into() }),
                    ]);
                }
            }
        });
}

fn fmt_si(x: f32, unit: &str) -> String {
    let a = x.abs();
    if a == 0.0 { return format!("0 {unit}"); }
    let (v, s) = if a >= 1e9 { (x / 1e9, "G") } else if a >= 1e6 { (x / 1e6, "M") }
        else if a >= 1e3 { (x / 1e3, "k") } else if a >= 1.0 { (x, "") }
        else if a >= 1e-3 { (x * 1e3, "m") } else if a >= 1e-6 { (x * 1e6, "µ") }
        else if a >= 1e-9 { (x * 1e9, "n") } else { (x * 1e12, "p") };
    format!("{v:.2} {s}{unit}")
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

fn scene(ctx: &egui::Context, lab: &MagCurrents) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let c = rect.center();

        match lab.mode {
            Mode::ForceWire => {
                // B into page; the wire runs vertically carrying current up.
                let col = egui::Color32::from_rgb(70, 80, 120);
                let mut y = rect.top() + 30.0;
                while y < rect.bottom() - 10.0 {
                    let mut x = rect.left() + 30.0;
                    while x < rect.right() - 10.0 {
                        let p = egui::pos2(x, y);
                        painter.circle_stroke(p, 5.0, egui::Stroke::new(1.0, col));
                        painter.line_segment([p + egui::vec2(-3.5, -3.5), p + egui::vec2(3.5, 3.5)], egui::Stroke::new(1.0, col));
                        painter.line_segment([p + egui::vec2(-3.5, 3.5), p + egui::vec2(3.5, -3.5)], egui::Stroke::new(1.0, col));
                        x += 46.0;
                    }
                    y += 46.0;
                }
                // Wire direction at angle θ from vertical.
                let dir = egui::vec2(lab.theta.to_radians().cos(), -lab.theta.to_radians().sin());
                painter.line_segment([c - dir * 90.0, c + dir * 90.0], egui::Stroke::new(4.0, egui::Color32::from_rgb(255, 210, 100)));
                painter.text(c + dir * 100.0, egui::Align2::CENTER_CENTER, "I", egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 210, 100));
                // F = IL×B. With B into page (−z), L along dir: F ∝ dir × (−z) = rotate dir by +90°.
                let fdir = egui::vec2(-dir.y, dir.x);
                let flen = 80.0 * lab.theta.to_radians().sin();
                if flen > 1.0 {
                    painter.arrow(c, fdir * flen, egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 230, 160)));
                    painter.text(c + fdir * (flen + 12.0), egui::Align2::CENTER_CENTER, "F", egui::FontId::proportional(13.0), egui::Color32::from_rgb(120, 230, 160));
                }
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("B into page ⊗   |F| = {}", fmt_si(lab.force_wire(), "N")),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::TorqueLoop => {
                // Uniform B pointing right; loop seen edge-on, tilted by θ from B.
                for k in 0..6 {
                    let y = rect.top() + 40.0 + k as f32 * (rect.height() - 80.0) / 5.0;
                    painter.arrow(egui::pos2(rect.left() + 30.0, y), egui::vec2(60.0, 0.0), egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 80, 120)));
                }
                painter.text(egui::pos2(rect.left() + 40.0, rect.top() + 20.0), egui::Align2::LEFT_TOP, "B →",
                    egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 130, 180));
                // The loop's normal (μ) makes angle θ with B (x-axis).
                let th = lab.theta.to_radians();
                let normal = egui::vec2(th.cos(), -th.sin());
                let plane = egui::vec2(normal.y, -normal.x); // along the loop's face
                let hw = 90.0;
                painter.line_segment([c - plane * hw, c + plane * hw], egui::Stroke::new(5.0, egui::Color32::from_rgb(255, 210, 100)));
                // μ arrow.
                painter.arrow(c, normal * 70.0, egui::Stroke::new(2.5, egui::Color32::from_rgb(171, 89, 236)));
                painter.text(c + normal * 80.0, egui::Align2::CENTER_CENTER, "μ", egui::FontId::proportional(13.0), egui::Color32::from_rgb(171, 89, 236));
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("μ = {}   τ = {}", fmt_si(lab.moment(), "A·m²"), fmt_si(lab.torque(), "N·m")),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::WireField => {
                // Wire 1 at center-left (out of page); field circles + 2nd wire.
                let w1 = egui::pos2(c.x - 70.0, c.y);
                let w2 = egui::pos2(c.x - 70.0 + lab.dist * 9.0, c.y);
                // Concentric field circles around wire 1.
                for rr in [24.0, 48.0, 72.0, 96.0] {
                    painter.circle_stroke(w1, rr, egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 90, 130)));
                }
                // Wire 1 (current out of page = dot).
                painter.circle_filled(w1, 8.0, egui::Color32::from_rgb(255, 210, 100));
                painter.circle_filled(w1, 2.5, egui::Color32::BLACK);
                // Wire 2: dot if same sign, cross if opposite.
                let same = lab.i2 * lab.current >= 0.0;
                painter.circle_filled(w2, 8.0, egui::Color32::from_rgb(120, 200, 230));
                if same { painter.circle_filled(w2, 2.5, egui::Color32::BLACK); }
                else {
                    painter.line_segment([w2 + egui::vec2(-4.0, -4.0), w2 + egui::vec2(4.0, 4.0)], egui::Stroke::new(1.5, egui::Color32::BLACK));
                    painter.line_segment([w2 + egui::vec2(-4.0, 4.0), w2 + egui::vec2(4.0, -4.0)], egui::Stroke::new(1.5, egui::Color32::BLACK));
                }
                // Force arrows (attract if same, repel if opposite).
                let dirsign = if same { -1.0 } else { 1.0 };
                painter.arrow(w2, egui::vec2(30.0 * dirsign, 0.0), egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
                painter.arrow(w1, egui::vec2(-30.0 * dirsign, 0.0), egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("B(r) = {}   F/L = {}   {}", fmt_si(lab.b_at(lab.dist * 1e-2), "T"),
                        fmt_si(lab.force_per_len(), "N/m"), if same { "attract" } else { "repel" }),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
        }
    });
}
