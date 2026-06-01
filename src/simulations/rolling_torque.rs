//! Rolling & Torque — rotational dynamics two ways (Rotation problems 29 & 31).
//!
//!  • Rolling race : solid sphere, disk and hoop roll without slipping down the
//!    same ramp. Energy conservation splits gravity's work between translation
//!    and rotation, mgh = ½mv² + ½Iω² with ω = v/r and I = c·mr², so the
//!    acceleration a = g·sinθ /(1+c) depends only on the shape factor c — the
//!    hoop (c = 1) is always slowest.
//!  • Pulley + mass : a mass hangs from a string wrapped around a pulley. τ = Iα
//!    on the pulley plus Newton's 2nd law on the mass give
//!    a = mg /(m + I/R²),  α = a/R,  T = m(g − a).
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct RollingTorquePlugin;

impl Plugin for RollingTorquePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RollingTorque>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimRolling)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Race, Pulley }

/// Shape inertia factor c in I = c·m·r².
#[derive(Clone, Copy)]
struct Shape { name: &'static str, c: f32, col: egui::Color32 }

const RACERS: [Shape; 3] = [
    Shape { name: "solid sphere", c: 0.4,      col: egui::Color32::from_rgb(72, 199, 142) },
    Shape { name: "disk",         c: 0.5,      col: egui::Color32::from_rgb(255, 204, 77) },
    Shape { name: "hoop",         c: 1.0,      col: egui::Color32::from_rgb(249, 123, 79) },
];

const PULLEYS: [Shape; 3] = [
    Shape { name: "disk  (½MR²)",         c: 0.5,      col: egui::Color32::from_rgb(255, 204, 77) },
    Shape { name: "hoop  (MR²)",          c: 1.0,      col: egui::Color32::from_rgb(249, 123, 79) },
    Shape { name: "solid sphere (⅖MR²)",  c: 0.4,      col: egui::Color32::from_rgb(72, 199, 142) },
];

#[derive(Resource)]
pub struct RollingTorque {
    mode: Mode,
    angle: f32,
    g: f32,
    speed: f32,

    // Race state: distance travelled down the slope for each racer.
    s: [f32; 3],
    running: bool,

    // Pulley state.
    pulley_idx: usize,
    m_pulley: f32,  // pulley mass M
    m_hang: f32,    // hanging mass m
    radius: f32,    // pulley radius R
    drop: f32,      // distance the hanging mass has fallen
    v_hang: f32,
    angle_spin: f32, // accumulated pulley rotation (rad)
}

impl Default for RollingTorque {
    fn default() -> Self {
        Self {
            mode: Mode::Race,
            angle: 25.0,
            g: 9.8,
            speed: 1.0,
            s: [0.0; 3],
            running: false,
            pulley_idx: 0,
            m_pulley: 4.0,
            m_hang: 2.0,
            radius: 0.4,
            drop: 0.0,
            v_hang: 0.0,
            angle_spin: 0.0,
        }
    }
}

const RACE_LEN: f32 = 8.0; // metres along the slope

impl RollingTorque {
    fn race_accel(&self, c: f32) -> f32 { self.g * self.angle.to_radians().sin() / (1.0 + c) }

    fn pulley_accel(&self) -> f32 {
        // a = mg /(m + I/R²) = mg /(m + cM)  since I = cMR².
        let c = PULLEYS[self.pulley_idx].c;
        self.m_hang * self.g / (self.m_hang + c * self.m_pulley)
    }
    fn pulley_alpha(&self) -> f32 { self.pulley_accel() / self.radius }
    fn pulley_tension(&self) -> f32 { self.m_hang * (self.g - self.pulley_accel()) }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<RollingTorque>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    if lab.running {
        let dt = (ctx.input(|i| i.stable_dt).min(0.05) * lab.speed) as f32;
        match lab.mode {
            Mode::Race => {
                let mut any = false;
                for i in 0..3 {
                    if lab.s[i] < RACE_LEN {
                        let a = lab.race_accel(RACERS[i].c);
                        // v² = 2 a s ⇒ integrate directly via current speed.
                        let v = (2.0 * a * lab.s[i]).sqrt();
                        lab.s[i] = (lab.s[i] + (v + 0.5 * a * dt) * dt).min(RACE_LEN);
                        any = true;
                    }
                }
                if !any { lab.running = false; }
                ctx.request_repaint();
            }
            Mode::Pulley => {
                let a = lab.pulley_accel();
                lab.v_hang += a * dt;
                lab.drop += lab.v_hang * dt;
                lab.angle_spin += (lab.v_hang / lab.radius) * dt;
                if lab.drop > 5.0 { lab.running = false; }
                ctx.request_repaint();
            }
        }
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut RollingTorque) {
    egui::SidePanel::left("rolling_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Rolling & Torque").size(18.0)
                .color(egui::Color32::from_rgb(171, 89, 236)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Race, "Rolling race");
                ui.selectable_value(&mut lab.mode, Mode::Pulley, "Pulley + mass");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Race => {
                    ui.label(egui::RichText::new("Three shapes roll without slipping down the same ramp. \
                        Acceleration depends only on the shape factor c the hoop is always slowest.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("mgh = ½mv² + ½Iω²,  ω = v/r");
                    ui.label("I = c·mr²   ⇒   a = g·sinθ /(1+c)");
                    ui.separator();

                    ui.add(egui::Slider::new(&mut lab.angle, 5.0..=45.0).text("angle θ (°)"));
                    ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
                    ui.add(egui::Slider::new(&mut lab.speed, 0.1..=3.0).text("sim speed"));
                    ui.separator();

                    ui.label(egui::RichText::new("Shapes  (c,  a,  v at bottom)").strong());
                    let h = RACE_LEN * lab.angle.to_radians().sin();
                    for sh in RACERS.iter() {
                        let a = lab.race_accel(sh.c);
                        let v = (2.0 * lab.g * h / (1.0 + sh.c)).sqrt();
                        ui.label(egui::RichText::new(format!(
                            "{:<13} c={:.2}   a={:.2}   v={:.2}", sh.name, sh.c, a, v)).size(11.5).color(sh.col));
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new(if lab.running { "Pause" } else { "Race!" }).size(14.0)).clicked() {
                            lab.running = !lab.running;
                        }
                        if ui.button("Reset").clicked() { lab.running = false; lab.s = [0.0; 3]; }
                    });
                }
                Mode::Pulley => {
                    ui.label(egui::RichText::new("A mass hangs from a string wrapped around a pulley. \
                        τ = Iα on the pulley + Newton's 2nd law on the mass give the acceleration.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("TR = Iα,   mg − T = ma,   a = αR");
                    ui.label("a = mg /(m + I/R²)");
                    ui.separator();

                    ui.label("Pulley shape");
                    for (i, sh) in PULLEYS.iter().enumerate() {
                        ui.selectable_value(&mut lab.pulley_idx, i, sh.name);
                    }
                    ui.add(egui::Slider::new(&mut lab.m_pulley, 0.5..=20.0).text("pulley mass M (kg)"));
                    ui.add(egui::Slider::new(&mut lab.m_hang, 0.2..=20.0).text("hanging mass m (kg)"));
                    ui.add(egui::Slider::new(&mut lab.radius, 0.1..=1.0).text("radius R (m)"));
                    ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
                    ui.add(egui::Slider::new(&mut lab.speed, 0.1..=3.0).text("sim speed"));
                    ui.separator();

                    let c = PULLEYS[lab.pulley_idx].c;
                    ui.label(egui::RichText::new("Live values").strong());
                    grid_kv(ui, "pl_live", &[
                        ("pulley I = cMR²", format!("{:.3} kg·m²", c * lab.m_pulley * lab.radius * lab.radius)),
                        ("acceleration a", format!("{:.2} m/s²", lab.pulley_accel())),
                        ("angular accel α", format!("{:.2} rad/s²", lab.pulley_alpha())),
                        ("tension T", format!("{:.1} N", lab.pulley_tension())),
                        ("mass speed v", format!("{:.2} m/s", lab.v_hang)),
                    ]);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new(if lab.running { "Pause" } else { "Release!" }).size(14.0)).clicked() {
                            lab.running = !lab.running;
                        }
                        if ui.button("Reset").clicked() {
                            lab.running = false; lab.drop = 0.0; lab.v_hang = 0.0; lab.angle_spin = 0.0;
                        }
                    });
                }
            }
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

fn scene(ctx: &egui::Context, lab: &RollingTorque) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        match lab.mode {
            Mode::Race => draw_race(&painter, rect, lab),
            Mode::Pulley => draw_pulley(&painter, rect, lab),
        }
    });
}

fn draw_race(painter: &egui::Painter, rect: egui::Rect, lab: &RollingTorque) {
    let theta = lab.angle.to_radians();
    let margin = 70.0;
    let base = (rect.width() - 2.0 * margin).min((rect.height() - 2.0 * margin) / theta.tan().max(0.05)).max(160.0);
    let height = base * theta.tan();
    let bl = egui::pos2(rect.left() + margin, rect.bottom() - margin);
    let br = egui::pos2(bl.x + base, bl.y);
    let tl = egui::pos2(bl.x, bl.y - height);

    painter.add(egui::Shape::convex_polygon(vec![tl, br, bl],
        egui::Color32::from_rgb(28, 28, 50), egui::Stroke::new(2.0, egui::Color32::from_rgb(90, 90, 140))));

    let slope_len = (br - tl).length();
    let down = (br - tl) / slope_len;
    let normal = egui::vec2(down.y, -down.x);
    let ppm = slope_len / RACE_LEN;
    let r = 16.0;

    // Stack the three lanes slightly along the normal so they don't overlap.
    for (i, sh) in RACERS.iter().enumerate() {
        let lane = normal * (r + 6.0 + (2 - i) as f32 * (2.0 * r + 4.0));
        let s_px = (lab.s[i] * ppm).min(slope_len);
        let c = tl + down * s_px + lane;
        painter.circle_filled(c, r, sh.col.gamma_multiply(0.5));
        painter.circle_stroke(c, r, egui::Stroke::new(2.0, sh.col));
        // Rotation spoke: rolling without slipping ⇒ φ = s / r.
        let phi = lab.s[i] / (r / ppm); // s(m)/r(m)
        let spoke = egui::vec2(phi.cos(), phi.sin());
        // Rotate the spoke into slope frame for a believable roll.
        let world_spoke = down * spoke.x + normal * spoke.y;
        painter.line_segment([c, c + world_spoke * r], egui::Stroke::new(2.0, egui::Color32::from_rgb(20, 18, 30)));
        if lab.s[i] >= RACE_LEN {
            painter.text(c + normal * (r + 8.0), egui::Align2::CENTER_CENTER, "OK",
                egui::FontId::proportional(14.0), sh.col);
        }
    }
    painter.text(br + egui::vec2(-44.0, -10.0), egui::Align2::RIGHT_BOTTOM,
        format!("θ = {:.0}°", lab.angle), egui::FontId::proportional(15.0),
        egui::Color32::from_rgb(200, 196, 240));
}

fn draw_pulley(painter: &egui::Painter, rect: egui::Rect, lab: &RollingTorque) {
    let sh = PULLEYS[lab.pulley_idx];
    let cx = rect.center().x;
    let top_y = rect.top() + 110.0;
    let rp = 46.0;

    // Support.
    painter.line_segment([egui::pos2(cx, top_y - rp), egui::pos2(cx, rect.top() + 24.0)],
        egui::Stroke::new(3.0, egui::Color32::from_rgb(80, 80, 110)));
    // Pulley disk.
    painter.circle_filled(egui::pos2(cx, top_y), rp, egui::Color32::from_rgb(40, 40, 64));
    painter.circle_stroke(egui::pos2(cx, top_y), rp, egui::Stroke::new(3.0, sh.col));
    painter.circle_filled(egui::pos2(cx, top_y), 4.0, sh.col);
    // Rotation spokes.
    for k in 0..4 {
        let a = lab.angle_spin + k as f32 * std::f32::consts::FRAC_PI_2;
        painter.line_segment([egui::pos2(cx, top_y),
            egui::pos2(cx + a.cos() * rp * 0.85, top_y + a.sin() * rp * 0.85)],
            egui::Stroke::new(1.5, sh.col.gamma_multiply(0.6)));
    }

    // String down the right edge to the hanging mass.
    let rope_x = cx + rp;
    let drop_px = lab.drop * 40.0;
    let mass_y = (top_y + 80.0 + drop_px).min(rect.bottom() - 50.0);
    painter.line_segment([egui::pos2(rope_x, top_y), egui::pos2(rope_x, mass_y)],
        egui::Stroke::new(2.0, egui::Color32::from_rgb(200, 196, 240)));
    let s = (28.0 + lab.m_hang * 3.0).min(70.0);
    let mrect = egui::Rect::from_center_size(egui::pos2(rope_x, mass_y + s * 0.5), egui::vec2(s, s));
    painter.rect_filled(mrect, 4.0, egui::Color32::from_rgb(80, 150, 230));
    painter.rect_stroke(mrect, 4.0, egui::Stroke::new(1.5, egui::Color32::from_rgb(150, 200, 255)), egui::StrokeKind::Inside);
    painter.text(mrect.center(), egui::Align2::CENTER_CENTER, "m",
        egui::FontId::proportional(15.0), egui::Color32::from_rgb(20, 18, 30));

    // Tension + weight arrows.
    let t = lab.pulley_tension();
    let tlen = (t * 1.2).clamp(10.0, 90.0);
    painter.arrow(mrect.center(), egui::vec2(0.0, -tlen), egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(mrect.center() + egui::vec2(14.0, -tlen), egui::Align2::LEFT_CENTER, "T",
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 230, 160));
    let wlen = (lab.m_hang * lab.g * 1.2).clamp(10.0, 110.0);
    painter.arrow(mrect.center(), egui::vec2(0.0, wlen), egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 170, 255)));
    painter.text(mrect.center() + egui::vec2(14.0, wlen), egui::Align2::LEFT_CENTER, "mg",
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 170, 255));

    painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
        format!("a = {:.2} m/s²   α = {:.2} rad/s²   T = {:.1} N",
            lab.pulley_accel(), lab.pulley_alpha(), lab.pulley_tension()),
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
}
