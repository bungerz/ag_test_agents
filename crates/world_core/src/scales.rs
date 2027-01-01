//! The four fundamental scale anchors and ratios derived from them.
//!
//! No behavioral or social constants exist here.

/// Ticks per solar day.
pub const DAY_TICKS: u32 = 40;
/// Days per full seasonal year (4 seasons of 3 days each).
pub const YEAR_DAYS: u32 = 12;
/// Typical baseline lifespan in years.
pub const LIFESPAN_YEARS: f32 = 3.0;
/// Baseline physical force / lifting capacity of one adult body.
pub const BASE_HUMAN_STRENGTH: f32 = 1.0;

// --- Derived time scales ---
pub const YEAR_TICKS: u32 = DAY_TICKS * YEAR_DAYS;
pub const SEASON_TICKS: u32 = YEAR_TICKS / 4;
pub const LIFESPAN_TICKS: u32 = (YEAR_TICKS as f32 * LIFESPAN_YEARS) as u32;
pub const CHILDHOOD_TICKS: u32 = (LIFESPAN_TICKS as f32 * 0.12) as u32;

// --- Derived metabolic & thermal ratios ---
/// Resting energy lasts roughly 4 days; active movement drains faster.
pub const ENERGY_BURN_BASE: f32 = 1.0 / (DAY_TICKS as f32 * 4.2);
/// Resting multiplier on energy burn.
pub const ENERGY_BURN_REST_MULT: f32 = 0.65;
/// Cost of moving across flat ground relative to baseline burn.
pub const MOVE_STAMINA_COST: f32 = 0.032;
pub const MOVE_ENERGY_COST: f32 = ENERGY_BURN_BASE * 0.45;
/// Extra stamina recovered per rest tick.
pub const REST_STAMINA_RECOVERY: f32 = 0.14;
/// Passive stamina recovery per non-rest tick.
pub const PASSIVE_STAMINA_RECOVERY: f32 = 0.02;
/// Force exertion stamina cost.
pub const FORCE_STAMINA_COST: f32 = 0.06;
/// Force exertion energy cost.
pub const FORCE_ENERGY_COST: f32 = ENERGY_BURN_BASE * 0.6;
/// Warmth convergence rate per tick toward ambient buffered temperature.
pub const WARMTH_CONVERGENCE_RATE: f32 = 0.75 / DAY_TICKS as f32;
/// Cold threshold below which tissue integrity slowly degrades.
pub const COLD_DAMAGE_THRESHOLD: f32 = 0.34;
/// Cold integrity damage per tick at warmth = 0.
pub const COLD_DAMAGE_MAX_RATE: f32 = 0.75 / DAY_TICKS as f32;
/// Gentle natural integrity healing when warm, fed, and resting.
pub const HEAL_RATE: f32 = 0.32 / DAY_TICKS as f32;
/// Maximum mass a single body of strength S can lift alone (ratio of S).
pub const LIFT_RATIO: f32 = 1.15;

// --- Derived physical environment ratios ---
/// Temperature above which organic matter ignites / radiates heat.
pub const IGNITION_TEMP: f32 = 0.85;
/// Temperature at which food gains thermal digestibility bonus.
pub const COOK_TEMP: f32 = 0.68;
/// Base decay rate per tick for moist warm organic matter.
pub const DECAY_BASE_RATE: f32 = 0.35 / YEAR_TICKS as f32;
/// Fuel burn rate per tick for burning matter.
pub const FIRE_FUEL_BURN_RATE: f32 = 0.55 / DAY_TICKS as f32;
/// Cooling rate of heated objects back toward tile ambient temperature.
pub const OBJECT_COOL_RATE: f32 = 1.6 / DAY_TICKS as f32;
/// Plant growth rate per tick under ideal moisture and warmth.
pub const PLANT_GROWTH_RATE: f32 = 1.35 / (DAY_TICKS as f32 * 3.0);
/// How full a plant must be before anything can be shaken from it.
pub const PLANT_FULL_ENOUGH: f32 = 0.45;
/// Less usable nutrition than this feeds nobody.
pub const TOO_LITTLE_TO_FEED: f32 = 0.04;
/// Seed germination progress threshold.
pub const GERMINATION_CHANCE_PER_TICK: f32 = 0.14 / DAY_TICKS as f32;
/// Path wear added per step and decayed per tick.
pub const PATH_WEAR_STEP: f32 = 0.12;
pub const PATH_WEAR_DECAY: f32 = 0.15 / DAY_TICKS as f32;
/// Surface mark weathering rate per tick before dividing by hardness*durability.
pub const MARK_WEATHER_RATE: f32 = 0.08 / YEAR_TICKS as f32;
/// Shelter contribution of a placed heavy durable object.
pub const SHELTER_MASS_REF: f32 = 0.65;
/// Minimum flexibility required in at least one part to bind two objects.
pub const BIND_MIN_FLEX: f32 = 0.45;
/// Plasticity rates (slow lifetime adaptation).
pub const STRENGTH_PLASTICITY_RATE: f32 = 0.0025;
pub const COLD_ACCLIMATION_RATE: f32 = 0.06 / YEAR_TICKS as f32;
/// Maximum active objects kept per world to maintain flat memory/speed.
pub const MAX_WORLD_OBJECTS: usize = 4800;
/// Maximum living plants per tile before crowding suppresses germination.
pub const MAX_PLANTS_PER_TILE: usize = 1;
/// Maximum items stacked on a tile before crowding slows plant shedding.
pub const MAX_SHED_PER_TILE: usize = 4;

// --- Layer 2 derived biological reproduction & infancy ratios ---
/// Early helpless infancy window eligible for mammalian nursing.
pub const INFANCY_TICKS: u32 = CHILDHOOD_TICKS / 2;
/// Minimum reproductive maturity age.
pub const REPRO_MIN_AGE: u32 = CHILDHOOD_TICKS;
/// Cooldown between births derived from YEAR_TICKS.
pub const REPRO_COOLDOWN_TICKS: u32 = YEAR_TICKS / 3;
/// Biological condition thresholds for reproduction.
pub const REPRO_MIN_ENERGY: f32 = 0.62;
pub const REPRO_MIN_WARMTH: f32 = 0.42;
pub const REPRO_MIN_INTEGRITY: f32 = 0.65;
/// Metabolic cost of bringing a newborn into the world.
pub const REPRO_ENERGY_COST_PRIMARY: f32 = 0.20;
pub const REPRO_ENERGY_COST_PARTNER: f32 = 0.05;
/// Mammalian nursing energy transfer per tick from adjacent biological parent.
pub const INFANT_NURSE_RATE: f32 = 0.008;
pub const INFANT_NURSE_PARENT_COST: f32 = 0.005;
/// Hard RAM safety ceiling on body slots in one world.
pub const MAX_LIVING_BODIES: usize = 256;
