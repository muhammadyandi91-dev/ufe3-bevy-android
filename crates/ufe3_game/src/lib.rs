use bevy::prelude::*;

pub mod ai;
pub mod arcade;
pub mod arena_props;
pub mod audio;
pub mod beam_clash;
pub mod combat;
pub mod hud;
pub mod state;
pub mod training;
pub mod vfx;

use ai::kaiju_ai_system;
use arcade::{save_arcade_record_on_result, setup_arcade_stage_hud, survival_arcade_progression_system, ArcadeRecordData};
use arena_props::{animate_floating_crystals_system, building_collision_and_collapse_system, spawn_stage_environment_props, update_building_debris_system};
use audio::{
    duck_bgm_during_cutscene, mute_toggle_system, play_battle_bgm, play_character_select_bgm,
    play_result_jingle_bgm, restore_bgm_volume, setup_bgm_assets, setup_combat_procedural_audio,
    setup_mute_button_ui, AudioMuteState, BgmAudioAssets, CombatAudioAssets,
};
use beam_clash::{cleanup_beam_clash_scene, setup_beam_clash_scene, update_beam_clash_system};
use combat::{
    animate_throw_grapple_system, apply_knockback_physics_system, auto_face_opponent_system,
    check_battle_ko_system, check_beam_clash_trigger_system, combo_combat_system,
    dynamic_battle_camera_system, fighter_movement_and_guard_system, finisher_cutscene_system,
    on_enter_finisher_cutscene, on_enter_ko_slow_motion, on_exit_ko_slow_motion,
    stun_recovery_system, throw_grapple_input_system, update_ko_slow_motion_system,
};
use hud::{
    change_character_button_system, character_select_interaction_system, cleanup_character_select,
    cleanup_result_screen, color_timer_audio_and_visual_system, not_paused,
    pause_menu_buttons_system, rematch_button_system, setup_battle_hud, setup_character_select,
    setup_energy_bar_hud, setup_extra_battle_hud, setup_result_screen, setup_touch_controls_hud,
    stage_selection_interaction_system, toggle_pause_system, update_battle_hud_system,
    update_combo_counter_system, update_energy_bar_hud_system, update_virtual_touch_system,
    ComboCounterState, PauseState, VirtualTouchInput,
};
use state::{
    setup_selected_arena, BattleState, BeamClashState, FinisherCutsceneState, KoFinishState,
    SelectedRoster, SurvivalRunState, TrainingSettings,
};
use training::{
    setup_input_history_hud, setup_training_hud, setup_training_stats_hud, training_mode_system,
    update_input_history_system, update_training_hud_system, update_training_stats_system,
    InputHistoryState, TrainingCombatStats,
};
use vfx::{
    apply_screen_shake_system, not_in_hitstop, spawn_combat_vfx_system,
    sync_animation_hitstop_system, sync_stun_stars_vfx_system, update_combat_vfx_system,
    update_hitstop_timer_system, CombatHitEvent, HitstopState, ScreenShake,
};

pub fn run_game() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Ultraman Fighting Evolution 3 - Rust/Bevy Port".into(),
            #[cfg(not(target_os = "android"))]
            resolution: (1280.0, 720.0).into(),
            ..default()
        }),
        ..default()
    }));

    app.init_state::<BattleState>()
        .add_event::<CombatHitEvent>()
        .init_resource::<SelectedRoster>()
        .init_resource::<FinisherCutsceneState>()
        .init_resource::<BeamClashState>()
        .init_resource::<KoFinishState>()
        .init_resource::<HitstopState>()
        .init_resource::<ScreenShake>()
        .init_resource::<AudioMuteState>()
        .init_resource::<ComboCounterState>()
        .init_resource::<PauseState>()
        .init_resource::<VirtualTouchInput>()
        .init_resource::<TrainingSettings>()
        .init_resource::<InputHistoryState>()
        .init_resource::<TrainingCombatStats>()
        .init_resource::<SurvivalRunState>()
        .insert_resource(ArcadeRecordData::load_from_disk());

    app.add_systems(
        Startup,
        (
            setup_combat_procedural_audio,
            setup_bgm_assets,
            setup_mute_button_ui,
        ),
    );

    app.add_systems(
        OnEnter(BattleState::CharacterSelect),
        (setup_character_select, play_character_select_bgm),
    )
    .add_systems(
        Update,
        (
            character_select_interaction_system,
            stage_selection_interaction_system,
        )
            .run_if(in_state(BattleState::CharacterSelect)),
    )
    .add_systems(
        OnExit(BattleState::CharacterSelect),
        cleanup_character_select,
    );

    app.add_systems(
        OnEnter(BattleState::Fighting),
        (
            setup_selected_arena,
            spawn_stage_environment_props,
            setup_battle_hud,
            setup_energy_bar_hud,
            setup_extra_battle_hud,
            setup_touch_controls_hud,
            setup_training_hud,
            setup_training_stats_hud,
            setup_input_history_hud,
            setup_arcade_stage_hud,
            play_battle_bgm,
            restore_bgm_volume,
        )
            .chain(),
    );

    app.add_systems(
        Update,
        (
            auto_face_opponent_system,
            fighter_movement_and_guard_system,
            throw_grapple_input_system,
            animate_throw_grapple_system,
            combo_combat_system,
            apply_knockback_physics_system,
            kaiju_ai_system,
            stun_recovery_system,
            building_collision_and_collapse_system,
            animate_floating_crystals_system,
            survival_arcade_progression_system,
            check_battle_ko_system,
        )
            .run_if(in_state(BattleState::Fighting).and(not_in_hitstop).and(not_paused)),
    );

    app.add_systems(
        Update,
        (
            update_hitstop_timer_system,
            sync_animation_hitstop_system,
            spawn_combat_vfx_system,
            update_combat_vfx_system,
            sync_stun_stars_vfx_system,
            update_building_debris_system,
            dynamic_battle_camera_system.before(apply_screen_shake_system),
            apply_screen_shake_system,
            color_timer_audio_and_visual_system,
            training_mode_system,
            update_training_hud_system,
            update_training_stats_system,
            update_input_history_system,
        )
            .run_if(in_state(BattleState::Fighting).and(not_paused)),
    );

    app.add_systems(
        Update,
        (
            update_virtual_touch_system,
            toggle_pause_system,
            pause_menu_buttons_system,
            update_battle_hud_system,
            update_energy_bar_hud_system,
            update_combo_counter_system,
        )
            .run_if(in_state(BattleState::Fighting)),
    );

    app.add_systems(
        OnEnter(BattleState::FinisherCutscene),
        (on_enter_finisher_cutscene, duck_bgm_during_cutscene),
    )
    .add_systems(
        Update,
        (
            finisher_cutscene_system,
            check_beam_clash_trigger_system,
            update_virtual_touch_system,
        )
            .run_if(in_state(BattleState::FinisherCutscene)),
    )
    .add_systems(OnEnter(BattleState::BeamClash), setup_beam_clash_scene)
    .add_systems(
        Update,
        (update_virtual_touch_system, update_beam_clash_system)
            .run_if(in_state(BattleState::BeamClash)),
    )
    .add_systems(OnExit(BattleState::BeamClash), cleanup_beam_clash_scene);

    app.add_systems(OnEnter(BattleState::KoSlowMotion), on_enter_ko_slow_motion)
        .add_systems(
            Update,
            (
                update_ko_slow_motion_system,
                apply_knockback_physics_system,
                update_combat_vfx_system,
                update_building_debris_system,
                apply_screen_shake_system,
                update_battle_hud_system,
            )
                .run_if(in_state(BattleState::KoSlowMotion)),
        )
        .add_systems(OnExit(BattleState::KoSlowMotion), on_exit_ko_slow_motion);

    app.add_systems(
        OnEnter(BattleState::Result),
        (
            save_arcade_record_on_result,
            setup_result_screen,
            play_result_jingle_bgm,
        )
            .chain(),
    )
    .add_systems(
        Update,
        (rematch_button_system, change_character_button_system)
            .run_if(in_state(BattleState::Result)),
    )
    .add_systems(OnExit(BattleState::Result), cleanup_result_screen);

    app.add_systems(Update, mute_toggle_system);

    app.run();
}

#[cfg(target_os = "android")]
#[bevy_main]
fn main() {
    run_game();
      }
          
