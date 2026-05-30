//! Momentum / Collisions simulation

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
#[derive(Clone, PartialEq)]
pub enum CollisionType { Elastic, Inelastic }
impl Default for MomentumParams {
    fn default() -> Self { Self { m1: 3.0, m2: 2.0, v1_init: 8.0, v2_init: 0.0, collision_type: CollisionType::Elastic } }
}

#[derive(Resource)]
pub struct MomentumSimState {
    pub running: bool, pub collided: bool,
    pub x1: f32, pub x2: f32, pub v1: f32, pub v2: f32,
}
impl Default for MomentumSimState {
    fn default() -> Self { Self { running: false, collided: false, x1: -8.0, x2: 4.0, v1: 8.0, v2: 0.0 } }
}

#[derive(Component)] struct Ball1;
#[derive(Component)] struct Ball2;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    params: Res<MomentumParams>,
    mut sim: ResMut<MomentumSimState>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut cam_q: Query<&mut Transform, With<AppCamera>>,
) {
    sim.x1 = -8.0; sim.x2 = 4.0;
    sim.v1 = params.v1_init; sim.v2 = params.v2_init;
    sim.running = false; sim.collided = false;

    if let Ok(mut tf) = cam_q.single_mut() {
        *tf = Transform::from_xyz(0.0, 8.0, 20.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }

    // Scene-wide ambient via the global resource (see kinematics::setup).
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

    let r1 = (params.m1 / 3.0).cbrt().clamp(0.5, 2.0);
    let r2 = (params.m2 / 3.0).cbrt().clamp(0.5, 2.0);

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(r1).mesh().uv(20, 10))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.5, 1.0),
            emissive: LinearRgba::new(0.1, 0.25, 0.5, 1.0),
            ..default()
        })),
        Transform::from_xyz(-8.0, r1, 0.0),
        Ball1, SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(r2).mesh().uv(20, 10))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.4, 0.2),
            emissive: LinearRgba::new(0.5, 0.2, 0.1, 1.0),
            ..default()
        })),
        Transform::from_xyz(4.0, r2, 0.0),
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
    if !sim.running { return; }
    let dt = time.delta_secs();
    let r1 = (params.m1 / 3.0_f32).cbrt().clamp(0.5, 2.0);
    let r2 = (params.m2 / 3.0_f32).cbrt().clamp(0.5, 2.0);
    sim.x1 += sim.v1 * dt;
    sim.x2 += sim.v2 * dt;

    if !sim.collided && (sim.x1 + r1) >= (sim.x2 - r2) {
        sim.collided = true;
        match params.collision_type {
            CollisionType::Elastic => {
                let (m1, m2, v1, v2) = (params.m1, params.m2, sim.v1, sim.v2);
                sim.v1 = ((m1 - m2) * v1 + 2.0 * m2 * v2) / (m1 + m2);
                sim.v2 = ((m2 - m1) * v2 + 2.0 * m1 * v1) / (m1 + m2);
            }
            CollisionType::Inelastic => {
                let v = (params.m1 * sim.v1 + params.m2 * sim.v2) / (params.m1 + params.m2);
                sim.v1 = v; sim.v2 = v;
            }
        }
    }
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

    let p_before = params.m1 * params.v1_init + params.m2 * params.v2_init;
    let p_now = params.m1 * sim.v1 + params.m2 * sim.v2;

    egui::SidePanel::left("mom_panel").exact_width(290.0).show(ctx, |ui| {
        ui.add_space(8.0);
        if ui.button("<- Back to Problems").clicked() { next_state.set(AppState::ProblemsMenu); }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Momentum & Collisions").size(17.0).strong()
            .color(egui::Color32::from_rgb(255, 204, 77)));
        ui.separator();
        ui.label(egui::RichText::new("Equations:").italics().color(egui::Color32::from_rgb(130, 120, 200)));
        ui.label("p = mv");
        ui.label("Elastic: v1'=(m1-m2)v1/(m1+m2)+2m2v2/(m1+m2)");
        ui.label("Inelastic: v' = (m1v1+m2v2)/(m1+m2)");
        ui.separator();
        ui.label(egui::RichText::new("Parameters:").strong());
        ui.label("Mass 1 m1 (kg)");
        ui.add(egui::Slider::new(&mut params.m1, 0.5..=10.0).suffix(" kg"));
        ui.label("Mass 2 m2 (kg)");
        ui.add(egui::Slider::new(&mut params.m2, 0.5..=10.0).suffix(" kg"));
        ui.label("Velocity 1 v1 (m/s)");
        ui.add(egui::Slider::new(&mut params.v1_init, -15.0..=15.0).suffix(" m/s"));
        ui.label("Velocity 2 v2 (m/s)");
        ui.add(egui::Slider::new(&mut params.v2_init, -15.0..=15.0).suffix(" m/s"));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Collision:");
            if ui.selectable_label(params.collision_type == CollisionType::Elastic, "Elastic").clicked() {
                params.collision_type = CollisionType::Elastic;
            }
            if ui.selectable_label(params.collision_type == CollisionType::Inelastic, "Inelastic").clicked() {
                params.collision_type = CollisionType::Inelastic;
            }
        });
        ui.separator();
        ui.label(egui::RichText::new("Live Momentum:").strong());
        ui.label(format!("p_initial = {:.2} kg·m/s", p_before));
        ui.label(format!("p_current = {:.2} kg·m/s", p_now));
        ui.label(format!("v1 = {:.2} m/s", sim.v1));
        ui.label(format!("v2 = {:.2} m/s", sim.v2));
        if sim.collided {
            ui.label(egui::RichText::new("-- Collision occurred! --")
                .color(egui::Color32::from_rgb(255, 204, 77)));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new(if sim.running { "Pause" } else { "Launch!" }).size(14.0)).clicked() {
                sim.running = !sim.running;
            }
            if ui.button("Reset").clicked() {
                sim.running = false; sim.collided = false;
                sim.x1 = -8.0; sim.x2 = 4.0;
                sim.v1 = params.v1_init; sim.v2 = params.v2_init;
            }
        });
    });
    Ok(())
}
