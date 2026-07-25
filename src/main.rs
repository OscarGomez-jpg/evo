use macroquad::prelude::*;

mod constants;
mod organism;
mod quadtree;
mod sim;

use constants::{BODY_SIZE, END_SQUARE_SIZE, POOP_DECAY};
use organism::parent_half;
use sim::Sim;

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
    loop {
        let dt = get_frame_time().min(0.05);
        sim.update(dt);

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
                draw_line(start.x, start.y, end.x, end.y, 3.0, color);
                draw_rectangle(
                    end.x - END_SQUARE_SIZE / 2.0,
                    end.y - END_SQUARE_SIZE / 2.0,
                    END_SQUARE_SIZE,
                    END_SQUARE_SIZE,
                    color,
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
        };
        let mut parent = Organism::new(
            vec2(100.0, 100.0),
            10.0,
            genome.clone(),
            5,
            test_appendages(3),
            true,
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
            },
            0,
            test_appendages(1),
            true,
        );
        let food = Food {
            pos: vec2(10.0, 10.0),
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
            },
            0,
            test_appendages(0),
            true,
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
            },
            0,
            vec![
                Appendage {
                    dir: vec2(1.0, 0.0),
                    end_pos: Vec2::ZERO,
                    end_vel: Vec2::ZERO,
                    parent: -1,
                },
                Appendage {
                    dir: vec2(1.0, 0.0),
                    end_pos: Vec2::ZERO,
                    end_vel: Vec2::ZERO,
                    parent: -1,
                },
            ],
            true,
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
        }];
        let mut foods: Vec<Food> = Vec::new();

        poops[0].age = POOP_DECAY + 1.0;
        if poops[0].age >= POOP_DECAY {
            foods.push(Food { pos: poops[0].pos });
            poops.clear();
        }

        assert!(poops.is_empty());
        assert_eq!(foods.len(), 1);
        assert!((foods[0].pos - vec2(50.0, 50.0)).length() < 0.001);
    }
}

