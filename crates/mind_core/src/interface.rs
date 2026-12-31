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
    /// How full a living plant is: near 0 when stripped or just sprouted, 1 when laden.
    pub growth: f32,
    pub is_living_plant: bool,
    pub is_fauna: bool,
    pub is_placed: bool,
    pub part_count: u8,
    /// Visible material composition summary [avg_hardness, max_sharpness, avg_flex, avg_durability].
    pub part_summary: [f32; 4],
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
    pub fn is_full_plant(&self) -> bool {
        self.is_living_plant && self.growth >= 0.5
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
    /// Persistent visible identity signature (allows tracking one person across adjacent ticks).
    pub entity_id: u64,
    pub dx: i8,
    pub dy: i8,
    pub action_tag: u8,
    /// Observable motor schema executed this tick (255 = none).
    pub visible_schema: u8,
    /// Observable physical effect bits produced this tick.
    pub visible_effects: u32,
    pub signal_tokens: [u8; 4],
    pub signal_len: u8,
    pub carrying_any: bool,
    pub carrying_sharp: bool,
    pub carrying_food: bool,
    pub is_young: bool,
    pub apparent_comfort: f32,
}

impl AgentView {
    #[inline]
    pub fn chebyshev_dist(&self) -> u8 {
        self.dx.unsigned_abs().max(self.dy.unsigned_abs())
    }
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

/// Raw acoustic token heard from another body within hearing range (wider than vision).
#[derive(Clone, Copy, Debug, Default)]
pub struct HeardSignal {
    pub sender_id: u64,
    pub dx: i8,
    pub dy: i8,
    pub token: u8,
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
    /// Normalized biological age in [0.0, 1.0].
    pub age_ratio: f32,
    pub tile_temp: f32,
    pub tile_shelter: f32,
    pub season_phase: f32,
    pub day_phase: f32,
    pub feelings: FeelingSignals,
    /// Entity ID of the adjacent body that struck this body this tick (0 = none).
    pub last_harmed_by: u64,
    pub carrying: Option<MatterView>,
    pub local_objects: Vec<MatterView>,
    pub nearby_agents: Vec<AgentView>,
    pub heard_signals: Vec<HeardSignal>,
}

/// Strictly invisible provenance metadata passed only for scientific cultural-ratchet tracking.
/// Never read by any mind's decision, valuation, or selection logic.
#[derive(Clone, Copy, Debug, Default)]
pub struct AuditProvenance {
    pub entity_id: u64,
    pub schema: u8,
    pub origin_body_id: u64,
    pub origin_gen: u32,
    pub cultural_hops: u32,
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
    pub copied_ideas_total: u64,
    pub reverse_eng_ideas_total: u64,
    pub ancestor_ideas_active: usize,
    pub ancestor_chunks_active: usize,
    pub max_cultural_hops: u32,
    pub oldest_active_origin_gen: u32,
    pub known_faces: usize,
    pub positive_faces: usize,
    pub negative_faces: usize,
    pub signals_emitted: u64,
    pub marks_made: u64,
    /// Ideas that carry a condition this mind learned from its own outcomes.
    pub learned_contexts: usize,
}

/// World-agnostic autonomous mind contract.
pub trait AutonomousMind: Send {
    fn decide(&mut self, perception: &Perception, rng_seed: u64) -> Action;
    fn observe_outcome(&mut self, next: &Perception);
    fn telemetry(&self) -> MindTelemetry;
    /// Optional social observation hook (separated from Perception so AuditProvenance
    /// never leaks into decision logic).
    fn observe_social(
        &mut self,
        _perception: &Perception,
        _rng_seed: u64,
        _audit_origins: &[AuditProvenance],
    ) {
    }
    /// Read-only scientific inspection hook: whether the mind currently retains an active idea
    /// referencing the given motor schema index (never read by agents themselves).
    fn has_active_template_idx(&self, _template_idx: usize) -> bool {
        false
    }
    /// Read-only last executed motor schema index (255 = none) for publishing visible posture.
    fn last_executed_template_u8(&self) -> u8 {
        255
    }
    /// Read-only invisible provenance lookup for a given schema (for external ratchet audit).
    fn audit_origin_for_schema(&self, _schema: u8) -> Option<(u64, u32, u32)> {
        None
    }
    /// Read-only scientific audit of active culturally-transmitted ideas (`cultural_hops > 0`).
    /// Returns `(label, is_chunk, origin_gen, cultural_hops, reality_score, uses)`.
    /// Never called by agents themselves.
    fn audit_cultural_ideas(&self) -> Vec<(String, bool, u32, u32, f32, u32)> {
        Vec::new()
    }
    /// Read-only scientific audit: whether any active idea (`freshness > 0.15`) references
    /// `template_idx` (includes setup/craft actions whose single-tick delta is exertion cost).
    fn has_retained_template_idx(&self, _template_idx: usize) -> bool {
        false
    }
    /// Read-only scientific audit: this mind's stored valence for `entity_id` (never called by agents).
    fn audit_face_valence(&self, _entity_id: u64) -> Option<f32> {
        None
    }
}
