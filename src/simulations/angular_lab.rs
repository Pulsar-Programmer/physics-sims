//! Angular Momentum & Equilibrium (Rotation problems 34, 35 & 36).
//!
//!  • Spinning student : a student on a frictionless stool pulls their arms in.
//!    With no external torque, L = Iω is conserved, so shrinking I spins them up
//!    — and the rotational KE = L²/2I actually rises (the muscles do the work).
//!  • Stick collision : a point mass flies in and sticks to a pivoted rod.
//!    Angular momentum about the pivot is conserved: m·v·r = (I_rod + m r²)·ω.
//!  • Beam equilibrium : a rod hinged at a wall is held by a cable. ΣF = 0 and
//!    Στ = 0 about the hinge give the cable tension and the wall reaction.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct AngularLabPlugin;

impl Plugin for AngularLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AngularLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimAngular)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Student, Collision, Beam }

#[derive(Resource)]
pub struct AngularLab {
    mode: Mode,

    // Spinning student.
    i_core: f32,   // body+stool inertia (kg·m²)
    m_arm: f32,    // mass per hand/weight (kg)
    arm_r: f32,    // current arm extension (m)
    l_const: f32,  // conserved angular momentum (kg·m²/s)
    spin_angle: f32,
    spinning: bool,

    // Stick collision.
    m_ball: f32,
    v_ball: f32,
    rod_mass: f32,
    rod_len: f32,
    hit_r: f32,    // distance from pivot where the ball sticks
    coll_angle: f32,
    coll_running: bool,

    // Beam equilibrium.
    beam_len: f32,
    beam_weight: f32,
    load: f32,     // extra weight hung at the far end
    cable_angle: f32, // degrees, above the rod
}

impl Default for AngularLab {
    fn default() -> Self {
        Self {
            mode: Mode::Student,
            i_core: 3.0,
            m_arm: 4.0,
            arm_r: 0.8,
            l_const: 12.0,
            spin_angle: 0.0,
            spinning: true,
            m_ball: 0.5,
            v_ball: 8.0,
            rod_mass: 2.0,
            rod_len: 2.0,
            hit_r: 1.6,
            coll_angle: 0.0,
            coll_running: false,
            beam_len: 3.0,
            beam_weight: 80.0,
            load: 40.0,
            cable_angle: 35.0,
        }
    }
}

impl AngularLab {
    // ── Spinning student ──
    fn student_i(&self) -> f32 { self.i_core + 2.0 * self.m_arm * self.arm_r * self.arm_r }
    fn student_omega(&self) -> f32 { self.l_const / self.student_i() }
    fn student_ke(&self) -> f32 { 0.5 * self.l_const * self.student_omega() }

    // ── Stick collision (rod pivoted at one end) ──
    fn rod_i(&self) -> f32 { self.rod_mass * self.rod_len * self.rod_len / 3.0 }
    fn coll_i_after(&self) -> f32 { self.rod_i() + self.m_ball * self.hit_r * self.hit_r }
    fn l_before(&self) -> f32 { self.m_ball * self.v_ball * self.hit_r }
    fn coll_omega(&self) -> f32 { self.l_before() / self.coll_i_after() }

    // ── Beam equilibrium ──
    // Στ about the hinge: T·sinφ·L = W·(L/2) + load·L  ⇒  T = (W/2 + load)/sinφ.
    fn beam_tension(&self) -> f32 {
        let phi = self.cable_angle.to_radians();
        (self.beam_weight * 0.5 + self.load) / phi.sin().max(1e-3)
    }
    fn beam_hx(&self) -> f32 { self.beam_tension() * self.cable_angle.to_radians().cos() }
    fn beam_vy(&self) -> f32 {
        // ΣF_y: V + T sinφ − W − load = 0.
        self.beam_weight + self.load - self.beam_tension() * self.cable_angle.to_radians().sin()
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<AngularLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    let dt = (ctx.input(|i| i.stable_dt).min(0.05)) as f32;
    match lab.mode {
        Mode::Student if lab.spinning => {
            lab.spin_angle += lab.student_omega() * dt;
            ctx.request_repaint();
        }
        Mode::Collision if lab.coll_running => {
            lab.coll_angle += lab.coll_omega() * dt;
            if lab.coll_angle > std::f32::consts::PI { lab.coll_running = false; }
            ctx.request_repaint();
        }
        _ => {}
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut AngularLab) {
    egui::SidePanel::left("angular_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Angular Momentum & Equilibrium").size(16.0)
                .color(egui::Color32::from_rgb(171, 89, 236)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Student, "Spinning student");
                ui.selectable_value(&mut lab.mode, Mode::Collision, "Stick collision");
                ui.selectable_value(&mut lab.mode, Mode::Beam, "Beam");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Student => student_panel(ui, lab),
                Mode::Collision => collision_panel(ui, lab),
                Mode::Beam => beam_panel(ui, lab),
            }
        });
}

fn student_panel(ui: &mut egui::Ui, lab: &mut AngularLab) {
    ui.label(egui::RichText::new("No external torque ⇒ L = Iω is conserved. Pull the arms in and \
        I drops, so ω rises and the rotational KE = L²/2I increases too.")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
    ui.label("I = I_core + 2·m·r²");
    ui.label("L = Iω = const,   KE = ½Iω² = L²/2I");
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.l_const, 1.0..=40.0).text("angular momentum L"));
    ui.add(egui::Slider::new(&mut lab.i_core, 0.5..=8.0).text("core inertia I_core"));
    ui.add(egui::Slider::new(&mut lab.m_arm, 0.5..=10.0).text("hand mass m (kg)"));
    ui.add(egui::Slider::new(&mut lab.arm_r, 0.1..=1.2).text("arm extension r (m)"));
    ui.separator();
    grid_kv(ui, "st_live", &[
        ("inertia I", format!("{:.2} kg·m²", lab.student_i())),
        ("angular speed ω", format!("{:.2} rad/s", lab.student_omega())),
        ("   in rev/s", format!("{:.2}", lab.student_omega() / std::f32::consts::TAU)),
        ("rotational KE", format!("{:.1} J", lab.student_ke())),
    ]);
    ui.add_space(4.0);
    if ui.button(if lab.spinning { "Pause spin" } else { "Spin" }).clicked() {
        lab.spinning = !lab.spinning;
    }
}

fn collision_panel(ui: &mut egui::Ui, lab: &mut AngularLab) {
    ui.label(egui::RichText::new("A point mass flies in and sticks to a rod pivoted at one end. \
        Angular momentum about the pivot is conserved through the (inelastic) hit.")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
    ui.label("L_before = m·v·r");
    ui.label("I_after = ⅓ML² + m·r²");
    ui.label("ω = L_before / I_after");
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.m_ball, 0.1..=5.0).text("ball mass m (kg)"));
    ui.add(egui::Slider::new(&mut lab.v_ball, 1.0..=20.0).text("ball speed v (m/s)"));
    ui.add(egui::Slider::new(&mut lab.rod_mass, 0.2..=10.0).text("rod mass M (kg)"));
    ui.add(egui::Slider::new(&mut lab.rod_len, 0.5..=3.0).text("rod length L (m)"));
    let rod_len = lab.rod_len;
    ui.add(egui::Slider::new(&mut lab.hit_r, 0.1..=rod_len).text("hit distance r (m)"));
    ui.separator();
    grid_kv(ui, "co_live", &[
        ("L before  m·v·r", format!("{:.2} kg·m²/s", lab.l_before())),
        ("rod I  ⅓ML²", format!("{:.3} kg·m²", lab.rod_i())),
        ("I after", format!("{:.3} kg·m²", lab.coll_i_after())),
        ("ω after", format!("{:.2} rad/s", lab.coll_omega())),
        ("linear p  m·v", format!("{:.2} kg·m/s", lab.m_ball * lab.v_ball)),
    ]);
    ui.label(egui::RichText::new("Linear momentum is also conserved the pivot supplies an impulse, \
        so only angular momentum about the pivot is unaffected by it.")
        .size(10.5).color(egui::Color32::from_rgb(120, 160, 200)));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button(if lab.coll_running { "Pause" } else { "Fire!" }).clicked() {
            lab.coll_running = !lab.coll_running;
        }
        if ui.button("Reset").clicked() { lab.coll_running = false; lab.coll_angle = 0.0; }
    });
}

fn beam_panel(ui: &mut egui::Ui, lab: &mut AngularLab) {
    ui.label(egui::RichText::new("A rod hinged at the wall is held by a cable. Take torques about the \
        hinge to kill the unknown wall force, then ΣF = 0 for the reaction.")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
    ui.label("Στ_hinge: T·sinφ·L = W·L/2 + load·L");
    ui.label("T = (W/2 + load)/sinφ");
    ui.label("Hx = T·cosφ,   Vy = W + load − T·sinφ");
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.beam_len, 1.0..=5.0).text("rod length L (m)"));
    ui.add(egui::Slider::new(&mut lab.beam_weight, 1.0..=200.0).text("rod weight W (N)"));
    ui.add(egui::Slider::new(&mut lab.load, 0.0..=200.0).text("end load (N)"));
    ui.add(egui::Slider::new(&mut lab.cable_angle, 10.0..=80.0).text("cable angle φ (°)"));
    ui.separator();
    grid_kv(ui, "be_live", &[
        ("cable tension T", format!("{:.1} N", lab.beam_tension())),
        ("wall Hx (horiz)", format!("{:.1} N", lab.beam_hx())),
        ("wall Vy (vert)", format!("{:.1} N", lab.beam_vy())),
        ("wall reaction |R|", format!("{:.1} N", (lab.beam_hx().powi(2) + lab.beam_vy().powi(2)).sqrt())),
    ]);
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

fn scene(ctx: &egui::Context, lab: &AngularLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        match lab.mode {
            Mode::Student => draw_student(&painter, rect, lab),
            Mode::Collision => draw_collision(&painter, rect, lab),
            Mode::Beam => draw_beam(&painter, rect, lab),
        }
    });
}

fn draw_student(painter: &egui::Painter, rect: egui::Rect, lab: &AngularLab) {
    // Top-down view: a disk (stool) with two arm weights at radius arm_r.
    let c = rect.center();
    let ppm = 120.0;
    let body_r = 40.0;
    painter.circle_filled(c, body_r, egui::Color32::from_rgb(40, 40, 64));
    painter.circle_stroke(c, body_r, egui::Stroke::new(2.0, egui::Color32::from_rgb(171, 89, 236)));

    for k in 0..2 {
        let a = lab.spin_angle + k as f32 * std::f32::consts::PI;
        let dir = egui::vec2(a.cos(), a.sin());
        let hand = c + dir * (lab.arm_r * ppm);
        painter.line_segment([c, hand], egui::Stroke::new(4.0, egui::Color32::from_rgb(200, 196, 240)));
        let hr = (6.0 + lab.m_arm * 1.5).min(20.0);
        painter.circle_filled(hand, hr, egui::Color32::from_rgb(255, 120, 90));
    }
    // A spin reference tick on the body.
    let tick = egui::vec2((lab.spin_angle + 0.6).cos(), (lab.spin_angle + 0.6).sin());
    painter.line_segment([c, c + tick * body_r], egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 204, 77)));

    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("I = {:.2} kg·m²   ω = {:.2} rad/s   KE = {:.1} J",
            lab.student_i(), lab.student_omega(), lab.student_ke()),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}

fn draw_collision(painter: &egui::Painter, rect: egui::Rect, lab: &AngularLab) {
    // Pivot near the centre; rod points down at rest, swings by coll_angle.
    let pivot = egui::pos2(rect.center().x, rect.top() + 120.0);
    let ppm = 90.0;
    let len_px = lab.rod_len * ppm;
    let ang = std::f32::consts::FRAC_PI_2 - lab.coll_angle; // start pointing down, swing up
    let dir = egui::vec2(ang.cos(), ang.sin());
    let tip = pivot + dir * len_px;
    painter.line_segment([pivot, tip], egui::Stroke::new(6.0, egui::Color32::from_rgb(171, 89, 236)));
    painter.circle_filled(pivot, 6.0, egui::Color32::from_rgb(255, 204, 77));

    // Ball stuck at hit_r.
    let ball = pivot + dir * (lab.hit_r * ppm);
    painter.circle_filled(ball, (5.0 + lab.m_ball * 3.0).min(16.0), egui::Color32::from_rgb(255, 120, 90));

    // Incoming velocity arrow (before launch).
    if !lab.coll_running && lab.coll_angle == 0.0 {
        let start = ball - egui::vec2(120.0, 0.0);
        painter.arrow(start, egui::vec2(100.0, 0.0), egui::Stroke::new(2.5, egui::Color32::from_rgb(255, 204, 77)));
        painter.text(start + egui::vec2(0.0, -10.0), egui::Align2::LEFT_BOTTOM,
            format!("v = {:.1} m/s", lab.v_ball), egui::FontId::proportional(12.0),
            egui::Color32::from_rgb(255, 204, 77));
    }

    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("L = {:.2}   I_after = {:.3}   ω = {:.2} rad/s",
            lab.l_before(), lab.coll_i_after(), lab.coll_omega()),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}

fn draw_beam(painter: &egui::Painter, rect: egui::Rect, lab: &AngularLab) {
    let ppm = 90.0;
    let hinge = egui::pos2(rect.left() + 140.0, rect.center().y);
    let len_px = lab.beam_len * ppm;
    let end = hinge + egui::vec2(len_px, 0.0);

    // Wall.
    painter.line_segment([egui::pos2(hinge.x, rect.top() + 40.0), egui::pos2(hinge.x, rect.bottom() - 40.0)],
        egui::Stroke::new(5.0, egui::Color32::from_rgb(80, 80, 110)));
    // Rod.
    painter.line_segment([hinge, end], egui::Stroke::new(7.0, egui::Color32::from_rgb(171, 89, 236)));
    painter.circle_filled(hinge, 6.0, egui::Color32::from_rgb(255, 204, 77));

    // Cable from the end up to the wall at angle φ.
    let phi = lab.cable_angle.to_radians();
    // Anchor on the wall directly above the hinge so the cable makes angle φ with rod.
    let anchor = egui::pos2(hinge.x, end.y - len_px * phi.tan());
    painter.line_segment([end, anchor], egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(end + (anchor - end) * 0.5 + egui::vec2(6.0, 0.0),
        egui::Align2::LEFT_CENTER, format!("T = {:.0} N", lab.beam_tension()),
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 230, 160));
    painter.text(end + egui::vec2(-30.0, -6.0), egui::Align2::CENTER_BOTTOM,
        format!("φ={:.0}°", lab.cable_angle), egui::FontId::proportional(12.0),
        egui::Color32::from_rgb(120, 230, 160));

    // Weight of rod at its centre.
    let mid = hinge + (end - hinge) * 0.5;
    let wlen = (lab.beam_weight * 0.6).clamp(12.0, 90.0);
    painter.arrow(mid, egui::vec2(0.0, wlen), egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 170, 255)));
    painter.text(mid + egui::vec2(6.0, wlen), egui::Align2::LEFT_CENTER, "W",
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 170, 255));
    // End load.
    if lab.load > 0.1 {
        let llen = (lab.load * 0.6).clamp(12.0, 90.0);
        painter.arrow(end, egui::vec2(0.0, llen), egui::Stroke::new(2.5, egui::Color32::from_rgb(255, 140, 110)));
        painter.text(end + egui::vec2(6.0, llen), egui::Align2::LEFT_CENTER, "load",
            egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 140, 110));
    }

    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("T = {:.1} N   Hx = {:.1} N   Vy = {:.1} N",
            lab.beam_tension(), lab.beam_hx(), lab.beam_vy()),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}
