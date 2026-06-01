//! Charges in Fields — the magnetic force on moving charges (E&M Magnetism
//! problems 33, 34 & 35).
//!
//!  • Lorentz force : F = qv × B. Magnitude qvB·sinθ; direction by the
//!    right-hand rule (flipped for negative q). Parallel to B ⇒ zero force.
//!  • Circular motion : qvB = mv²/r ⇒ r = mv/qB, period T = 2πm/qB (speed-
//!    independent!), cyclotron frequency f = qB/2πm.
//!  • Velocity selector : crossed E perp. B; only v = E/B passes undeflected.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct MagChargesPlugin;

impl Plugin for MagChargesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MagCharges>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimMagCharges)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Lorentz, Circular, Selector }

#[derive(Resource)]
pub struct MagCharges {
    mode: Mode,
    q: f32,     // charge (µC, sign matters)
    v: f32,     // speed (×10⁵ m/s)
    b: f32,     // field (T)
    theta: f32, // angle between v and B (deg) — Lorentz mode
    mass: f32,  // particle mass (×10⁻²⁷ kg)
    e_field: f32, // E (×10³ V/m) — selector mode
    // Animation.
    phase: f32,
    sel_x: f32,
    playing: bool,
}

impl Default for MagCharges {
    fn default() -> Self {
        Self {
            mode: Mode::Lorentz,
            q: 1.0, v: 5.0, b: 0.5, theta: 90.0, mass: 1.67,
            e_field: 25.0, phase: 0.0, sel_x: 0.0, playing: true,
        }
    }
}

impl MagCharges {
    fn qc(&self) -> f32 { self.q * 1e-6 }
    fn speed(&self) -> f32 { self.v * 1e5 }
    fn mass_kg(&self) -> f32 { self.mass * 1e-27 }

    fn lorentz_f(&self) -> f32 { self.qc().abs() * self.speed() * self.b * self.theta.to_radians().sin() }
    fn radius(&self) -> f32 { self.mass_kg() * self.speed() / (self.qc().abs() * self.b) }
    fn period(&self) -> f32 { std::f32::consts::TAU * self.mass_kg() / (self.qc().abs() * self.b) }
    fn cyclotron_f(&self) -> f32 { self.qc().abs() * self.b / (std::f32::consts::TAU * self.mass_kg()) }
    fn select_v(&self) -> f32 { self.e_field * 1e3 / self.b }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<MagCharges>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    if lab.playing {
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        match lab.mode {
            Mode::Circular => { lab.phase += dt * 1.2; ctx.request_repaint(); }
            Mode::Selector => {
                lab.sel_x += dt * 0.5;
                if lab.sel_x > 1.0 { lab.sel_x = 0.0; }
                ctx.request_repaint();
            }
            _ => {}
        }
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut MagCharges) {
    egui::SidePanel::left("mag_charges_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Charges in Fields").size(18.0)
                .color(egui::Color32::from_rgb(150, 170, 255)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Lorentz, "Lorentz F");
                ui.selectable_value(&mut lab.mode, Mode::Circular, "Circular");
                ui.selectable_value(&mut lab.mode, Mode::Selector, "Selector");
            });
            ui.add_space(2.0);

            ui.add(egui::Slider::new(&mut lab.q, -5.0..=5.0).text("charge q (µC)"));
            ui.add(egui::Slider::new(&mut lab.v, 0.1..=20.0).text("speed v (×10⁵ m/s)"));
            ui.add(egui::Slider::new(&mut lab.b, 0.05..=2.0).text("field B (T)"));

            match lab.mode {
                Mode::Lorentz => {
                    ui.add(egui::Slider::new(&mut lab.theta, 0.0..=180.0).text("angle (v,B) (°)"));
                    ui.separator();
                    ui.label(egui::RichText::new("F = qv × B,  |F| = qvB·sinθ").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    grid_kv(ui, "lz_live", &[
                        ("|F|", fmt_si(lab.lorentz_f(), "N")),
                        ("direction", if lab.qc() >= 0.0 { "RHR of v×B".into() } else { "opposite (q<0)".into() }),
                    ]);
                    ui.label(egui::RichText::new("θ=0 ⇒ F=0 (parallel); θ=90° ⇒ maximum.")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                }
                Mode::Circular => {
                    ui.add(egui::Slider::new(&mut lab.mass, 0.1..=40.0).text("mass (×10⁻²⁷ kg)"));
                    ui.separator();
                    ui.label(egui::RichText::new("qvB = mv²/r ⇒ r = mv/qB").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    grid_kv(ui, "cr_live", &[
                        ("radius r", fmt_si(lab.radius(), "m")),
                        ("period T", fmt_si(lab.period(), "s")),
                        ("cyclotron f", fmt_si(lab.cyclotron_f(), "Hz")),
                    ]);
                    ui.label(egui::RichText::new("T and f are independent of speed the cyclotron principle.")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                    if ui.button(if lab.playing { "Pause" } else { "Play" }).clicked() { lab.playing = !lab.playing; }
                }
                Mode::Selector => {
                    ui.add(egui::Slider::new(&mut lab.e_field, 1.0..=200.0).text("E (×10³ V/m)"));
                    ui.separator();
                    ui.label(egui::RichText::new("undeflected when qE = qvB ⇒ v = E/B").italics()
                        .color(egui::Color32::from_rgb(130, 120, 200)));
                    grid_kv(ui, "sel_live", &[
                        ("select speed E/B", format!("{:.3e} m/s", lab.select_v())),
                        ("your v", format!("{:.3e} m/s", lab.speed())),
                        ("electric force qE", fmt_si(lab.qc().abs() * lab.e_field * 1e3, "N")),
                        ("magnetic force qvB", fmt_si(lab.qc().abs() * lab.speed() * lab.b, "N")),
                    ]);
                    let pass = (lab.speed() - lab.select_v()).abs() / lab.select_v() < 0.03;
                    ui.label(egui::RichText::new(if pass { "PASSES straight through (forces balance)." }
                        else if lab.speed() > lab.select_v() { "deflected: magnetic force wins (too fast)." }
                        else { "deflected: electric force wins (too slow)." })
                        .size(11.5).color(if pass { egui::Color32::from_rgb(120, 230, 160) } else { egui::Color32::from_rgb(255, 150, 110) }));
                    if ui.button(if lab.playing { "Pause" } else { "Play" }).clicked() { lab.playing = !lab.playing; }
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

/// Draws a field of ⊗ symbols (B into the page).
fn draw_b_into_page(painter: &egui::Painter, area: egui::Rect) {
    let col = egui::Color32::from_rgb(70, 80, 120);
    let step = 46.0;
    let mut y = area.top() + 30.0;
    while y < area.bottom() - 10.0 {
        let mut x = area.left() + 30.0;
        while x < area.right() - 10.0 {
            let c = egui::pos2(x, y);
            painter.circle_stroke(c, 5.0, egui::Stroke::new(1.0, col));
            painter.line_segment([c + egui::vec2(-3.5, -3.5), c + egui::vec2(3.5, 3.5)], egui::Stroke::new(1.0, col));
            painter.line_segment([c + egui::vec2(-3.5, 3.5), c + egui::vec2(3.5, -3.5)], egui::Stroke::new(1.0, col));
            x += step;
        }
        y += step;
    }
}

fn scene(ctx: &egui::Context, lab: &MagCharges) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let pos = lab.qc() >= 0.0;
        let qcol = if pos { egui::Color32::from_rgb(255, 120, 120) } else { egui::Color32::from_rgb(120, 170, 255) };

        match lab.mode {
            Mode::Lorentz => {
                draw_b_into_page(&painter, rect);
                let c = rect.center();
                painter.circle_filled(c, 8.0, qcol);
                painter.text(c, egui::Align2::CENTER_CENTER, if pos { "+" } else { "−" },
                    egui::FontId::proportional(13.0), egui::Color32::BLACK);
                // v in the plane at angle θ from B (take B as "into page"; show v as an arrow).
                let vdir = egui::vec2(lab.theta.to_radians().cos(), lab.theta.to_radians().sin());
                painter.arrow(c, vdir * 80.0, egui::Stroke::new(2.5, egui::Color32::from_rgb(255, 204, 77)));
                painter.text(c + vdir * 90.0, egui::Align2::CENTER_CENTER, "v",
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 204, 77));
                // F = qv×B. With B into page (−z), v in xy-plane: v×B direction = rotate v by −90° (×sign of q).
                let fdir = if pos { egui::vec2(vdir.y, -vdir.x) } else { egui::vec2(-vdir.y, vdir.x) };
                // Length scales with sinθ, so it vanishes as v becomes parallel to B.
                let flen = 80.0 * lab.theta.to_radians().sin();
                if flen > 1.0 {
                    painter.arrow(c, fdir * flen, egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 230, 160)));
                    painter.text(c + fdir * (flen + 12.0), egui::Align2::CENTER_CENTER, "F",
                        egui::FontId::proportional(13.0), egui::Color32::from_rgb(120, 230, 160));
                }
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("B into page ⊗   |F| = {}", fmt_si(lab.lorentz_f(), "N")),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::Circular => {
                draw_b_into_page(&painter, rect);
                let c = rect.center();
                // Map the real radius to pixels, clamped so it stays on screen.
                let max_r = (rect.height().min(rect.width())) * 0.36;
                let rpx = (lab.radius() * 6e5).clamp(30.0, max_r);
                painter.circle_stroke(c, rpx, egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 100, 150)));
                let ang = if pos { lab.phase } else { -lab.phase };
                let p = c + egui::vec2(ang.cos(), ang.sin()) * rpx;
                painter.circle_filled(p, 8.0, qcol);
                // Velocity (tangent) and centripetal force (inward).
                let tang = egui::vec2(-ang.sin(), ang.cos()) * if pos { 1.0 } else { -1.0 };
                painter.arrow(p, tang * 36.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 204, 77)));
                painter.arrow(p, (c - p).normalized() * 30.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("r = {}   T = {}   f = {}", fmt_si(lab.radius(), "m"), fmt_si(lab.period(), "s"), fmt_si(lab.cyclotron_f(), "Hz")),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::Selector => {
                // Horizontal channel: E vertical, B into page; particle travels right.
                let mid = rect.center().y;
                let x0 = rect.left() + 60.0; let x1 = rect.right() - 60.0;
                // Plates.
                painter.line_segment([egui::pos2(x0, mid - 70.0), egui::pos2(x1, mid - 70.0)], egui::Stroke::new(4.0, egui::Color32::from_rgb(255, 120, 120)));
                painter.line_segment([egui::pos2(x0, mid + 70.0), egui::pos2(x1, mid + 70.0)], egui::Stroke::new(4.0, egui::Color32::from_rgb(120, 170, 255)));
                // E arrows (down) + B symbols.
                for k in 0..6 {
                    let x = x0 + (x1 - x0) * (k as f32 + 0.5) / 6.0;
                    painter.arrow(egui::pos2(x, mid - 60.0), egui::vec2(0.0, 120.0), egui::Stroke::new(1.0, egui::Color32::from_rgb(150, 110, 110)));
                }
                // Particle path: deflection depends on v vs E/B.
                let ratio = (lab.speed() - lab.select_v()) / lab.select_v();
                let prog = lab.sel_x;
                let px = x0 + (x1 - x0) * prog;
                let py = mid + ratio.clamp(-1.0, 1.0) * 60.0 * prog; // net force bends it over the channel
                painter.circle_filled(egui::pos2(px, py), 7.0, qcol);
                painter.arrow(egui::pos2(px, py), egui::vec2(26.0, 0.0), egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 204, 77)));
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("v = {:.2e}   E/B = {:.2e} m/s   (top plate + , B ⊗)", lab.speed(), lab.select_v()),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
        }
    });
}
