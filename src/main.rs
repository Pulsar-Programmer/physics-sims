use bevy::prelude::*;
use bevy_egui::{EguiGlobalSettings, EguiPlugin, PrimaryEguiContext};

mod state;
mod shortcuts;
mod menu;
mod problems;
mod equations;
mod simulations;

use simulations::{
    projectile_lab::ProjectileLabPlugin,
    electrostatics::ElectrostaticsLabPlugin,
    oscillations::OscillationsLabPlugin,
    kinematics::KinematicsPlugin,
    force::ForcePlugin,
    atwood::AtwoodLabPlugin,
    ramp::RampLabPlugin,
    blocks::BlocksLabPlugin,
    energy::EnergyPlugin,
    energy_ramp::EnergyRampPlugin,
    spring_launch::SpringLaunchPlugin,
    momentum::MomentumPlugin,
    rotation::RotationPlugin,
    rolling_torque::RollingTorquePlugin,
    inertia_cm::InertiaCmPlugin,
    angular_lab::AngularLabPlugin,
    orbit::OrbitLabPlugin,
    continuous_charge::ContinuousChargePlugin,
    gauss::GaussLabPlugin,
    potential::PotentialLabPlugin,
    capacitor::CapacitorLabPlugin,
    cap_network::CapNetworkPlugin,
    circuits::CircuitsLabPlugin,
    mag_charges::MagChargesPlugin,
    mag_currents::MagCurrentsPlugin,
    inductors::InductorsLabPlugin,
};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "AP Physics C — Interactive Reference".to_string(),
                    canvas: Some("#bevy".to_string()),
                    fit_canvas_to_parent: true,
                    // true so drags/scrolls on the canvas stay in the app instead of
                    // panning/selecting the surrounding web page.
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_plugins(EguiPlugin::default())
        // We spawn our own primary-context camera (`spawn_primary_camera`), so
        // disable bevy_egui's auto-creation. Must be set before its PreStartup /
        // PreUpdate `setup_primary_egui_context_system` runs — otherwise it tags a
        // *second* PrimaryEguiContext onto another camera entity, which surfaces as
        // a "Camera without render graph" warning and panics `ctx_mut()`
        // ("Multiple entities fit the query").
        .insert_resource(EguiGlobalSettings {
            auto_create_primary_context: false,
            ..default()
        })
        .init_state::<state::AppState>()
        .add_plugins(menu::MainMenuPlugin)
        .add_plugins(problems::ProblemsMenuPlugin)
        .add_plugins(equations::EquationsPlugin)
        .add_plugins(ProjectileLabPlugin)
        .add_plugins(ElectrostaticsLabPlugin)
        .add_plugins(OscillationsLabPlugin)
        .add_plugins(KinematicsPlugin)
        .add_plugins(ForcePlugin)
        .add_plugins(AtwoodLabPlugin)
        .add_plugins(RampLabPlugin)
        .add_plugins(BlocksLabPlugin)
        .add_plugins(EnergyPlugin)
        .add_plugins(EnergyRampPlugin)
        .add_plugins(SpringLaunchPlugin)
        .add_plugins(MomentumPlugin)
        .add_plugins(RotationPlugin)
        .add_plugins(RollingTorquePlugin)
        .add_plugins(InertiaCmPlugin)
        .add_plugins(AngularLabPlugin)
        .add_plugins(OrbitLabPlugin)
        .add_plugins(ContinuousChargePlugin)
        .add_plugins(GaussLabPlugin)
        .add_plugins(PotentialLabPlugin)
        .add_plugins(CapacitorLabPlugin)
        .add_plugins(CapNetworkPlugin)
        .add_plugins(CircuitsLabPlugin)
        .add_plugins(MagChargesPlugin)
        .add_plugins(MagCurrentsPlugin)
        .add_plugins(InductorsLabPlugin)
        // One persistent Camera3d tagged PrimaryEguiContext.
        // bevy_egui 0.39 attaches its context to this specific camera.
        // All screens — menu, equations, and every sim — share it.
        // Sims update its Transform on OnEnter; it is never despawned.
        .add_systems(Startup, spawn_primary_camera)
        .run();
}

/// Marker so systems can query the one persistent app camera.
#[derive(Component)]
pub struct AppCamera;

fn spawn_primary_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        PrimaryEguiContext,
        AppCamera,
    ));
}
