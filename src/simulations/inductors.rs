//! Inductors & Oscillations — inductance and LC/RLC transients (E&M final-unit
//! problems 53–58).
//!
//!  • RL circuit : build-up I = (ε/R)(1−e^{−t/τ}) or decay I = I₀e^{−t/τ},
//!    τ = L/R; stored energy U = ½LI².
//!  • Mutual inductance : EMF₂ = −M dI₁/dt, with M₁₂ = M₂₁.
//!  • LC oscillation : Q = Q₀cos(ωt), ω = 1/√(LC); energy sloshes between the
//!    capacitor (½Q²/C) and the inductor (½LI²).
//!  • RLC : damped oscillator — under / critical / over-damped regimes.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::line_plot;
use crate::state::AppState;

pub struct InductorsLabPlugin;

impl Plugin for InductorsLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InductorsLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimInductors)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Rl, Mutual, Lc, Rlc }

#[derive(Resource)]
pub struct InductorsLab {
    mode: Mode,
    emf: f32,   // ε (V)
    r: f32,     // R (Ω)
    l: f32,     // L (mH)
    c: f32,     // C (µF)
    building: bool, // RL: build-up vs. decay
    // Mutual.
    m: f32,        // mutual inductance (mH)
    didt: f32,     // dI₁/dt (A/s)
    // Animation.
    t: f32,
    running: bool,
}

impl Default for InductorsLab {
    fn default() -> Self {
        Self {
            mode: Mode::Rl,
            emf: 10.0, r: 100.0, l: 50.0, c: 10.0,
            building: true, m: 20.0, didt: 500.0,
            t: 0.0, running: false,
        }
    }
}

impl InductorsLab {
    fn l_h(&self) -> f32 { self.l * 1e-3 }
    fn c_f(&self) -> f32 { self.c * 1e-6 }

    fn tau_rl(&self) -> f32 { self.l_h() / self.r }
    fn i_rl(&self, t: f32) -> f32 {
        let i0 = self.emf / self.r;
        if self.building { i0 * (1.0 - (-t / self.tau_rl()).exp()) }
        else { i0 * (-t / self.tau_rl()).exp() }
    }
    fn u_inductor(&self, i: f32) -> f32 { 0.5 * self.l_h() * i * i }

    fn omega_lc(&self) -> f32 { 1.0 / (self.l_h() * self.c_f()).sqrt() }
    fn q_lc(&self, t: f32) -> f32 {
        // Q₀ taken as Cε; underdamped RLC if R>0.
        let q0 = self.c_f() * self.emf;
        if self.mode == Mode::Lc {
            q0 * (self.omega_lc() * t).cos()
        } else {
            // RLC: γ = R/2L.
            let gamma = self.r / (2.0 * self.l_h());
            let w0 = self.omega_lc();
            if gamma < w0 {
                let wd = (w0 * w0 - gamma * gamma).sqrt();
                q0 * (-gamma * t).exp() * (wd * t).cos()
            } else if (gamma - w0).abs() < 1e-3 * w0 {
                q0 * (-gamma * t).exp() * (1.0 + gamma * t)
            } else {
                // Overdamped: two real roots.
                let s = (gamma * gamma - w0 * w0).sqrt();
                let (r1, r2) = (-gamma + s, -gamma - s);
                // Q(0)=q0, Q'(0)=0 ⇒ coefficients.
                let a = q0 * r2 / (r2 - r1);
                let b = -q0 * r1 / (r2 - r1);
                a * (r1 * t).exp() + b * (r2 * t).exp()
            }
        }
    }
    /// Damping regime label for RLC.
    fn regime(&self) -> &'static str {
        let gamma = self.r / (2.0 * self.l_h());
        let w0 = self.omega_lc();
        if (gamma - w0).abs() < 0.02 * w0 { "critically damped" }
        else if gamma < w0 { "underdamped" }
        else { "overdamped" }
    }
    fn r_critical(&self) -> f32 { 2.0 * (self.l_h() / self.c_f()).sqrt() }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<InductorsLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    if lab.running && lab.mode != Mode::Mutual {
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        lab.t += dt * tscale(&lab);
        if lab.t > tmax(&lab) { lab.t = 0.0; }
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

/// Real seconds shown per wall-clock second (transients are very fast).
fn tscale(lab: &InductorsLab) -> f32 {
    match lab.mode {
        Mode::Rl => lab.tau_rl() * 2.0,
        Mode::Lc | Mode::Rlc => std::f32::consts::TAU / lab.omega_lc() * 1.5,
        Mode::Mutual => 1.0,
    }
}
fn tmax(lab: &InductorsLab) -> f32 {
    match lab.mode {
        Mode::Rl => lab.tau_rl() * 6.0,
        Mode::Lc | Mode::Rlc => std::f32::consts::TAU / lab.omega_lc() * 5.0,
        Mode::Mutual => 1.0,
    }
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut InductorsLab) {
    egui::SidePanel::left("inductors_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Inductors & Oscillations").size(17.0)
                .color(egui::Color32::from_rgb(140, 220, 200)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Rl, "RL");
                ui.selectable_value(&mut lab.mode, Mode::Mutual, "Mutual");
                ui.selectable_value(&mut lab.mode, Mode::Lc, "LC");
                ui.selectable_value(&mut lab.mode, Mode::Rlc, "RLC");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Rl => {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut lab.building, true, "Build-up");
                        ui.selectable_value(&mut lab.building, false, "Decay");
                    });
                    ui.label(egui::RichText::new(if lab.building { "I = (ε/R)(1 − e^{−t/τ})" } else { "I = I₀ e^{−t/τ}" })
                        .italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.emf, 1.0..=24.0).text("ε (V)"));
                    ui.add(egui::Slider::new(&mut lab.r, 1.0..=500.0).text("R (Ω)"));
                    ui.add(egui::Slider::new(&mut lab.l, 1.0..=500.0).text("L (mH)"));
                    ui.separator();
                    grid_kv(ui, "rl_live", &[
                        ("time constant τ = L/R", fmt_si(lab.tau_rl(), "s")),
                        ("final current ε/R", format!("{:.3} A", lab.emf / lab.r)),
                        ("I at t", format!("{:.4} A", lab.i_rl(lab.t))),
                        ("U = ½LI²", fmt_si(lab.u_inductor(lab.i_rl(lab.t)), "J")),
                    ]);
                    run_row(ui, lab);
                }
                Mode::Mutual => {
                    ui.label(egui::RichText::new("EMF₂ = −M·dI₁/dt   (and M₁₂ = M₂₁ always)")
                        .italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.m, 0.1..=200.0).text("mutual M (mH)"));
                    ui.add(egui::Slider::new(&mut lab.didt, -5000.0..=5000.0).text("dI₁/dt (A/s)"));
                    ui.separator();
                    grid_kv(ui, "mut_live", &[
                        ("induced EMF₂", format!("{:.3} V", -lab.m * 1e-3 * lab.didt)),
                        ("|EMF₂|", fmt_si((lab.m * 1e-3 * lab.didt).abs(), "V")),
                    ]);
                    ui.label(egui::RichText::new("A faster current change in coil 1 induces a larger EMF in coil 2.")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                }
                Mode::Lc => {
                    ui.label(egui::RichText::new("Q = Q₀cos(ωt),  ω = 1/√(LC)")
                        .italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.emf, 1.0..=24.0).text("initial ε (sets Q₀=Cε)"));
                    ui.add(egui::Slider::new(&mut lab.l, 1.0..=500.0).text("L (mH)"));
                    ui.add(egui::Slider::new(&mut lab.c, 0.1..=100.0).text("C (µF)"));
                    ui.separator();
                    let f = lab.omega_lc() / std::f32::consts::TAU;
                    grid_kv(ui, "lc_live", &[
                        ("ω = 1/√(LC)", format!("{:.1} rad/s", lab.omega_lc())),
                        ("frequency f", fmt_si(f, "Hz")),
                        ("period T", fmt_si(1.0 / f, "s")),
                        ("Q₀ = Cε", format!("{:.2} µC", lab.c_f() * lab.emf * 1e6)),
                    ]);
                    ui.label(egui::RichText::new("Energy sloshes between ½Q²/C (capacitor) and ½LI² (inductor).")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                    run_row(ui, lab);
                }
                Mode::Rlc => {
                    ui.label(egui::RichText::new("Damped: γ = R/2L vs ω₀ = 1/√(LC)")
                        .italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.emf, 1.0..=24.0).text("initial ε (Q₀=Cε)"));
                    ui.add(egui::Slider::new(&mut lab.r, 0.0..=500.0).text("R (Ω)"));
                    ui.add(egui::Slider::new(&mut lab.l, 1.0..=500.0).text("L (mH)"));
                    ui.add(egui::Slider::new(&mut lab.c, 0.1..=100.0).text("C (µF)"));
                    ui.separator();
                    grid_kv(ui, "rlc_live", &[
                        ("ω₀ = 1/√(LC)", format!("{:.1} rad/s", lab.omega_lc())),
                        ("γ = R/2L", format!("{:.1} s⁻¹", lab.r / (2.0 * lab.l_h()))),
                        ("critical R", format!("{:.1} Ω", lab.r_critical())),
                        ("regime", lab.regime().into()),
                    ]);
                    run_row(ui, lab);
                }
            }
        });
}

fn run_row(ui: &mut egui::Ui, lab: &mut InductorsLab) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(if lab.running { "Pause" } else { "Run" }).clicked() { lab.running = !lab.running; }
        if ui.button("Reset").clicked() { lab.running = false; lab.t = 0.0; }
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

fn scene(ctx: &egui::Context, lab: &InductorsLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        if lab.mode == Mode::Mutual {
            draw_mutual(&painter, rect, lab);
            return;
        }

        // Schematic band on top, plot below.
        let diag = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.top() + 170.0));
        draw_circuit(&painter, diag, lab);

        let n = 240;
        let tm = tmax(lab);
        let plot = egui::Rect::from_min_max(egui::pos2(rect.left() + 34.0, diag.bottom() + 8.0),
            rect.max - egui::vec2(20.0, 24.0));
        let (samples, ylbl, color, val): (Vec<(f32, f32)>, &str, egui::Color32, f32) = match lab.mode {
            Mode::Rl => {
                let s = (0..=n).map(|i| { let t = tm * i as f32 / n as f32; (t, lab.i_rl(t)) }).collect();
                (s, "I (A)", egui::Color32::from_rgb(255, 210, 100), lab.i_rl(lab.t))
            }
            _ => {
                let q0 = (lab.c_f() * lab.emf).max(1e-12);
                let s = (0..=n).map(|i| { let t = tm * i as f32 / n as f32; (t, lab.q_lc(t) / q0) }).collect();
                (s, "Q / Q₀", egui::Color32::from_rgb(120, 200, 230), lab.q_lc(lab.t) / q0)
            }
        };
        line_plot(&painter, plot, &samples, Some((lab.t, val)), color, "t (s)", ylbl);
        let title = match lab.mode {
            Mode::Rl => if lab.building { "RL build-up" } else { "RL decay" },
            Mode::Lc => "LC oscillation (lossless)",
            Mode::Rlc => lab.regime(),
            Mode::Mutual => "",
        };
        painter.text(diag.left_top() + egui::vec2(12.0, 8.0), egui::Align2::LEFT_TOP, title,
            egui::FontId::proportional(14.0), egui::Color32::from_rgb(170, 165, 210));
    });
}

/// Draws an inductor symbol (a row of bumps) between a and b.
fn draw_inductor(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, col: egui::Color32) {
    let d = b - a;
    let len = d.length();
    let dir = d / len;
    let perp = egui::vec2(-dir.y, dir.x);
    let bumps = 4;
    let mut pts = vec![a];
    let seg = len / bumps as f32;
    for i in 0..bumps {
        let base = a + dir * (seg * (i as f32 + 0.5));
        for k in 1..5 {
            let ang = std::f32::consts::PI * k as f32 / 5.0;
            pts.push(base - dir * (seg * 0.5 * ang.cos()) + perp * (seg * 0.45 * ang.sin()));
        }
    }
    pts.push(b);
    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, col)));
}

/// Schematic for the RL / LC / RLC modes — a single series loop with the
/// components present in the current mode.
fn draw_circuit(painter: &egui::Painter, area: egui::Rect, lab: &InductorsLab) {
    painter.rect_filled(area, 0.0, egui::Color32::from_rgb(12, 12, 20));
    let c = egui::pos2(area.center().x, area.center().y + 8.0);
    let w = 150.0; let h = 50.0;
    let tl = c + egui::vec2(-w, -h); let tr = c + egui::vec2(w, -h);
    let bl = c + egui::vec2(-w, h);  let br = c + egui::vec2(w, h);
    let wire = egui::Stroke::new(2.0, egui::Color32::from_rgb(150, 160, 200));
    // Bottom + sides are plain wire; top/right hold components.
    painter.line_segment([bl, br], wire);
    painter.line_segment([tl, bl], wire);
    painter.line_segment([tr, br], wire);

    let amber = egui::Color32::from_rgb(255, 210, 100);
    let cyan = egui::Color32::from_rgb(120, 200, 230);
    let teal = egui::Color32::from_rgb(140, 220, 200);

    // Top edge: split into up-to-three component slots.
    let p0 = tl; let p1 = c + egui::vec2(-w * 0.45, -h);
    let p2 = c + egui::vec2(w * 0.0, -h); let p3 = c + egui::vec2(w * 0.5, -h); let p4 = tr;

    match lab.mode {
        Mode::Rl => {
            // Battery (build-up only) — resistor — inductor.
            painter.line_segment([p0, p1], wire);
            resistor_zig(painter, p1, p2, amber, &format!("R={:.0}", lab.r));
            draw_inductor(painter, p2, p4, teal);
            painter.text(c + egui::vec2(w * 0.6, -h - 12.0), egui::Align2::CENTER_BOTTOM,
                &format!("L={:.0}mH", lab.l), egui::FontId::proportional(11.0), teal);
            if lab.building { battery_sym(painter, egui::pos2(c.x - w, c.y), &format!("ε={:.0}", lab.emf)); }
            else {
                // Decay: a closed switch shorting the source.
                painter.text(egui::pos2(c.x - w, c.y), egui::Align2::CENTER_CENTER, "—",
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(120, 230, 160));
            }
        }
        Mode::Lc => {
            // Capacitor — inductor.
            painter.line_segment([p0, p1], wire);
            cap_sym(painter, c + egui::vec2(-w * 0.7, 0.0)); // on the left rail
            draw_inductor(painter, p1, p4, teal);
            painter.text(c + egui::vec2(-w - 4.0, -18.0), egui::Align2::RIGHT_CENTER,
                &format!("C={:.0}µF", lab.c), egui::FontId::proportional(11.0), cyan);
            painter.text(c + egui::vec2(0.0, -h - 12.0), egui::Align2::CENTER_BOTTOM,
                &format!("L={:.0}mH", lab.l), egui::FontId::proportional(11.0), teal);
        }
        Mode::Rlc => {
            // Capacitor (left rail) — resistor — inductor.
            cap_sym(painter, c + egui::vec2(-w, 0.0));
            painter.line_segment([p0, p2], wire);
            resistor_zig(painter, p2, p3, amber, &format!("R={:.0}", lab.r));
            draw_inductor(painter, p3, p4, teal);
            painter.text(c + egui::vec2(-w - 4.0, -18.0), egui::Align2::RIGHT_CENTER,
                &format!("C={:.0}µF", lab.c), egui::FontId::proportional(11.0), cyan);
            painter.text(c + egui::vec2(w * 0.7, -h - 12.0), egui::Align2::CENTER_BOTTOM,
                &format!("L={:.0}mH", lab.l), egui::FontId::proportional(11.0), teal);
        }
        Mode::Mutual => {}
    }
}

fn resistor_zig(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, col: egui::Color32, label: &str) {
    let d = b - a; let n = 6;
    let perp = egui::vec2(-d.y, d.x).normalized() * 6.0;
    let mut pts = vec![a];
    for i in 1..n {
        let base = a + d * (i as f32 / n as f32);
        pts.push(base + perp * if i % 2 == 0 { 1.0 } else { -1.0 });
    }
    pts.push(b);
    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, col)));
    painter.text(a + d * 0.5 + egui::vec2(0.0, -14.0), egui::Align2::CENTER_CENTER, label,
        egui::FontId::proportional(11.0), col);
}

fn cap_sym(painter: &egui::Painter, c: egui::Pos2) {
    let col = egui::Stroke::new(3.0, egui::Color32::from_rgb(120, 200, 230));
    painter.line_segment([c + egui::vec2(-8.0, -10.0), c + egui::vec2(-8.0, 10.0)], col);
    painter.line_segment([c + egui::vec2(8.0, -10.0), c + egui::vec2(8.0, 10.0)], col);
}

fn battery_sym(painter: &egui::Painter, c: egui::Pos2, label: &str) {
    painter.line_segment([c + egui::vec2(0.0, -10.0), c + egui::vec2(0.0, 10.0)], egui::Stroke::new(3.0, egui::Color32::from_rgb(120, 230, 160)));
    painter.line_segment([c + egui::vec2(8.0, -5.0), c + egui::vec2(8.0, 5.0)], egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(c + egui::vec2(4.0, 18.0), egui::Align2::CENTER_CENTER, label,
        egui::FontId::proportional(11.0), egui::Color32::from_rgb(120, 230, 160));
}

fn draw_mutual(painter: &egui::Painter, rect: egui::Rect, lab: &InductorsLab) {
    let cy = rect.center().y;
    // Two coils drawn as a series of loops.
    let coil = |painter: &egui::Painter, cx: f32, col: egui::Color32| {
        for k in 0..6 {
            let x = cx - 40.0 + k as f32 * 16.0;
            painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                center: egui::pos2(x, cy), radius: egui::vec2(8.0, 34.0),
                fill: egui::Color32::TRANSPARENT, stroke: egui::Stroke::new(2.0, col),
            }));
        }
    };
    coil(painter, rect.center().x - 110.0, egui::Color32::from_rgb(255, 210, 100));
    coil(painter, rect.center().x + 110.0, egui::Color32::from_rgb(120, 200, 230));
    painter.text(egui::pos2(rect.center().x - 110.0, cy + 60.0), egui::Align2::CENTER_CENTER, "coil 1 (dI₁/dt)",
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 210, 100));
    painter.text(egui::pos2(rect.center().x + 110.0, cy + 60.0), egui::Align2::CENTER_CENTER, "coil 2 (EMF₂)",
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 200, 230));
    // Coupling arrow whose size tracks |EMF₂|.
    let emf2 = -lab.m * 1e-3 * lab.didt;
    let len = (emf2.abs() * 0.4).clamp(6.0, 80.0);
    painter.arrow(egui::pos2(rect.center().x - 40.0, cy), egui::vec2(if emf2 >= 0.0 { len } else { -len }, 0.0),
        egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("M = {}   EMF₂ = {:.3} V", fmt_si(lab.m * 1e-3, "H"), emf2),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}
