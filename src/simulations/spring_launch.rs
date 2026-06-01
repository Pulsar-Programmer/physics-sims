//! Spring-Launched Projectile — combines elastic energy with projectile motion
//! (Work & Energy problem 19). A compressed spring (constant k, compression x)
//! converts its stored energy ½kx² into kinetic energy ½mv², giving the launch
//! speed v₀ = x·√(k/m). The ball then flies as a projectile at launch angle θ
//! from height h₀.
//!
//! Drawn on a Desmos-style plane (shared `plot2d` machinery) with the full
//! trajectory, a scrub-able flight animation, and the derived range / apex /
//! time of flight.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use super::plot2d::{self, Plot};
use crate::state::AppState;

pub struct SpringLaunchPlugin;

impl Plugin for SpringLaunchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpringLaunch>().add_systems(
            EguiPrimaryContextPass,
            ui.run_if(in_state(AppState::SimSpringLaunch)),
        );
    }
}

#[derive(Resource)]
pub struct SpringLaunch {
    mass: f32,
    k: f32,
    x: f32,     // spring compression (m)
    angle: f32, // launch angle (deg)
    h0: f32,    // launch height (m)
    g: f32,

    // View + animation.
    center: egui::Vec2,
    scale: f32,
    t: f32,
    playing: bool,
    speed: f32,
}

impl Default for SpringLaunch {
    fn default() -> Self {
        Self {
            mass: 0.5,
            k: 600.0,
            x: 0.2,
            angle: 45.0,
            h0: 1.0,
            g: 9.8,
            center: egui::vec2(8.0, 4.0),
            scale: 24.0,
            t: 0.0,
            playing: false,
            speed: 1.0,
        }
    }
}

impl SpringLaunch {
    fn v0(&self) -> f32 { self.x * (self.k / self.mass).sqrt() }
    fn vx(&self) -> f32 { self.v0() * self.angle.to_radians().cos() }
    fn vy(&self) -> f32 { self.v0() * self.angle.to_radians().sin() }

    fn pos(&self, t: f32) -> (f32, f32) {
        (self.vx() * t, self.h0 + self.vy() * t - 0.5 * self.g * t * t)
    }

    /// Time of flight until the ball returns to y = 0.
    fn t_flight(&self) -> f32 {
        let (vy, g, h0) = (self.vy(), self.g, self.h0);
        (vy + (vy * vy + 2.0 * g * h0).sqrt()) / g
    }
    fn range(&self) -> f32 { self.vx() * self.t_flight() }
    fn apex(&self) -> f32 { self.h0 + self.vy() * self.vy() / (2.0 * self.g) }
    fn t_apex(&self) -> f32 { self.vy() / self.g }
}

fn ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
    mut lab: ResMut<SpringLaunch>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    ctx.set_style(style);

    if lab.playing {
        let dt = (ctx.input(|i| i.stable_dt).min(0.05) * lab.speed) as f32;
        lab.t += dt;
        if lab.t > lab.t_flight() { lab.t = 0.0; }
        ctx.request_repaint();
    }

    left_panel(ctx, &mut next_state, &mut lab);
    plane(ctx, &mut lab);
    Ok(())
}

fn left_panel(ctx: &egui::Context, next_state: &mut NextState<AppState>, lab: &mut SpringLaunch) {
    egui::SidePanel::left("spring_launch_left")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            if ui.button("<- Back to Problems").clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.add_space(4.0);
            ui.heading(egui::RichText::new("Spring-Launched Projectile").size(17.0)
                .color(egui::Color32::from_rgb(72, 199, 142)));
            ui.label(egui::RichText::new("Elastic energy → kinetic energy → projectile motion.")
                .size(11.0).color(egui::Color32::from_rgb(100, 95, 150)));
            ui.separator();

            ui.label(egui::RichText::new("Equations").italics().color(egui::Color32::from_rgb(130, 120, 200)));
            ui.label("½kx² = ½mv₀²   ⇒   v₀ = x·√(k/m)");
            ui.label("x(t)=v₀cosθ·t,  y(t)=h₀+v₀sinθ·t−½gt²");
            ui.separator();

            ui.label(egui::RichText::new("Parameters").strong());
            ui.add(egui::Slider::new(&mut lab.k, 50.0..=2000.0).text("spring k (N/m)"));
            ui.add(egui::Slider::new(&mut lab.x, 0.02..=0.6).text("compression x (m)"));
            ui.add(egui::Slider::new(&mut lab.mass, 0.05..=5.0).text("ball mass m (kg)"));
            ui.add(egui::Slider::new(&mut lab.angle, 0.0..=90.0).text("launch angle θ (°)"));
            ui.add(egui::Slider::new(&mut lab.h0, 0.0..=6.0).text("launch height h₀ (m)"));
            ui.add(egui::Slider::new(&mut lab.g, 1.0..=25.0).text("gravity g (m/s²)"));
            ui.separator();

            ui.label(egui::RichText::new("Derived").strong());
            grid_kv(ui, "sl_live", &[
                ("stored energy ½kx²", format!("{:.2} J", 0.5 * lab.k * lab.x * lab.x)),
                ("launch speed v₀", format!("{:.2} m/s", lab.v0())),
                ("  v₀x , v₀y", format!("{:.2} , {:.2}", lab.vx(), lab.vy())),
                ("range", format!("{:.2} m", lab.range())),
                ("max height", format!("{:.2} m", lab.apex())),
                ("time of flight", format!("{:.2} s", lab.t_flight())),
                ("time to apex", format!("{:.2} s", lab.t_apex())),
            ]);
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button(if lab.playing { "Pause" } else { "Launch!" }).clicked() {
                    lab.playing = !lab.playing;
                    if lab.t >= lab.t_flight() { lab.t = 0.0; }
                }
                if ui.button("Reset").clicked() { lab.playing = false; lab.t = 0.0; }
            });
            let tf = lab.t_flight().max(0.1);
            ui.add(egui::Slider::new(&mut lab.t, 0.0..=tf).text("scrub t (s)"));
            ui.add(egui::Slider::new(&mut lab.speed, 0.1..=2.0).text("sim speed"));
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

fn plane(ctx: &egui::Context, lab: &mut SpringLaunch) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
        let rect = resp.rect;
        plot2d::handle_pan_zoom(ctx, &resp, rect, &mut lab.center, &mut lab.scale);
        let plot = Plot { center: lab.center, scale: lab.scale, center_px: rect.center() };
        plot2d::draw_grid(&painter, rect, &plot);

        // Ground line at y = 0.
        let g_left = plot.w2s(plot.s2w(rect.left_bottom()).x, 0.0);
        let g_right = plot.w2s(plot.s2w(rect.right_bottom()).x, 0.0);
        painter.line_segment([g_left, g_right], egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 110, 90)));

        // Launcher: a short spring at the origin, oriented along the launch angle.
        let origin = plot.w2s(0.0, lab.h0);
        let ang = lab.angle.to_radians();
        let dir = egui::vec2(ang.cos(), -ang.sin()); // screen y is down
        painter.circle_filled(plot.w2s(0.0, 0.0), 4.0, egui::Color32::from_rgb(120, 120, 160));
        painter.line_segment([plot.w2s(0.0, 0.0), origin - dir * 14.0],
            egui::Stroke::new(2.0, egui::Color32::from_rgb(120, 120, 160)));
        painter.arrow(origin, dir * (lab.v0() * lab.scale * 0.12).clamp(20.0, 120.0),
            egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 204, 77)));

        // Full trajectory.
        let tf = lab.t_flight();
        let n = 200;
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let t = tf * i as f32 / n as f32;
            let (x, y) = lab.pos(t);
            pts.push(plot.w2s(x, y));
        }
        painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0, egui::Color32::from_rgb(72, 199, 142))));

        // Apex marker.
        let apex = plot.w2s(lab.vx() * lab.t_apex(), lab.apex());
        painter.circle_stroke(apex, 5.0, egui::Stroke::new(1.5, egui::Color32::from_rgb(150, 200, 255)));

        // Animated ball at current t.
        let (bx, by) = lab.pos(lab.t.min(tf));
        let bc = plot.w2s(bx, by);
        painter.circle_filled(bc, 6.0, egui::Color32::from_rgb(255, 120, 90));
        painter.circle_stroke(bc, 6.0, egui::Stroke::new(1.0, egui::Color32::WHITE));

        painter.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP,
            format!("v₀ = {:.2} m/s   range = {:.2} m   apex = {:.2} m", lab.v0(), lab.range(), lab.apex()),
            egui::FontId::proportional(13.0), egui::Color32::from_rgb(170, 165, 210));
    });
}
