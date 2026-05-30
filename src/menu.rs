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

    // Keyboard shortcuts — the bracketed glyphs in the buttons are the keys.
    if !ctx.wants_keyboard_input() {
        if crate::shortcuts::typed(ctx, "=") { next_state.set(AppState::EquationsReference); }
        if crate::shortcuts::typed(ctx, ">") { next_state.set(AppState::ProblemsMenu); }
        // [N] Interactive Notes is coming soon — no shortcut yet.
    }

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

            // ── Equations ──────────────────────────────────────────────────
            ui.label(egui::RichText::new("EQUATIONS").size(12.0).italics()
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

            // ── Problems & Simulations ─────────────────────────────────────
            ui.label(egui::RichText::new("PROBLEMS & SIMULATIONS").size(12.0).italics()
                .color(egui::Color32::from_rgb(80, 75, 120)));
            ui.add_space(4.0);

            if ui.add(
                egui::Button::new(egui::RichText::new("[>]  Problems & Simulations").size(15.0))
                    .min_size(egui::vec2(300.0, 44.0))
                    .fill(egui::Color32::from_rgb(30, 28, 55)),
            ).clicked() {
                next_state.set(AppState::ProblemsMenu);
            }
            ui.label(egui::RichText::new("Interactive simulations across every topic")
                .size(12.0).color(egui::Color32::from_rgb(80, 75, 120)));

            ui.add_space(28.0);

            // ── Interactive Notes (coming soon) ────────────────────────────
            ui.label(egui::RichText::new("INTERACTIVE NOTES").size(12.0).italics()
                .color(egui::Color32::from_rgb(80, 75, 120)));
            ui.add_space(4.0);

            let notes_btn = egui::Button::new(
                egui::RichText::new("[N]  Interactive Notes        COMING SOON")
                    .size(15.0)
                    .color(egui::Color32::from_rgb(110, 105, 150)),
            )
            .min_size(egui::vec2(300.0, 44.0))
            .fill(egui::Color32::from_rgb(20, 19, 34));
            ui.add_enabled(false, notes_btn);
            ui.label(egui::RichText::new("Guided, interactive lesson notes -- in development")
                .size(12.0).color(egui::Color32::from_rgb(80, 75, 120)));
        });
    });

    Ok(())
}
