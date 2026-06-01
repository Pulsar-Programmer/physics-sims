pub mod expr;
pub mod plot2d;
pub mod projectile_lab;
pub mod electrostatics;
pub mod kinematics;
pub mod force;
pub mod energy;
pub mod momentum;
pub mod rotation;
pub mod oscillations;

use bevy::prelude::*;

/// Marker to despawn all simulation entities when leaving a sim state.
#[derive(Component)]
pub struct SimEntity;

/// Despawn all SimEntity components — called on_exit for every sim state.
pub fn despawn_sim_entities(mut commands: Commands, query: Query<Entity, With<SimEntity>>) {
    for e in &query {
        commands.entity(e).despawn();
    }
}

/// Shared egui style helper — returns a dark panel fill style.
pub fn dark_style() -> bevy_egui::egui::Style {
    let mut style = bevy_egui::egui::Style::default();
    style.visuals.panel_fill          = bevy_egui::egui::Color32::from_rgba_premultiplied(13, 13, 20, 220);
    style.visuals.window_fill         = bevy_egui::egui::Color32::from_rgb(18, 16, 32);
    style.visuals.override_text_color = Some(bevy_egui::egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing        = bevy_egui::egui::vec2(8.0, 6.0);
    style
}
