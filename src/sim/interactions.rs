//! Organism-organism interactions: cannibalism, merge, aggression decay, corpse cleanup.

use macroquad::prelude::Vec2;
use rand::Rng;
use rayon::prelude::*;

use crate::constants::*;
use crate::organism::*;
use crate::sim::Sim;

// ponytail: aggression decays over time; dead appendages get pruned.
pub fn decay_aggression(sim: &mut Sim, dt: f32) {
    for org in &mut sim.organisms {
        org.aggression = (org.aggression - AGGRESSION_DECAY * dt).max(0.0);
    }
    for org in &mut sim.organisms {
        org.prune_dead_limbs();
    }
}

// ponytail: organisms drained to zero energy by cannibalism or starvation
// leave empty corpses and are removed.
pub fn cleanup_corpses(sim: &mut Sim) {
    let mut victims = Vec::new();
    for org in &sim.organisms {
        if org.energy <= 0.0 {
            victims.push(Corpse {
                pos: org.pos,
                age: 0.0,
            });
        }
    }
    sim.corpses.extend(victims);
    sim.organisms.retain(|o| o.energy > 0.0);
}

// ponytail: cannibalism — starving organisms bite touching healthy prey.
// Aggression boosts rate and damage. Outer loop is parallel: each cannibal
// independently finds its victims; energy transfer applied sequentially.
pub fn try_cannibalize(sim: &mut Sim, dt: f32) {
    let n = sim.organisms.len();
    if n < 2 {
        return;
    }

    // Snapshot organism state for parallel read
    let energy: Vec<f32> = sim.organisms.iter().map(|o| o.energy).collect();
    let pos: Vec<Vec2> = sim.organisms.iter().map(|o| o.pos).collect();
    let aggression: Vec<f32> = sim.organisms.iter().map(|o| o.aggression).collect();
    let size_bonus: Vec<f32> = sim
        .organisms
        .iter()
        .map(|o| {
            o.appendages.iter().map(|a| a.size).sum::<f32>() / o.appendages.len().max(1) as f32
        })
        .collect();

    // Parallel: find all (cannibal, victim, bite_amount) pairs
    let bites: Vec<(usize, usize, f32)> = (0..n)
        .into_par_iter()
        .filter(|&i| energy[i] < CANNIBAL_THRESHOLD)
        .flat_map(|i| {
            let pi = pos[i];
            let agg = aggression[i];
            (0..n)
                .into_par_iter()
                .filter(|&j| {
                    j != i && energy[j] >= CANNIBAL_THRESHOLD && pi.distance(pos[j]) < BODY_SIZE
                })
                .map(|j| {
                    let bite = (CANNIBAL_RATE * (1.0 + agg) * dt).min(energy[j]);
                    (i, j, bite)
                })
                .collect::<Vec<_>>()
        })
        .collect();

    if bites.is_empty() {
        return;
    }

    // Sequential: apply energy transfers and side effects
    let mut deltas = vec![0.0f32; n];
    for (i, j, bite) in &bites {
        deltas[*i] += bite;
        deltas[*j] -= bite;
        let threat_pos = sim.organisms[*i].pos;
        sim.organisms[*i].aggression = (sim.organisms[*i].aggression + dt * 0.5).min(5.0);
        sim.organisms[*j].memory.record_threat(threat_pos);
        let sb = size_bonus[*i];
        for ap in &mut sim.organisms[*j].appendages {
            ap.hp -= CANNIBAL_DAMAGE * dt * sb;
        }
    }
    for k in 0..n {
        sim.organisms[k].energy += deltas[k];
    }
}

// ponytail: endosymbiosis merge — touching compatible organisms fuse into one.
// Each pays 20% energy. Keeps both body plans + best traits. Metabolism synergy.
pub fn try_merge(sim: &mut Sim) {
    let n = sim.organisms.len();
    if n < 2 {
        return;
    }

    let mut mergers = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let di = sim.organisms[i].pos.distance(sim.organisms[j].pos);
            if di > BODY_SIZE {
                continue;
            }
            if sim.organisms[i].merge_with(&sim.organisms[j])
                && sim.organisms[j].merge_with(&sim.organisms[i])
            {
                mergers.push((i, j));
            }
        }
    }

    if mergers.is_empty() {
        return;
    }

    let mut to_remove: Vec<usize> = Vec::new();
    let mut merged: Vec<Organism> = Vec::new();
    for (i, j) in mergers {
        if to_remove.contains(&i) || to_remove.contains(&j) {
            continue;
        }
        let a = &sim.organisms[i];
        let b = &sim.organisms[j];
        let merge_cost = 0.8;
        let e_a = a.energy * merge_cost;
        let e_b = b.energy * merge_cost;
        let genome = Genome {
            thrust_ratio: (a.genome.thrust_ratio + b.genome.thrust_ratio) * 0.5,
            repro_threshold: a.genome.repro_threshold.min(b.genome.repro_threshold),
            mut_energy_appetite: a
                .genome
                .mut_energy_appetite
                .min(b.genome.mut_energy_appetite),
            merge_affinity: (a.genome.merge_affinity + b.genome.merge_affinity) * 0.5,
            energy_capacity: a.genome.energy_capacity.max(b.genome.energy_capacity),
            speed_mult: a.genome.speed_mult.max(b.genome.speed_mult),
            mut_chance: (a.genome.mut_chance + b.genome.mut_chance) * 0.5,
            metabolism: a.genome.metabolism.min(b.genome.metabolism) * 0.85,
            lifespan: (a.genome.lifespan + b.genome.lifespan) * 0.5,
            vision: a.genome.vision.max(b.genome.vision),
            sexuality: (a.genome.sexuality + b.genome.sexuality) * 0.5,
            food_memory_bias: a.genome.food_memory_bias.max(b.genome.food_memory_bias),
            threat_avoidance: a.genome.threat_avoidance.max(b.genome.threat_avoidance),
            risk_aversion: a.genome.risk_aversion.max(b.genome.risk_aversion),
            appendage_size: (a.genome.appendage_size + b.genome.appendage_size) * 0.5,
        };
        let midpoint = (a.pos + b.pos) * 0.5;
        let offset = midpoint - b.pos;
        let mut aps = a.appendages.clone();
        let b_aps: Vec<Appendage> = b
            .appendages
            .iter()
            .map(|ap| {
                let mut p = *ap;
                p.end_pos += offset;
                if p.parent < 0 {
                    p.parent = -1;
                }
                p
            })
            .collect();
        aps.extend(b_aps);
        aps.truncate(MAX_APPENDAGES as usize);

        let child_gen = a.generation.max(b.generation) + 1;
        if child_gen > sim.max_generation {
            sim.max_generation = child_gen;
        }

        let merged_memory = a.memory.recombine(&b.memory, &mut sim.rng);
        let total_e = (a.energy + b.energy).max(1.0);
        let merged_age = (a.age * a.energy + b.age * b.energy) / total_e;
        let merged_org = Organism {
            pos: midpoint,
            vel: (a.vel + b.vel) * 0.5,
            energy: e_a + e_b,
            appendages: aps,
            genome,
            generation: child_gen,
            age: merged_age,
            sex: sim.rng.gen_bool(0.5),
            memory: merged_memory,
            aggression: a.aggression.max(b.aggression),
        };
        merged.push(merged_org);
        to_remove.push(j);
        to_remove.push(i);
    }

    to_remove.sort_unstable();
    to_remove.dedup();
    for &idx in to_remove.iter().rev() {
        sim.organisms.swap_remove(idx);
    }
    sim.organisms.extend(merged);
}
