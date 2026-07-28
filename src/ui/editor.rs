//! Edit-mode state and organism placement.

use ::rand::Rng;
use macroquad::prelude::*;

use crate::organism::{Genome, Memory, Organism, make_appendages};
use crate::ui::AppState;

const PLACE_SPACING: f32 = 25.0;
const BATCH_RADIUS: f32 = 80.0;

/// The organism template placed in edit mode.
pub struct Editor {
    /// Template genome used when placing with selected stats.
    pub genome: Genome,
    /// Number of appendages for placed organisms.
    pub appendages: usize,
    /// Number of organisms spawned per batch spawn.
    pub batch: usize,
}

fn spawn_one(state: &mut AppState, pos: Vec2, use_template: bool) {
    let (genome, appendages) = if use_template {
        (state.editor.genome.clone(), state.editor.appendages)
    } else {
        let g = Genome::random(&mut state.rng);
        let n = state.rng.gen_range(1..5) as usize;
        (g, n)
    };
    let aps = make_appendages(appendages, pos, genome.appendage_size, &mut state.rng);
    let start_energy = (genome.energy_capacity * 0.5).max(8.0);
    state.sim.organisms.push(Organism::new(
        pos,
        start_energy,
        genome,
        0,
        aps,
        state.rng.gen_bool(0.5),
        Memory::new(),
    ));
}

/// Handle edit-mode placement each frame.
///
/// - **Left-click**: place one organism using the editor template.
/// - **Left-drag**: pencil mode (continuous placement, spaced 25px).
/// - **Right-click**: spawn `batch` organisms with **random** genomes around cursor.
/// - **Enter**:     spawn `batch` organisms with the **editor template** around cursor.
pub fn place(state: &mut AppState, cam: &Camera2D) {
    if !matches!(state.mode, crate::ui::Mode::Edit) {
        return;
    }

    let world = cam.screen_to_world(vec2(mouse_position().0, mouse_position().1));

    // Left button — single / pencil
    if is_mouse_button_down(MouseButton::Left) {
        if state.last_place == Vec2::ZERO
            || world.distance_squared(state.last_place) >= PLACE_SPACING * PLACE_SPACING
        {
            spawn_one(state, world, true);
            state.last_place = world;
        }
    } else {
        state.last_place = Vec2::ZERO;
    }

    // Right button — batch with random genomes
    if is_mouse_button_pressed(MouseButton::Right) {
        let n = if state.editor.batch == 0 {
            1
        } else {
            state.editor.batch
        };
        for _ in 0..n {
            let offset = vec2(
                state.rng.gen_range(-BATCH_RADIUS..BATCH_RADIUS),
                state.rng.gen_range(-BATCH_RADIUS..BATCH_RADIUS),
            );
            spawn_one(state, world + offset, false);
        }
    }

    // Enter — batch with template genome
    if is_key_pressed(KeyCode::Enter) {
        let n = if state.editor.batch == 0 {
            1
        } else {
            state.editor.batch
        };
        for _ in 0..n {
            let offset = vec2(
                state.rng.gen_range(-BATCH_RADIUS..BATCH_RADIUS),
                state.rng.gen_range(-BATCH_RADIUS..BATCH_RADIUS),
            );
            spawn_one(state, world + offset, true);
        }
    }
}
