use macroquad::prelude::{Vec2, vec2};
use rand::Rng;

use crate::constants::*;
use crate::organism::*;

mod actions;
mod decay;
mod interactions;
mod physics;

pub struct Sim {
    pub organisms: Vec<Organism>,
    pub foods: Vec<Food>,
    pub poops: Vec<Poop>,
    pub corpses: Vec<Corpse>,
    pub time: f32,
    pub day_time: f32,
    pub(crate) rng: ::rand::rngs::ThreadRng,
    food_accum: f32,
    pub camera_target: Vec2,
    pub camera_zoom: f32,
    pub max_generation: u32,
}

impl Sim {
    pub fn new() -> Self {
        let mut rng = ::rand::thread_rng();

        let mut foods = Vec::new();
        let mut patch_centers = Vec::new();
        for _ in 0..8 {
            let cx = rng.gen_range(0.0..WORLD_W);
            let cy = rng.gen_range(0.0..WORLD_H);
            patch_centers.push(vec2(cx, cy));
            for _ in 0..25 {
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(0.0f32..1.0).powf(2.0) * FOOD_PATCH_RADIUS;
                foods.push(Food {
                    pos: vec2(
                        (cx + angle.cos() * r).clamp(0.0, WORLD_W),
                        (cy + angle.sin() * r).clamp(0.0, WORLD_H),
                    ),
                    generation: 0,
                    decay_duration: 0.0,
                });
            }
        }

        let organisms = (0..SEED_COUNT)
            .map(|_| {
                let center = patch_centers[rng.gen_range(0..patch_centers.len())];
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(FOOD_PATCH_RADIUS..FOOD_PATCH_RADIUS * 2.5);
                let pos = vec2(
                    (center.x + angle.cos() * r).clamp(0.0, WORLD_W),
                    (center.y + angle.sin() * r).clamp(0.0, WORLD_H),
                );
                let genome = Genome::random(&mut rng);
                Organism::new(
                    pos,
                    rng.gen_range(3.0..8.0),
                    genome.clone(),
                    0,
                    make_appendages(
                        rng.gen_range(1..5) as usize,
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
            camera_zoom: DEFAULT_ZOOM,
            max_generation: 0,
        }
    }

    pub fn is_day(&self) -> bool {
        self.day_time < DAY_FRACTION * CYCLE_LENGTH
    }

    fn poop_decay_time(&self) -> f32 {
        if self.is_day() {
            POOP_DECAY
        } else {
            POOP_DECAY * 2.0
        }
    }

    fn bio_count(&self) -> usize {
        self.foods.len() + self.poops.len()
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.day_time = (self.day_time + dt) % CYCLE_LENGTH;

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
