use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;

pub struct ProblemsMenuPlugin;

impl Plugin for ProblemsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            EguiPrimaryContextPass,
            problems_menu_ui.run_if(in_state(AppState::ProblemsMenu)),
        );
    }
}

pub fn problems_menu_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    // Keyboard shortcuts — the bracketed glyph on each row is its key.
    if !ctx.wants_keyboard_input() {
        if crate::shortcuts::typed(ctx, "o") { next_state.set(AppState::SimKinematics); }
        if crate::shortcuts::typed(ctx, "f") { next_state.set(AppState::SimForce); }
        if crate::shortcuts::typed(ctx, "e") { next_state.set(AppState::SimEnergy); }
        if crate::shortcuts::typed(ctx, "p") { next_state.set(AppState::SimMomentum); }
        if crate::shortcuts::typed(ctx, "@") { next_state.set(AppState::SimRotation); }
    }

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    ctx.set_style(style);

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("<- Menu").clicked() {
                next_state.set(AppState::MainMenu);
            }
            ui.add_space(12.0);
            ui.heading(
                egui::RichText::new("Problems & Simulations")
                    .size(20.0)
                    .color(egui::Color32::from_rgb(200, 190, 255)),
            );
        });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(16.0);

        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Pick a topic to explore its interactive simulation")
                    .size(13.0)
                    .color(egui::Color32::from_rgb(100, 95, 150)),
            );
            ui.add_space(20.0);

            // (prefix, label, description, target state, accent color)
            let sims: [(&str, &str, &str, AppState, egui::Color32); 5] = [
                ("[o]", "Projectile Motion",     "Kinematics in two dimensions",        AppState::SimKinematics, egui::Color32::from_rgb(79, 156, 249)),
                ("[F]", "Force & Dynamics",      "Newton's laws & free-body analysis",  AppState::SimForce,      egui::Color32::from_rgb(249, 123, 79)),
                ("[E]", "Energy & Springs",      "Work, energy & elastic potential",    AppState::SimEnergy,     egui::Color32::from_rgb(72, 199, 142)),
                ("[p]", "Momentum & Collisions", "Conservation & impulse",              AppState::SimMomentum,   egui::Color32::from_rgb(255, 204, 77)),
                ("[@]", "Rotation & Torque",     "Angular motion & rotational dynamics", AppState::SimRotation,  egui::Color32::from_rgb(171, 89, 236)),
            ];

            for (prefix, label, desc, target, col) in sims {
                let btn = egui::Button::new(
                    egui::RichText::new(format!("{}  {}", prefix, label))
                        .size(15.0).color(col),
                )
                .min_size(egui::vec2(340.0, 44.0))
                .fill(col.gamma_multiply(0.12))
                .stroke(egui::Stroke::new(1.0, col.gamma_multiply(0.4)));

                if ui.add(btn).clicked() {
                    next_state.set(target);
                }
                ui.label(egui::RichText::new(desc)
                    .size(11.5).color(egui::Color32::from_rgb(90, 85, 130)));
                ui.add_space(10.0);
            }
        });
    });

    Ok(())
}
