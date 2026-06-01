//! Blocks Lab — two classic two-body Newton's-law problems on a horizontal
//! surface. Covers Forces & Dynamics problems 12 and 13.
//!
//!  • Stacked  (problem 12): block A rides on block B; B is pushed by F across a
//!    frictionless floor. Only static friction accelerates A — find the largest
//!    F before A slips off B.
//!  • Contact  (problem 13): two blocks side-by-side pushed by a single force F.
//!    Find the system acceleration and the contact (normal) force between them,
//!    which differs depending on which block you push.
//!
//! Pure egui painter — no Bevy 3D scene.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct BlocksLabPlugin;

impl Plugin for BlocksLabPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlocksLab>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimBlocks)),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Stacked, // problem 12
    Contact, // problem 13
}

#[derive(Resource)]
pub struct BlocksLab {
    mode: Mode,
    m_a: f32, // stacked: top block A; contact: left block 1
    m_b: f32, // stacked: bottom block B; contact: right block 2
    mu_s: f32, // static friction between A and B (stacked)
    mu_k: f32, // kinetic friction once A slips (stacked)
    g: f32,
    force: f32,        // applied push F (N)
    push_left: bool,   // contact mode: push the left block (true) or right (false)

    // Simulation state (positions in metres along the floor).
    x_a: f32,
    x_b: f32,
    v_a: f32,
    v_b: f32,
    running: bool,
    speed: f32,
}

impl Default for BlocksLab {
    fn default() -> Self {
        Self {
            mode: Mode::Stacked,
            m_a: 2.0,
            m_b: 6.0,
            mu_s: 0.40,
            mu_k: 0.30,
            g: 9.8,
            force: 20.0,
            push_left: true,
            x_a: 0.0,
            x_b: 0.0,
            v_a: 0.0,
            v_b: 0.0,
            running: false,
            speed: 1.0,
        }
    }
}

/// Computed dynamics for the current mode.
struct Dyn {
    a_a: f32,         // acceleration of block A / block 1
    a_b: f32,         // acceleration of block B / block 2
    // Stacked-mode extras.
    f_max: f32,       // max F before A slips (stacked)
    fric_needed: f32, // static friction needed on A to keep up (stacked)
    slipping: bool,
    // Contact-mode extra.
    contact: f32,     // contact force between the two blocks (contact)
}

impl BlocksLab {
    fn dynamics(&self) -> Dyn {
        match self.mode {
            Mode::Stacked => {
                // Floor under B is frictionless. If they move together,
                // a = F/(mA+mB) and the friction A needs is mA·a.
                let a_together = self.force / (self.m_a + self.m_b);
                let fric_needed = self.m_a * a_together;
                let fric_max = self.mu_s * self.m_a * self.g;
                let f_max = self.mu_s * self.g * (self.m_a + self.m_b);

                if fric_needed <= fric_max {
                    // No slip: both blocks share the same acceleration.
                    Dyn {
                        a_a: a_together,
                        a_b: a_together,
                        f_max,
                        fric_needed,
                        slipping: false,
                        contact: 0.0,
                    }
                } else {
                    // A slips: kinetic friction drives A; B feels F minus the
                    // reaction friction from A.
                    let fk = self.mu_k * self.m_a * self.g;
                    Dyn {
                        a_a: fk / self.m_a, // = μk·g
                        a_b: (self.force - fk) / self.m_b,
                        f_max,
                        fric_needed,
                        slipping: true,
                        contact: 0.0,
                    }
                }
            }
            Mode::Contact => {
                // Frictionless floor; both blocks move as one system.
                let a = self.force / (self.m_a + self.m_b);
                // Contact force = mass of the *far* block × a.
                let far = if self.push_left { self.m_b } else { self.m_a };
                Dyn {
                    a_a: a,
                    a_b: a,
                    f_max: 0.0,
                    fric_needed: 0.0,
                    slipping: false,
                    contact: far * a,
                }
            }
        }
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<BlocksLab>,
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
        lab.v_a += d.a_a * dt;
        lab.v_b += d.a_b * dt;
        lab.x_a += lab.v_a * dt;
        lab.x_b += lab.v_b * dt;
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    scene(ctx, &lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut BlocksLab) {
    egui::SidePanel::left("blocks_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(
                egui::RichText::new("Two Blocks")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(249, 123, 79)),
            );
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut lab.mode, Mode::Stacked, "Stacked");
                ui.selectable_value(&mut lab.mode, Mode::Contact, "Side-by-side");
            });
            ui.add_space(2.0);

            match lab.mode {
                Mode::Stacked => {
                    ui.label(
                        egui::RichText::new("A rides on B; B is pushed across a frictionless floor. \
                            Static friction is the only force on A find the max F before A slips.")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 95, 150)),
                    );
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("together:  a = F /(mₐ+m_b)");
                    ui.label("A needs:   f = mₐ·a ≤ μₛ·mₐ·g");
                    ui.label("F_max = μₛ·g·(mₐ+m_b)");
                }
                Mode::Contact => {
                    ui.label(
                        egui::RichText::new("Two blocks pushed together by one force on a frictionless floor. \
                            Find the system acceleration and the contact force between them.")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(100, 95, 150)),
                    );
                    ui.separator();
                    ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
                    ui.label("a = F /(m₁+m₂)");
                    ui.label("contact = m_far · a");
                }
            }
            ui.separator();

            ui.label(egui::RichText::new("Parameters").strong());
            let (la, lb) = match lab.mode {
                Mode::Stacked => ("top block mₐ (kg)", "bottom block m_b (kg)"),
                Mode::Contact => ("left block m₁ (kg)", "right block m₂ (kg)"),
            };
            ui.add(egui::Slider::new(&mut lab.m_a, 0.5..=20.0).text(la));
            ui.add(egui::Slider::new(&mut lab.m_b, 0.5..=20.0).text(lb));
            if lab.mode == Mode::Stacked {
                ui.add(egui::Slider::new(&mut lab.mu_s, 0.0..=1.2).text("static μₛ (A–B)"));
                ui.add(egui::Slider::new(&mut lab.mu_k, 0.0..=1.0).text("kinetic μₖ (A–B)"));
                if lab.mu_k > lab.mu_s { lab.mu_k = lab.mu_s; }
            }
            if lab.mode == Mode::Contact {
                ui.horizontal(|ui| {
                    ui.label("push:");
                    ui.selectable_value(&mut lab.push_left, true, "→ left block");
                    ui.selectable_value(&mut lab.push_left, false, "right block ←");
                });
            }
            ui.add(egui::Slider::new(&mut lab.force, 0.0..=200.0).text("applied F (N)"));
            ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
            ui.add(egui::Slider::new(&mut lab.speed, 0.1..=3.0).text("sim speed"));
            ui.separator();

            // ── Live readout ──
            let d = lab.dynamics();
            ui.label(egui::RichText::new("Live values").strong());
            match lab.mode {
                Mode::Stacked => {
                    grid_kv(ui, "stk_live", &[
                        ("a (together)", format!("{:.2} m/s²", lab.force / (lab.m_a + lab.m_b))),
                        ("friction needed on A", format!("{:.1} N", d.fric_needed)),
                        ("max static μₛmₐg", format!("{:.1} N", lab.mu_s * lab.m_a * lab.g)),
                        ("F_max before slip", format!("{:.1} N", d.f_max)),
                        ("a of A", format!("{:.2} m/s²", d.a_a)),
                        ("a of B", format!("{:.2} m/s²", d.a_b)),
                        ("state", if d.slipping { "A is SLIPPING".into() } else { "moving together".into() }),
                    ]);
                    let (col, msg) = if d.slipping {
                        (egui::Color32::from_rgb(255, 140, 110), "F exceeds F_max A slides backward off B.")
                    } else {
                        (egui::Color32::from_rgb(120, 230, 160), "Within the static limit blocks move as one.")
                    };
                    ui.label(egui::RichText::new(msg).size(11.5).color(col));
                }
                Mode::Contact => {
                    grid_kv(ui, "con_live", &[
                        ("system mass", format!("{:.1} kg", lab.m_a + lab.m_b)),
                        ("acceleration a", format!("{:.2} m/s²", d.a_a)),
                        ("contact force", format!("{:.1} N", d.contact)),
                    ]);
                    ui.label(
                        egui::RichText::new("Push the other block to see the contact force change \
                            it's always the far block's mass times a.")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(120, 160, 200)),
                    );
                }
            }
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button(egui::RichText::new(if lab.running { "Pause" } else { "Push!" }).size(14.0)).clicked() {
                    lab.running = !lab.running;
                }
                if ui.button("Reset").clicked() {
                    lab.running = false;
                    lab.x_a = 0.0; lab.x_b = 0.0;
                    lab.v_a = 0.0; lab.v_b = 0.0;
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

const COL_A: egui::Color32 = egui::Color32::from_rgb(220, 90, 60);
const COL_B: egui::Color32 = egui::Color32::from_rgb(80, 150, 230);
const COL_FORCE: egui::Color32 = egui::Color32::from_rgb(230, 130, 255);

fn scene(ctx: &egui::Context, lab: &BlocksLab) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        let rect = resp.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 10, 16));

        let floor_y = rect.bottom() - 80.0;
        // Floor line.
        painter.line_segment(
            [egui::pos2(rect.left(), floor_y), egui::pos2(rect.right(), floor_y)],
            egui::Stroke::new(2.0, egui::Color32::from_rgb(90, 90, 130)),
        );
        let d = lab.dynamics();
        let ppm = 26.0; // pixels per metre for block positions
        // Centre the view on the average block position so the blocks never fly
        // off-screen. The camera follows them, so to keep their motion *visible*
        // we scroll a set of fixed floor markers (1 m apart in world space) past.
        let mid = (lab.x_a + lab.x_b) * 0.5;
        let cx = rect.center().x - mid * ppm;

        // World-space floor ticks so motion reads even while the camera follows.
        let world_left = (rect.left() - cx) / ppm;
        let world_right = (rect.right() - cx) / ppm;
        let mut wx = world_left.floor();
        while wx <= world_right {
            let sx = cx + wx * ppm;
            let major = (wx as i32) % 5 == 0;
            painter.line_segment(
                [egui::pos2(sx, floor_y), egui::pos2(sx, floor_y + if major { 12.0 } else { 6.0 })],
                egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 70, 100)),
            );
            wx += 1.0;
        }

        // Block sizes scale gently with mass.
        let size = |m: f32| (24.0 + m * 4.0).min(90.0);

        match lab.mode {
            Mode::Stacked => {
                let wb = size(lab.m_b).max(size(lab.m_a) + 30.0);
                let hb = 40.0;
                let wa = size(lab.m_a);
                let ha = 34.0;

                let bx = cx + lab.x_b * ppm;
                let b_rect = egui::Rect::from_min_max(
                    egui::pos2(bx - wb * 0.5, floor_y - hb),
                    egui::pos2(bx + wb * 0.5, floor_y),
                );
                let ax = cx + lab.x_a * ppm;
                let a_rect = egui::Rect::from_min_max(
                    egui::pos2(ax - wa * 0.5, b_rect.top() - ha),
                    egui::pos2(ax + wa * 0.5, b_rect.top()),
                );
                draw_block(&painter, b_rect, COL_B, "B");
                draw_block(&painter, a_rect, COL_A, "A");

                // Applied force arrow on B (pointing right).
                let f_len = (lab.force * 1.2).clamp(0.0, 160.0);
                painter.arrow(
                    egui::pos2(b_rect.left() - f_len - 6.0, b_rect.center().y),
                    egui::vec2(f_len, 0.0),
                    egui::Stroke::new(3.0, COL_FORCE),
                );
                painter.text(
                    egui::pos2(b_rect.left() - f_len - 10.0, b_rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    format!("F = {:.0} N", lab.force),
                    egui::FontId::proportional(13.0),
                    COL_FORCE,
                );
                // Friction arrow on A (the force that accelerates it).
                if !d.slipping && d.fric_needed > 0.1 {
                    let fl = (d.fric_needed * 1.2).clamp(8.0, 120.0);
                    painter.arrow(a_rect.center(), egui::vec2(fl, 0.0),
                                  egui::Stroke::new(2.5, egui::Color32::from_rgb(255, 200, 90)));
                    painter.text(a_rect.center() + egui::vec2(0.0, -ha), egui::Align2::CENTER_CENTER,
                        "fₛ", egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 200, 90));
                }
                if d.slipping {
                    painter.text(a_rect.center() + egui::vec2(0.0, -ha),
                        egui::Align2::CENTER_CENTER, "slip!",
                        egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 140, 110));
                }
            }
            Mode::Contact => {
                let h = 50.0;
                let w1 = size(lab.m_a);
                let w2 = size(lab.m_b);
                // Blocks sit flush against each other; x_a tracks the left block's
                // centre, the right block sits immediately to its right.
                let gap = (w1 + w2) * 0.5;
                let x1 = cx + lab.x_a * ppm;
                let x2 = x1 + gap;
                let r1 = egui::Rect::from_min_max(
                    egui::pos2(x1 - w1 * 0.5, floor_y - h), egui::pos2(x1 + w1 * 0.5, floor_y));
                let r2 = egui::Rect::from_min_max(
                    egui::pos2(x2 - w2 * 0.5, floor_y - h), egui::pos2(x2 + w2 * 0.5, floor_y));
                draw_block(&painter, r1, COL_A, "1");
                draw_block(&painter, r2, COL_B, "2");

                // Applied force arrow on the pushed block.
                let f_len = (lab.force * 0.8).clamp(0.0, 160.0);
                if lab.push_left {
                    painter.arrow(egui::pos2(r1.left() - f_len - 6.0, r1.center().y),
                        egui::vec2(f_len, 0.0), egui::Stroke::new(3.0, COL_FORCE));
                    painter.text(egui::pos2(r1.left() - f_len - 10.0, r1.center().y),
                        egui::Align2::RIGHT_CENTER, format!("F = {:.0} N", lab.force),
                        egui::FontId::proportional(13.0), COL_FORCE);
                } else {
                    painter.arrow(egui::pos2(r2.right() + f_len + 6.0, r2.center().y),
                        egui::vec2(-f_len, 0.0), egui::Stroke::new(3.0, COL_FORCE));
                    painter.text(egui::pos2(r2.right() + f_len + 10.0, r2.center().y),
                        egui::Align2::LEFT_CENTER, format!("F = {:.0} N", lab.force),
                        egui::FontId::proportional(13.0), COL_FORCE);
                }
                // Contact-force label at the interface.
                let ix = (r1.right() + r2.left()) * 0.5;
                painter.text(egui::pos2(ix, floor_y - h - 14.0), egui::Align2::CENTER_BOTTOM,
                    format!("contact = {:.1} N", d.contact),
                    egui::FontId::proportional(13.0), egui::Color32::from_rgb(255, 200, 90));
            }
        }

        // Caption.
        painter.text(
            rect.left_top() + egui::vec2(12.0, 10.0),
            egui::Align2::LEFT_TOP,
            format!("a = {:.2} m/s²   v_a = {:.2}   v_b = {:.2}", d.a_a, lab.v_a, lab.v_b),
            egui::FontId::proportional(13.0),
            egui::Color32::from_rgb(170, 165, 210),
        );
    });
}

fn draw_block(painter: &egui::Painter, rect: egui::Rect, col: egui::Color32, label: &str) {
    painter.rect_filled(rect, 4.0, col);
    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.5, col.gamma_multiply(1.6)), egui::StrokeKind::Inside);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, label,
        egui::FontId::proportional(16.0), egui::Color32::from_rgb(20, 18, 30));
}
