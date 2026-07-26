//! Organism type, its genome, appendages, memory, and related entities.

use macroquad::prelude::Vec2;

use crate::constants::MAX_APPENDAGES;

mod appendage;
mod entities;
mod genome;
mod memory;

pub use appendage::{Appendage, make_appendages, parent_half, random_dir};
pub use entities::{Corpse, Food, Poop};
pub use genome::Genome;
pub use memory::Memory;

/// An action an organism can take during its tick.
#[derive(Clone, Copy)]
pub enum Action {
    Seek(Vec2),
    Mutate,
    Reproduce,
    Wander,
}

/// A living agent in the simulation.
///
/// Has a position, velocity, energy, genome, tree-structured appendages,
/// inherited memory, and an aggression stat that grows with cannibalism.
#[derive(Clone)]
pub struct Organism {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Current energy — drain per tick, gained from eating. Zero = death.
    pub energy: f32,
    pub appendages: Vec<Appendage>,
    pub genome: Genome,
    /// Generation number (incremented at birth).
    pub generation: u32,
    /// Age in seconds. When it exceeds `genome.lifespan`, the organism dies.
    pub age: f32,
    /// Biological sex: `true` = male, `false` = female. Drives sexual reproduction.
    pub sex: bool,
    pub memory: Memory,
    /// Aggression (0..5) — increases with cannibalism, decays over time.
    /// Boosts cannibal rate and damage dealt.
    pub aggression: f32,
}

impl Organism {
    /// Create a new organism at `pos` with the given energy, genome, and appendages.
    pub fn new(
        pos: Vec2,
        energy: f32,
        genome: Genome,
        generation: u32,
        appendages: Vec<Appendage>,
        sex: bool,
        memory: Memory,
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
            memory,
            aggression: 0.0,
        }
    }

    /// Decide what to do this tick based on energy level, nearby food, and memory.
    ///
    /// Priority order: reproduce (if energy above threshold) → mutate (if limbless)
    /// → seek safe food → seek remembered hotspot → mutate → wander.
    pub fn decide(&self, nearest_food: Option<&Food>) -> Action {
        let life_fraction = self.age / self.genome.lifespan;
        let floor = 2.0_f32;
        let effective_threshold =
            self.genome.repro_threshold * (1.0 - life_fraction) + floor * life_fraction;

        if self.energy >= effective_threshold {
            return Action::Reproduce;
        }

        if self.appendages.is_empty() && self.energy >= 1.0 {
            return Action::Mutate;
        }

        if let Some(food) = nearest_food {
            let near_threat = self.memory.threats[..self.memory.threat_count]
                .iter()
                .any(|&threat_pos| threat_pos.distance(food.pos) < 100.0);
            if near_threat && self.genome.threat_avoidance > 1.0 {
            } else {
                return Action::Seek(food.pos);
            }
        }

        if self.memory.food_count > 0 && self.genome.food_memory_bias > 2.0 {
            let nearest_hotspot = self.memory.food_hotspots[..self.memory.food_count]
                .iter()
                .min_by(|a, b| {
                    a.distance_squared(self.pos)
                        .partial_cmp(&b.distance_squared(self.pos))
                        .unwrap()
                })
                .copied();
            if let Some(hotspot) = nearest_hotspot {
                return Action::Seek(hotspot);
            }
        }

        if self.energy >= self.genome.mut_energy_appetite * 0.7
            && (self.appendages.len() < MAX_APPENDAGES as usize || !self.appendages.is_empty())
        {
            return Action::Mutate;
        }
        Action::Wander
    }

    fn traits(&self) -> [f32; 3] {
        let n = self.appendages.len() as f32;
        let speed = (self.genome.thrust_ratio * n / 20.0).clamp(0.0, 1.0);
        let efficiency = (1.0 - self.genome.mut_energy_appetite / 4.0).clamp(0.0, 1.0);
        let coverage = (n / 20.0).clamp(0.0, 1.0);
        [speed, efficiency, coverage]
    }

    /// How complementary two organisms' trait vectors are (0 = identical, 1 = fully complementary).
    /// High difference per trait means one is strong where the other is weak.
    pub fn compatibility(&self, other: &Organism) -> f32 {
        let a = self.traits();
        let b = other.traits();
        let diff: f32 = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum();
        let avg = diff / a.len() as f32;
        avg
    }

    /// Returns `true` if `other` is complementary enough to merge with, based on
    /// `compatibility >= self.genome.merge_affinity`.
    pub fn merge_with(&self, other: &Organism) -> bool {
        self.compatibility(other) >= self.genome.merge_affinity
    }

    pub fn prune_dead_limbs(&mut self) {
        loop {
            let mut removed = false;
            let mut i = 0;
            while i < self.appendages.len() {
                if self.appendages[i].hp <= 0.0 {
                    for j in 0..self.appendages.len() {
                        if self.appendages[j].parent == i as i32 {
                            self.appendages[j].hp = 0.0;
                        }
                    }
                    self.appendages.swap_remove(i);
                    let old_len = self.appendages.len();
                    for ap in &mut self.appendages {
                        if ap.parent == old_len as i32 {
                            ap.parent = i as i32;
                        }
                    }
                    removed = true;
                } else {
                    i += 1;
                }
            }
            if !removed {
                break;
            }
        }
    }
}
