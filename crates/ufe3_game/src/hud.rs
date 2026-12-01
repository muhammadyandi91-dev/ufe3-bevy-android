use bevy::prelude::*;

#[derive(Component)]
pub struct BattleHudOverlay;

#[derive(Resource, Default)]
pub struct ComboCounterState;

#[derive(Resource, Default)]
pub struct PauseState;

#[derive(Resource, Default)]
pub struct VirtualTouchInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub attack_just_pressed: bool,
    pub guard_pressed: bool,
    pub dash_just_pressed: bool,
    pub special_just_pressed: bool,
    pub throw_just_pressed: bool,
    pub train_max_energy_just_pressed: bool,
    pub train_stun_dummy_just_pressed: bool,
    pub train_toggle_guard_just_pressed: bool,
    pub train_reset_just_pressed: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum TouchControlButton {
    Up,
    Down,
    Left,
    Right,
    Attack,
    Guard,
    Dash,
    Special,
    Throw,
    TrainMaxEnergy,
    TrainStunDummy,
    TrainToggleGuard,
    TrainResetArena,
}

pub fn setup_character_select() {}
pub fn character_select_interaction_system() {}
pub fn stage_selection_interaction_system() {}
pub fn cleanup_character_select() {}
pub fn setup_battle_hud() {}
pub fn setup_energy_bar_hud() {}
pub fn setup_extra_battle_hud() {}
pub fn setup_touch_controls_hud() {}
pub fn not_paused() -> bool {
    true
}
pub fn toggle_pause_system() {}
pub fn pause_menu_buttons_system() {}
pub fn update_battle_hud_system() {}
pub fn update_energy_bar_hud_system() {}
pub fn update_combo_counter_system() {}
pub fn update_virtual_touch_system() {}
pub fn setup_result_screen() {}
pub fn rematch_button_system() {}
pub fn change_character_button_system() {}
pub fn cleanup_result_screen() {}
pub fn color_timer_audio_and_visual_system() {}
