//! Food lifecycle: daytime spawning, poop-to-food decay, corpse-to-food decay.

use macroquad::prelude::vec2;
use rand::Rng;

use crate::constants::*;
use crate::organism::Food;
use crate::sim::Sim;

// ponytail: spawn food patches during day, nothing at night.
pub fn spawn_food(sim: &mut Sim, dt: f32) {
    if sim.is_day() {
        sim.food_accum += FOOD_SPAWN_PER_SEC * dt;
    } else {
        sim.food_accum = 0.0;
    }

    while sim.food_accum >= FOOD_PATCH_SIZE as f32 {
        sim.food_accum -= FOOD_PATCH_SIZE as f32;

        if sim.bio_count() + FOOD_PATCH_SIZE > FOOD_CAP {
            break;
        }

        let cx = sim.rng.gen_range(0.0..WORLD_W);
        let cy = sim.rng.gen_range(0.0..WORLD_H);
        for _ in 0..FOOD_PATCH_SIZE {
            let angle = sim.rng.gen_range(0.0..std::f32::consts::TAU);
            let r = sim.rng.gen_range(0.0f32..1.0).powf(2.0) * FOOD_PATCH_RADIUS;
            sim.foods.push(Food {
                pos: vec2(
                    (cx + angle.cos() * r).clamp(0.0, WORLD_W),
                    (cy + angle.sin() * r).clamp(0.0, WORLD_H),
                ),
                generation: 0,
                decay_duration: 0.0,
            });
        }
    }
}

pub fn decay_poops(sim: &mut Sim, dt: f32) {
    let decay_time = sim.poop_decay_time();
    let mut j = 0;
    while j < sim.poops.len() {
        sim.poops[j].age += dt;
        if sim.poops[j].age >= decay_time {
            if sim.poops[j].generation < 6 && sim.bio_count() < FOOD_CAP {
                sim.foods.push(Food {
                    pos: sim.poops[j].pos,
                    generation: sim.poops[j].generation,
                    decay_duration: decay_time,
                });
            }
            sim.poops.swap_remove(j);
        } else {
            j += 1;
        }
    }
}

pub fn decay_corpses(sim: &mut Sim, dt: f32) {
    let mut j = 0;
    while j < sim.corpses.len() {
        sim.corpses[j].age += dt;
        if sim.corpses[j].age >= CORPSE_DECAY_TIME {
            if sim.bio_count() + CORPSE_FOOD_COUNT <= FOOD_CAP {
                for _ in 0..CORPSE_FOOD_COUNT {
                    let angle = sim.rng.gen_range(0.0..std::f32::consts::TAU);
                    let r = sim.rng.gen_range(0.0..30.0);
                    sim.foods.push(Food {
                        pos: vec2(
                            (sim.corpses[j].pos.x + angle.cos() * r).clamp(0.0, WORLD_W),
                            (sim.corpses[j].pos.y + angle.sin() * r).clamp(0.0, WORLD_H),
                        ),
                        generation: 0,
                        decay_duration: 0.0,
                    });
                }
            }
            sim.corpses.swap_remove(j);
        } else {
            j += 1;
        }
    }
}
