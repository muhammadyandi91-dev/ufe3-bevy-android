use bevy::prelude::*;

#[derive(Component)]
pub struct DestructibleBuilding {
    pub half_extents: Vec3,
    pub original_height: f32,
    pub is_collapsing: bool,
    pub collapse_progress: f32,
    pub tilt_axis: Vec3,
}

#[derive(Component)]
pub struct StageEnvironmentProp;

pub fn spawn_stage_environment_props() {}
pub fn building_collision_and_collapse_system() {}
pub fn update_building_debris_system() {}
pub fn animate_floating_crystals_system() {}
