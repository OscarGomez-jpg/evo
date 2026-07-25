use ::rand::Rng;
use macroquad::prelude::{Rect, Vec2, vec2};

use crate::constants::*;
use crate::organism::*;
use crate::quadtree::{QtItem, Qtree};

pub struct Sim {
    pub organisms: Vec<Organism>,
    pub foods: Vec<Food>,
    pub poops: Vec<Poop>,
    pub time: f32,
    food_accum: f32,
    rng: ::rand::rngs::ThreadRng,
    pub camera_target: Vec2,
    pub camera_zoom: f32,
    pub max_generation: u32,
}

impl Sim {
    pub fn new() -> Self {
        let mut rng = ::rand::thread_rng();

        // ponytail: seed food patches FIRST, recording their centers. Then seed
        // organisms near a random patch so they start alive instead of in a desert.
        let mut foods = Vec::new();
        let mut patch_centers = Vec::new();
        for _ in 0..8 {
            let cx = rng.gen_range(0.0..WORLD_W);
            let cy = rng.gen_range(0.0..WORLD_H);
            patch_centers.push(vec2(cx, cy));
            for _ in 0..25 {
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(0.0f32..1.0).powf(2.0) * FOOD_PATCH_RADIUS;
                foods.push(Food {
                    pos: vec2(
                        (cx + angle.cos() * r).clamp(0.0, WORLD_W),
                        (cy + angle.sin() * r).clamp(0.0, WORLD_H),
                    ),
                });
            }
        }

        let organisms = (0..SEED_COUNT)
            .map(|_| {
                // pick a random patch, scatter near its edge (not dead center)
                let center = patch_centers[rng.gen_range(0..patch_centers.len())];
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(FOOD_PATCH_RADIUS..FOOD_PATCH_RADIUS * 2.5);
                let pos = vec2(
                    (center.x + angle.cos() * r).clamp(0.0, WORLD_W),
                    (center.y + angle.sin() * r).clamp(0.0, WORLD_H),
                );
                Organism::new(
                    pos,
                    rng.gen_range(3.0..8.0),
                    Genome::random(&mut rng),
                    0,
                    make_appendages(rng.gen_range(1..5) as usize, pos, &mut rng),
                    rng.gen_bool(0.5),
                )
            })
            .collect();

        // ponytail: camera starts at the first patch, where the action is.
        let camera_target = patch_centers[0];

        Self {
            organisms,
            foods,
            poops: Vec::new(),
            time: 0.0,
            food_accum: 0.0,
            rng,
            camera_target,
            camera_zoom: DEFAULT_ZOOM,
            max_generation: 0,
        }
    }

    // ponytail: shared cap — food + poop count together against FOOD_CAP, so a
    // pile of decaying poop can starve new food spawns until it converts back.
    fn bio_count(&self) -> usize {
        self.foods.len() + self.poops.len()
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.food_accum += FOOD_SPAWN_PER_SEC * dt;
        // ponytail: food spawns in patches — pick a random center, scatter a
        // burst of items around it with a denser core (squared radius). This
        // gives natural sparse clusters: rich zones, food deserts between them.
        while self.food_accum >= FOOD_PATCH_SIZE as f32 {
            self.food_accum -= FOOD_PATCH_SIZE as f32;
            if self.bio_count() + FOOD_PATCH_SIZE > FOOD_CAP {
                break;
            }
            let cx = self.rng.gen_range(0.0..WORLD_W);
            let cy = self.rng.gen_range(0.0..WORLD_H);
            for _ in 0..FOOD_PATCH_SIZE {
                let angle = self.rng.gen_range(0.0..std::f32::consts::TAU);
                let r = self.rng.gen_range(0.0f32..1.0).powf(2.0) * FOOD_PATCH_RADIUS;
                self.foods.push(Food {
                    pos: vec2(
                        (cx + angle.cos() * r).clamp(0.0, WORLD_W),
                        (cy + angle.sin() * r).clamp(0.0, WORLD_H),
                    ),
                });
            }
        }

        let mut children = Vec::new();
        let mut food_eaten = vec![false; self.foods.len()];

        // ponytail: build food spatial index ONCE per frame — replaces three
        // O(organisms×food) linear scans with O(log food) quadtree queries.
        let mut food_qt = Qtree::new(Rect::new(0.0, 0.0, WORLD_W, WORLD_H));
        for (i, food) in self.foods.iter().enumerate() {
            food_qt.insert(
                QtItem {
                    pos: food.pos,
                    id: i,
                },
                0,
            );
        }

        let mut i = 0;
        while i < self.organisms.len() {
            let action = self.decide_for(i, &food_eaten, &food_qt);
            self.apply_action(i, action, &mut children);

            let org = &mut self.organisms[i];
            org.energy -= (BASAL_COST + org.appendages.len() as f32 * APPENDAGE_COST)
                * dt
                * org.genome.metabolism;
            org.age += dt;
            self.move_organism(i, action, dt);
            self.update_springs(i, dt);
            self.eat(i, &mut food_eaten, &food_qt);

            // ponytail: death by starvation OR old age. Even a well-fed organism
            // eventually runs out of time — that's the pressure to reproduce.
            let starved = self.organisms[i].energy <= 0.0;
            let expired = self.organisms[i].age >= self.organisms[i].genome.lifespan;
            if starved || expired {
                self.organisms.swap_remove(i);
            } else {
                i += 1;
            }
        }

        let mut fe = food_eaten.into_iter();
        self.foods.retain(|_| !fe.next().unwrap());
        self.organisms.extend(children);

        self.collide();
        self.try_cannibalize(dt);
        // ponytail: victims drained below zero by cannibalism die immediately.
        self.organisms.retain(|o| o.energy > 0.0);
        self.try_merge();
        self.decay_poops(dt);
    }

    // ponytail: queries food_qt for candidates within sensor range, filters out
    // already-eaten, finds the nearest by squared distance — O(log food + k)
    // instead of O(food).
    fn decide_for(&self, i: usize, food_eaten: &[bool], food_qt: &Qtree) -> Action {
        let range = self.organisms[i].sensor_range();
        let pos = self.organisms[i].pos;
        let mut candidates: Vec<usize> = Vec::new();
        food_qt.query(pos, range, &mut candidates);
        let nearest = candidates
            .iter()
            .filter(|&&j| !food_eaten[j])
            .min_by(|&a, &b| {
                self.foods[*a]
                    .pos
                    .distance_squared(pos)
                    .partial_cmp(&self.foods[*b].pos.distance_squared(pos))
                    .unwrap()
            })
            .map(|&j| &self.foods[j]);
        self.organisms[i].decide(nearest)
    }

    fn apply_action(&mut self, i: usize, action: Action, children: &mut Vec<Organism>) {
        match action {
            Action::Reproduce => {
                // ponytail: sexual reproduction when an opposite-sex partner is
                // touching — both parents contribute 25% energy (cheaper than
                // asexual 50% split) and recombine genomes for more diversity.
                // Asexual split is the fallback when alone.
                let my_pos = self.organisms[i].pos;
                let my_sex = self.organisms[i].sex;
                let partner = (0..self.organisms.len()).find(|&j| {
                    j != i
                        && self.organisms[j].sex != my_sex
                        && self.organisms[j].pos.distance(my_pos) < BODY_SIZE
                });
                if let Some(pi) = partner {
                    let i_energy = self.organisms[i].energy;
                    let p_energy = self.organisms[pi].energy;
                    let i_genome = self.organisms[i].genome.clone();
                    let p_genome = self.organisms[pi].genome.clone();
                    let i_ap = self.organisms[i].appendages.clone();
                    let i_gen = self.organisms[i].generation.max(self.organisms[pi].generation) + 1;
                    let child_energy = i_energy * 0.25 + p_energy * 0.25;
                    self.organisms[i].energy -= i_energy * 0.25;
                    self.organisms[pi].energy -= p_energy * 0.25;
                    let child_genome = i_genome.recombine(&p_genome, &mut self.rng);
                    let child = Organism::new(
                        my_pos
                            + vec2(
                                self.rng.gen_range(-30.0..30.0),
                                self.rng.gen_range(-30.0..30.0),
                            ),
                        child_energy,
                        child_genome,
                        i_gen,
                        i_ap,
                        self.rng.gen_bool(0.5),
                    );
                    if child.generation > self.max_generation {
                        self.max_generation = child.generation;
                    }
                    children.push(child);
                } else {
                    // ponytail: asexual fallback — split in half, single-parent mutation.
                    let org = &mut self.organisms[i];
                    org.energy *= 0.5;
                    let child = Organism::new(
                        org.pos
                            + vec2(
                                self.rng.gen_range(-30.0..30.0),
                                self.rng.gen_range(-30.0..30.0),
                            ),
                        org.energy,
                        org.genome.mutate(&mut self.rng),
                        org.generation + 1,
                        org.appendages.clone(),
                        self.rng.gen_bool(0.5),
                    );
                    if child.generation > self.max_generation {
                        self.max_generation = child.generation;
                    }
                    children.push(child);
                }
            }
            Action::Mutate => self.mutate_organism(i),
            _ => {}
        }
    }

    // ponytail: grow a new limb off a random anchor (body or tip), or reorient.
    fn mutate_organism(&mut self, i: usize) {
        let org = &mut self.organisms[i];
        // ponytail: mut_chance gates whether this Mutate decision actually
        // spends energy and grows/reorients — some organisms evolve eagerly,
        // others barely. Still costs the appetite only if it fires.
        if self.rng.gen_range(0.0..1.0) >= org.genome.mut_chance {
            return;
        }
        org.energy -= org.genome.mut_energy_appetite;
        let can_grow = org.appendages.len() < MAX_APPENDAGES as usize;
        let grow = can_grow && (org.appendages.is_empty() || self.rng.gen_bool(0.5));
        if grow {
            let parent = if self.rng.gen_bool(0.5) {
                -1
            } else {
                self.rng.gen_range(0..org.appendages.len()) as i32
            };
            let parent_pos = if parent < 0 {
                org.pos
            } else {
                org.appendages[parent as usize].end_pos
            };
            let dir = random_dir(&mut self.rng);
            let half = parent_half(parent);
            org.appendages.push(Appendage {
                dir,
                end_pos: parent_pos + dir * (half + APPENDAGE_LEN),
                end_vel: Vec2::ZERO,
                parent,
            });
        } else {
            let idx = self.rng.gen_range(0..org.appendages.len());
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
                ap.dir = random_dir(&mut self.rng);
                let half = parent_half(parent);
                ap.end_pos = parent_pos + ap.dir * (half + APPENDAGE_LEN);
                ap.end_vel = Vec2::ZERO;
            }
        }
    }

    // ponytail: "single mind" + worry. Body picks one heading; each limb fires
    // along its own axis toward a jittered copy of that heading. Low energy
    // cranks urgency (harder swim, wider flail). Always moves — Mutate/Reproduce
    // are side-effects, not "stop" actions.
    fn move_organism(&mut self, i: usize, action: Action, dt: f32) {
        let urgency = {
            let e = self.organisms[i].energy;
            1.0 + WORRY_MULT * ((LOW_ENERGY - e).max(0.0) / LOW_ENERGY)
        };
        // ponytail: Action::Seek already carries the food pos (found in
        // decide_for). No need to re-scan food here — just extract the heading.
        let body_heading = match action {
            Action::Seek(food_pos) => {
                let pos = self.organisms[i].pos;
                (food_pos - pos).normalize_or_zero()
            }
            _ => vec2(self.rng.gen_range(-1.0..1.0), self.rng.gen_range(-1.0..1.0))
                .normalize_or_zero(),
        };
        let thrust_ratio = self.organisms[i].genome.thrust_ratio;
        let mut total = Vec2::ZERO;
        for ap in &self.organisms[i].appendages {
            let angle = self.rng.gen_range(-HEADING_JITTER..HEADING_JITTER) * urgency;
            let cos = angle.cos();
            let sin = angle.sin();
            let des = vec2(
                body_heading.x * cos - body_heading.y * sin,
                body_heading.x * sin + body_heading.y * cos,
            );
            let proj = ap.dir.dot(des).max(0.0);
            total += ap.dir * proj;
        }
        let speed_mult = self.organisms[i].genome.speed_mult;
        let thrust_vec = total * thrust_ratio * urgency * speed_mult;
        let org = &mut self.organisms[i];
        org.vel += thrust_vec * THRUST_ACCEL * dt;
        org.vel *= DRAG.powf(60.0 * dt);
        org.pos += org.vel * dt;
        org.pos.x = org.pos.x.clamp(0.0, WORLD_W);
        org.pos.y = org.pos.y.clamp(0.0, WORLD_H);
    }

    // ponytail: damped spring per appendage end. Joint is the parent square's
    // edge (body or another tip), so chains hinge off each other and wiggle.
    fn update_springs(&mut self, i: usize, dt: f32) {
        let body_pos = self.organisms[i].pos;
        let positions: Vec<Vec2> = self.organisms[i]
            .appendages
            .iter()
            .map(|a| a.end_pos)
            .collect();
        for ap in &mut self.organisms[i].appendages {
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

    // ponytail: whole organism feeds — body square + every appendage tip.
    // ponytail: query food_qt within EAT_RADIUS of body + each tip. Quadtree
    // query already filters by exact distance, so candidates are truly within
    // range. Dedup across body+tips, then mark eaten. O(tips×log food) per org.
    fn eat(&mut self, i: usize, food_eaten: &mut Vec<bool>, food_qt: &Qtree) {
        let body_pos = self.organisms[i].pos;
        let tips: Vec<Vec2> = self.organisms[i]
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
            self.organisms[i].energy =
                (self.organisms[i].energy + 1.0).min(self.organisms[i].genome.energy_capacity);
            self.poops.push(Poop {
                pos: self.foods[fi].pos,
                age: 0.0,
            });
            food_eaten[fi] = true;
        }
    }

    // ponytail: collision pass — bodies AND tips collide. Flat point list
    // (body centers + every appendage tip), quadtree broad phase, then
    // positional correction for all pairs + velocity impulse for all pair types
    // (appendages shove bodies). Tips are lighter (inv mass 2). Same-organism skip.
    fn collide(&mut self) {
        let n = self.organisms.len();
        if n < 2 {
            return;
        }
        // Flat point list: (org_id, pt) where pt==0 is body, pt==k+1 is tip k.
        let mut pt_ids: Vec<(usize, usize)> = Vec::new();
        let mut positions: Vec<Vec2> = Vec::new();
        let mut radii: Vec<f32> = Vec::new();
        for i in 0..n {
            pt_ids.push((i, 0));
            positions.push(self.organisms[i].pos);
            radii.push(BODY_SIZE / 2.0);
            for (k, ap) in self.organisms[i].appendages.iter().enumerate() {
                pt_ids.push((i, k + 1));
                positions.push(ap.end_pos);
                radii.push(END_SQUARE_SIZE / 2.0);
            }
        }
        let pt_velocities: Vec<Vec2> = pt_ids
            .iter()
            .map(|(org, pt)| {
                if *pt == 0 {
                    self.organisms[*org].vel
                } else {
                    self.organisms[*org].appendages[*pt - 1].end_vel
                }
            })
            .collect();
        let mut deltas: Vec<Vec2> = vec![Vec2::ZERO; pt_ids.len()];
        let mut vel_deltas: Vec<Vec2> = vec![Vec2::ZERO; n];
        let mut tip_vel_deltas: Vec<Vec<Vec2>> = self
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

        for i in 0..pt_ids.len() {
            let mut near: Vec<usize> = Vec::new();
            qt.query(positions[i], BODY_SIZE, &mut near);
            for &j in &near {
                if j <= i {
                    continue;
                }
                if pt_ids[i].0 == pt_ids[j].0 {
                    continue;
                } // same organism
                let d = positions[j] - positions[i];
                let dist = d.length();
                let min_dist = radii[i] + radii[j];
                if dist < min_dist && dist > 1e-6 {
                    let nrm = d / dist;
                    let overlap = min_dist - dist;
                    let inv_i = if pt_ids[i].1 == 0 { 1.0 } else { 2.0 };
                    let inv_j = if pt_ids[j].1 == 0 { 1.0 } else { 2.0 };
                    let total = inv_i + inv_j;
                    deltas[i] -= nrm * (overlap * (inv_i / total));
                    deltas[j] += nrm * (overlap * (inv_j / total));
                    let rel = pt_velocities[j] - pt_velocities[i];
                    let vn = rel.dot(nrm);
                    if vn < 0.0 {
                        let imp = -(1.0 + REST) * vn / total;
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
                self.organisms[*org].pos += deltas[idx];
            } else {
                self.organisms[*org].appendages[*pt - 1].end_pos += deltas[idx];
            }
        }
        for i in 0..n {
            self.organisms[i].vel += vel_deltas[i];
            for k in 0..self.organisms[i].appendages.len() {
                self.organisms[i].appendages[k].end_vel += tip_vel_deltas[i][k];
            }
            self.organisms[i].pos.x = self.organisms[i].pos.x.clamp(0.0, WORLD_W);
            self.organisms[i].pos.y = self.organisms[i].pos.y.clamp(0.0, WORLD_H);
        }
    }

    // ponytail: merge pass — touching organisms evaluate each other. Each uses
    // its OWN merge_affinity (a genome trait = its personal umbral). If A
    // finds B compatible enough AND B finds A compatible enough, they fuse:
    // pool appendages + energy, take the stronger trait of each stat, and spawn
    // a merged body at the midpoint. Killed-off partners swap_remove.
    // ponytail: cannibalism pass — starving organisms (energy < CANNIBAL_THRESHOLD)
    // bite touching healthy prey, draining energy at CANNIBAL_RATE per second.
    // Only starving bites healthy (no mutual ping-pong among the desperate).
    // O(n²) on organisms; n is small (hundreds). Spatial index if it grows.
    fn try_cannibalize(&mut self, dt: f32) {
        let n = self.organisms.len();
        if n < 2 {
            return;
        }
        let mut deltas = vec![0.0f32; n];
        for i in 0..n {
            if self.organisms[i].energy >= CANNIBAL_THRESHOLD {
                continue;
            }
            let pi = self.organisms[i].pos;
            for j in 0..n {
                if i == j {
                    continue;
                }
                if self.organisms[j].energy < CANNIBAL_THRESHOLD {
                    continue;
                } // only healthy prey
                if pi.distance(self.organisms[j].pos) >= BODY_SIZE {
                    continue;
                }
                let bite = (CANNIBAL_RATE * dt).min(self.organisms[j].energy);
                deltas[i] += bite;
                deltas[j] -= bite;
            }
        }
        for k in 0..n {
            self.organisms[k].energy += deltas[k];
        }
    }

    fn try_merge(&mut self) {
        let n = self.organisms.len();
        if n < 2 {
            return;
        }
        // collect merge pairs (both accept) before mutating
        let mut mergers = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                let di = self.organisms[i].pos.distance(self.organisms[j].pos);
                if di > BODY_SIZE {
                    continue;
                }
                if self.organisms[i].merge_with(&self.organisms[j])
                    && self.organisms[j].merge_with(&self.organisms[i])
                {
                    mergers.push((i, j));
                }
            }
        }
        if mergers.is_empty() {
            return;
        }
        // process by removing higher index first, re-sorting targets as we go
        let mut to_remove: Vec<usize> = Vec::new();
        let mut merged: Vec<Organism> = Vec::new();
        for (i, j) in mergers {
            if to_remove.contains(&i) || to_remove.contains(&j) {
                continue;
            }
            let a = &self.organisms[i];
            let b = &self.organisms[j];
            // ponytail: best-of-each trait — the merged genome takes the
            // stronger stat from each parent (more thrust, more efficient,
            // more coverage) and the average affinity.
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
                metabolism: a.genome.metabolism.min(b.genome.metabolism),
                lifespan: (a.genome.lifespan + b.genome.lifespan) * 0.5,
            };
            // ponytail: pool appendages — both trees with B's re-parented to
            // B's body (now anchored to the midpoint). Cap at MAX_APPENDAGES.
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
                    } // still rooted at its own body, now the midpoint
                    p
                })
                .collect();
            aps.extend(b_aps);
            aps.truncate(MAX_APPENDAGES as usize);
            let child_gen = a.generation.max(b.generation) + 1;
            if child_gen > self.max_generation {
                self.max_generation = child_gen;
            }
            // ponytail: merged body inherits one parent's sex (50/50 pick — no biological
            // meaning for a fusion, just keeps the population sexed).
            let merged_org = Organism {
                pos: midpoint,
                vel: (a.vel + b.vel) * 0.5,
                energy: a.energy + b.energy,
                appendages: aps,
                genome,
                generation: child_gen,
                age: 0.0,
                sex: self.rng.gen_bool(0.5),
            };
            merged.push(merged_org);
            to_remove.push(j);
            to_remove.push(i);
        }
        // remove merged pairs (descending so indices stay valid)
        to_remove.sort_unstable();
        to_remove.dedup();
        for &idx in to_remove.iter().rev() {
            self.organisms.swap_remove(idx);
        }
        self.organisms.extend(merged);
    }

    fn decay_poops(&mut self, dt: f32) {
        let mut j = 0;
        while j < self.poops.len() {
            self.poops[j].age += dt;
            if self.poops[j].age >= POOP_DECAY {
                if self.bio_count() < FOOD_CAP {
                    self.foods.push(Food {
                        pos: self.poops[j].pos,
                    });
                }
                self.poops.swap_remove(j);
            } else {
                j += 1;
            }
        }
    }
}

