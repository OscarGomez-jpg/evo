//! Physics: organism movement, spring dynamics, eating, and collision resolution.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use macroquad::prelude::{Rect, Vec2, vec2};
use rand::Rng;

use crate::constants::*;
use crate::organism::*;
use crate::quadtree::{QtItem, Qtree};
use crate::sim::Sim;

// ponytail: "single mind" + worry. Body picks one heading; each limb fires
// along its own axis toward a jittered copy of that heading. Low energy
// cranks urgency (harder swim, wider flail).
pub fn move_organism(org: &mut Organism, rng: &mut impl Rng, action: Action, dt: f32) {
    let urgency = {
        let e = org.energy;
        1.0 + WORRY_MULT() * ((LOW_ENERGY() - e).max(0.0) / LOW_ENERGY())
    };

    let body_heading = match action {
        Action::Seek(food_pos) => (food_pos - org.pos).normalize_or_zero(),
        _ => vec2(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0)).normalize_or_zero(),
    };

    let thrust_ratio = org.genome.thrust_ratio;
    let mut total = Vec2::ZERO;
    for ap in &org.appendages {
        let angle = rng.gen_range(-HEADING_JITTER()..HEADING_JITTER()) * urgency;
        let cos = angle.cos();
        let sin = angle.sin();
        let des = vec2(
            body_heading.x * cos - body_heading.y * sin,
            body_heading.x * sin + body_heading.y * cos,
        );
        let proj = ap.dir.dot(des).max(0.0);
        total += ap.dir * proj * ap.size;
    }

    let speed_mult = org.genome.speed_mult;
    let thrust_vec = total * thrust_ratio * urgency * speed_mult;

    org.vel += thrust_vec * THRUST_ACCEL() * dt;
    org.vel = vec2(
        org.vel.x.clamp(-MAX_VELOCITY(), MAX_VELOCITY()),
        org.vel.y.clamp(-MAX_VELOCITY(), MAX_VELOCITY()),
    );
    org.vel *= DRAG().powf(60.0 * dt);
    org.pos += org.vel * dt;
    org.pos.x = org.pos.x.clamp(0.0, WORLD_W());
    org.pos.y = org.pos.y.clamp(0.0, WORLD_H());
}

// ponytail: damped spring per appendage end.
pub fn update_springs(org: &mut Organism, dt: f32) {
    let body_pos = org.pos;
    let positions: Vec<Vec2> = org.appendages.iter().map(|a| a.end_pos).collect();
    for ap in &mut org.appendages {
        let parent_pos = if ap.parent < 0 {
            body_pos
        } else {
            positions[ap.parent as usize]
        };
        let joint = parent_pos + ap.dir * parent_half(ap.parent);
        let rest = joint + ap.dir * APPENDAGE_LEN();
        let disp = ap.end_pos - rest;
        let accel = -SPRING_K() * disp - DAMP_K() * ap.end_vel;
        ap.end_vel += accel * dt;
        ap.end_vel = vec2(
        ap.end_vel.x.clamp(-MAX_VELOCITY(), MAX_VELOCITY()),
        ap.end_vel.y.clamp(-MAX_VELOCITY(), MAX_VELOCITY()),
        );
        ap.end_pos += ap.end_vel * dt;
        ap.end_pos = vec2(
            ap.end_pos.x.clamp(0.0, WORLD_W()),
            ap.end_pos.y.clamp(0.0, WORLD_H()),
        );
    }
}

// ponytail: whole organism feeds — body + each appendage tip. Atomically marks
// food as eaten so concurrent organisms don't double-eat.
pub fn eat(
    org: &mut Organism,
    foods: &[Food],
    food_eaten: &[AtomicBool],
    food_qt: &Qtree,
    poops: &Mutex<Vec<Poop>>,
) {
    let body_pos = org.pos;
    let tips: Vec<Vec2> = org.appendages.iter().map(|a| a.end_pos).collect();

    let mut candidates: Vec<usize> = Vec::new();

    food_qt.query(body_pos, EAT_RADIUS(), &mut candidates);

    for tip in &tips {
        food_qt.query(*tip, EAT_RADIUS(), &mut candidates);
    }

    candidates.sort_unstable();
    candidates.dedup();

    for &fi in &candidates {
        // Atomic check-and-set: only the first organism to set this gets the food
        if food_eaten[fi].swap(true, Ordering::Relaxed) {
            continue;
        }

        org.energy = (org.energy + 1.0).min(org.genome.energy_capacity);
        org.memory.record_food(foods[fi].pos);

        poops.lock().unwrap().push(Poop {
            pos: foods[fi].pos,
            age: 0.0,
            generation: foods[fi].generation + 1,
        });
    }
}

pub fn collide(sim: &mut Sim) {
    use rayon::prelude::*;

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
        radii.push(BODY_SIZE() / 2.0);
        for (k, ap) in sim.organisms[i].appendages.iter().enumerate() {
            pt_ids.push((i, k + 1));
            positions.push(ap.end_pos);
            radii.push(END_SQUARE_SIZE() / 2.0);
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

    let mut qt = Qtree::new(Rect::new(0.0, 0.0, WORLD_W(), WORLD_H()));
    // Build quadtree sequentially (fast, just inserts)
    for (idx, _) in pt_ids.iter().enumerate() {
        qt.insert(
            QtItem {
                pos: positions[idx],
                id: idx,
            },
            0,
        );
    }

    // ponytail: parallel collision — each point independently computes its
    // position delta against all near points. Shared vecs are written via
    // index, but since j > i in each iteration, and i is unique per task,
    // the only shared writes are to deltas[j], vel_deltas[org_j], and
    // tip_vel_deltas[org_j][k] — different i can collide with the same j.
    // We use a Mutex per organism to protect those deltas.

    // Pre-allocate with iterators (parallel build is fine)
    let mut deltas: Vec<Vec2> = vec![Vec2::ZERO; pt_ids.len()];
    let mut vel_deltas: Vec<Vec2> = vec![Vec2::ZERO; n];
    let mut tip_vel_deltas: Vec<Vec<Vec2>> = sim
        .organisms
        .iter()
        .map(|o| vec![Vec2::ZERO; o.appendages.len()])
        .collect();

    // Lock-free version: compute all pairs using par_iter, accumulate
    // into per-(i,j) deltas via atomic-like approach - but Vec2 isn't atomic.
    // Instead: use par_iter to find collisions, record pair data, apply
    // sequentially at the end.
    // Each collision produces: (i, j, nrm, overlap, inv_i, inv_j, vn)
    // We collect all collision events in parallel, then replay them sequentially.

    struct CollisionEvent {
        i: usize,
        j: usize,
        nrm: Vec2,
        overlap: f32,
        inv_i: f32,
        inv_j: f32,
        vn: f32,
    }

    let events: Vec<CollisionEvent> = (0..pt_ids.len())
        .into_par_iter()
        .flat_map(|i| {
            let mut local = Vec::new();
            let mut near: Vec<usize> = Vec::new();

            qt.query(positions[i], BODY_SIZE(), &mut near);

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
                    let rel = pt_velocities[j] - pt_velocities[i];
                    let vn = rel.dot(nrm);

                    local.push(CollisionEvent {
                        i,
                        j,
                        nrm,
                        overlap,
                        inv_i,
                        inv_j,
                        vn,
                    });
                }
            }

            local
        })
        .collect();

    // Apply events sequentially (fast, just arithmetic)
    for ev in &events {
        let total = ev.inv_i + ev.inv_j;
        deltas[ev.i] -= ev.nrm * (ev.overlap * (ev.inv_i / total));
        deltas[ev.j] += ev.nrm * (ev.overlap * (ev.inv_j / total));

        if ev.vn < 0.0 {
            let imp = -(1.0 + REST()) * ev.vn / total;
            let dir_i = -ev.nrm * (imp * ev.inv_i);
            let dir_j = ev.nrm * (imp * ev.inv_j);

            match (pt_ids[ev.i].1 == 0, pt_ids[ev.j].1 == 0) {
                (true, true) => {
                    vel_deltas[pt_ids[ev.i].0] += dir_i;
                    vel_deltas[pt_ids[ev.j].0] += dir_j;
                }

                (true, false) => {
                    vel_deltas[pt_ids[ev.i].0] += dir_i;
                    if pt_ids[ev.j].1 > 0 {
                        tip_vel_deltas[pt_ids[ev.j].0][pt_ids[ev.j].1 - 1] += dir_j;
                    }
                }

                (false, true) => {
                    if pt_ids[ev.i].1 > 0 {
                        tip_vel_deltas[pt_ids[ev.i].0][pt_ids[ev.i].1 - 1] += dir_i;
                    }
                    vel_deltas[pt_ids[ev.j].0] += dir_j;
                }

                (false, false) => {
                    if pt_ids[ev.i].1 > 0 {
                        tip_vel_deltas[pt_ids[ev.i].0][pt_ids[ev.i].1 - 1] += dir_i;
                    }
                    if pt_ids[ev.j].1 > 0 {
                        tip_vel_deltas[pt_ids[ev.j].0][pt_ids[ev.j].1 - 1] += dir_j;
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
                let dmg = COLLISION_DAMAGE() * sim.organisms[i].appendages[k].size;
                sim.organisms[i].appendages[k].hp -= dmg;
                let danger_dir = sim.organisms[i].appendages[k].dir;
                sim.organisms[i].memory.record_danger(danger_dir);
            }
        }

        sim.organisms[i].pos.x = sim.organisms[i].pos.x.clamp(0.0, WORLD_W());
        sim.organisms[i].pos.y = sim.organisms[i].pos.y.clamp(0.0, WORLD_H());
    }
}
