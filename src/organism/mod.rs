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

#[derive(Clone, Copy)]
pub enum Action {
    Seek(Vec2),
    Mutate,
    Reproduce,
    Wander,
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
    pub sex: bool,
    pub memory: Memory,
    pub aggression: f32,
}

impl Organism {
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

    pub fn compatibility(&self, other: &Organism) -> f32 {
        let a = self.traits();
        let b = other.traits();
        let diff: f32 = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum();
        let avg = diff / a.len() as f32;
        avg
    }

    pub fn merge_with(&self, other: &Organism) -> bool {
        self.compatibility(other) >= self.genome.merge_affinity
    }

    pub fn best_thrust(&self, desired: Vec2) -> Vec2 {
        if desired == Vec2::ZERO || self.appendages.is_empty() {
            return Vec2::ZERO;
        }
        let mut total = Vec2::ZERO;
        for ap in &self.appendages {
            let health = (ap.hp / ap.max_hp).max(0.0);
            let proj = ap.dir.dot(desired).max(0.0);
            let danger_penalty = self.memory.dangerous_dirs[..self.memory.danger_count]
                .iter()
                .map(|&danger_dir| ap.dir.dot(danger_dir).max(0.0))
                .fold(0.0f32, |acc, x| acc.max(x));
            let risk_factor = 1.0 - danger_penalty * self.genome.risk_aversion * 0.5;
            total += ap.dir * proj * health * risk_factor.max(0.0);
        }
        total * self.genome.thrust_ratio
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
