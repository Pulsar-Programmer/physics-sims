//! Capacitor Networks & Dielectrics (E&M Unit 4 problems 23, 24 & 25).
//!
//!  • Series / parallel : combine a list of capacitors. Parallel adds (C = ΣCi,
//!    same V, charge splits); series adds reciprocals (1/C = Σ1/Ci, same Q,
//!    voltage splits). Shows the equivalent C and the stored energy.
//!  • Dielectric : slide a dielectric κ into a capacitor and compare the
//!    "connected to battery" (V fixed) vs "isolated" (Q fixed) cases — the two
//!    give opposite behaviour for Q, V, E and U.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct CapNetworkPlugin;

impl Plugin for CapNetworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CapNetwork>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimCapNetwork)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode { Network, Dielectric }

#[derive(Resource)]
pub struct CapNetwork {
    mode: Mode,
    series: bool,
    caps: Vec<f64>, // µF
    voltage: f64,   // V

    // Dielectric.
    c0: f64,       // base capacitance (µF)
    kappa: f64,
    connected: bool, // true: stays on the battery (V fixed); false: isolated (Q fixed)
}

impl Default for CapNetwork {
    fn default() -> Self {
        Self {
            mode: Mode::Network,
            series: false,
            caps: vec![2.0, 3.0, 6.0],
            voltage: 12.0,
            c0: 4.0,
            kappa: 2.5,
            connected: true,
        }
    }
}

impl CapNetwork {
    fn c_eq(&self) -> f64 {
        if self.caps.is_empty() { return 0.0; }
        if self.series {
            1.0 / self.caps.iter().map(|c| 1.0 / c).sum::<f64>()
        } else {
            self.caps.iter().sum()
        }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<CapNetwork>,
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

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut CapNetwork) {
    egui::SidePanel::left("cap_net_left")
        .resizable(true)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Networks & Dielectrics").size(18.0)
                .color(egui::Color32::from_rgb(120, 200, 230)));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Network, "Series / parallel");
                ui.selectable_value(&mut lab.mode, Mode::Dielectric, "Dielectric");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Network => network_panel(ui, lab),
                Mode::Dielectric => dielectric_panel(ui, lab),
            }
        });
}

fn network_panel(ui: &mut egui::Ui, lab: &mut CapNetwork) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut lab.series, false, "Parallel");
        ui.selectable_value(&mut lab.series, true, "Series");
    });
    ui.label(egui::RichText::new(if lab.series { "1/C = Σ1/Ci   (same Q, V splits)" }
        else { "C = ΣCi   (same V, Q splits)" }).italics().color(egui::Color32::from_rgb(130, 120, 200)));
    ui.separator();

    let mut del = None;
    for (i, c) in lab.caps.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("C{}", i + 1));
            ui.add(egui::Slider::new(c, 0.1..=20.0).suffix(" µF"));
            if ui.small_button("x").clicked() { del = Some(i); }
        });
    }
    if let Some(i) = del { if lab.caps.len() > 1 { lab.caps.remove(i); } }
    if ui.button("+ Add capacitor").clicked() { lab.caps.push(2.0); }
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.voltage, 0.0..=120.0).text("battery V (V)"));
    ui.separator();

    let ceq = lab.c_eq();
    let q = ceq * 1e-6 * lab.voltage;
    let u = 0.5 * ceq * 1e-6 * lab.voltage * lab.voltage;
    grid_kv(ui, "net_live", &[
        ("equivalent C", format!("{:.3} µF", ceq)),
        ("total charge Q", fmt_si(q, "C")),
        ("energy U = ½CV²", fmt_si(u, "J")),
    ]);

    // Per-capacitor breakdown.
    ui.add_space(4.0);
    ui.label(egui::RichText::new("Per capacitor").strong());
    egui::Grid::new("per_cap").num_columns(3).striped(true).show(ui, |ui| {
        ui.label("Ci"); ui.label("V"); ui.label("Q"); ui.end_row();
        for (i, c) in lab.caps.iter().enumerate() {
            let (vi, qi) = if lab.series {
                let qi = q; (qi / (c * 1e-6), qi) // same charge
            } else {
                (lab.voltage, c * 1e-6 * lab.voltage) // same voltage
            };
            ui.label(format!("C{} ({:.1})", i + 1, c));
            ui.label(format!("{vi:.2} V"));
            ui.label(fmt_si(qi, "C"));
            ui.end_row();
        }
    });
}

fn dielectric_panel(ui: &mut egui::Ui, lab: &mut CapNetwork) {
    ui.label(egui::RichText::new("Insert κ ⇒ C → κC. What changes depends on whether the battery is \
        still connected (V fixed) or removed first (Q fixed).")
        .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
    ui.separator();
    ui.add(egui::Slider::new(&mut lab.c0, 0.5..=20.0).text("base C₀ (µF)"));
    ui.add(egui::Slider::new(&mut lab.voltage, 1.0..=120.0).text("battery V₀ (V)"));
    ui.add(egui::Slider::new(&mut lab.kappa, 1.0..=10.0).text("dielectric κ"));
    ui.horizontal(|ui| {
        ui.selectable_value(&mut lab.connected, true, "Connected (V fixed)");
        ui.selectable_value(&mut lab.connected, false, "Isolated (Q fixed)");
    });
    ui.separator();

    // Baseline (before dielectric).
    let c0 = lab.c0 * 1e-6;
    let v0 = lab.voltage;
    let q0 = c0 * v0;
    let u0 = 0.5 * c0 * v0 * v0;
    let c1 = c0 * lab.kappa;

    let (v1, q1) = if lab.connected { (v0, c1 * v0) } else { (q0 / c1, q0) };
    let u1 = 0.5 * c1 * v1 * v1;
    let e_ratio = v1 / v0; // E ∝ V for fixed gap

    ui.label(egui::RichText::new("Before → After").strong());
    egui::Grid::new("diel_live").num_columns(3).striped(true).show(ui, |ui| {
        ui.label(""); ui.label("before"); ui.label("after"); ui.end_row();
        ui.label("C"); ui.label(fmt_si(c0, "F")); ui.label(fmt_si(c1, "F")); ui.end_row();
        ui.label("V"); ui.label(format!("{v0:.2} V")); ui.label(format!("{v1:.2} V")); ui.end_row();
        ui.label("Q"); ui.label(fmt_si(q0, "C")); ui.label(fmt_si(q1, "C")); ui.end_row();
        ui.label("E (∝V)"); ui.label("E₀"); ui.label(format!("{e_ratio:.2}·E₀")); ui.end_row();
        ui.label("U"); ui.label(fmt_si(u0, "J")); ui.label(fmt_si(u1, "J")); ui.end_row();
    });
    ui.label(egui::RichText::new(if lab.connected {
        "Connected: V fixed ⇒ Q↑, E unchanged, U↑ (battery does work)." }
        else { "Isolated: Q fixed ⇒ V↓, E↓, U↓ (dielectric is pulled in)." })
        .size(11.0).color(egui::Color32::from_rgb(120, 160, 200)));
}

fn fmt_si(x: f64, unit: &str) -> String {
    let a = x.abs();
    let (v, s) = if a >= 1.0 { (x, "") }
        else if a >= 1e-3 { (x * 1e3, "m") }
        else if a >= 1e-6 { (x * 1e6, "µ") }
        else if a >= 1e-9 { (x * 1e9, "n") }
        else { (x * 1e12, "p") };
    format!("{v:.3} {s}{unit}")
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

fn scene(ctx: &egui::Context, lab: &CapNetwork) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));
        let stroke = egui::Stroke::new(2.0, egui::Color32::from_rgb(150, 200, 230));

        match lab.mode {
            Mode::Network => {
                let n = lab.caps.len().max(1);
                let cy = rect.center().y;
                if lab.series {
                    // Caps in a row along one wire.
                    let x0 = rect.left() + 80.0;
                    let x1 = rect.right() - 80.0;
                    let step = (x1 - x0) / n as f32;
                    painter.line_segment([egui::pos2(x0 - 40.0, cy), egui::pos2(x0, cy)], stroke);
                    for i in 0..n {
                        let cx = x0 + step * (i as f32 + 0.5);
                        draw_cap_symbol(&painter, egui::pos2(cx, cy), false);
                        if i + 1 < n {
                            painter.line_segment([egui::pos2(cx + 12.0, cy), egui::pos2(x0 + step * (i as f32 + 1.5) - 12.0, cy)], stroke);
                        }
                    }
                    painter.line_segment([egui::pos2(x1, cy), egui::pos2(x1 + 40.0, cy)], stroke);
                } else {
                    // Caps stacked between two vertical rails.
                    let lxr = rect.left() + 120.0;
                    let rxr = rect.right() - 120.0;
                    let y0 = rect.top() + 60.0;
                    let y1 = rect.bottom() - 60.0;
                    painter.line_segment([egui::pos2(lxr, y0), egui::pos2(lxr, y1)], stroke);
                    painter.line_segment([egui::pos2(rxr, y0), egui::pos2(rxr, y1)], stroke);
                    for i in 0..n {
                        let y = y0 + (y1 - y0) * (i as f32 + 0.5) / n as f32;
                        painter.line_segment([egui::pos2(lxr, y), egui::pos2(rect.center().x - 12.0, y)], stroke);
                        draw_cap_symbol(&painter, egui::pos2(rect.center().x, y), true);
                        painter.line_segment([egui::pos2(rect.center().x + 12.0, y), egui::pos2(rxr, y)], stroke);
                    }
                }
                painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
                    format!("{}:  C_eq = {:.3} µF", if lab.series { "series" } else { "parallel" }, lab.c_eq()),
                    egui::FontId::proportional(14.0), egui::Color32::from_rgb(170, 165, 210));
            }
            Mode::Dielectric => {
                let c = rect.center();
                let h = 160.0;
                let gap = 90.0;
                let lx = c.x - gap * 0.5;
                let rx = c.x + gap * 0.5;
                painter.line_segment([egui::pos2(lx, c.y - h * 0.5), egui::pos2(lx, c.y + h * 0.5)],
                    egui::Stroke::new(5.0, egui::Color32::from_rgb(255, 120, 120)));
                painter.line_segment([egui::pos2(rx, c.y - h * 0.5), egui::pos2(rx, c.y + h * 0.5)],
                    egui::Stroke::new(5.0, egui::Color32::from_rgb(120, 170, 255)));
                // Dielectric slab filling a κ-dependent fraction of the gap.
                let frac = ((lab.kappa - 1.0) / 9.0).clamp(0.05, 1.0) as f32;
                let slab_w = (gap - 16.0) * frac;
                painter.rect_filled(egui::Rect::from_center_size(c, egui::vec2(slab_w, h * 0.9)), 2.0,
                    egui::Color32::from_rgb(90, 110, 70).gamma_multiply(0.8));
                painter.text(c, egui::Align2::CENTER_CENTER, format!("κ={:.1}", lab.kappa),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(220, 230, 180));
                // Battery / open-switch indicator.
                let label = if lab.connected { "battery connected (V fixed)" } else { "isolated (Q fixed)" };
                painter.text(egui::pos2(c.x, c.y + h * 0.5 + 24.0), egui::Align2::CENTER_TOP, label,
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
            }
        }
    });
}

/// A capacitor schematic symbol (two short parallel plates) at `c`.
/// `vertical` draws the plates horizontally (for a vertical wire) and vice-versa.
fn draw_cap_symbol(painter: &egui::Painter, c: egui::Pos2, vertical: bool) {
    let col = egui::Stroke::new(3.0, egui::Color32::from_rgb(255, 204, 77));
    if vertical {
        painter.line_segment([c + egui::vec2(-14.0, -4.0), c + egui::vec2(14.0, -4.0)], col);
        painter.line_segment([c + egui::vec2(-14.0, 4.0), c + egui::vec2(14.0, 4.0)], col);
    } else {
        painter.line_segment([c + egui::vec2(-4.0, -14.0), c + egui::vec2(-4.0, 14.0)], col);
        painter.line_segment([c + egui::vec2(4.0, -14.0), c + egui::vec2(4.0, 14.0)], col);
    }
}
