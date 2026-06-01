//! Moment of Inertia & Center of Mass — the calculus-of-rotation toolkit
//! (Rotation problems 26, 32 & 33).
//!
//!  • Center of Mass : a set of point masses; x_cm = Σmi·xi / Σmi (and likewise
//!    for y). Add / drag masses and watch the CM marker move.
//!  • I via integration : pick a rod / ring / disk / sphere and see the ∫r²dm
//!    setup and the resulting closed form evaluated for your M, L/R.
//!  • Parallel axis : I = I_cm + Md² — shift any shape's axis off its centre.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct InertiaCmPlugin;

impl Plugin for InertiaCmPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InertiaCm>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimInertia)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Com, Integ, ParallelAxis }

#[derive(Clone)]
struct PointMass { m: f32, x: f32, y: f32 }

/// An integrable rigid body: its I_cm coefficient and the ∫r²dm setup text.
#[derive(Clone, Copy)]
struct Body {
    name: &'static str,
    // I about the labelled axis = coeff · M · dim²  (dim is L or R).
    coeff: f32,
    uses_radius: bool, // true: dimension is a radius R; false: a length L
    setup: &'static str,
    formula: &'static str,
}

const BODIES: [Body; 6] = [
    Body { name: "rod about end",     coeff: 1.0 / 3.0,  uses_radius: false,
           setup: "λ=M/L,  dm=λdx,  I=∫₀ᴸ x²λdx", formula: "⅓ M L²" },
    Body { name: "rod about center",  coeff: 1.0 / 12.0, uses_radius: false,
           setup: "I=∫₋ᴸ／₂^{L/2} x²λdx",          formula: "1/12 M L²" },
    Body { name: "ring about axis",   coeff: 1.0,        uses_radius: true,
           setup: "all mass at r=R,  I=∫R²dm",     formula: "M R²" },
    Body { name: "disk about axis",   coeff: 0.5,        uses_radius: true,
           setup: "σ=M/πR²,  dm=σ2πr dr,  I=∫₀ᴿ r²dm", formula: "½ M R²" },
    Body { name: "solid sphere",      coeff: 0.4,        uses_radius: true,
           setup: "shells dm,  I=∫r²dm",            formula: "⅖ M R²" },
    Body { name: "hollow sphere",     coeff: 2.0 / 3.0,  uses_radius: true,
           setup: "thin shell,  I=∫r²dm",           formula: "⅔ M R²" },
];

#[derive(Resource)]
pub struct InertiaCm {
    mode: Mode,
    // CoM.
    masses: Vec<PointMass>,
    // Integration / parallel axis.
    body_idx: usize,
    mass: f32,
    dim: f32, // L or R
    d_axis: f32, // parallel-axis offset
    // View.
    scale: f32,
}

impl Default for InertiaCm {
    fn default() -> Self {
        Self {
            mode: Mode::Com,
            masses: vec![
                PointMass { m: 2.0, x: -3.0, y: 1.0 },
                PointMass { m: 3.0, x: 2.0, y: 2.0 },
                PointMass { m: 1.0, x: 1.0, y: -3.0 },
            ],
            body_idx: 0,
            mass: 2.0,
            dim: 1.5,
            d_axis: 1.0,
            scale: 36.0,
        }
    }
}

impl InertiaCm {
    fn com(&self) -> Option<(f32, f32, f32)> {
        let total: f32 = self.masses.iter().map(|p| p.m).sum();
        if total <= 0.0 { return None; }
        let x = self.masses.iter().map(|p| p.m * p.x).sum::<f32>() / total;
        let y = self.masses.iter().map(|p| p.m * p.y).sum::<f32>() / total;
        Some((x, y, total))
    }
    fn i_cm(&self) -> f32 {
        let b = BODIES[self.body_idx];
        b.coeff * self.mass * self.dim * self.dim
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<InertiaCm>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut InertiaCm) {
    egui::SidePanel::left("inertia_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Inertia & Center of Mass").size(17.0)
                .color(egui::Color32::from_rgb(171, 89, 236)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Com, "Center of mass");
                ui.selectable_value(&mut lab.mode, Mode::Integ, "I = ∫r²dm");
                ui.selectable_value(&mut lab.mode, Mode::ParallelAxis, "Parallel axis");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Com => com_panel(ui, lab),
                Mode::Integ => integ_panel(ui, lab),
                Mode::ParallelAxis => parallel_panel(ui, lab),
            }
        });
}

fn com_panel(ui: &mut egui::Ui, lab: &mut InertiaCm) {
    ui.label(egui::RichText::new("x_cm = Σmi·xi / Σmi   (and likewise y).")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
        let mut del = None;
        for (i, p) in lab.masses.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("#{}", i + 1));
                    ui.add(egui::DragValue::new(&mut p.m).speed(0.1).range(0.1..=50.0).prefix("m="));
                    ui.add(egui::DragValue::new(&mut p.x).speed(0.1).prefix("x="));
                    ui.add(egui::DragValue::new(&mut p.y).speed(0.1).prefix("y="));
                    if ui.small_button("x").clicked() { del = Some(i); }
                });
            });
        }
        if let Some(i) = del { lab.masses.remove(i); }
    });
    if ui.button("+ Add mass").clicked() {
        lab.masses.push(PointMass { m: 1.0, x: 0.0, y: 0.0 });
    }
    ui.separator();
    if let Some((x, y, total)) = lab.com() {
        grid_kv(ui, "com_live", &[
            ("total mass", format!("{:.2} kg", total)),
            ("x_cm", format!("{:.3} m", x)),
            ("y_cm", format!("{:.3} m", y)),
        ]);
    }
}

fn integ_panel(ui: &mut egui::Ui, lab: &mut InertiaCm) {
    ui.label(egui::RichText::new("Set up a dm element, then I = ∫r²dm collapses to c·M·dim².")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    for (i, b) in BODIES.iter().enumerate() {
        ui.selectable_value(&mut lab.body_idx, i, b.name);
    }
    let b = BODIES[lab.body_idx];
    ui.add(egui::Slider::new(&mut lab.mass, 0.1..=20.0).text("mass M (kg)"));
    ui.add(egui::Slider::new(&mut lab.dim, 0.2..=4.0).text(if b.uses_radius { "radius R (m)" } else { "length L (m)" }));
    ui.separator();
    ui.label(egui::RichText::new("Integral setup").italics().color(egui::Color32::from_rgb(130, 120, 200)));
    ui.label(egui::RichText::new(b.setup).size(12.0).color(egui::Color32::from_rgb(190, 186, 230)));
    ui.add_space(4.0);
    grid_kv(ui, "integ_live", &[
        ("closed form", b.formula.to_string()),
        ("coefficient c", format!("{:.4}", b.coeff)),
        ("I about axis", format!("{:.4} kg·m²", lab.i_cm())),
    ]);
}

fn parallel_panel(ui: &mut egui::Ui, lab: &mut InertiaCm) {
    ui.label(egui::RichText::new("Shift the axis a distance d off the centre of mass: I = I_cm + Md².")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    for (i, b) in BODIES.iter().enumerate() {
        ui.selectable_value(&mut lab.body_idx, i, b.name);
    }
    let b = BODIES[lab.body_idx];
    ui.add(egui::Slider::new(&mut lab.mass, 0.1..=20.0).text("mass M (kg)"));
    ui.add(egui::Slider::new(&mut lab.dim, 0.2..=4.0).text(if b.uses_radius { "radius R (m)" } else { "length L (m)" }));
    ui.add(egui::Slider::new(&mut lab.d_axis, 0.0..=4.0).text("axis offset d (m)"));
    ui.separator();
    let i_cm = lab.i_cm();
    let shift = lab.mass * lab.d_axis * lab.d_axis;
    grid_kv(ui, "pa_live", &[
        ("I_cm", format!("{} = {:.4} kg·m²", b.formula, i_cm)),
        ("Md²", format!("{:.4} kg·m²", shift)),
        ("I = I_cm + Md²", format!("{:.4} kg·m²", i_cm + shift)),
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

fn scene(ctx: &egui::Context, lab: &InertiaCm) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let o = rect.center();
        let s = lab.scale;
        let w2s = |x: f32, y: f32| egui::pos2(o.x + x * s, o.y - y * s);

        // Axes.
        painter.line_segment([egui::pos2(rect.left(), o.y), egui::pos2(rect.right(), o.y)],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 90)));
        painter.line_segment([egui::pos2(o.x, rect.top()), egui::pos2(o.x, rect.bottom())],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 90)));

        match lab.mode {
            Mode::Com => {
                for (i, p) in lab.masses.iter().enumerate() {
                    let c = w2s(p.x, p.y);
                    let r = (4.0 + p.m * 2.0).min(26.0);
                    painter.circle_filled(c, r, egui::Color32::from_rgb(80, 150, 230));
                    painter.circle_stroke(c, r, egui::Stroke::new(1.0, egui::Color32::from_rgb(150, 200, 255)));
                    painter.text(c, egui::Align2::CENTER_CENTER, format!("{}", i + 1),
                        egui::FontId::proportional(11.0), egui::Color32::from_rgb(20, 18, 30));
                }
                if let Some((x, y, _)) = lab.com() {
                    let c = w2s(x, y);
                    painter.circle_stroke(c, 10.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 80, 80)));
                    painter.line_segment([c - egui::vec2(13.0, 0.0), c + egui::vec2(13.0, 0.0)],
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 80, 80)));
                    painter.line_segment([c - egui::vec2(0.0, 13.0), c + egui::vec2(0.0, 13.0)],
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 80, 80)));
                    painter.text(c + egui::vec2(14.0, -14.0), egui::Align2::LEFT_BOTTOM, "CM",
                        egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 120, 120));
                }
            }
            Mode::Integ | Mode::ParallelAxis => {
                let b = BODIES[lab.body_idx];
                let col = egui::Color32::from_rgb(171, 89, 236);
                if b.uses_radius {
                    let rr = lab.dim * s;
                    painter.circle_filled(o, rr, col.gamma_multiply(0.25));
                    painter.circle_stroke(o, rr, egui::Stroke::new(2.0, col));
                    if b.name.starts_with("ring") {
                        painter.circle_filled(o, rr, egui::Color32::from_rgb(10, 10, 16));
                        painter.circle_stroke(o, rr, egui::Stroke::new(4.0, col));
                    }
                } else {
                    let half = lab.dim * s * 0.5;
                    // rod about end: draw from the axis (origin) rightward.
                    if b.name.contains("end") {
                        painter.line_segment([o, egui::pos2(o.x + lab.dim * s, o.y)], egui::Stroke::new(6.0, col));
                    } else {
                        painter.line_segment([egui::pos2(o.x - half, o.y), egui::pos2(o.x + half, o.y)],
                            egui::Stroke::new(6.0, col));
                    }
                }
                // Rotation axis marker at the origin.
                painter.circle_filled(o, 4.0, egui::Color32::from_rgb(255, 204, 77));

                if lab.mode == Mode::ParallelAxis {
                    // Show the CM and the shifted axis a distance d to the right.
                    let axis = egui::pos2(o.x + lab.d_axis * s, o.y);
                    painter.line_segment([egui::pos2(axis.x, rect.top()), egui::pos2(axis.x, rect.bottom())],
                        egui::Stroke::new(1.5, egui::Color32::from_rgb(120, 230, 160)));
                    painter.text(axis + egui::vec2(4.0, -4.0), egui::Align2::LEFT_BOTTOM, "new axis",
                        egui::FontId::proportional(12.0), egui::Color32::from_rgb(120, 230, 160));
                    painter.text(o + egui::vec2(0.0, 16.0), egui::Align2::CENTER_TOP, "CM axis",
                        egui::FontId::proportional(12.0), egui::Color32::from_rgb(255, 204, 77));
                }
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("{}:  I = {}  = {:.4} kg·m²", b.name, b.formula, lab.i_cm()),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
        }
    });
}
