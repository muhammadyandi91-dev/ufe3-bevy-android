use bevy::input::gamepad::GamepadRumbleRequest;
use bevy::prelude::*;

#[derive(Event)]
pub struct CombatHitEvent {
    pub damage: f32,
    pub impact_type: HitImpactType,
}

#[derive(Clone, Copy)]
pub enum HitImpactType {
    NormalHit,
    HeavyHit,
    Guarded,
    ParryClash,
    Dodged,
}

#[derive(Resource, Default)]
pub struct HitstopState {
    pub timer: f32,
}

#[derive(Resource, Default)]
pub struct ScreenShake {
    pub trauma: f32,
}

impl ScreenShake {
    pub fn add_trauma(&mut self, val: f32) {
        self.trauma = (self.trauma + val).min(1.0);
    }
}

pub fn not_in_hitstop() -> bool {
    true
}
pub fn update_hitstop_timer_system() {}
pub fn sync_animation_hitstop_system() {}
pub fn spawn_combat_vfx_system() {}
pub fn update_combat_vfx_system() {}
pub fn sync_stun_stars_vfx_system() {}
pub fn apply_screen_shake_system() {}
pub fn trigger_gamepad_rumble(
    _: &mut EventWriter<GamepadRumbleRequest>,
    _: &Query<Entity, With<Gamepad>>,
    _: f32,
    _: f32,
    _: f32,
) {
}
