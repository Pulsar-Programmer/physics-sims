//! Force & Dynamics simulation
//! F_net = ma, friction f_k = μN, incline N = mg·cosθ

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use crate::state::AppState;
use crate::AppCamera;
use super::{SimEntity, despawn_sim_entities, dark_style};

pub struct ForcePlugin;

impl Plugin for ForcePlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<ForceParams>()
            .init_resource::<ForceSimState>()
            .add_systems(OnEnter(AppState::SimForce), setup)
            .add_systems(OnExit(AppState::SimForce), despawn_sim_entities)
            .add_systems(Update, physics_tick.run_if(in_state(AppState::SimForce)))
            .add_systems(EguiPrimaryContextPass, ui.run_if(in_state(AppState::SimForce)));
    }
}

#[derive(Resource)]
pub struct ForceParams {
    pub mass: f32, pub angle: f32, pub mu_k: f32, pub f_push: f32, pub g: f32,
}
impl Default for ForceParams {
    fn default() -> Self { Self { mass: 5.0, angle: 20.0, mu_k: 0.3, f_push: 0.0, g: 9.8 } }
}

#[derive(Resource, Default)]
pub struct ForceSimState { pub running: bool, pub pos: f32, pub vel: f32 }

#[derive(Component)] struct Block;
#[derive(Component)] struct InclinePlane;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sim: ResMut<ForceSimState>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut cam_q: Query<&mut Transform, With<AppCamera>>,
) {
    *sim = ForceSimState::default();

    if let Ok(mut tf) = cam_q.single_mut() {
        *tf = Transform::from_xyz(0.0, 8.0, 18.0).looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::Y);
    }

    // Scene-wide ambient via the global resource (see kinematics::setup).
    ambient.brightness = 500.0;
    commands.spawn((
        DirectionalLight { illuminance: 8000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.3, 0.0)),
        SimEntity,
    ));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 20.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.08, 0.08, 0.12), ..default() })),
        SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(12.0, 0.3, 4.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.2, 0.2, 0.4), ..default() })),
        Transform::from_xyz(0.0, 1.5, 0.0).with_rotation(Quat::from_rotation_z(-20_f32.to_radians())),
        InclinePlane,
        SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.3, 0.2),
            emissive: LinearRgba::new(0.3, 0.1, 0.05, 1.0),
            ..default()
        })),
        Transform::from_xyz(-4.0, 4.2, 0.0),
        Block,
        SimEntity,
    ));
}

fn net_acceleration(p: &ForceParams) -> f32 {
    let theta = p.angle.to_radians();
    let n = p.mass * p.g * theta.cos();
    (p.mass * p.g * theta.sin() - p.mu_k * n + p.f_push) / p.mass
}

fn physics_tick(
    time: Res<Time>,
    params: Res<ForceParams>,
    mut sim: ResMut<ForceSimState>,
    mut block_q: Query<&mut Transform, (With<Block>, Without<InclinePlane>)>,
    mut incline_q: Query<&mut Transform, (With<InclinePlane>, Without<Block>)>,
) {
    if let Ok(mut tf) = incline_q.single_mut() {
        tf.rotation = Quat::from_rotation_z(-params.angle.to_radians());
    }
    if !sim.running { return; }

    let dt = time.delta_secs();
    sim.vel += net_acceleration(&params) * dt;
    sim.pos += sim.vel * dt;

    let theta = params.angle.to_radians();
    let pos_3d = Vec3::new(-4.0, 4.2, 0.0)
        + Vec3::new(theta.cos(), -theta.sin(), 0.0) * sim.pos;

    if pos_3d.y < 0.5 { sim.running = false; return; }

    if let Ok(mut tf) = block_q.single_mut() {
        tf.translation = pos_3d;
        tf.rotation = Quat::from_rotation_z(-params.angle.to_radians());
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut params: ResMut<ForceParams>,
    mut sim: ResMut<ForceSimState>,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    ctx.set_style(dark_style());

    let theta = params.angle.to_radians();
    let n = params.mass * params.g * theta.cos();
    let f_grav = params.mass * params.g * theta.sin();
    let f_fric = params.mu_k * n;
    let a = net_acceleration(&params);

    egui::SidePanel::left("force_panel").exact_width(290.0).show(ctx, |ui| {
        ui.add_space(8.0);
        if ui.button("<- Back to Problems").clicked() { next_state.set(AppState::ProblemsMenu); }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Force & Dynamics").size(18.0).strong()
            .color(egui::Color32::from_rgb(249, 123, 79)));
        ui.separator();
        ui.label(egui::RichText::new("Equations:").italics().color(egui::Color32::from_rgb(130, 120, 200)));
        ui.label("F_net = ma");
        ui.label("f_k = mu_k * N");
        ui.label("N = mg cos(θ)");
        ui.separator();
        ui.label(egui::RichText::new("Parameters:").strong());
        ui.label("Mass m (kg)");
        ui.add(egui::Slider::new(&mut params.mass, 0.5..=20.0).suffix(" kg"));
        ui.label("Incline angle θ (deg)");
        ui.add(egui::Slider::new(&mut params.angle, 0.0..=60.0).suffix("°"));
        ui.label("Kinetic friction μk");
        ui.add(egui::Slider::new(&mut params.mu_k, 0.0..=0.9));
        ui.label("Push force (N, down slope)");
        ui.add(egui::Slider::new(&mut params.f_push, 0.0..=50.0).suffix(" N"));
        ui.label("Gravity g (m/s²)");
        ui.add(egui::Slider::new(&mut params.g, 1.0..=25.0).suffix(" m/s²"));
        ui.separator();
        ui.label(egui::RichText::new("Live Forces:").strong());
        ui.label(format!("Normal N = {:.1} N", n));
        ui.label(format!("Gravity along slope = {:.1} N", f_grav));
        ui.label(format!("Kinetic friction = {:.1} N", f_fric));
        ui.label(format!("Net acceleration a = {:.2} m/s²", a));
        ui.label(format!("Velocity = {:.2} m/s", sim.vel));
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new(if sim.running { "Pause" } else { "Release!" }).size(14.0)).clicked() {
                sim.running = !sim.running;
            }
            if ui.button("Reset").clicked() { sim.running = false; sim.pos = 0.0; sim.vel = 0.0; }
        });
    });
    Ok(())
}
