use macroquad::prelude::{Rect, Vec2};
use rand::Rng;

use crate::constants::*;
use crate::organism::*;
use crate::quadtree::{QtItem, Qtree};
use crate::sim::Sim;

fn build_food_qt(foods: &[Food]) -> Qtree {
    let mut qt = Qtree::new(Rect::new(0.0, 0.0, WORLD_W, WORLD_H));
    for (i, food) in foods.iter().enumerate() {
        qt.insert(QtItem { pos: food.pos, id: i }, 0);
    }
    qt
}

// ponytail: tick every organism once — decide, act, move, feed, die.
// Returns newly spawned children.
pub fn process_organisms(sim: &mut Sim, dt: f32) -> Vec<Organism> {
    let mut food_eaten = vec![false; sim.foods.len()];
    let food_qt = build_food_qt(&sim.foods);
    let mut children = Vec::new();

    let mut i = 0;
    while i < sim.organisms.len() {
        let action = decide_for(sim, i, &food_eaten, &food_qt);
        apply_action(sim, i, action, &mut children);

        let org = &mut sim.organisms[i];
        let size_cost: f32 = org.appendages.iter().map(|a| a.size).sum();
        org.energy -= (BASAL_COST + size_cost * APPENDAGE_COST) * dt * org.genome.metabolism;
        org.age += dt;
        crate::sim::physics::move_organism(sim, i, action, dt);
        crate::sim::physics::update_springs(sim, i, dt);
        crate::sim::physics::eat(sim, i, &mut food_eaten, &food_qt);

        let starved = sim.organisms[i].energy <= 0.0;
        let expired = sim.organisms[i].age >= sim.organisms[i].genome.lifespan;
        if starved || expired {
            sim.corpses.push(Corpse {
                pos: sim.organisms[i].pos,
                age: 0.0,
                energy: sim.organisms[i].energy.max(0.0),
            });
            sim.organisms.swap_remove(i);
        } else {
            i += 1;
        }
    }

    let mut fe = food_eaten.into_iter();
    sim.foods.retain(|_| !fe.next().unwrap());
    children
}

// ponytail: queries food_qt for candidates within sensor range, filters out
// already-eaten, finds the nearest by squared distance — O(log food + k)
// instead of O(food).
pub fn decide_for(sim: &Sim, i: usize, food_eaten: &[bool], food_qt: &Qtree) -> Action {
    let range = sim.organisms[i].genome.vision;
    let pos = sim.organisms[i].pos;
    let mut candidates: Vec<usize> = Vec::new();

    food_qt.query(pos, range, &mut candidates);

    let nearest = candidates
        .iter()
        .filter(|&&j| !food_eaten[j])
        .min_by(|&a, &b| {
            sim.foods[*a]
                .pos
                .distance_squared(pos)
                .partial_cmp(&sim.foods[*b].pos.distance_squared(pos))
                .unwrap()
        })
        .map(|&j| &sim.foods[j]);

    sim.organisms[i].decide(nearest)
}

pub fn apply_action(sim: &mut Sim, i: usize, action: Action, children: &mut Vec<Organism>) {
    match action {
        Action::Reproduce => {
            let my_pos = sim.organisms[i].pos;
            let my_sex = sim.organisms[i].sex;
            let my_sexuality = sim.organisms[i].genome.sexuality;

            let partner = if my_sexuality > WINSIL_OR_YANDEL {
                (0..sim.organisms.len()).find(|&j| {
                    j != i
                        && sim.organisms[j].sex != my_sex
                        && sim.organisms[j].pos.distance(my_pos) < BODY_SIZE * 3.0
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
                let child_energy = (i_energy * 0.35 + p_energy * 0.35).max(3.0);
                sim.organisms[i].energy -= i_energy * 0.35;
                sim.organisms[pi].energy -= p_energy * 0.35;
                let child_genome = i_genome.recombine(&p_genome, &mut sim.rng);
                let child_memory = i_mem.recombine(&p_mem, &mut sim.rng);
                let child = Organism::new(
                    my_pos
                        + Vec2::new(
                            sim.rng.gen_range(-30.0..30.0),
                            sim.rng.gen_range(-30.0..30.0),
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
                let child_energy = (org.energy * 0.6).max(3.0);
                org.energy *= 0.4;
                let child_memory = org.memory.inherit(&mut sim.rng);
                let child = Organism::new(
                    org.pos
                        + Vec2::new(
                            sim.rng.gen_range(-30.0..30.0),
                            sim.rng.gen_range(-30.0..30.0),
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
        Action::Mutate => mutate_organism(sim, i),
        _ => {}
    }
}

fn mutate_organism(sim: &mut Sim, i: usize) {
    let org = &mut sim.organisms[i];
    if sim.rng.gen_range(0.0..1.0) >= org.genome.mut_chance {
        return;
    }

    org.energy -= org.genome.mut_energy_appetite;

    let can_grow = org.appendages.len() < MAX_APPENDAGES as usize;
    let grow = can_grow && (org.appendages.is_empty() || sim.rng.gen_bool(0.5));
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
            end_pos: parent_pos + dir * (half + APPENDAGE_LEN),
            end_vel: Vec2::ZERO,
            parent,
            hp: APPENDAGE_MAX_HP,
            max_hp: APPENDAGE_MAX_HP,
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
            ap.end_pos = parent_pos + ap.dir * (half + APPENDAGE_LEN);
            ap.end_vel = Vec2::ZERO;
        }
    }
}
