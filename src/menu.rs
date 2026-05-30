use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            EguiPrimaryContextPass,
            main_menu_ui.run_if(in_state(AppState::MainMenu)),
        );
    }
}

pub fn main_menu_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    ctx.set_style(style);

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.add_space(50.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("AP Physics C")
                    .size(36.0).strong()
                    .color(egui::Color32::from_rgb(200, 190, 255)),
            );
            ui.label(
                egui::RichText::new("Interactive Reference & Simulations")
                    .size(16.0)
                    .color(egui::Color32::from_rgb(100, 95, 150)),
            );
            ui.add_space(32.0);

            // ── Reference ──────────────────────────────────────────────────
            ui.label(egui::RichText::new("REFERENCE").size(12.0).italics()
                .color(egui::Color32::from_rgb(80, 75, 120)));
            ui.add_space(4.0);

            if ui.add(
                egui::Button::new(egui::RichText::new("[=]  Equation Reference").size(15.0))
                    .min_size(egui::vec2(300.0, 44.0))
                    .fill(egui::Color32::from_rgb(30, 28, 55)),
            ).clicked() {
                next_state.set(AppState::EquationsReference);
            }
            ui.label(egui::RichText::new("All AP Physics C equations -- Mechanics & E&M")
                .size(12.0).color(egui::Color32::from_rgb(80, 75, 120)));

            ui.add_space(28.0);

            // ── Simulations ────────────────────────────────────────────────
            ui.label(egui::RichText::new("SIMULATIONS").size(12.0).italics()
                .color(egui::Color32::from_rgb(80, 75, 120)));
            ui.add_space(4.0);

            // Store as tuples of owned values; iterate with index to avoid && double-ref issues
            let sims: [(& str, &str, AppState, egui::Color32); 5] = [
                ("[o]", "Projectile Motion",     AppState::SimKinematics, egui::Color32::from_rgb(79, 156, 249)),
                ("[F]", "Force & Dynamics",      AppState::SimForce,      egui::Color32::from_rgb(249, 123, 79)),
                ("[E]", "Energy & Springs",      AppState::SimEnergy,     egui::Color32::from_rgb(72, 199, 142)),
                ("[p]", "Momentum & Collisions", AppState::SimMomentum,   egui::Color32::from_rgb(255, 204, 77)),
                ("[@]", "Rotation & Torque",     AppState::SimRotation,   egui::Color32::from_rgb(171, 89, 236)),
            ];

            for (prefix, label, target, col) in sims {
                let btn = egui::Button::new(
                    egui::RichText::new(format!("{}  {}", prefix, label))
                        .size(14.0).color(col),
                )
                .min_size(egui::vec2(300.0, 40.0))
                .fill(col.gamma_multiply(0.12))
                .stroke(egui::Stroke::new(1.0, col.gamma_multiply(0.4)));

                if ui.add(btn).clicked() {
                    next_state.set(target);
                }
            }
        });
    });

    Ok(())
}
