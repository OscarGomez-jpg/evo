//! Keyboard and mouse input handling for all modes.

use ::rand::Rng;
use macroquad::prelude::*;

use crate::organism::Genome;
use crate::sim::Sim;
use crate::ui::{AppState, DebugState, Editor, Mode};

pub fn handle_input(state: &mut AppState, dt: f32) {
    handle_debug_toggles(&mut state.debug);
    handle_mode_toggle(&mut state.mode);
    handle_edit_input(&mut state.editor, &mut state.rng);
    handle_sim_input(&mut state.mode, &mut state.paused, &mut state.sim);
    handle_camera(&mut state.sim, dt);
}

fn handle_debug_toggles(debug: &mut DebugState) {
    if is_key_pressed(KeyCode::Key1) {
        debug.show_vision = !debug.show_vision;
    }
    if is_key_pressed(KeyCode::Key2) {
        debug.show_memory = !debug.show_memory;
    }
    if is_key_pressed(KeyCode::Key3) {
        debug.show_health = !debug.show_health;
    }
    if is_key_pressed(KeyCode::Key4) {
        debug.show_stats = !debug.show_stats;
    }
    if is_key_pressed(KeyCode::Key5) {
        debug.show_sex = !debug.show_sex;
    }
    if is_key_pressed(KeyCode::Key6) {
        debug.show_energy = !debug.show_energy;
    }
    if is_key_pressed(KeyCode::Key7) {
        debug.show_generation = !debug.show_generation;
    }
    if is_key_pressed(KeyCode::Key8) {
        debug.show_genome = !debug.show_genome;
    }
}

fn handle_mode_toggle(mode: &mut Mode) {
    if is_key_pressed(KeyCode::Tab) {
        *mode = match mode {
            Mode::Simulation => Mode::Edit,
            Mode::Edit => Mode::Simulation,
            Mode::PreStart => Mode::Simulation,
        };
    }
}

fn handle_edit_input(editor: &mut Editor, rng: &mut impl Rng) {
    if is_key_pressed(KeyCode::G) {
        editor.genome = Genome::random(rng);
    }
    if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::Up) {
        editor.appendages = (editor.appendages + 1).min(20);
    }
    if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::Down) {
        editor.appendages = editor.appendages.saturating_sub(1);
    }
    // ponytail: cycle through preset batch sizes
    let batches: [usize; 7] = [0, 1, 5, 10, 25, 50, 100];
    if is_key_pressed(KeyCode::LeftBracket) {
        let idx = batches.iter().position(|&b| b == editor.batch).unwrap_or(0);
        editor.batch = batches[if idx > 0 { idx - 1 } else { 0 }];
    }
    if is_key_pressed(KeyCode::RightBracket) {
        let idx = batches.iter().position(|&b| b == editor.batch).unwrap_or(0);
        editor.batch = batches[if idx + 1 < batches.len() {
            idx + 1
        } else {
            batches.len() - 1
        }];
    }
}

fn handle_sim_input(mode: &Mode, paused: &mut bool, sim: &mut Sim) {
    if !matches!(mode, Mode::Simulation) {
        return;
    }
    if is_key_pressed(KeyCode::Space) {
        *paused = !*paused;
    }
    if is_key_pressed(KeyCode::R) {
        *sim = Sim::new();
    }
}

fn handle_camera(sim: &mut Sim, dt: f32) {
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        sim.camera_target.y += 300.0 / sim.camera_zoom * dt;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        sim.camera_target.y -= 300.0 / sim.camera_zoom * dt;
    }
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        sim.camera_target.x -= 300.0 / sim.camera_zoom * dt;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        sim.camera_target.x += 300.0 / sim.camera_zoom * dt;
    }

    let wheel = mouse_wheel();
    if wheel.1 != 0.0 {
        sim.camera_zoom *= 1.0 + wheel.1 * 0.1;
        sim.camera_zoom = sim.camera_zoom.clamp(0.05, 5.0);
    }
}
