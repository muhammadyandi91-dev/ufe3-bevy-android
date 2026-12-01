use bevy::prelude::*;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum BattleState {
    #[default]
    CharacterSelect,
    Fighting,
    FinisherCutscene,
    BeamClash,
    KoSlowMotion,
    Result,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum FighterSlot {
    Player1,
    Player2,
}

#[derive(Resource, Default)]
pub struct SelectedRoster {
    pub game_mode: GameMode,
    pub player_index: usize,
    pub enemy_index: usize,
    pub stage_index: usize,
    pub ultraman_list: Vec<FighterPreset>,
    pub kaiju_list: Vec<FighterPreset>,
    pub stage_list: Vec<StagePreset>,
}

impl SelectedRoster {
    pub fn selected_ultraman(&self) -> &FighterPreset {
        &self.ultraman_list[self.player_index]
    }
    pub fn selected_kaiju(&self) -> &FighterPreset {
        &self.kaiju_list[self.enemy_index]
    }
    pub fn selected_stage(&self) -> &StagePreset {
        &self.stage_list[self.stage_index]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FighterPreset {
    pub name: &'static str,
    pub max_hp: f32,
    pub model_path: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StagePreset {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub sky_color: Color,
    pub ground_color: Color,
    pub ground_emissive: LinearRgba,
    pub light_color: Color,
    pub light_illuminance: f32,
    pub light_direction: Vec3,
    pub ambient_brightness: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    VersusCPU,
    VersusPlayer,
    Training,
    SurvivalArcade,
}

#[derive(Component)]
pub struct Fighter {
    pub hp: f32,
    pub max_hp: f32,
    pub stun_gauge: f32,
    pub max_stun: f32,
    pub is_stunned: bool,
    pub energy: f32,
    pub max_energy: f32,
}

#[derive(Resource, Default)]
pub struct FinisherCutsceneState {
    pub timer: f32,
    pub active: bool,
}

#[derive(Resource, Default)]
pub struct BeamClashState {
    pub clash_value: f32,
    pub timer: f32,
    pub active: bool,
}

#[derive(Resource)]
pub struct KoFinishState {
    pub real_timer: f32,
    pub loser_pos: Vec3,
    pub is_time_over: bool,
}

impl Default for KoFinishState {
    fn default() -> Self {
        Self {
            real_timer: 1.5,
            loser_pos: Vec3::ZERO,
            is_time_over: false,
        }
    }
}

#[derive(Resource, Default)]
pub struct SurvivalRunState {
    pub current_stage: usize,
    pub enemies_defeated: usize,
    pub elapsed_run_secs: f32,
    pub is_arcade_completed: bool,
    pub is_transitioning: bool,
}

#[derive(Resource, Default)]
pub struct TrainingSettings {
    pub dummy_always_guard: bool,
    pub auto_refill_hp: bool,
    pub idle_recovery_timer: f32,
}

#[derive(Component)]
pub struct ArenaEntity;

pub fn setup_selected_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    roster: Res<SelectedRoster>,
) {
    let stage = roster.selected_stage();
    commands.insert_resource(ClearColor(stage.sky_color));
    commands.insert_resource(AmbientLight {
        color: stage.light_color,
        brightness: stage.ambient_brightness,
    });

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 40.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: stage.ground_color,
            emissive: stage.ground_emissive,
            perceptual_roughness: 0.85,
            ..default()
        })),
        ArenaEntity,
    ));

    commands.spawn((
        DirectionalLight {
            color: stage.light_color,
            illuminance: stage.light_illuminance,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_translation(stage.light_direction).looking_at(Vec3::ZERO, Vec3::Y),
        ArenaEntity,
    ));

    commands.spawn((
        Fighter {
            hp: 320.0,
            max_hp: 320.0,
            stun_gauge: 0.0,
            max_stun: 100.0,
            is_stunned: false,
            energy: 0.0,
            max_energy: 100.0,
        },
        Transform::from_xyz(-4.0, 1.85, 0.0),
        FighterSlot::Player1,
        ArenaEntity,
    ));

    commands.spawn((
        Fighter {
            hp: 420.0,
            max_hp: 420.0,
            stun_gauge: 0.0,
            max_stun: 100.0,
            is_stunned: false,
            energy: 0.0,
            max_energy: 100.0,
        },
        Transform::from_xyz(4.0, 1.9, 0.0),
        FighterSlot::Player2,
        ArenaEntity,
    ));
}

impl Default for SelectedRoster {
    fn default() -> Self {
        Self {
            game_mode: GameMode::VersusCPU,
            player_index: 0,
            enemy_index: 0,
            stage_index: 0,
            ultraman_list: vec![FighterPreset {
                name: "Ultraman Tiga",
                max_hp: 320.0,
                model_path: "models/tiga.glb",
            }],
            kaiju_list: vec![FighterPreset {
                name: "Golza",
                max_hp: 420.0,
                model_path: "models/golza.glb",
            }],
            stage_list: vec![StagePreset {
                name: "TOKYO CITY",
                subtitle: "Metropolitan District",
                sky_color: Color::srgb(0.88, 0.48, 0.25),
                ground_color: Color::srgb(0.18, 0.19, 0.22),
                ground_emissive: LinearRgba::BLACK,
                light_color: Color::srgb(1.0, 0.82, 0.62),
                light_illuminance: 16000.0,
                light_direction: Vec3::new(14.0, 12.0, 10.0),
                ambient_brightness: 260.0,
            }],
        }
    }
}
