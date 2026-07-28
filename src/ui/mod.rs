//! UI state types and the main per-frame `tick`.

use macroquad::prelude::*;

use crate::config::SimConfig;
use crate::constants;
use crate::organism::Genome;
use crate::sim::Sim;

mod editor;
mod input;
mod render;
mod prestart;

pub use editor::Editor;
pub use input::handle_input;
pub use prestart::draw_prestart;
pub use render::draw;

/// Application mode.
pub enum Mode {
    PreStart,
    Edit,
    Simulation,
}

/// Debug visualization toggles — press number keys to toggle.
pub struct DebugState {
    pub show_vision: bool,
    pub show_memory: bool,
    pub show_health: bool,
    pub show_stats: bool,
    pub show_sex: bool,
    pub show_energy: bool,
    pub show_generation: bool,
    pub show_genome: bool,
}

impl DebugState {
    pub fn new() -> Self {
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

/// Top-level UI state — everything the UI needs that isn't in `Sim`.
pub struct AppState {
    pub sim: Sim,
    pub debug: DebugState,
    pub mode: Mode,
    pub paused: bool,
    pub editor: Editor,
    pub last_place: Vec2,
    pub rng: ::rand::rngs::ThreadRng,
    pub config_path: String,
    pub status_msg: String,
    pub prestart_tab: usize,
    pub prestart_scroll: f32,
    pub prestart_sel: isize,
    pub prestart_edit: Option<String>,
}

impl AppState {
    pub fn new(config_path: &str) -> Self {
        let mut rng = ::rand::thread_rng();
        Self {
            sim: Sim::new(),
            debug: DebugState::new(),
            mode: Mode::PreStart,
            paused: false,
            editor: Editor {
                genome: Genome::random(&mut rng),
                appendages: 3,
                batch: 0,
            },
            last_place: Vec2::ZERO,
            rng,
            config_path: config_path.to_string(),
            status_msg: String::new(),
            prestart_tab: 0,
            prestart_scroll: 0.0,
            prestart_sel: -1,
            prestart_edit: None,
        }
    }

    pub fn start_simulation(&mut self) {
        self.sim = Sim::new();
        self.mode = Mode::Simulation;
        self.paused = false;
    }

    /// Advance one frame: input → placement → sim update → render.
    pub fn tick(&mut self) {
        let dt = get_frame_time().min(0.05);

        match self.mode {
            Mode::PreStart => {
                prestart::handle(self);
                draw_prestart(self);
            }
            _ => {
                let cam = Camera2D {
                    target: self.sim.camera_target,
                    zoom: vec2(
                        2.0 * self.sim.camera_zoom / screen_width(),
                        -2.0 * self.sim.camera_zoom / screen_height(),
                    ),
                    ..Default::default()
                };

                handle_input(self, dt);
                editor::place(self, &cam);
                if matches!(self.mode, Mode::Simulation) && !self.paused {
                    self.sim.update(dt);
                }
                draw(self, &cam);
            }
        }
    }

    pub fn reload_config(&mut self) {
        match SimConfig::from_file(&self.config_path) {
            Ok(config) => {
                constants::init(config);
                self.status_msg = format!("Loaded config from {}", self.config_path);
            }
            Err(e) => {
                self.status_msg = format!("Error: {e}");
            }
        }
    }

    pub fn write_default_config(&self) {
        let config = SimConfig::default();
        match config.save_to_file(&self.config_path) {
            Ok(()) => {
                // re-init after writing
                constants::init(config);
            }
            Err(_) => {} // silently ignore
        }
    }
}
