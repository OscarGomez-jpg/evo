use macroquad::prelude::{Rect, Vec2, vec2};
use rand::Rng;

use crate::constants::*;
use crate::organism::*;
use crate::quadtree::{QtItem, Qtree};
use crate::sim::Sim;

// ponytail: "single mind" + worry. Body picks one heading; each limb fires
// along its own axis toward a jittered copy of that heading. Low energy
// cranks urgency (harder swim, wider flail).
pub fn move_organism(sim: &mut Sim, i: usize, action: Action, dt: f32) {
    let urgency = {
        let e = sim.organisms[i].energy;
        1.0 + WORRY_MULT * ((LOW_ENERGY - e).max(0.0) / LOW_ENERGY)
    };
    let body_heading = match action {
        Action::Seek(food_pos) => {
            let pos = sim.organisms[i].pos;
            (food_pos - pos).normalize_or_zero()
        }
        _ => vec2(sim.rng.gen_range(-1.0..1.0), sim.rng.gen_range(-1.0..1.0)).normalize_or_zero(),
    };
    let thrust_ratio = sim.organisms[i].genome.thrust_ratio;
    let mut total = Vec2::ZERO;
    for ap in &sim.organisms[i].appendages {
        let angle = sim.rng.gen_range(-HEADING_JITTER..HEADING_JITTER) * urgency;
        let cos = angle.cos();
        let sin = angle.sin();
        let des = vec2(
            body_heading.x * cos - body_heading.y * sin,
            body_heading.x * sin + body_heading.y * cos,
        );
        let proj = ap.dir.dot(des).max(0.0);
        total += ap.dir * proj * ap.size;
    }
    let speed_mult = sim.organisms[i].genome.speed_mult;
    let thrust_vec = total * thrust_ratio * urgency * speed_mult;
    let org = &mut sim.organisms[i];
    org.vel += thrust_vec * THRUST_ACCEL * dt;
    org.vel *= DRAG.powf(60.0 * dt);
    org.pos += org.vel * dt;
    org.pos.x = org.pos.x.clamp(0.0, WORLD_W);
    org.pos.y = org.pos.y.clamp(0.0, WORLD_H);
}

// ponytail: damped spring per appendage end.
pub fn update_springs(sim: &mut Sim, i: usize, dt: f32) {
    let body_pos = sim.organisms[i].pos;
    let positions: Vec<Vec2> = sim.organisms[i]
        .appendages
        .iter()
        .map(|a| a.end_pos)
        .collect();
    for ap in &mut sim.organisms[i].appendages {
        let parent_pos = if ap.parent < 0 {
            body_pos
        } else {
            positions[ap.parent as usize]
        };
        let joint = parent_pos + ap.dir * parent_half(ap.parent);
        let rest = joint + ap.dir * APPENDAGE_LEN;
        let disp = ap.end_pos - rest;
        let accel = -SPRING_K * disp - DAMP_K * ap.end_vel;
        ap.end_vel += accel * dt;
        ap.end_pos += ap.end_vel * dt;
    }
}

// ponytail: whole organism feeds — body + every appendage tip.
pub fn eat(sim: &mut Sim, i: usize, food_eaten: &mut Vec<bool>, food_qt: &Qtree) {
    let body_pos = sim.organisms[i].pos;
    let tips: Vec<Vec2> = sim.organisms[i]
        .appendages
        .iter()
        .map(|a| a.end_pos)
        .collect();

    let mut candidates: Vec<usize> = Vec::new();
    food_qt.query(body_pos, EAT_RADIUS, &mut candidates);
    for tip in &tips {
        food_qt.query(*tip, EAT_RADIUS, &mut candidates);
    }
    candidates.sort_unstable();
    candidates.dedup();

    for fi in candidates {
        if food_eaten[fi] {
            continue;
        }
        sim.organisms[i].energy =
            (sim.organisms[i].energy + 1.0).min(sim.organisms[i].genome.energy_capacity);
        sim.organisms[i].memory.record_food(sim.foods[fi].pos);
        if sim.foods[fi].decay_duration > 0.0 {
            sim.organisms[i]
                .memory
                .record_food_decay(sim.foods[fi].decay_duration);
        }
        sim.poops.push(Poop {
            pos: sim.foods[fi].pos,
            age: 0.0,
            generation: sim.foods[fi].generation + 1,
        });
        food_eaten[fi] = true;
    }
}

// ponytail: collision pass — bodies AND tips collide.
pub fn collide(sim: &mut Sim) {
    let n = sim.organisms.len();
    if n < 2 {
        return;
    }
    let mut pt_ids: Vec<(usize, usize)> = Vec::new();
    let mut positions: Vec<Vec2> = Vec::new();
    let mut radii: Vec<f32> = Vec::new();
    for i in 0..n {
        pt_ids.push((i, 0));
        positions.push(sim.organisms[i].pos);
        radii.push(BODY_SIZE / 2.0);
        for (k, ap) in sim.organisms[i].appendages.iter().enumerate() {
            pt_ids.push((i, k + 1));
            positions.push(ap.end_pos);
            radii.push(END_SQUARE_SIZE / 2.0);
        }
    }
    let pt_velocities: Vec<Vec2> = pt_ids
        .iter()
        .map(|(org, pt)| {
            if *pt == 0 {
                sim.organisms[*org].vel
            } else {
                sim.organisms[*org].appendages[*pt - 1].end_vel
            }
        })
        .collect();
    let mut deltas: Vec<Vec2> = vec![Vec2::ZERO; pt_ids.len()];
    let mut vel_deltas: Vec<Vec2> = vec![Vec2::ZERO; n];
    let mut tip_vel_deltas: Vec<Vec<Vec2>> = sim
        .organisms
        .iter()
        .map(|o| vec![Vec2::ZERO; o.appendages.len()])
        .collect();

    let mut qt = Qtree::new(Rect::new(0.0, 0.0, WORLD_W, WORLD_H));
    for (idx, _) in pt_ids.iter().enumerate() {
        qt.insert(
            QtItem {
                pos: positions[idx],
                id: idx,
            },
            0,
        );
    }

    let mut near: Vec<usize> = Vec::new();
    for i in 0..pt_ids.len() {
        near.clear();
        qt.query(positions[i], BODY_SIZE, &mut near);
        for &j in &near {
            if j <= i {
                continue;
            }
            if pt_ids[i].0 == pt_ids[j].0 {
                continue;
            }
            let d = positions[j] - positions[i];
            let dist = d.length();
            let min_dist = radii[i] + radii[j];
            if dist < min_dist && dist > 1e-6 {
                let nrm = d / dist;
                let overlap = min_dist - dist;
                let inv_i = if pt_ids[i].1 == 0 { 1.0 } else { 2.0 };
                let inv_j = if pt_ids[j].1 == 0 { 1.0 } else { 2.0 };
                let total_inv = inv_i + inv_j;
                deltas[i] -= nrm * (overlap * (inv_i / total_inv));
                deltas[j] += nrm * (overlap * (inv_j / total_inv));
                let rel = pt_velocities[j] - pt_velocities[i];
                let vn = rel.dot(nrm);
                if vn < 0.0 {
                    let imp = -(1.0 + REST) * vn / total_inv;
                    let dir_i = -nrm * (imp * inv_i);
                    let dir_j = nrm * (imp * inv_j);
                    match (pt_ids[i].1 == 0, pt_ids[j].1 == 0) {
                        (true, true) => {
                            vel_deltas[pt_ids[i].0] += dir_i;
                            vel_deltas[pt_ids[j].0] += dir_j;
                        }
                        (true, false) => {
                            vel_deltas[pt_ids[i].0] += dir_i;
                            if pt_ids[j].1 > 0 {
                                tip_vel_deltas[pt_ids[j].0][pt_ids[j].1 - 1] += dir_j;
                            }
                        }
                        (false, true) => {
                            if pt_ids[i].1 > 0 {
                                tip_vel_deltas[pt_ids[i].0][pt_ids[i].1 - 1] += dir_i;
                            }
                            vel_deltas[pt_ids[j].0] += dir_j;
                        }
                        (false, false) => {
                            if pt_ids[i].1 > 0 {
                                tip_vel_deltas[pt_ids[i].0][pt_ids[i].1 - 1] += dir_i;
                            }
                            if pt_ids[j].1 > 0 {
                                tip_vel_deltas[pt_ids[j].0][pt_ids[j].1 - 1] += dir_j;
                            }
                        }
                    }
                }
            }
        }
    }

    for (idx, (org, pt)) in pt_ids.iter().enumerate() {
        if *pt == 0 {
            sim.organisms[*org].pos += deltas[idx];
        } else {
            sim.organisms[*org].appendages[*pt - 1].end_pos += deltas[idx];
        }
    }
    for i in 0..n {
        sim.organisms[i].vel += vel_deltas[i];
        for k in 0..sim.organisms[i].appendages.len() {
            sim.organisms[i].appendages[k].end_vel += tip_vel_deltas[i][k];
            if tip_vel_deltas[i][k] != Vec2::ZERO {
                let dmg = COLLISION_DAMAGE * sim.organisms[i].appendages[k].size;
                sim.organisms[i].appendages[k].hp -= dmg;
                let danger_dir = sim.organisms[i].appendages[k].dir;
                sim.organisms[i].memory.record_danger(danger_dir);
            }
        }
        sim.organisms[i].pos.x = sim.organisms[i].pos.x.clamp(0.0, WORLD_W);
        sim.organisms[i].pos.y = sim.organisms[i].pos.y.clamp(0.0, WORLD_H);
    }
}
