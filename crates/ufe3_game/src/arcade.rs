use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default)]
pub struct ArcadeRecordData {
    pub highest_stage: usize,
    pub clear_time: Option<f32>,
    pub global_highest_stage: usize,
    pub total_kaiju_defeated: u64,
    pub per_character: HashMap<String, CharacterArcadeStats>,
    #[serde(skip)]
    pub is_new_record_run: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CharacterArcadeStats {
    pub highest_stage: usize,
    pub clear_count: u32,
    pub best_clear_time_secs: Option<f32>,
}

fn get_save_file_path() -> &'static str {
    #[cfg(target_os = "android")]
    {
        "/data/data/com.yandi.ufe3port/files/arcade_records.json"
    }
    #[cfg(not(target_os = "android"))]
    {
        "arcade_records.json"
    }
}

impl ArcadeRecordData {
    pub fn load_from_disk() -> Self {
        let path = get_save_file_path();
        if !Path::new(path).exists() {
            return Self::default();
        }
        match fs::read_to_string(path) {
            Ok(json_str) => serde_json::from_str(&json_str).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }
    pub fn save_to_disk(&self) {
        let path = get_save_file_path();
        if let Some(parent) = Path::new(path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json_str) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json_str);
        }
    }
}

pub fn save_arcade_record_on_result() {}
pub fn setup_arcade_stage_hud() {}
pub fn survival_arcade_progression_system() {}
