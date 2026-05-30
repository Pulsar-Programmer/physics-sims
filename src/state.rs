use bevy::prelude::*;

#[derive(States, Default, Clone, PartialEq, Eq, Hash, Debug)]
pub enum AppState {
    #[default]
    MainMenu,
    EquationsReference,
    SimKinematics,
    SimForce,
    SimEnergy,
    SimMomentum,
    SimRotation,
}

impl AppState {
    /// Returns the simulation state for a given topic id, if one exists.
    pub fn sim_for_topic(id: &str) -> Option<AppState> {
        match id {
            "kinematics"   => Some(AppState::SimKinematics),
            "force"        => Some(AppState::SimForce),
            "energy"       => Some(AppState::SimEnergy),
            "momentum"     => Some(AppState::SimMomentum),
            "rotation"     => Some(AppState::SimRotation),
            _ => None,
        }
    }
}
