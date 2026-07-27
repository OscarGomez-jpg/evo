//! Heritable genome traits — all `f32` values that mutate and recombine across generations.

use rand::Rng;

use crate::constants::MUTATION_RATE;

/// (min, max, step_scale) — clamp range and mutation step multiplier for a trait.
struct TraitRange {
    pub min: f32,
    pub max: f32,
    pub step_scale: f32,
}

// thrust_ratio — how much of the thrust vector is converted to acceleration.
const TR: TraitRange = TraitRange {
    min: 0.0,
    max: 1.0,
    step_scale: 1.0,
};

// repro_threshold — energy level at which the organism reproduces.
const RT: TraitRange = TraitRange {
    min: 3.0,
    max: 25.0,
    step_scale: 10.0,
};

// mut_energy_appetite — energy consumed when mutating/growing a new appendage.
const MA: TraitRange = TraitRange {
    min: 0.2,
    max: 4.0,
    step_scale: 2.0,
};

// merge_affinity — compatibility threshold for endosymbiotic merging (higher = pickier).
const MF: TraitRange = TraitRange {
    min: 0.1,
    max: 0.99,
    step_scale: 0.5,
};

// energy_capacity — maximum energy this organism can store.
const EC: TraitRange = TraitRange {
    min: 3.0,
    max: 25.0,
    step_scale: 10.0,
};

// speed_mult — movement speed multiplier.
const SM: TraitRange = TraitRange {
    min: 0.5,
    max: 2.0,
    step_scale: 2.0,
};

// mut_chance — probability of gaining a mutation per offspring (0..1).
const MC: TraitRange = TraitRange {
    min: 0.05,
    max: 1.0,
    step_scale: 0.5,
};

// metabolism — metabolic rate multiplier (higher = faster energy drain).
const ME: TraitRange = TraitRange {
    min: 0.5,
    max: 2.0,
    step_scale: 2.0,
};

// lifespan — maximum age in seconds before natural death.
const LF: TraitRange = TraitRange {
    min: 20.0,
    max: 120.0,
    step_scale: 10.0,
};

// vision — sight range in pixels for detecting food.
const VI: TraitRange = TraitRange {
    min: 100.0,
    max: 800.0,
    step_scale: 50.0,
};

// sexuality — probability of sexual reproduction (vs asexual).
const SX: TraitRange = TraitRange {
    min: 0.0,
    max: 1.0,
    step_scale: 0.5,
};

// food_memory_bias — tendency to steer toward remembered food hotspot locations.
const FB: TraitRange = TraitRange {
    min: 0.0,
    max: 2.0,
    step_scale: 2.0,
};

// threat_avoidance — strength of aversion to directions where threats were encountered.
const TA: TraitRange = TraitRange {
    min: 0.0,
    max: 2.0,
    step_scale: 2.0,
};

// risk_aversion — penalty applied to thrust toward dangerous directions.
const RA: TraitRange = TraitRange {
    min: 0.0,
    max: 2.0,
    step_scale: 2.0,
};

// appendage_size — size multiplier for appendages (affects thrust, energy cost, damage).
const AS: TraitRange = TraitRange {
    min: 0.5,
    max: 2.0,
    step_scale: 2.0,
};

/// Heritable traits defining an organism's capabilities.
///
/// Every trait is an `f32` — mutated each generation so population diversity
/// emerges naturally. `recombine` picks the best trait from each parent, then mutates.
#[derive(Clone)]
pub struct Genome {
    /// Fraction of thrust vector applied as acceleration (0..1).
    pub thrust_ratio: f32,
    /// Energy threshold to trigger reproduction.
    pub repro_threshold: f32,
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
    /// How strongly the organism steers toward remembered food hotspots.
    pub food_memory_bias: f32,
    /// Strength of aversion to directions with past threats.
    pub threat_avoidance: f32,
    /// Penalty on thrust when heading toward a dangerous direction.
    pub risk_aversion: f32,
    /// Size multiplier for appendages (thrust, energy cost, damage scale with this).
    pub appendage_size: f32,
}

impl Genome {
    /// Create a random genome with traits in their full range.
    pub fn random(rng: &mut impl Rng) -> Self {
        Self {
            thrust_ratio: rng.gen_range(TR.min..TR.max),
            repro_threshold: rng.gen_range(RT.min..RT.max),
            mut_energy_appetite: rng.gen_range(MA.min..MA.max),
            merge_affinity: rng.gen_range(MF.min..MF.max),
            energy_capacity: rng.gen_range(EC.min..EC.max),
            speed_mult: rng.gen_range(SM.min..SM.max),
            mut_chance: rng.gen_range(MC.min..MC.max),
            metabolism: rng.gen_range(ME.min..ME.max),
            lifespan: rng.gen_range(LF.min..LF.max),
            vision: rng.gen_range(VI.min..VI.max),
            sexuality: rng.gen_range(SX.min..SX.max),
            food_memory_bias: rng.gen_range(FB.min..FB.max),
            threat_avoidance: rng.gen_range(TA.min..TA.max),
            risk_aversion: rng.gen_range(RA.min..RA.max),
            appendage_size: rng.gen_range(AS.min..AS.max),
        }
    }

    /// Produce a mutated copy by adding `[-MUTATION_RATE, +MUTATION_RATE]` jitter
    /// to each trait and clamping to valid ranges.
    pub fn mutate(&self, rng: &mut impl Rng) -> Self {
        let step = MUTATION_RATE;
        Self {
            thrust_ratio: mutation_jitter_apply(self.thrust_ratio, rng, step, &TR),
            repro_threshold: mutation_jitter_apply(self.repro_threshold, rng, step, &RT),
            mut_energy_appetite: mutation_jitter_apply(self.mut_energy_appetite, rng, step, &MA),
            merge_affinity: mutation_jitter_apply(self.merge_affinity, rng, step, &MF),
            energy_capacity: mutation_jitter_apply(self.energy_capacity, rng, step, &EC),
            speed_mult: mutation_jitter_apply(self.speed_mult, rng, step, &SM),
            mut_chance: mutation_jitter_apply(self.mut_chance, rng, step, &MC),
            metabolism: mutation_jitter_apply(self.metabolism, rng, step, &ME),
            lifespan: mutation_jitter_apply(self.lifespan, rng, step, &LF),
            vision: mutation_jitter_apply(self.vision, rng, step, &VI),
            sexuality: mutation_jitter_apply(self.sexuality, rng, step, &SX),
            food_memory_bias: mutation_jitter_apply(self.food_memory_bias, rng, step, &FB),
            threat_avoidance: mutation_jitter_apply(self.threat_avoidance, rng, step, &TA),
            risk_aversion: mutation_jitter_apply(self.risk_aversion, rng, step, &RA),
            appendage_size: mutation_jitter_apply(self.appendage_size, rng, step, &AS),
        }
    }
}

/// Apply mutation jitter to a single trait value and clamp to its range.
fn mutation_jitter_apply(val: f32, rng: &mut impl Rng, step: f32, range: &TraitRange) -> f32 {
    (val + rng.gen_range(-step * range.step_scale..step * range.step_scale))
        .clamp(range.min, range.max)
}

impl Genome {
    /// Sexual recombination: pick the best trait from each parent, then mutate.
    /// This makes sexual reproduction superior to asexual — offspring inherit the
    /// stronger stats from both parents instead of pure random mutation.
    pub fn recombine(&self, other: &Genome, rng: &mut impl Rng) -> Self {
        Self {
            thrust_ratio: self.thrust_ratio.max(other.thrust_ratio),
            repro_threshold: self.repro_threshold.min(other.repro_threshold),
            mut_energy_appetite: self.mut_energy_appetite.min(other.mut_energy_appetite),
            merge_affinity: (self.merge_affinity + other.merge_affinity) * 0.5,
            energy_capacity: self.energy_capacity.max(other.energy_capacity),
            speed_mult: self.speed_mult.max(other.speed_mult),
            mut_chance: (self.mut_chance + other.mut_chance) * 0.5,
            metabolism: self.metabolism.min(other.metabolism),
            lifespan: (self.lifespan + other.lifespan) * 0.5,
            vision: self.vision.max(other.vision),
            sexuality: (self.sexuality + other.sexuality) * 0.5,
            food_memory_bias: self.food_memory_bias.max(other.food_memory_bias),
            threat_avoidance: self.threat_avoidance.max(other.threat_avoidance),
            risk_aversion: self.risk_aversion.max(other.risk_aversion),
            appendage_size: (self.appendage_size + other.appendage_size) * 0.5,
        }
        .mutate(rng)
    }
}
