//! Heritable genome traits — all `f32` values that mutate and recombine across generations.

use crate::config::TraitBounds;
use crate::constants::{GENOME_BOUNDS, MUTATION_RATE, VISION_MAX, VISION_MIN};
use crate::organism::brain::Brain;
use rand::Rng;

fn vision_clamp(v: f32) -> f32 {
    v.clamp(VISION_MIN(), VISION_MAX())
}

/// Heritable traits defining an organism's capabilities.
#[derive(Clone)]
pub struct Genome {
    /// Fraction of thrust vector applied as acceleration (0..1).
    pub thrust_ratio: f32,
    /// Energy cost of mutating/growing a new appendage.
    pub mut_energy_appetite: f32,
    /// Minimum compatibility required for endosymbiotic merge (0..1, higher = pickier).
    pub merge_affinity: f32,
    /// Maximum energy the organism can store.
    pub energy_capacity: f32,
    /// Movement speed multiplier.
    pub speed_mult: f32,
    /// Probability of mutation per offspring (0..1).
    pub mut_chance: f32,
    /// Metabolic rate (1.0 = normal, higher = faster energy drain).
    pub metabolism: f32,
    /// Maximum age in seconds before natural death.
    pub lifespan: f32,
    /// Sight range in pixels for detecting food.
    pub vision: f32,
    /// Probability of reproducing sexually vs asexually.
    pub sexuality: f32,
    /// Size multiplier for appendages (thrust, energy cost, damage scale with this).
    pub appendage_size: f32,
    /// Neural network brain — replaces hand-coded decision logic.
    pub brain: Brain,
}

impl Genome {
    /// Create a random genome with traits in their full range.
    pub fn random(rng: &mut impl Rng) -> Self {
        let b = GENOME_BOUNDS();
        Self {
            thrust_ratio: rng.gen_range(b.thrust_ratio.min..b.thrust_ratio.max),
            mut_energy_appetite: rng
                .gen_range(b.mut_energy_appetite.min..b.mut_energy_appetite.max),
            merge_affinity: rng.gen_range(b.merge_affinity.min..b.merge_affinity.max),
            energy_capacity: rng.gen_range(b.energy_capacity.min..b.energy_capacity.max),
            speed_mult: rng.gen_range(b.speed_mult.min..b.speed_mult.max),
            mut_chance: rng.gen_range(b.mut_chance.min..b.mut_chance.max),
            metabolism: rng.gen_range(b.metabolism.min..b.metabolism.max),
            lifespan: rng.gen_range(b.lifespan.min..b.lifespan.max),
            vision: rng.gen_range(VISION_MIN()..VISION_MAX()),
            sexuality: rng.gen_range(b.sexuality.min..b.sexuality.max),
            appendage_size: rng.gen_range(b.appendage_size.min..b.appendage_size.max),
            brain: Brain::random(rng),
        }
    }

    /// Produce a mutated copy with jittered traits and brain weights.
    pub fn mutate(&self, rng: &mut impl Rng) -> Self {
        let step = MUTATION_RATE();
        let b = GENOME_BOUNDS();
        let mut clone = Self {
            thrust_ratio: mutation_jitter_apply(self.thrust_ratio, rng, step, &b.thrust_ratio),
            mut_energy_appetite: mutation_jitter_apply(
                self.mut_energy_appetite,
                rng,
                step,
                &b.mut_energy_appetite,
            ),
            merge_affinity: mutation_jitter_apply(
                self.merge_affinity,
                rng,
                step,
                &b.merge_affinity,
            ),
            energy_capacity: mutation_jitter_apply(
                self.energy_capacity,
                rng,
                step,
                &b.energy_capacity,
            ),
            speed_mult: mutation_jitter_apply(self.speed_mult, rng, step, &b.speed_mult),
            mut_chance: mutation_jitter_apply(self.mut_chance, rng, step, &b.mut_chance),
            metabolism: mutation_jitter_apply(self.metabolism, rng, step, &b.metabolism),
            lifespan: mutation_jitter_apply(self.lifespan, rng, step, &b.lifespan),
            vision: vision_clamp(
                self.vision
                    + rng.gen_range(-step * b.vision_step_scale..step * b.vision_step_scale),
            ),
            sexuality: mutation_jitter_apply(self.sexuality, rng, step, &b.sexuality),
            appendage_size: mutation_jitter_apply(
                self.appendage_size,
                rng,
                step,
                &b.appendage_size,
            ),
            brain: self.brain.clone(),
        };
        clone.brain.mutate(rng);
        clone
    }
}

/// Apply mutation jitter to a single trait value and clamp to its range.
fn mutation_jitter_apply(val: f32, rng: &mut impl Rng, step: f32, range: &TraitBounds) -> f32 {
    (val + rng.gen_range(-step * range.step_scale..step * range.step_scale))
        .clamp(range.min, range.max)
}

impl Genome {
    /// Sexual recombination: pick the best trait from each parent, then mutate.
    pub fn recombine(&self, other: &Genome, rng: &mut impl Rng) -> Self {
        Self {
            thrust_ratio: self.thrust_ratio.max(other.thrust_ratio),
            mut_energy_appetite: self.mut_energy_appetite.min(other.mut_energy_appetite),
            merge_affinity: (self.merge_affinity + other.merge_affinity) * 0.5,
            energy_capacity: self.energy_capacity.max(other.energy_capacity),
            speed_mult: self.speed_mult.max(other.speed_mult),
            mut_chance: (self.mut_chance + other.mut_chance) * 0.5,
            metabolism: self.metabolism.min(other.metabolism),
            lifespan: (self.lifespan + other.lifespan) * 0.5,
            vision: self.vision.max(other.vision),
            sexuality: (self.sexuality + other.sexuality) * 0.5,
            appendage_size: (self.appendage_size + other.appendage_size) * 0.5,
            brain: self.brain.crossover(&other.brain, rng),
        }
        .mutate(rng)
    }
}
