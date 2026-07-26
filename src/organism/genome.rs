//! Heritable genome traits — all `f32` values that mutate and recombine across generations.

use rand::Rng;

use crate::constants::{APPENDAGE_MAX_SIZE, APPENDAGE_MIN_SIZE, MUTATION_RATE};

/// Heritable traits defining an organism's capabilities.
///
/// Every trait is an `f32` — mutated each generation so population diversity
/// emerges naturally. `recombine` picks the best trait from each parent, then mutates.
#[derive(Clone)]
pub struct Genome {
    pub thrust_ratio: f32,
    pub repro_threshold: f32,
    pub mut_energy_appetite: f32,
    pub merge_affinity: f32,
    pub energy_capacity: f32,
    pub speed_mult: f32,
    pub mut_chance: f32,
    pub metabolism: f32,
    pub lifespan: f32,
    pub vision: f32,
    pub sexuality: f32,
    pub food_memory_bias: f32,
    pub threat_avoidance: f32,
    pub risk_aversion: f32,
    pub appendage_size: f32,
}

impl Genome {
    /// Create a random genome with traits in their full range.
    pub fn random(rng: &mut impl Rng) -> Self {
        Self {
            thrust_ratio: rng.gen_range(0.1..0.9),
            repro_threshold: rng.gen_range(5.0..15.0),
            mut_energy_appetite: rng.gen_range(0.3..1.5),
            merge_affinity: rng.gen_range(0.3..0.95),
            energy_capacity: rng.gen_range(3.0..25.0),
            speed_mult: rng.gen_range(0.5..2.0),
            mut_chance: rng.gen_range(0.2..1.0),
            metabolism: rng.gen_range(0.5..2.0),
            lifespan: rng.gen_range(20.0..120.0),
            vision: rng.gen_range(100.0..800.0),
            sexuality: rng.gen_range(0.0..1.0),
            food_memory_bias: rng.gen_range(0.0..2.0),
            threat_avoidance: rng.gen_range(0.0..2.0),
            risk_aversion: rng.gen_range(0.0..2.0),
            appendage_size: rng.gen_range(APPENDAGE_MIN_SIZE..APPENDAGE_MAX_SIZE),
        }
    }

    /// Produce a mutated copy by adding `[-MUTATION_RATE, +MUTATION_RATE]` jitter
    /// to each trait and clamping to valid ranges.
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
            vision: (self.vision + rng.gen_range(-step * 50.0..step * 50.0)).clamp(100.0, 800.0),
            sexuality: (self.sexuality + rng.gen_range(-step * 0.5..step * 0.5)).clamp(0.0, 1.0),
            food_memory_bias: (self.food_memory_bias + rng.gen_range(-step * 2.0..step * 2.0))
                .clamp(0.0, 2.0),
            threat_avoidance: (self.threat_avoidance + rng.gen_range(-step * 2.0..step * 2.0))
                .clamp(0.0, 2.0),
            risk_aversion: (self.risk_aversion + rng.gen_range(-step * 2.0..step * 2.0))
                .clamp(0.0, 2.0),
            appendage_size: (self.appendage_size + rng.gen_range(-step * 2.0..step * 2.0))
                .clamp(APPENDAGE_MIN_SIZE, APPENDAGE_MAX_SIZE),
        }
    }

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
