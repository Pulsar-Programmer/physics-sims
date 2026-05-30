use bevy::prelude::*;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};

mod state;
mod menu;
mod equations;
mod simulations;

use simulations::{
    kinematics::KinematicsPlugin,
    force::ForcePlugin,
    energy::EnergyPlugin,
    momentum::MomentumPlugin,
    rotation::RotationPlugin,
};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "AP Physics C — Interactive Reference".to_string(),
                    canvas: Some("#bevy".to_string()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_plugins(EguiPlugin::default())
        .init_state::<state::AppState>()
        .add_plugins(menu::MainMenuPlugin)
        .add_plugins(equations::EquationsPlugin)
        .add_plugins(KinematicsPlugin)
        .add_plugins(ForcePlugin)
        .add_plugins(EnergyPlugin)
        .add_plugins(MomentumPlugin)
        .add_plugins(RotationPlugin)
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
