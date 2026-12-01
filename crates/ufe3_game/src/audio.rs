use bevy::prelude::*;

#[derive(Resource)]
pub struct CombatAudioAssets {
    pub heavy_punch: Handle<AudioSource>,
}

#[derive(Resource)]
pub struct BgmAudioAssets;

#[derive(Resource, Default)]
pub struct AudioMuteState {
    pub muted: bool,
}

pub fn setup_combat_procedural_audio() {}
pub fn setup_bgm_assets(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(CombatAudioAssets {
        heavy_punch: assets.load("audio/punch.wav"),
    });
}
pub fn setup_mute_button_ui() {}
pub fn play_battle_bgm() {}
pub fn play_character_select_bgm() {}
pub fn play_result_jingle_bgm() {}
pub fn restore_bgm_volume() {}
pub fn duck_bgm_during_cutscene() {}
pub fn mute_toggle_system() {}
