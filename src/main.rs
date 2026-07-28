//! # Evolving
//! Artificial life simulation with heritable genomes, limb-based locomotion,
//! food foraging, cannibalism, endosymbiotic merging, and a day/night cycle.
//! Built with `macroquad` for 2D rendering.
//!
//! UI code lives in `ui/` submodules (input, rendering, editor).

use macroquad::prelude::*;

mod config;
mod constants;
mod organism;
mod quadtree;
mod sim;
mod ui;

fn window_conf() -> Conf {
    Conf {
        window_title: "Evolving".to_string(),
        window_width: 1200,
        window_height: 800,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let config_path = "config/default.toml";

    let config = match config::SimConfig::from_file(config_path) {
        Ok(c) => c,
        Err(_) => {
            let c = config::SimConfig::default();
            let _ = c.save_to_file(config_path);
            c
        }
    };
    constants::init(config);

    let mut state = ui::AppState::new(config_path);
    loop {
        state.tick();
        next_frame().await;
    }
}

// ponytail: self-check tests, no framework needed
#[cfg(test)]
mod tests {
    use crate::constants::POOP_DECAY;
    use crate::organism::*;
    use ::rand::Rng;
    use macroquad::prelude::*;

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
            mut_energy_appetite: 1.0,
            merge_affinity: 0.5,
            energy_capacity: 20.0,
            speed_mult: 1.0,
            mut_chance: 1.0,
            metabolism: 1.0,
            lifespan: 60.0,
            vision: 300.0,
            sexuality: 0.5,
            appendage_size: 1.0,
            brain: Brain::random(&mut rng),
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
    fn test_brain_forward() {
        let mut rng = ::rand::thread_rng();
        let brain = Brain::random(&mut rng);
        let inputs = [0.0f32; 8];
        match brain.forward(&inputs) {
            Action::Seek(_) | Action::Mutate | Action::Reproduce | Action::Wander => {}
        }
    }

    #[test]
    fn test_poop_decay() {
        let mut poops = vec![Poop {
            pos: vec2(50.0, 50.0),
            age: 0.0,
            generation: 0,
        }];
        let mut foods: Vec<Food> = Vec::new();

        poops[0].age = POOP_DECAY() + 1.0;
        if poops[0].age >= POOP_DECAY() {
            foods.push(Food {
                pos: poops[0].pos,
                generation: 0,
            });
            poops.clear();
        }

        assert!(poops.is_empty());
        assert_eq!(foods.len(), 1);
        assert!((foods[0].pos - vec2(50.0, 50.0)).length() < 0.001);
    }
}
