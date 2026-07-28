//! Organism type, its genome, appendages, memory, and related entities.

use macroquad::prelude::Vec2;

mod appendage;
mod brain;
mod entities;
mod genome;
mod memory;

pub use appendage::{Appendage, make_appendages, parent_half, random_dir};
pub use brain::{Brain, N_INPUT};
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

    /// Decide what to do this tick using a feedforward neural network.
    pub fn decide(&self, nearest_food: Option<&Food>) -> Action {
        use crate::constants::{MAX_APPENDAGES, MEMORY_MAX_SIZE};

        let mut inputs = [0.0f32; 8];

        if let Some(food) = nearest_food {
            let dir = (food.pos - self.pos).normalize_or_zero();
            inputs[0] = dir.x;
            inputs[1] = dir.y;
            inputs[2] = (self.pos.distance(food.pos) / self.genome.vision).min(1.0);
        } else {
            inputs[2] = 1.0;
        }

        inputs[3] = (self.energy / self.genome.energy_capacity).clamp(0.0, 1.0);
        inputs[4] = (self.age / self.genome.lifespan).clamp(0.0, 1.0);
        inputs[5] = (self.appendages.len() as f32 / MAX_APPENDAGES() as f32).min(1.0);
        inputs[6] = (self.aggression / crate::constants::NORM_AGGRESSION()).clamp(0.0, 1.0);
        inputs[7] = self.memory.food_count as f32 / MEMORY_MAX_SIZE as f32;

        match self.genome.brain.forward(&inputs) {
            Action::Seek(_) => {
                if let Some(food) = nearest_food {
                    Action::Seek(food.pos)
                } else {
                    Action::Wander
                }
            }
            other => other,
        }
    }

    fn traits(&self) -> [f32; 3] {
        let n = self.appendages.len() as f32;
        let speed = (self.genome.thrust_ratio * n / crate::constants::NORM_APPENDAGE()).clamp(0.0, 1.0);
        let efficiency = (1.0 - self.genome.mut_energy_appetite / crate::constants::NORM_APPETITE()).clamp(0.0, 1.0);
        let coverage = (n / crate::constants::NORM_APPENDAGE()).clamp(0.0, 1.0);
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
