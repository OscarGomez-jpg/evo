//! Inherited behavioral memory — organisms learn from experience and pass knowledge to offspring.

use macroquad::prelude::{Vec2, vec2};
use rand::Rng;

use crate::constants::{MEMORY_INHERIT_RATE, MEMORY_MAX_SIZE, MEMORY_MUTATION_JITTER};

/// Inherited behavioral memory with fixed-size ring buffers (no heap alloc overhead).
///
/// Food hotspots guide foraging, threats trigger avoidance, dangerous directions
/// inhibit movement. Memory is heritable with mutation (position jitter + random
/// deletion). Fixed-size arrays avoid 3 heap allocations per organism.
#[derive(Clone)]
pub struct Memory {
    pub food_hotspots: [Vec2; MEMORY_MAX_SIZE],
    pub food_count: usize,
    pub threats: [Vec2; MEMORY_MAX_SIZE],
    pub threat_count: usize,
    pub dangerous_dirs: [Vec2; MEMORY_MAX_SIZE],
    pub danger_count: usize,
    pub food_decay_times: [f32; MEMORY_MAX_SIZE],
    pub food_decay_count: usize,
}

impl Memory {
    /// Create an empty memory.
    pub fn new() -> Self {
        Self {
            food_hotspots: [Vec2::ZERO; MEMORY_MAX_SIZE],
            food_count: 0,
            threats: [Vec2::ZERO; MEMORY_MAX_SIZE],
            threat_count: 0,
            dangerous_dirs: [Vec2::ZERO; MEMORY_MAX_SIZE],
            danger_count: 0,
            food_decay_times: [0.0; MEMORY_MAX_SIZE],
            food_decay_count: 0,
        }
    }

    pub fn record_food(&mut self, pos: Vec2) {
        if self.food_count >= MEMORY_MAX_SIZE {
            self.food_hotspots.copy_within(1.., 0);
            self.food_hotspots[MEMORY_MAX_SIZE - 1] = pos;
        } else {
            self.food_hotspots[self.food_count] = pos;
            self.food_count += 1;
        }
    }

    pub fn record_threat(&mut self, pos: Vec2) {
        if self.threat_count >= MEMORY_MAX_SIZE {
            self.threats.copy_within(1.., 0);
            self.threats[MEMORY_MAX_SIZE - 1] = pos;
        } else {
            self.threats[self.threat_count] = pos;
            self.threat_count += 1;
        }
    }

    pub fn record_danger(&mut self, dir: Vec2) {
        if self.danger_count >= MEMORY_MAX_SIZE {
            self.dangerous_dirs.copy_within(1.., 0);
            self.dangerous_dirs[MEMORY_MAX_SIZE - 1] = dir;
        } else {
            self.dangerous_dirs[self.danger_count] = dir;
            self.danger_count += 1;
        }
    }

    pub fn record_food_decay(&mut self, duration: f32) {
        if self.food_decay_count >= MEMORY_MAX_SIZE {
            self.food_decay_times.copy_within(1.., 0);
            self.food_decay_times[MEMORY_MAX_SIZE - 1] = duration;
        } else {
            self.food_decay_times[self.food_decay_count] = duration;
            self.food_decay_count += 1;
        }
    }

    pub fn inherit(&self, rng: &mut impl Rng) -> Self {
        let mut result = Self::new();
        for &pos in self.food_hotspots[..self.food_count].iter() {
            if rng.gen_range(0.0..1.0) < MEMORY_INHERIT_RATE {
                let jittered = pos
                    + vec2(
                        rng.gen_range(-MEMORY_MUTATION_JITTER..MEMORY_MUTATION_JITTER),
                        rng.gen_range(-MEMORY_MUTATION_JITTER..MEMORY_MUTATION_JITTER),
                    );
                result.record_food(jittered);
            }
        }

        for &pos in self.threats[..self.threat_count].iter() {
            if rng.gen_range(0.0..1.0) < MEMORY_INHERIT_RATE {
                let jittered = pos
                    + vec2(
                        rng.gen_range(-MEMORY_MUTATION_JITTER..MEMORY_MUTATION_JITTER),
                        rng.gen_range(-MEMORY_MUTATION_JITTER..MEMORY_MUTATION_JITTER),
                    );
                result.record_threat(jittered);
            }
        }

        for &dir in self.dangerous_dirs[..self.danger_count].iter() {
            if rng.gen_range(0.0..1.0) < MEMORY_INHERIT_RATE {
                result.record_danger(dir);
            }
        }

        for &t in self.food_decay_times[..self.food_decay_count].iter() {
            if rng.gen_range(0.0..1.0) < MEMORY_INHERIT_RATE {
                result.record_food_decay(t);
            }
        }

        result
    }

    pub fn recombine(&self, other: &Memory, rng: &mut impl Rng) -> Self {
        let mut combined = self.clone();
        for &pos in other.food_hotspots[..other.food_count].iter() {
            combined.record_food(pos);
        }

        for &pos in other.threats[..other.threat_count].iter() {
            combined.record_threat(pos);
        }

        for &dir in other.dangerous_dirs[..other.danger_count].iter() {
            combined.record_danger(dir);
        }

        for &t in other.food_decay_times[..other.food_decay_count].iter() {
            combined.record_food_decay(t);
        }

        combined.inherit(rng)
    }
}
