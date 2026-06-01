//! Atwood Lab — the pulley masterclass. Covers Forces & Dynamics problems 8 and
//! 9.
//!
//!  • Classic   (problem 8): two masses hang over a frictionless, massless
//!    pulley. Treat the pair as one system for the acceleration,
//!    a = (m₂−m₁)g /(m₁+m₂), then isolate one mass for the tension,
//!    T = 2m₁m₂g /(m₁+m₂).
//!  • Modified  (problem 9): m₁ sits on a horizontal table, connected over a
//!    pulley to a hanging m₂. Same system approach, now with one horizontal
//!    component — and an optional table friction (μs / μk) for the harder case.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct AtwoodLabPlugin;

impl Plugin for AtwoodLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AtwoodLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimAtwood)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Classic,  // problem 8
    Modified, // problem 9
}

#[derive(Resource)]
pub struct AtwoodLab {
    mode: Mode,
    m1: f32, // classic: left hanging mass; modified: mass on the table
    m2: f32, // classic: right hanging mass; modified: hanging mass
    g: f32,
    mu_s: f32, // table static friction (modified)
    mu_k: f32, // table kinetic friction (modified)
    frictionless: bool,

    // Simulation state. `p` is the system displacement (m): in classic mode it's
    // how far m₂ has descended (m₁ rises by the same amount); in modified mode
    // it's how far m₂ has fallen (= how far m₁ slid toward the pulley).
    p: f32,
    v: f32,
    p_max: f32,
    running: bool,
    speed: f32,
}

impl Default for AtwoodLab {
    fn default() -> Self {
        Self {
            mode: Mode::Classic,
            m1: 3.0,
            m2: 5.0,
            g: 9.8,
            mu_s: 0.30,
            mu_k: 0.20,
            frictionless: true,
            p: 0.0,
            v: 0.0,
            p_max: 3.0,
            running: false,
            speed: 1.0,
        }
    }
}

/// Computed system dynamics. `accel` is positive in the displacement direction
/// `p` (classic: m₂ down; modified: m₂ down / m₁ toward the pulley).
struct Dyn {
    accel: f32,
    tension: f32,
    held: bool, // modified mode: static friction holds the system at rest
}

impl AtwoodLab {
    fn mu_s_eff(&self) -> f32 { if self.frictionless { 0.0 } else { self.mu_s } }
    fn mu_k_eff(&self) -> f32 { if self.frictionless { 0.0 } else { self.mu_k } }

    fn dynamics(&self) -> Dyn {
        let total = self.m1 + self.m2;
        match self.mode {
            Mode::Classic => {
                // a = (m₂ − m₁)g /(m₁+m₂),  T = 2m₁m₂g /(m₁+m₂).
                let accel = (self.m2 - self.m1) * self.g / total;
                let tension = 2.0 * self.m1 * self.m2 * self.g / total;
                Dyn { accel, tension, held: false }
            }
            Mode::Modified => {
                // m₂ pulls the system; table friction on m₁ resists.
                let drive = self.m2 * self.g; // down-pull from the hanging mass
                let moving = self.v.abs() > 1e-3;
                let fric_static_max = self.mu_s_eff() * self.m1 * self.g;

                if !moving && drive <= fric_static_max {
                    // Static friction holds everything: tension balances m₂'s weight.
                    Dyn { accel: 0.0, tension: drive, held: true }
                } else {
                    // Kinetic friction opposes the motion (m₁ slides toward pulley).
                    let dir = if moving { self.v.signum() } else { drive.signum() };
                    let fk = self.mu_k_eff() * self.m1 * self.g * dir;
                    let accel = (drive - fk) / total;
                    // Isolate the table mass: T − f = m₁a  ⇒  T = m₁a + f.
                    let tension = self.m1 * accel + fk;
                    Dyn { accel, tension, held: false }
                }
            }
        }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<AtwoodLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    if lab.running {
        let dt = (ctx.input(|i| i.stable_dt).min(0.05) * lab.speed) as f32;
        let d = lab.dynamics();
        lab.v += d.accel * dt;
        lab.p += lab.v * dt;
        // Stop at the travel limits (rope runs out / mass reaches floor/pulley).
        if lab.p >= lab.p_max { lab.p = lab.p_max; lab.v = 0.0; lab.running = false; }
        if lab.p <= -lab.p_max { lab.p = -lab.p_max; lab.v = 0.0; lab.running = false; }
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut AtwoodLab) {
    egui::SidePanel::left("atwood_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(
                egui::RichText::new("Atwood's Machine")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(249, 123, 79)),
            );
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Classic, "Classic");
                ui.selectable_value(&mut lab.mode, Mode::Modified, "Modified (table)");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Classic => {
                    ui.label(
                        egui::RichText::new("Two masses over a frictionless, massless pulley. \
                            Treat both as one system for a, then isolate one mass for T.")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 95, 150)),
                    );
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("a = (m₂ − m₁)g /(m₁ + m₂)");
                    ui.label("T = 2·m₁·m₂·g /(m₁ + m₂)");
                }
                Mode::Modified => {
                    ui.label(
                        egui::RichText::new("m₁ on a horizontal table, string over a pulley to a hanging m₂. \
                            One component is now horizontal. Add friction for the harder case.")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 95, 150)),
                    );
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("a = (m₂ − μₖm₁)g /(m₁ + m₂)");
                    ui.label("T = m₁·a + μₖ·m₁·g");
                    ui.label("static holds while  m₂g ≤ μₛ·m₁·g");
                }
            }
            ui.separator();

            ui.label(egui::RichText::new("Parameters").strong());
            let (l1, l2) = match lab.mode {
                Mode::Classic => ("left mass m₁ (kg)", "right mass m₂ (kg)"),
                Mode::Modified => ("table mass m₁ (kg)", "hanging mass m₂ (kg)"),
            };
            ui.add(egui::Slider::new(&mut lab.m1, 0.5..=20.0).text(l1));
            ui.add(egui::Slider::new(&mut lab.m2, 0.5..=20.0).text(l2));
            if lab.mode == Mode::Modified {
                ui.checkbox(&mut lab.frictionless, "Frictionless table");
                ui.add_enabled_ui(!lab.frictionless, |ui| {
                    ui.add(egui::Slider::new(&mut lab.mu_s, 0.0..=1.2).text("static μₛ"));
                    ui.add(egui::Slider::new(&mut lab.mu_k, 0.0..=1.0).text("kinetic μₖ"));
                });
                if lab.mu_k > lab.mu_s { lab.mu_k = lab.mu_s; }
            }
            ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
            ui.add(egui::Slider::new(&mut lab.speed, 0.1..=3.0).text("sim speed"));
            ui.separator();

            // ── Live readout ──
            let d = lab.dynamics();
            ui.label(egui::RichText::new("Live values").strong());
            let mut rows = vec![
                ("system mass", format!("{:.1} kg", lab.m1 + lab.m2)),
                ("acceleration a", format!("{:.2} m/s²", d.accel)),
                ("tension T", format!("{:.1} N", d.tension)),
                ("velocity", format!("{:.2} m/s", lab.v)),
            ];
            if lab.mode == Mode::Modified {
                rows.push((
                    "state",
                    if d.held { "held by static friction".into() } else { "moving".into() },
                ));
            } else {
                let heavier = if lab.m2 > lab.m1 { "m₂ descends" }
                    else if lab.m1 > lab.m2 { "m₁ descends" } else { "balanced" };
                rows.push(("motion", heavier.into()));
            }
            grid_kv(ui, "atwood_live", &rows);
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button(egui::RichText::new(if lab.running { "Pause" } else { "Release!" }).size(14.0)).clicked() {
                    lab.running = !lab.running;
                }
                if ui.button("Reset").clicked() {
                    lab.running = false;
                    lab.p = 0.0;
                    lab.v = 0.0;
                }
            });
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

const COL_1: egui::Color32 = egui::Color32::from_rgb(220, 90, 60);
const COL_2: egui::Color32 = egui::Color32::from_rgb(80, 150, 230);
const ROPE: egui::Color32 = egui::Color32::from_rgb(200, 196, 240);
const PULLEY: egui::Color32 = egui::Color32::from_rgb(150, 145, 185);

fn ppm() -> f32 { 34.0 } // pixels per metre

fn scene(ctx: &egui::Context, lab: &AtwoodLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let d = lab.dynamics();
        match lab.mode {
            Mode::Classic => draw_classic(&painter, rect, lab, &d),
            Mode::Modified => draw_modified(&painter, rect, lab, &d),
        }

        painter.text(
            rect.left_top() + egui::vec2(12.0, 10.0),
            egui::Align2::LEFT_TOP,
            format!("a = {:.2} m/s²   T = {:.1} N   v = {:.2} m/s", d.accel, d.tension, lab.v),
            egui::FontId::proportional(13.0),
            egui::Color32::from_rgb(170, 165, 210),
        );
    });
}

/// A block centred at `c`, sized from its mass, labelled.
fn block(painter: &egui::Painter, c: egui::Pos2, mass: f32, col: egui::Color32, label: &str) {
    let s = (26.0 + mass * 3.5).min(80.0);
    let r = egui::Rect::from_center_size(c, egui::vec2(s, s));
    painter.rect_filled(r, 4.0, col);
    painter.rect_stroke(r, 4.0, egui::Stroke::new(1.5, col.gamma_multiply(1.6)), egui::StrokeKind::Inside);
    painter.text(c, egui::Align2::CENTER_CENTER, label,
        egui::FontId::proportional(15.0), egui::Color32::from_rgb(20, 18, 30));
}

/// Tension arrow drawn from a block centre, scaled for visibility.
fn tension_arrow(painter: &egui::Painter, from: egui::Pos2, dir: egui::Vec2, t: f32) {
    let len = (t * 1.4).clamp(10.0, 150.0);
    painter.arrow(from, dir.normalized() * len, egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 230, 160)));
    painter.text(from + dir.normalized() * (len + 8.0), egui::Align2::CENTER_CENTER, "T",
        egui::FontId::proportional(13.0), egui::Color32::from_rgb(120, 230, 160));
}

fn draw_classic(painter: &egui::Painter, rect: egui::Rect, lab: &AtwoodLab, d: &Dyn) {
    let cx = rect.center().x;
    let top_y = rect.top() + 90.0;
    let rp = 26.0; // pulley radius
    let base_len = 150.0; // rest rope length below the pulley
    let p_px = lab.p * ppm();

    // Pulley.
    painter.circle_filled(egui::pos2(cx, top_y), rp, egui::Color32::from_rgb(40, 40, 64));
    painter.circle_stroke(egui::pos2(cx, top_y), rp, egui::Stroke::new(3.0, PULLEY));
    painter.circle_filled(egui::pos2(cx, top_y), 4.0, PULLEY);
    // Pulley support.
    painter.line_segment([egui::pos2(cx, top_y - rp), egui::pos2(cx, rect.top() + 20.0)],
        egui::Stroke::new(3.0, egui::Color32::from_rgb(80, 80, 110)));

    let lx = cx - rp; // left rope x
    let rx = cx + rp; // right rope x
    // m₁ rises by p, m₂ descends by p.
    let y1 = top_y + (base_len - p_px).clamp(40.0, rect.height());
    let y2 = top_y + (base_len + p_px).clamp(40.0, rect.height());

    // Ropes.
    painter.line_segment([egui::pos2(lx, top_y), egui::pos2(lx, y1)], egui::Stroke::new(2.0, ROPE));
    painter.line_segment([egui::pos2(rx, top_y), egui::pos2(rx, y2)], egui::Stroke::new(2.0, ROPE));

    let c1 = egui::pos2(lx, y1 + 20.0);
    let c2 = egui::pos2(rx, y2 + 20.0);
    block(painter, c1, lab.m1, COL_1, "m₁");
    block(painter, c2, lab.m2, COL_2, "m₂");

    // Tension pulls each block up toward the pulley.
    tension_arrow(painter, c1, egui::vec2(0.0, -1.0), d.tension);
    tension_arrow(painter, c2, egui::vec2(0.0, -1.0), d.tension);
}

fn draw_modified(painter: &egui::Painter, rect: egui::Rect, lab: &AtwoodLab, d: &Dyn) {
    let table_y = rect.top() + 150.0;
    let pulley_x = rect.center().x + 60.0;
    let rp = 20.0;
    let p_px = lab.p * ppm();

    // Table top + leg.
    let table_left = rect.left() + 70.0;
    painter.line_segment([egui::pos2(table_left, table_y), egui::pos2(pulley_x, table_y)],
        egui::Stroke::new(3.0, egui::Color32::from_rgb(90, 90, 130)));
    painter.line_segment([egui::pos2(table_left + 30.0, table_y), egui::pos2(table_left + 30.0, table_y + 110.0)],
        egui::Stroke::new(3.0, egui::Color32::from_rgb(70, 70, 100)));

    // Floor ticks under the table block so its slide reads.
    let base_x = table_left + 70.0;
    let x1 = base_x + p_px; // table block slides toward the pulley (right)
    {
        let mut wx = -3.0_f32;
        while wx <= 6.0 {
            let sx = base_x + wx * ppm();
            if sx > table_left && sx < pulley_x {
                painter.line_segment([egui::pos2(sx, table_y), egui::pos2(sx, table_y - 6.0)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 90)));
            }
            wx += 1.0;
        }
    }

    // Pulley at the table's right edge.
    painter.circle_filled(egui::pos2(pulley_x, table_y), rp, egui::Color32::from_rgb(40, 40, 64));
    painter.circle_stroke(egui::pos2(pulley_x, table_y), rp, egui::Stroke::new(3.0, PULLEY));
    painter.circle_filled(egui::pos2(pulley_x, table_y), 3.0, PULLEY);

    // Table block m₁, sitting on the surface.
    let s1 = (26.0 + lab.m1 * 3.5).min(80.0);
    let c1 = egui::pos2(x1.min(pulley_x - rp - s1 * 0.5), table_y - s1 * 0.5);
    block(painter, c1, lab.m1, COL_1, "m₁");

    // Rope: from m₁ horizontally to the pulley, then down to m₂.
    painter.line_segment([egui::pos2(c1.x + s1 * 0.5, table_y - s1 * 0.5),
        egui::pos2(pulley_x, table_y - s1 * 0.5)], egui::Stroke::new(2.0, ROPE));
    painter.line_segment([egui::pos2(pulley_x + rp, table_y), egui::pos2(pulley_x + rp, table_y + 90.0 + p_px)],
        egui::Stroke::new(2.0, ROPE));

    // Hanging block m₂.
    let s2 = (26.0 + lab.m2 * 3.5).min(80.0);
    let c2 = egui::pos2(pulley_x + rp, table_y + 90.0 + p_px + s2 * 0.5);
    block(painter, c2, lab.m2, COL_2, "m₂");

    // Tension arrows: on m₁ toward the pulley (right), on m₂ upward.
    tension_arrow(painter, c1, egui::vec2(1.0, 0.0), d.tension);
    tension_arrow(painter, c2, egui::vec2(0.0, -1.0), d.tension);
    // Weight arrow on m₂.
    let wlen = (lab.m2 * lab.g * 1.4).clamp(10.0, 150.0);
    painter.arrow(c2, egui::vec2(0.0, wlen), egui::Stroke::new(2.5, egui::Color32::from_rgb(120, 170, 255)));
    painter.text(c2 + egui::vec2(0.0, wlen + 8.0), egui::Align2::CENTER_CENTER, "m₂g",
        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 170, 255));
}
