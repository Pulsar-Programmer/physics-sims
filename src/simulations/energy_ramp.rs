//! Energy Lab — work, energy & power on an inclined plane. Covers Work & Energy
//! problems 17 (block → spring, frictionless), 18 (same with friction, energy
//! method) and 21 (power needed to drive up a slope at constant speed).
//!
//!  • Ramp → Spring : a block slides from rest down a ramp and compresses a
//!    spring of constant k at the bottom. Energy conservation (with optional
//!    friction loss −μmg·cosθ·d) sets the maximum compression. The sim
//!    integrates the real dynamics and overlays the analytic prediction plus a
//!    live energy budget.
//!  • Power on Incline : a car climbs the slope at constant speed v, so the
//!    engine force balances gravity + friction and P = F·v.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct EnergyRampPlugin;

impl Plugin for EnergyRampPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnergyRamp>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimEnergyRamp)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Spring, // problems 17 & 18
    Power,  // problem 21
}

#[derive(Resource)]
pub struct EnergyRamp {
    mode: Mode,
    mass: f32,
    angle: f32, // degrees
    mu: f32,    // kinetic friction
    frictionless: bool,
    k: f32, // spring constant
    g: f32,
    start_dist: f32, // initial distance up-slope from the spring's free end (m)
    speed: f32,      // sim-speed multiplier
    car_speed: f32,  // constant climb speed for Power mode (m/s)

    // Simulation state (Spring mode). `s` is distance down-slope from the start.
    s: f32,
    v: f32,
    running: bool,
    max_compression: f32, // observed peak compression this run
    car_pos: f32,         // Power mode: fractional progress up the slope [0,1]
}

impl Default for EnergyRamp {
    fn default() -> Self {
        Self {
            mode: Mode::Spring,
            mass: 2.0,
            angle: 30.0,
            mu: 0.20,
            frictionless: true,
            k: 400.0,
            g: 9.8,
            start_dist: 4.0,
            speed: 1.0,
            car_speed: 8.0,
            s: 0.0,
            v: 0.0,
            running: false,
            max_compression: 0.0,
            car_pos: 0.0,
        }
    }
}

impl EnergyRamp {
    fn mu_eff(&self) -> f32 { if self.frictionless { 0.0 } else { self.mu } }

    /// Spring free-end position measured as distance down-slope from the start.
    fn spring_at(&self) -> f32 { self.start_dist }

    /// Current spring compression (0 until the block reaches the free end).
    fn compression(&self) -> f32 { (self.s - self.spring_at()).max(0.0) }

    /// Along-slope acceleration (down-slope positive) for the current state.
    fn accel(&self) -> f32 {
        let theta = self.angle.to_radians();
        let n = self.mass * self.g * theta.cos();
        let grav = self.mass * self.g * theta.sin();
        // Kinetic friction opposes motion; if at rest, oppose the net drive.
        let dir = if self.v.abs() > 1e-3 { self.v.signum() } else { 1.0 };
        let fric = self.mu_eff() * n * dir;
        let spring = self.k * self.compression(); // up-slope restoring force
        (grav - fric - spring) / self.mass
    }

    /// Analytic max compression from energy conservation (down-slope drive A):
    /// A·(d₀ + x) = ½kx², with A = mg(sinθ − μcosθ).
    fn analytic_compression(&self) -> Option<f32> {
        let theta = self.angle.to_radians();
        let a = self.mass * self.g * (theta.sin() - self.mu_eff() * theta.cos());
        if a <= 0.0 { return None; } // never reaches / can't compress
        let d0 = self.start_dist;
        // ½k x² − A x − A d₀ = 0
        let disc = a * a + 2.0 * self.k * a * d0;
        Some((a + disc.sqrt()) / self.k)
    }

    // ── Power mode ──
    fn climb_force(&self) -> f32 {
        let theta = self.angle.to_radians();
        self.mass * self.g * theta.sin() + self.mu_eff() * self.mass * self.g * theta.cos()
    }
    fn power(&self) -> f32 { self.climb_force() * self.car_speed }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<EnergyRamp>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    if lab.mode == Mode::Spring && lab.running {
        let dt = (ctx.input(|i| i.stable_dt).min(0.04) * lab.speed) as f32;
        // Sub-step for the stiff spring contact.
        let steps = 8;
        let h = dt / steps as f32;
        for _ in 0..steps {
            let a = lab.accel();
            lab.v += a * h;
            lab.s += lab.v * h;
            if lab.s < 0.0 { lab.s = 0.0; if lab.v < 0.0 { lab.v = 0.0; } }
            let c = lab.compression();
            if c > lab.max_compression { lab.max_compression = c; }
        }
        ctx.request_repaint();
    }

    if lab.mode == Mode::Power {
        // The car climbs at constant speed; loop it back to the bottom on arrival.
        let dt = ctx.input(|i| i.stable_dt).min(0.05) as f32;
        lab.car_pos += lab.car_speed * 0.04 * dt;
        if lab.car_pos > 1.0 { lab.car_pos = 0.0; }
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut EnergyRamp) {
    egui::SidePanel::left("energy_ramp_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Energy on a Ramp").size(18.0)
                .color(egui::Color32::from_rgb(72, 199, 142)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Spring, "Ramp → Spring");
                ui.selectable_value(&mut lab.mode, Mode::Power, "Power on Incline");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Spring => {
                    ui.label(egui::RichText::new("Block slides from rest down the ramp and compresses the spring. \
                        Energy conservation sets the max compression; friction drains mechanical energy.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("mg·sinθ·d = ½kx²  +  μmg·cosθ·d");
                    ui.label("W_friction = −μmg·cosθ·d");
                }
                Mode::Power => {
                    ui.label(egui::RichText::new("Car climbs the slope at constant speed, so engine force balances \
                        gravity (+ friction). Power output P = F·v.")
                        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("F = mg·sinθ + μmg·cosθ");
                    ui.label("P = F·v");
                }
            }
            ui.separator();

            ui.label(egui::RichText::new("Parameters").strong());
            ui.add(egui::Slider::new(&mut lab.mass, 0.5..=20.0).text("mass m (kg)"));
            ui.add(egui::Slider::new(&mut lab.angle, 5.0..=60.0).text("angle θ (°)"));
            ui.checkbox(&mut lab.frictionless, "Frictionless");
            ui.add_enabled_ui(!lab.frictionless, |ui| {
                ui.add(egui::Slider::new(&mut lab.mu, 0.0..=0.9).text("kinetic μ"));
            });
            ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));

            match lab.mode {
                Mode::Spring => {
                    ui.add(egui::Slider::new(&mut lab.k, 50.0..=1500.0).text("spring k (N/m)"));
                    ui.add(egui::Slider::new(&mut lab.start_dist, 1.0..=8.0).text("start distance d₀ (m)"));
                    ui.add(egui::Slider::new(&mut lab.speed, 0.1..=2.0).text("sim speed"));
                    ui.separator();

                    // Energy budget.
                    let theta = lab.angle.to_radians();
                    let drop = lab.s * theta.sin();
                    let pe_lost = lab.mass * lab.g * drop;
                    let ke = 0.5 * lab.mass * lab.v * lab.v;
                    let pe_spring = 0.5 * lab.k * lab.compression().powi(2);
                    let w_fric = lab.mu_eff() * lab.mass * lab.g * theta.cos() * lab.s;
                    ui.label(egui::RichText::new("Energy budget (J)").strong());
                    grid_kv(ui, "en_live", &[
                        ("PE released  mgh", format!("{:.1}", pe_lost)),
                        ("Kinetic  ½mv²", format!("{:.1}", ke)),
                        ("Spring  ½kx²", format!("{:.1}", pe_spring)),
                        ("Friction loss", format!("{:.1}", w_fric)),
                        ("compression x", format!("{:.3} m", lab.compression())),
                        ("peak x (run)", format!("{:.3} m", lab.max_compression)),
                        ("predicted x_max", lab.analytic_compression()
                            .map(|x| format!("{:.3} m", x)).unwrap_or_else(|| "stalls".into())),
                    ]);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new(if lab.running { "Pause" } else { "Release!" }).size(14.0)).clicked() {
                            lab.running = !lab.running;
                        }
                        if ui.button("Reset").clicked() {
                            lab.running = false; lab.s = 0.0; lab.v = 0.0; lab.max_compression = 0.0;
                        }
                    });
                }
                Mode::Power => {
                    ui.add(egui::Slider::new(&mut lab.car_speed, 1.0..=40.0).text("climb speed v (m/s)"));
                    ui.separator();
                    ui.label(egui::RichText::new("Live values").strong());
                    grid_kv(ui, "pw_live", &[
                        ("engine force F", format!("{:.1} N", lab.climb_force())),
                        ("  gravity term", format!("{:.1} N", lab.mass * lab.g * lab.angle.to_radians().sin())),
                        ("  friction term", format!("{:.1} N", lab.mu_eff() * lab.mass * lab.g * lab.angle.to_radians().cos())),
                        ("power P = Fv", format!("{:.0} W", lab.power())),
                        ("   in horsepower", format!("{:.2} hp", lab.power() / 745.7)),
                    ]);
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

fn scene(ctx: &egui::Context, lab: &EnergyRamp) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        let theta = lab.angle.to_radians();
        let margin = 70.0;
        let base = (rect.width() - 2.0 * margin).min((rect.height() - 2.0 * margin) / theta.tan().max(0.05)).max(120.0);
        let height = base * theta.tan();
        let bl = egui::pos2(rect.left() + margin, rect.bottom() - margin);
        let br = egui::pos2(bl.x + base, bl.y);
        let tl = egui::pos2(bl.x, bl.y - height);

        painter.add(egui::Shape::convex_polygon(vec![tl, br, bl],
            egui::Color32::from_rgb(28, 28, 50), egui::Stroke::new(2.0, egui::Color32::from_rgb(90, 90, 140))));

        // Down-slope unit vector points from the apex (tl) toward bottom-right (br).
        let slope_len = (br - tl).length();
        let down = (br - tl) / slope_len;
        let normal = egui::vec2(down.y, -down.x);
        let ppm = slope_len / (lab.start_dist + 1.5);

        match lab.mode {
            Mode::Spring => {
                // Spring lives at the bottom (free end at start_dist down-slope).
                let spring_end = tl + down * (lab.spring_at() * ppm);
                // Block centre at distance s, lifted off the surface.
                let bs = (lab.s * ppm).min(slope_len);
                let bcenter = tl + down * bs + normal * 22.0;
                draw_spring(&painter, spring_end, br, down, normal, lab.compression() * ppm);

                // Block (rotated square).
                let hw = 18.0;
                let hx = down * hw; let hy = normal * hw;
                painter.add(egui::Shape::convex_polygon(
                    vec![bcenter - hx - hy, bcenter + hx - hy, bcenter + hx + hy, bcenter - hx + hy],
                    egui::Color32::from_rgb(220, 90, 60), egui::Stroke::new(1.5, egui::Color32::from_rgb(255, 180, 150))));

                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("v = {:.2} m/s   x = {:.3} m", lab.v, lab.compression()),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::Power => {
                // A car climbing the slope (bottom → top), with force arrows.
                let frac = 0.88 - lab.car_pos * 0.76; // travels up-slope over time
                let ccenter = tl + down * (slope_len * frac) + normal * 24.0;
                let hw = 26.0; let hh = 14.0;
                let hx = down * hw; let hy = normal * hh;
                painter.add(egui::Shape::convex_polygon(
                    vec![ccenter - hx - hy, ccenter + hx - hy, ccenter + hx + hy, ccenter - hx + hy],
                    egui::Color32::from_rgb(80, 150, 230), egui::Stroke::new(1.5, egui::Color32::from_rgb(150, 200, 255))));
                // Engine force up-slope.
                let fscale = 80.0 / (lab.climb_force().max(1.0));
                painter.arrow(ccenter, -down * (lab.climb_force() * fscale),
                    egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 230, 160)));
                painter.text(ccenter - down * (lab.climb_force() * fscale) - down * 12.0,
                    egui::Align2::CENTER_CENTER, "F", egui::FontId::proportional(13.0),
                    egui::Color32::from_rgb(120, 230, 160));
                // Velocity arrow up-slope.
                painter.arrow(ccenter + normal * 18.0, -down * 50.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 204, 77)));
                painter.text(ccenter + normal * 18.0 - down * 58.0, egui::Align2::CENTER_CENTER, "v",
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 204, 77));

                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("P = {:.0} W  ({:.2} hp)  at v = {:.1} m/s", lab.power(), lab.power() / 745.7, lab.car_speed),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
        }

        painter.text(br + egui::vec2(-44.0, -10.0), egui::Align2::RIGHT_BOTTOM,
            format!("θ = {:.0}°", lab.angle), egui::FontId::proportional(15.0),
            egui::Color32::from_rgb(200, 196, 240));
    });
}

/// Draws a zig-zag spring along the slope between the (moving) free end and the
/// fixed wall at the bottom corner.
fn draw_spring(painter: &egui::Painter, free_end: egui::Pos2, anchor: egui::Pos2,
               down: egui::Vec2, normal: egui::Vec2, compression_px: f32) {
    // The free end shifts down-slope by the compression amount.
    let head = free_end + down * compression_px;
    let coils = 10;
    let total = (anchor - head).length();
    let mut pts = vec![head];
    for i in 1..coils {
        let t = i as f32 / coils as f32;
        let along = head + down * (total * t);
        let off = if i % 2 == 0 { 1.0 } else { -1.0 };
        pts.push(along + normal * (off * 9.0));
    }
    pts.push(anchor);
    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, egui::Color32::from_rgb(180, 180, 220))));
    // Contact plate at the free end.
    painter.line_segment([head + normal * 14.0, head - normal * 14.0],
        egui::Stroke::new(3.0, egui::Color32::from_rgb(200, 200, 240)));
}
