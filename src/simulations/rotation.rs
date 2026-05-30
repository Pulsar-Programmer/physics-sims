//! Rotation simulation — torque, angular momentum, moment of inertia

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use crate::state::AppState;
use crate::AppCamera;
use super::{SimEntity, despawn_sim_entities, dark_style};

pub struct RotationPlugin;

impl Plugin for RotationPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<RotationParams>()
            .init_resource::<RotationSimState>()
            .add_systems(OnEnter(AppState::SimRotation), setup)
            .add_systems(OnExit(AppState::SimRotation), despawn_sim_entities)
            .add_systems(Update, physics_tick.run_if(in_state(AppState::SimRotation)))
            .add_systems(EguiPrimaryContextPass, ui.run_if(in_state(AppState::SimRotation)));
    }
}

#[derive(Resource)]
pub struct RotationParams {
    pub mass: f32, pub radius: f32, pub torque: f32, pub damping: f32, pub shape: DiskShape,
}
#[derive(Clone, PartialEq)]
pub enum DiskShape { SolidDisk, Ring, Rod }
impl Default for RotationParams {
    fn default() -> Self { Self { mass: 4.0, radius: 2.0, torque: 5.0, damping: 0.0, shape: DiskShape::SolidDisk } }
}

fn moment_of_inertia(p: &RotationParams) -> f32 {
    match p.shape {
        DiskShape::SolidDisk => 0.5 * p.mass * p.radius * p.radius,
        DiskShape::Ring      => p.mass * p.radius * p.radius,
        DiskShape::Rod       => (1.0 / 12.0) * p.mass * (2.0 * p.radius).powi(2),
    }
}

#[derive(Resource, Default)]
pub struct RotationSimState { pub running: bool, pub angle: f32, pub omega: f32 }

#[derive(Component)] struct Rotor;
#[derive(Component)] struct TorqueArm;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sim: ResMut<RotationSimState>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut cam_q: Query<&mut Transform, With<AppCamera>>,
) {
    *sim = RotationSimState::default();

    if let Ok(mut tf) = cam_q.single_mut() {
        *tf = Transform::from_xyz(0.0, 10.0, 16.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }

    // Scene-wide ambient via the global resource (see kinematics::setup).
    ambient.brightness = 500.0;
    commands.spawn((
        DirectionalLight { illuminance: 8000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.3, 0.0)),
        SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(20.0, 20.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.07, 0.07, 0.12), ..default() })),
        SimEntity,
    ));
    // Axle
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.15, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.4, 0.4, 0.5), ..default() })),
        Transform::from_xyz(0.0, 0.5, 0.0),
        SimEntity,
    ));
    // Disk
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(2.0, 0.3))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.3, 0.9),
            emissive: LinearRgba::new(0.2, 0.1, 0.4, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 1.15, 0.0),
        Rotor, SimEntity,
    ));
    // Torque arm
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 0.15, 0.3))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.6, 0.1),
            emissive: LinearRgba::new(0.4, 0.2, 0.05, 1.0),
            ..default()
        })),
        Transform::from_xyz(1.0, 1.35, 0.0),
        TorqueArm, SimEntity,
    ));
}

fn physics_tick(
    time: Res<Time>,
    params: Res<RotationParams>,
    mut sim: ResMut<RotationSimState>,
    mut rotor_q: Query<&mut Transform, (With<Rotor>, Without<TorqueArm>)>,
    mut arm_q: Query<&mut Transform, (With<TorqueArm>, Without<Rotor>)>,
) {
    if !sim.running { return; }
    let dt = time.delta_secs();
    let i = moment_of_inertia(&params);
    sim.omega += (params.torque - params.damping * sim.omega) / i * dt;
    sim.angle += sim.omega * dt;

    let rot = Quat::from_rotation_y(sim.angle);
    if let Ok(mut tf) = rotor_q.single_mut() { tf.rotation = rot; }
    if let Ok(mut tf) = arm_q.single_mut() {
        let r = params.radius / 2.0;
        tf.translation = Vec3::new(sim.angle.cos() * r, 1.35, -sim.angle.sin() * r);
        tf.rotation = rot;
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut params: ResMut<RotationParams>,
    mut sim: ResMut<RotationSimState>,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    ctx.set_style(dark_style());

    let i = moment_of_inertia(&params);
    let alpha = if i > 0.0 { params.torque / i } else { 0.0 };
    let l = i * sim.omega;

    egui::SidePanel::left("rot_panel").exact_width(290.0).show(ctx, |ui| {
        ui.add_space(8.0);
        if ui.button("<- Back to Problems").clicked() { next_state.set(AppState::ProblemsMenu); }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Rotation & Torque").size(18.0).strong()
            .color(egui::Color32::from_rgb(171, 89, 236)));
        ui.separator();
        ui.label(egui::RichText::new("Equations:").italics().color(egui::Color32::from_rgb(130, 120, 200)));
        ui.label("tau = I * alpha");
        ui.label("L = I * omega");
        ui.label("I_disk = ½mr²   I_ring = mr²");
        ui.label("I_rod = (1/12)mL²");
        ui.separator();
        ui.label(egui::RichText::new("Parameters:").strong());
        ui.label("Mass m (kg)");
        ui.add(egui::Slider::new(&mut params.mass, 0.5..=10.0).suffix(" kg"));
        ui.label("Radius r (m)");
        ui.add(egui::Slider::new(&mut params.radius, 0.5..=3.0).suffix(" m"));
        ui.label("Applied Torque tau (N·m)");
        ui.add(egui::Slider::new(&mut params.torque, -20.0..=20.0).suffix(" N·m"));
        ui.label("Angular damping");
        ui.add(egui::Slider::new(&mut params.damping, 0.0..=2.0));
        ui.add_space(4.0);
        ui.label("Shape:");
        ui.horizontal(|ui| {
            if ui.selectable_label(params.shape == DiskShape::SolidDisk, "Disk").clicked() { params.shape = DiskShape::SolidDisk; }
            if ui.selectable_label(params.shape == DiskShape::Ring, "Ring").clicked() { params.shape = DiskShape::Ring; }
            if ui.selectable_label(params.shape == DiskShape::Rod, "Rod").clicked() { params.shape = DiskShape::Rod; }
        });
        ui.separator();
        ui.label(egui::RichText::new("Live Values:").strong());
        ui.label(format!("I = {:.3} kg·m²", i));
        ui.label(format!("alpha = {:.3} rad/s²", alpha));
        ui.label(format!("omega = {:.3} rad/s", sim.omega));
        ui.label(format!("L = {:.3} kg·m²/s", l));
        ui.label(format!("angle = {:.2} rad ({:.1}°)", sim.angle, sim.angle.to_degrees()));
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new(if sim.running { "Pause" } else { "Spin!" }).size(14.0)).clicked() {
                sim.running = !sim.running;
            }
            if ui.button("Reset").clicked() { sim.running = false; sim.angle = 0.0; sim.omega = 0.0; }
        });
    });
    Ok(())
}
