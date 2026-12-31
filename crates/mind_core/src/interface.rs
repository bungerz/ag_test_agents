//! World-agnostic sensory-motor interface connecting any AutonomousMind to any world.

/// Observable physical properties of one nearby or carried object.
/// Contains zero hidden metadata or provenance identifiers.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatterView {
    /// Opaque world handle passed back when acting on this object.
    pub handle: usize,
    /// Relative position from observer in grid units.
    pub dx: i8,
    pub dy: i8,
    pub mass: f32,
    pub hardness: f32,
    pub sharpness: f32,
    pub flexibility: f32,
    pub moisture: f32,
    pub nutrition: f32,
    pub decay: f32,
    pub temperature: f32,
    pub viability: f32,
    pub durability: f32,
    pub is_living_plant: bool,
    pub is_fauna: bool,
    pub is_placed: bool,
    pub part_count: u8,
    pub mark_tokens: [u8; 4],
    pub mark_len: u8,
    pub mark_clarity: f32,
}

impl MatterView {
    #[inline]
    pub fn usable_nutrition(&self) -> f32 {
        if self.is_living_plant || self.is_fauna {
            return 0.0;
        }
        let fresh = (1.0 - self.decay).clamp(0.0, 1.0);
        let dig = (1.0 - self.hardness * 0.65).clamp(0.25, 1.0);
        self.nutrition * fresh * dig
    }

    #[inline]
    pub fn is_dry_fuel(&self) -> bool {
        !self.is_living_plant
            && !self.is_fauna
            && self.hardness >= 0.2
            && self.hardness <= 0.68
            && self.moisture <= 0.35
            && self.durability >= 0.15
    }

    #[inline]
    pub fn is_warm_source(&self) -> bool {
        self.temperature >= 0.65
    }

    #[inline]
    pub fn is_shelter_like(&self) -> bool {
        self.is_placed && self.mass >= 0.35 && self.hardness >= 0.5 && self.durability >= 0.4
    }

    #[inline]
    pub fn chebyshev_dist(&self) -> u8 {
        self.dx.unsigned_abs().max(self.dy.unsigned_abs())
    }
}

/// Observable physical posture and signals of another nearby body.
#[derive(Clone, Copy, Debug, Default)]
pub struct AgentView {
    pub handle: usize,
    pub dx: i8,
    pub dy: i8,
    pub action_tag: u8,
    pub signal_tokens: [u8; 4],
    pub signal_len: u8,
    pub carrying_any: bool,
    pub apparent_comfort: f32,
}

/// Raw internal feeling intensities fed to the mind (valuation only, never directives).
#[derive(Clone, Copy, Debug, Default)]
pub struct FeelingSignals {
    pub closeness: f32,
    pub fear: f32,
    pub curiosity: f32,
    pub anger: f32,
    pub pride: f32,
    pub care: f32,
    pub unfairness: f32,
    pub comfort: f32,
    pub homeostatic_delta: f32,
}

/// Reusable perception packet handed to a mind each tick.
#[derive(Clone, Debug, Default)]
pub struct Perception {
    pub tick: u64,
    pub x: usize,
    pub y: usize,
    pub world_width: usize,
    pub world_height: usize,
    pub energy: f32,
    pub warmth: f32,
    pub integrity: f32,
    pub stamina: f32,
    pub strength: f32,
    pub tile_temp: f32,
    pub tile_shelter: f32,
    pub season_phase: f32,
    pub day_phase: f32,
    pub feelings: FeelingSignals,
    pub carrying: Option<MatterView>,
    pub local_objects: Vec<MatterView>,
    pub nearby_agents: Vec<AgentView>,
}

/// Generic physical primitive action emitted by any mind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Idle,
    Move(i8, i8),
    PickUp(usize),
    Drop,
    PlaceCarried,
    Eat(Option<usize>),
    ApplyForceMatter(usize),
    ApplyForceAgent(usize),
    Bind(usize),
    Rest,
    EmitSignal([u8; 4], u8),
    MarkSurface(usize, [u8; 4], u8),
}

/// Diagnostic snapshot for honest external measurement.
#[derive(Clone, Copy, Debug, Default)]
pub struct MindTelemetry {
    pub idea_count: usize,
    pub chunk_count: usize,
    pub max_chunk_depth: u8,
    pub positive_chunks: usize,
    pub inventions: u64,
    pub forgotten_count: u64,
    pub backward_chains_used: u64,
    pub active_lineages: usize,
}

/// World-agnostic autonomous mind contract.
pub trait AutonomousMind: Send {
    fn decide(&mut self, perception: &Perception, rng_seed: u64) -> Action;
    fn observe_outcome(&mut self, next: &Perception);
    fn telemetry(&self) -> MindTelemetry;
    /// Read-only scientific inspection hook: whether the mind currently retains an active idea
    /// referencing the given motor schema index (never read by agents themselves).
    fn has_active_template_idx(&self, _template_idx: usize) -> bool {
        false
    }
}
