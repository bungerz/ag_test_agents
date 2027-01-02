//! Universal, domain-agnostic sensory-motor protocol for Macro-Human v2 minds.
//! Contains zero world-specific predicates, macro-actions, or social rules.

use crate::interface::FeelingSignals;

/// Fixed-width unnamed continuous feature vector for any entity in any world.
pub const ENTITY_FEAT_DIM: usize = 17;
/// Fixed-width unnamed continuous feature vector for the agent's local/carried context.
pub const SELF_FEAT_DIM: usize = 12;
/// Fixed-width unnamed cues: things that are there without being part of the body's own situation.
pub const CUE_DIM: usize = 8;
/// Fixed-width continuous signal channel.
pub const SIGNAL_DIM: usize = 4;

/// A perceived entity in any environment (inanimate object, resource node, or another agent).
#[derive(Clone, Copy, Debug, Default)]
pub struct PerceivedEntity {
    /// Opaque world handle for this tick.
    pub handle: usize,
    /// Persistent observable identity (0 for anonymous objects, >0 for distinguishable individuals).
    pub identity: u64,
    /// True if this entity exhibits self-propelled agency.
    pub is_agent: bool,
    /// Normalized distance proxy in [0.0, 1.0] (0.0 = contact/adjacent, 1.0 = edge of perception).
    pub dist_norm: f32,
    /// Relative direction hint in [-1.0, 1.0] when spatial, or [0.0, 0.0] in non-spatial worlds.
    pub dir: [f32; 2],
    /// Unnamed continuous observable features in [0.0, 1.0].
    pub features: [f32; ENTITY_FEAT_DIM],
    /// Last observable opaque verb performed by this entity (255 = none/unknown).
    pub last_verb: u8,
    /// Last observable opaque action parameter performed by this entity (0 = none/default).
    pub last_param: u8,
    /// What it visibly did that to, as `(is_agent, handle)`, if to anything.
    pub last_target: Option<(bool, usize)>,
    /// What it can be seen to be doing right now, if it has begun: verb, and what to.
    pub doing: Option<(u8, Option<(bool, usize)>)>,
    /// Last observable signal emitted by this entity (zeros if silent).
    pub last_signal: [f32; SIGNAL_DIM],
    /// Observable apparent vitality/comfort in [0.0, 1.0] (0.0 for inanimate).
    pub apparent_state: f32,
}

/// One physically valid primitive action option offered by the environment this tick.
/// Zero human-authored macro names — just opaque verb ID, optional target slot, and parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ActionOption {
    pub verb: u8,
    pub target_slot: Option<u16>,
    pub param: u8,
}

/// Complete domain-agnostic perception packet passed to any `UniversalMind`.
#[derive(Clone, Debug, Default)]
pub struct UniversalObservation {
    pub tick: u64,
    /// Normalized biological age in [0.0, 1.0] driving lifespan plasticity.
    pub age_ratio: f32,
    /// Universal biological homeostasis channels: [energy, warmth, integrity, stamina].
    pub homeostasis: [f32; 4],
    /// Raw internal feeling intensities (valuation/neuromodulation only, never directives).
    pub feelings: FeelingSignals,
    /// Unnamed continuous internal/carried/ambient context features in [0.0, 1.0].
    pub self_features: [f32; SELF_FEAT_DIM],
    /// Unnamed cues in [0.0, 1.0], such as sounds heard and marks at this place.
    /// What they mean, if anything, is never told.
    pub cues: [f32; CUE_DIM],
    /// Identity of adjacent body that physically harmed this body this tick (0 = none).
    pub last_contact_harm_id: u64,
    /// Identity of adjacent body that physically transferred/assisted this body this tick (0 = none).
    pub last_contact_help_id: u64,
    /// Nearby perceived entities.
    pub entities: Vec<PerceivedEntity>,
    /// Currently valid primitive action options.
    pub options: Vec<ActionOption>,
}

impl UniversalObservation {
    /// What an option is done to, as `(is_agent, handle)`, if to anything.
    pub fn target_of(&self, option: ActionOption) -> Option<(bool, usize)> {
        let target = self.entities.get(option.target_slot? as usize)?;
        Some((target.is_agent, target.handle))
    }
}

/// Read-only scientific telemetry snapshot for `UniversalMind`.
#[derive(Clone, Copy, Debug, Default)]
pub struct UniversalMindTelemetry {
    pub concepts_active: usize,
    pub self_protos_active: usize,
    pub models_active: usize,
    pub habits_active: usize,
    pub faces_known: usize,
    pub habit_fires: u64,
    pub deliberate_fires: u64,
    /// Choices made only to carry on with a skill of several steps.
    pub routine_fires: u64,
    /// Skills of several steps ready to be used.
    pub routines_active: usize,
    /// Deeds that looked good in others and that one has never done oneself.
    pub social_priors_seeded: u64,
    pub surprise_ema: f32,
    pub top_salient_dims: [usize; 3],
    pub forgotten_total: u64,
}

/// What is remembered of one deed. Only to look at from outside.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Remembered {
    pub verb: u8,
    /// How many memories of it were lived, seen in others, and told.
    pub from: [usize; 3],
    /// How good it has looked on average.
    pub worth: f32,
}

/// World-agnostic v2 autonomous mind contract.
pub trait UniversalMind: Send {
    /// Provisional choice before everyone sees what others have begun, without mutating memory.
    fn intend(&self, _obs: &UniversalObservation, _rng_seed: u64) -> Option<usize> {
        None
    }
    /// Selects an index into `obs.options` (0 if `obs.options` is empty).
    fn decide(&mut self, obs: &UniversalObservation, rng_seed: u64) -> usize;
    /// Updates internal world model, salience, faces, and habits from the next tick's reality.
    fn observe_outcome(&mut self, next: &UniversalObservation);
    /// Something out of this mind to show to another, in numbers only minds of its own sort can read.
    fn show(&self, _rng_seed: u64) -> Option<Vec<f32>> {
        None
    }
    /// Is shown something by someone.
    fn is_shown(&mut self, _by: u64, _what: &[f32]) {}
    /// How good each option of the last choice seemed, and how well known. Only to look at from outside.
    fn weighed(&self) -> &[(f32, f32)] {
        &[]
    }

    /// What is remembered of each deed. Only to look at from outside.
    fn remembered(&self) -> Vec<Remembered> {
        Vec::new()
    }

    /// The same mind once more, to see how a life would have gone on with other luck.
    fn copy(&self) -> Option<Box<dyn UniversalMind>> {
        None
    }
    /// Read-only diagnostic telemetry.
    fn telemetry(&self) -> UniversalMindTelemetry;
    /// Read-only learned entity feature salience weights (for scientific inspection).
    fn salience_weights(&self) -> &[f32; ENTITY_FEAT_DIM];
    /// Read-only stored valence for a distinguishable entity identity (never used as hidden leak).
    fn audit_face_valence(&self, _identity: u64) -> Option<f32> {
        None
    }
    /// Read-only dump of all active `(identity, valence)` face memories for replay export.
    fn audit_faces(&self, out: &mut Vec<(u64, f32)>) {
        out.clear();
    }
}

#[inline]
pub fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

/// Uniform random baseline implementing `UniversalMind`.
#[derive(Clone, Debug)]
pub struct UniversalRandomMind {
    uniform_salience: [f32; ENTITY_FEAT_DIM],
}

impl Default for UniversalRandomMind {
    fn default() -> Self {
        Self::new()
    }
}

impl UniversalRandomMind {
    pub fn new() -> Self {
        Self {
            uniform_salience: [1.0; ENTITY_FEAT_DIM],
        }
    }
}

impl UniversalMind for UniversalRandomMind {
    fn decide(&mut self, obs: &UniversalObservation, rng_seed: u64) -> usize {
        if obs.options.is_empty() {
            return 0;
        }
        (mix64(rng_seed) as usize) % obs.options.len()
    }

    fn observe_outcome(&mut self, _next: &UniversalObservation) {}

    fn telemetry(&self) -> UniversalMindTelemetry {
        UniversalMindTelemetry::default()
    }

    fn salience_weights(&self) -> &[f32; ENTITY_FEAT_DIM] {
        &self.uniform_salience
    }
}
