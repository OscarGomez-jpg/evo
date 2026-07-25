use ::rand::Rng;
use macroquad::prelude::{Vec2, vec2};

use crate::constants::{
    APP_HALF, APPENDAGE_LEN, BASE_SENSOR, BODY_SIZE, END_SQUARE_SIZE, MAX_APPENDAGES,
    MUTATION_RATE, SENSOR_PER_APP,
};

// ponytail: tree-encoded limb. parent = -1 means anchored to the body square;
// else it's the index in the organism's appendages Vec. Lets a limb grow off
// any other limb -> chains ("single line") or branching body plans.
#[derive(Clone, Copy)]
pub struct Appendage {
    pub dir: Vec2,     // rest direction (unit, one of 8 compass)
    pub end_pos: Vec2, // current position of the end square (world coords)
    pub end_vel: Vec2, // velocity of the end square
    pub parent: i32,
}

pub fn random_dir(rng: &mut impl Rng) -> Vec2 {
    // ponytail: 8 fixed directions, precomputed to avoid normalize in hot path
    match rng.gen_range(0..8u32) {
        0 => vec2(1.0, 0.0),
        1 => vec2(-1.0, 0.0),
        2 => vec2(0.0, 1.0),
        3 => vec2(0.0, -1.0),
        4 => vec2(APP_HALF, APP_HALF),
        5 => vec2(-APP_HALF, APP_HALF),
        6 => vec2(APP_HALF, -APP_HALF),
        _ => vec2(-APP_HALF, -APP_HALF),
    }
}

// ponytail: half-size of the anchor square the limb hinges off — body vs appendage-tip.
pub fn parent_half(parent: i32) -> f32 {
    if parent < 0 {
        BODY_SIZE / 2.0
    } else {
        END_SQUARE_SIZE / 2.0
    }
}

pub fn make_appendages(n: usize, org_pos: Vec2, rng: &mut impl Rng) -> Vec<Appendage> {
    (0..n)
        .map(|_| {
            let dir = random_dir(rng);
            Appendage {
                dir,
                end_pos: org_pos + dir * (BODY_SIZE / 2.0 + APPENDAGE_LEN),
                end_vel: Vec2::ZERO,
                parent: -1,
            }
        })
        .collect()
}

#[derive(Clone)]
pub struct Genome {
    pub thrust_ratio: f32,
    pub repro_threshold: f32,
    pub mut_energy_appetite: f32,
    pub merge_affinity: f32,
    // ponytail: newborns vary on these "overall characteristics" — heritable,
    // mutated each generation so population diversity emerges naturally.
    pub energy_capacity: f32, // max energy storable (3..25)
    pub speed_mult: f32,      // thrust multiplier (0.5..2.0)
    pub mut_chance: f32,      // probability a Mutate decision actually fires (0..1)
    pub metabolism: f32,      // energy drain multiplier (0.5..2.0)
    pub lifespan: f32,        // seconds before death by old age (20..120)
}

impl Genome {
    pub fn random(rng: &mut impl Rng) -> Self {
        Self {
            thrust_ratio: rng.gen_range(0.1..0.9),
            repro_threshold: rng.gen_range(5.0..15.0),
            mut_energy_appetite: rng.gen_range(0.5..2.0),
            merge_affinity: rng.gen_range(0.3..0.95),
            energy_capacity: rng.gen_range(3.0..25.0),
            speed_mult: rng.gen_range(0.5..2.0),
            mut_chance: rng.gen_range(0.2..1.0),
            metabolism: rng.gen_range(0.5..2.0),
            lifespan: rng.gen_range(20.0..120.0),
        }
    }

    pub fn mutate(&self, rng: &mut impl Rng) -> Self {
        let step = MUTATION_RATE;
        Self {
            thrust_ratio: (self.thrust_ratio + rng.gen_range(-step..step)).clamp(0.0, 1.0),
            repro_threshold: (self.repro_threshold + rng.gen_range(-step * 10.0..step * 10.0))
                .clamp(3.0, 25.0),
            mut_energy_appetite: (self.mut_energy_appetite
                + rng.gen_range(-step * 2.0..step * 2.0))
            .clamp(0.2, 4.0),
            merge_affinity: (self.merge_affinity + rng.gen_range(-step * 0.5..step * 0.5))
                .clamp(0.1, 0.99),
            energy_capacity: (self.energy_capacity + rng.gen_range(-step * 10.0..step * 10.0))
                .clamp(3.0, 25.0),
            speed_mult: (self.speed_mult + rng.gen_range(-step * 2.0..step * 2.0)).clamp(0.5, 2.0),
            mut_chance: (self.mut_chance + rng.gen_range(-step * 0.5..step * 0.5)).clamp(0.05, 1.0),
            metabolism: (self.metabolism + rng.gen_range(-step * 2.0..step * 2.0)).clamp(0.5, 2.0),
            lifespan: (self.lifespan + rng.gen_range(-step * 10.0..step * 10.0)).clamp(20.0, 120.0),
        }
    }

    // ponytail: sexual recombination — pick each gene randomly from one parent,
    // then mutate the result. More genetic diversity than single-parent mutate.
    pub fn recombine(&self, other: &Genome, rng: &mut impl Rng) -> Self {
        let mut choose = |a: f32, b: f32| if rng.gen_bool(0.5) { a } else { b };
        Self {
            thrust_ratio: choose(self.thrust_ratio, other.thrust_ratio),
            repro_threshold: choose(self.repro_threshold, other.repro_threshold),
            mut_energy_appetite: choose(self.mut_energy_appetite, other.mut_energy_appetite),
            merge_affinity: choose(self.merge_affinity, other.merge_affinity),
            energy_capacity: choose(self.energy_capacity, other.energy_capacity),
            speed_mult: choose(self.speed_mult, other.speed_mult),
            mut_chance: choose(self.mut_chance, other.mut_chance),
            metabolism: choose(self.metabolism, other.metabolism),
            lifespan: choose(self.lifespan, other.lifespan),
        }
        .mutate(rng)
    }
}

#[derive(Clone)]
pub struct Organism {
    pub pos: Vec2,
    pub vel: Vec2,
    pub energy: f32,
    pub appendages: Vec<Appendage>,
    pub genome: Genome,
    pub generation: u32,
    pub age: f32,
    // ponytail: biological sex — assigned at birth (50/50), not evolved. false
    // = female, true = male. Drives sexual reproduction: a touching opposite-
    // sex pair recombines genomes; asexual split is the fallback when alone.
    pub sex: bool,
}

impl Organism {
    pub fn new(
        pos: Vec2,
        energy: f32,
        genome: Genome,
        generation: u32,
        appendages: Vec<Appendage>,
        sex: bool,
    ) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            energy,
            appendages,
            genome,
            generation,
            age: 0.0,
            sex,
        }
    }

    pub fn decide(&self, nearest_food: Option<&Food>) -> Action {
        // ponytail: aging urgency — as the organism approaches its lifespan, the
        // effective repro threshold drops toward a floor of 2.0 (enough to split
        // into two viable halves). An old, well-filled organism will reproduce
        // to "keep its race alive" even if it isn't at its youthful threshold.
        let life_fraction = self.age / self.genome.lifespan;
        let floor = 2.0_f32;
        let effective_threshold =
            self.genome.repro_threshold * (1.0 - life_fraction) + floor * life_fraction;
        if self.energy >= effective_threshold {
            return Action::Reproduce;
        }
        if nearest_food.is_some() {
            return Action::Seek(nearest_food.unwrap().pos);
        }
        // ponytail: mutate is allowed when there's room to grow OR an existing
        // appendage to reorient — so evolution can refine body plans even at cap.
        if self.energy >= self.genome.mut_energy_appetite
            && (self.appendages.len() < MAX_APPENDAGES as usize || !self.appendages.is_empty())
        {
            return Action::Mutate;
        }
        Action::Wander
    }

    pub fn sensor_range(&self) -> f32 {
        BASE_SENSOR + self.appendages.len() as f32 * SENSOR_PER_APP
    }

    // ponytail: traits that matter for survival, normalized 0..1. Used by the
    // compatibility eval so two organisms can judge "you cover my weakness".
    // Speed   = thrust potential (thrust_ratio * appendage coverage)
    // Efficiency = energy thrift (inverse of consumption appetite)
    // Coverage = sensor reach (appendage count)
    fn traits(&self) -> [f32; 3] {
        let n = self.appendages.len() as f32;
        let speed = (self.genome.thrust_ratio * n / 20.0).clamp(0.0, 1.0);
        let efficiency = (1.0 - self.genome.mut_energy_appetite / 4.0).clamp(0.0, 1.0);
        let coverage = (n / 20.0).clamp(0.0, 1.0);
        [speed, efficiency, coverage]
    }

    // ponytail: compatibility = how complementary the trait vectors are.
    // High difference per trait = one strong where the other is weak.
    // Returns 0..1; both organisms must independently accept with merge_affinity.
    pub fn compatibility(&self, other: &Organism) -> f32 {
        let a = self.traits();
        let b = other.traits();
        let diff: f32 = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum();
        let avg = diff / a.len() as f32;
        // ponytail: a fully complementary pair (one all-1s, other all-0s) hits 1.0;
        // identical organisms hit 0.0 (nothing to offer each other).
        avg
    }

    pub fn merge_with(&self, other: &Organism) -> bool {
        self.compatibility(other) >= self.genome.merge_affinity
    }

    // ponytail: every appendage fires along its own axis, weighted by how
    // much it points toward the heading. Limbs facing away don't help;
    // limbs facing the target push. The body "uses its appendages to move".
    #[allow(dead_code)]
    pub fn best_thrust(&self, desired: Vec2) -> Vec2 {
        if desired == Vec2::ZERO || self.appendages.is_empty() {
            return Vec2::ZERO;
        }
        let mut total = Vec2::ZERO;
        for ap in &self.appendages {
            let proj = ap.dir.dot(desired).max(0.0);
            total += ap.dir * proj;
        }
        total * self.genome.thrust_ratio
    }
}

#[derive(Clone, Copy)]
pub enum Action {
    #[allow(dead_code)]
    Seek(Vec2),
    Mutate,
    Reproduce,
    Wander,
}

pub struct Food {
    pub pos: Vec2,
}

pub struct Poop {
    pub pos: Vec2,
    pub age: f32,
}

// ponytail: nearest food to an arbitrary point — used per appendage-tip so each
// limb chases its own target. O(n) brute force; add spatial hashing if food count grows.
#[allow(dead_code)]
pub fn nearest_food_to<'a>(foods: &'a [Food], pos: Vec2) -> Option<&'a Food> {
    foods.iter().min_by(|a, b| {
        a.pos
            .distance_squared(pos)
            .partial_cmp(&b.pos.distance_squared(pos))
            .unwrap()
    })
}

