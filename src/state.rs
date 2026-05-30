use bevy::prelude::*;

#[derive(States, Default, Clone, PartialEq, Eq, Hash, Debug)]
pub enum AppState {
    #[default]
    MainMenu,
    EquationsReference,
    ProblemsMenu,
    SimProjectileLab,
    SimKinematics,
    SimForce,
    SimEnergy,
    SimMomentum,
    SimRotation,
}
