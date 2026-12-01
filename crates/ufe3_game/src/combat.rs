use bevy::prelude::*;
use crate::state::{BattleState, Fighter, FighterSlot, SelectedRoster, KoFinishState, BeamClashState, FinisherCutsceneState};
use crate::vfx::{CombatHitEvent, HitImpactType};

#[derive(Component, Default)]
pub struct CombatPhysics {
    pub velocity: Vec3,
}

#[derive(Component, Default)]
pub struct CombatActionState {
    pub is_blocking: bool,
    pub is_grabbed: bool,
    pub stun_stars_active: bool,
}

pub fn auto_face_opponent_system() {}
pub fn fighter_movement_and_guard_system() {}
pub fn throw_grapple_input_system() {}
pub fn animate_throw_grapple_system() {}
pub fn combo_combat_system() {}
pub fn apply_knockback_physics_system() {}
pub fn stun_recovery_system() {}

pub fn check_battle_ko_system(
    _roster: Res<SelectedRoster>,
    mut ko_state: ResMut<KoFinishState>,
    fighters_q: Query<(&Transform, &Fighter)>,
    mut next_state: ResMut<NextState<BattleState>>,
) {
    for (tf, fighter) in &fighters_q {
        if fighter.hp <= 0.0 {
            ko_state.real_timer = 1.5;
            ko_state.loser_pos = tf.translation;
            ko_state.is_time_over = false;
            next_state.set(BattleState::KoSlowMotion);
            return;
        }
    }
}

pub fn on_enter_ko_slow_motion(mut virtual_time: ResMut<Time<Virtual>>) {
    virtual_time.set_relative_speed(0.20);
}

pub fn update_ko_slow_motion_system(
    real_time: Res<Time<Real>>,
    mut ko_state: ResMut<KoFinishState>,
    mut next_state: ResMut<NextState<BattleState>>,
) {
    ko_state.real_timer -= real_time.delta_secs();
    if ko_state.real_timer <= 0.0 {
        next_state.set(BattleState::Result);
    }
}

pub fn on_exit_ko_slow_motion(mut virtual_time: ResMut<Time<Virtual>>) {
    virtual_time.set_relative_speed(1.0);
}

pub fn check_beam_clash_trigger_system() {}
pub fn finisher_cutscene_system() {}
pub fn on_enter_finisher_cutscene() {}
pub fn dynamic_battle_camera_system() {}

#[derive(Component)]
pub struct BaseCameraAnchor {
    pub base_translation: Vec3,
    pub look_target: Vec3,
}
