// ponytail: all tunable knobs in one place — no config struct, just consts.

pub const WORLD_W: f32 = 8000.0;
pub const WORLD_H: f32 = 8000.0;
pub const BASAL_COST: f32 = 0.1;
pub const APPENDAGE_COST: f32 = 0.03;
pub const BASE_SENSOR: f32 = 60.0;
pub const SENSOR_PER_APP: f32 = 15.0;
pub const THRUST_ACCEL: f32 = 200.0;
pub const DRAG: f32 = 0.95;
pub const EAT_RADIUS: f32 = 10.0;
pub const HEADING_JITTER: f32 = 0.35; // radians (~20°) per-limb deviation from the body's heading
pub const LOW_ENERGY: f32 = 3.0; // below this, the organism starts to worry
pub const WORRY_MULT: f32 = 1.5; // bonus thrust/jitter fraction at zero energy
pub const FOOD_CAP: usize = 5000; // shared cap on food + poop combined
pub const FOOD_SPAWN_PER_SEC: f32 = 30.0;
pub const FOOD_PATCH_SIZE: usize = 25; // food items per patch burst
pub const FOOD_PATCH_RADIUS: f32 = 250.0; // spread radius of a patch
pub const POOP_DECAY: f32 = 15.0;
pub const SEED_COUNT: usize = 30;
pub const MAX_APPENDAGES: u32 = 20;
pub const MUTATION_RATE: f32 = 0.1;
pub const DEFAULT_ZOOM: f32 = 0.5;
pub const BODY_SIZE: f32 = 12.0;
pub const APPENDAGE_LEN: f32 = 16.0;
pub const END_SQUARE_SIZE: f32 = 7.0;
pub const SPRING_K: f32 = 30.0;
pub const DAMP_K: f32 = 8.0;
pub const APP_HALF: f32 = 0.70710678; // 1/sqrt(2)

pub const QT_CAPACITY: usize = 8;
pub const QT_MAX_DEPTH: u32 = 8;
pub const REST: f32 = 0.3; // collision restitution
pub const CANNIBAL_THRESHOLD: f32 = 2.0; // below this energy, an organism will bite touching healthy ones
pub const CANNIBAL_RATE: f32 = 3.0;      // energy/sec drained from a victim per biting pair

