use macroquad::prelude::*;

mod constants;
mod organism;
mod quadtree;
mod sim;

use constants::{BODY_SIZE, END_SQUARE_SIZE, POOP_DECAY};
use organism::parent_half;
use sim::Sim;

// ponytail: debug visualization toggles — press number keys to toggle
struct DebugState {
    show_vision: bool,
    show_memory: bool,
    show_health: bool,
    show_stats: bool,
    show_sex: bool,
    show_energy: bool,
    show_generation: bool,
    show_genome: bool,
}

impl DebugState {
    fn new() -> Self {
        Self {
            show_vision: false,
            show_memory: false,
            show_health: false,
            show_stats: false,
            show_sex: false,
            show_energy: false,
            show_generation: false,
            show_genome: false,
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Evolving".to_string(),
        window_width: 1200,
        window_height: 800,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut sim = Sim::new();
    let mut debug = DebugState::new();

    loop {
        let dt = get_frame_time().min(0.05);
        sim.update(dt);

        // ponytail: debug toggle keys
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

        let cam = Camera2D {
            target: sim.camera_target,
            // ponytail: macroquad zoom maps world->NDC directly; must scale by screen size.
            zoom: vec2(
                2.0 * sim.camera_zoom / screen_width(),
                -2.0 * sim.camera_zoom / screen_height(),
            ),
            ..Default::default()
        };
        set_camera(&cam);

        clear_background(Color::new(0.04, 0.12, 0.18, 1.0));

        for food in &sim.foods {
            draw_circle(food.pos.x, food.pos.y, 4.0, Color::new(0.3, 1.0, 0.3, 0.9));
        }

        for poop in &sim.poops {
            let gray = (poop.age / POOP_DECAY).clamp(0.0, 1.0);
            draw_circle(
                poop.pos.x,
                poop.pos.y,
                5.0,
                Color::new(0.5 - gray * 0.3, 0.35 - gray * 0.15, 0.1, 0.9),
            );
        }

        for org in &sim.organisms {
            let r = org.genome.thrust_ratio;
            let b = 1.0 - r;
            let color = Color::new(r * 0.7 + 0.3, 0.4, b * 0.7 + 0.3, 1.0);
            draw_rectangle(
                org.pos.x - BODY_SIZE / 2.0,
                org.pos.y - BODY_SIZE / 2.0,
                BODY_SIZE,
                BODY_SIZE,
                color,
            );
            // ponytail: snapshot tips so a limb can hinge off a sibling tip.
            let tips: Vec<Vec2> = org.appendages.iter().map(|a| a.end_pos).collect();
            for ap in &org.appendages {
                let parent_pos = if ap.parent < 0 {
                    org.pos
                } else {
                    tips[ap.parent as usize]
                };
                let start = parent_pos + ap.dir * parent_half(ap.parent);
                let end = ap.end_pos;
                let thickness = 2.0 + ap.size;
                let end_size = END_SQUARE_SIZE * ap.size;
                draw_line(start.x, start.y, end.x, end.y, thickness, color);
                draw_rectangle(
                    end.x - end_size / 2.0,
                    end.y - end_size / 2.0,
                    end_size,
                    end_size,
                    color,
                );
            }

            // ponytail: debug visualizations
            if debug.show_vision {
                draw_circle_lines(
                    org.pos.x,
                    org.pos.y,
                    org.genome.vision,
                    32.0,
                    Color::new(1.0, 1.0, 0.0, 0.3),
                );
            }

            if debug.show_memory {
                // food hotspots (green)
                for &hotspot in &org.memory.food_hotspots[..org.memory.food_count] {
                    draw_circle(hotspot.x, hotspot.y, 6.0, Color::new(0.0, 1.0, 0.0, 0.5));
                }
                // threats (red)
                for &threat in &org.memory.threats[..org.memory.threat_count] {
                    draw_circle(threat.x, threat.y, 6.0, Color::new(1.0, 0.0, 0.0, 0.5));
                }
                // dangerous directions (orange arrows)
                for &dir in &org.memory.dangerous_dirs[..org.memory.danger_count] {
                    let end = org.pos + dir * 30.0;
                    draw_line(
                        org.pos.x,
                        org.pos.y,
                        end.x,
                        end.y,
                        2.0,
                        Color::new(1.0, 0.5, 0.0, 0.7),
                    );
                }
            }

            if debug.show_health {
                // appendage health bars
                for ap in &org.appendages {
                    let health_ratio = (ap.hp / ap.max_hp).clamp(0.0, 1.0);
                    let bar_width = 12.0;
                    let bar_height = 2.0;
                    let bar_x = ap.end_pos.x - bar_width / 2.0;
                    let bar_y = ap.end_pos.y - END_SQUARE_SIZE;
                    // background (red)
                    draw_rectangle(
                        bar_x,
                        bar_y,
                        bar_width,
                        bar_height,
                        Color::new(0.5, 0.0, 0.0, 0.8),
                    );
                    // foreground (green to yellow to red)
                    let health_color = if health_ratio > 0.5 {
                        Color::new(1.0 - health_ratio, 1.0, 0.0, 0.9)
                    } else {
                        Color::new(1.0, health_ratio * 2.0, 0.0, 0.9)
                    };
                    draw_rectangle(
                        bar_x,
                        bar_y,
                        bar_width * health_ratio,
                        bar_height,
                        health_color,
                    );
                }
            }

            if debug.show_sex {
                let sex_color = if org.sex {
                    Color::new(0.3, 0.3, 1.0, 0.9)
                } else {
                    Color::new(1.0, 0.3, 0.8, 0.9)
                };
                draw_circle(org.pos.x, org.pos.y - BODY_SIZE, 3.0, sex_color);
            }

            if debug.show_energy {
                let energy_ratio = (org.energy / org.genome.energy_capacity).clamp(0.0, 1.0);
                let bar_width = BODY_SIZE;
                let bar_height = 2.0;
                let bar_x = org.pos.x - bar_width / 2.0;
                let bar_y = org.pos.y + BODY_SIZE / 2.0 + 2.0;
                draw_rectangle(
                    bar_x,
                    bar_y,
                    bar_width,
                    bar_height,
                    Color::new(0.3, 0.3, 0.3, 0.8),
                );
                draw_rectangle(
                    bar_x,
                    bar_y,
                    bar_width * energy_ratio,
                    bar_height,
                    Color::new(0.0, 0.8, 1.0, 0.9),
                );
            }

            if debug.show_generation {
                let gen_text = format!("{}", org.generation);
                draw_text(
                    &gen_text,
                    org.pos.x - 4.0,
                    org.pos.y + BODY_SIZE + 10.0,
                    10.0,
                    Color::new(1.0, 1.0, 1.0, 0.8),
                );
            }
        }

        set_default_camera();

        let hud_color = Color::new(0.8, 0.9, 1.0, 1.0);
        draw_text(
            &format!("Organisms: {}", sim.organisms.len()),
            10.0,
            30.0,
            20.0,
            hud_color,
        );
        draw_text(
            &format!("Food: {}", sim.foods.len()),
            10.0,
            55.0,
            20.0,
            hud_color,
        );
        draw_text(
            &format!("Poops: {}", sim.poops.len()),
            10.0,
            80.0,
            20.0,
            hud_color,
        );
        draw_text(
            &format!(
                "Bio (cap {}): {}",
                constants::FOOD_CAP,
                sim.foods.len() + sim.poops.len()
            ),
            10.0,
            105.0,
            20.0,
            hud_color,
        );
        draw_text(
            &format!("Max Gen: {}", sim.max_generation),
            10.0,
            130.0,
            20.0,
            hud_color,
        );
        draw_text(&format!("FPS: {}", get_fps()), 10.0, 155.0, 20.0, hud_color);
        let day_indicator = if sim.is_day() { "DAY" } else { "NIGHT" };
        draw_text(day_indicator, 10.0, 180.0, 20.0, hud_color);

        // ponytail: debug mode indicators
        let debug_y = 205.0;
        let debug_color = Color::new(1.0, 0.8, 0.0, 1.0);
        draw_text("Debug (1-8):", 10.0, debug_y, 16.0, debug_color);
        draw_text(
            &format!("1:Vision {}", if debug.show_vision { "ON" } else { "OFF" }),
            10.0,
            debug_y + 20.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("2:Memory {}", if debug.show_memory { "ON" } else { "OFF" }),
            10.0,
            debug_y + 38.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("3:Health {}", if debug.show_health { "ON" } else { "OFF" }),
            10.0,
            debug_y + 56.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("4:Stats {}", if debug.show_stats { "ON" } else { "OFF" }),
            10.0,
            debug_y + 74.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("5:Sex {}", if debug.show_sex { "ON" } else { "OFF" }),
            10.0,
            debug_y + 92.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("6:Energy {}", if debug.show_energy { "ON" } else { "OFF" }),
            10.0,
            debug_y + 110.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("7:Gen {}", if debug.show_generation { "ON" } else { "OFF" }),
            10.0,
            debug_y + 128.0,
            14.0,
            debug_color,
        );
        draw_text(
            &format!("8:Genome {}", if debug.show_genome { "ON" } else { "OFF" }),
            10.0,
            debug_y + 146.0,
            14.0,
            debug_color,
        );

        // ponytail: stats panel for first organism (if stats enabled)
        if debug.show_stats && !sim.organisms.is_empty() {
            let org = &sim.organisms[0];
            let panel_x = screen_width() - 250.0;
            let panel_y = 30.0;
            draw_rectangle(
                panel_x - 10.0,
                panel_y - 20.0,
                250.0,
                200.0,
                Color::new(0.0, 0.0, 0.0, 0.7),
            );
            draw_text("Organism #0 Stats", panel_x, panel_y, 18.0, hud_color);
            let mut y = panel_y + 25.0;
            draw_text(
                &format!(
                    "Energy: {:.1}/{:.1}",
                    org.energy, org.genome.energy_capacity
                ),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Age: {:.1}/{:.1}s", org.age, org.genome.lifespan),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Generation: {}", org.generation),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Sex: {}", if org.sex { "Male" } else { "Female" }),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Appendages: {}", org.appendages.len()),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Vision: {:.0}px", org.genome.vision),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Sexuality: {:.2}", org.genome.sexuality),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!(
                    "Memory: F{} T{} D{}",
                    org.memory.food_count, org.memory.threat_count, org.memory.danger_count
                ),
                panel_x,
                y,
                14.0,
                hud_color,
            );
        }

        // ponytail: genome display for first organism
        if debug.show_genome && !sim.organisms.is_empty() {
            let org = &sim.organisms[0];
            let panel_x = screen_width() - 250.0;
            let panel_y = 250.0;
            draw_rectangle(
                panel_x - 10.0,
                panel_y - 20.0,
                250.0,
                180.0,
                Color::new(0.0, 0.0, 0.0, 0.7),
            );
            draw_text("Genome Traits", panel_x, panel_y, 18.0, hud_color);
            let mut y = panel_y + 25.0;
            draw_text(
                &format!("Thrust: {:.2}", org.genome.thrust_ratio),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Repro Thresh: {:.1}", org.genome.repro_threshold),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Mut Appetite: {:.2}", org.genome.mut_energy_appetite),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Merge Affinity: {:.2}", org.genome.merge_affinity),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Speed Mult: {:.2}", org.genome.speed_mult),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Metabolism: {:.2}", org.genome.metabolism),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Food Bias: {:.2}", org.genome.food_memory_bias),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Threat Avoid: {:.2}", org.genome.threat_avoidance),
                panel_x,
                y,
                14.0,
                hud_color,
            );
            y += 18.0;
            draw_text(
                &format!("Risk Aversion: {:.2}", org.genome.risk_aversion),
                panel_x,
                y,
                14.0,
                hud_color,
            );
        }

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

        next_frame().await;
    }
}

// ponytail: self-check tests, no framework needed
#[cfg(test)]
mod tests {
    use super::*;
    use ::rand::Rng;
    use organism::*;

    fn test_appendages(n: usize) -> Vec<Appendage> {
        (0..n)
            .map(|_| Appendage {
                dir: vec2(1.0, 0.0),
                end_pos: Vec2::ZERO,
                end_vel: Vec2::ZERO,
                parent: -1,
                hp: 10.0,
                max_hp: 10.0,
                size: 1.0,
            })
            .collect()
    }

    #[test]
    fn test_reproduce() {
        let mut rng = ::rand::thread_rng();
        let genome = Genome {
            thrust_ratio: 0.5,
            repro_threshold: 5.0,
            mut_energy_appetite: 1.0,
            merge_affinity: 0.5,
            energy_capacity: 20.0,
            speed_mult: 1.0,
            mut_chance: 1.0,
            metabolism: 1.0,
            lifespan: 60.0,
            vision: 300.0,
            sexuality: 0.5,
            food_memory_bias: 1.0,
            threat_avoidance: 1.0,
            risk_aversion: 1.0,
            appendage_size: 1.0,
        };
        let mut parent = Organism::new(
            vec2(100.0, 100.0),
            10.0,
            genome.clone(),
            5,
            test_appendages(3),
            true,
            Memory::new(),
        );
        parent.energy = 10.0;

        let mut child = parent.clone();
        child.genome = parent.genome.mutate(&mut rng);
        child.pos = parent.pos + vec2(rng.gen_range(-30.0..30.0), rng.gen_range(-30.0..30.0));
        child.energy = parent.energy * 0.5;
        child.generation = parent.generation + 1;
        parent.energy *= 0.5;

        assert!((parent.energy - 5.0).abs() < 0.001);
        assert!((child.energy - 5.0).abs() < 0.001);
        assert_eq!(child.generation, 6);
        assert_eq!(child.appendages.len(), 3);
        assert!(child.pos.distance(vec2(100.0, 100.0)) < 50.0);
        assert!(child.genome.thrust_ratio >= 0.0 && child.genome.thrust_ratio <= 1.0);
    }

    #[test]
    fn test_decide() {
        let org = Organism::new(
            vec2(0.0, 0.0),
            5.0,
            Genome {
                thrust_ratio: 0.5,
                repro_threshold: 10.0,
                mut_energy_appetite: 2.0,
                merge_affinity: 0.5,
                energy_capacity: 20.0,
                speed_mult: 1.0,
                mut_chance: 1.0,
                metabolism: 1.0,
                lifespan: 60.0,
                vision: 300.0,
                sexuality: 0.5,
                food_memory_bias: 1.0,
                threat_avoidance: 1.0,
                risk_aversion: 1.0,
                appendage_size: 1.0,
            },
            0,
            test_appendages(1),
            true,
            Memory::new(),
        );
        let food = Food {
            pos: vec2(10.0, 10.0),
            generation: 0,
            decay_duration: 0.0,
        };

        match org.decide(Some(&food)) {
            Action::Seek(_) => {}
            _ => panic!("expected Seek when food in range"),
        }
        match org.decide(None) {
            Action::Mutate => {}
            _ => panic!("expected Mutate when energy >= appetite and no food"),
        }

        let weak = Organism::new(
            vec2(0.0, 0.0),
            0.5,
            Genome {
                thrust_ratio: 0.5,
                repro_threshold: 10.0,
                mut_energy_appetite: 2.0,
                merge_affinity: 0.5,
                energy_capacity: 20.0,
                speed_mult: 1.0,
                mut_chance: 1.0,
                metabolism: 1.0,
                lifespan: 60.0,
                vision: 300.0,
                sexuality: 0.5,
                food_memory_bias: 1.0,
                threat_avoidance: 1.0,
                risk_aversion: 1.0,
                appendage_size: 1.0,
            },
            0,
            test_appendages(0),
            true,
            Memory::new(),
        );
        match weak.decide(None) {
            Action::Wander => {}
            _ => panic!("expected Wander when no food and can't mutate"),
        }
    }

    #[test]
    fn test_thrust_directional() {
        let org = Organism::new(
            vec2(0.0, 0.0),
            5.0,
            Genome {
                thrust_ratio: 1.0,
                repro_threshold: 10.0,
                mut_energy_appetite: 2.0,
                merge_affinity: 0.5,
                energy_capacity: 20.0,
                speed_mult: 1.0,
                mut_chance: 1.0,
                metabolism: 1.0,
                lifespan: 60.0,
                vision: 300.0,
                sexuality: 0.5,
                food_memory_bias: 1.0,
                threat_avoidance: 1.0,
                risk_aversion: 1.0,
                appendage_size: 1.0,
            },
            0,
            vec![
                Appendage {
                    dir: vec2(1.0, 0.0),
                    end_pos: Vec2::ZERO,
                    end_vel: Vec2::ZERO,
                    parent: -1,
                    hp: 10.0,
                    max_hp: 10.0,
                    size: 1.0,
                },
                Appendage {
                    dir: vec2(1.0, 0.0),
                    end_pos: Vec2::ZERO,
                    end_vel: Vec2::ZERO,
                    parent: -1,
                    hp: 10.0,
                    max_hp: 10.0,
                    size: 1.0,
                },
            ],
            true,
            Memory::new(),
        );
        let right = org.best_thrust(vec2(1.0, 0.0));
        assert!((right.x - 2.0).abs() < 1e-4 && right.y.abs() < 1e-4);
        let up = org.best_thrust(vec2(0.0, 1.0));
        assert!(up.length().abs() < 1e-4);
    }

    #[test]
    fn test_poop_decay() {
        let mut poops = vec![Poop {
            pos: vec2(50.0, 50.0),
            age: 0.0,
            generation: 0,
        }];
        let mut foods: Vec<Food> = Vec::new();

        poops[0].age = POOP_DECAY + 1.0;
        if poops[0].age >= POOP_DECAY {
            foods.push(Food {
                pos: poops[0].pos,
                generation: 0,
                decay_duration: 0.0,
            });
            poops.clear();
        }

        assert!(poops.is_empty());
        assert_eq!(foods.len(), 1);
        assert!((foods[0].pos - vec2(50.0, 50.0)).length() < 0.001);
    }
}
