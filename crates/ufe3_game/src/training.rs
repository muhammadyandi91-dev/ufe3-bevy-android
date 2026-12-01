use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct InputHistoryState;

#[derive(Resource, Default)]
pub struct TrainingCombatStats;

#[derive(Component)]
pub struct TrainingGuardButtonText;

pub fn setup_input_history_hud() {}
pub fn setup_training_hud() {}
pub fn setup_training_stats_hud() {}
pub fn training_mode_system() {}
pub fn update_input_history_system() {}
pub fn update_training_hud_system() {}
pub fn update_training_stats_system() {}
