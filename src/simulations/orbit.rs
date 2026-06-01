//! Orbital Mechanics — gravitation as a single lab (Gravitation problems 42, 43
//! & 44).
//!
//!  • Circular orbit : setting gravity = centripetal force gives v = √(GM/r),
//!    period T = 2π√(r³/GM) (Kepler's third law, T² ∝ r³), and the orbital
//!    energies KE = +GMm/2r, U = −GMm/r, E = −GMm/2r (bound ⇒ E < 0).
//!  • Escape velocity : total mechanical energy = 0 ⇒ v_escape = √(2GM/R).
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

const G: f64 = 6.674e-11;

pub struct OrbitLabPlugin;

impl Plugin for OrbitLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbitLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimOrbit)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Orbit, Escape }

#[derive(Resource)]
pub struct OrbitLab {
    mode: Mode,
    m_planet: f64, // ×10²⁴ kg
    r_planet: f64, // ×10⁶ m
    r_orbit: f64,  // ×10⁶ m
    m_sat: f64,    // kg

    // Orbit animation.
    theta: f32,
    playing: bool,

    // Escape animation.
    launch_frac: f64, // launch speed as a fraction of v_escape
    alt: f64,         // current altitude above surface (×10⁶ m)
    vel: f64,         // current radial speed (m/s)
    esc_running: bool,
}

impl Default for OrbitLab {
    fn default() -> Self {
        Self {
            mode: Mode::Orbit,
            m_planet: 5.97, // Earth
            r_planet: 6.37,
            r_orbit: 7.0,
            m_sat: 500.0,
            theta: 0.0,
            playing: true,
            launch_frac: 1.0,
            alt: 0.0,
            vel: 0.0,
            esc_running: false,
        }
    }
}

impl OrbitLab {
    fn gm(&self) -> f64 { G * self.m_planet * 1e24 }
    fn r(&self) -> f64 { self.r_orbit * 1e6 }
    fn rp(&self) -> f64 { self.r_planet * 1e6 }

    fn v_orbit(&self) -> f64 { (self.gm() / self.r()).sqrt() }
    fn period(&self) -> f64 { std::f64::consts::TAU * (self.r().powi(3) / self.gm()).sqrt() }
    fn ke(&self) -> f64 { self.gm() * self.m_sat / (2.0 * self.r()) }
    fn u(&self) -> f64 { -self.gm() * self.m_sat / self.r() }
    fn e_total(&self) -> f64 { -self.gm() * self.m_sat / (2.0 * self.r()) }
    fn kepler_const(&self) -> f64 { self.period().powi(2) / self.r().powi(3) }

    fn v_escape(&self) -> f64 { (2.0 * self.gm() / self.rp()).sqrt() }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<OrbitLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    let dt = ctx.input(|i| i.stable_dt).min(0.05) as f32;
    match lab.mode {
        Mode::Orbit if lab.playing => {
            // Spin at a visible rate (a few seconds per revolution regardless of T).
            lab.theta += dt * 0.7;
            ctx.request_repaint();
        }
        Mode::Escape if lab.esc_running => {
            // Integrate radial flight under real gravity (scaled time ×400).
            let steps = 40;
            let h = (dt as f64) * 400.0 / steps as f64;
            for _ in 0..steps {
                let r = lab.rp() + lab.alt * 1e6;
                let a = -lab.gm() / (r * r);
                lab.vel += a * h;
                lab.alt += lab.vel * h / 1e6;
                if lab.alt < 0.0 { lab.alt = 0.0; lab.vel = 0.0; lab.esc_running = false; break; }
                if lab.alt > 60.0 { lab.esc_running = false; break; } // escaped off-screen
            }
            ctx.request_repaint();
        }
        _ => {}
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut OrbitLab) {
    egui::SidePanel::left("orbit_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Orbital Mechanics").size(18.0)
                .color(egui::Color32::from_rgb(120, 180, 255)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Orbit, "Circular orbit");
                ui.selectable_value(&mut lab.mode, Mode::Escape, "Escape velocity");
            });
            ui.add_space(2.0);

            ui.label(egui::RichText::new("Planet").strong());
            ui.add(egui::Slider::new(&mut lab.m_planet, 0.1..=2000.0).logarithmic(true).text("mass M (×10²⁴ kg)"));
            ui.add(egui::Slider::new(&mut lab.r_planet, 1.0..=70.0).text("radius R (×10⁶ m)"));

            match lab.mode {
                Mode::Orbit => {
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("GMm/r² = mv²/r  ⇒  v = √(GM/r)");
                    ui.label("T = 2π√(r³/GM),   E = −GMm/2r");
                    ui.separator();
                    let rp = lab.r_planet;
                    ui.add(egui::Slider::new(&mut lab.r_orbit, rp..=70.0).text("orbit radius r (×10⁶ m)"));
                    ui.add(egui::Slider::new(&mut lab.m_sat, 1.0..=1e5).logarithmic(true).text("satellite m (kg)"));
                    ui.separator();
                    let t = lab.period();
                    grid_kv(ui, "orb_live", &[
                        ("orbital speed v", format!("{:.0} m/s  ({:.2} km/s)", lab.v_orbit(), lab.v_orbit() / 1e3)),
                        ("period T", format!("{:.0} s  ({:.2} h)", t, t / 3600.0)),
                        ("kinetic KE", fmt_j(lab.ke())),
                        ("potential U", fmt_j(lab.u())),
                        ("total E", fmt_j(lab.e_total())),
                        ("T²/r³ (Kepler)", format!("{:.3e} s²/m³", lab.kepler_const())),
                    ]);
                    ui.label(egui::RichText::new("T²/r³ stays fixed as you change r Kepler's third law. \
                        Total energy is negative: the orbit is bound.")
                        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
                    ui.add_space(4.0);
                    if ui.button(if lab.playing { "Pause" } else { "Play" }).clicked() {
                        lab.playing = !lab.playing;
                    }
                }
                Mode::Escape => {
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("½mv² − GMm/R = 0");
                    ui.label("v_escape = √(2GM/R)");
                    ui.separator();
                    ui.add(egui::Slider::new(&mut lab.launch_frac, 0.3..=1.4).text("launch v / v_escape"));
                    let vesc = lab.v_escape();
                    let vl = lab.launch_frac * vesc;
                    let e_tot = 0.5 * lab.m_sat * vl * vl - lab.gm() * lab.m_sat / lab.rp();
                    grid_kv(ui, "esc_live", &[
                        ("v_escape", format!("{:.0} m/s  ({:.2} km/s)", vesc, vesc / 1e3)),
                        ("launch speed", format!("{:.0} m/s  ({:.2} km/s)", vl, vl / 1e3)),
                        ("launch KE", fmt_j(0.5 * lab.m_sat * vl * vl)),
                        ("surface U", fmt_j(-lab.gm() * lab.m_sat / lab.rp())),
                        ("total E", fmt_j(e_tot)),
                        ("verdict", if e_tot >= 0.0 { "ESCAPES (E ≥ 0)".into() } else { "falls back (E < 0)".into() }),
                    ]);
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button(if lab.esc_running { "Pause" } else { "Launch!" }).clicked() {
                            if !lab.esc_running && lab.alt <= 0.0 {
                                lab.vel = vl; // fire from the surface
                            }
                            lab.esc_running = !lab.esc_running;
                        }
                        if ui.button("Reset").clicked() {
                            lab.esc_running = false; lab.alt = 0.0; lab.vel = 0.0;
                        }
                    });
                }
            }
        });
}

/// Formats an energy in joules with a sign and an engineering suffix.
fn fmt_j(j: f64) -> String {
    let a = j.abs();
    let (val, suf) = if a >= 1e12 { (j / 1e12, "TJ") }
        else if a >= 1e9 { (j / 1e9, "GJ") }
        else if a >= 1e6 { (j / 1e6, "MJ") }
        else if a >= 1e3 { (j / 1e3, "kJ") }
        else { (j, "J") };
    format!("{val:.2} {suf}")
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

fn scene(ctx: &egui::Context, lab: &OrbitLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(6, 6, 14));
        // Starfield.
        for k in 0..60 {
            let x = rect.left() + (rect.width()) * ((k as f32 * 53.0).sin() * 0.5 + 0.5);
            let y = rect.top() + (rect.height()) * ((k as f32 * 97.0).cos() * 0.5 + 0.5);
            painter.circle_filled(egui::pos2(x, y), 1.0, egui::Color32::from_rgb(60, 60, 90));
        }
        let c = rect.center();

        match lab.mode {
            Mode::Orbit => {
                // Scale so the orbit radius fills most of the view.
                let max_px = (rect.width().min(rect.height())) * 0.42;
                let scale = max_px / lab.r_orbit as f32;
                let rp_px = (lab.r_planet as f32 * scale).max(8.0);
                let ro_px = lab.r_orbit as f32 * scale;
                painter.circle_stroke(c, ro_px, egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 70, 110)));
                painter.circle_filled(c, rp_px, egui::Color32::from_rgb(70, 120, 200));
                painter.circle_stroke(c, rp_px, egui::Stroke::new(1.5, egui::Color32::from_rgb(140, 180, 240)));
                let sat = c + egui::vec2(lab.theta.cos(), lab.theta.sin()) * ro_px;
                painter.circle_filled(sat, 6.0, egui::Color32::from_rgb(255, 204, 77));
                // Velocity tangent.
                let tang = egui::vec2(-lab.theta.sin(), lab.theta.cos());
                painter.arrow(sat, tang * 28.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("v = {:.2} km/s   T = {:.2} h", lab.v_orbit() / 1e3, lab.period() / 3600.0),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::Escape => {
                // Planet at the bottom; the projectile rises vertically.
                let base = egui::pos2(c.x, rect.bottom() - 60.0);
                let scale = (rect.height() - 120.0) / 60.0; // 60 ×10⁶ m maps to view
                let rp_px = 46.0;
                painter.circle_filled(base, rp_px, egui::Color32::from_rgb(70, 120, 200));
                painter.circle_stroke(base, rp_px, egui::Stroke::new(1.5, egui::Color32::from_rgb(140, 180, 240)));
                let proj = base - egui::vec2(0.0, rp_px + lab.alt as f32 * scale);
                painter.circle_filled(proj, 6.0, egui::Color32::from_rgb(255, 204, 77));
                painter.arrow(proj, egui::vec2(0.0, -(lab.vel.max(0.0) as f32 / lab.v_escape() as f32 * 40.0)),
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 230, 160)));
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("v_escape = {:.2} km/s   altitude = {:.1}×10⁶ m   v = {:.2} km/s",
                        lab.v_escape() / 1e3, lab.alt, lab.vel / 1e3),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
        }
    });
}
