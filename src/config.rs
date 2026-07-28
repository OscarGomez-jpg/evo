use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct TraitBounds {
    pub min: f32,
    pub max: f32,
    pub step_scale: f32,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct GenomeBounds {
    pub thrust_ratio: TraitBounds,
    pub mut_energy_appetite: TraitBounds,
    pub merge_affinity: TraitBounds,
    pub energy_capacity: TraitBounds,
    pub speed_mult: TraitBounds,
    pub mut_chance: TraitBounds,
    pub metabolism: TraitBounds,
    pub lifespan: TraitBounds,
    pub sexuality: TraitBounds,
    pub appendage_size: TraitBounds,
    pub vision_step_scale: f32,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct ReproductionBounds {
    pub min_energy_ratio: f32,
    pub min_energy_floor: f32,
    pub mate_search_mult: f32,
    pub sexual_energy_share: f32,
    pub asexual_parent_keep: f32,
    pub child_min_energy: f32,
    pub child_scatter: f32,
    pub mutate_grow_chance: f32,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct MergeBounds {
    pub energy_cost_ratio: f32,
    pub metabolism_penalty: f32,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct SimConfig {
    pub world_w: f32,
    pub world_h: f32,
    pub basal_cost: f32,
    pub appendage_cost: f32,
    pub thrust_accel: f32,
    pub drag: f32,
    pub eat_radius: f32,
    pub heading_jitter: f32,
    pub low_energy: f32,
    pub worry_mult: f32,
    pub food_cap: usize,
    pub food_spawn_per_sec: f32,
    pub food_patch_size: usize,
    pub food_patch_radius: f32,
    pub poop_decay: f32,
    pub seed_count: usize,
    pub max_appendages: u32,
    pub mutation_rate: f32,
    pub default_zoom: f32,
    pub body_size: f32,
    pub appendage_len: f32,
    pub end_square_size: f32,
    pub spring_k: f32,
    pub damp_k: f32,
    pub qt_capacity: usize,
    pub qt_max_depth: u32,
    pub rest: f32,
    pub organism_cap: usize,
    pub cannibal_threshold: f32,
    pub cannibal_rate: f32,
    pub appendage_max_hp: f32,
    pub collision_damage: f32,
    pub cannibal_damage: f32,
    pub corpse_decay_time: f32,
    pub corpse_food_count: usize,
    pub memory_max_size: usize,
    pub memory_inherit_rate: f32,
    pub memory_mutation_jitter: f32,
    pub winsil_or_yandel: f32,
    pub cycle_length: f32,
    pub day_fraction: f32,
    pub aggression_decay: f32,
    pub initial_food_patches: usize,
    pub food_per_patch: usize,
    pub hebbian_lr: f32,
    pub hebbian_decay: f32,
    pub vision_min: f32,
    pub vision_max: f32,
    pub genome: GenomeBounds,
    pub reproduction: ReproductionBounds,
    pub merge: MergeBounds,
    pub max_velocity: f32,
    pub spawn_energy_min: f32,
    pub spawn_energy_max: f32,
    pub spawn_appendage_min: u32,
    pub spawn_appendage_max: u32,
    pub corpse_scatter_radius: f32,
    pub max_nutrient_cycles: u32,
    pub aggression_bite_increment: f32,
    pub aggression_max: f32,
    pub norm_aggression: f32,
    pub norm_appendage: f32,
    pub norm_appetite: f32,
}

impl SimConfig {
    pub fn default() -> Self {
        toml::from_str(DEFAULT_TOML).expect("default config is valid")
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path.as_ref())
            .map_err(|e| format!("Failed to read config: {e}"))?;
        toml::from_str(&contents).map_err(|e| format!("Failed to parse config: {e}"))
    }

    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let contents = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        std::fs::write(path.as_ref(), contents)
            .map_err(|e| format!("Failed to write config: {e}"))
    }
}

const DEFAULT_TOML: &str = include_str!("../config/default.toml");
