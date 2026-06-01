//! Circuits Lab — DC analysis & the RC transient (E&M Circuits problems 27–32).
//!
//!  • Two-loop (Kirchhoff) : two batteries and three resistors. KVL on each loop
//!    + KCL at the node give a 2×2 system solved for the branch currents, and the
//!    power dissipated in each resistor (P = I²R) — series-vs-parallel intuition.
//!  • Wheatstone bridge : four resistors in a diamond with a galvanometer across
//!    the middle. Balanced (no bridge current) when R₁/R₂ = R₃/R₄.
//!  • RC circuit : charge/discharge through R with τ = RC. Q(t) = Cε(1−e^{−t/τ})
//!    or Q₀e^{−t/τ}; shows the t→0 (wire) and t→∞ (open) limits.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::line_plot;
use crate::state::AppState;

pub struct CircuitsLabPlugin;

impl Plugin for CircuitsLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CircuitsLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimCircuits)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { TwoLoop, Wheatstone, Rc }

#[derive(Resource)]
pub struct CircuitsLab {
    mode: Mode,
    // Two-loop: emf1, emf2 and resistors r1, r2, r3 (r3 is the shared middle branch).
    emf1: f32, emf2: f32, r1: f32, r2: f32, r3: f32,
    // Wheatstone: r1..r4 (reuse r1,r2,r3 + r4), galvanometer reading derived.
    r4: f32, bridge_emf: f32, rg: f32,
    // RC.
    emf: f32, r_rc: f32, c_rc: f32, // ε, R, C(µF)
    charging: bool,
    t: f32,
    running: bool,
}

impl Default for CircuitsLab {
    fn default() -> Self {
        Self {
            mode: Mode::TwoLoop,
            emf1: 12.0, emf2: 6.0, r1: 4.0, r2: 3.0, r3: 6.0,
            r4: 6.0, bridge_emf: 10.0, rg: 50.0,
            emf: 9.0, r_rc: 1000.0, c_rc: 100.0,
            charging: true, t: 0.0, running: false,
        }
    }
}

/// Two-loop solution: branch currents through r1, r2 and the shared r3.
struct TwoLoopSol { i1: f32, i2: f32, i3: f32 }

impl CircuitsLab {
    /// Solve the classic two-loop network where r3 is the common middle branch.
    /// Mesh/branch form: ε1 = i1·r1 + i3·r3, ε2 = i2·r2 + i3·r3, i3 = i1 + i2.
    fn two_loop(&self) -> TwoLoopSol {
        // Substitute i3 = i1 + i2:
        //  ε1 = i1(r1+r3) + i2·r3
        //  ε2 = i1·r3      + i2(r2+r3)
        let a = self.r1 + self.r3; let b = self.r3;
        let c = self.r3;          let d = self.r2 + self.r3;
        let det = a * d - b * c;
        let i1 = (self.emf1 * d - b * self.emf2) / det;
        let i2 = (a * self.emf2 - self.emf1 * c) / det;
        TwoLoopSol { i1, i2, i3: i1 + i2 }
    }

    fn tau(&self) -> f32 { self.r_rc * self.c_rc * 1e-6 }
    fn q_final(&self) -> f32 { self.c_rc * 1e-6 * self.emf } // coulombs
    /// Charge at time t (C).
    fn q_at(&self, t: f32) -> f32 {
        let qf = self.q_final();
        if self.charging { qf * (1.0 - (-t / self.tau()).exp()) }
        else { qf * (-t / self.tau()).exp() }
    }
    /// Current at time t (A).
    fn i_at(&self, t: f32) -> f32 {
        let i0 = self.emf / self.r_rc;
        let mag = i0 * (-t / self.tau()).exp();
        if self.charging { mag } else { -mag }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<CircuitsLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    if lab.mode == Mode::Rc && lab.running {
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        lab.t += dt;
        if lab.t > lab.tau() * 6.0 { lab.t = 0.0; }
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut CircuitsLab) {
    egui::SidePanel::left("circuits_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Circuits Lab").size(18.0)
                .color(egui::Color32::from_rgb(255, 210, 100)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::TwoLoop, "Two-loop");
                ui.selectable_value(&mut lab.mode, Mode::Wheatstone, "Wheatstone");
                ui.selectable_value(&mut lab.mode, Mode::Rc, "RC");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::TwoLoop => two_loop_panel(ui, lab),
                Mode::Wheatstone => wheatstone_panel(ui, lab),
                Mode::Rc => rc_panel(ui, lab),
            }
        });
}

fn two_loop_panel(ui: &mut egui::Ui, lab: &mut CircuitsLab) {
    ui.label(egui::RichText::new("KVL (ΣV=0 around each loop) + KCL (i₃ = i₁+i₂) ⇒ solve for currents.")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.emf1, 0.0..=24.0).text("ε₁ (V)"));
    ui.add(egui::Slider::new(&mut lab.emf2, 0.0..=24.0).text("ε₂ (V)"));
    ui.add(egui::Slider::new(&mut lab.r1, 0.5..=20.0).text("R₁ (Ω)"));
    ui.add(egui::Slider::new(&mut lab.r2, 0.5..=20.0).text("R₂ (Ω)"));
    ui.add(egui::Slider::new(&mut lab.r3, 0.5..=20.0).text("R₃ middle (Ω)"));
    ui.separator();
    let s = lab.two_loop();
    grid_kv(ui, "tl_live", &[
        ("i₁ (through R₁)", format!("{:.3} A", s.i1)),
        ("i₂ (through R₂)", format!("{:.3} A", s.i2)),
        ("i₃ (through R₃)", format!("{:.3} A", s.i3)),
        ("P₁ = i₁²R₁", format!("{:.2} W", s.i1 * s.i1 * lab.r1)),
        ("P₂ = i₂²R₂", format!("{:.2} W", s.i2 * s.i2 * lab.r2)),
        ("P₃ = i₃²R₃", format!("{:.2} W", s.i3 * s.i3 * lab.r3)),
    ]);
    // Which resistor dissipates most.
    let powers = [("R₁", s.i1 * s.i1 * lab.r1), ("R₂", s.i2 * s.i2 * lab.r2), ("R₃", s.i3 * s.i3 * lab.r3)];
    let hottest = powers.iter().copied().fold(("", f32::MIN), |a, b| if b.1 > a.1 { b } else { a });
    ui.label(egui::RichText::new(format!("Hottest: {} at {:.2} W", hottest.0, hottest.1))
        .size(11.5).color(egui::Color32::from_rgb(255, 150, 110)));
}

fn wheatstone_panel(ui: &mut egui::Ui, lab: &mut CircuitsLab) {
    ui.label(egui::RichText::new("Balanced (no galvanometer current) when R₁/R₂ = R₃/R₄.")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.bridge_emf, 1.0..=24.0).text("supply ε (V)"));
    ui.add(egui::Slider::new(&mut lab.r1, 0.5..=50.0).text("R₁ (Ω)"));
    ui.add(egui::Slider::new(&mut lab.r2, 0.5..=50.0).text("R₂ (Ω)"));
    ui.add(egui::Slider::new(&mut lab.r3, 0.5..=50.0).text("R₃ (Ω)"));
    ui.add(egui::Slider::new(&mut lab.r4, 0.5..=50.0).text("R₄ (Ω)"));
    ui.separator();
    // Voltage at each midpoint (ideal galvanometer ≈ open: simple dividers).
    let va = lab.bridge_emf * lab.r2 / (lab.r1 + lab.r2);
    let vb = lab.bridge_emf * lab.r4 / (lab.r3 + lab.r4);
    let vg = va - vb;
    let ig = vg / lab.rg; // through a finite galvanometer Rg
    grid_kv(ui, "wh_live", &[
        ("R₁/R₂", format!("{:.3}", lab.r1 / lab.r2)),
        ("R₃/R₄", format!("{:.3}", lab.r3 / lab.r4)),
        ("bridge ΔV", format!("{:.3} V", vg)),
        ("galv. current", format!("{:.3} mA", ig * 1e3)),
        ("R₃ for balance", format!("{:.2} Ω", lab.r4 * lab.r1 / lab.r2)),
    ]);
    let balanced = vg.abs() < 1e-3;
    ui.label(egui::RichText::new(if balanced { "BALANCED no current through the galvanometer." }
        else { "Unbalanced current flows across the bridge." })
        .size(11.5).color(if balanced { egui::Color32::from_rgb(120, 230, 160) } else { egui::Color32::from_rgb(255, 150, 110) }));
}

fn rc_panel(ui: &mut egui::Ui, lab: &mut CircuitsLab) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut lab.charging, true, "Charging");
        ui.selectable_value(&mut lab.charging, false, "Discharging");
    });
    ui.label(egui::RichText::new(if lab.charging { "Q(t) = Cε(1 − e^{−t/RC})" } else { "Q(t) = Q₀ e^{−t/RC}" })
        .italics().color(egui::Color32::from_rgb(130, 120, 200)));
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.emf, 1.0..=24.0).text("ε (V)"));
    ui.add(egui::Slider::new(&mut lab.r_rc, 100.0..=10000.0).logarithmic(true).text("R (Ω)"));
    ui.add(egui::Slider::new(&mut lab.c_rc, 1.0..=1000.0).logarithmic(true).text("C (µF)"));
    ui.separator();
    grid_kv(ui, "rc_live", &[
        ("time constant τ = RC", format!("{:.3} s", lab.tau())),
        ("final charge Cε", format!("{:.1} µC", lab.q_final() * 1e6)),
        ("initial current ε/R", format!("{:.2} mA", lab.emf / lab.r_rc * 1e3)),
        ("Q at t", format!("{:.1} µC", lab.q_at(lab.t) * 1e6)),
        ("I at t", format!("{:.3} mA", lab.i_at(lab.t) * 1e3)),
        ("t / τ", format!("{:.2}", lab.t / lab.tau())),
    ]);
    ui.label(egui::RichText::new("t→0: capacitor acts like a wire (max current).  t→∞: like an open circuit (no current).")
        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(if lab.running { "Pause" } else { "Run" }).clicked() { lab.running = !lab.running; }
        if ui.button("Reset").clicked() { lab.running = false; lab.t = 0.0; }
    });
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

fn scene(ctx: &egui::Context, lab: &CircuitsLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let wire = egui::Stroke::new(2.0, egui::Color32::from_rgb(150, 160, 200));
        match lab.mode {
            Mode::TwoLoop => draw_two_loop(&painter, rect, lab, wire),
            Mode::Wheatstone => draw_wheatstone(&painter, rect, lab, wire),
            Mode::Rc => draw_rc(&painter, rect, lab),
        }
    });
}

fn resistor(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, label: &str) {
    // Zig-zag resistor between a and b.
    let d = b - a;
    let n = 6;
    let mut pts = vec![a];
    let perp = egui::vec2(-d.y, d.x).normalized() * 6.0;
    for i in 1..n {
        let t = i as f32 / n as f32;
        let base = a + d * t;
        pts.push(base + perp * if i % 2 == 0 { 1.0 } else { -1.0 });
    }
    pts.push(b);
    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 210, 100))));
    let mid = a + d * 0.5;
    painter.text(mid + egui::vec2(-d.y, d.x).normalized() * 14.0, egui::Align2::CENTER_CENTER, label,
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 210, 100));
}

fn battery(painter: &egui::Painter, c: egui::Pos2, label: &str) {
    painter.line_segment([c + egui::vec2(0.0, -10.0), c + egui::vec2(0.0, 10.0)], egui::Stroke::new(3.0, egui::Color32::from_rgb(120, 230, 160)));
    painter.line_segment([c + egui::vec2(8.0, -5.0), c + egui::vec2(8.0, 5.0)], egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(c + egui::vec2(4.0, 18.0), egui::Align2::CENTER_CENTER, label,
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 230, 160));
}

fn draw_two_loop(painter: &egui::Painter, rect: egui::Rect, lab: &CircuitsLab, wire: egui::Stroke) {
    let cx = rect.center().x; let cy = rect.center().y;
    let w = 200.0; let h = 120.0;
    let tl = egui::pos2(cx - w, cy - h); let tr = egui::pos2(cx + w, cy - h);
    let bl = egui::pos2(cx - w, cy + h); let br = egui::pos2(cx + w, cy + h);
    let tm = egui::pos2(cx, cy - h); let bm = egui::pos2(cx, cy + h);
    // Outer rails.
    painter.line_segment([tl, tm], wire); painter.line_segment([tm, tr], wire);
    painter.line_segment([bl, bm], wire); painter.line_segment([bm, br], wire);
    painter.line_segment([tl, bl], wire); painter.line_segment([tr, br], wire);
    painter.line_segment([tm, bm], wire); // middle branch
    // Components: ε1 left, R1 top-left; ε2 right, R2 top-right; R3 middle.
    battery(painter, egui::pos2(cx - w, cy), &format!("ε₁={:.0}", lab.emf1));
    battery(painter, egui::pos2(cx + w, cy), &format!("ε₂={:.0}", lab.emf2));
    resistor(painter, tl, tm, &format!("R₁={:.0}", lab.r1));
    resistor(painter, tm, tr, &format!("R₂={:.0}", lab.r2));
    resistor(painter, tm, bm, &format!("R₃={:.0}", lab.r3));
    let s = lab.two_loop();
    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("i₁={:.2}A  i₂={:.2}A  i₃={:.2}A", s.i1, s.i2, s.i3),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}

fn draw_wheatstone(painter: &egui::Painter, rect: egui::Rect, lab: &CircuitsLab, wire: egui::Stroke) {
    let c = rect.center();
    let top = c + egui::vec2(0.0, -110.0);
    let bot = c + egui::vec2(0.0, 110.0);
    let left = c + egui::vec2(-130.0, 0.0);
    let right = c + egui::vec2(130.0, 0.0);
    resistor(painter, top, left, &format!("R₁={:.0}", lab.r1));
    resistor(painter, left, bot, &format!("R₂={:.0}", lab.r2));
    resistor(painter, top, right, &format!("R₃={:.0}", lab.r3));
    resistor(painter, right, bot, &format!("R₄={:.0}", lab.r4));
    painter.line_segment([left, right], wire); // galvanometer branch
    painter.circle_stroke(c, 12.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(c, egui::Align2::CENTER_CENTER, "G", egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 230, 160));
    battery(painter, egui::pos2(c.x, bot.y + 30.0), &format!("ε={:.0}", lab.bridge_emf));
    painter.line_segment([top, egui::pos2(c.x, top.y - 30.0)], wire);
    let va = lab.bridge_emf * lab.r2 / (lab.r1 + lab.r2);
    let vb = lab.bridge_emf * lab.r4 / (lab.r3 + lab.r4);
    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("ΔV across G = {:.3} V", va - vb),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}

fn draw_rc(painter: &egui::Painter, rect: egui::Rect, lab: &CircuitsLab) {
    // Left: schematic. Right: Q(t) and I(t) plots.
    let sch = egui::Rect::from_min_max(rect.min, egui::pos2(rect.left() + 230.0, rect.bottom()));
    let c = sch.center();
    let wire = egui::Stroke::new(2.0, egui::Color32::from_rgb(150, 160, 200));
    let w = 70.0; let h = 70.0;
    let tl = c + egui::vec2(-w, -h); let tr = c + egui::vec2(w, -h);
    let bl = c + egui::vec2(-w, h); let br = c + egui::vec2(w, h);
    painter.line_segment([tl, tr], wire);
    painter.line_segment([tl, bl], wire);
    painter.line_segment([tr, br], wire);
    painter.line_segment([bl, br], wire);
    resistor(painter, tl, tr, &format!("R={:.0}", lab.r_rc));
    // Capacitor on the right side.
    let capc = c + egui::vec2(w, 0.0);
    painter.line_segment([capc + egui::vec2(-8.0, -8.0), capc + egui::vec2(8.0, -8.0)], egui::Stroke::new(3.0, egui::Color32::from_rgb(120, 200, 230)));
    painter.line_segment([capc + egui::vec2(-8.0, 8.0), capc + egui::vec2(8.0, 8.0)], egui::Stroke::new(3.0, egui::Color32::from_rgb(120, 200, 230)));
    if lab.charging { battery(painter, c + egui::vec2(-w, 0.0), &format!("ε={:.0}", lab.emf)); }

    // Plots.
    let tmax = lab.tau() * 6.0;
    let n = 160;
    let qs: Vec<(f32, f32)> = (0..=n).map(|i| { let t = tmax * i as f32 / n as f32; (t, lab.q_at(t) * 1e6) }).collect();
    let is: Vec<(f32, f32)> = (0..=n).map(|i| { let t = tmax * i as f32 / n as f32; (t, lab.i_at(t) * 1e3) }).collect();
    let q_area = egui::Rect::from_min_max(egui::pos2(rect.left() + 260.0, rect.top() + 16.0),
        egui::pos2(rect.right() - 16.0, rect.center().y - 6.0));
    let i_area = egui::Rect::from_min_max(egui::pos2(rect.left() + 260.0, rect.center().y + 6.0),
        rect.max - egui::vec2(16.0, 22.0));
    line_plot(painter, q_area, &qs, Some((lab.t, lab.q_at(lab.t) * 1e6)), egui::Color32::from_rgb(120, 200, 230), "t (s)", "Q (µC)");
    line_plot(painter, i_area, &is, Some((lab.t, lab.i_at(lab.t) * 1e3)), egui::Color32::from_rgb(255, 210, 100), "t (s)", "I (mA)");
}
