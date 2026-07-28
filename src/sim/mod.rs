//! Simulation state, update loop, and phase functions (decide, physics, ecology, decay).

use macroquad::prelude::{Vec2, vec2};
use rand::Rng;

use crate::constants::*;
use crate::organism::*;

mod actions;
mod decay;
mod interactions;
mod physics;

/// Top-level simulation state. Owns all organisms, food, poop, corpses, and the RNG.
pub struct Sim {
    pub organisms: Vec<Organism>,
    pub foods: Vec<Food>,
    pub poops: Vec<Poop>,
    pub corpses: Vec<Corpse>,
    /// Total elapsed simulation time in seconds.
    pub time: f32,
    /// Position in the day/night cycle (0..`CYCLE_LENGTH()`).
    /// Day when `day_time < DAY_FRACTION() * CYCLE_LENGTH()`.
    pub day_time: f32,
    pub(crate) rng: ::rand::rngs::ThreadRng,
    /// Accumulated food spawn budget — triggers a patch burst when it crosses
    /// `FOOD_PATCH_SIZE`. Resets at night.
    food_accum: f32,
    pub camera_target: Vec2,
    pub camera_zoom: f32,
    pub max_generation: u32,
}

impl Sim {
    /// Create a new simulation with seeded food patches and initial organisms.
    pub fn new() -> Self {
        let mut rng = ::rand::thread_rng();

        let mut foods = Vec::new();
        let mut patch_centers = Vec::new();
        for _ in 0..INITIAL_FOOD_PATCHES() {
            let cx = rng.gen_range(0.0..WORLD_W());
            let cy = rng.gen_range(0.0..WORLD_H());
            patch_centers.push(vec2(cx, cy));
            for _ in 0..FOOD_PER_PATCH() {
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(0.0f32..1.0).powf(2.0) * FOOD_PATCH_RADIUS();
                foods.push(Food {
                    pos: vec2(
                        (cx + angle.cos() * r).clamp(0.0, WORLD_W()),
                        (cy + angle.sin() * r).clamp(0.0, WORLD_H()),
                    ),
                    generation: 0,
                });
            }
        }

        let organisms = (0..SEED_COUNT())
            .map(|_| {
                let center = patch_centers[rng.gen_range(0..patch_centers.len())];
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(FOOD_PATCH_RADIUS()..FOOD_PATCH_RADIUS() * 2.5);
                let pos = vec2(
                    (center.x + angle.cos() * r).clamp(0.0, WORLD_W()),
                    (center.y + angle.sin() * r).clamp(0.0, WORLD_H()),
                );
                let genome = Genome::random(&mut rng);
                Organism::new(
                    pos,
                    rng.gen_range(SPAWN_ENERGY_MIN()..SPAWN_ENERGY_MAX()),
                    genome.clone(),
                    0,
                    make_appendages(
                        rng.gen_range(SPAWN_APPENDAGE_MIN()..SPAWN_APPENDAGE_MAX()) as usize,
                        pos,
                        genome.appendage_size,
                        &mut rng,
                    ),
                    rng.gen_bool(0.5),
                    Memory::new(),
                )
            })
            .collect();

        let camera_target = patch_centers[0];

        Self {
            organisms,
            foods,
            poops: Vec::new(),
            corpses: Vec::new(),
            time: 0.0,
            day_time: 0.0,
            food_accum: 0.0,
            rng,
            camera_target,
            camera_zoom: DEFAULT_ZOOM(),
            max_generation: 0,
        }
    }

    /// Returns `true` during daytime (food spawns, faster poop decay).
    pub fn is_day(&self) -> bool {
        self.day_time < DAY_FRACTION() * CYCLE_LENGTH()
    }

    /// Current poop-to-food decay duration — longer at night (2× `POOP_DECAY()`).
    fn poop_decay_time(&self) -> f32 {
        if self.is_day() {
            POOP_DECAY()
        } else {
            POOP_DECAY() * 2.0
        }
    }

    /// Count of food + poop items (shared cap against `FOOD_CAP`).
    fn bio_count(&self) -> usize {
        self.foods.len() + self.poops.len()
    }

    /// Advance the simulation by `dt` seconds (one frame).
    ///
    /// Order: food spawn → organism tick (decide/act/move/eat) → collision →
    /// cannibalism → aggression decay → corpse cleanup → merge → poop/corpse decay.
    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.day_time = (self.day_time + dt) % CYCLE_LENGTH();

        decay::spawn_food(self, dt);

        let children = actions::process_organisms(self, dt);
        self.organisms.extend(children);

        physics::collide(self);
        interactions::try_cannibalize(self, dt);
        interactions::decay_aggression(self, dt);
        interactions::cleanup_corpses(self);
        interactions::try_merge(self);

        decay::decay_poops(self, dt);
        decay::decay_corpses(self, dt);
    }
}
