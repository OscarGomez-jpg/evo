//! All tunable simulation constants in one place.

/// World width in pixels.
pub const WORLD_W: f32 = 8000.0;
/// World height in pixels.
pub const WORLD_H: f32 = 8000.0;
/// Base energy drain per second.
pub const BASAL_COST: f32 = 0.1;
/// Energy cost per unit of appendage size per second.
pub const APPENDAGE_COST: f32 = 0.03;
/// Thrust acceleration multiplier.
pub const THRUST_ACCEL: f32 = 200.0;
/// Velocity drag per frame (0-1, lower = more drag).
pub const DRAG: f32 = 0.95;
/// Radius within which an organism can eat food.
pub const EAT_RADIUS: f32 = 10.0;
/// Per-limb heading deviation in radians (~20°).
pub const HEADING_JITTER: f32 = 0.35;
/// Energy below which the organism starts worrying.
pub const LOW_ENERGY: f32 = 3.0;
/// Bonus thrust/jitter fraction at zero energy.
pub const WORRY_MULT: f32 = 1.5;
/// Maximum combined food + poop items.
pub const FOOD_CAP: usize = 3000;
/// Food spawned per second during daytime.
pub const FOOD_SPAWN_PER_SEC: f32 = 30.0;
/// Number of food items per patch burst.
pub const FOOD_PATCH_SIZE: usize = 25;
/// Radius of a food patch scatter.
pub const FOOD_PATCH_RADIUS: f32 = 250.0;
/// Seconds before a poop decays into food (daytime).
pub const POOP_DECAY: f32 = 15.0;
/// Initial organism count.
pub const SEED_COUNT: usize = 30;
/// Maximum appendages per organism.
pub const MAX_APPENDAGES: u32 = 20;
/// Genome mutation step size.
pub const MUTATION_RATE: f32 = 0.1;
/// Default camera zoom level.
pub const DEFAULT_ZOOM: f32 = 0.5;
/// Body square side length in pixels.
pub const BODY_SIZE: f32 = 12.0;
/// Appendage rest length in pixels.
pub const APPENDAGE_LEN: f32 = 16.0;
/// Appendage end square side length (before size scaling).
pub const END_SQUARE_SIZE: f32 = 7.0;
/// Appendage spring constant.
pub const SPRING_K: f32 = 30.0;
/// Appendage damping constant.
pub const DAMP_K: f32 = 8.0;
/// 1/sqrt(2) — used for fixed diagonal directions.
pub const APP_HALF: f32 = 0.70710678;

/// Items per quadtree node before subdivision.
pub const QT_CAPACITY: usize = 8;
/// Maximum quadtree subdivision depth.
pub const QT_MAX_DEPTH: u32 = 8;
/// Collision restitution coefficient.
pub const REST: f32 = 0.3;
/// Energy threshold below which an organism will cannibalize.
pub const CANNIBAL_THRESHOLD: f32 = 0.01;
/// Energy drained per second from a victim.
pub const CANNIBAL_RATE: f32 = 3.0;
/// Maximum HP per appendage.
pub const APPENDAGE_MAX_HP: f32 = 70.0;
/// HP lost per appendage on each collision.
pub const COLLISION_DAMAGE: f32 = 0.01;
/// HP lost per appendage per second of cannibalism.
pub const CANNIBAL_DAMAGE: f32 = 0.5;
/// Seconds before a corpse decays into food.
pub const CORPSE_DECAY_TIME: f32 = 15.0;
/// Food items spawned from a decayed corpse.
pub const CORPSE_FOOD_COUNT: usize = 4;
/// Max entries per memory category.
pub const MEMORY_MAX_SIZE: usize = 8;
/// Probability each memory entry is inherited.
pub const MEMORY_INHERIT_RATE: f32 = 0.7;
/// Position jitter range on inherited memories.
pub const MEMORY_MUTATION_JITTER: f32 = 50.0;
/// Sexuality threshold above which sexual reproduction is preferred.
pub const WINSIL_OR_YANDEL: f32 = 0.3;

/// Full day+night cycle length in seconds.
pub const CYCLE_LENGTH: f32 = 120.0;
/// Fraction of cycle that is daytime.
pub const DAY_FRACTION: f32 = 0.5;
/// Minimum appendage size multiplier.
pub const APPENDAGE_MIN_SIZE: f32 = 0.5;
/// Maximum appendage size multiplier.
pub const APPENDAGE_MAX_SIZE: f32 = 2.0;
/// Per-second aggression decay rate.
pub const AGGRESSION_DECAY: f32 = 0.02;
