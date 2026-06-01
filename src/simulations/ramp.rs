//! Ramp Lab — a block on an inclined plane. Covers Forces & Dynamics problems
//! 10 (frictionless incline) and 11 (incline with kinetic + static friction).
//!
//! Pure egui: it draws the incline, block, and the resolved force vectors with
//! the painter, so it needs no Bevy 3D scene. Adjust angle θ, mass, friction
//! (μs / μk), gravity, and an optional applied force along the slope, then
//! release the block and watch the along-slope dynamics — including the fact
//! that the acceleration going up differs from going down.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct RampLabPlugin;

impl Plugin for RampLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RampLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimRamp)),
        );
    }
}

#[derive(Resource)]
pub struct RampLab {
    // Parameters.
    mass: f32,
    angle: f32, // degrees
    mu_s: f32,
    mu_k: f32,
    g: f32,
    f_applied: f32, // N, positive = up the slope
    frictionless: bool,

    // Simulation state. `s` is distance down the slope from the top (0 = top).
    s: f32,
    v: f32, // along-slope velocity, down-slope positive
    s_max: f32,
    running: bool,
    speed: f32, // time multiplier
    show_components: bool,
}

impl Default for RampLab {
    fn default() -> Self {
        Self {
            mass: 5.0,
            angle: 25.0,
            mu_s: 0.40,
            mu_k: 0.30,
            g: 9.8,
            f_applied: 0.0,
            frictionless: false,
            s: 0.5,
            v: 0.0,
            s_max: 9.0,
            running: false,
            speed: 1.0,
            show_components: true,
        }
    }
}

/// Resolved force magnitudes (N) and the resulting along-slope acceleration.
struct Resolved {
    normal: f32,
    grav_along: f32,    // mg sinθ, down-slope positive
    fric_static_max: f32, // μs N
    fric: f32,          // actual friction force (down-slope positive)
    accel: f32,         // along-slope acceleration, down-slope positive
    sliding: bool,      // is the block in motion (kinetic) vs. held (static)?
}

impl RampLab {
    fn mu_s_eff(&self) -> f32 { if self.frictionless { 0.0 } else { self.mu_s } }
    fn mu_k_eff(&self) -> f32 { if self.frictionless { 0.0 } else { self.mu_k } }

    fn resolve(&self) -> Resolved {
        let theta = self.angle.to_radians();
        let n = self.mass * self.g * theta.cos();
        let grav_along = self.mass * self.g * theta.sin();
        let fric_static_max = self.mu_s_eff() * n;

        // Driving force along the slope (down-slope positive), excluding friction.
        // f_applied is up-slope positive, so it subtracts.
        let drive = grav_along - self.f_applied;

        let moving = self.v.abs() > 1e-3;
        let (fric, accel, sliding) = if moving {
            // Kinetic friction opposes the velocity.
            let fk = self.mu_k_eff() * n * self.v.signum();
            let a = (drive - fk) / self.mass;
            (-fk, a, true)
        } else if drive.abs() <= fric_static_max {
            // Static friction holds the block in place: it exactly balances drive.
            (-drive, 0.0, false)
        } else {
            // Static limit exceeded — the block breaks free; kinetic friction now.
            let fk = self.mu_k_eff() * n * drive.signum();
            let a = (drive - fk) / self.mass;
            (-fk, a, true)
        };

        Resolved { normal: n, grav_along, fric_static_max, fric, accel, sliding }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<RampLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    // Integrate the motion.
    if lab.running {
        let dt = (ctx.input(|i| i.stable_dt).min(0.05) * lab.speed) as f32;
        let r = lab.resolve();
        lab.v += r.accel * dt;
        lab.s += lab.v * dt;
        // Clamp at the ends of the ramp and kill velocity into the wall.
        if lab.s <= 0.0 {
            lab.s = 0.0;
            if lab.v < 0.0 { lab.v = 0.0; }
        }
        if lab.s >= lab.s_max {
            lab.s = lab.s_max;
            if lab.v > 0.0 { lab.v = 0.0; }
            lab.running = false; // reached the bottom
        }
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut RampLab) {
    egui::SidePanel::left("ramp_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(
                egui::RichText::new("The Ramp")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(249, 123, 79)),
            );
            ui.label(
                egui::RichText::new("Block on an inclined plane resolve forces along & perpendicular to the slope.")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(100, 95, 150)),
            );
            ui.separator();

            ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
            ui.label("N = mg·cos θ");
            ui.label("a = g·sin θ − μ·g·cos θ   (sliding)");
            ui.label("static holds while  |mg·sin θ − F| ≤ μₛN");
            ui.separator();

            ui.label(egui::RichText::new("Parameters").strong());
            ui.add(egui::Slider::new(&mut lab.angle, 0.0..=60.0).text("angle θ (°)"));
            ui.add(egui::Slider::new(&mut lab.mass, 0.5..=20.0).text("mass m (kg)"));
            ui.checkbox(&mut lab.frictionless, "Frictionless");
            ui.add_enabled_ui(!lab.frictionless, |ui| {
                ui.add(egui::Slider::new(&mut lab.mu_s, 0.0..=1.2).text("static μₛ"));
                ui.add(egui::Slider::new(&mut lab.mu_k, 0.0..=1.0).text("kinetic μₖ"));
            });
            // Keep μk ≤ μs to stay physical.
            if lab.mu_k > lab.mu_s { lab.mu_k = lab.mu_s; }
            ui.add(egui::Slider::new(&mut lab.f_applied, -120.0..=120.0).text("applied F (N, up-slope +)"));
            ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
            ui.add(egui::Slider::new(&mut lab.speed, 0.1..=3.0).text("sim speed"));
            ui.separator();

            // ── Live readout ──
            let r = lab.resolve();
            ui.label(egui::RichText::new("Live forces & motion").strong());
            grid_kv(ui, "ramp_live", &[
                ("Normal N", format!("{:.1} N", r.normal)),
                ("Gravity along slope", format!("{:.1} N", r.grav_along)),
                ("Max static friction μₛN", format!("{:.1} N", r.fric_static_max)),
                ("Friction force", format!("{:.1} N", r.fric)),
                ("Acceleration a", format!("{:.2} m/s²", r.accel)),
                ("Velocity (down +)", format!("{:.2} m/s", lab.v)),
                ("State", if r.sliding { "sliding".into() } else { "held by static friction".into() }),
            ]);

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Tip: set θ so mg·sinθ just exceeds μₛN to find the breakaway angle. \
                     Push up-slope (F>0) to compare accel going up vs. down friction flips sign, so they differ.")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(120, 160, 200)),
            );
            ui.separator();

            ui.checkbox(&mut lab.show_components, "show force vectors");
            ui.horizontal(|ui| {
                if ui.button(egui::RichText::new(if lab.running { "Pause" } else { "Release!" }).size(14.0)).clicked() {
                    lab.running = !lab.running;
                }
                if ui.button("Reset").clicked() {
                    lab.running = false;
                    lab.s = 0.5;
                    lab.v = 0.0;
                }
            });
        });
}

/// A small key/value grid for the readout.
fn grid_kv(ui: &mut egui::Ui, id: &str, rows: &[(&str, String)]) {
    egui::Grid::new(id).num_columns(2).striped(true).show(ui, |ui| {
        for (k, v) in rows {
            ui.label(egui::RichText::new(*k).size(11.5).color(egui::Color32::from_rgb(150, 145, 185)));
            ui.label(egui::RichText::new(v).size(11.5).color(egui::Color32::from_rgb(210, 206, 240)));
            ui.end_row();
        }
    });
}

fn scene(ctx: &egui::Context, lab: &RampLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        let theta = lab.angle.to_radians();

        // Lay out the right-triangle incline inside `rect` with some margin.
        // Bottom edge sits near the bottom of the view; the vertical side is on
        // the left; the hypotenuse falls from top-left down to bottom-right.
        let margin = 60.0_f32;
        let avail_w = rect.width() - 2.0 * margin;
        let avail_h = rect.height() - 2.0 * margin;

        // Choose a base length so the triangle fits both dimensions.
        let base = (avail_w).min(avail_h / theta.tan().max(0.05)).max(80.0);
        let height = base * theta.tan();

        let bl = egui::pos2(rect.left() + margin, rect.bottom() - margin); // bottom-left
        let br = egui::pos2(bl.x + base, bl.y);                            // bottom-right
        let tl = egui::pos2(bl.x, bl.y - height);                          // top-left (apex)

        // Draw the incline (filled triangle + outline).
        let tri = vec![tl, br, bl];
        painter.add(egui::Shape::convex_polygon(
            tri.clone(),
            egui::Color32::from_rgb(28, 28, 50),
            egui::Stroke::new(2.0, egui::Color32::from_rgb(90, 90, 140)),
        ));
        // Ground line.
        painter.line_segment(
            [egui::pos2(rect.left(), bl.y), egui::pos2(rect.right(), bl.y)],
            egui::Stroke::new(1.5, egui::Color32::from_rgb(70, 70, 100)),
        );

        // Slope geometry in screen space (y down). Down-slope unit vector points
        // from the apex (tl) toward the bottom-right (br).
        let slope_len = (br - tl).length();
        let down = (br - tl) / slope_len;          // along-slope, down-slope positive
        let normal = egui::vec2(down.y, -down.x);  // outward normal (up-right)

        // Pixels per metre, chosen so the whole ramp (s_max) maps onto the slope.
        let ppm = slope_len / lab.s_max;
        let block_w = (1.0_f32 * ppm).clamp(26.0, 70.0);

        // Block centre: slide distance s down the slope, lifted half its size off
        // the surface along the normal.
        let s_px = (lab.s * ppm).clamp(0.0, slope_len);
        let surface = tl + down * s_px;
        let center = surface + normal * (block_w * 0.5);

        // Build the rotated square for the block.
        let hx = down * (block_w * 0.5);
        let hy = normal * (block_w * 0.5);
        let block = vec![
            center - hx - hy,
            center + hx - hy,
            center + hx + hy,
            center - hx + hy,
        ];
        painter.add(egui::Shape::convex_polygon(
            block,
            egui::Color32::from_rgb(220, 90, 60),
            egui::Stroke::new(1.5, egui::Color32::from_rgb(255, 180, 150)),
        ));

        // Angle arc label near the bottom-right corner.
        painter.text(
            br + egui::vec2(-44.0, -10.0),
            egui::Align2::RIGHT_BOTTOM,
            format!("θ = {:.0}°", lab.angle),
            egui::FontId::proportional(15.0),
            egui::Color32::from_rgb(200, 196, 240),
        );

        if lab.show_components {
            let r = lab.resolve();
            // Scale: longest expected force ~ mg. Map that to ~90 px.
            let fscale = 90.0 / (lab.mass * lab.g).max(1.0);

            // Gravity (straight down, screen +y).
            draw_force(&painter, center, egui::vec2(0.0, 1.0) * (lab.mass * lab.g * fscale),
                       egui::Color32::from_rgb(120, 170, 255), "mg");
            // Normal force (along outward normal).
            draw_force(&painter, center, normal * (r.normal * fscale),
                       egui::Color32::from_rgb(120, 230, 160), "N");
            // Friction (along slope; r.fric is down-slope positive).
            if r.fric.abs() > 1e-2 {
                draw_force(&painter, center, down * (r.fric * fscale),
                           egui::Color32::from_rgb(255, 200, 90), "f");
            }
            // Applied force along slope (up-slope = -down).
            if lab.f_applied.abs() > 1e-2 {
                draw_force(&painter, center, down * (-lab.f_applied * fscale),
                           egui::Color32::from_rgb(230, 130, 255), "F");
            }
        }

        // Velocity / state caption.
        painter.text(
            rect.left_top() + egui::vec2(12.0, 10.0),
            egui::Align2::LEFT_TOP,
            format!("v = {:.2} m/s   a = {:.2} m/s²   {}",
                lab.v, lab.resolve().accel,
                if lab.resolve().sliding { "(sliding)" } else { "(static)" }),
            egui::FontId::proportional(13.0),
            egui::Color32::from_rgb(170, 165, 210),
        );
    });
}

/// Draws a force arrow from `origin` with the given screen-space `vec`, labelled.
fn draw_force(painter: &egui::Painter, origin: egui::Pos2, vec: egui::Vec2, col: egui::Color32, label: &str) {
    if vec.length() < 1.0 { return; }
    painter.arrow(origin, vec, egui::Stroke::new(2.5, col));
    let tip = origin + vec;
    painter.text(
        tip + vec.normalized() * 10.0,
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(13.0),
        col,
    );
}
