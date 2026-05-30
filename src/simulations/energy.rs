//! Energy Conservation simulation — spring-mass oscillator
//! E = ½mv² + ½kx²    F = -kx    ω = sqrt(k/m)

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};
use crate::state::AppState;
use crate::AppCamera;
use super::{SimEntity, despawn_sim_entities, dark_style};

pub struct EnergyPlugin;

impl Plugin for EnergyPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<EnergyParams>()
            .init_resource::<EnergySimState>()
            .add_systems(OnEnter(AppState::SimEnergy), setup)
            .add_systems(OnExit(AppState::SimEnergy), despawn_sim_entities)
            .add_systems(Update, physics_tick.run_if(in_state(AppState::SimEnergy)))
            .add_systems(EguiPrimaryContextPass, ui.run_if(in_state(AppState::SimEnergy)));
    }
}

#[derive(Resource)]
pub struct EnergyParams { pub mass: f32, pub k: f32, pub x0: f32, pub damping: f32 }
impl Default for EnergyParams {
    fn default() -> Self { Self { mass: 2.0, k: 10.0, x0: 3.0, damping: 0.0 } }
}

#[derive(Resource)]
pub struct EnergySimState { pub running: bool, pub x: f32, pub v: f32 }
impl Default for EnergySimState {
    fn default() -> Self { Self { running: false, x: 3.0, v: 0.0 } }
}

#[derive(Component)] struct MassBlock;
#[derive(Component)] struct SpringMesh;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    params: Res<EnergyParams>,
    mut sim: ResMut<EnergySimState>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut cam_q: Query<&mut Transform, With<AppCamera>>,
) {
    sim.x = params.x0; sim.v = 0.0; sim.running = false;

    if let Ok(mut tf) = cam_q.single_mut() {
        *tf = Transform::from_xyz(0.0, 6.0, 16.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }

    // Scene-wide ambient via the global resource (see kinematics::setup).
    ambient.brightness = 500.0;
    commands.spawn((
        DirectionalLight { illuminance: 8000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.5, 0.0)),
        SimEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 10.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.07, 0.07, 0.12), ..default() })),
        SimEntity,
    ));
    // Wall anchor
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.5, 3.0, 3.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.3, 0.3, 0.5), ..default() })),
        Transform::from_xyz(-6.0, 1.5, 0.0),
        SimEntity,
    ));
    // Spring
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 0.4, 0.4))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.6, 0.8, 0.3), ..default() })),
        Transform::from_xyz(-6.0 + params.x0 / 2.0, 1.0, 0.0)
            .with_scale(Vec3::new(params.x0, 1.0, 1.0)),
        SpringMesh,
        SimEntity,
    ));
    // Mass block
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.2, 1.2, 1.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.6, 1.0),
            emissive: LinearRgba::new(0.1, 0.3, 0.5, 1.0),
            ..default()
        })),
        Transform::from_xyz(params.x0 - 5.4, 0.6, 0.0),
        MassBlock,
        SimEntity,
    ));
    // Equilibrium marker
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.05, 2.0, 3.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 0.0, 0.4),
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::from_xyz(-5.4, 1.0, 0.0),
        SimEntity,
    ));
}

fn physics_tick(
    time: Res<Time>,
    params: Res<EnergyParams>,
    mut sim: ResMut<EnergySimState>,
    mut block_q: Query<&mut Transform, (With<MassBlock>, Without<SpringMesh>)>,
    mut spring_q: Query<&mut Transform, (With<SpringMesh>, Without<MassBlock>)>,
) {
    if !sim.running { return; }
    let dt = time.delta_secs();
    let a = (-params.k * sim.x - params.damping * sim.v) / params.mass;
    sim.v += a * dt;
    sim.x += sim.v * dt;

    if let Ok(mut tf) = block_q.single_mut() { tf.translation.x = sim.x - 5.4; }
    let spring_len = (sim.x + 0.6).max(0.1);
    if let Ok(mut tf) = spring_q.single_mut() {
        tf.translation.x = -6.0 + spring_len / 2.0;
        tf.scale.x = spring_len;
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut params: ResMut<EnergyParams>,
    mut sim: ResMut<EnergySimState>,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    ctx.set_style(dark_style());

    let omega = (params.k / params.mass).sqrt();
    let period = 2.0 * std::f32::consts::PI / omega;
    let ke = 0.5 * params.mass * sim.v * sim.v;
    let pe = 0.5 * params.k * sim.x * sim.x;
    let e_max = 0.5 * params.k * params.x0 * params.x0;

    egui::SidePanel::left("energy_panel").exact_width(290.0).show(ctx, |ui| {
        ui.add_space(8.0);
        if ui.button("<- Back to Problems").clicked() { next_state.set(AppState::ProblemsMenu); }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("Energy Conservation").size(18.0).strong()
            .color(egui::Color32::from_rgb(72, 199, 142)));
        ui.separator();
        ui.label(egui::RichText::new("Equations:").italics().color(egui::Color32::from_rgb(130, 120, 200)));
        ui.label("F = -kx  (Hooke's Law)");
        ui.label("KE = ½mv²   PE = ½kx²");
        ui.label("omega = sqrt(k/m)   T = 2π/ω");
        ui.separator();
        ui.label(egui::RichText::new("Parameters:").strong());
        ui.label("Mass m (kg)");
        ui.add(egui::Slider::new(&mut params.mass, 0.5..=10.0).suffix(" kg"));
        ui.label("Spring constant k (N/m)");
        ui.add(egui::Slider::new(&mut params.k, 1.0..=50.0).suffix(" N/m"));
        ui.label("Initial displacement x0 (m)");
        ui.add(egui::Slider::new(&mut params.x0, 0.5..=5.0).suffix(" m"));
        ui.label("Damping b (kg/s)");
        ui.add(egui::Slider::new(&mut params.damping, 0.0..=3.0).suffix(" kg/s"));
        ui.separator();
        ui.label(egui::RichText::new("Live Energy:").strong());
        ui.label(format!("omega = {:.2} rad/s", omega));
        ui.label(format!("Period T = {:.2} s", period));
        ui.label(format!("x = {:.3} m", sim.x));
        ui.label(format!("KE = {:.2} J", ke));
        ui.label(format!("PE = {:.2} J", pe));
        ui.label(format!("Total E = {:.2} J", ke + pe));

        if e_max > 0.0 {
            let bar_w = ui.available_width() - 10.0;
            ui.label("KE (blue) / PE (green):");
            let (rect, _) = ui.allocate_exact_size(egui::vec2(bar_w, 14.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 3.0, egui::Color32::from_rgb(30, 30, 50));
            ui.painter().rect_filled(
                egui::Rect::from_min_size(rect.min, egui::vec2(bar_w * (ke / e_max).clamp(0.0, 1.0), 14.0)),
                3.0, egui::Color32::from_rgb(60, 120, 220),
            );
            let (rect2, _) = ui.allocate_exact_size(egui::vec2(bar_w, 14.0), egui::Sense::hover());
            ui.painter().rect_filled(rect2, 3.0, egui::Color32::from_rgb(30, 30, 50));
            ui.painter().rect_filled(
                egui::Rect::from_min_size(rect2.min, egui::vec2(bar_w * (pe / e_max).clamp(0.0, 1.0), 14.0)),
                3.0, egui::Color32::from_rgb(72, 199, 142),
            );
        }

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new(if sim.running { "Pause" } else { "Oscillate!" }).size(14.0)).clicked() {
                if !sim.running { sim.x = params.x0; sim.v = 0.0; }
                sim.running = !sim.running;
            }
            if ui.button("Reset").clicked() { sim.running = false; sim.x = params.x0; sim.v = 0.0; }
        });
    });
    Ok(())
}
