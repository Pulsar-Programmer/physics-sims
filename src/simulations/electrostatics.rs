//! Electrostatics Lab — a Desmos-style plane of point charges. Spawn + (red) and
//! − (blue) charges, edit their positions/magnitudes, and see the Coulomb force on
//! each. The Tools bar adds an E-field vector grid, field lines, a potential
//! heatmap, and a "play" that lets the charges move under their mutual forces (so
//! the field visibly evolves). Pure egui via the shared `plot2d` plane.
//!
//! Units are an arbitrary teaching scale; `k` is tunable. Softening avoids the
//! 1/r² singularity at coincident points.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::plot2d::{self, Plot};
use crate::state::AppState;

pub struct ElectrostaticsLabPlugin;

impl Plugin for ElectrostaticsLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ChargeLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimElectrostatics)),
        );
    }
}

const EPS: f32 = 0.35; // softening length (world units)
const POS_COL: egui::Color32 = egui::Color32::from_rgb(255, 86, 86);
const NEG_COL: egui::Color32 = egui::Color32::from_rgb(86, 142, 255);

struct Charge {
    start: egui::Vec2,
    pos: egui::Vec2,
    vel: egui::Vec2,
    q: f32,
}

impl Charge {
    fn new(x: f32, y: f32, q: f32) -> Self {
        let p = egui::vec2(x, y);
        Self { start: p, pos: p, vel: egui::Vec2::ZERO, q }
    }
    fn color(&self) -> egui::Color32 {
        if self.q > 0.0 {
            POS_COL
        } else if self.q < 0.0 {
            NEG_COL
        } else {
            egui::Color32::GRAY
        }
    }
    fn radius_px(&self) -> f32 {
        (6.0 + 4.0 * self.q.abs().sqrt()).clamp(6.0, 22.0)
    }
}

#[derive(Resource)]
pub struct ChargeLab {
    center: egui::Vec2,
    scale: f32,
    charges: Vec<Charge>,
    k: f32,
    playing: bool,
    speed: f32,
    show_tools: bool,
    show_force: bool,
    show_field: bool,
    show_lines: bool,
    show_potential: bool,
    dragging: Option<usize>,
}

impl Default for ChargeLab {
    fn default() -> Self {
        Self {
            center: egui::vec2(0.0, 0.0),
            scale: 26.0,
            // A dipole to start: +q and −q.
            charges: vec![Charge::new(-4.0, 0.0, 1.0), Charge::new(4.0, 0.0, -1.0)],
            k: 10.0,
            playing: false,
            speed: 1.0,
            show_tools: false,
            show_force: true,
            show_field: false,
            show_lines: false,
            show_potential: false,
            dragging: None,
        }
    }
}

// ─── Physics ────────────────────────────────────────────────────────────────

impl ChargeLab {
    /// Electric field at world point `p`, optionally excluding charge `skip`.
    fn field_at(&self, p: egui::Vec2, skip: Option<usize>) -> egui::Vec2 {
        let mut e = egui::Vec2::ZERO;
        for (i, c) in self.charges.iter().enumerate() {
            if Some(i) == skip {
                continue;
            }
            let d = p - c.pos;
            let r2 = d.length_sq() + EPS * EPS;
            e += self.k * c.q * d / (r2 * r2.sqrt());
        }
        e
    }

    fn potential_at(&self, p: egui::Vec2) -> f32 {
        let mut v = 0.0;
        for c in &self.charges {
            let r = (p - c.pos).length_sq().max(0.0).sqrt().hypot(EPS);
            v += self.k * c.q / r;
        }
        v
    }

    fn net_force(&self, i: usize) -> egui::Vec2 {
        self.charges[i].q * self.field_at(self.charges[i].pos, Some(i))
    }

    fn step(&mut self, dt: f32) {
        let forces: Vec<egui::Vec2> = (0..self.charges.len()).map(|i| self.net_force(i)).collect();
        for (c, f) in self.charges.iter_mut().zip(forces) {
            c.vel += f * dt; // m = 1
            let speed = c.vel.length();
            if speed > 60.0 {
                c.vel *= 60.0 / speed;
            }
            c.pos += c.vel * dt;
        }
    }

    fn reset(&mut self) {
        for c in &mut self.charges {
            c.pos = c.start;
            c.vel = egui::Vec2::ZERO;
        }
    }
}

fn unit(v: egui::Vec2) -> egui::Vec2 {
    let l = v.length();
    if l > 1e-9 {
        v / l
    } else {
        egui::Vec2::ZERO
    }
}

// ─── UI system ──────────────────────────────────────────────────────────────

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<ChargeLab>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    ctx.set_style(style);

    if lab.playing {
        let dt = (ctx.input(|i| i.stable_dt).min(0.05)) * lab.speed;
        lab.step(dt);
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    tools_bar(ctx, &mut lab);
    plane(ctx, &mut lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut ChargeLab) {
    egui::SidePanel::left("charge_lab_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(
                egui::RichText::new("Electrostatics Lab")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(200, 190, 255)),
            );
            ui.label(
                egui::RichText::new("Spawn charges, drag to move, watch the forces & field.")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(100, 95, 150)),
            );
            ui.separator();

            // Spawn + dynamics
            ui.horizontal(|ui| {
                if ui.button("+ Positive").clicked() {
                    let c = lab.center;
                    lab.charges.push(Charge::new(c.x, c.y, 1.0));
                }
                if ui.button("- Negative").clicked() {
                    let c = lab.center;
                    lab.charges.push(Charge::new(c.x, c.y, -1.0));
                }
            });
            ui.horizontal(|ui| {
                let label = if lab.playing { "Pause" } else { "Play" };
                if ui.button(label).clicked() {
                    lab.playing = !lab.playing;
                }
                if ui.button("Reset").clicked() {
                    lab.reset();
                }
                ui.label("speed");
                ui.add(egui::DragValue::new(&mut lab.speed).speed(0.05).range(0.05..=5.0));
            });
            ui.separator();

            // Charge list
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut to_delete: Option<usize> = None;
                let playing = lab.playing;
                for (i, c) in lab.charges.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            let (r, g, b, _) = c.color().to_tuple();
                            ui.colored_label(egui::Color32::from_rgb(r, g, b), if c.q >= 0.0 { "(+)" } else { "(-)" });
                            ui.label(format!("q{}", i + 1));
                            ui.label("q=");
                            if ui.add(egui::DragValue::new(&mut c.q).speed(0.1)).changed() && !playing {
                                c.vel = egui::Vec2::ZERO;
                            }
                            if ui.small_button("Remove").clicked() {
                                to_delete = Some(i);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("x");
                            let cx = ui.add(egui::DragValue::new(&mut c.start.x).speed(0.1));
                            ui.label("y");
                            let cy = ui.add(egui::DragValue::new(&mut c.start.y).speed(0.1));
                            if cx.changed() || cy.changed() {
                                c.pos = c.start;
                                c.vel = egui::Vec2::ZERO;
                            }
                        });
                        ui.separator();
                    });
                }
                if let Some(i) = to_delete {
                    lab.charges.remove(i);
                    lab.dragging = None;
                }
            });

            // Live values
            ui.separator();
            ui.label(egui::RichText::new("Live values").strong());
            let e0 = lab.field_at(egui::Vec2::ZERO, None);
            let v0 = lab.potential_at(egui::Vec2::ZERO);
            ui.label(
                egui::RichText::new(format!(
                    "At origin:  |E| = {:.3}   E = ({:.3}, {:.3})   V = {:.3}",
                    e0.length(),
                    e0.x,
                    e0.y,
                    v0
                ))
                .size(11.0)
                .color(egui::Color32::from_rgb(170, 200, 255)),
            );
            for i in 0..lab.charges.len() {
                let f = lab.net_force(i);
                ui.label(
                    egui::RichText::new(format!(
                        "q{}:  |F| = {:.3}   F = ({:.3}, {:.3})",
                        i + 1,
                        f.length(),
                        f.x,
                        f.y
                    ))
                    .size(11.0)
                    .color(lab.charges[i].color()),
                );
            }
        });
}

fn tools_bar(ctx: &egui::Context, lab: &mut ChargeLab) {
    egui::TopBottomPanel::top("charge_lab_tools").show(ctx, |ui| {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let label = if lab.show_tools { "v  Tools (hide)" } else { ">  Tools" };
            if ui.button(label).clicked() {
                lab.show_tools = !lab.show_tools;
            }
            ui.label(
                egui::RichText::new("fields, potential, dynamics")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(90, 85, 130)),
            );
        });
        if lab.show_tools {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut lab.show_force, "Force arrows");
                ui.checkbox(&mut lab.show_field, "E vector field");
                ui.checkbox(&mut lab.show_lines, "Field lines");
                ui.checkbox(&mut lab.show_potential, "Potential (V)");
                ui.separator();
                ui.label("k");
                ui.add(egui::DragValue::new(&mut lab.k).speed(0.2).range(0.1..=80.0));
            });
            ui.add_space(2.0);
        }
    });
}

fn plane(ctx: &egui::Context, lab: &mut ChargeLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
        let rect = resp.rect;
        let plot0 = Plot { center: lab.center, scale: lab.scale, center_px: rect.center() };

        // Charge dragging vs panning.
        if resp.drag_started() {
            if let Some(pp) = resp.interact_pointer_pos() {
                lab.dragging = grab_charge(lab, &plot0, pp);
            }
        }
        if let Some(i) = lab.dragging {
            if let Some(pp) = resp.interact_pointer_pos() {
                let w = plot0.s2w(pp);
                if let Some(c) = lab.charges.get_mut(i) {
                    c.pos = w;
                    if !lab.playing {
                        c.start = w;
                        c.vel = egui::Vec2::ZERO;
                    }
                }
            }
        } else {
            plot2d::handle_pan_zoom(ctx, &resp, rect, &mut lab.center, &mut lab.scale);
        }
        if resp.drag_stopped() {
            lab.dragging = None;
        }

        let plot = Plot { center: lab.center, scale: lab.scale, center_px: rect.center() };
        plot2d::draw_grid(&painter, rect, &plot);

        if lab.show_potential {
            draw_potential(&painter, rect, &plot, lab);
        }
        if lab.show_field {
            draw_field_grid(&painter, rect, &plot, lab);
        }
        if lab.show_lines {
            draw_field_lines(&painter, rect, &plot, lab);
        }
        if lab.show_force {
            draw_forces(&painter, &plot, lab);
        }
        draw_charges(&painter, &plot, lab);
    });
}

fn grab_charge(lab: &ChargeLab, plot: &Plot, ptr: egui::Pos2) -> Option<usize> {
    let mut best = None;
    let mut best_d = 16.0_f32;
    for (i, c) in lab.charges.iter().enumerate() {
        let cp = plot.w2s(c.pos.x, c.pos.y);
        let d = cp.distance(ptr);
        if d < best_d.max(c.radius_px() + 4.0) && d < best_d {
            best_d = d;
            best = Some(i);
        }
    }
    best
}

fn draw_charges(painter: &egui::Painter, plot: &Plot, lab: &ChargeLab) {
    for c in &lab.charges {
        let p = plot.w2s(c.pos.x, c.pos.y);
        let r = c.radius_px();
        painter.circle_filled(p, r, c.color());
        painter.circle_stroke(p, r, egui::Stroke::new(1.5, egui::Color32::WHITE));
        painter.text(
            p,
            egui::Align2::CENTER_CENTER,
            if c.q >= 0.0 { "+" } else { "-" },
            egui::FontId::proportional(r * 1.3),
            egui::Color32::WHITE,
        );
    }
}

fn draw_forces(painter: &egui::Painter, plot: &Plot, lab: &ChargeLab) {
    let forces: Vec<egui::Vec2> = (0..lab.charges.len()).map(|i| lab.net_force(i)).collect();
    let fmax = forces.iter().map(|f| f.length()).fold(0.0_f32, f32::max).max(1e-6);
    let col = egui::Color32::from_rgb(255, 210, 90);
    for (c, f) in lab.charges.iter().zip(&forces) {
        let mag = f.length();
        if mag < 1e-6 {
            continue;
        }
        let base = plot.w2s(c.pos.x, c.pos.y);
        let len_px = 14.0 + 40.0 * (mag / fmax).tanh() / (1.0_f32).tanh();
        let dir = unit(*f);
        painter.arrow(base, egui::vec2(dir.x, -dir.y) * len_px, egui::Stroke::new(2.5, col));
    }
}

fn draw_field_grid(painter: &egui::Painter, rect: egui::Rect, plot: &Plot, lab: &ChargeLab) {
    let step = 38.0_f32;
    // Auto-scale brightness by the max field magnitude sampled.
    let mut emax = 1e-6_f32;
    let mut samples = vec![];
    let mut py = rect.top() + step * 0.5;
    while py < rect.bottom() {
        let mut px = rect.left() + step * 0.5;
        while px < rect.right() {
            let w = plot.s2w(egui::pos2(px, py));
            let e = lab.field_at(w, None);
            let m = e.length();
            emax = emax.max(m);
            samples.push((egui::pos2(px, py), e, m));
            px += step;
        }
        py += step;
    }
    for (p, e, m) in samples {
        let dir = unit(e);
        if dir == egui::Vec2::ZERO {
            continue;
        }
        let a = (0.18 + 0.82 * (m / emax).sqrt()).clamp(0.0, 1.0);
        let col = egui::Color32::from_rgba_unmultiplied(120, 230, 160, (a * 255.0) as u8);
        let half = step * 0.34;
        let v = egui::vec2(dir.x, -dir.y) * half;
        painter.arrow(p - v, v * 2.0, egui::Stroke::new(1.3, col));
    }
}

fn draw_field_lines(painter: &egui::Painter, rect: egui::Rect, plot: &Plot, lab: &ChargeLab) {
    let margin = 40.0;
    let bounds = rect.expand(margin);
    let ds = 0.18_f32; // world step
    let max_steps = 600;
    let col = egui::Color32::from_rgba_unmultiplied(150, 175, 255, 150);

    for c in &lab.charges {
        if c.q <= 0.0 {
            continue; // lines start on + charges
        }
        let n = ((c.q.abs() * 6.0).round() as usize).clamp(6, 18);
        let r0 = c.radius_px() / plot.scale + EPS;
        for s in 0..n {
            let ang = std::f32::consts::TAU * s as f32 / n as f32;
            let mut p = c.pos + egui::vec2(ang.cos(), ang.sin()) * r0;
            let mut pts = vec![plot.w2s(p.x, p.y)];
            for _ in 0..max_steps {
                let e = lab.field_at(p, None);
                let d = unit(e);
                if d == egui::Vec2::ZERO {
                    break;
                }
                p += d * ds;
                let sp = plot.w2s(p.x, p.y);
                pts.push(sp);
                if !bounds.contains(sp) {
                    break;
                }
                // Stop near a negative charge.
                if lab
                    .charges
                    .iter()
                    .any(|o| o.q < 0.0 && (p - o.pos).length() < o.radius_px() / plot.scale + EPS)
                {
                    break;
                }
            }
            if pts.len() > 1 {
                painter.add(egui::Shape::line(pts, egui::Stroke::new(1.2, col)));
            }
        }
    }
}

fn draw_potential(painter: &egui::Painter, rect: egui::Rect, plot: &Plot, lab: &ChargeLab) {
    let cell = 11.0_f32;
    // Contrast reference. Using the on-screen max |V| breaks down badly: when a
    // charge is visible, some sample cell lands right on top of it where r hits
    // the softening floor (EPS), so |V| ~ k/EPS spikes ~10x larger than anywhere
    // else, flattening every other cell to near-zero alpha (the heatmap only
    // "appeared" once charges were dragged off screen). Instead scale by a fixed
    // reference: the potential a charge produces a few cells away. tanh() lets
    // the few cells right at a charge saturate without distorting the rest.
    let d_ref = (4.0 * cell / plot.scale).max(EPS); // world-space, ~4 cells out
    let vref = lab
        .charges
        .iter()
        .map(|c| lab.k * c.q.abs() / d_ref)
        .fold(1e-6_f32, f32::max);
    let mut cells = vec![];
    let mut py = rect.top();
    while py < rect.bottom() {
        let mut px = rect.left();
        while px < rect.right() {
            let w = plot.s2w(egui::pos2(px + cell * 0.5, py + cell * 0.5));
            let v = lab.potential_at(w);
            cells.push((px, py, v));
            px += cell;
        }
        py += cell;
    }
    for (px, py, v) in cells {
        let t = (v / vref).tanh(); // -1..1
        let col = if t >= 0.0 {
            egui::Color32::from_rgba_unmultiplied(255, 70, 70, (t * 150.0) as u8)
        } else {
            egui::Color32::from_rgba_unmultiplied(70, 120, 255, (-t * 150.0) as u8)
        };
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(px, py), egui::vec2(cell + 1.0, cell + 1.0)),
            0.0,
            col,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> ChargeLab {
        let mut lab = ChargeLab::default();
        lab.k = 1.0;
        lab.charges = vec![Charge::new(0.0, 0.0, 2.0), Charge::new(3.0, 0.0, -1.0)];
        lab
    }

    #[test]
    fn coulomb_force_is_equal_and_opposite() {
        let lab = two();
        let f0 = lab.net_force(0);
        let f1 = lab.net_force(1);
        // Equal and opposite.
        assert!((f0 + f1).length() < 1e-4, "f0={f0:?} f1={f1:?}");
        // Opposite charges attract: q0 (+) pulled toward q1 (+x direction).
        assert!(f0.x > 0.0, "expected attraction toward +x, got {f0:?}");
        // Magnitude ~ k|q1 q2|/r² (r=3, softening small relative to r).
        let expected = 1.0 * 2.0 * 1.0 / (9.0 + EPS * EPS);
        assert!((f0.length() - expected).abs() < 0.05, "|F|={}", f0.length());
    }

    #[test]
    fn field_superposes() {
        let lab = two();
        let p = egui::vec2(1.0, 2.0);
        let mut manual = egui::Vec2::ZERO;
        for c in &lab.charges {
            let d = p - c.pos;
            let r2 = d.length_sq() + EPS * EPS;
            manual += lab.k * c.q * d / (r2 * r2.sqrt());
        }
        assert!((lab.field_at(p, None) - manual).length() < 1e-6);
    }

    #[test]
    fn field_between_like_charges_has_a_null_point() {
        let mut lab = ChargeLab::default();
        lab.k = 1.0;
        lab.charges = vec![Charge::new(-2.0, 0.0, 1.0), Charge::new(2.0, 0.0, 1.0)];
        // The midpoint is a null; just off-center the field points away from the
        // nearer charge — +x on the left side, −x on the right side.
        let left = lab.field_at(egui::vec2(-0.5, 0.0), None).x;
        let right = lab.field_at(egui::vec2(0.5, 0.0), None).x;
        assert!(left > 0.0 && right < 0.0, "left={left} right={right}");
        assert!(lab.field_at(egui::vec2(0.0, 0.0), None).length() < 1e-5, "midpoint not null");
    }
}
