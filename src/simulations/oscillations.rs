//! Oscillations Lab — one simulation covering the whole SHM curriculum:
//!
//!  37. Mass–Spring system      T = 2π√(m/k); v_max at equilibrium, a_max at amplitude.
//!  38. Simple pendulum         T = 2π√(L/g); period is independent of mass & amplitude.
//!  39. Energy in SHM           E = ½kA²; KE = PE at x = A/√2.
//!  40. SHM from F = −kx         a = −ω²x  ⇒  x(t) = A cos(ωt + φ); A, φ from x₀, v₀.
//!  41. Physical pendulum       T = 2π√(I/mgd); needs the moment of inertia I.
//!
//! Pick a topic in the left panel; the central pane animates the system in real
//! time and the panel reports the live derived quantities. Everything is driven
//! from the same exact-solution `x(t) = A cos(ωt + φ)` / `θ(t) = θ₀ cos(ωt)` so
//! the numbers and the motion always agree.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct OscillationsLabPlugin;

impl Plugin for OscillationsLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OscLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimOscillations)),
        );
    }
}

// ─── Model ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    MassSpring,
    SimplePendulum,
    Energy,
    DiffEq,
    Physical,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Rod,
    Disk,
    Ring,
}

#[derive(Resource)]
pub struct OscLab {
    mode: Mode,
    t: f32,
    playing: bool,
    speed: f32,

    // mass–spring / energy / differential-equation modes
    m: f32,
    k: f32,
    amp: f32, // amplitude A (metres)

    // initial conditions for the F = −kx mode
    x0: f32,
    v0: f32,

    // pendulums
    length: f32, // L (metres)
    g: f32,
    theta0: f32, // amplitude angle (radians)

    // physical pendulum
    body: Body,
    body_mass: f32,
    body_size: f32, // rod length, or disk/ring radius (metres)
    pivot_d: f32,   // pivot→CM distance for the rod (metres)
}

impl Default for OscLab {
    fn default() -> Self {
        Self {
            mode: Mode::MassSpring,
            t: 0.0,
            playing: true,
            speed: 1.0,
            m: 1.0,
            k: 20.0,
            amp: 1.0,
            x0: 1.0,
            v0: 0.0,
            length: 1.0,
            g: 9.81,
            theta0: 0.20,
            body: Body::Rod,
            body_mass: 1.0,
            body_size: 1.2,
            pivot_d: 0.6,
        }
    }
}

const TAU: f32 = std::f32::consts::TAU;

impl OscLab {
    /// Angular frequency ω for the active mode.
    fn omega(&self) -> f32 {
        match self.mode {
            Mode::SimplePendulum => (self.g / self.length.max(1e-3)).sqrt(),
            Mode::Physical => {
                let (i, d) = self.inertia_d();
                (self.body_mass * self.g * d / i.max(1e-6)).sqrt()
            }
            _ => (self.k / self.m.max(1e-3)).sqrt(),
        }
    }

    fn period(&self) -> f32 {
        TAU / self.omega().max(1e-6)
    }

    fn freq(&self) -> f32 {
        1.0 / self.period()
    }

    /// Amplitude A and phase φ for the linear (spring) modes. Only the F = −kx
    /// mode uses a non-zero phase, recovered from the initial conditions.
    fn amp_phase(&self) -> (f32, f32) {
        if self.mode == Mode::DiffEq {
            let w = self.omega();
            let a = (self.x0 * self.x0 + (self.v0 / w).powi(2)).sqrt();
            // x₀ = A cos φ,  v₀ = −Aω sin φ  ⇒  φ = atan2(−v₀/ω, x₀)
            let phi = (-self.v0 / w).atan2(self.x0);
            (a, phi)
        } else {
            (self.amp, 0.0)
        }
    }

    /// Linear displacement x(t) for the spring modes (metres).
    fn x(&self) -> f32 {
        let (a, phi) = self.amp_phase();
        a * (self.omega() * self.t + phi).cos()
    }

    /// Pendulum angle θ(t) (radians, from vertical).
    fn theta(&self) -> f32 {
        self.theta0 * (self.omega() * self.t).cos()
    }

    /// Moment of inertia about the pivot and the pivot→CM distance d.
    fn inertia_d(&self) -> (f32, f32) {
        let m = self.body_mass;
        let s = self.body_size;
        match self.body {
            Body::Rod => {
                let i_cm = m * s * s / 12.0;
                let d = self.pivot_d.clamp(0.02, s / 2.0);
                (i_cm + m * d * d, d) // parallel-axis theorem
            }
            Body::Disk => {
                let i_cm = 0.5 * m * s * s;
                (i_cm + m * s * s, s) // pivot on the rim, d = R
            }
            Body::Ring => {
                let i_cm = m * s * s;
                (i_cm + m * s * s, s) // pivot on the rim, d = R
            }
        }
    }
}

// ─── UI system ────────────────────────────────────────────────────────────────

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<OscLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    ctx.set_style(style);

    if lab.playing {
        let dt = ctx.input(|i| i.stable_dt).min(0.05) * lab.speed;
        lab.t += dt;
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    plane(ctx, &lab);
    Ok(())
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(text)
            .size(13.0)
            .strong()
            .color(egui::Color32::from_rgb(150, 200, 255)),
    );
}

fn val_row(ui: &mut egui::Ui, label: &str, value: String, col: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(12.0).color(egui::Color32::from_rgb(140, 140, 170)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(value).size(13.0).strong().color(col));
        });
    });
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut OscLab) {
    let blue = egui::Color32::from_rgb(120, 180, 255);
    let green = egui::Color32::from_rgb(120, 220, 150);
    let gold = egui::Color32::from_rgb(255, 210, 90);
    let orange = egui::Color32::from_rgb(255, 150, 90);

    egui::SidePanel::left("osc_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(
                egui::RichText::new("Oscillations Lab")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(200, 190, 255)),
            );

            ui.add_space(6.0);
            egui::ComboBox::from_id_salt("osc_mode")
                .selected_text(mode_name(lab.mode))
                .width(270.0)
                .show_ui(ui, |ui| {
                    for m in [
                        Mode::MassSpring,
                        Mode::SimplePendulum,
                        Mode::Energy,
                        Mode::DiffEq,
                        Mode::Physical,
                    ] {
                        if ui.selectable_label(lab.mode == m, mode_name(m)).clicked() {
                            lab.mode = m;
                            lab.t = 0.0;
                        }
                    }
                });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(mode_blurb(lab.mode))
                    .size(11.0)
                    .italics()
                    .color(egui::Color32::from_rgb(120, 120, 155)),
            );

            ui.separator();

            // Transport controls.
            ui.horizontal(|ui| {
                let label = if lab.playing { "⏸ Pause" } else { "▶ Play" };
                if ui.button(label).clicked() {
                    lab.playing = !lab.playing;
                }
                if ui.button("↺ Restart").clicked() {
                    lab.t = 0.0;
                }
                ui.label("speed");
                ui.add(egui::DragValue::new(&mut lab.speed).speed(0.02).range(0.05..=4.0));
            });

            ui.separator();

            // Mode-specific parameters.
            heading(ui, "Parameters");
            match lab.mode {
                Mode::MassSpring | Mode::Energy => {
                    ui.add(egui::Slider::new(&mut lab.m, 0.1..=10.0).text("mass m (kg)"));
                    ui.add(egui::Slider::new(&mut lab.k, 1.0..=200.0).text("stiffness k (N/m)"));
                    ui.add(egui::Slider::new(&mut lab.amp, 0.1..=2.0).text("amplitude A (m)"));
                }
                Mode::DiffEq => {
                    ui.add(egui::Slider::new(&mut lab.m, 0.1..=10.0).text("mass m (kg)"));
                    ui.add(egui::Slider::new(&mut lab.k, 1.0..=200.0).text("stiffness k (N/m)"));
                    ui.add(egui::Slider::new(&mut lab.x0, -2.0..=2.0).text("x₀ (m)"));
                    ui.add(egui::Slider::new(&mut lab.v0, -10.0..=10.0).text("v₀ (m/s)"));
                }
                Mode::SimplePendulum => {
                    ui.add(egui::Slider::new(&mut lab.length, 0.2..=3.0).text("length L (m)"));
                    ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
                    let mut deg = lab.theta0.to_degrees();
                    if ui.add(egui::Slider::new(&mut deg, 2.0..=30.0).text("amplitude θ₀ (°)")).changed() {
                        lab.theta0 = deg.to_radians();
                    }
                    ui.add(egui::Slider::new(&mut lab.m, 0.1..=10.0).text("bob mass m (kg)"));
                }
                Mode::Physical => {
                    egui::ComboBox::from_id_salt("osc_body")
                        .selected_text(body_name(lab.body))
                        .show_ui(ui, |ui| {
                            for b in [Body::Rod, Body::Disk, Body::Ring] {
                                ui.selectable_value(&mut lab.body, b, body_name(b));
                            }
                        });
                    let size_label = if lab.body == Body::Rod { "rod length (m)" } else { "radius R (m)" };
                    ui.add(egui::Slider::new(&mut lab.body_size, 0.3..=2.5).text(size_label));
                    if lab.body == Body::Rod {
                        let max_d = lab.body_size / 2.0;
                        ui.add(egui::Slider::new(&mut lab.pivot_d, 0.02..=max_d).text("pivot→CM d (m)"));
                    }
                    ui.add(egui::Slider::new(&mut lab.body_mass, 0.1..=10.0).text("mass m (kg)"));
                    ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
                }
            }

            ui.separator();
            heading(ui, "Live values");
            let w = lab.omega();
            val_row(ui, "ω (rad/s)", format!("{w:.3}"), blue);
            val_row(ui, "period  T", format!("{:.3} s", lab.period()), gold);
            val_row(ui, "frequency f", format!("{:.3} Hz", lab.freq()), gold);

            match lab.mode {
                Mode::MassSpring => {
                    let (a, _) = lab.amp_phase();
                    val_row(ui, "v_max = Aω", format!("{:.3} m/s", a * w), green);
                    val_row(ui, "a_max = Aω²", format!("{:.3} m/s²", a * w * w), orange);
                    val_row(ui, "x(t)", format!("{:+.3} m", lab.x()), blue);
                }
                Mode::Energy => {
                    let (a, _) = lab.amp_phase();
                    let x = lab.x();
                    let e = 0.5 * lab.k * a * a;
                    let pe = 0.5 * lab.k * x * x;
                    let ke = (e - pe).max(0.0);
                    val_row(ui, "total  E = ½kA²", format!("{e:.3} J"), gold);
                    val_row(ui, "KE", format!("{ke:.3} J"), green);
                    val_row(ui, "PE", format!("{pe:.3} J"), blue);
                    val_row(ui, "KE = PE at x", format!("±{:.3} m", a / 2.0_f32.sqrt()), orange);
                }
                Mode::DiffEq => {
                    let (a, phi) = lab.amp_phase();
                    val_row(ui, "A = √(x₀²+(v₀/ω)²)", format!("{a:.3} m"), green);
                    val_row(ui, "φ", format!("{:+.3} rad", phi), orange);
                    val_row(ui, "x(t)", format!("{:+.3} m", lab.x()), blue);
                }
                Mode::SimplePendulum => {
                    val_row(ui, "θ(t)", format!("{:+.2}°", lab.theta().to_degrees()), blue);
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new("T depends on L and g only — not on mass or (small) amplitude.")
                            .size(11.0)
                            .color(green),
                    );
                }
                Mode::Physical => {
                    let (i, d) = lab.inertia_d();
                    val_row(ui, "I (pivot)", format!("{i:.3} kg·m²"), green);
                    val_row(ui, "d (pivot→CM)", format!("{d:.3} m"), blue);
                    val_row(ui, "θ(t)", format!("{:+.2}°", lab.theta().to_degrees()), blue);
                }
            }

            ui.add_space(8.0);
            ui.separator();
            ui.label(
                egui::RichText::new(mode_formula(lab.mode))
                    .size(13.0)
                    .color(egui::Color32::from_rgb(235, 230, 255)),
            );
        });
}

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::MassSpring => "Mass–Spring System",
        Mode::SimplePendulum => "Simple Pendulum",
        Mode::Energy => "Energy in SHM",
        Mode::DiffEq => "SHM from F = −kx",
        Mode::Physical => "Physical Pendulum",
    }
}

fn body_name(b: Body) -> &'static str {
    match b {
        Body::Rod => "Uniform rod",
        Body::Disk => "Solid disk (rim pivot)",
        Body::Ring => "Thin ring (rim pivot)",
    }
}

fn mode_blurb(m: Mode) -> &'static str {
    match m {
        Mode::MassSpring => "Displace the block and let it go. Watch speed peak at the centre and acceleration peak at the ends.",
        Mode::SimplePendulum => "A point bob on a light string. Change the mass and amplitude — the period won't budge.",
        Mode::Energy => "Energy sloshes between kinetic and potential while the total stays put. They're equal at x = A/√2.",
        Mode::DiffEq => "F = −kx gives a = −ω²x, whose solution is a cosine. Set x₀ and v₀ to fix the amplitude and phase.",
        Mode::Physical => "A rigid body swinging about a pivot. The period needs the moment of inertia, not just the mass.",
    }
}

fn mode_formula(m: Mode) -> &'static str {
    match m {
        Mode::MassSpring => "T = 2π√(m/k)",
        Mode::SimplePendulum => "T = 2π√(L/g)",
        Mode::Energy => "E = ½kA² = ½k x² + ½m v²",
        Mode::DiffEq => "a = −ω²x  ⇒  x(t) = A cos(ωt + φ)",
        Mode::Physical => "T = 2π√(I / m g d)",
    }
}

// ─── Drawing ──────────────────────────────────────────────────────────────────

fn plane(ctx: &egui::Context, lab: &OscLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        match lab.mode {
            Mode::MassSpring => draw_spring(&painter, rect, lab, false),
            Mode::Energy => draw_spring(&painter, rect, lab, true),
            Mode::DiffEq => draw_diffeq(&painter, rect, lab),
            Mode::SimplePendulum => draw_simple_pendulum(&painter, rect, lab),
            Mode::Physical => draw_physical_pendulum(&painter, rect, lab),
        }
    });
}

fn text(painter: &egui::Painter, p: egui::Pos2, anchor: egui::Align2, s: &str, size: f32, col: egui::Color32) {
    painter.text(p, anchor, s, egui::FontId::proportional(size), col);
}

/// A zig-zag spring polyline from `a` to `b`.
fn spring_shape(a: egui::Pos2, b: egui::Pos2, coils: usize, width: f32) -> Vec<egui::Pos2> {
    let mut pts = vec![a];
    let dir = b - a;
    let len = dir.length().max(1e-3);
    let ux = dir / len;
    let uy = egui::vec2(-ux.y, ux.x); // perpendicular
    let lead = 0.12; // straight segment fraction at each end
    let n = coils * 2;
    for i in 0..=n {
        let f = lead + (1.0 - 2.0 * lead) * (i as f32 / n as f32);
        let off = if i % 2 == 0 { width } else { -width };
        let off = if i == 0 || i == n { 0.0 } else { off };
        pts.push(a + ux * (len * f) + uy * off);
    }
    pts.push(b);
    pts
}

fn draw_spring(painter: &egui::Painter, rect: egui::Rect, lab: &OscLab, energy: bool) {
    let blue = egui::Color32::from_rgb(150, 170, 255);
    let block_col = egui::Color32::from_rgb(120, 200, 160);
    let gold = egui::Color32::from_rgb(255, 210, 90);
    let orange = egui::Color32::from_rgb(255, 150, 90);
    let faint = egui::Color32::from_rgb(70, 70, 105);

    let (a, _) = lab.amp_phase();
    let w = lab.omega();
    let x = lab.x();

    let cy = rect.center().y - if energy { 30.0 } else { 0.0 };
    let wall_x = rect.left() + 70.0;
    let usable = (rect.width() - 220.0).max(160.0);
    let x_eq = wall_x + 70.0 + usable * 0.45;
    let pxm = (usable * 0.30) / a.max(0.1);

    let block_w = 56.0;
    let block_h = 56.0;
    let block_cx = x_eq + x * pxm;

    // Equilibrium + amplitude guides.
    painter.line_segment(
        [egui::pos2(x_eq, cy - 90.0), egui::pos2(x_eq, cy + 90.0)],
        egui::Stroke::new(1.0, faint),
    );
    text(painter, egui::pos2(x_eq, cy + 96.0), egui::Align2::CENTER_TOP, "x = 0", 11.0, faint);
    for s in [-1.0_f32, 1.0] {
        let ax = x_eq + s * a * pxm;
        painter.line_segment(
            [egui::pos2(ax, cy - 70.0), egui::pos2(ax, cy + 70.0)],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(90, 60, 60)),
        );
        text(
            painter,
            egui::pos2(ax, cy - 76.0),
            egui::Align2::CENTER_BOTTOM,
            if s < 0.0 { "−A" } else { "+A" },
            11.0,
            orange,
        );
    }

    // KE = PE markers at ±A/√2.
    if energy {
        for s in [-1.0_f32, 1.0] {
            let mx = x_eq + s * (a / 2.0_f32.sqrt()) * pxm;
            painter.line_segment(
                [egui::pos2(mx, cy - 50.0), egui::pos2(mx, cy + 50.0)],
                egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 120, 70)),
            );
        }
        text(
            painter,
            egui::pos2(x_eq, cy - 100.0),
            egui::Align2::CENTER_BOTTOM,
            "KE = PE at x = ±A/√2",
            12.0,
            gold,
        );
    }

    // Wall + spring + block.
    painter.line_segment(
        [egui::pos2(wall_x, cy - 70.0), egui::pos2(wall_x, cy + 70.0)],
        egui::Stroke::new(4.0, egui::Color32::from_rgb(120, 120, 150)),
    );
    let block_left = egui::pos2(block_cx - block_w * 0.5, cy);
    let coils = spring_shape(egui::pos2(wall_x, cy), block_left, 14, 16.0);
    painter.add(egui::Shape::line(coils, egui::Stroke::new(2.0, blue)));

    let block = egui::Rect::from_center_size(egui::pos2(block_cx, cy), egui::vec2(block_w, block_h));
    painter.rect_filled(block, 6.0, block_col);
    painter.rect_stroke(
        block,
        6.0,
        egui::Stroke::new(1.5, egui::Color32::WHITE),
        egui::StrokeKind::Outside,
    );

    // Velocity (gold) and acceleration (orange) arrows from the block.
    let v = -a * w * (w * lab.t + lab.amp_phase().1).sin();
    let acc = -w * w * x;
    let vscale = (usable * 0.30) / (a * w).max(1e-3);
    let ascale = (usable * 0.22) / (a * w * w).max(1e-3);
    if v.abs() > 1e-2 {
        painter.arrow(
            egui::pos2(block_cx, cy - 42.0),
            egui::vec2(v * vscale, 0.0),
            egui::Stroke::new(3.0, gold),
        );
        text(painter, egui::pos2(block_cx, cy - 58.0), egui::Align2::CENTER_BOTTOM, "v", 12.0, gold);
    }
    if acc.abs() > 1e-2 {
        painter.arrow(
            egui::pos2(block_cx, cy + 42.0),
            egui::vec2(acc * ascale, 0.0),
            egui::Stroke::new(3.0, orange),
        );
        text(painter, egui::pos2(block_cx, cy + 58.0), egui::Align2::CENTER_TOP, "a", 12.0, orange);
    }

    if energy {
        draw_energy_bars(painter, rect, lab);
    } else {
        draw_timeseries(painter, rect, lab);
    }
}

fn draw_energy_bars(painter: &egui::Painter, rect: egui::Rect, lab: &OscLab) {
    let green = egui::Color32::from_rgb(120, 220, 150);
    let blue = egui::Color32::from_rgb(110, 150, 255);
    let gold = egui::Color32::from_rgb(255, 210, 90);

    let (a, _) = lab.amp_phase();
    let x = lab.x();
    let e = (0.5 * lab.k * a * a).max(1e-6);
    let pe = 0.5 * lab.k * x * x;
    let ke = (e - pe).max(0.0);

    let bw = 46.0;
    let gap = 26.0;
    let base_y = rect.bottom() - 80.0;
    let h = 170.0;
    let x0 = rect.right() - (bw * 3.0 + gap * 2.0) - 40.0;

    let bars = [("KE", ke, green), ("PE", pe, blue), ("E", e, gold)];
    for (i, (name, val, col)) in bars.iter().enumerate() {
        let bx = x0 + i as f32 * (bw + gap);
        let frac = (val / e).clamp(0.0, 1.0);
        let bh = h * frac;
        let bar = egui::Rect::from_min_max(egui::pos2(bx, base_y - bh), egui::pos2(bx + bw, base_y));
        painter.rect_filled(bar, 3.0, *col);
        let frame = egui::Rect::from_min_max(egui::pos2(bx, base_y - h), egui::pos2(bx + bw, base_y));
        painter.rect_stroke(
            frame,
            3.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 90)),
            egui::StrokeKind::Outside,
        );
        text(painter, egui::pos2(bx + bw * 0.5, base_y + 6.0), egui::Align2::CENTER_TOP, name, 12.0, *col);
        text(
            painter,
            egui::pos2(bx + bw * 0.5, base_y - bh - 6.0),
            egui::Align2::CENTER_BOTTOM,
            &format!("{val:.2}"),
            11.0,
            *col,
        );
    }
}

/// Scrolling x(t), v(t), a(t) traces for the spring modes.
fn draw_timeseries(painter: &egui::Painter, rect: egui::Rect, lab: &OscLab) {
    let gx0 = rect.left() + 40.0;
    let gx1 = rect.right() - 40.0;
    let gy = rect.bottom() - 70.0;
    let gh = 46.0;
    if gx1 - gx0 < 80.0 {
        return;
    }

    let (a, phi) = lab.amp_phase();
    let w = lab.omega();
    let periods = 3.0;
    let span = periods * lab.period();

    painter.line_segment(
        [egui::pos2(gx0, gy), egui::pos2(gx1, gy)],
        egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 50, 75)),
    );

    let traces: [(egui::Color32, f32); 3] = [
        (egui::Color32::from_rgb(150, 170, 255), a),          // x
        (egui::Color32::from_rgb(255, 210, 90), a * w),       // v
        (egui::Color32::from_rgb(255, 150, 90), a * w * w),   // a
    ];
    let labels = ["x(t)", "v(t)", "a(t)"];
    for (idx, (col, amp)) in traces.iter().enumerate() {
        let amp = amp.max(1e-3);
        let n = 200;
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let tt = lab.t - span + span * (i as f32 / n as f32);
            let ph = w * tt + phi;
            let val = match idx {
                0 => a * ph.cos(),
                1 => -a * w * ph.sin(),
                _ => -a * w * w * ph.cos(),
            };
            let px = gx0 + (gx1 - gx0) * (i as f32 / n as f32);
            let py = gy - (val / amp) * gh;
            pts.push(egui::pos2(px, py));
        }
        painter.add(egui::Shape::line(pts, egui::Stroke::new(1.5, *col)));
        text(painter, egui::pos2(gx0 + 60.0 * idx as f32, gy + gh + 8.0), egui::Align2::LEFT_TOP, labels[idx], 11.0, *col);
    }
    // "now" marker at the right edge.
    painter.line_segment(
        [egui::pos2(gx1, gy - gh), egui::pos2(gx1, gy + gh)],
        egui::Stroke::new(1.0, egui::Color32::from_rgb(90, 90, 120)),
    );
}

fn draw_diffeq(painter: &egui::Painter, rect: egui::Rect, lab: &OscLab) {
    let (a, phi) = lab.amp_phase();
    let w = lab.omega();

    // The derivation, spelled out.
    let lines: [(String, egui::Color32); 5] = [
        ("F = −k x   (Hooke's law restoring force)".to_string(), egui::Color32::from_rgb(220, 220, 250)),
        ("m a = −k x   ⇒   a = −(k/m) x = −ω² x".to_string(), egui::Color32::from_rgb(200, 200, 240)),
        (format!("ω = √(k/m) = {w:.3} rad/s"), egui::Color32::from_rgb(120, 180, 255)),
        ("Solution:   x(t) = A cos(ωt + φ)".to_string(), egui::Color32::from_rgb(255, 210, 90)),
        (format!("A = √(x₀² + (v₀/ω)²) = {a:.3} m,   φ = {phi:+.3} rad"), egui::Color32::from_rgb(120, 220, 150)),
    ];
    let mut ty = rect.top() + 40.0;
    for (s, col) in &lines {
        text(painter, egui::pos2(rect.left() + 40.0, ty), egui::Align2::LEFT_TOP, s, 16.0, *col);
        ty += 30.0;
    }

    // The curve with the current point riding along it.
    let gx0 = rect.left() + 50.0;
    let gx1 = rect.right() - 50.0;
    let gcy = rect.center().y + 60.0;
    let gh = 90.0;
    let span = 3.0 * lab.period();
    painter.line_segment(
        [egui::pos2(gx0, gcy), egui::pos2(gx1, gcy)],
        egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 50, 75)),
    );
    let amp = a.max(0.1);
    let n = 240;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let tt = span * (i as f32 / n as f32);
        let val = a * (w * tt + phi).cos();
        let px = gx0 + (gx1 - gx0) * (i as f32 / n as f32);
        let py = gcy - (val / amp) * gh;
        pts.push(egui::pos2(px, py));
    }
    painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 210, 90))));

    let now = (lab.t % span) / span;
    let nx = gx0 + (gx1 - gx0) * now;
    let nval = a * (w * (lab.t % span) + phi).cos();
    let ny = gcy - (nval / amp) * gh;
    painter.circle_filled(egui::pos2(nx, ny), 6.0, egui::Color32::from_rgb(120, 220, 150));
    painter.line_segment(
        [egui::pos2(nx, gcy - gh), egui::pos2(nx, gcy + gh)],
        egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 110)),
    );
}

fn draw_simple_pendulum(painter: &egui::Painter, rect: egui::Rect, lab: &OscLab) {
    let string_col = egui::Color32::from_rgb(180, 180, 210);
    let bob_col = egui::Color32::from_rgb(120, 200, 160);
    let faint = egui::Color32::from_rgb(70, 70, 105);

    let pivot = egui::pos2(rect.center().x, rect.top() + 70.0);
    let pxm = ((rect.height() - 160.0).max(120.0)) / 3.0_f32.max(lab.length);
    let len_px = (lab.length * pxm).min(rect.height() - 150.0);

    let th = lab.theta();
    let dir = egui::vec2(th.sin(), th.cos()); // from pivot, +y down
    let bob = pivot + dir * len_px;
    let r = 10.0 + 6.0 * lab.m.sqrt();

    // Vertical reference + amplitude arc.
    painter.line_segment(
        [pivot, pivot + egui::vec2(0.0, len_px + r)],
        egui::Stroke::new(1.0, faint),
    );
    let arc_n = 40;
    let mut arc = Vec::with_capacity(arc_n + 1);
    for i in 0..=arc_n {
        let a = -lab.theta0 + 2.0 * lab.theta0 * (i as f32 / arc_n as f32);
        arc.push(pivot + egui::vec2(a.sin(), a.cos()) * len_px);
    }
    painter.add(egui::Shape::line(arc, egui::Stroke::new(1.0, egui::Color32::from_rgb(90, 60, 60))));

    // String + bob.
    painter.line_segment([pivot, bob], egui::Stroke::new(2.0, string_col));
    painter.circle_filled(pivot, 4.0, egui::Color32::from_rgb(150, 150, 180));
    painter.circle_filled(bob, r, bob_col);
    painter.circle_stroke(bob, r, egui::Stroke::new(1.5, egui::Color32::WHITE));

    text(
        painter,
        egui::pos2(pivot.x + 8.0, pivot.y + len_px * 0.5),
        egui::Align2::LEFT_CENTER,
        &format!("L = {:.2} m", lab.length),
        12.0,
        string_col,
    );
    text(
        painter,
        egui::pos2(rect.center().x, rect.bottom() - 40.0),
        egui::Align2::CENTER_BOTTOM,
        "Change mass or amplitude — the period stays the same.",
        13.0,
        egui::Color32::from_rgb(120, 220, 150),
    );
}

fn draw_physical_pendulum(painter: &egui::Painter, rect: egui::Rect, lab: &OscLab) {
    let body_col = egui::Color32::from_rgb(150, 170, 255);
    let cm_col = egui::Color32::from_rgb(255, 210, 90);
    let faint = egui::Color32::from_rgb(70, 70, 105);

    let (i, d) = lab.inertia_d();
    let pivot = egui::pos2(rect.center().x, rect.top() + 90.0);
    let extent = match lab.body {
        Body::Rod => lab.body_size,
        _ => 2.0 * lab.body_size,
    };
    let pxm = ((rect.height() - 220.0).max(140.0)) / extent.max(0.5);

    let th = lab.theta();
    let dir = egui::vec2(th.sin(), th.cos()); // pivot → downward, rotated by θ
    let cm = pivot + dir * (d * pxm);

    // Vertical reference.
    painter.line_segment(
        [pivot, pivot + egui::vec2(0.0, (d * pxm) + 40.0)],
        egui::Stroke::new(1.0, faint),
    );

    match lab.body {
        Body::Rod => {
            let half = (lab.body_size * 0.5) * pxm;
            let top = cm - dir * half;
            let bot = cm + dir * half;
            painter.line_segment([top, bot], egui::Stroke::new(6.0, body_col));
        }
        Body::Disk => {
            let r = lab.body_size * pxm;
            painter.circle_filled(cm, r, egui::Color32::from_rgba_unmultiplied(150, 170, 255, 120));
            painter.circle_stroke(cm, r, egui::Stroke::new(2.0, body_col));
        }
        Body::Ring => {
            let r = lab.body_size * pxm;
            painter.circle_stroke(cm, r, egui::Stroke::new(4.0, body_col));
        }
    }

    // Pivot, CM, and the distance d between them.
    painter.line_segment([pivot, cm], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 110, 140)));
    painter.circle_filled(pivot, 5.0, egui::Color32::from_rgb(200, 200, 220));
    painter.circle_filled(cm, 6.0, cm_col);
    text(painter, pivot + egui::vec2(8.0, -6.0), egui::Align2::LEFT_BOTTOM, "pivot", 11.0, egui::Color32::from_rgb(200, 200, 220));
    text(
        painter,
        cm + egui::vec2(10.0, 0.0),
        egui::Align2::LEFT_CENTER,
        &format!("CM  (d = {d:.2} m)"),
        11.0,
        cm_col,
    );
    text(
        painter,
        egui::pos2(rect.center().x, rect.bottom() - 46.0),
        egui::Align2::CENTER_BOTTOM,
        &format!("I = {i:.3} kg·m²    →    T = 2π√(I / mgd) = {:.3} s", lab.period()),
        14.0,
        egui::Color32::from_rgb(235, 230, 255),
    );
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() < tol
    }

    #[test]
    fn mass_spring_period_matches_formula() {
        let lab = OscLab { mode: Mode::MassSpring, m: 2.0, k: 8.0, ..Default::default() };
        let expected = TAU * (2.0_f32 / 8.0).sqrt();
        assert!(approx(lab.period(), expected, 1e-4), "T = {}", lab.period());
    }

    #[test]
    fn pendulum_period_independent_of_mass_and_amplitude() {
        let a = OscLab { mode: Mode::SimplePendulum, length: 1.0, g: 9.81, m: 1.0, theta0: 0.1, ..Default::default() };
        let b = OscLab { mode: Mode::SimplePendulum, length: 1.0, g: 9.81, m: 9.0, theta0: 0.3, ..Default::default() };
        assert!(approx(a.period(), b.period(), 1e-5));
        let expected = TAU * (1.0_f32 / 9.81).sqrt();
        assert!(approx(a.period(), expected, 1e-4));
    }

    #[test]
    fn energy_is_equipartitioned_at_amp_over_root_two() {
        let lab = OscLab { mode: Mode::Energy, k: 10.0, amp: 1.0, ..Default::default() };
        let x = lab.amp / 2.0_f32.sqrt();
        let pe = 0.5 * lab.k * x * x;
        let total = 0.5 * lab.k * lab.amp * lab.amp;
        assert!(approx(pe, total - pe, 1e-5), "PE {pe} vs KE {}", total - pe);
    }

    #[test]
    fn diffeq_recovers_amplitude_from_initial_conditions() {
        // x0 = 0, v0 = A0*ω  ⇒  A = A0
        let lab = OscLab { mode: Mode::DiffEq, k: 16.0, m: 1.0, x0: 0.0, v0: 4.0, ..Default::default() };
        let w = lab.omega(); // = 4
        let (a, _) = lab.amp_phase();
        assert!(approx(a, 4.0 / w, 1e-4), "A = {a}");
    }

    #[test]
    fn physical_pendulum_rod_about_end_period() {
        // Rod pivoted at the end: I = (1/3) m L², d = L/2.
        let l = 1.0_f32;
        let lab = OscLab {
            mode: Mode::Physical,
            body: Body::Rod,
            body_mass: 1.0,
            body_size: l,
            pivot_d: l / 2.0,
            g: 9.81,
            ..Default::default()
        };
        let (i, d) = lab.inertia_d();
        assert!(approx(i, l * l / 3.0, 1e-4), "I = {i}");
        assert!(approx(d, 0.5, 1e-4));
        let expected = TAU * (i / (1.0 * 9.81 * d)).sqrt();
        assert!(approx(lab.period(), expected, 1e-4));
    }
}
