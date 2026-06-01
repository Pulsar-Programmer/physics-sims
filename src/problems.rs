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

/// A topic-section header (e.g. "MECHANICS").
fn section_header(ui: &mut egui::Ui, label: &str) {
    ui.add_space(14.0);
    ui.label(
        egui::RichText::new(label)
            .size(13.0)
            .strong()
            .color(egui::Color32::from_rgb(120, 110, 180)),
    );
    ui.separator();
    ui.add_space(2.0);
}

/// A unit sub-heading (e.g. "Kinematics").
fn unit_heading(ui: &mut egui::Ui, label: &str) {
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(label)
            .size(14.0)
            .color(egui::Color32::from_rgb(210, 205, 245)),
    );
}

/// A clickable simulation row. Returns true when clicked.
fn sim_row(ui: &mut egui::Ui, label: &str, desc: &str, col: egui::Color32) -> bool {
    let btn = egui::Button::new(egui::RichText::new(label).size(14.0).color(col))
        .min_size(egui::vec2(360.0, 36.0))
        .fill(col.gamma_multiply(0.12))
        .stroke(egui::Stroke::new(1.0, col.gamma_multiply(0.4)));
    let clicked = ui.add(btn).clicked();
    ui.label(egui::RichText::new(desc).size(11.0).color(egui::Color32::from_rgb(90, 85, 130)));
    clicked
}

/// A muted placeholder for a unit with no simulations yet.
#[allow(dead_code)]
fn coming_soon(ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new("    Coming soon")
            .size(12.0)
            .italics()
            .color(egui::Color32::from_rgb(70, 68, 95)),
    );
}

pub fn problems_menu_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgb(13, 13, 20);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 218, 255));
    style.spacing.item_spacing = egui::vec2(10.0, 6.0);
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
        ui.add_space(6.0);
        ui.separator();

        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let blue = egui::Color32::from_rgb(79, 156, 249);

            // ── Mechanics ──
            section_header(ui, "MECHANICS");

            unit_heading(ui, "Kinematics");
            if sim_row(ui, "Projectile Lab", "Graph x(t)/y(t), spawn projectiles, scrub time", blue) {
                next_state.set(AppState::SimProjectileLab);
            }
            if sim_row(ui, "Projectile Motion (3D)", "3D launch range, max height, time of flight", blue) {
                next_state.set(AppState::SimKinematics);
            }

            let orange = egui::Color32::from_rgb(249, 123, 79);
            unit_heading(ui, "Forces & Dynamics");
            if sim_row(ui, "Atwood's Machine", "Classic pulley & modified table version acceleration & tension", orange) {
                next_state.set(AppState::SimAtwood);
            }
            if sim_row(ui, "The Ramp (Inclined Plane)", "Angle, mass, friction (μs/μk) resolve forces, find a up vs. down", orange) {
                next_state.set(AppState::SimRamp);
            }
            if sim_row(ui, "Two Blocks", "Stacked static-friction limit & side-by-side contact force", orange) {
                next_state.set(AppState::SimBlocks);
            }

            let green = egui::Color32::from_rgb(72, 199, 142);
            unit_heading(ui, "Work & Energy");
            if sim_row(ui, "Energy on a Ramp", "Block → spring (energy method, ±friction) & power on an incline", green) {
                next_state.set(AppState::SimEnergyRamp);
            }
            if sim_row(ui, "Spring-Launched Projectile", "½kx² → ½mv₀² → full projectile flight", green) {
                next_state.set(AppState::SimSpringLaunch);
            }

            unit_heading(ui, "Linear Momentum");
            if sim_row(ui, "Collisions & Explosions (3D)", "Elastic, perfectly inelastic & explosion/recoil", egui::Color32::from_rgb(255, 204, 77)) {
                next_state.set(AppState::SimMomentum);
            }

            let purple = egui::Color32::from_rgb(171, 89, 236);
            unit_heading(ui, "Rotation");
            if sim_row(ui, "Rolling & Torque", "Shape race down a ramp & pulley + hanging mass (τ = Iα)", purple) {
                next_state.set(AppState::SimRolling);
            }
            if sim_row(ui, "Inertia & Center of Mass", "Σmx/Σm, I = ∫r²dm for rods/disks/spheres & parallel axis", purple) {
                next_state.set(AppState::SimInertia);
            }
            if sim_row(ui, "Angular Momentum & Equilibrium", "Spinning student, stick collision & beam statics", purple) {
                next_state.set(AppState::SimAngular);
            }

            unit_heading(ui, "Oscillations (SHM)");
            if sim_row(ui, "Oscillations Lab", "Spring, pendulum, energy, F = −kx & physical pendulum", egui::Color32::from_rgb(120, 200, 160)) {
                next_state.set(AppState::SimOscillations);
            }

            unit_heading(ui, "Gravitation");
            if sim_row(ui, "Orbital Mechanics", "Circular orbits, Kepler's 3rd law, energy & escape velocity", egui::Color32::from_rgb(120, 180, 255)) {
                next_state.set(AppState::SimOrbit);
            }

            // ── Electricity & Magnetism ──
            section_header(ui, "ELECTRICITY & MAGNETISM");
            let red = egui::Color32::from_rgb(255, 120, 120);

            unit_heading(ui, "Electrostatics");
            if sim_row(ui, "Charge Lab", "Coulomb force, E-field, potential & field lines", red) {
                next_state.set(AppState::SimElectrostatics);
            }
            if sim_row(ui, "Continuous Charge", "E from a ring, finite line & infinite line (dq integration)", red) {
                next_state.set(AppState::SimContinuousCharge);
            }

            unit_heading(ui, "Gauss's Law");
            if sim_row(ui, "Gauss's Law Lab", "Sphere, cylinder, plane, plates & conductor E(r) profiles", red) {
                next_state.set(AppState::SimGauss);
            }

            unit_heading(ui, "Electric Potential");
            if sim_row(ui, "Potential Lab", "V from a ring & charged sphere; recover E = −dV/dr", egui::Color32::from_rgb(255, 170, 90)) {
                next_state.set(AppState::SimPotential);
            }

            let cyan = egui::Color32::from_rgb(120, 200, 230);
            unit_heading(ui, "Capacitance");
            if sim_row(ui, "Capacitor Geometries", "Parallel-plate, cylindrical & spherical C, Q, U, E", cyan) {
                next_state.set(AppState::SimCapacitor);
            }
            if sim_row(ui, "Networks & Dielectrics", "Series/parallel combos & dielectric (connected vs. isolated)", cyan) {
                next_state.set(AppState::SimCapNetwork);
            }

            unit_heading(ui, "Circuits");
            if sim_row(ui, "Circuits Lab", "Two-loop Kirchhoff, Wheatstone bridge & RC transients", egui::Color32::from_rgb(255, 210, 100)) {
                next_state.set(AppState::SimCircuits);
            }

            let indigo = egui::Color32::from_rgb(150, 170, 255);
            unit_heading(ui, "Magnetic Fields");
            if sim_row(ui, "Charges in Fields", "Lorentz force, circular motion & velocity selector", indigo) {
                next_state.set(AppState::SimMagCharges);
            }
            if sim_row(ui, "Currents & Fields", "Force on a wire, loop torque & wire field / two-wire force", indigo) {
                next_state.set(AppState::SimMagCurrents);
            }

            unit_heading(ui, "Electromagnetic Induction");
            if sim_row(ui, "Inductors & Oscillations", "RL build-up/decay, mutual M, LC & RLC damping", egui::Color32::from_rgb(140, 220, 200)) {
                next_state.set(AppState::SimInductors);
            }

            // ── 3D test sims ──
            section_header(ui, "3D (TEST)");
            ui.label(
                egui::RichText::new("Early 3D experiments kept for reference.")
                    .size(11.0)
                    .italics()
                    .color(egui::Color32::from_rgb(80, 75, 110)),
            );
            ui.add_space(4.0);

            let sims: [(&str, &str, AppState, egui::Color32); 3] = [
                ("Force & Dynamics (3D)", "Newton's laws & free-body analysis", AppState::SimForce, egui::Color32::from_rgb(249, 123, 79)),
                ("Energy & Springs (3D)", "Work, energy & elastic potential", AppState::SimEnergy, egui::Color32::from_rgb(72, 199, 142)),
                ("Rotation & Torque (3D)", "Angular motion & rotational dynamics", AppState::SimRotation, egui::Color32::from_rgb(171, 89, 236)),
            ];
            ui.add_space(4.0);
            for (label, desc, target, col) in sims {
                if sim_row(ui, label, desc, col) {
                    next_state.set(target);
                }
            }
            ui.add_space(20.0);
        });
    });

    Ok(())
}
