//! Appendage definition — a limb attached to a body square or another limb tip.

use macroquad::prelude::{Vec2, vec2};

use crate::constants::{APPENDAGE_LEN, APPENDAGE_MAX_HP, BODY_SIZE, END_SQUARE_SIZE};

/// A limb attached to a body square or another limb tip.
///
/// `parent = -1` means anchored to the body square; otherwise it references
/// the index in the organism's `appendages` Vec. This lets limbs grow off
/// other limbs, forming chains or branching body plans.
/// * `hp`/`max_hp`: appendages take damage from collisions and cannibalism.
///   Damaged limbs produce less thrust; dead limbs (`hp <= 0`) are pruned.
/// * `size` (0.5-2.0): bigger limbs produce more thrust, cost more energy,
///   and deal/take more collision damage.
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

/// Pick a random direction on the unit circle.
pub fn random_dir(rng: &mut impl rand::Rng) -> Vec2 {
    let angle = rng.gen_range(0.0..std::f32::consts::TAU);
    vec2(angle.cos(), angle.sin())
}

/// Half-size of the anchor square a limb hinges off — body vs appendage-tip.
pub fn parent_half(parent: i32) -> f32 {
    if parent < 0 {
        BODY_SIZE() / 2.0
    } else {
        END_SQUARE_SIZE() / 2.0
    }
}

/// Create `n` appendages with the given size, anchored to the organism body.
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
                end_pos: org_pos + dir * (BODY_SIZE() / 2.0 + APPENDAGE_LEN()),
                end_vel: Vec2::ZERO,
                parent: -1,
                hp: APPENDAGE_MAX_HP(),
                max_hp: APPENDAGE_MAX_HP(),
                size,
            }
        })
        .collect()
}
