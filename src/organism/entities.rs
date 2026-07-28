//! World entity types: food, poop, and corpses.

use macroquad::prelude::Vec2;

/// A food item on the ground.
///
/// `generation` tracks eat/poop cycles (after 5-6 cycles nutrients are exhausted).
pub struct Food {
    pub pos: Vec2,
    pub generation: u32,
}

/// Waste left after eating. Decays into food after `POOP_DECAY` seconds.
pub struct Poop {
    pub pos: Vec2,
    pub age: f32,
    pub generation: u32,
}

/// A dead organism. Decays into food after `CORPSE_DECAY_TIME` seconds.
pub struct Corpse {
    pub pos: Vec2,
    pub age: f32,
}
