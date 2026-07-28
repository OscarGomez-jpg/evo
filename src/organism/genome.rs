//! Heritable genome traits — all `f32` values that mutate and recombine across generations.

use crate::organism::brain::Brain;
use rand::Rng;

use crate::constants::MUTATION_RATE;

/// (min, max, step_scale) — clamp range and mutation step multiplier for a trait.
struct TraitRange {
    pub min: f32,
    pub max: f32,
    pub step_scale: f32,
}

// thrust_ratio
const TR: TraitRange = TraitRange {
    min: 0.0,
    max: 1.0,
    step_scale: 1.0,
};
// mut_energy_appetite
const MA: TraitRange = TraitRange {
    min: 0.2,
    max: 40.0,
    step_scale: 20.0,
};
// merge_affinity
const MF: TraitRange = TraitRange {
    min: 0.1,
    max: 0.99,
    step_scale: 0.5,
};
// energy_capacity
const EC: TraitRange = TraitRange {
    min: 3.0,
    max: 250.0,
    step_scale: 100.0,
};
// speed_mult
const SM: TraitRange = TraitRange {
    min: 0.5,
    max: 20.0,
    step_scale: 20.0,
};
// mut_chance
const MC: TraitRange = TraitRange {
    min: 0.05,
    max: 1.0,
    step_scale: 0.5,
};
// metabolism
const ME: TraitRange = TraitRange {
    min: 0.5,
    max: 20.0,
    step_scale: 20.0,
};
// lifespan
const LF: TraitRange = TraitRange {
    min: 20.0,
    max: 1200.0,
    step_scale: 100.0,
};
// vision
const VI: TraitRange = TraitRange {
    min: 100.0,
    max: 8000.0,
    step_scale: 500.0,
};
// sexuality
const SX: TraitRange = TraitRange {
    min: 0.0,
    max: 1.0,
    step_scale: 0.5,
};
// appendage_size
const AS: TraitRange = TraitRange {
    min: 0.5,
    max: 20.0,
    step_scale: 20.0,
};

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
        Self {
            thrust_ratio: rng.gen_range(TR.min..TR.max),
            mut_energy_appetite: rng.gen_range(MA.min..MA.max),
            merge_affinity: rng.gen_range(MF.min..MF.max),
            energy_capacity: rng.gen_range(EC.min..EC.max),
            speed_mult: rng.gen_range(SM.min..SM.max),
            mut_chance: rng.gen_range(MC.min..MC.max),
            metabolism: rng.gen_range(ME.min..ME.max),
            lifespan: rng.gen_range(LF.min..LF.max),
            vision: rng.gen_range(VI.min..VI.max),
            sexuality: rng.gen_range(SX.min..SX.max),
            appendage_size: rng.gen_range(AS.min..AS.max),
            brain: Brain::random(rng),
        }
    }

    /// Produce a mutated copy with jittered traits and brain weights.
    pub fn mutate(&self, rng: &mut impl Rng) -> Self {
        let step = MUTATION_RATE();
        let mut clone = Self {
            thrust_ratio: mutation_jitter_apply(self.thrust_ratio, rng, step, &TR),
            mut_energy_appetite: mutation_jitter_apply(self.mut_energy_appetite, rng, step, &MA),
            merge_affinity: mutation_jitter_apply(self.merge_affinity, rng, step, &MF),
            energy_capacity: mutation_jitter_apply(self.energy_capacity, rng, step, &EC),
            speed_mult: mutation_jitter_apply(self.speed_mult, rng, step, &SM),
            mut_chance: mutation_jitter_apply(self.mut_chance, rng, step, &MC),
            metabolism: mutation_jitter_apply(self.metabolism, rng, step, &ME),
            lifespan: mutation_jitter_apply(self.lifespan, rng, step, &LF),
            vision: mutation_jitter_apply(self.vision, rng, step, &VI),
            sexuality: mutation_jitter_apply(self.sexuality, rng, step, &SX),
            appendage_size: mutation_jitter_apply(self.appendage_size, rng, step, &AS),
            brain: self.brain.clone(),
        };
        clone.brain.mutate(rng);
        clone
    }
}

/// Apply mutation jitter to a single trait value and clamp to its range.
fn mutation_jitter_apply(val: f32, rng: &mut impl Rng, step: f32, range: &TraitRange) -> f32 {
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
