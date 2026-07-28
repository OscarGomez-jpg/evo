use macroquad::prelude::*;

use crate::config::SimConfig;
use crate::constants;
use crate::ui::AppState;

const LINE_H: f32 = 18.0;
const COL1: f32 = 40.0;
const COL2: f32 = 280.0;
const INSTR_Y: f32 = 60.0;

struct ConfigField {
    section: &'static str,
    label: &'static str,
    get: fn(&SimConfig) -> f32,
    set: fn(&mut SimConfig, f32),
    unit: &'static str,
}

const FIELDS: &[ConfigField] = &[
    // World
    ConfigField {
        section: "World",
        label: "World width",
        get: |c| c.world_w,
        set: |c, v| c.world_w = v,
        unit: "px",
    },
    ConfigField {
        section: "World",
        label: "World height",
        get: |c| c.world_h,
        set: |c, v| c.world_h = v,
        unit: "px",
    },
    ConfigField {
        section: "World",
        label: "Food cap",
        get: |c| c.food_cap as f32,
        set: |c, v| c.food_cap = v as usize,
        unit: "",
    },
    // Simulation / Spawning
    ConfigField {
        section: "Simulation",
        label: "Seed organisms",
        get: |c| c.seed_count as f32,
        set: |c, v| c.seed_count = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Food patches",
        get: |c| c.initial_food_patches as f32,
        set: |c, v| c.initial_food_patches = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Food per patch",
        get: |c| c.food_per_patch as f32,
        set: |c, v| c.food_per_patch = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Food spawn/sec",
        get: |c| c.food_spawn_per_sec,
        set: |c, v| c.food_spawn_per_sec = v,
        unit: "items",
    },
    ConfigField {
        section: "Simulation",
        label: "Patch size",
        get: |c| c.food_patch_size as f32,
        set: |c, v| c.food_patch_size = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Patch radius",
        get: |c| c.food_patch_radius,
        set: |c, v| c.food_patch_radius = v,
        unit: "px",
    },
    ConfigField {
        section: "Simulation",
        label: "Cycle length",
        get: |c| c.cycle_length,
        set: |c, v| c.cycle_length = v,
        unit: "s",
    },
    ConfigField {
        section: "Simulation",
        label: "Day fraction",
        get: |c| c.day_fraction,
        set: |c, v| c.day_fraction = v,
        unit: "",
    },
    // Organism
    ConfigField {
        section: "Organism",
        label: "Max appendages",
        get: |c| c.max_appendages as f32,
        set: |c, v| c.max_appendages = v as u32,
        unit: "",
    },
    ConfigField {
        section: "Organism",
        label: "Body size",
        get: |c| c.body_size,
        set: |c, v| c.body_size = v,
        unit: "px",
    },
    ConfigField {
        section: "Organism",
        label: "Appendage len",
        get: |c| c.appendage_len,
        set: |c, v| c.appendage_len = v,
        unit: "px",
    },
    ConfigField {
        section: "Organism",
        label: "End square size",
        get: |c| c.end_square_size,
        set: |c, v| c.end_square_size = v,
        unit: "px",
    },
    ConfigField {
        section: "Organism",
        label: "Energy capacity",
        get: |c| c.organism_cap as f32,
        set: |c, v| c.organism_cap = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Organism",
        label: "Mutation rate",
        get: |c| c.mutation_rate,
        set: |c, v| c.mutation_rate = v,
        unit: "",
    },
    ConfigField {
        section: "Organism",
        label: "Basal cost/sec",
        get: |c| c.basal_cost,
        set: |c, v| c.basal_cost = v,
        unit: "",
    },
    ConfigField {
        section: "Organism",
        label: "Appendage cost/sec",
        get: |c| c.appendage_cost,
        set: |c, v| c.appendage_cost = v,
        unit: "",
    },
    ConfigField {
        section: "Organism",
        label: "Thrust accel",
        get: |c| c.thrust_accel,
        set: |c, v| c.thrust_accel = v,
        unit: "",
    },
    // Physics
    ConfigField {
        section: "Physics",
        label: "Drag",
        get: |c| c.drag,
        set: |c, v| c.drag = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Heading jitter",
        get: |c| c.heading_jitter,
        set: |c, v| c.heading_jitter = v,
        unit: "rad",
    },
    ConfigField {
        section: "Physics",
        label: "Low energy",
        get: |c| c.low_energy,
        set: |c, v| c.low_energy = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Worry mult",
        get: |c| c.worry_mult,
        set: |c, v| c.worry_mult = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Eat radius",
        get: |c| c.eat_radius,
        set: |c, v| c.eat_radius = v,
        unit: "px",
    },
    ConfigField {
        section: "Physics",
        label: "Spring K",
        get: |c| c.spring_k,
        set: |c, v| c.spring_k = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Damp K",
        get: |c| c.damp_k,
        set: |c, v| c.damp_k = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Restitution",
        get: |c| c.rest,
        set: |c, v| c.rest = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Collision damage",
        get: |c| c.collision_damage,
        set: |c, v| c.collision_damage = v,
        unit: "",
    },
    ConfigField {
        section: "Physics",
        label: "Appendage max HP",
        get: |c| c.appendage_max_hp,
        set: |c, v| c.appendage_max_hp = v,
        unit: "",
    },
    // Ecology
    ConfigField {
        section: "Ecology",
        label: "Cannibal threshold",
        get: |c| c.cannibal_threshold,
        set: |c, v| c.cannibal_threshold = v,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Cannibal rate",
        get: |c| c.cannibal_rate,
        set: |c, v| c.cannibal_rate = v,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Cannibal damage",
        get: |c| c.cannibal_damage,
        set: |c, v| c.cannibal_damage = v,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Aggression decay",
        get: |c| c.aggression_decay,
        set: |c, v| c.aggression_decay = v,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Poop decay",
        get: |c| c.poop_decay,
        set: |c, v| c.poop_decay = v,
        unit: "s",
    },
    ConfigField {
        section: "Ecology",
        label: "Corpse decay",
        get: |c| c.corpse_decay_time,
        set: |c, v| c.corpse_decay_time = v,
        unit: "s",
    },
    ConfigField {
        section: "Ecology",
        label: "Corpse food count",
        get: |c| c.corpse_food_count as f32,
        set: |c, v| c.corpse_food_count = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Sexuality threshold",
        get: |c| c.winsil_or_yandel,
        set: |c, v| c.winsil_or_yandel = v,
        unit: "",
    },
    // Memory
    ConfigField {
        section: "Memory",
        label: "Memory max size",
        get: |c| c.memory_max_size as f32,
        set: |c, v| c.memory_max_size = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Memory",
        label: "Inherit rate",
        get: |c| c.memory_inherit_rate,
        set: |c, v| c.memory_inherit_rate = v,
        unit: "",
    },
    ConfigField {
        section: "Memory",
        label: "Mutation jitter",
        get: |c| c.memory_mutation_jitter,
        set: |c, v| c.memory_mutation_jitter = v,
        unit: "px",
    },
    // Quadtree
    ConfigField {
        section: "Quadtree",
        label: "QT capacity",
        get: |c| c.qt_capacity as f32,
        set: |c, v| c.qt_capacity = v as usize,
        unit: "",
    },
    ConfigField {
        section: "Quadtree",
        label: "QT max depth",
        get: |c| c.qt_max_depth as f32,
        set: |c, v| c.qt_max_depth = v as u32,
        unit: "",
    },
    // Brain
    ConfigField {
        section: "Brain",
        label: "Hebbian LR",
        get: |c| c.hebbian_lr,
        set: |c, v| c.hebbian_lr = v,
        unit: "",
    },
    ConfigField {
        section: "Brain",
        label: "Hebbian decay",
        get: |c| c.hebbian_decay,
        set: |c, v| c.hebbian_decay = v,
        unit: "",
    },
    ConfigField {
        section: "Brain",
        label: "Vision min",
        get: |c| c.vision_min,
        set: |c, v| c.vision_min = v,
        unit: "px",
    },
    ConfigField {
        section: "Brain",
        label: "Vision max",
        get: |c| c.vision_max,
        set: |c, v| c.vision_max = v,
        unit: "px",
    },
    // Trait bounds (mutate ranges)
    ConfigField {
        section: "Trait bounds",
        label: "Vision step scale",
        get: |c| c.genome.vision_step_scale,
        set: |c, v| c.genome.vision_step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Thrust ratio min",
        get: |c| c.genome.thrust_ratio.min,
        set: |c, v| c.genome.thrust_ratio.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Thrust ratio max",
        get: |c| c.genome.thrust_ratio.max,
        set: |c, v| c.genome.thrust_ratio.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Thrust ratio step",
        get: |c| c.genome.thrust_ratio.step_scale,
        set: |c, v| c.genome.thrust_ratio.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Energy appetite min",
        get: |c| c.genome.mut_energy_appetite.min,
        set: |c, v| c.genome.mut_energy_appetite.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Energy appetite max",
        get: |c| c.genome.mut_energy_appetite.max,
        set: |c, v| c.genome.mut_energy_appetite.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Energy appetite step",
        get: |c| c.genome.mut_energy_appetite.step_scale,
        set: |c, v| c.genome.mut_energy_appetite.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Merge affinity min",
        get: |c| c.genome.merge_affinity.min,
        set: |c, v| c.genome.merge_affinity.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Merge affinity max",
        get: |c| c.genome.merge_affinity.max,
        set: |c, v| c.genome.merge_affinity.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Merge affinity step",
        get: |c| c.genome.merge_affinity.step_scale,
        set: |c, v| c.genome.merge_affinity.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Energy capacity min",
        get: |c| c.genome.energy_capacity.min,
        set: |c, v| c.genome.energy_capacity.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Energy capacity max",
        get: |c| c.genome.energy_capacity.max,
        set: |c, v| c.genome.energy_capacity.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Energy capacity step",
        get: |c| c.genome.energy_capacity.step_scale,
        set: |c, v| c.genome.energy_capacity.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Speed mult min",
        get: |c| c.genome.speed_mult.min,
        set: |c, v| c.genome.speed_mult.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Speed mult max",
        get: |c| c.genome.speed_mult.max,
        set: |c, v| c.genome.speed_mult.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Speed mult step",
        get: |c| c.genome.speed_mult.step_scale,
        set: |c, v| c.genome.speed_mult.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Mut chance min",
        get: |c| c.genome.mut_chance.min,
        set: |c, v| c.genome.mut_chance.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Mut chance max",
        get: |c| c.genome.mut_chance.max,
        set: |c, v| c.genome.mut_chance.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Mut chance step",
        get: |c| c.genome.mut_chance.step_scale,
        set: |c, v| c.genome.mut_chance.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Metabolism min",
        get: |c| c.genome.metabolism.min,
        set: |c, v| c.genome.metabolism.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Metabolism max",
        get: |c| c.genome.metabolism.max,
        set: |c, v| c.genome.metabolism.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Metabolism step",
        get: |c| c.genome.metabolism.step_scale,
        set: |c, v| c.genome.metabolism.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Lifespan min",
        get: |c| c.genome.lifespan.min,
        set: |c, v| c.genome.lifespan.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Lifespan max",
        get: |c| c.genome.lifespan.max,
        set: |c, v| c.genome.lifespan.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Lifespan step",
        get: |c| c.genome.lifespan.step_scale,
        set: |c, v| c.genome.lifespan.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Sexuality min",
        get: |c| c.genome.sexuality.min,
        set: |c, v| c.genome.sexuality.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Sexuality max",
        get: |c| c.genome.sexuality.max,
        set: |c, v| c.genome.sexuality.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Sexuality step",
        get: |c| c.genome.sexuality.step_scale,
        set: |c, v| c.genome.sexuality.step_scale = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Appendage size min",
        get: |c| c.genome.appendage_size.min,
        set: |c, v| c.genome.appendage_size.min = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Appendage size max",
        get: |c| c.genome.appendage_size.max,
        set: |c, v| c.genome.appendage_size.max = v,
        unit: "",
    },
    ConfigField {
        section: "Trait bounds",
        label: "Appendage size step",
        get: |c| c.genome.appendage_size.step_scale,
        set: |c, v| c.genome.appendage_size.step_scale = v,
        unit: "",
    },
    // Physics
    ConfigField {
        section: "Physics",
        label: "Max velocity",
        get: |c| c.max_velocity,
        set: |c, v| c.max_velocity = v,
        unit: "px/s",
    },
    // Simulation
    ConfigField {
        section: "Simulation",
        label: "Spawn energy min",
        get: |c| c.spawn_energy_min,
        set: |c, v| c.spawn_energy_min = v,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Spawn energy max",
        get: |c| c.spawn_energy_max,
        set: |c, v| c.spawn_energy_max = v,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Spawn appendage min",
        get: |c| c.spawn_appendage_min as f32,
        set: |c, v| c.spawn_appendage_min = v as u32,
        unit: "",
    },
    ConfigField {
        section: "Simulation",
        label: "Spawn appendage max",
        get: |c| c.spawn_appendage_max as f32,
        set: |c, v| c.spawn_appendage_max = v as u32,
        unit: "",
    },
    // Ecology
    ConfigField {
        section: "Ecology",
        label: "Corpse scatter radius",
        get: |c| c.corpse_scatter_radius,
        set: |c, v| c.corpse_scatter_radius = v,
        unit: "px",
    },
    ConfigField {
        section: "Ecology",
        label: "Max nutrient cycles",
        get: |c| c.max_nutrient_cycles as f32,
        set: |c, v| c.max_nutrient_cycles = v as u32,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Aggression bite increment",
        get: |c| c.aggression_bite_increment,
        set: |c, v| c.aggression_bite_increment = v,
        unit: "",
    },
    ConfigField {
        section: "Ecology",
        label: "Aggression max",
        get: |c| c.aggression_max,
        set: |c, v| c.aggression_max = v,
        unit: "",
    },
    // Reproduction
    ConfigField {
        section: "Reproduction",
        label: "Min energy ratio",
        get: |c| c.reproduction.min_energy_ratio,
        set: |c, v| c.reproduction.min_energy_ratio = v,
        unit: "",
    },
    ConfigField {
        section: "Reproduction",
        label: "Min energy floor",
        get: |c| c.reproduction.min_energy_floor,
        set: |c, v| c.reproduction.min_energy_floor = v,
        unit: "",
    },
    ConfigField {
        section: "Reproduction",
        label: "Mate search mult",
        get: |c| c.reproduction.mate_search_mult,
        set: |c, v| c.reproduction.mate_search_mult = v,
        unit: "",
    },
    ConfigField {
        section: "Reproduction",
        label: "Sexual energy share",
        get: |c| c.reproduction.sexual_energy_share,
        set: |c, v| c.reproduction.sexual_energy_share = v,
        unit: "",
    },
    ConfigField {
        section: "Reproduction",
        label: "Asexual parent keep",
        get: |c| c.reproduction.asexual_parent_keep,
        set: |c, v| c.reproduction.asexual_parent_keep = v,
        unit: "",
    },
    ConfigField {
        section: "Reproduction",
        label: "Child min energy",
        get: |c| c.reproduction.child_min_energy,
        set: |c, v| c.reproduction.child_min_energy = v,
        unit: "",
    },
    ConfigField {
        section: "Reproduction",
        label: "Child scatter",
        get: |c| c.reproduction.child_scatter,
        set: |c, v| c.reproduction.child_scatter = v,
        unit: "px",
    },
    ConfigField {
        section: "Reproduction",
        label: "Mutate grow chance",
        get: |c| c.reproduction.mutate_grow_chance,
        set: |c, v| c.reproduction.mutate_grow_chance = v,
        unit: "",
    },
    // Merge
    ConfigField {
        section: "Merge",
        label: "Energy cost ratio",
        get: |c| c.merge.energy_cost_ratio,
        set: |c, v| c.merge.energy_cost_ratio = v,
        unit: "",
    },
    ConfigField {
        section: "Merge",
        label: "Metabolism penalty",
        get: |c| c.merge.metabolism_penalty,
        set: |c, v| c.merge.metabolism_penalty = v,
        unit: "",
    },
    // Brain normalizers
    ConfigField {
        section: "Brain",
        label: "Norm aggression",
        get: |c| c.norm_aggression,
        set: |c, v| c.norm_aggression = v,
        unit: "",
    },
    ConfigField {
        section: "Brain",
        label: "Norm appendage",
        get: |c| c.norm_appendage,
        set: |c, v| c.norm_appendage = v,
        unit: "",
    },
    ConfigField {
        section: "Brain",
        label: "Norm appetite",
        get: |c| c.norm_appetite,
        set: |c, v| c.norm_appetite = v,
        unit: "",
    },
    // UI
    ConfigField {
        section: "UI",
        label: "Default zoom",
        get: |c| c.default_zoom,
        set: |c, v| c.default_zoom = v,
        unit: "",
    },
];

// --- helpers ---

fn sections() -> Vec<&'static str> {
    let mut v = Vec::new();
    for f in FIELDS {
        if !v.contains(&f.section) {
            v.push(f.section);
        }
    }
    v
}

fn tab_len(tab: &str) -> usize {
    FIELDS.iter().filter(|f| f.section == tab).count()
}

fn local_to_global(tab: &str, local: isize) -> Option<usize> {
    if local < 0 {
        return None;
    }
    let mut count = 0usize;
    for (i, f) in FIELDS.iter().enumerate() {
        if f.section == tab {
            if count == local as usize {
                return Some(i);
            }
            count += 1;
        }
    }
    None
}

fn field_display(field: &ConfigField, c: &SimConfig) -> String {
    let raw = (field.get)(c);
    if raw == raw.round() && raw.abs() < 1e9 {
        format!("{} {}", raw as i64, field.unit)
    } else {
        format!("{:.4} {}", raw, field.unit)
    }
}

// --- layout constants ---

const TAB_BAR_Y: f32 = 68.0;
const FIELD_TOP: f32 = 115.0;
const TAB_PAD: f32 = 12.0;

// --- draw ---

fn draw_tabs(state: &AppState, s: &[&str]) {
    let active = state.prestart_tab;
    for (i, name) in s.iter().enumerate() {
        let x = COL1 + i as f32 * 120.0;
        if x > screen_width() - 40.0 {
            break;
        }
        let fg = if i == active {
            Color::new(0.0, 1.0, 0.5, 1.0)
        } else {
            Color::new(0.5, 0.7, 0.8, 0.7)
        };
        let bg = if i == active {
            Color::new(0.15, 0.25, 0.35, 0.6)
        } else {
            Color::new(0.0, 0.0, 0.0, 0.0)
        };
        if bg.a > 0.0 {
            draw_rectangle(x - TAB_PAD, TAB_BAR_Y - 13.0, 110.0, LINE_H + 4.0, bg);
        }
        draw_text(name, x, TAB_BAR_Y, 15.0, fg);
    }
}

pub fn draw_prestart(state: &AppState) {
    clear_background(Color::new(0.04, 0.12, 0.18, 1.0));

    let guard = constants::config();
    let c = guard.as_ref().unwrap();
    let s = sections();
    let tab = if state.prestart_tab < s.len() {
        s[state.prestart_tab]
    } else {
        return;
    };
    let n = tab_len(tab);
    let scroll = state.prestart_scroll;
    let bottom_limit = screen_height() - INSTR_Y - 40.0;
    let offset = 30.0 - scroll;

    draw_text(
        "EVOLVING — Pre-Start Configuration",
        40.0,
        30.0,
        28.0,
        Color::new(0.3, 1.0, 0.3, 1.0),
    );

    draw_text(
        &format!("File: {}  |  {}", state.config_path, state.status_msg),
        40.0,
        48.0,
        14.0,
        Color::new(0.7, 0.7, 0.7, 1.0),
    );

    draw_tabs(state, &s);

    let mut y = (FIELD_TOP + 12.0 - offset).floor();
    let mut local = 0isize;
    for field in FIELDS.iter().filter(|f| f.section == tab) {
        if y < 30.0 || y > bottom_limit {
            y = (y + LINE_H).floor();
            local += 1;
            continue;
        }

        let is_sel = local == state.prestart_sel;
        let is_edit = is_sel && state.prestart_edit.is_some();

        let bg = if is_edit {
            Color::new(0.2, 0.3, 0.5, 0.5)
        } else if is_sel {
            Color::new(0.3, 0.3, 0.3, 0.4)
        } else {
            Color::new(0.0, 0.0, 0.0, 0.0)
        };
        if bg.a > 0.0 {
            draw_rectangle(COL1 - 5.0, y - 13.0, 350.0, LINE_H, bg);
        }

        let value_str = if is_edit {
            format!("> {} <", state.prestart_edit.as_ref().unwrap())
        } else {
            field_display(field, c)
        };

        let val_color = if is_edit {
            Color::new(0.0, 1.0, 0.5, 1.0)
        } else if is_sel {
            Color::new(1.0, 1.0, 0.0, 1.0)
        } else {
            Color::new(0.8, 0.9, 1.0, 0.8)
        };

        draw_text(field.label, COL1, y, 15.0, Color::new(0.8, 0.9, 1.0, 0.8));
        draw_text(&value_str, COL2, y, 15.0, val_color);

        y = (y + LINE_H).floor();
        local += 1;
    }

    // bottom instructions
    let instr_y = screen_height() - INSTR_Y;
    draw_rectangle(
        0.0,
        instr_y,
        screen_width(),
        INSTR_Y,
        Color::new(0.0, 0.0, 0.0, 0.7),
    );
    draw_text(
        "Controls:",
        40.0,
        instr_y + 18.0,
        18.0,
        Color::new(1.0, 1.0, 1.0, 0.9),
    );

    let hint = if state.prestart_edit.is_some() {
        "[0-9.-] Type value  [Enter] Confirm  [Esc] Cancel"
    } else if n > 0 {
        "[Enter/Space] Start  [Tab/E] Edit  [←/→] Tabs  [↑/↓] Select  [R] Reload  [D] Defaults"
    } else {
        "[Enter/Space] Start  [←/→] Tabs  [R] Reload  [D] Defaults"
    };
    draw_text(
        hint,
        40.0,
        instr_y + 40.0,
        16.0,
        Color::new(0.7, 0.7, 0.7, 0.9),
    );

    let total_h = y - FIELD_TOP + offset;
    if total_h > bottom_limit {
        draw_text(
            &format!(
                "scroll {}/{}",
                scroll as i32,
                (total_h - bottom_limit) as i32
            ),
            screen_width() - 160.0,
            TAB_BAR_Y,
            14.0,
            Color::new(0.6, 0.6, 0.6, 0.8),
        );
    }
}

// --- input ---

pub fn handle(state: &mut AppState) {
    let s = sections();
    if s.is_empty() {
        return;
    }
    if state.prestart_tab >= s.len() {
        state.prestart_tab = 0;
    }
    let tab = s[state.prestart_tab];
    let n = tab_len(tab) as isize;

    if state.prestart_sel < 0 {
        state.prestart_sel = 0;
    }

    if state.prestart_edit.is_some() {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            let buf = state.prestart_edit.take().unwrap();
            if let Ok(val) = buf.parse::<f32>() {
                if let Some(idx) = local_to_global(tab, state.prestart_sel) {
                    let path = state.config_path.clone();
                    constants::update_config(&path, |c| {
                        (FIELDS[idx].set)(c, val);
                    });
                    state.status_msg = format!("Set {} = {}", FIELDS[idx].label, buf);
                }
            }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            state.prestart_edit = None;
            return;
        }
    } else {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            state.start_simulation();
            return;
        }
        if n > 0 && (is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::E)) {
            if let Some(idx) = local_to_global(tab, state.prestart_sel) {
                let guard = constants::config();
                let c = guard.as_ref().unwrap();
                let raw = (FIELDS[idx].get)(c);
                state.prestart_edit = Some(if raw == raw.round() {
                    format!("{}", raw as i64)
                } else {
                    format!("{}", raw)
                });
                return;
            }
        }
        // tab switching
        if is_key_pressed(KeyCode::Right) {
            state.prestart_tab = (state.prestart_tab + 1) % s.len();
            state.prestart_sel = 0;
            state.prestart_scroll = 0.0;
            return;
        }
        if is_key_pressed(KeyCode::Left) {
            state.prestart_tab = (state.prestart_tab + s.len() - 1) % s.len();
            state.prestart_sel = 0;
            state.prestart_scroll = 0.0;
            return;
        }
    }

    if let Some(ref mut buf) = state.prestart_edit {
        for k in [
            KeyCode::Key0,
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ]
        .iter()
        .enumerate()
        {
            if is_key_pressed(*k.1) {
                buf.push(char::from(b'0' + k.0 as u8));
            }
        }
        if is_key_pressed(KeyCode::Minus) && !buf.contains('-') {
            buf.insert(0, '-');
        }
        if is_key_pressed(KeyCode::Period) && !buf.contains('.') {
            buf.push('.');
        }
        if is_key_pressed(KeyCode::Backspace) {
            buf.pop();
        }
        return;
    }

    // field navigation
    let prev = state.prestart_sel;
    if n > 0 {
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            state.prestart_sel = (state.prestart_sel + 1).min(n - 1);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            state.prestart_sel = (state.prestart_sel - 1).max(0);
        }
    }

    if state.prestart_sel != prev {
        let bottom_limit = screen_height() - INSTR_Y - 40.0;
        let mut y = (FIELD_TOP + 12.0 - (30.0 - state.prestart_scroll)).floor();
        let mut local = 0isize;
        for _ in FIELDS.iter().filter(|f| f.section == tab) {
            if local == state.prestart_sel {
                if y < 50.0 {
                    state.prestart_scroll -= (50.0 - y) + 10.0;
                } else if y + LINE_H > bottom_limit {
                    state.prestart_scroll += (y + LINE_H - bottom_limit) + 10.0;
                }
                break;
            }
            y = (y + LINE_H).floor();
            local += 1;
        }
        if state.prestart_scroll < 0.0 {
            state.prestart_scroll = 0.0;
        }
    }

    let wheel = mouse_wheel();
    if wheel.1 < 0.0 {
        state.prestart_scroll -= 30.0;
    }
    if wheel.1 > 0.0 {
        state.prestart_scroll += 30.0;
    }
    if state.prestart_scroll < 0.0 {
        state.prestart_scroll = 0.0;
    }

    if is_key_pressed(KeyCode::R) {
        state.reload_config();
    }
    if is_key_pressed(KeyCode::D) {
        state.write_default_config();
        state.status_msg = "Defaults written to disk.".to_string();
    }
}
