//! Projectile Motion simulation
//! Equations: x(t)=v₀cosθ·t   y(t)=v₀sinθ·t - ½gt²   R=v₀²sin2θ/g

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use crate::state::AppState;
use crate::AppCamera;
use super::{SimEntity, despawn_sim_entities, dark_style};

pub struct KinematicsPlugin;

impl Plugin for KinematicsPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<KinematicsParams>()
            .init_resource::<KinematicsState>()
            .add_systems(OnEnter(AppState::SimKinematics), setup)
            .add_systems(OnExit(AppState::SimKinematics), despawn_sim_entities)
            .add_systems(Update, physics_tick.run_if(in_state(AppState::SimKinematics)))
            .add_systems(EguiPrimaryContextPass, ui.run_if(in_state(AppState::SimKinematics)));
    }
}

#[derive(Resource)]
pub struct KinematicsParams {
    pub v0:    f32,
    pub angle: f32,
    pub g:     f32,
    pub y0:    f32,
}
impl Default for KinematicsParams {
    fn default() -> Self { Self { v0: 20.0, angle: 45.0, g: 9.8, y0: 0.0 } }
}

#[derive(Resource, Default)]
pub struct KinematicsState {
    pub running: bool,
    pub t:       f32,
    pub trail:   Vec<Vec3>,
}

#[derive(Component)]
struct Projectile;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sim: ResMut<KinematicsState>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut cam_q: Query<&mut Transform, With<AppCamera>>,
) {
    *sim = KinematicsState::default();

    // Reposition the persistent camera for this scene
    if let Ok(mut tf) = cam_q.single_mut() {
        *tf = Transform::from_xyz(40.0, 18.0, 40.0)
            .looking_at(Vec3::new(20.0, 5.0, 0.0), Vec3::Y);
    }

    // Scene-wide ambient — set the global resource rather than spawning a
    // standalone `AmbientLight` (which in Bevy 0.18 `#[require(Camera)]`s and
    // would create a bare camera entity with no render graph).
    ambient.brightness = 600.0;
    commands.spawn((
        DirectionalLight { illuminance: 8000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
        SimEntity,
    ));

    // Ground plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(120.0, 30.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.12, 0.08),
            ..default()
        })),
        Transform::default(),
        SimEntity,
    ));

    // Grid lines every 10 m
    for i in 0..=10 {
        let x = i as f32 * 10.0;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.1, 0.05, 30.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.3, 0.5, 0.3, 0.5),
                ..default()
            })),
            Transform::from_xyz(x, 0.01, 0.0),
            SimEntity,
        ));
    }

    // Projectile sphere
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.5).mesh().uv(16, 8))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.5, 0.1),
            emissive: LinearRgba::new(0.4, 0.2, 0.05, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.5, 0.0),
        Projectile,
        SimEntity,
    ));
}

fn physics_tick(
    time: Res<Time>,
    params: Res<KinematicsParams>,
    mut sim: ResMut<KinematicsState>,
    mut proj_q: Query<&mut Transform, With<Projectile>>,
) {
    if !sim.running { return; }

    sim.t += time.delta_secs();
    let t = sim.t;
    let theta = params.angle.to_radians();
    let x = params.v0 * theta.cos() * t;
    let y = params.y0 + params.v0 * theta.sin() * t - 0.5 * params.g * t * t;

    if y < 0.0 { sim.running = false; sim.t = 0.0; return; }

    if let Ok(mut tf) = proj_q.single_mut() {
        tf.translation = Vec3::new(x, y.max(0.5), 0.0);
    }
    if sim.trail.len() < 800 {
        sim.trail.push(Vec3::new(x, y.max(0.0), 0.0));
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut params: ResMut<KinematicsParams>,
    mut sim: ResMut<KinematicsState>,
    mut proj_q: Query<&mut Transform, With<Projectile>>,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    ctx.set_style(dark_style());

    let range = params.v0.powi(2) * (2.0 * params.angle.to_radians()).sin() / params.g;
    let t_flight = 2.0 * params.v0 * params.angle.to_radians().sin() / params.g;
    let h_max = params.y0 + (params.v0 * params.angle.to_radians().sin()).powi(2) / (2.0 * params.g);

    egui::SidePanel::left("kin_panel").exact_width(280.0).show(ctx, |ui| {
        ui.add_space(8.0);
        if ui.button("<- Back to Problems").clicked() { next_state.set(AppState::ProblemsMenu); }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Projectile Motion").size(18.0).strong()
            .color(egui::Color32::from_rgb(79, 156, 249)));
        ui.separator();
        ui.label(egui::RichText::new("Equations:").italics().color(egui::Color32::from_rgb(130, 120, 200)));
        ui.label("x(t) = v0 cos(θ) · t");
        ui.label("y(t) = y0 + v0 sin(θ) · t - ½g·t²");
        ui.label("R = v0² sin(2θ) / g");
        ui.separator();
        ui.label(egui::RichText::new("Parameters:").strong());
        ui.label("Initial Speed v0 (m/s)");
        ui.add(egui::Slider::new(&mut params.v0, 1.0..=60.0).suffix(" m/s"));
        ui.label("Launch Angle θ (deg)");
        ui.add(egui::Slider::new(&mut params.angle, 1.0..=89.0).suffix("°"));
        ui.label("Gravity g (m/s²)");
        ui.add(egui::Slider::new(&mut params.g, 1.0..=25.0).suffix(" m/s²"));
        ui.label("Launch Height y0 (m)");
        ui.add(egui::Slider::new(&mut params.y0, 0.0..=20.0).suffix(" m"));
        ui.separator();
        ui.label(egui::RichText::new("Live Results:").strong());
        ui.label(format!("Range R = {:.1} m", range));
        ui.label(format!("Flight time = {:.2} s", t_flight));
        ui.label(format!("Max height = {:.1} m", h_max));
        if sim.running { ui.label(format!("t = {:.2} s", sim.t)); }
        ui.separator();
        ui.horizontal(|ui| {
            let lbl = if sim.running { "Pause" } else { "Launch!" };
            if ui.button(egui::RichText::new(lbl).size(14.0)).clicked() {
                if sim.running {
                    sim.running = false;
                } else {
                    sim.running = true; sim.t = 0.0; sim.trail.clear();
                    if let Ok(mut tf) = proj_q.single_mut() {
                        tf.translation = Vec3::new(0.0, params.y0.max(0.5), 0.0);
                    }
                }
            }
            if ui.button("Reset").clicked() {
                sim.running = false; sim.t = 0.0; sim.trail.clear();
                if let Ok(mut tf) = proj_q.single_mut() {
                    tf.translation = Vec3::new(0.0, params.y0.max(0.5), 0.0);
                }
            }
        });
    });
    Ok(())
}
