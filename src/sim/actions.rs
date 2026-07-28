//! Organism decision-making, action execution, and the per-frame `process_organisms` tick.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use macroquad::prelude::{Rect, Vec2};
use rand::Rng;
use rayon::prelude::*;

use crate::constants::*;
use crate::organism::*;
use crate::quadtree::{QtItem, Qtree};
use crate::sim::Sim;
use crate::sim::physics;

fn build_food_qt(foods: &[Food]) -> Qtree {
    let mut qt = Qtree::new(Rect::new(0.0, 0.0, WORLD_W(), WORLD_H()));
    for (i, food) in foods.iter().enumerate() {
        qt.insert(
            QtItem {
                pos: food.pos,
                id: i,
            },
            0,
        );
    }
    qt
}

pub fn process_organisms(sim: &mut Sim, dt: f32) -> Vec<Organism> {
    let food_qt = build_food_qt(&sim.foods);
    let food_eaten: Vec<AtomicBool> = (0..sim.foods.len())
        .map(|_| AtomicBool::new(false))
        .collect();

    // Phase 1: Decide — parallel, read-only snapshot of world state
    let actions: Vec<Action> = (0..sim.organisms.len())
        .into_par_iter()
        .map(|i| {
            let org = &sim.organisms[i];
            let range = org.genome.vision;
            let pos = org.pos;
            let mut candidates = Vec::new();
            food_qt.query(pos, range, &mut candidates);
            let nearest = candidates
                .iter()
                .filter(|&&j| !food_eaten[j].load(Ordering::Relaxed))
                .min_by(|&a, &b| {
                    sim.foods[*a]
                        .pos
                        .distance_squared(pos)
                        .partial_cmp(&sim.foods[*b].pos.distance_squared(pos))
                        .unwrap()
                })
                .map(|&j| &sim.foods[j]);
            org.decide(nearest)
        })
        .collect();

    // Phase 2: Apply actions — sequential (can pair-read other organisms)
    let mut children = Vec::new();
    for (i, action) in actions.iter().enumerate() {
        apply_action(sim, i, *action, &mut children);
    }

    // Phase 3: Tick (energy, move, springs, eat) — parallel per-organism.
    // food_eaten uses AtomicBool so concurrent eat calls don't race.
    // Poops go into a shared Mutex<Vec<Poop>>; corpses are collected
    // via dead_flags and applied sequentially.
    let poops: Mutex<Vec<Poop>> = Mutex::new(Vec::new());
    let dead_flags: Mutex<Vec<bool>> =
        Mutex::new((0..sim.organisms.len()).map(|_| false).collect());

    sim.organisms
        .par_iter_mut()
        .enumerate()
        .for_each(|(i, org)| {
            let mut rng = rand::thread_rng();

            let size_cost: f32 = org.appendages.iter().map(|a| a.size).sum();
            org.energy -=
                (BASAL_COST() + size_cost * APPENDAGE_COST()) * dt * org.genome.metabolism;
            org.age += dt;

            physics::move_organism(org, &mut rng, actions[i], dt);
            physics::update_springs(org, dt);
            physics::eat(org, &sim.foods, &food_eaten, &food_qt, &poops);

            // Hebbian plasticity: recompute forward pass, then update weights
            {
                let mut h_inp = [0.0f32; N_INPUT];
                let mut candidates = Vec::new();
                food_qt.query(org.pos, org.genome.vision, &mut candidates);
                let nearest = candidates
                    .iter()
                    .filter(|&&j| !food_eaten[j].load(Ordering::Relaxed))
                    .min_by(|&a, &b| {
                        sim.foods[*a]
                            .pos
                            .distance_squared(org.pos)
                            .partial_cmp(&sim.foods[*b].pos.distance_squared(org.pos))
                            .unwrap()
                    })
                    .map(|&j| &sim.foods[j]);

                if let Some(food) = nearest {
                    let dir = (food.pos - org.pos).normalize_or_zero();
                    h_inp[0] = dir.x;
                    h_inp[1] = dir.y;
                    h_inp[2] = (org.pos.distance(food.pos) / org.genome.vision).min(1.0);
                } else {
                    h_inp[2] = 1.0;
                }
                h_inp[3] = (org.energy / org.genome.energy_capacity).clamp(0.0, 1.0);
                h_inp[4] = (org.age / org.genome.lifespan).clamp(0.0, 1.0);
                h_inp[5] = (org.appendages.len() as f32 / MAX_APPENDAGES() as f32).min(1.0);
                h_inp[6] = (org.aggression / NORM_AGGRESSION()).clamp(0.0, 1.0);
                h_inp[7] = org.memory.food_count as f32 / MEMORY_MAX_SIZE as f32;

                let (hidden, output) = org.genome.brain.compute(&h_inp);
                org.genome.brain.hebbian_update(&h_inp, &hidden, &output);
            }

            dead_flags.lock().unwrap()[i] = org.energy <= 0.0 || org.age >= org.genome.lifespan;
        });

    // Phase 4: Collect corpses for dead organisms (sequential swap_remove)
    let mut dead_flags = dead_flags.into_inner().unwrap();
    let mut i = 0;
    while i < sim.organisms.len() {
        if dead_flags[i] {
            sim.corpses.push(Corpse {
                pos: sim.organisms[i].pos,
                age: 0.0,
            });
            sim.organisms.swap_remove(i);
            dead_flags.swap_remove(i);
        } else {
            i += 1;
        }
    }

    sim.poops.extend(poops.into_inner().unwrap());

    // Remove eaten food
    let mut fe = food_eaten.into_iter().map(|a| a.load(Ordering::Relaxed));
    sim.foods.retain(|_| !fe.next().unwrap());

    children
}

pub fn apply_action(sim: &mut Sim, i: usize, action: Action, children: &mut Vec<Organism>) {
    match action {
        Action::Reproduce => {
            let r = REPRODUCTION_BOUNDS();
            let min_repro = (sim.organisms[i].genome.energy_capacity * r.min_energy_ratio).max(r.min_energy_floor);
            if sim.organisms[i].energy < min_repro
                || sim.organisms.len() + children.len() >= ORGANISM_CAP()
            {
                return;
            }
            let my_pos = sim.organisms[i].pos;
            let my_sex = sim.organisms[i].sex;
            let my_sexuality = sim.organisms[i].genome.sexuality;

            let partner = if my_sexuality > WINSIL_OR_YANDEL() {
                (0..sim.organisms.len()).find(|&j| {
                    j != i
                        && sim.organisms[j].sex != my_sex
                        && sim.organisms[j].pos.distance(my_pos) < BODY_SIZE() * r.mate_search_mult
                })
            } else {
                None
            };

            if let Some(pi) = partner {
                let i_energy = sim.organisms[i].energy;
                let p_energy = sim.organisms[pi].energy;
                let i_genome = sim.organisms[i].genome.clone();
                let p_genome = sim.organisms[pi].genome.clone();
                let i_ap = sim.organisms[i].appendages.clone();
                let i_mem = sim.organisms[i].memory.clone();
                let p_mem = sim.organisms[pi].memory.clone();
                let i_gen = sim.organisms[i]
                    .generation
                    .max(sim.organisms[pi].generation)
                    + 1;
                let child_energy = (i_energy * r.sexual_energy_share + p_energy * r.sexual_energy_share).max(r.child_min_energy);
                sim.organisms[i].energy -= i_energy * r.sexual_energy_share;
                sim.organisms[pi].energy -= p_energy * r.sexual_energy_share;
                let child_genome = i_genome.recombine(&p_genome, &mut sim.rng);
                let child_memory = i_mem.recombine(&p_mem, &mut sim.rng);
                let child = Organism::new(
                    my_pos
                        + Vec2::new(
                            sim.rng.gen_range(-r.child_scatter..r.child_scatter),
                            sim.rng.gen_range(-r.child_scatter..r.child_scatter),
                        ),
                    child_energy,
                    child_genome,
                    i_gen,
                    i_ap,
                    sim.rng.gen_bool(0.5),
                    child_memory,
                );
                if child.generation > sim.max_generation {
                    sim.max_generation = child.generation;
                }
                children.push(child);
            } else {
                let org = &mut sim.organisms[i];
                let child_energy = (org.energy * r.asexual_parent_keep).max(r.child_min_energy);
                org.energy *= 1.0 - r.asexual_parent_keep;
                let child_memory = org.memory.inherit(&mut sim.rng);
                let child = Organism::new(
                    org.pos
                        + Vec2::new(
                            sim.rng.gen_range(-r.child_scatter..r.child_scatter),
                            sim.rng.gen_range(-r.child_scatter..r.child_scatter),
                        ),
                    child_energy,
                    org.genome.mutate(&mut sim.rng),
                    org.generation + 1,
                    org.appendages.clone(),
                    sim.rng.gen_bool(0.5),
                    child_memory,
                );
                if child.generation > sim.max_generation {
                    sim.max_generation = child.generation;
                }
                children.push(child);
            }
        }
        Action::Mutate => {
            let org = &sim.organisms[i];
            if org.energy >= org.genome.mut_energy_appetite {
                mutate_organism(sim, i);
            }
        }
        _ => {}
    }
}

fn mutate_organism(sim: &mut Sim, i: usize) {
    let org = &mut sim.organisms[i];
    if sim.rng.gen_range(0.0..1.0) >= org.genome.mut_chance {
        return;
    }

    org.energy -= org.genome.mut_energy_appetite;

    let can_grow = org.appendages.len() < MAX_APPENDAGES() as usize;
    let grow = can_grow && (org.appendages.is_empty() || sim.rng.gen_bool(REPRODUCTION_BOUNDS().mutate_grow_chance as f64));
    if grow {
        let parent = if org.appendages.is_empty() {
            -1
        } else {
            sim.rng.gen_range(0..org.appendages.len()) as i32
        };

        let parent_pos = if parent < 0 {
            org.pos
        } else {
            org.appendages[parent as usize].end_pos
        };

        let dir = random_dir(&mut sim.rng);
        let half = parent_half(parent);
        org.appendages.push(Appendage {
            dir,
            end_pos: parent_pos + dir * (half + APPENDAGE_LEN()),
            end_vel: Vec2::ZERO,
            parent,
            hp: APPENDAGE_MAX_HP(),
            max_hp: APPENDAGE_MAX_HP(),
            size: org.genome.appendage_size,
        });
    } else {
        let idx = sim.rng.gen_range(0..org.appendages.len());
        let (parent, parent_pos) = {
            let ap = &org.appendages[idx];
            let pp = if ap.parent < 0 {
                org.pos
            } else {
                org.appendages[ap.parent as usize].end_pos
            };
            (ap.parent, pp)
        };
        if let Some(ap) = org.appendages.get_mut(idx) {
            ap.dir = random_dir(&mut sim.rng);
            let half = parent_half(parent);
            ap.end_pos = parent_pos + ap.dir * (half + APPENDAGE_LEN());
            ap.end_vel = Vec2::ZERO;
        }
    }
}
