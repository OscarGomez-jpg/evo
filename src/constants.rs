//! Simulation constants loaded from TOML config at startup.
//! Access via function calls (e.g. `WORLD_W()`) or `config()`.
#![allow(non_snake_case)]

use crate::config::{GenomeBounds, MergeBounds, ReproductionBounds, SimConfig};
use std::sync::{OnceLock, RwLock};

static CONFIG: RwLock<Option<SimConfig>> = RwLock::new(None);
static DEFAULT: OnceLock<SimConfig> = OnceLock::new();

fn guard() -> std::sync::RwLockReadGuard<'static, Option<SimConfig>> {
    CONFIG.read().unwrap()
}

/// Initialize the global config. Can be called again to reload.
pub fn init(config: SimConfig) {
    *CONFIG.write().unwrap() = Some(config);
}

/// Modify the global config in place and persist to disk.
pub fn update_config(path: &str, f: impl FnOnce(&mut SimConfig)) {
    let mut guard = CONFIG.write().unwrap();
    if let Some(c) = guard.as_mut() {
        f(c);
        let _ = c.save_to_file(path);
    }
}

/// Access the raw config (for display). Falls back to defaults.
pub fn config() -> std::sync::RwLockReadGuard<'static, Option<SimConfig>> {
    CONFIG.read().unwrap()
}

macro_rules! def_const {
    ($name:ident: $ty:ty = $field:ident) => {
        pub fn $name() -> $ty {
            let g = guard();
            if let Some(c) = g.as_ref() {
                c.$field
            } else {
                DEFAULT.get_or_init(SimConfig::default).$field.clone()
            }
        }
    };
}

def_const!(WORLD_W: f32 = world_w);
def_const!(WORLD_H: f32 = world_h);
def_const!(BASAL_COST: f32 = basal_cost);
def_const!(APPENDAGE_COST: f32 = appendage_cost);
def_const!(THRUST_ACCEL: f32 = thrust_accel);
def_const!(DRAG: f32 = drag);
def_const!(EAT_RADIUS: f32 = eat_radius);
def_const!(HEADING_JITTER: f32 = heading_jitter);
def_const!(LOW_ENERGY: f32 = low_energy);
def_const!(WORRY_MULT: f32 = worry_mult);
def_const!(FOOD_CAP: usize = food_cap);
def_const!(FOOD_SPAWN_PER_SEC: f32 = food_spawn_per_sec);
def_const!(FOOD_PATCH_SIZE: usize = food_patch_size);
def_const!(FOOD_PATCH_RADIUS: f32 = food_patch_radius);
def_const!(POOP_DECAY: f32 = poop_decay);
def_const!(SEED_COUNT: usize = seed_count);
def_const!(MAX_APPENDAGES: u32 = max_appendages);
def_const!(MUTATION_RATE: f32 = mutation_rate);
def_const!(DEFAULT_ZOOM: f32 = default_zoom);
def_const!(BODY_SIZE: f32 = body_size);
def_const!(APPENDAGE_LEN: f32 = appendage_len);
def_const!(END_SQUARE_SIZE: f32 = end_square_size);
def_const!(SPRING_K: f32 = spring_k);
def_const!(DAMP_K: f32 = damp_k);
def_const!(QT_CAPACITY: usize = qt_capacity);
def_const!(QT_MAX_DEPTH: u32 = qt_max_depth);
def_const!(REST: f32 = rest);
def_const!(ORGANISM_CAP: usize = organism_cap);
def_const!(CANNIBAL_THRESHOLD: f32 = cannibal_threshold);
def_const!(CANNIBAL_RATE: f32 = cannibal_rate);
def_const!(APPENDAGE_MAX_HP: f32 = appendage_max_hp);
def_const!(COLLISION_DAMAGE: f32 = collision_damage);
def_const!(CANNIBAL_DAMAGE: f32 = cannibal_damage);
def_const!(CORPSE_DECAY_TIME: f32 = corpse_decay_time);
def_const!(CORPSE_FOOD_COUNT: usize = corpse_food_count);
/// Compile-time constant used in array type definitions.
pub const MEMORY_MAX_SIZE: usize = 16;
def_const!(MEMORY_INHERIT_RATE: f32 = memory_inherit_rate);
def_const!(MEMORY_MUTATION_JITTER: f32 = memory_mutation_jitter);
def_const!(WINSIL_OR_YANDEL: f32 = winsil_or_yandel);
def_const!(CYCLE_LENGTH: f32 = cycle_length);
def_const!(DAY_FRACTION: f32 = day_fraction);
def_const!(AGGRESSION_DECAY: f32 = aggression_decay);
def_const!(INITIAL_FOOD_PATCHES: usize = initial_food_patches);
def_const!(FOOD_PER_PATCH: usize = food_per_patch);
pub fn GENOME_BOUNDS() -> GenomeBounds {
    let g = guard();
    if let Some(c) = g.as_ref() {
        c.genome.clone()
    } else {
        DEFAULT.get_or_init(SimConfig::default).genome.clone()
    }
}

pub fn REPRODUCTION_BOUNDS() -> ReproductionBounds {
    let g = guard();
    if let Some(c) = g.as_ref() { c.reproduction.clone() }
    else { DEFAULT.get_or_init(SimConfig::default).reproduction.clone() }
}

pub fn MERGE_BOUNDS() -> MergeBounds {
    let g = guard();
    if let Some(c) = g.as_ref() { c.merge.clone() }
    else { DEFAULT.get_or_init(SimConfig::default).merge.clone() }
}

def_const!(HEBBIAN_LR: f32 = hebbian_lr);
def_const!(HEBBIAN_DECAY: f32 = hebbian_decay);
def_const!(VISION_MIN: f32 = vision_min);
def_const!(VISION_MAX: f32 = vision_max);
def_const!(MAX_VELOCITY: f32 = max_velocity);
def_const!(SPAWN_ENERGY_MIN: f32 = spawn_energy_min);
def_const!(SPAWN_ENERGY_MAX: f32 = spawn_energy_max);
def_const!(SPAWN_APPENDAGE_MIN: u32 = spawn_appendage_min);
def_const!(SPAWN_APPENDAGE_MAX: u32 = spawn_appendage_max);
def_const!(CORPSE_SCATTER_RADIUS: f32 = corpse_scatter_radius);
def_const!(MAX_NUTRIENT_CYCLES: u32 = max_nutrient_cycles);
def_const!(AGGRESSION_BITE_INCREMENT: f32 = aggression_bite_increment);
def_const!(AGGRESSION_MAX: f32 = aggression_max);
def_const!(NORM_AGGRESSION: f32 = norm_aggression);
def_const!(NORM_APPENDAGE: f32 = norm_appendage);
def_const!(NORM_APPETITE: f32 = norm_appetite);
