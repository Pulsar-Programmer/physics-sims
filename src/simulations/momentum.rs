//! Linear Momentum / Collisions simulation (3D).
//! Modes: elastic, perfectly inelastic (stick), and explosion/recoil (start at
//! rest, fly apart with total momentum = 0).

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use crate::state::AppState;
use crate::AppCamera;
use super::{SimEntity, despawn_sim_entities, dark_style};

pub struct MomentumPlugin;

impl Plugin for MomentumPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<MomentumParams>()
            .init_resource::<MomentumSimState>()
            .add_systems(OnEnter(AppState::SimMomentum), setup)
            .add_systems(OnExit(AppState::SimMomentum), despawn_sim_entities)
            .add_systems(Update, physics_tick.run_if(in_state(AppState::SimMomentum)))
            .add_systems(EguiPrimaryContextPass, ui.run_if(in_state(AppState::SimMomentum)));
    }
}

#[derive(Resource)]
pub struct MomentumParams {
    pub m1: f32, pub m2: f32,
    pub v1_init: f32, pub v2_init: f32,
    pub collision_type: CollisionType,
}
#[derive(Clone, Copy, PartialEq)]
pub enum CollisionType { Elastic, PerfectlyInelastic, Explosion }
impl Default for MomentumParams {
    fn default() -> Self {
        Self { m1: 3.0, m2: 2.0, v1_init: 8.0, v2_init: 0.0, collision_type: CollisionType::Elastic }
    }
}

#[derive(Resource)]
pub struct MomentumSimState {
    pub running: bool, pub collided: bool,
    /// True once the user has launched. While false, the start configuration
    /// tracks the parameter sliders live (so editing v1/v2 — not just mass —
    /// updates the preview immediately).
    pub started: bool,
    pub x1: f32, pub x2: f32, pub v1: f32, pub v2: f32,
}
impl Default for MomentumSimState {
    fn default() -> Self { Self { running: false, collided: false, started: false, x1: -8.0, x2: 4.0, v1: 8.0, v2: 0.0 } }
}

#[derive(Component)] struct Ball1;
#[derive(Component)] struct Ball2;

fn radius(m: f32) -> f32 {
    (m / 3.0).cbrt().clamp(0.5, 2.0)
}

/// (Re)initializes the simulation state from the parameters for the current mode.
/// Single source of truth — used by `setup` and by Reset / mode changes.
fn init_state(sim: &mut MomentumSimState, p: &MomentumParams) {
    sim.running = false;
    sim.started = false;
    match p.collision_type {
        CollisionType::Explosion => {
            // Start touching at the center, at rest until launched; pieces fly
            // apart conserving momentum (m1·v1 + m2·v2 = 0).
            let (r1, r2) = (radius(p.m1), radius(p.m2));
            sim.x1 = -r1;
            sim.x2 = r2;
            let s = p.v1_init.abs();
            sim.v1 = -s;
            sim.v2 = p.m1 * s / p.m2;
            sim.collided = true; // no collision phase in an explosion
        }
        _ => {
            sim.x1 = -8.0;
            sim.x2 = 4.0;
            sim.v1 = p.v1_init;
            sim.v2 = p.v2_init;
            sim.collided = false;
        }
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    params: Res<MomentumParams>,
    mut sim: ResMut<MomentumSimState>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut cam_q: Query<&mut Transform, With<AppCamera>>,
) {
    init_state(&mut sim, &params);

    if let Ok(mut tf) = cam_q.single_mut() {
        *tf = Transform::from_xyz(0.0, 8.0, 20.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }

    ambient.brightness = 500.0;
    commands.spawn((
        DirectionalLight { illuminance: 8000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.4, 0.0)),
        SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(30.0, 0.2, 3.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.15, 0.15, 0.25), ..default() })),
        Transform::from_xyz(0.0, -0.1, 0.0),
        SimEntity,
    ));

    let r1 = radius(params.m1);
    let r2 = radius(params.m2);

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(r1).mesh().uv(20, 10))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.5, 1.0),
            emissive: LinearRgba::new(0.1, 0.25, 0.5, 1.0),
            ..default()
        })),
        Transform::from_xyz(sim.x1, r1, 0.0),
        Ball1, SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(r2).mesh().uv(20, 10))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.4, 0.2),
            emissive: LinearRgba::new(0.5, 0.2, 0.1, 1.0),
            ..default()
        })),
        Transform::from_xyz(sim.x2, r2, 0.0),
        Ball2, SimEntity,
    ));
}

fn physics_tick(
    time: Res<Time>,
    params: Res<MomentumParams>,
    mut sim: ResMut<MomentumSimState>,
    mut b1_q: Query<&mut Transform, (With<Ball1>, Without<Ball2>)>,
    mut b2_q: Query<&mut Transform, (With<Ball2>, Without<Ball1>)>,
) {
    // Before launch, keep the start configuration locked to the sliders so
    // editing velocity (or mass, or mode) updates the preview live.
    if !sim.started {
        init_state(&mut sim, &params);
    }

    if sim.running {
        let dt = time.delta_secs();
        let r1 = radius(params.m1);
        let r2 = radius(params.m2);
        sim.x1 += sim.v1 * dt;
        sim.x2 += sim.v2 * dt;

        let is_collision = !matches!(params.collision_type, CollisionType::Explosion);
        if is_collision && !sim.collided && (sim.x1 + r1) >= (sim.x2 - r2) {
            sim.collided = true;
            match params.collision_type {
                CollisionType::Elastic => {
                    let (m1, m2, v1, v2) = (params.m1, params.m2, sim.v1, sim.v2);
                    sim.v1 = ((m1 - m2) * v1 + 2.0 * m2 * v2) / (m1 + m2);
                    sim.v2 = ((m2 - m1) * v2 + 2.0 * m1 * v1) / (m1 + m2);
                }
                CollisionType::PerfectlyInelastic => {
                    let v = (params.m1 * sim.v1 + params.m2 * sim.v2) / (params.m1 + params.m2);
                    sim.v1 = v;
                    sim.v2 = v;
                }
                CollisionType::Explosion => {}
            }
        }
    }

    // Always sync the visible balls to the state — so Reset / mode changes take
    // effect immediately even while paused (previously transforms only updated
    // while running, so a Reset left the balls where they had collided).
    if let Ok(mut tf) = b1_q.single_mut() { tf.translation.x = sim.x1; }
    if let Ok(mut tf) = b2_q.single_mut() { tf.translation.x = sim.x2; }
}

fn ui(
    mut contexts: EguiContexts,
    mut params: ResMut<MomentumParams>,
    mut sim: ResMut<MomentumSimState>,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    ctx.set_style(dark_style());

    egui::SidePanel::left("mom_panel").exact_width(290.0).show(ctx, |ui| {
        ui.add_space(8.0);
        if ui.button("<- Back to Problems").clicked() { next_state.set(AppState::ProblemsMenu); }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Momentum & Collisions").size(17.0).strong()
            .color(egui::Color32::from_rgb(255, 204, 77)));
        ui.separator();

        let is_explosion = params.collision_type == CollisionType::Explosion;

        // ── Parameters ──
        ui.label(egui::RichText::new("Parameters:").strong());
        ui.label("Mass 1 m1 (kg)");
        ui.add(egui::Slider::new(&mut params.m1, 0.5..=10.0).suffix(" kg"));
        ui.label("Mass 2 m2 (kg)");
        ui.add(egui::Slider::new(&mut params.m2, 0.5..=10.0).suffix(" kg"));
        if is_explosion {
            ui.label("Piece 1 launch speed (m/s)");
            ui.add(egui::Slider::new(&mut params.v1_init, 0.0..=15.0).suffix(" m/s"));
            let s = params.v1_init.abs();
            ui.label(egui::RichText::new(format!(
                "Piece 2 speed = m1·s / m2 = {:.2} m/s  (opposite way)",
                params.m1 * s / params.m2
            )).size(11.0).color(egui::Color32::from_rgb(150, 145, 185)));
        } else {
            ui.label("Velocity 1 v1 (m/s)");
            ui.add(egui::Slider::new(&mut params.v1_init, -15.0..=15.0).suffix(" m/s"));
            ui.label("Velocity 2 v2 (m/s)");
            ui.add(egui::Slider::new(&mut params.v2_init, -15.0..=15.0).suffix(" m/s"));
        }

        // ── Collision type (re-init on change) ──
        ui.add_space(4.0);
        ui.label("Type:");
        ui.horizontal_wrapped(|ui| {
            let mut pick = |ui: &mut egui::Ui, kind: CollisionType, label: &str| {
                if ui.selectable_label(params.collision_type == kind, label).clicked() {
                    params.collision_type = kind;
                    init_state(&mut sim, &params);
                }
            };
            pick(ui, CollisionType::Elastic, "Elastic");
            pick(ui, CollisionType::PerfectlyInelastic, "Perfectly Inelastic");
            pick(ui, CollisionType::Explosion, "Explosion");
        });
        ui.separator();

        // ── Controls (processed BEFORE the live readout so Reset shows instantly) ──
        ui.horizontal(|ui| {
            let go = if is_explosion { "Detonate!" } else { "Launch!" };
            if ui.button(egui::RichText::new(if sim.running { "Pause" } else { go }).size(14.0)).clicked() {
                sim.running = !sim.running;
                if sim.running {
                    sim.started = true; // stop live-tracking; begin evolving
                }
            }
            if ui.button("Reset").clicked() {
                init_state(&mut sim, &params);
            }
        });
        ui.separator();

        // ── Live readout ──
        let (m1, m2) = (params.m1, params.m2);
        let p_now = m1 * sim.v1 + m2 * sim.v2;
        let ke_now = 0.5 * m1 * sim.v1 * sim.v1 + 0.5 * m2 * sim.v2 * sim.v2;
        let (p_init, ke_init) = if is_explosion {
            (0.0, 0.0)
        } else {
            (
                m1 * params.v1_init + m2 * params.v2_init,
                0.5 * m1 * params.v1_init * params.v1_init + 0.5 * m2 * params.v2_init * params.v2_init,
            )
        };

        ui.label(egui::RichText::new("Live values:").strong());
        ui.label(format!("p (conserved) = {p_now:.2} kg·m/s"));
        if !is_explosion {
            ui.label(format!("p initial      = {p_init:.2} kg·m/s"));
        }
        ui.label(format!("v1 = {:.2} m/s    v2 = {:.2} m/s", sim.v1, sim.v2));
        ui.add_space(2.0);
        ui.label(format!("KE now = {ke_now:.2} J"));
        if is_explosion {
            ui.label(egui::RichText::new(format!("Energy released = {ke_now:.2} J"))
                .color(egui::Color32::from_rgb(255, 160, 90)));
        } else {
            ui.label(format!("KE initial = {ke_init:.2} J"));
            if sim.collided {
                let lost = ke_init - ke_now;
                let col = if lost.abs() < 0.01 {
                    egui::Color32::from_rgb(120, 230, 160)
                } else {
                    egui::Color32::from_rgb(255, 160, 90)
                };
                ui.label(egui::RichText::new(format!("Energy lost = {lost:.2} J")).color(col));
            }
        }
        if sim.collided && !is_explosion {
            ui.label(egui::RichText::new("-- Collision occurred! --")
                .color(egui::Color32::from_rgb(255, 204, 77)));
        }
    });
    Ok(())
}
