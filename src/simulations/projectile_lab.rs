//! Projectile Lab — a Desmos-style 2D plane where you spawn projectiles, type
//! each one's parametric equation of motion `x(t)` / `y(t)`, scrub a time slider
//! to read live values, and pan (drag) / zoom (scroll) the view.
//!
//! Pure egui: it draws entirely with the painter, so it needs no Bevy 3D camera
//! or scene entities. Covers Kinematics problems 1 (angled launch) & 2 (cliff).

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use fasteval::{Compiler, Evaler};
use std::collections::BTreeMap;

use super::expr;
use crate::state::AppState;

pub struct ProjectileLabPlugin;

impl Plugin for ProjectileLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ProjectileLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimProjectileLab)),
        );
    }
}

// ─── Expression compilation (fasteval) ──────────────────────────────────────

/// A compiled `f(t)` expression: the parse Slab plus its compiled instruction.
struct Compiled {
    slab: fasteval::Slab,
    instr: fasteval::Instruction,
}

impl Compiled {
    fn new(src: &str) -> Result<Self, String> {
        let parser = fasteval::Parser::new();
        let mut slab = fasteval::Slab::new();
        let instr = parser
            .parse(src, &mut slab.ps)
            .map_err(|e| e.to_string())?
            .from(&slab.ps)
            .compile(&slab.ps, &mut slab.cs);
        Ok(Self { slab, instr })
    }

    fn eval(&self, t: f64) -> Option<f64> {
        let mut ns: BTreeMap<String, f64> = BTreeMap::new();
        ns.insert("t".to_string(), t);
        let v = self.instr.eval(&self.slab, &mut ns).ok()?;
        v.is_finite().then_some(v)
    }
}

// ─── Data model ─────────────────────────────────────────────────────────────

/// One derivative order (1=velocity, 2=acceleration, 3=jerk) of a projectile.
#[derive(Default)]
struct Deriv {
    x_str: String, // symbolic formula for the x-component (empty if numeric-only)
    y_str: String,
    cx: Option<Compiled>,
    cy: Option<Compiled>,
    symbolic: bool,
}

struct Projectile {
    name: String,
    color: egui::Color32,
    enabled: bool,
    x_src: String,
    y_src: String,
    // Quick-fill helper inputs (v0, launch angle in degrees, initial height).
    qf_v0: f64,
    qf_angle: f64,
    qf_h: f64,
    show_qf: bool,
    // Compiled forms, rebuilt when `dirty`.
    cx: Option<Compiled>,
    cy: Option<Compiled>,
    err: Option<String>,
    dirty: bool,
    // Tools / overlays.
    sel_intersect: bool,
    show_vel: bool,
    show_acc: bool,
    show_jerk: bool,
    arrow_vel: bool,
    arrow_acc: bool,
    arrow_jerk: bool,
    derivs: [Deriv; 3], // velocity, acceleration, jerk
}

impl Projectile {
    fn new(name: &str, color: egui::Color32, x_src: &str, y_src: &str) -> Self {
        Self {
            name: name.to_string(),
            color,
            enabled: true,
            x_src: x_src.to_string(),
            y_src: y_src.to_string(),
            qf_v0: 20.0,
            qf_angle: 45.0,
            qf_h: 0.0,
            show_qf: false,
            cx: None,
            cy: None,
            err: None,
            dirty: true,
            sel_intersect: false,
            show_vel: false,
            show_acc: false,
            show_jerk: false,
            arrow_vel: false,
            arrow_acc: false,
            arrow_jerk: false,
            derivs: [Deriv::default(), Deriv::default(), Deriv::default()],
        }
    }

    fn ensure_compiled(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        self.err = None;
        match Compiled::new(&self.x_src) {
            Ok(c) => self.cx = Some(c),
            Err(e) => {
                self.cx = None;
                self.err = Some(format!("x(t): {e}"));
            }
        }
        match Compiled::new(&self.y_src) {
            Ok(c) => self.cy = Some(c),
            Err(e) => {
                self.cy = None;
                self.err = Some(format!("y(t): {e}"));
            }
        }
        self.build_derivs();
    }

    /// Builds the symbolic 1st/2nd/3rd derivatives (falling back to numeric).
    fn build_derivs(&mut self) {
        for order in 1..=3u32 {
            let mut d = Deriv::default();
            if let (Some(xs), Some(ys)) = (
                expr::nth_derivative_str(&self.x_src, order),
                expr::nth_derivative_str(&self.y_src, order),
            ) {
                d.cx = Compiled::new(&xs).ok();
                d.cy = Compiled::new(&ys).ok();
                d.symbolic = d.cx.is_some() && d.cy.is_some();
                d.x_str = xs;
                d.y_str = ys;
            }
            self.derivs[(order - 1) as usize] = d;
        }
    }

    /// nth-derivative vector at `t`: symbolic if available, else numeric stencil.
    fn deriv_value(&self, order: usize, t: f64) -> Option<(f64, f64)> {
        let d = &self.derivs[order - 1];
        if d.symbolic {
            if let (Some(cx), Some(cy)) = (&d.cx, &d.cy) {
                return Some((cx.eval(t)?, cy.eval(t)?));
            }
        }
        let h = 0.05;
        let f = |tt: f64| self.pos(tt);
        match order {
            1 => {
                let (a, b) = (f(t + h)?, f(t - h)?);
                Some(((a.0 - b.0) / (2.0 * h), (a.1 - b.1) / (2.0 * h)))
            }
            2 => {
                let (p, c, m) = (f(t + h)?, f(t)?, f(t - h)?);
                Some((
                    (p.0 - 2.0 * c.0 + m.0) / (h * h),
                    (p.1 - 2.0 * c.1 + m.1) / (h * h),
                ))
            }
            3 => {
                let (p2, p1, m1, m2) = (f(t + 2.0 * h)?, f(t + h)?, f(t - h)?, f(t - 2.0 * h)?);
                let d3 = |a: f64, b: f64, c: f64, e: f64| (a - 2.0 * b + 2.0 * c - e) / (2.0 * h * h * h);
                Some((d3(p2.0, p1.0, m1.0, m2.0), d3(p2.1, p1.1, m1.1, m2.1)))
            }
            _ => None,
        }
    }

    fn pos(&self, t: f64) -> Option<(f64, f64)> {
        Some((self.cx.as_ref()?.eval(t)?, self.cy.as_ref()?.eval(t)?))
    }

    /// Numeric velocity (central finite difference).
    fn vel(&self, t: f64) -> Option<(f64, f64)> {
        let h = 1e-3;
        let (xp, yp) = self.pos(t + h)?;
        let (xm, ym) = self.pos(t - h)?;
        Some(((xp - xm) / (2.0 * h), (yp - ym) / (2.0 * h)))
    }

    /// Writes the standard projectile equations from the quick-fill inputs.
    fn apply_quick_fill(&mut self, g: f64) {
        self.x_src = format!("{:.3}*cos({:.2}*pi()/180)*t", self.qf_v0, self.qf_angle);
        self.y_src = format!(
            "{:.3} + {:.3}*sin({:.2}*pi()/180)*t - {:.4}*t^2",
            self.qf_h,
            self.qf_v0,
            self.qf_angle,
            g / 2.0
        );
        self.dirty = true;
    }
}

#[derive(Resource)]
pub struct ProjectileLab {
    center: egui::Vec2, // world coords shown at the plot center
    scale: f32,         // pixels per world unit
    t: f64,
    t_max: f64,
    playing: bool,
    g: f64,
    projectiles: Vec<Projectile>,
    // Tools bar.
    show_tools: bool,
    intersect_hits: Vec<(f64, (f64, f64))>,
    intersect_msg: String,
}

impl Default for ProjectileLab {
    fn default() -> Self {
        Self {
            center: egui::vec2(20.0, 12.0),
            scale: 12.0,
            t: 1.0,
            t_max: 4.0,
            playing: false,
            g: 9.8,
            projectiles: vec![
                // Problem 1: classic angled launch (v0=20, 45°).
                Projectile::new(
                    "Launch 45\u{b0}",
                    egui::Color32::from_rgb(79, 156, 249),
                    "14.142*t",
                    "14.142*t - 4.9*t^2",
                ),
                // Problem 2: horizontal launch from a 30 m cliff at 15 m/s.
                Projectile::new(
                    "Cliff",
                    egui::Color32::from_rgb(255, 204, 77),
                    "15*t",
                    "30 - 4.9*t^2",
                ),
                // Problem 3 demo: meets "Cliff" at t=2 s, at (30, 10.4) — try the
                // Intersect tool on "Cliff" + "Catch-up".
                Projectile::new(
                    "Catch-up",
                    egui::Color32::from_rgb(72, 199, 142),
                    "30",
                    "5.2*t",
                ),
            ],
            show_tools: false,
            intersect_hits: Vec::new(),
            intersect_msg: String::new(),
        }
    }
}

// ─── World <-> screen transform ─────────────────────────────────────────────

struct Plot {
    center: egui::Vec2,
    scale: f32,
    center_px: egui::Pos2,
}

impl Plot {
    fn w2s(&self, wx: f32, wy: f32) -> egui::Pos2 {
        egui::pos2(
            self.center_px.x + (wx - self.center.x) * self.scale,
            self.center_px.y - (wy - self.center.y) * self.scale,
        )
    }
    fn s2w(&self, p: egui::Pos2) -> egui::Vec2 {
        egui::vec2(
            self.center.x + (p.x - self.center_px.x) / self.scale,
            self.center.y - (p.y - self.center_px.y) / self.scale,
        )
    }
}

/// A "nice" grid step (1/2/5 × 10ⁿ) giving roughly `target_px` spacing.
fn nice_step(scale: f32, target_px: f32) -> f32 {
    let raw = target_px / scale; // world units per target spacing
    let mag = 10f32.powf(raw.log10().floor());
    let norm = raw / mag;
    let n = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    n * mag
}

// ─── Intersections ──────────────────────────────────────────────────────────

const INTERSECT_TOL: f64 = 0.15; // world units — "same point" threshold

/// Max pairwise distance among the selected projectiles' positions at time `t`.
fn spread(sel: &[&Projectile], t: f64) -> Option<f64> {
    let mut pts = Vec::with_capacity(sel.len());
    for p in sel {
        pts.push(p.pos(t)?);
    }
    let mut max_d = 0.0f64;
    for i in 0..pts.len() {
        for j in (i + 1)..pts.len() {
            let dx = pts[i].0 - pts[j].0;
            let dy = pts[i].1 - pts[j].1;
            max_d = max_d.max((dx * dx + dy * dy).sqrt());
        }
    }
    Some(max_d)
}

/// Golden-section minimization of `spread` on `[a, b]`.
fn refine_min(sel: &[&Projectile], mut a: f64, mut b: f64) -> (f64, f64) {
    let gr = 0.618_033_988_75;
    let inf = f64::INFINITY;
    let mut c = b - (b - a) * gr;
    let mut d = a + (b - a) * gr;
    let mut fc = spread(sel, c).unwrap_or(inf);
    let mut fd = spread(sel, d).unwrap_or(inf);
    for _ in 0..50 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - (b - a) * gr;
            fc = spread(sel, c).unwrap_or(inf);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + (b - a) * gr;
            fd = spread(sel, d).unwrap_or(inf);
        }
    }
    let tm = 0.5 * (a + b);
    (tm, spread(sel, tm).unwrap_or(inf))
}

/// Finds the time(s) in `[0, t_max]` where all selected projectiles coincide.
fn find_intersections(sel: &[&Projectile], t_max: f64) -> (Vec<(f64, (f64, f64))>, String) {
    if sel.len() < 2 {
        return (Vec::new(), "Select at least two projectiles.".to_string());
    }
    let steps = 2000usize;
    let dt = t_max / steps as f64;
    let samples: Vec<(f64, f64)> = (0..=steps)
        .filter_map(|k| {
            let t = k as f64 * dt;
            spread(sel, t).map(|s| (t, s))
        })
        .collect();

    let mut hits: Vec<(f64, (f64, f64))> = Vec::new();
    let (mut gmin, mut gmin_t) = (f64::INFINITY, 0.0);
    for &(t, s) in &samples {
        if s < gmin {
            gmin = s;
            gmin_t = t;
        }
    }
    for w in 1..samples.len().saturating_sub(1) {
        let (_t, s) = samples[w];
        if s <= samples[w - 1].1 && s <= samples[w + 1].1 && s < INTERSECT_TOL {
            let (tm, sm) = refine_min(sel, samples[w - 1].0, samples[w + 1].0);
            if sm < INTERSECT_TOL && !hits.iter().any(|(ht, _)| (ht - tm).abs() < dt * 4.0) {
                if let Some(pt) = sel[0].pos(tm) {
                    hits.push((tm, pt));
                }
            }
        }
    }

    let msg = if hits.is_empty() {
        format!(
            "No common meeting (closest approach {:.2} m at t = {:.2} s).",
            gmin, gmin_t
        )
    } else {
        hits.iter()
            .map(|(t, (x, y))| format!("meet at t = {t:.2} s  ->  ({x:.2}, {y:.2})"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    (hits, msg)
}

// Arrow colors for velocity / acceleration / jerk, with on-screen scales.
const VEL_COL: egui::Color32 = egui::Color32::from_rgb(92, 255, 154);
const ACC_COL: egui::Color32 = egui::Color32::from_rgb(255, 123, 79);
const JERK_COL: egui::Color32 = egui::Color32::from_rgb(180, 130, 255);

// ─── UI system ──────────────────────────────────────────────────────────────

fn ui(mut contexts: EguiContexts, mut next_state: ResMut<NextState<AppState>>, mut lab: ResMut<ProjectileLab>) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    ctx.set_style(style);

    // Recompile any edited expressions up front.
    for p in &mut lab.projectiles {
        p.ensure_compiled();
    }

    // Advance time when playing.
    if lab.playing {
        let dt = ctx.input(|i| i.stable_dt).min(0.05) as f64;
        lab.t += dt;
        if lab.t > lab.t_max {
            lab.t = 0.0;
        }
    }

    // Recompute intersections for the selected projectiles (owned result, so the
    // borrow of `projectiles` ends before we write the result back).
    {
        let sel: Vec<&Projectile> =
            lab.projectiles.iter().filter(|p| p.sel_intersect && p.enabled).collect();
        if sel.len() >= 2 {
            let (hits, msg) = find_intersections(&sel, lab.t_max);
            drop(sel);
            lab.intersect_hits = hits;
            lab.intersect_msg = msg;
        } else {
            drop(sel);
            lab.intersect_hits.clear();
            lab.intersect_msg = "Select at least two projectiles.".to_string();
        }
    }

    tools_bar(ctx, &mut lab);
    left_panel(ctx, &mut next_state, &mut lab);
    plane(ctx, &mut lab);

    // Keep repainting while animating.
    if lab.playing {
        ctx.request_repaint();
    }
    Ok(())
}

/// Pull-down "Tools" bar — collapsed by default; home for cross-cutting features.
fn tools_bar(ctx: &egui::Context, lab: &mut ProjectileLab) {
    egui::TopBottomPanel::top("proj_lab_tools").show(ctx, |ui| {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let label = if lab.show_tools { "v  Tools (hide)" } else { ">  Tools" };
            if ui.button(label).clicked() {
                lab.show_tools = !lab.show_tools;
            }
            ui.label(
                egui::RichText::new("intersect, and more to come")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(90, 85, 130)),
            );
        });

        if lab.show_tools {
            ui.separator();
            egui::CollapsingHeader::new("Intersect — do they meet?")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Tick projectiles to test for a common meeting time:")
                            .size(11.5)
                            .color(egui::Color32::from_rgb(150, 145, 185)),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for p in &mut lab.projectiles {
                            let name = p.name.clone();
                            ui.checkbox(&mut p.sel_intersect, name);
                        }
                    });
                    let col = if lab.intersect_hits.is_empty() {
                        egui::Color32::from_rgb(150, 145, 185)
                    } else {
                        egui::Color32::from_rgb(120, 230, 160)
                    };
                    ui.label(egui::RichText::new(&lab.intersect_msg).size(12.0).color(col));
                });
            ui.add_space(2.0);
        }
    });
}

/// One derivative row (velocity / acceleration / jerk) in a projectile's panel.
fn deriv_row(ui: &mut egui::Ui, p: &mut Projectile, order: usize, label: &str, t: f64) {
    let (symbolic, xs, ys) = {
        let d = &p.derivs[order - 1];
        (d.symbolic, d.x_str.clone(), d.y_str.clone())
    };
    let val = p.deriv_value(order, t);
    let (show, arrow) = match order {
        1 => (&mut p.show_vel, &mut p.arrow_vel),
        2 => (&mut p.show_acc, &mut p.arrow_acc),
        _ => (&mut p.show_jerk, &mut p.arrow_jerk),
    };
    ui.horizontal(|ui| {
        ui.checkbox(show, label);
        ui.checkbox(arrow, "arrow");
    });
    if *show {
        if symbolic {
            ui.label(
                egui::RichText::new(format!("    x': {xs}\n    y': {ys}"))
                    .size(10.5)
                    .color(egui::Color32::from_rgb(150, 145, 185)),
            );
        } else {
            ui.label(
                egui::RichText::new("    (numeric)")
                    .size(10.5)
                    .italics()
                    .color(egui::Color32::from_rgb(120, 115, 150)),
            );
        }
        if let Some((vx, vy)) = val {
            ui.label(
                egui::RichText::new(format!("    = ({vx:.2}, {vy:.2})"))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(200, 196, 235)),
            );
        }
    }
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut ProjectileLab) {
    egui::SidePanel::left("proj_lab_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(
                egui::RichText::new("Projectile Lab")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(200, 190, 255)),
            );
            ui.label(
                egui::RichText::new("Write x(t) and y(t); scrub time to see live values.")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(100, 95, 150)),
            );
            ui.separator();

            // ── Time dimension ──
            ui.horizontal(|ui| {
                let label = if lab.playing { "Pause" } else { "Play" };
                if ui.button(label).clicked() {
                    lab.playing = !lab.playing;
                }
                ui.label(egui::RichText::new(format!("t = {:.2} s", lab.t)).strong());
            });
            ui.add(egui::Slider::new(&mut lab.t, 0.0..=lab.t_max).text("time"));
            ui.horizontal(|ui| {
                ui.label("t max");
                ui.add(egui::DragValue::new(&mut lab.t_max).speed(0.1).range(0.5..=60.0));
            });
            ui.separator();

            // ── Projectiles ──
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut to_delete: Option<usize> = None;
                let g = lab.g;
                let t_now = lab.t;
                for (i, p) in lab.projectiles.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            ui.color_edit_button_srgba(&mut p.color);
                            ui.checkbox(&mut p.enabled, "");
                            ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(110.0));
                            if ui.small_button("Remove").clicked() {
                                to_delete = Some(i);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("x(t) =");
                            if ui
                                .add(egui::TextEdit::singleline(&mut p.x_src).desired_width(f32::INFINITY))
                                .changed()
                            {
                                p.dirty = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("y(t) =");
                            if ui
                                .add(egui::TextEdit::singleline(&mut p.y_src).desired_width(f32::INFINITY))
                                .changed()
                            {
                                p.dirty = true;
                            }
                        });
                        if let Some(err) = &p.err {
                            ui.label(
                                egui::RichText::new(err)
                                    .size(10.5)
                                    .color(egui::Color32::from_rgb(255, 120, 120)),
                            );
                        }
                        egui::CollapsingHeader::new("Quick fill")
                            .id_salt("qf")
                            .open(p.show_qf.then_some(true))
                            .show(ui, |ui| {
                                egui::Grid::new("qf_grid").num_columns(2).show(ui, |ui| {
                                    ui.label("v0 (m/s)");
                                    ui.add(egui::DragValue::new(&mut p.qf_v0).speed(0.5));
                                    ui.end_row();
                                    ui.label("angle (deg)");
                                    ui.add(egui::DragValue::new(&mut p.qf_angle).speed(1.0).range(-90.0..=90.0));
                                    ui.end_row();
                                    ui.label("height (m)");
                                    ui.add(egui::DragValue::new(&mut p.qf_h).speed(0.5));
                                    ui.end_row();
                                });
                                if ui.button("Fill equations").clicked() {
                                    p.apply_quick_fill(g);
                                }
                            });
                        egui::CollapsingHeader::new("Derivatives & vectors")
                            .id_salt("deriv")
                            .show(ui, |ui| {
                                deriv_row(ui, p, 1, "velocity", t_now);
                                deriv_row(ui, p, 2, "acceleration", t_now);
                                deriv_row(ui, p, 3, "jerk", t_now);
                            });
                        ui.separator();
                    });
                }
                if let Some(i) = to_delete {
                    lab.projectiles.remove(i);
                }

                if ui.button("+ Add projectile").clicked() {
                    let n = lab.projectiles.len();
                    let col = PALETTE[n % PALETTE.len()];
                    lab.projectiles
                        .push(Projectile::new(&format!("Projectile {}", n + 1), col, "10*t", "20 - 4.9*t^2"));
                }
            });

            // ── Live values at current t ──
            ui.separator();
            ui.label(egui::RichText::new("Live values").strong());
            let t = lab.t;
            for p in &lab.projectiles {
                if !p.enabled {
                    continue;
                }
                if let Some((x, y)) = p.pos(t) {
                    let (vx, vy) = p.vel(t).unwrap_or((f64::NAN, f64::NAN));
                    ui.label(
                        egui::RichText::new(format!(
                            "{}:  x={:.2}  y={:.2}   v.x={:.2}  v.y={:.2}",
                            p.name, x, y, vx, vy
                        ))
                        .size(11.0)
                        .color(p.color),
                    );
                }
            }
        });
}

fn plane(ctx: &egui::Context, lab: &mut ProjectileLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) =
            ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
        let rect = resp.rect;

        // Pan (drag).
        if resp.dragged() {
            let d = resp.drag_delta();
            lab.center.x -= d.x / lab.scale;
            lab.center.y += d.y / lab.scale;
        }
        // Zoom (scroll), anchored at the pointer like Desmos.
        if resp.hovered() {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.0 {
                if let Some(ptr) = resp.hover_pos() {
                    let pre = Plot { center: lab.center, scale: lab.scale, center_px: rect.center() };
                    let w = pre.s2w(ptr);
                    lab.scale = (lab.scale * (scroll * 0.0015).exp()).clamp(1.0, 4000.0);
                    let post = Plot { center: lab.center, scale: lab.scale, center_px: rect.center() };
                    // Shift center so the world point under the cursor stays fixed.
                    let after = post.w2s(w.x, w.y);
                    lab.center.x += (after.x - ptr.x) / lab.scale;
                    lab.center.y -= (after.y - ptr.y) / lab.scale;
                }
            }
        }

        let plot = Plot { center: lab.center, scale: lab.scale, center_px: rect.center() };
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        // Visible world bounds.
        let tl = plot.s2w(rect.left_top());
        let br = plot.s2w(rect.right_bottom());
        let (min_x, max_x) = (tl.x, br.x);
        let (min_y, max_y) = (br.y, tl.y);

        // Grid + axis ticks.
        let step = nice_step(lab.scale, 72.0);
        let grid = egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 30, 46));
        let axis = egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 90, 130));
        let label_col = egui::Color32::from_rgb(110, 110, 150);

        let mut gx = (min_x / step).floor() * step;
        while gx <= max_x {
            let x_px = plot.w2s(gx, 0.0).x;
            painter.line_segment([egui::pos2(x_px, rect.top()), egui::pos2(x_px, rect.bottom())], grid);
            if gx.abs() > step * 0.5 {
                painter.text(
                    egui::pos2(x_px + 2.0, plot.w2s(0.0, 0.0).y.clamp(rect.top(), rect.bottom() - 12.0) + 2.0),
                    egui::Align2::LEFT_TOP,
                    format!("{gx:.0}"),
                    egui::FontId::proportional(10.0),
                    label_col,
                );
            }
            gx += step;
        }
        let mut gy = (min_y / step).floor() * step;
        while gy <= max_y {
            let y_px = plot.w2s(0.0, gy).y;
            painter.line_segment([egui::pos2(rect.left(), y_px), egui::pos2(rect.right(), y_px)], grid);
            if gy.abs() > step * 0.5 {
                painter.text(
                    egui::pos2(plot.w2s(0.0, 0.0).x.clamp(rect.left() + 2.0, rect.right()) + 2.0, y_px + 2.0),
                    egui::Align2::LEFT_TOP,
                    format!("{gy:.0}"),
                    egui::FontId::proportional(10.0),
                    label_col,
                );
            }
            gy += step;
        }
        // Axes (x=0, y=0).
        let origin = plot.w2s(0.0, 0.0);
        if origin.x >= rect.left() && origin.x <= rect.right() {
            painter.line_segment([egui::pos2(origin.x, rect.top()), egui::pos2(origin.x, rect.bottom())], axis);
        }
        if origin.y >= rect.top() && origin.y <= rect.bottom() {
            painter.line_segment([egui::pos2(rect.left(), origin.y), egui::pos2(rect.right(), origin.y)], axis);
        }

        // Projectile trajectories + current-time markers.
        let n = 256;
        for p in &lab.projectiles {
            if !p.enabled {
                continue;
            }
            let mut pts: Vec<egui::Pos2> = Vec::with_capacity(n + 1);
            for k in 0..=n {
                let t = lab.t_max * k as f64 / n as f64;
                if let Some((x, y)) = p.pos(t) {
                    pts.push(plot.w2s(x as f32, y as f32));
                }
            }
            if pts.len() > 1 {
                painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, p.color)));
            }
            if let Some((x, y)) = p.pos(lab.t) {
                let c = plot.w2s(x as f32, y as f32);
                // Velocity / acceleration / jerk arrows (scaled for visibility).
                for (on, order, col, k) in [
                    (p.arrow_vel, 1usize, VEL_COL, 0.3f64),
                    (p.arrow_acc, 2, ACC_COL, 0.15),
                    (p.arrow_jerk, 3, JERK_COL, 0.1),
                ] {
                    if !on {
                        continue;
                    }
                    if let Some((vx, vy)) = p.deriv_value(order, lab.t) {
                        let tip = plot.w2s((x + vx * k) as f32, (y + vy * k) as f32);
                        painter.arrow(c, tip - c, egui::Stroke::new(2.0, col));
                    }
                }
                painter.circle_filled(c, 5.0, p.color);
                painter.circle_stroke(c, 5.0, egui::Stroke::new(1.0, egui::Color32::WHITE));
            }
        }

        // Intersection markers (rings) from the Tools -> Intersect computation.
        for (_t, (x, y)) in &lab.intersect_hits {
            let c = plot.w2s(*x as f32, *y as f32);
            painter.circle_stroke(c, 10.0, egui::Stroke::new(2.0, egui::Color32::WHITE));
            painter.circle_stroke(c, 5.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 80, 80)));
        }
    });
}

const PALETTE: [egui::Color32; 6] = [
    egui::Color32::from_rgb(79, 156, 249),
    egui::Color32::from_rgb(255, 204, 77),
    egui::Color32::from_rgb(72, 199, 142),
    egui::Color32::from_rgb(249, 123, 79),
    egui::Color32::from_rgb(171, 89, 236),
    egui::Color32::from_rgb(239, 96, 152),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_expression_in_t() {
        let c = Compiled::new("14.142*t - 4.9*t^2").unwrap();
        let v = c.eval(2.0).unwrap();
        assert!((v - (14.142 * 2.0 - 4.9 * 4.0)).abs() < 1e-9, "got {v}");
    }

    #[test]
    fn world_screen_roundtrip() {
        let plot = Plot {
            center: egui::vec2(20.0, 12.0),
            scale: 12.0,
            center_px: egui::pos2(400.0, 300.0),
        };
        let p = plot.w2s(5.0, 7.0);
        let w = plot.s2w(p);
        assert!((w.x - 5.0).abs() < 1e-3 && (w.y - 7.0).abs() < 1e-3, "got {w:?}");
    }

    #[test]
    fn bad_expression_is_an_error_not_panic() {
        assert!(Compiled::new("3 +* t").is_err());
    }

    #[test]
    fn intersection_of_cliff_and_catchup() {
        let mut a = Projectile::new("a", egui::Color32::WHITE, "15*t", "30 - 4.9*t^2");
        let mut b = Projectile::new("b", egui::Color32::WHITE, "30", "5.2*t");
        a.ensure_compiled();
        b.ensure_compiled();
        let sel = [&a, &b];
        let (hits, _) = find_intersections(&sel, 4.0);
        assert_eq!(hits.len(), 1, "expected exactly one meeting");
        let (t, (x, y)) = hits[0];
        assert!((t - 2.0).abs() < 0.05, "t = {t}");
        assert!((x - 30.0).abs() < 0.2 && (y - 10.4).abs() < 0.2, "pt = ({x}, {y})");
    }

    #[test]
    fn symbolic_velocity_matches_physics() {
        let mut p = Projectile::new("p", egui::Color32::WHITE, "15*t", "30 - 4.9*t^2");
        p.ensure_compiled();
        assert!(p.derivs[0].symbolic, "velocity should be symbolic");
        let (vx, vy) = p.deriv_value(1, 2.0).unwrap();
        assert!((vx - 15.0).abs() < 1e-6, "vx = {vx}");
        assert!((vy - (-9.8 * 2.0)).abs() < 1e-6, "vy = {vy}");
    }
}
