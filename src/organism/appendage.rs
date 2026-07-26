use macroquad::prelude::{Vec2, vec2};

use crate::constants::{APP_HALF, APPENDAGE_LEN, APPENDAGE_MAX_HP, BODY_SIZE, END_SQUARE_SIZE};

// ponytail: tree-encoded limb. parent = -1 means anchored to the body square;
// else it's the index in the organism's appendages Vec. Lets a limb grow off
// any other limb -> chains ("single line") or branching body plans.
// hp/max_hp: appendages take damage from collisions and cannibalism bites.
// Damaged limbs produce less thrust; dead limbs (hp <= 0) produce none.
// size: 0.5-2.0, bigger = more thrust, more energy cost, more damage.
#[derive(Clone, Copy)]
pub struct Appendage {
    pub dir: Vec2,
    pub end_pos: Vec2,
    pub end_vel: Vec2,
    pub parent: i32,
    pub hp: f32,
    pub max_hp: f32,
    pub size: f32,
}

pub fn random_dir(rng: &mut impl rand::Rng) -> Vec2 {
    match rng.gen_range(0..8u32) {
        0 => vec2(1.0, 0.0),
        1 => vec2(-1.0, 0.0),
        2 => vec2(0.0, 1.0),
        3 => vec2(0.0, -1.0),
        4 => vec2(APP_HALF, APP_HALF),
        5 => vec2(-APP_HALF, APP_HALF),
        6 => vec2(APP_HALF, -APP_HALF),
        _ => vec2(-APP_HALF, -APP_HALF),
    }
}

pub fn parent_half(parent: i32) -> f32 {
    if parent < 0 {
        BODY_SIZE / 2.0
    } else {
        END_SQUARE_SIZE / 2.0
    }
}

pub fn make_appendages(
    n: usize,
    org_pos: Vec2,
    size: f32,
    rng: &mut impl rand::Rng,
) -> Vec<Appendage> {
    (0..n)
        .map(|_| {
            let dir = random_dir(rng);
            Appendage {
                dir,
                end_pos: org_pos + dir * (BODY_SIZE / 2.0 + APPENDAGE_LEN),
                end_vel: Vec2::ZERO,
                parent: -1,
                hp: APPENDAGE_MAX_HP,
                max_hp: APPENDAGE_MAX_HP,
                size,
            }
        })
        .collect()
}
