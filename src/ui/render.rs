//! All rendering: world objects, debug overlays, HUD, and panels.

use macroquad::prelude::*;

use crate::constants::{BODY_SIZE, END_SQUARE_SIZE, FOOD_CAP, POOP_DECAY};
use crate::organism::parent_half;
use crate::ui::{AppState, DebugState, Mode};

/// Draw everything for one frame.
pub fn draw(state: &AppState, cam: &Camera2D) {
    set_camera(cam);
    clear_background(Color::new(0.04, 0.12, 0.18, 1.0));

    draw_cursor(state, cam);
    draw_foods(&state.sim.foods);
    draw_poops(&state.sim.poops);
    for org in &state.sim.organisms {
        draw_organism(org, &state.debug);
    }

    set_default_camera();
    draw_hud(state);
}

fn draw_cursor(state: &AppState, cam: &Camera2D) {
    if !matches!(state.mode, Mode::Edit) {
        return;
    }
    let world = cam.screen_to_world(vec2(mouse_position().0, mouse_position().1));
    draw_circle_lines(world.x, world.y, 20.0, 1.0, Color::new(0.0, 1.0, 1.0, 0.6));
}

fn draw_foods(foods: &[crate::organism::Food]) {
    for food in foods {
        draw_circle(food.pos.x, food.pos.y, 4.0, Color::new(0.3, 1.0, 0.3, 0.9));
    }
}

fn draw_poops(poops: &[crate::organism::Poop]) {
    for poop in poops {
        let gray = (poop.age / POOP_DECAY()).clamp(0.0, 1.0);
        draw_circle(
            poop.pos.x, poop.pos.y, 5.0,
            Color::new(0.5 - gray * 0.3, 0.35 - gray * 0.15, 0.1, 0.9),
        );
    }
}

fn draw_organism(org: &crate::organism::Organism, debug: &DebugState) {
    let r = org.genome.thrust_ratio;
    let b = 1.0 - r;
    let color = Color::new(r * 0.7 + 0.3, 0.4, b * 0.7 + 0.3, 1.0);

    draw_rectangle(
        org.pos.x - BODY_SIZE() / 2.0, org.pos.y - BODY_SIZE() / 2.0,
        BODY_SIZE(), BODY_SIZE(), color,
    );

    let tips: Vec<Vec2> = org.appendages.iter().map(|a| a.end_pos).collect();
    for ap in &org.appendages {
        let parent_pos = if ap.parent < 0 { org.pos } else { tips[ap.parent as usize] };
        let start = parent_pos + ap.dir * parent_half(ap.parent);
        let thickness = 2.0 + ap.size;
        let end_size = END_SQUARE_SIZE() * ap.size;
        draw_line(start.x, start.y, ap.end_pos.x, ap.end_pos.y, thickness, color);
        draw_rectangle(
            ap.end_pos.x - end_size / 2.0, ap.end_pos.y - end_size / 2.0,
            end_size, end_size, color,
        );
    }

    if debug.show_vision {
        draw_circle_lines(org.pos.x, org.pos.y, org.genome.vision, 32.0, Color::new(1.0, 1.0, 0.0, 0.3));
    }

    if debug.show_memory {
        for &pos in &org.memory.food_hotspots[..org.memory.food_count] {
            draw_circle(pos.x, pos.y, 6.0, Color::new(0.0, 1.0, 0.0, 0.5));
        }
        for &pos in &org.memory.threats[..org.memory.threat_count] {
            draw_circle(pos.x, pos.y, 6.0, Color::new(1.0, 0.0, 0.0, 0.5));
        }
        for &dir in &org.memory.dangerous_dirs[..org.memory.danger_count] {
            let end = org.pos + dir * 30.0;
            draw_line(org.pos.x, org.pos.y, end.x, end.y, 2.0, Color::new(1.0, 0.5, 0.0, 0.7));
        }
    }

    if debug.show_health {
        for ap in &org.appendages {
            let health_ratio = (ap.hp / ap.max_hp).clamp(0.0, 1.0);
            let bar_x = ap.end_pos.x - 6.0;
            let bar_y = ap.end_pos.y - END_SQUARE_SIZE();
            draw_rectangle(bar_x, bar_y, 12.0, 2.0, Color::new(0.5, 0.0, 0.0, 0.8));
            let hc = if health_ratio > 0.5 {
                Color::new(1.0 - health_ratio, 1.0, 0.0, 0.9)
            } else {
                Color::new(1.0, health_ratio * 2.0, 0.0, 0.9)
            };
            draw_rectangle(bar_x, bar_y, 12.0 * health_ratio, 2.0, hc);
        }
    }

    if debug.show_sex {
        let sc = if org.sex { Color::new(0.3, 0.3, 1.0, 0.9) } else { Color::new(1.0, 0.3, 0.8, 0.9) };
        draw_circle(org.pos.x, org.pos.y - BODY_SIZE(), 3.0, sc);
    }

    if debug.show_energy {
        let ratio = (org.energy / org.genome.energy_capacity).clamp(0.0, 1.0);
        let bx = org.pos.x - BODY_SIZE() / 2.0;
        let by = org.pos.y + BODY_SIZE() / 2.0 + 2.0;
        draw_rectangle(bx, by, BODY_SIZE(), 2.0, Color::new(0.3, 0.3, 0.3, 0.8));
        draw_rectangle(bx, by, BODY_SIZE() * ratio, 2.0, Color::new(0.0, 0.8, 1.0, 0.9));
    }

    if debug.show_generation {
        draw_text(
            &format!("{}", org.generation),
            org.pos.x - 4.0, org.pos.y + BODY_SIZE() + 10.0,
            10.0, Color::new(1.0, 1.0, 1.0, 0.8),
        );
    }
}

fn draw_hud(state: &AppState) {
    let sim = &state.sim;
    let debug = &state.debug;
    let mode = &state.mode;
    let paused = state.paused;
    let editor = &state.editor;

    let hud_color = Color::new(0.8, 0.9, 1.0, 1.0);

    // Mode indicator
    let (mode_color, mode_text) = match mode {
        Mode::PreStart => (Color::new(0.0, 1.0, 1.0, 1.0), "PRE-START"),
        Mode::Edit => (Color::new(0.0, 1.0, 1.0, 1.0), "EDIT [Tab: Sim]"),
        Mode::Simulation => {
            if paused {
                (Color::new(0.3, 1.0, 0.3, 1.0), "SIMULATION PAUSED [Tab: Edit]")
            } else {
                (Color::new(0.3, 1.0, 0.3, 1.0), "SIMULATION [Tab: Edit]")
            }
        }
    };
    draw_text(mode_text, 10.0, 30.0, 20.0, mode_color);

    // Simulation stats
    draw_text(&format!("Organisms: {}", sim.organisms.len()), 10.0, 55.0, 20.0, hud_color);
    draw_text(&format!("Food: {}", sim.foods.len()), 10.0, 80.0, 20.0, hud_color);
    draw_text(&format!("Poops: {}", sim.poops.len()), 10.0, 105.0, 20.0, hud_color);
    draw_text(&format!("Bio (cap {}): {}", FOOD_CAP(), sim.foods.len() + sim.poops.len()), 10.0, 130.0, 20.0, hud_color);
    draw_text(&format!("Max Gen: {}", sim.max_generation), 10.0, 155.0, 20.0, hud_color);
    draw_text(&format!("FPS: {}", get_fps()), 10.0, 180.0, 20.0, hud_color);

    let day = if sim.is_day() { "DAY" } else { "NIGHT" };
    draw_text(day, 10.0, 205.0, 20.0, hud_color);

    // Editor panel (left side, below HUD)
    if matches!(mode, Mode::Edit) {
        let ey = 230.0;
        let ex = 10.0;
        draw_rectangle(ex, ey - 20.0, 250.0, 155.0, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_text("EDITOR", ex, ey, 18.0, Color::new(0.0, 1.0, 1.0, 1.0));
        draw_text(&format!("Appendages: {}", editor.appendages), ex, ey + 25.0, 14.0, hud_color);
        draw_text(&format!("Thrust: {:.2}", editor.genome.thrust_ratio), ex, ey + 45.0, 14.0, hud_color);
        draw_text(&format!("Speed: {:.2}", editor.genome.speed_mult), ex, ey + 65.0, 14.0, hud_color);
        draw_text(&format!("Lifespan: {:.0}s", editor.genome.lifespan), ex, ey + 85.0, 14.0, hud_color);
        draw_text(&format!("Batch: {}", if editor.batch == 0 { "single".into() } else { format!("{}", editor.batch) }), ex, ey + 105.0, 14.0, hud_color);
        draw_text("[G] Rnd  [+/-] Lmb  [[/]] Btch", ex, ey + 125.0, 12.0, hud_color);
        draw_text("LMB:1  RMB:Btch+Rnd  Enter:Btch", ex, ey + 140.0, 12.0, hud_color);
    }

    // Debug indicators (below editor panel in edit mode)
    let debug_y = if matches!(mode, Mode::Edit) { 410.0 } else { 240.0 };
    let dc = Color::new(1.0, 0.8, 0.0, 1.0);
    draw_text("Debug (1-8):", 10.0, debug_y, 16.0, dc);
    draw_text(&format!("1:Vision {}", onoff(debug.show_vision)), 10.0, debug_y + 20.0, 14.0, dc);
    draw_text(&format!("2:Memory {}", onoff(debug.show_memory)), 10.0, debug_y + 38.0, 14.0, dc);
    draw_text(&format!("3:Health {}", onoff(debug.show_health)), 10.0, debug_y + 56.0, 14.0, dc);
    draw_text(&format!("4:Stats {}", onoff(debug.show_stats)), 10.0, debug_y + 74.0, 14.0, dc);
    draw_text(&format!("5:Sex {}", onoff(debug.show_sex)), 10.0, debug_y + 92.0, 14.0, dc);
    draw_text(&format!("6:Energy {}", onoff(debug.show_energy)), 10.0, debug_y + 110.0, 14.0, dc);
    draw_text(&format!("7:Gen {}", onoff(debug.show_generation)), 10.0, debug_y + 128.0, 14.0, dc);
    draw_text(&format!("8:Genome {}", onoff(debug.show_genome)), 10.0, debug_y + 146.0, 14.0, dc);

    // Stats panel
    if debug.show_stats && !sim.organisms.is_empty() {
        let org = &sim.organisms[0];
        let px = screen_width() - 250.0;
        let py = 30.0;
        draw_rectangle(px - 10.0, py - 20.0, 250.0, 200.0, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_text("Organism #0 Stats", px, py, 18.0, hud_color);
        let mut y = py + 25.0;
        draw_text(&format!("Energy: {:.1}/{:.1}", org.energy, org.genome.energy_capacity), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Age: {:.1}/{:.1}s", org.age, org.genome.lifespan), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Generation: {}", org.generation), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Sex: {}", if org.sex { "Male" } else { "Female" }), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Appendages: {}", org.appendages.len()), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Vision: {:.0}px", org.genome.vision), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Sexuality: {:.2}", org.genome.sexuality), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Memory: F{} T{} D{}", org.memory.food_count, org.memory.threat_count, org.memory.danger_count), px, y, 14.0, hud_color);
    }

    // Genome panel
    if debug.show_genome && !sim.organisms.is_empty() {
        let org = &sim.organisms[0];
        let px = screen_width() - 250.0;
        let py = 250.0;
        draw_rectangle(px - 10.0, py - 20.0, 250.0, 180.0, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_text("Genome Traits", px, py, 18.0, hud_color);
        let mut y = py + 25.0;
        draw_text(&format!("Thrust: {:.2}", org.genome.thrust_ratio), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Mut Appetite: {:.2}", org.genome.mut_energy_appetite), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Merge Affinity: {:.2}", org.genome.merge_affinity), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Speed Mult: {:.2}", org.genome.speed_mult), px, y, 14.0, hud_color); y += 18.0;
        draw_text(&format!("Metabolism: {:.2}", org.genome.metabolism), px, y, 14.0, hud_color);
    }
}

fn onoff(v: bool) -> &'static str {
    if v { "ON" } else { "OFF" }
}
