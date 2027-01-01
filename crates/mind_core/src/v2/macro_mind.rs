//! MacroHumanMind: domain-agnostic two-speed autonomous mind.
//!
//! - DNA = universal human operating system (homeostasis valuation, 8 raw feelings,
//!   and lifespan plasticity curve: high plasticity in youth, sticky inertia in adulthood).
//! - System 2 (Deliberative): learned feature salience + self-growing continuous prototypes +
//!   entity-relational causal forward model + 1-2 step mental rollout + individual face models.
//! - System 1 ("Second Nature"): age-plastic crystallized habits that execute automatically
//!   when prediction error (surprise) is low, and yield to System 2 when expectations break.
//!
//! Zero domain predicates, zero macro-action names, zero social rules.

use crate::v2::concepts::{dist_band, ConceptSpace, FeatureSalience};
use crate::v2::protocol::{
    mix64, ActionOption, PerceivedEntity, UniversalMind, UniversalMindTelemetry,
    UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
};

pub const MAX_MODELS: usize = 192;
pub const MAX_HABITS: usize = 96;
pub const MAX_ROUTINES: usize = 32;
pub const MAX_CUE_ASSOC: usize = 64;
pub const MAX_FACES: usize = 16;
const MAX_ROUTINE_STEPS: usize = 4;
const MAX_EPISODES: usize = 24;
const TRACE_LEN: usize = 10;
const MODEL_HASH_CAP: usize = 512;
const MODEL_HASH_MASK: usize = MODEL_HASH_CAP - 1;
const VAL_CACHE_CAP: usize = 128;
const VAL_CACHE_MASK: usize = VAL_CACHE_CAP - 1;
const SELF_VAL_CACHE_CAP: usize = 64;
const SELF_VAL_CACHE_MASK: usize = SELF_VAL_CACHE_CAP - 1;
const SCENE_TRACK_CAP: usize = 8;

/// Feature toggles for matched-seed scientific ablations.
#[derive(Clone, Copy, Debug)]
pub struct MacroMindConfig {
    pub enable_habits: bool,
    pub enable_routines: bool,
    pub enable_cue_stream: bool,
    pub enable_social_obs: bool,
    pub enable_face_models: bool,
    pub enable_salience: bool,
    pub enable_spawn_causality: bool,
    pub enable_search_momentum: bool,
}

impl Default for MacroMindConfig {
    fn default() -> Self {
        Self {
            enable_habits: true,
            enable_routines: true,
            enable_cue_stream: true,
            enable_social_obs: true,
            enable_face_models: true,
            enable_salience: true,
            enable_spawn_causality: true,
            enable_search_momentum: true,
        }
    }
}

/// Biological lifespan plasticity curve: high in youth (~1.0), sticky in adulthood (~0.18..0.34).
#[inline]
pub fn lifespan_plasticity(age_ratio: f32) -> f32 {
    let a = age_ratio.clamp(0.0, 1.0);
    0.18 + 0.82 * (-4.0 * a).exp()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct ModelKey {
    self_proto: u16,
    target_concept: u16,
    verb: u8,
    param_bucket: u8,
}

#[derive(Clone, Copy, Debug, Default)]
struct CausalEntry {
    key: ModelKey,
    pred_homeo_delta: [f32; 4],
    pred_social_delta: f32,
    /// Discounted multi-step credit from eligibility trace (kept separate so 1-step prediction stays unbiased).
    delayed_bonus: f32,
    pred_next_self_proto: u16,
    /// Positive when this action moved closer to the target entity, negative when farther.
    pred_closer: f32,
    /// Contact/near entity concept newly spawned or transformed by this action (0 = none).
    pred_spawned_concept: u16,
    /// Confidence EMA in [0.0, 1.0] that this action reliably yields `pred_spawned_concept`.
    spawn_conf: f32,
    uncertainty: f32,
    uses: u32,
    freshness: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct HabitEntry {
    self_proto: u16,
    target_concept: u16,
    verb: u8,
    param_bucket: u8,
    strength: f32,
    rigidity: f32,
    freshness: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct RoutineStep {
    target_concept: u16,
    verb: u8,
    param_bucket: u8,
}

#[derive(Clone, Copy, Debug, Default)]
struct RoutineChunk {
    trigger_self_proto: u16,
    steps: [RoutineStep; MAX_ROUTINE_STEPS],
    len: u8,
    mean_payoff: f32,
    strength: f32,
    rigidity: f32,
    uses: u32,
    freshness: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct CueActionStat {
    cue_idx: u8,
    verb: u8,
    param_bucket: u8,
    target_concept: u16,
    on_mean: f32,
    on_abs_dev: f32,
    on_uses: u16,
    off_mean: f32,
    off_uses: u16,
    freshness: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct FaceModel {
    identity: u64,
    valence: f32,
    expected_harm_prob: f32,
    expected_help_prob: f32,
    /// EMA of visible vitality gains when watching this individual act.
    observed_competence: f32,
    /// EMA of whether this individual's vocalizations preceded positive vs painful outcomes.
    signal_reliability: f32,
    signal_obs: u16,
    encounters: u16,
    last_seen_tick: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct PeerObsSlot {
    id: u64,
    state: f32,
    tick: u64,
    prev_step: RoutineStep,
    prev_step_valid: bool,
    prev_self_proto: u16,
}

#[derive(Clone, Copy, Debug, Default)]
struct TraceStep {
    key: ModelKey,
    realized_val: f32,
    active_cue_mask: u8,
    valid: bool,
}

#[derive(Clone, Copy, Debug)]
struct Episode {
    valid: bool,
    is_agent: bool,
    dist_band: u8,
    verb: u8,
    feat: [f32; ENTITY_FEAT_DIM],
    delta: [f32; 4],
}

impl Default for Episode {
    fn default() -> Self {
        Self {
            valid: false,
            is_agent: false,
            dist_band: 0,
            verb: 0,
            feat: [0.0; ENTITY_FEAT_DIM],
            delta: [0.0; 4],
        }
    }
}

/// Blank-at-birth domain-agnostic Macro-Human v2 Mind.
#[derive(Clone, Debug)]
pub struct MacroHumanMind {
    pub config: MacroMindConfig,
    pub salience: FeatureSalience,
    pub concepts: ConceptSpace,
    models: Vec<CausalEntry>,
    model_exact_idx: [u16; MODEL_HASH_CAP],
    model_fallback_idx: [u16; MODEL_HASH_CAP],
    concept_val_cache: [(u32, u16, f32, f32); VAL_CACHE_CAP],
    self_val_cache: [(u32, u16, f32); SELF_VAL_CACHE_CAP],
    val_cache_gen: u32,
    habits: Vec<HabitEntry>,
    strong_habit_verb_mask: u32,
    routines: Vec<RoutineChunk>,
    has_ready_routine: bool,
    active_routine_idx: Option<usize>,
    active_routine_step: u8,
    active_routine_start_homeo: [f32; 4],
    running_routine_this_tick: Option<usize>,
    routine_completing_this_tick: bool,
    cue_stats: Vec<CueActionStat>,
    cue_verb_mask: u32,
    open_cue_verb_mask: u32,
    cue_echo: [f32; CUE_DIM],
    prev_active_cues: [f32; CUE_DIM],
    prev_any_active_cue: bool,
    cue_gate: [f32; CUE_DIM],
    /// Direct-indexed O(1) self-loop counts `[verb & 15][param_bucket & 15]` for targetless actions.
    self_loop_counts: [[u8; 16]; 16],
    faces: [FaceModel; MAX_FACES],
    /// Recent visible vocalizing individuals `(identity, tick)` for per-speaker signal reliability.
    recent_speakers: [(u64, u64); 4],
    recent_speaker_pos: usize,
    /// Recent visible peer snapshots (state + last visible step) for delta-grounded 1-2 step observation.
    peer_obs: [PeerObsSlot; 8],
    peer_obs_pos: usize,
    episodes: [Episode; MAX_EPISODES],
    episode_pos: usize,
    episode_verb_mask: u32,
    has_episodes: bool,
    trace: [TraceStep; TRACE_LEN],
    trace_pos: usize,
    // Previous tick snapshot for honest causal learning
    has_prev: bool,
    prev_homeo: [f32; 4],
    prev_closeness: f32,
    prev_self_feat: [f32; SELF_FEAT_DIM],
    prev_self_proto: u16,
    prev_age_ratio: f32,
    prev_key: ModelKey,
    prev_target_feat: Option<[f32; ENTITY_FEAT_DIM]>,
    prev_target_is_agent: bool,
    prev_target_band: u8,
    prev_target_handle: Option<usize>,
    prev_target_identity: u64,
    prev_target_dist: f32,
    /// Pre-action nearby inanimate entity handles (`dist_band <= 1`) for object-transformation detection.
    prev_near_handles: [usize; 12],
    prev_near_len: u8,
    /// Pre-action inanimate scene snapshot `(handle, packed_rel)` for optic-flow shift detection.
    prev_scene: [(usize, u32); SCENE_TRACK_CAP],
    prev_scene_len: u8,
    /// Active targetless scene-shifting action `(verb, param_bucket)` and remaining persistence ticks.
    search_action: (u8, u8),
    search_ttl: u8,
    // Cognitive state & telemetry
    surprise_ema: f32,
    habit_fires: u64,
    routine_fires: u64,
    deliberate_fires: u64,
    social_priors_seeded: u64,
    social_routines_seeded: u64,
    forgotten_models_habits: u64,
    ticks_since_decay: u32,
    /// Scratch buffers reused across ticks (zero steady-state allocs).
    entity_concepts_buf: Vec<u16>,
    entity_twin_buf: Vec<u16>,
    remap_buf: Vec<(u16, u16)>,
}

impl Default for MacroHumanMind {
    fn default() -> Self {
        Self::new()
    }
}

impl MacroHumanMind {
    pub fn new() -> Self {
        Self::new_with_config(MacroMindConfig::default())
    }

    pub fn new_with_config(config: MacroMindConfig) -> Self {
        Self {
            config,
            salience: FeatureSalience::new(),
            concepts: ConceptSpace::new(),
            models: Vec::with_capacity(MAX_MODELS),
            model_exact_idx: [u16::MAX; MODEL_HASH_CAP],
            model_fallback_idx: [u16::MAX; MODEL_HASH_CAP],
            concept_val_cache: [(0, 0, 0.0, 0.0); VAL_CACHE_CAP],
            self_val_cache: [(0, 0, 0.0); SELF_VAL_CACHE_CAP],
            val_cache_gen: 0,
            habits: Vec::with_capacity(MAX_HABITS),
            strong_habit_verb_mask: 0,
            routines: Vec::with_capacity(MAX_ROUTINES),
            has_ready_routine: false,
            active_routine_idx: None,
            active_routine_step: 0,
            active_routine_start_homeo: [0.0; 4],
            running_routine_this_tick: None,
            routine_completing_this_tick: false,
            cue_stats: Vec::with_capacity(MAX_CUE_ASSOC),
            cue_verb_mask: 0,
            open_cue_verb_mask: 0,
            cue_echo: [0.0; CUE_DIM],
            prev_active_cues: [0.0; CUE_DIM],
            prev_any_active_cue: false,
            cue_gate: [0.0; CUE_DIM],
            self_loop_counts: [[0; 16]; 16],
            faces: [FaceModel::default(); MAX_FACES],
            recent_speakers: [(0, 0); 4],
            recent_speaker_pos: 0,
            peer_obs: [PeerObsSlot::default(); 8],
            peer_obs_pos: 0,
            episodes: [Episode::default(); MAX_EPISODES],
            episode_pos: 0,
            episode_verb_mask: 0,
            has_episodes: false,
            trace: [TraceStep::default(); TRACE_LEN],
            trace_pos: 0,
            has_prev: false,
            prev_homeo: [0.0; 4],
            prev_closeness: 0.0,
            prev_self_feat: [0.0; SELF_FEAT_DIM],
            prev_self_proto: 0,
            prev_age_ratio: 0.0,
            prev_key: ModelKey::default(),
            prev_target_feat: None,
            prev_target_is_agent: false,
            prev_target_band: 0,
            prev_target_handle: None,
            prev_target_identity: 0,
            prev_target_dist: 1.0,
            prev_near_handles: [0; 12],
            prev_near_len: 0,
            prev_scene: [(0, 0); SCENE_TRACK_CAP],
            prev_scene_len: 0,
            search_action: (0, 0),
            search_ttl: 0,
            surprise_ema: 0.12,
            habit_fires: 0,
            routine_fires: 0,
            deliberate_fires: 0,
            social_priors_seeded: 0,
            social_routines_seeded: 0,
            forgotten_models_habits: 0,
            ticks_since_decay: 0,
            entity_concepts_buf: Vec::with_capacity(32),
            entity_twin_buf: Vec::with_capacity(32),
            remap_buf: Vec::with_capacity(8),
        }
    }

    #[inline]
    fn need_weights(obs: &UniversalObservation) -> [f32; 5] {
        let e = obs.homeostasis[0];
        let w = obs.homeostasis[1];
        let i = obs.homeostasis[2];
        let s = obs.homeostasis[3];
        let de = (1.0 - e).max(0.0);
        let dw = (1.0 - w).max(0.0);
        let di = (1.0 - i).max(0.0);
        let ds = (1.0 - s).max(0.0);
        let we = de.powf(1.3) * 2.4 + 0.25;
        let ww = dw.powf(1.3) * 2.1 + 0.15;
        let wi = di.powf(1.4) * 2.6 + 0.25;
        let ws = (ds * ds.sqrt()) * 0.7;
        let bodily_ok = ((e - 0.50) * 2.2).clamp(0.0, 1.0)
            * ((w - 0.45) * 2.2).clamp(0.0, 1.0)
            * ((i - 0.65) * 3.0).clamp(0.0, 1.0);
        let w_soc = (1.0 - obs.feelings.closeness).max(0.0) * 0.12 * bodily_ok;
        [we, ww, wi, ws, w_soc]
    }

    #[inline]
    fn value_of_delta(delta: [f32; 4], social_d: f32, needs: [f32; 5]) -> f32 {
        delta[0] * needs[0]
            + delta[1] * needs[1]
            + delta[2] * needs[2]
            + delta[3] * needs[3]
            + social_d * needs[4]
    }

    #[inline]
    fn neutral_net_delta(delta: [f32; 4], social_d: f32) -> f32 {
        delta[0] * 2.2 + delta[1] * 1.6 + delta[2] * 2.5 + delta[3] * 0.35 + social_d * 0.10
    }

    #[inline]
    fn face_model(&self, identity: u64) -> Option<&FaceModel> {
        if !self.config.enable_face_models || identity == 0 {
            return None;
        }
        self.faces.iter().find(|f| f.identity == identity)
    }

    fn face_slot_mut(&mut self, identity: u64, tick: u64) -> &mut FaceModel {
        if let Some(pos) = self.faces.iter().position(|f| f.identity == identity) {
            return &mut self.faces[pos];
        }
        let mut slot = 0usize;
        let mut oldest = u64::MAX;
        for (i, f) in self.faces.iter().enumerate() {
            if f.identity == 0 {
                slot = i;
                break;
            }
            if f.last_seen_tick < oldest {
                oldest = f.last_seen_tick;
                slot = i;
            }
        }
        self.faces[slot] = FaceModel {
            identity,
            last_seen_tick: tick,
            ..FaceModel::default()
        };
        &mut self.faces[slot]
    }

    fn record_face_contact(&mut self, identity: u64, tick: u64, delta_v: f32, is_harm: bool, is_help: bool) -> f32 {
        if !self.config.enable_face_models || identity == 0 {
            return 0.0;
        }
        let mut expectation_violation = 0.0f32;
        if let Some(f) = self.faces.iter_mut().find(|f| f.identity == identity) {
            // Expectation violation: harmed by someone with positive valence / expected help,
            // or helped by someone expected to harm.
            if is_harm && (f.valence > 0.05 || f.expected_help_prob > 0.25) {
                expectation_violation = (f.valence.max(0.0) + f.expected_help_prob).min(1.0);
            }
            let alpha = if is_harm || is_help { 0.45 } else { 0.16 };
            f.valence = (f.valence * (1.0 - alpha) + delta_v * alpha).clamp(-1.0, 1.0);
            if is_harm {
                f.expected_harm_prob = (f.expected_harm_prob * 0.65 + 0.35).clamp(0.0, 1.0);
            } else {
                f.expected_harm_prob *= 0.96;
            }
            if is_help {
                f.expected_help_prob = (f.expected_help_prob * 0.65 + 0.35).clamp(0.0, 1.0);
            } else {
                f.expected_help_prob *= 0.97;
            }
            f.encounters = f.encounters.saturating_add(1);
            f.last_seen_tick = tick;
            return expectation_violation;
        }

        let f = self.face_slot_mut(identity, tick);
        f.valence = (delta_v * 0.5).clamp(-1.0, 1.0);
        f.expected_harm_prob = if is_harm { 0.45 } else { 0.0 };
        f.expected_help_prob = if is_help { 0.45 } else { 0.0 };
        f.encounters = 1;
        f.last_seen_tick = tick;
        0.0
    }

    fn record_face_competence(&mut self, identity: u64, tick: u64, peer_delta: f32) {
        if !self.config.enable_face_models || identity == 0 || peer_delta.abs() < 0.02 {
            return;
        }
        let target = (peer_delta * 2.5).clamp(-1.0, 1.0);
        let f = self.face_slot_mut(identity, tick);
        let alpha = if f.encounters == 0 { 0.40 } else { 0.28 };
        f.observed_competence =
            (f.observed_competence * (1.0 - alpha) + target * alpha).clamp(-1.0, 1.0);
        f.encounters = f.encounters.saturating_add(1);
        f.last_seen_tick = tick;
    }

    fn record_face_signal_outcome(&mut self, identity: u64, tick: u64, outcome_val: f32) {
        if !self.config.enable_face_models || identity == 0 || outcome_val.abs() < 0.06 {
            return;
        }
        let target = outcome_val.clamp(-1.0, 1.0);
        let f = self.face_slot_mut(identity, tick);
        f.signal_obs = f.signal_obs.saturating_add(1);
        let alpha = (1.0 / (f.signal_obs as f32 + 1.0)).clamp(0.18, 0.42);
        f.signal_reliability =
            (f.signal_reliability * (1.0 - alpha) + target * alpha).clamp(-1.0, 1.0);
        f.last_seen_tick = tick;
    }

    #[inline]
    fn record_recent_speaker(&mut self, identity: u64, tick: u64) {
        if !self.config.enable_face_models || identity == 0 {
            return;
        }
        for slot in &mut self.recent_speakers {
            if slot.0 == identity {
                slot.1 = tick;
                return;
            }
        }
        self.recent_speakers[self.recent_speaker_pos] = (identity, tick);
        self.recent_speaker_pos = (self.recent_speaker_pos + 1) & 3;
    }

    #[inline]
    fn hash_exact(key: ModelKey) -> usize {
        let mut h = (key.self_proto as u64).wrapping_mul(0x9e3779b97f4a7c15);
        h ^= (key.target_concept as u64).wrapping_mul(0xbf58476d1ce4e5b9);
        h ^= (key.verb as u64).wrapping_mul(0x94d049bb133111eb);
        h ^= (key.param_bucket as u64).wrapping_mul(0x517cc1b727220a95);
        h ^= h >> 17;
        (h as usize) & MODEL_HASH_MASK
    }

    #[inline]
    fn hash_fallback(tc: u16, verb: u8, pb: u8) -> usize {
        let mut h = (tc as u64).wrapping_mul(0xbf58476d1ce4e5b9);
        h ^= (verb as u64).wrapping_mul(0x94d049bb133111eb);
        h ^= (pb as u64).wrapping_mul(0x517cc1b727220a95);
        h ^= h >> 17;
        (h as usize) & MODEL_HASH_MASK
    }

    fn rebuild_model_indices(&mut self) {
        self.model_exact_idx.fill(u16::MAX);
        self.model_fallback_idx.fill(u16::MAX);
        let len = self.models.len();
        for idx in 0..len {
            self.index_insert_model(idx);
        }
    }

    #[inline]
    fn index_insert_model(&mut self, idx: usize) {
        let m = self.models[idx];
        let mut slot = Self::hash_exact(m.key);
        for _ in 0..MODEL_HASH_CAP {
            let cur = self.model_exact_idx[slot];
            if cur == u16::MAX {
                self.model_exact_idx[slot] = idx as u16;
                break;
            }
            if self.models[cur as usize].key == m.key {
                self.model_exact_idx[slot] = idx as u16;
                break;
            }
            slot = (slot + 1) & MODEL_HASH_MASK;
        }
        if m.key.target_concept != 0 {
            self.refresh_fallback_entry(idx);
        }
    }

    #[inline]
    fn refresh_fallback_entry(&mut self, idx: usize) {
        let m = self.models[idx];
        if m.key.target_concept == 0 {
            return;
        }
        let mut slot = Self::hash_fallback(m.key.target_concept, m.key.verb, m.key.param_bucket);
        for _ in 0..MODEL_HASH_CAP {
            let cur = self.model_fallback_idx[slot];
            if cur == u16::MAX {
                self.model_fallback_idx[slot] = idx as u16;
                break;
            }
            let cm = self.models[cur as usize];
            if cm.key.target_concept == m.key.target_concept
                && cm.key.verb == m.key.verb
                && cm.key.param_bucket == m.key.param_bucket
            {
                if m.uses > cm.uses || (m.uses == cm.uses && m.freshness > cm.freshness) {
                    self.model_fallback_idx[slot] = idx as u16;
                }
                break;
            }
            slot = (slot + 1) & MODEL_HASH_MASK;
        }
    }

    #[inline]
    fn find_model_exact_idx(&self, key: ModelKey) -> Option<usize> {
        let mut slot = Self::hash_exact(key);
        for _ in 0..MODEL_HASH_CAP {
            let cur = self.model_exact_idx[slot];
            if cur == u16::MAX {
                return None;
            }
            let ci = cur as usize;
            if self.models[ci].key == key {
                return Some(ci);
            }
            slot = (slot + 1) & MODEL_HASH_MASK;
        }
        None
    }

    /// Finds the best matching causal model in O(1): exact `(self_proto, target_concept, verb, param)`
    /// first, falling back to `(any self_proto, target_concept, verb, param)` when `target_concept != 0`.
    #[inline]
    fn lookup_model(&self, key: ModelKey) -> Option<(&CausalEntry, bool)> {
        if let Some(ci) = self.find_model_exact_idx(key) {
            return Some((&self.models[ci], true));
        }
        if key.target_concept != 0 {
            let mut slot = Self::hash_fallback(key.target_concept, key.verb, key.param_bucket);
            for _ in 0..MODEL_HASH_CAP {
                let cur = self.model_fallback_idx[slot];
                if cur == u16::MAX {
                    return None;
                }
                let m = &self.models[cur as usize];
                if m.key.target_concept == key.target_concept
                    && m.key.verb == key.verb
                    && m.key.param_bucket == key.param_bucket
                {
                    return Some((m, false));
                }
                slot = (slot + 1) & MODEL_HASH_MASK;
            }
        }
        None
    }

    #[inline]
    fn cache_concept_val(&mut self, gen: u32, tc: u16, v: f32) {
        if tc == 0 {
            return;
        }
        let mut slot = (tc as usize).wrapping_mul(31) & VAL_CACHE_MASK;
        for _ in 0..VAL_CACHE_CAP {
            let entry = &mut self.concept_val_cache[slot];
            if entry.0 != gen {
                *entry = (gen, tc, v.max(0.0), v.min(0.0));
                return;
            }
            if entry.1 == tc {
                if v > entry.2 {
                    entry.2 = v;
                }
                if v < entry.3 {
                    entry.3 = v;
                }
                return;
            }
            slot = (slot + 1) & VAL_CACHE_MASK;
        }
    }

    #[inline]
    fn cache_self_val(&mut self, gen: u32, sp: u16, v: f32) {
        if sp == 0 || v <= 0.0 {
            return;
        }
        let mut slot = (sp as usize).wrapping_mul(17) & SELF_VAL_CACHE_MASK;
        for _ in 0..SELF_VAL_CACHE_CAP {
            let entry = &mut self.self_val_cache[slot];
            if entry.0 != gen {
                *entry = (gen, sp, v);
                return;
            }
            if entry.1 == sp {
                if v > entry.2 {
                    entry.2 = v;
                }
                return;
            }
            slot = (slot + 1) & SELF_VAL_CACHE_MASK;
        }
    }

    /// Populates rollout value caches with 1-step values, object-transformation propagation
    /// (`pred_spawned_concept`), and cycle-free multi-hop `self_proto` value relaxation.
    fn populate_rollout_caches(&mut self, cur_self_proto: u16, needs: [f32; 5]) {
        self.val_cache_gen = self.val_cache_gen.wrapping_add(1);
        if self.val_cache_gen == 0 {
            self.concept_val_cache.fill((0, 0, 0.0, 0.0));
            self.self_val_cache.fill((0, 0, 0.0));
            self.val_cache_gen = 1;
        }
        let gen = self.val_cache_gen;
        let n_models = self.models.len();

        // Pass 1: 1-step immediate + delayed credit values; collect only sparse spawn/transition indices.
        let mut spawn_idxs = [0u16; 64];
        let mut n_spawn = 0usize;
        let mut trans_idxs = [0u16; 64];
        let mut n_trans = 0usize;
        for idx in 0..n_models {
            let m = self.models[idx];
            let v = Self::value_of_delta(m.pred_homeo_delta, m.pred_social_delta, needs)
                + m.delayed_bonus * 0.55;
            if m.key.target_concept != 0 {
                self.cache_concept_val(gen, m.key.target_concept, v);
            }
            if m.key.self_proto != 0 && v > 0.0 {
                self.cache_self_val(gen, m.key.self_proto, v);
            }
            if self.config.enable_spawn_causality
                && m.pred_spawned_concept != 0
                && m.spawn_conf >= 0.30
                && n_spawn < spawn_idxs.len()
            {
                spawn_idxs[n_spawn] = idx as u16;
                n_spawn += 1;
            }
            // Only collect non-cyclic transitions that do not loop back into `cur_self_proto`.
            if m.pred_next_self_proto != 0
                && m.pred_next_self_proto != m.key.self_proto
                && m.pred_next_self_proto != cur_self_proto
                && m.key.self_proto != cur_self_proto
                && n_trans < trans_idxs.len()
            {
                trans_idxs[n_trans] = idx as u16;
                n_trans += 1;
            }
        }

        // Pass 2: Object-transformation causality propagation (e.g., Approach(A) -> Act(A) -> Use(B)).
        for &raw_idx in &spawn_idxs[..n_spawn] {
            let m = self.models[raw_idx as usize];
            let (sp_pos, _) = self.best_value_at_concept_cached(m.pred_spawned_concept);
            if sp_pos > 0.02 {
                let imm = Self::value_of_delta(m.pred_homeo_delta, m.pred_social_delta, needs)
                    + m.delayed_bonus * 0.55;
                let eff = imm + 0.62 * m.spawn_conf * sp_pos;
                if eff > 0.02 {
                    if m.key.target_concept != 0 {
                        self.cache_concept_val(gen, m.key.target_concept, eff);
                    }
                    if m.key.self_proto != 0 {
                        self.cache_self_val(gen, m.key.self_proto, eff);
                    }
                }
            }
        }

        // Pass 3: Cycle-free uphill `self_proto` relaxation (2 hops max, never routing back through cur_self_proto).
        if n_trans > 0 {
            for _hop in 0..2 {
                let mut changed = false;
                for &raw_idx in &trans_idxs[..n_trans] {
                    let m = self.models[raw_idx as usize];
                    let next_v = self.best_value_at_self_proto_cached(m.pred_next_self_proto);
                    if next_v <= 0.02 {
                        continue;
                    }
                    let imm = Self::value_of_delta(m.pred_homeo_delta, m.pred_social_delta, needs)
                        + m.delayed_bonus * 0.55;
                    let cand = imm + 0.58 * next_v;
                    let prev = self.best_value_at_self_proto_cached(m.key.self_proto);
                    if cand > prev + 0.04 {
                        self.cache_self_val(gen, m.key.self_proto, cand);
                        if m.key.target_concept != 0 {
                            self.cache_concept_val(gen, m.key.target_concept, cand);
                        }
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }
        }
    }

    #[inline]
    fn best_value_at_concept_cached(&self, concept_id: u16) -> (f32, f32) {
        let gen = self.val_cache_gen;
        let mut slot = (concept_id as usize).wrapping_mul(31) & VAL_CACHE_MASK;
        for _ in 0..VAL_CACHE_CAP {
            let entry = self.concept_val_cache[slot];
            if entry.0 != gen {
                return (0.0, 0.0);
            }
            if entry.1 == concept_id {
                return (entry.2, entry.3);
            }
            slot = (slot + 1) & VAL_CACHE_MASK;
        }
        (0.0, 0.0)
    }

    #[inline]
    fn best_value_at_self_proto_cached(&self, self_proto: u16) -> f32 {
        let gen = self.val_cache_gen;
        let mut slot = (self_proto as usize).wrapping_mul(17) & SELF_VAL_CACHE_MASK;
        for _ in 0..SELF_VAL_CACHE_CAP {
            let entry = self.self_val_cache[slot];
            if entry.0 != gen {
                return 0.0;
            }
            if entry.1 == self_proto {
                return entry.2;
            }
            slot = (slot + 1) & SELF_VAL_CACHE_MASK;
        }
        0.0
    }

    /// Kernel-weighted one-shot episodic estimate from recent salient outcomes on similar entities.
    fn episodic_estimate(
        &self,
        ent: &PerceivedEntity,
        verb: u8,
        needs: [f32; 5],
    ) -> (f32, f32) {
        if (self.episode_verb_mask & (1u32 << (verb & 31))) == 0 {
            return (0.0, 0.0);
        }
        let band = dist_band(ent.dist_norm);
        let mut w_val = 0.0f32;
        let mut w_sum = 0.0f32;
        for ep in &self.episodes {
            if !ep.valid || ep.is_agent != ent.is_agent || ep.verb != verb || ep.dist_band != band {
                continue;
            }
            let d_sq = self.salience.entity_dist_sq(&ent.features, &ep.feat);
            if d_sq < 0.22 {
                let w = (-d_sq / 0.075).exp();
                w_val += w * Self::value_of_delta(ep.delta, 0.0, needs);
                w_sum += w;
            }
        }
        if w_sum > 0.12 {
            (w_val / w_sum, (w_sum / (w_sum + 0.45)).min(0.88))
        } else {
            (0.0, 0.0)
        }
    }

    #[inline]
    fn refresh_episode_verb_mask(&mut self) {
        let mut mask = 0u32;
        for ep in &self.episodes {
            if ep.valid {
                mask |= 1u32 << (ep.verb & 31);
            }
        }
        self.episode_verb_mask = mask;
    }

    #[inline]
    fn refresh_strong_habit_mask(&mut self) {
        let mut mask = 0u32;
        for h in &self.habits {
            if h.strength > 0.52 {
                mask |= 1u32 << (h.verb & 31);
            }
        }
        self.strong_habit_verb_mask = mask;
    }

    fn update_model(
        &mut self,
        key: ModelKey,
        delta: [f32; 4],
        social_d: f32,
        next_self_proto: u16,
        closer_delta: f32,
        spawned_concept: u16,
        plasticity: f32,
    ) -> (f32, u32, f32) {
        let lr_base = 0.14 + 0.34 * plasticity;
        if let Some(ci) = self.find_model_exact_idx(key) {
            let (err, prev_uses, prev_base) = {
                let m = &mut self.models[ci];
                let prev_uses = m.uses;
                let prev_base = Self::neutral_net_delta(m.pred_homeo_delta, m.pred_social_delta);
                let err = (delta[0] - m.pred_homeo_delta[0]).abs() * 2.2
                    + (delta[1] - m.pred_homeo_delta[1]).abs() * 1.6
                    + (delta[2] - m.pred_homeo_delta[2]).abs() * 2.5
                    + (delta[3] - m.pred_homeo_delta[3]).abs() * 0.35;
                // Surprise accelerates adaptation slightly even in adulthood, while maturity stabilizes normal updates.
                let inertia =
                    1.0 / (1.0 + (m.uses.min(20) as f32) * (0.06 * (1.0 - plasticity * 0.7)));
                let lr = (lr_base * inertia + if err > 0.25 { 0.14 * plasticity } else { 0.0 })
                    .clamp(0.03, 0.55);
                for k in 0..4 {
                    m.pred_homeo_delta[k] = m.pred_homeo_delta[k] * (1.0 - lr) + delta[k] * lr;
                }
                m.pred_social_delta = m.pred_social_delta * (1.0 - lr) + social_d * lr;
                m.pred_next_self_proto = next_self_proto;
                m.pred_closer = m.pred_closer * (1.0 - lr) + closer_delta * lr;
                if spawned_concept != 0 && spawned_concept != key.target_concept {
                    if m.pred_spawned_concept == spawned_concept || m.pred_spawned_concept == 0 {
                        m.pred_spawned_concept = spawned_concept;
                        m.spawn_conf = (m.spawn_conf * 0.65 + 0.35).clamp(0.0, 1.0);
                    } else if m.spawn_conf < 0.35 {
                        m.pred_spawned_concept = spawned_concept;
                        m.spawn_conf = 0.35;
                    } else {
                        m.spawn_conf = (m.spawn_conf * 0.80).max(0.0);
                    }
                } else if m.pred_spawned_concept != 0 {
                    m.spawn_conf *= 0.84;
                    if m.spawn_conf < 0.10 {
                        m.pred_spawned_concept = 0;
                        m.spawn_conf = 0.0;
                    }
                }
                m.uncertainty = (m.uncertainty * 0.72 + err.clamp(0.0, 1.0) * 0.28).clamp(0.02, 1.0);
                m.uses = m.uses.saturating_add(1);
                m.freshness = (m.freshness + 0.18).min(1.0);
                (err, prev_uses, prev_base)
            };
            self.refresh_fallback_entry(ci);
            return (err, prev_uses, prev_base);
        }

        let evicted = if self.models.len() >= MAX_MODELS {
            if let Some((worst, _)) = self
                .models
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    a.freshness
                        .partial_cmp(&b.freshness)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                self.models.swap_remove(worst);
                self.forgotten_models_habits += 1;
                true
            } else {
                false
            }
        } else {
            false
        };
        let valid_spawn = if spawned_concept != 0 && spawned_concept != key.target_concept {
            spawned_concept
        } else {
            0
        };
        let new_idx = self.models.len();
        self.models.push(CausalEntry {
            key,
            pred_homeo_delta: delta,
            pred_social_delta: social_d,
            delayed_bonus: 0.0,
            pred_next_self_proto: next_self_proto,
            pred_closer: closer_delta,
            pred_spawned_concept: valid_spawn,
            spawn_conf: if valid_spawn != 0 { 0.45 } else { 0.0 },
            uncertainty: 0.45,
            uses: 1,
            freshness: 0.85,
        });
        if evicted {
            self.rebuild_model_indices();
        } else {
            self.index_insert_model(new_idx);
        }
        // Novel experience has moderate baseline surprise.
        (Self::neutral_net_delta(delta, social_d).abs().clamp(0.05, 0.50), 0, 0.0)
    }

    fn apply_delayed_credit(&mut self, key: ModelKey, credit: f32, plasticity: f32) {
        if let Some(ci) = self.find_model_exact_idx(key) {
            let m = &mut self.models[ci];
            let lr = (0.12 + 0.25 * plasticity).clamp(0.05, 0.40);
            m.delayed_bonus = (m.delayed_bonus * (1.0 - lr) + credit * lr).clamp(-1.0, 1.0);
            if credit > 0.0 {
                m.freshness = (m.freshness + 0.08).min(1.0);
            }
        }
    }

    fn update_habit(&mut self, key: ModelKey, realized_val: f32, plasticity: f32) {
        if !self.config.enable_habits {
            return;
        }
        // Match habit by (target_concept, verb, param_bucket) and self_proto when target_concept == 0.
        let pos = self.habits.iter().position(|h| {
            h.target_concept == key.target_concept
                && h.verb == key.verb
                && h.param_bucket == key.param_bucket
                && (key.target_concept != 0 || h.self_proto == key.self_proto)
        });
        if let Some(idx) = pos {
            let mut need_refresh = false;
            {
                let h = &mut self.habits[idx];
                if realized_val > 0.025 {
                    let gain = (realized_val * 0.45).clamp(0.04, 0.30);
                    h.strength = (h.strength + plasticity * gain).min(1.0);
                    h.rigidity = (h.rigidity + 0.07).min(3.0);
                    h.freshness = (h.freshness + 0.20).min(1.0);
                    if h.strength > 0.52 {
                        self.strong_habit_verb_mask |= 1u32 << (h.verb & 31);
                    }
                } else if realized_val < -0.02 {
                    // Rigid adult habits resist unlearning until repeated surprises erode them.
                    let was_strong = h.strength > 0.52;
                    let erode =
                        (plasticity * 0.50 + (-realized_val).min(0.8) * 0.25) / (1.0 + h.rigidity);
                    h.strength = (h.strength - erode).max(0.0);
                    h.rigidity = (h.rigidity - plasticity * 0.35).max(0.0);
                    if h.strength <= 0.02 {
                        self.habits.swap_remove(idx);
                        self.forgotten_models_habits += 1;
                        need_refresh = was_strong;
                    } else if was_strong && h.strength <= 0.52 {
                        need_refresh = true;
                    }
                }
            }
            if need_refresh {
                self.refresh_strong_habit_mask();
            }
            return;
        }

        if realized_val > 0.03 {
            let mut evicted_strong = false;
            if self.habits.len() >= MAX_HABITS {
                if let Some((worst, _)) = self
                    .habits
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        (a.freshness * a.strength)
                            .partial_cmp(&(b.freshness * b.strength))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                {
                    evicted_strong = self.habits[worst].strength > 0.52;
                    self.habits.swap_remove(worst);
                    self.forgotten_models_habits += 1;
                }
            }
            let init_s = (plasticity * 0.28 * (0.6 + realized_val.min(1.0))).clamp(0.08, 0.48);
            self.habits.push(HabitEntry {
                self_proto: key.self_proto,
                target_concept: key.target_concept,
                verb: key.verb,
                param_bucket: key.param_bucket,
                strength: init_s,
                rigidity: 0.05,
                freshness: 0.90,
            });
            if evicted_strong {
                self.refresh_strong_habit_mask();
            }
        }
    }

    #[inline]
    fn cue_entry_gate(st: &CueActionStat) -> f32 {
        if st.on_uses < 3 || st.off_uses < 2 {
            return 0.0;
        }
        let effect = (st.on_mean - st.off_mean).abs();
        if effect < 0.08 {
            return 0.0;
        }
        let consistency = effect / (st.on_abs_dev + 0.12);
        if consistency <= 0.55 {
            return 0.0;
        }
        let c_factor = ((consistency - 0.55) / 0.65).clamp(0.0, 1.0);
        let u_factor = ((st.on_uses as f32 - 2.0) / 4.0).clamp(0.0, 1.0)
            * ((st.off_uses as f32 - 1.0) / 3.0).clamp(0.0, 1.0);
        c_factor * u_factor
    }

    fn recompute_cue_gates(&mut self) {
        self.cue_gate = [0.0; CUE_DIM];
        self.cue_verb_mask = 0;
        self.open_cue_verb_mask = 0;
        for st in &self.cue_stats {
            let vbit = 1u32 << (st.verb & 31);
            self.cue_verb_mask |= vbit;
            let c = st.cue_idx as usize;
            if c < CUE_DIM {
                let g = Self::cue_entry_gate(st);
                if g > self.cue_gate[c] {
                    self.cue_gate[c] = g;
                }
                if g > 0.05 {
                    self.open_cue_verb_mask |= vbit;
                }
            }
        }
    }

    #[inline]
    fn cue_modifier(&self, verb: u8, pb: u8, tc: u16) -> f32 {
        if (self.open_cue_verb_mask & (1u32 << (verb & 31))) == 0 {
            return 0.0;
        }
        let mut adj = 0.0f32;
        for st in &self.cue_stats {
            if st.verb != verb || st.param_bucket != pb || st.target_concept != tc {
                continue;
            }
            let c = st.cue_idx as usize;
            if c < CUE_DIM && self.cue_echo[c] >= 0.25 && self.cue_gate[c] > 0.05 {
                let g = Self::cue_entry_gate(st);
                if g > 0.05 {
                    let effect = st.on_mean - st.off_mean;
                    adj += effect * 0.50 * g * self.cue_echo[c];
                }
            }
        }
        adj.clamp(-0.55, 0.55)
    }

    fn update_cue_stats(
        &mut self,
        key: ModelKey,
        realized_val: f32,
        baseline_pred: f32,
        baseline_uses: u32,
        plasticity: f32,
    ) {
        if !self.config.enable_cue_stream {
            return;
        }
        let vbit = 1u32 << (key.verb & 31);
        let has_verb_stats = (self.cue_verb_mask & vbit) != 0;
        if !has_verb_stats && !self.prev_any_active_cue {
            return;
        }
        let mut need_recompute = false;

        // 1. Update OFF contrast on existing stats for this action whose cue was silent.
        if has_verb_stats {
            for st in &mut self.cue_stats {
                if st.verb == key.verb
                    && st.param_bucket == key.param_bucket
                    && st.target_concept == key.target_concept
                {
                    let c = st.cue_idx as usize;
                    if c < CUE_DIM && self.prev_active_cues[c] < 0.25 {
                        st.off_uses = st.off_uses.saturating_add(1);
                        let alpha = (1.0 / st.off_uses as f32).clamp(0.08 + 0.14 * plasticity, 0.40);
                        st.off_mean = st.off_mean * (1.0 - alpha) + realized_val * alpha;
                        st.freshness = (st.freshness + 0.06).min(1.0);
                        if st.on_uses >= 3 && st.off_uses >= 2 {
                            need_recompute = true;
                        }
                    }
                }
            }
        }

        // 2. Update or mint ON stats for each currently active cue.
        if self.prev_any_active_cue {
            for c in 0..CUE_DIM {
                if self.prev_active_cues[c] < 0.25 {
                    continue;
                }
                if let Some(st) = self.cue_stats.iter_mut().find(|s| {
                    s.cue_idx as usize == c
                        && s.verb == key.verb
                        && s.param_bucket == key.param_bucket
                        && s.target_concept == key.target_concept
                }) {
                    let dev = (realized_val - st.on_mean).abs();
                    st.on_uses = st.on_uses.saturating_add(1);
                    let alpha = (1.0 / st.on_uses as f32).clamp(0.10 + 0.14 * plasticity, 0.42);
                    st.on_mean = st.on_mean * (1.0 - alpha) + realized_val * alpha;
                    st.on_abs_dev = st.on_abs_dev * (1.0 - alpha) + dev * alpha;
                    st.freshness = (st.freshness + 0.16).min(1.0);
                    if st.on_uses >= 3 && st.off_uses >= 2 {
                        need_recompute = true;
                    }
                } else {
                    if self.cue_stats.len() >= MAX_CUE_ASSOC {
                        if let Some((worst, _)) = self
                            .cue_stats
                            .iter()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| {
                                a.freshness
                                    .partial_cmp(&b.freshness)
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                        {
                            self.cue_stats.swap_remove(worst);
                            self.forgotten_models_habits += 1;
                            need_recompute = true;
                        }
                    }
                    self.cue_stats.push(CueActionStat {
                        cue_idx: c as u8,
                        verb: key.verb,
                        param_bucket: key.param_bucket,
                        target_concept: key.target_concept,
                        on_mean: realized_val,
                        on_abs_dev: 0.12,
                        on_uses: 1,
                        off_mean: baseline_pred,
                        off_uses: baseline_uses.min(2) as u16,
                        freshness: 0.85,
                    });
                    self.cue_verb_mask |= vbit;
                }
            }
        }

        if need_recompute {
            self.recompute_cue_gates();
        }
    }

    /// Propagates substantial 1-2 step delayed outcomes back to cue-action entries for near-neutral
    /// preparatory/movement steps (`|step_realized_val| < 0.08`), closing `Hear(cue) -> Move -> Reward/Pain`.
    fn update_cue_delayed(
        &mut self,
        key: ModelKey,
        cue_mask: u8,
        step_realized_val: f32,
        delayed_val: f32,
        plasticity: f32,
    ) {
        if !self.config.enable_cue_stream || step_realized_val.abs() >= 0.08 {
            return;
        }
        let vbit = 1u32 << (key.verb & 31);
        if (self.cue_verb_mask & vbit) == 0 {
            return;
        }
        let total_val = (step_realized_val + delayed_val).clamp(-1.5, 1.5);
        let mut need_recompute = false;
        for st in &mut self.cue_stats {
            if st.verb != key.verb
                || st.param_bucket != key.param_bucket
                || st.target_concept != key.target_concept
            {
                continue;
            }
            let c = st.cue_idx as usize;
            if c >= CUE_DIM {
                continue;
            }
            if (cue_mask & (1u8 << c)) != 0 {
                let dev = (total_val - st.on_mean).abs();
                let alpha = (0.14 + 0.20 * plasticity).clamp(0.12, 0.38);
                st.on_mean = st.on_mean * (1.0 - alpha) + total_val * alpha;
                st.on_abs_dev = st.on_abs_dev * (1.0 - alpha) + dev * alpha;
                st.freshness = (st.freshness + 0.14).min(1.0);
                if st.on_uses >= 3 && st.off_uses >= 2 {
                    need_recompute = true;
                }
            } else if st.off_uses >= 1 {
                let alpha = (0.12 + 0.16 * plasticity).clamp(0.10, 0.32);
                st.off_mean = st.off_mean * (1.0 - alpha) + total_val * alpha;
                if st.on_uses >= 3 && st.off_uses >= 2 {
                    need_recompute = true;
                }
            }
        }
        if need_recompute {
            self.recompute_cue_gates();
        }
    }

    #[inline]
    fn record_self_loop(&mut self, verb: u8, pb: u8) {
        let v = &mut self.self_loop_counts[(verb & 15) as usize][(pb & 15) as usize];
        *v = v.saturating_add(1).min(32);
    }

    #[inline]
    fn reset_self_loop(&mut self, verb: u8, pb: u8) {
        self.self_loop_counts[(verb & 15) as usize][(pb & 15) as usize] = 0;
    }

    #[inline]
    fn self_loop_count(&self, verb: u8, pb: u8) -> u16 {
        self.self_loop_counts[(verb & 15) as usize][(pb & 15) as usize] as u16
    }

    #[inline]
    fn pack_scene_rel(e: &PerceivedEntity) -> u32 {
        let dq = (e.dist_norm.clamp(0.0, 2.0) * 16.0) as u32;
        let dxq = ((e.dir[0].clamp(-1.0, 1.0) + 1.0) * 16.0) as u32;
        let dyq = ((e.dir[1].clamp(-1.0, 1.0) + 1.0) * 16.0) as u32;
        (dq & 0xFF) | ((dxq & 0xFF) << 8) | ((dyq & 0xFF) << 16)
    }

    /// Checks whether the majority of tracked inanimate entities shifted relative coordinates
    /// between pre-action and post-action observations (domain-agnostic optic-flow proprioception).
    #[inline]
    fn scene_shifted_from_prev(&self, entities: &[PerceivedEntity]) -> (bool, u64) {
        let n = self.prev_scene_len as usize;
        if n == 0 {
            return (false, 0);
        }
        let mut same = 0usize;
        let mut moved = 0usize;
        let mut mix = 0xcbf29ce484222325u64;
        for &(h, prev_rel) in &self.prev_scene[..n] {
            let mut matched_same = false;
            for e in entities {
                if !e.is_agent && e.handle == h {
                    let next_rel = Self::pack_scene_rel(e);
                    mix ^= (h as u64) ^ ((next_rel as u64) << 24);
                    mix = mix.wrapping_mul(0x100000001b3);
                    if next_rel == prev_rel {
                        matched_same = true;
                    }
                    break;
                }
            }
            if matched_same {
                same += 1;
            } else {
                moved += 1;
            }
        }
        (moved > same, mix)
    }

    #[inline]
    fn refresh_ready_routine_flag(&mut self) {
        self.has_ready_routine = self
            .routines
            .iter()
            .any(|r| r.len >= 2 && r.strength > 0.45 && r.uses >= 2);
    }

    #[inline]
    fn routine_step_of(key: ModelKey) -> RoutineStep {
        RoutineStep {
            target_concept: key.target_concept,
            verb: key.verb,
            param_bucket: key.param_bucket,
        }
    }

    fn find_routine_idx(&self, trigger_sp: u16, steps: &[RoutineStep], len: u8) -> Option<usize> {
        self.routines.iter().position(|r| {
            r.len == len
                && r.trigger_self_proto == trigger_sp
                && r.steps[..len as usize] == steps[..len as usize]
        })
    }

    /// Reinforces an existing routine or mints a new bounded routine chunk. Returns true if it already existed.
    fn reinforce_or_mint_routine(
        &mut self,
        trigger_sp: u16,
        steps: [RoutineStep; MAX_ROUTINE_STEPS],
        len: u8,
        payoff: f32,
        plasticity: f32,
    ) -> bool {
        if let Some(idx) = self.find_routine_idx(trigger_sp, &steps, len) {
            let r = &mut self.routines[idx];
            let gain = (payoff * 0.48).clamp(0.06, 0.32);
            r.strength = (r.strength + plasticity * gain).min(1.0);
            r.rigidity = (r.rigidity + 0.08).min(3.0);
            r.mean_payoff = r.mean_payoff * 0.75 + payoff * 0.25;
            r.uses = r.uses.saturating_add(1);
            r.freshness = (r.freshness + 0.22).min(1.0);
            if r.len >= 2 && r.strength > 0.45 && r.uses >= 2 {
                self.has_ready_routine = true;
            }
            return true;
        }
        if self.routines.len() >= MAX_ROUTINES {
            if let Some((worst, _)) = self
                .routines
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    (a.freshness * a.strength)
                        .partial_cmp(&(b.freshness * b.strength))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                self.routines.swap_remove(worst);
                self.active_routine_idx = None;
                self.active_routine_step = 0;
                self.forgotten_models_habits += 1;
            }
        }
        let init_s = (plasticity * 0.30 * (0.65 + payoff.min(1.0))).clamp(0.14, 0.50);
        self.routines.push(RoutineChunk {
            trigger_self_proto: trigger_sp,
            steps,
            len,
            mean_payoff: payoff,
            strength: init_s,
            rigidity: 0.08,
            uses: 1,
            freshness: 0.90,
        });
        false
    }

    /// Progressively compresses recurring rewarded 2 -> 3 -> 4 step sequences into reusable System 1 routines.
    fn extract_routines_from_trace(&mut self, curr_key: ModelKey, payoff: f32, plasticity: f32) {
        if !self.config.enable_habits || !self.config.enable_routines || payoff < 0.14 {
            return;
        }
        let p1 = self.trace[(self.trace_pos + TRACE_LEN - 1) % TRACE_LEN];
        if !p1.valid || p1.realized_val < -0.10 {
            return;
        }
        let s_curr = Self::routine_step_of(curr_key);
        let s1 = Self::routine_step_of(p1.key);
        if s1 == s_curr {
            return;
        }
        let trig2 = if s1.target_concept == 0 {
            p1.key.self_proto
        } else {
            0
        };
        let mut arr2 = [RoutineStep::default(); MAX_ROUTINE_STEPS];
        arr2[0] = s1;
        arr2[1] = s_curr;
        let existed2 = self.reinforce_or_mint_routine(trig2, arr2, 2, payoff, plasticity);

        if !existed2 {
            return;
        }
        let p2 = self.trace[(self.trace_pos + TRACE_LEN - 2) % TRACE_LEN];
        if !p2.valid || p2.realized_val < -0.10 {
            return;
        }
        let s2 = Self::routine_step_of(p2.key);
        if s2 == s1 {
            return;
        }
        let trig3 = if s2.target_concept == 0 {
            p2.key.self_proto
        } else {
            0
        };
        let mut arr3 = [RoutineStep::default(); MAX_ROUTINE_STEPS];
        arr3[0] = s2;
        arr3[1] = s1;
        arr3[2] = s_curr;
        let existed3 = self.reinforce_or_mint_routine(trig3, arr3, 3, payoff, plasticity);

        if !existed3 {
            return;
        }
        let p3 = self.trace[(self.trace_pos + TRACE_LEN - 3) % TRACE_LEN];
        if !p3.valid || p3.realized_val < -0.10 {
            return;
        }
        let s3 = Self::routine_step_of(p3.key);
        if s3 == s2 {
            return;
        }
        let trig4 = if s3.target_concept == 0 {
            p3.key.self_proto
        } else {
            0
        };
        let mut arr4 = [RoutineStep::default(); MAX_ROUTINE_STEPS];
        arr4[0] = s3;
        arr4[1] = s2;
        arr4[2] = s1;
        arr4[3] = s_curr;
        let _ = self.reinforce_or_mint_routine(trig4, arr4, 4, payoff, plasticity);
    }

    #[inline]
    fn find_matching_option(&self, step: RoutineStep, obs: &UniversalObservation) -> Option<usize> {
        for (oi, opt) in obs.options.iter().enumerate() {
            if opt.verb != step.verb || Self::param_bucket(*opt) != step.param_bucket {
                continue;
            }
            let t_cid = opt
                .target_slot
                .and_then(|s| self.entity_concepts_buf.get(s as usize).copied())
                .unwrap_or(0);
            if t_cid == step.target_concept {
                return Some(oi);
            }
        }
        None
    }

    #[inline]
    fn routine_terminal_relieves_need(
        &self,
        r: &RoutineChunk,
        self_proto: u16,
        needs: [f32; 5],
    ) -> bool {
        if r.len == 0 {
            return false;
        }
        let last = r.steps[(r.len as usize) - 1];
        let key = ModelKey {
            self_proto,
            target_concept: last.target_concept,
            verb: last.verb,
            param_bucket: last.param_bucket,
        };
        if let Some((m, _)) = self.lookup_model(key) {
            if Self::value_of_delta(m.pred_homeo_delta, m.pred_social_delta, needs)
                + m.delayed_bonus * 0.55
                > 0.02
            {
                return true;
            }
        }
        // Fallback: if terminal step is a targetless self-action in a future self_proto (e.g., PickUp -> Eat),
        // check any model with matching (verb, param_bucket) for need-aligned relief.
        if last.target_concept == 0 {
            for m in &self.models {
                if m.key.target_concept == 0
                    && m.key.verb == last.verb
                    && m.key.param_bucket == last.param_bucket
                    && Self::value_of_delta(m.pred_homeo_delta, m.pred_social_delta, needs) > 0.02
                {
                    return true;
                }
            }
        }
        false
    }

    fn infer_peer_step(&self, obs: &UniversalObservation, ag_idx: usize) -> Option<RoutineStep> {
        let ag = obs.entities.get(ag_idx)?;
        if !ag.is_agent || ag.last_verb == 255 {
            return None;
        }
        let mut best_target: Option<(usize, f32)> = None;
        for (j, ent) in obs.entities.iter().enumerate() {
            if j == ag_idx || ent.is_agent {
                continue;
            }
            let dx = ent.dir[0] - ag.dir[0];
            let dy = ent.dir[1] - ag.dir[1];
            let d2 = dx * dx + dy * dy + (ent.dist_norm - ag.dist_norm).powi(2);
            if d2 < 0.18 && best_target.map(|(_, bd)| d2 < bd).unwrap_or(true) {
                best_target = Some((j, d2));
            }
        }
        let (target_concept, param_bucket) = if ag.last_param != 0 && best_target.is_none() {
            (0u16, ag.last_param & 0x0F)
        } else if let Some((tj, _)) = best_target {
            let cid = self
                .concepts
                .lookup_entity(&obs.entities[tj], &self.salience)
                .unwrap_or(0);
            (cid, ag.last_param & 0x0F)
        } else {
            (0u16, ag.last_param & 0x0F)
        };
        Some(RoutineStep {
            target_concept,
            verb: ag.last_verb,
            param_bucket,
        })
    }

    #[inline]
    fn record_peer_snapshot(
        &mut self,
        id: u64,
        state: f32,
        tick: u64,
        step_opt: Option<RoutineStep>,
        self_proto: u16,
    ) {
        if id == 0 {
            return;
        }
        for slot in &mut self.peer_obs {
            if slot.id == id {
                slot.state = state;
                slot.tick = tick;
                if let Some(st) = step_opt {
                    slot.prev_step = st;
                    slot.prev_step_valid = true;
                    slot.prev_self_proto = self_proto;
                }
                return;
            }
        }
        self.peer_obs[self.peer_obs_pos] = PeerObsSlot {
            id,
            state,
            tick,
            prev_step: step_opt.unwrap_or_default(),
            prev_step_valid: step_opt.is_some(),
            prev_self_proto: self_proto,
        };
        self.peer_obs_pos = (self.peer_obs_pos + 1) & 7;
    }

    #[inline]
    fn lookup_peer_obs(&self, id: u64, tick: u64) -> Option<PeerObsSlot> {
        if id == 0 {
            return None;
        }
        for slot in &self.peer_obs {
            if slot.id == id && tick.saturating_sub(slot.tick) <= 2 {
                return Some(*slot);
            }
        }
        None
    }

    /// Seeds a tentative, unverified 2-step routine scaffold from watching a competent elder.
    /// Capped strictly below the System 1 autopilot threshold (`<= 0.44`, `uses = 1`) so the
    /// youth must personally test and verify the routine in reality before it becomes second nature.
    fn seed_social_routine_scaffold(
        &mut self,
        trigger_sp: u16,
        step0: RoutineStep,
        step1: RoutineStep,
        peer_delta: f32,
        plasticity: f32,
        comp_mult: f32,
    ) -> bool {
        if !self.config.enable_habits || !self.config.enable_routines || step0 == step1 {
            return false;
        }
        let mut arr = [RoutineStep::default(); MAX_ROUTINE_STEPS];
        arr[0] = step0;
        arr[1] = step1;
        if self.find_routine_idx(trigger_sp, &arr, 2).is_some() {
            return false;
        }
        if self.routines.len() >= (MAX_ROUTINES * 3) / 4 {
            return false;
        }
        let init_s = ((0.18 + peer_delta * 0.45) * plasticity * comp_mult).clamp(0.12, 0.44);
        self.routines.push(RoutineChunk {
            trigger_self_proto: trigger_sp,
            steps: arr,
            len: 2,
            mean_payoff: peer_delta.clamp(0.05, 0.40),
            strength: init_s,
            rigidity: 0.04,
            uses: 1,
            freshness: (0.55 + 0.25 * plasticity).min(0.85),
        });
        self.social_routines_seeded += 1;
        true
    }

    fn observe_other_agents(
        &mut self,
        obs: &UniversalObservation,
        next_self_proto: u16,
        plasticity: f32,
    ) {
        let do_faces = self.config.enable_face_models;
        let can_seed_social = self.config.enable_social_obs
            && plasticity >= 0.35
            && self.models.len() < (MAX_MODELS * 3) / 4;
        if !do_faces && !can_seed_social {
            return;
        }

        let mut seeded_any = false;
        // Delta-grounded observation: track visible peer competence and, for plastic youth,
        // seed tentative 1-step & 2-step routine scaffolds from demonstrably improving peers.
        for (i, ag) in obs.entities.iter().enumerate() {
            if !ag.is_agent || ag.identity == 0 {
                continue;
            }
            if do_faces && ag.last_signal[0] > 0.05 {
                self.record_recent_speaker(ag.identity, obs.tick);
            }
            let curr_step = self.infer_peer_step(obs, i);
            let prev_slot = self.lookup_peer_obs(ag.identity, obs.tick);
            if let Some(ps) = prev_slot {
                let peer_delta = ag.apparent_state - ps.state;
                if do_faces && peer_delta.abs() >= 0.02 {
                    self.record_face_competence(ag.identity, obs.tick, peer_delta);
                }
                if can_seed_social && !seeded_any && peer_delta >= 0.025 {
                    if let Some(step1) = curr_step {
                        let comp = self
                            .face_model(ag.identity)
                            .map(|f| f.observed_competence)
                            .unwrap_or(0.0);
                        // Discount visibly declining/incompetent peers.
                        if comp >= -0.10 {
                            let comp_mult = (1.0 + comp.max(0.0) * 0.6).clamp(0.70, 1.50);
                            let key1 = ModelKey {
                                self_proto: next_self_proto,
                                target_concept: step1.target_concept,
                                verb: step1.verb,
                                param_bucket: step1.param_bucket,
                            };
                            let prior_boost =
                                (peer_delta * 0.45 * plasticity * comp_mult).clamp(0.02, 0.16);
                            if self.find_model_exact_idx(key1).is_none() {
                                let idx = self.models.len();
                                self.models.push(CausalEntry {
                                    key: key1,
                                    pred_homeo_delta: [prior_boost, 0.0, 0.0, 0.0],
                                    pred_social_delta: 0.0,
                                    delayed_bonus: 0.0,
                                    pred_next_self_proto: next_self_proto,
                                    pred_closer: 0.0,
                                    pred_spawned_concept: 0,
                                    spawn_conf: 0.0,
                                    uncertainty: 0.82,
                                    uses: 0,
                                    freshness: 0.45 + 0.25 * plasticity,
                                });
                                self.index_insert_model(idx);
                                self.social_priors_seeded += 1;
                                seeded_any = true;
                            }

                            // Routine-level youth imitation: if we also witnessed the peer's preceding step,
                            // seed a tentative 2-step routine scaffold + gentle step-0 curiosity prior.
                            if ps.prev_step_valid && ps.prev_step != step1 {
                                let trig = if ps.prev_step.target_concept == 0 {
                                    ps.prev_self_proto
                                } else {
                                    0
                                };
                                let seeded_r = self.seed_social_routine_scaffold(
                                    trig,
                                    ps.prev_step,
                                    step1,
                                    peer_delta,
                                    plasticity,
                                    comp_mult,
                                );
                                if seeded_r {
                                    seeded_any = true;
                                    if self.models.len() < (MAX_MODELS * 3) / 4 {
                                        let key0 = ModelKey {
                                            self_proto: ps.prev_self_proto,
                                            target_concept: ps.prev_step.target_concept,
                                            verb: ps.prev_step.verb,
                                            param_bucket: ps.prev_step.param_bucket,
                                        };
                                        if self.find_model_exact_idx(key0).is_none() {
                                            let idx0 = self.models.len();
                                            self.models.push(CausalEntry {
                                                key: key0,
                                                pred_homeo_delta: [0.0; 4],
                                                pred_social_delta: 0.0,
                                                delayed_bonus: (prior_boost * 0.8).clamp(0.02, 0.12),
                                                pred_next_self_proto: next_self_proto,
                                                pred_closer: 0.0,
                                                pred_spawned_concept: 0,
                                                spawn_conf: 0.0,
                                                uncertainty: 0.82,
                                                uses: 0,
                                                freshness: 0.45 + 0.20 * plasticity,
                                            });
                                            self.index_insert_model(idx0);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // Record current visible step & state for the next tick's 2-step sequence observation.
            self.record_peer_snapshot(
                ag.identity,
                ag.apparent_state,
                obs.tick,
                curr_step,
                next_self_proto,
            );
        }
    }

    /// Returns false if `id_a` and `id_b` have verified models for the same `(verb, param_bucket)`
    /// whose net homeostatic outcome differs by more than `0.10`.
    fn concepts_causally_compatible(models: &[CausalEntry], id_a: u16, id_b: u16) -> bool {
        for ma in models {
            if ma.key.target_concept != id_a || ma.uses == 0 {
                continue;
            }
            let va = Self::neutral_net_delta(ma.pred_homeo_delta, ma.pred_social_delta);
            for mb in models {
                if mb.key.target_concept != id_b
                    || mb.uses == 0
                    || mb.key.verb != ma.key.verb
                    || mb.key.param_bucket != ma.key.param_bucket
                {
                    continue;
                }
                let vb = Self::neutral_net_delta(mb.pred_homeo_delta, mb.pred_social_delta);
                if (va - vb).abs() > 0.10 {
                    return false;
                }
            }
        }
        true
    }

    fn remap_and_dedup_after_merge(&mut self) {
        self.active_routine_idx = None;
        self.active_routine_step = 0;

        for i in 0..self.remap_buf.len() {
            let (old_id, keep_id) = self.remap_buf[i];
            for m in &mut self.models {
                if m.key.target_concept == old_id {
                    m.key.target_concept = keep_id;
                }
                if m.pred_spawned_concept == old_id {
                    if keep_id == m.key.target_concept {
                        m.pred_spawned_concept = 0;
                        m.spawn_conf = 0.0;
                    } else {
                        m.pred_spawned_concept = keep_id;
                    }
                }
            }
            for h in &mut self.habits {
                if h.target_concept == old_id {
                    h.target_concept = keep_id;
                }
            }
            for r in &mut self.routines {
                for s in 0..(r.len as usize).min(MAX_ROUTINE_STEPS) {
                    if r.steps[s].target_concept == old_id {
                        r.steps[s].target_concept = keep_id;
                    }
                }
            }
            for st in &mut self.cue_stats {
                if st.target_concept == old_id {
                    st.target_concept = keep_id;
                }
            }
            for po in &mut self.peer_obs {
                if po.prev_step_valid && po.prev_step.target_concept == old_id {
                    po.prev_step.target_concept = keep_id;
                }
            }
            if self.prev_key.target_concept == old_id {
                self.prev_key.target_concept = keep_id;
            }
            for step in &mut self.trace {
                if step.valid && step.key.target_concept == old_id {
                    step.key.target_concept = keep_id;
                }
            }
        }

        // Deduplicate models sharing identical ModelKey after remap.
        let mut i = 0usize;
        while i < self.models.len() {
            let mut j = i + 1;
            while j < self.models.len() {
                if self.models[j].key == self.models[i].key {
                    let a = self.models[i];
                    let b = self.models[j];
                    let (mut keep, other) = if a.uses >= b.uses { (a, b) } else { (b, a) };
                    let wa = keep.uses.max(1) as f32;
                    let wb = other.uses.max(1) as f32;
                    let inv = 1.0 / (wa + wb);
                    for k in 0..4 {
                        keep.pred_homeo_delta[k] =
                            (keep.pred_homeo_delta[k] * wa + other.pred_homeo_delta[k] * wb) * inv;
                    }
                    keep.pred_social_delta =
                        (keep.pred_social_delta * wa + other.pred_social_delta * wb) * inv;
                    keep.delayed_bonus =
                        (keep.delayed_bonus * wa + other.delayed_bonus * wb) * inv;
                    keep.pred_closer = (keep.pred_closer * wa + other.pred_closer * wb) * inv;
                    if other.pred_spawned_concept != 0
                        && other.pred_spawned_concept != keep.key.target_concept
                        && (keep.pred_spawned_concept == 0 || other.spawn_conf > keep.spawn_conf)
                    {
                        keep.pred_spawned_concept = other.pred_spawned_concept;
                        keep.spawn_conf = other.spawn_conf;
                    }
                    keep.uses = keep.uses.saturating_add(other.uses);
                    keep.freshness = keep.freshness.max(other.freshness);
                    self.models[i] = keep;
                    self.models.swap_remove(j);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }

        // Deduplicate habits sharing identical matching signature after remap.
        let mut i = 0usize;
        while i < self.habits.len() {
            let mut j = i + 1;
            while j < self.habits.len() {
                let hi = self.habits[i];
                let hj = self.habits[j];
                let same = hi.target_concept == hj.target_concept
                    && hi.verb == hj.verb
                    && hi.param_bucket == hj.param_bucket
                    && (hi.target_concept != 0 || hi.self_proto == hj.self_proto);
                if same {
                    if hj.strength > hi.strength {
                        self.habits[i] = hj;
                    }
                    self.habits.swap_remove(j);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
        self.refresh_strong_habit_mask();

        // Deduplicate routines sharing identical step sequence after remap.
        let mut i = 0usize;
        while i < self.routines.len() {
            let mut j = i + 1;
            while j < self.routines.len() {
                let ri = self.routines[i];
                let rj = self.routines[j];
                let same = ri.len == rj.len
                    && ri.trigger_self_proto == rj.trigger_self_proto
                    && ri.steps[..ri.len as usize] == rj.steps[..rj.len as usize];
                if same {
                    if rj.strength > ri.strength {
                        self.routines[i] = rj;
                    }
                    self.routines.swap_remove(j);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
        self.refresh_ready_routine_flag();

        // Deduplicate cue stats after remap.
        let mut i = 0usize;
        while i < self.cue_stats.len() {
            let mut j = i + 1;
            while j < self.cue_stats.len() {
                let si = self.cue_stats[i];
                let sj = self.cue_stats[j];
                if si.cue_idx == sj.cue_idx
                    && si.verb == sj.verb
                    && si.param_bucket == sj.param_bucket
                    && si.target_concept == sj.target_concept
                {
                    if sj.on_uses > si.on_uses {
                        self.cue_stats[i] = sj;
                    }
                    self.cue_stats.swap_remove(j);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
        self.recompute_cue_gates();
    }

    fn periodic_decay(&mut self, tick: u64) {
        self.ticks_since_decay = 0;
        self.concepts.decay_and_prune(0.015);
        {
            let models_ref = &self.models;
            self.concepts.merge_redundant_entities(
                &self.salience,
                &mut self.remap_buf,
                |a, b| Self::concepts_causally_compatible(models_ref, a, b),
            );
        }
        if !self.remap_buf.is_empty() {
            self.remap_and_dedup_after_merge();
        }

        for m in &mut self.models {
            m.freshness = (m.freshness - 0.015).max(0.0);
        }
        let bm = self.models.len();
        self.models.retain(|m| m.freshness > 0.02);
        self.forgotten_models_habits += (bm - self.models.len()) as u64;
        self.rebuild_model_indices();

        for h in &mut self.habits {
            // Rigid habits decay much more slowly than tentative ones.
            let rate = 0.014 / (1.0 + h.rigidity * 0.8);
            h.freshness = (h.freshness - rate).max(0.0);
        }
        let bh = self.habits.len();
        self.habits.retain(|h| h.freshness > 0.02 && h.strength > 0.02);
        if self.habits.len() != bh {
            self.forgotten_models_habits += (bh - self.habits.len()) as u64;
            self.refresh_strong_habit_mask();
        }

        for r in &mut self.routines {
            let rate = 0.013 / (1.0 + r.rigidity * 0.8);
            r.freshness = (r.freshness - rate).max(0.0);
        }
        let br = self.routines.len();
        self.routines.retain(|r| r.freshness > 0.02 && r.strength > 0.02);
        if self.routines.len() != br {
            self.active_routine_idx = None;
            self.active_routine_step = 0;
            self.forgotten_models_habits += (br - self.routines.len()) as u64;
            self.refresh_ready_routine_flag();
        }

        for st in &mut self.cue_stats {
            st.freshness = (st.freshness - 0.016).max(0.0);
        }
        let bc = self.cue_stats.len();
        self.cue_stats.retain(|st| st.freshness > 0.02);
        if self.cue_stats.len() != bc {
            self.forgotten_models_habits += (bc - self.cue_stats.len()) as u64;
            self.recompute_cue_gates();
        }

        for f in &mut self.faces {
            if f.identity != 0 {
                if tick.saturating_sub(f.last_seen_tick) > 480 {
                    *f = FaceModel::default();
                } else {
                    f.valence *= 0.97;
                    f.observed_competence *= 0.985;
                    f.signal_reliability *= 0.985;
                }
            }
        }
    }

    #[inline]
    fn param_bucket(opt: ActionOption) -> u8 {
        if opt.target_slot.is_some() {
            0
        } else {
            opt.param & 0x0F
        }
    }
}

impl UniversalMind for MacroHumanMind {
    fn decide(&mut self, obs: &UniversalObservation, rng_seed: u64) -> usize {
        if obs.options.is_empty() {
            return 0;
        }
        let plasticity = lifespan_plasticity(obs.age_ratio);
        self.salience.observe_self_bg(&obs.self_features);
        let self_proto =
            self.concepts
                .classify_or_mint_self(&obs.self_features, &self.salience, plasticity);

        // Update decoupled ambient cue working-memory echo (strictly isolated from self_proto).
        let mut any_active_cue = false;
        let mut any_open_cue = false;
        if self.config.enable_cue_stream {
            for c in 0..CUE_DIM {
                let v = self.cue_echo[c].max(obs.ambient_cues[c]);
                self.cue_echo[c] = v;
                self.prev_active_cues[c] = v;
                if v >= 0.25 {
                    any_active_cue = true;
                    if self.cue_gate[c] > 0.05 {
                        any_open_cue = true;
                    }
                }
            }
        } else {
            self.cue_echo = [0.0; CUE_DIM];
            self.prev_active_cues = [0.0; CUE_DIM];
        }
        self.prev_any_active_cue = any_active_cue;
        any_open_cue = any_open_cue && self.open_cue_verb_mask != 0;

        // Classify all currently visible entities AND resolve contact twins in a single pass.
        self.entity_concepts_buf.clear();
        self.entity_twin_buf.clear();
        for e in &obs.entities {
            self.salience.observe_entity_bg(&e.features);
            let (cid, twin_id) =
                self.concepts
                    .classify_entity_and_twin(e, &self.salience, plasticity);
            self.entity_concepts_buf.push(cid);
            self.entity_twin_buf.push(twin_id);
        }
        let track_peers = self.config.enable_social_obs || self.config.enable_face_models;
        if track_peers {
            for (ei, e) in obs.entities.iter().enumerate() {
                if !e.is_agent || e.identity == 0 {
                    continue;
                }
                if self.config.enable_face_models && e.last_signal[0] > 0.05 {
                    self.record_recent_speaker(e.identity, obs.tick);
                }
                let step_opt = if e.last_verb != 255 {
                    self.infer_peer_step(obs, ei)
                } else {
                    None
                };
                self.record_peer_snapshot(e.identity, e.apparent_state, obs.tick, step_opt, self_proto);
            }
        }

        let needs = Self::need_weights(obs);
        let comfort = obs.feelings.comfort;
        let min_vital = obs.homeostasis[0].min(obs.homeostasis[1]).min(obs.homeostasis[2]);

        // --- SYSTEM 1: "Second Nature" Multi-Step Routines & 1-Step Crystallized Habits ---
        let mut chosen_idx: Option<usize> = None;
        self.running_routine_this_tick = None;
        self.routine_completing_this_tick = false;

        // 1A. Fast O(1) continuation of an active multi-step routine unless interrupted by surprise,
        // acute deficit without predicted relief, cue warning, or unavailable step.
        if let Some(ridx) = self.active_routine_idx {
            let mut keep_running = self.config.enable_habits
                && self.config.enable_routines
                && ridx < self.routines.len()
                && self.surprise_ema < 0.22
                && comfort > 0.22;
            if keep_running {
                let r = self.routines[ridx];
                let step_i = self.active_routine_step as usize;
                if step_i >= (r.len as usize) || step_i >= MAX_ROUTINE_STEPS {
                    keep_running = false;
                } else {
                    if min_vital < 0.35
                        && !self.routine_terminal_relieves_need(&r, self_proto, needs)
                    {
                        keep_running = false;
                    }
                    if keep_running {
                        let step = r.steps[step_i];
                        if let Some(oi) = self.find_matching_option(step, obs) {
                            let cue_warns = any_open_cue
                                && self.cue_modifier(step.verb, step.param_bucket, step.target_concept)
                                    < -0.12;
                            if !cue_warns {
                                chosen_idx = Some(oi);
                                self.habit_fires += 1;
                                self.routine_fires += 1;
                                self.running_routine_this_tick = Some(ridx);
                                self.active_routine_step += 1;
                                if self.active_routine_step >= r.len {
                                    self.routine_completing_this_tick = true;
                                }
                            } else {
                                keep_running = false;
                            }
                        } else {
                            keep_running = false;
                        }
                    }
                }
            }
            if !keep_running {
                self.active_routine_idx = None;
                self.active_routine_step = 0;
            }
        }

        // 1B. Trigger either a multi-step routine chunk or a 1-step crystallized habit when calm.
        if chosen_idx.is_none()
            && self.config.enable_habits
            && (self.strong_habit_verb_mask != 0
                || (self.config.enable_routines && self.has_ready_routine))
            && self.surprise_ema < 0.18
            && comfort > 0.25
        {
            let need_check = min_vital < 0.40;
            let mut best_habit: Option<(usize, f32)> = None;
            if self.strong_habit_verb_mask != 0 {
                for h in &self.habits {
                    if h.strength <= 0.52 {
                        continue;
                    }
                    if h.target_concept == 0 && h.self_proto != self_proto {
                        continue;
                    }
                    for (oi, opt) in obs.options.iter().enumerate() {
                        if h.verb != opt.verb {
                            continue;
                        }
                        let pb = Self::param_bucket(*opt);
                        if h.param_bucket != pb {
                            continue;
                        }
                        let t_cid = opt
                            .target_slot
                            .and_then(|s| self.entity_concepts_buf.get(s as usize).copied())
                            .unwrap_or(0);
                        if h.target_concept == t_cid {
                            if any_open_cue && self.cue_modifier(opt.verb, pb, t_cid) < -0.12 {
                                continue;
                            }
                            if need_check {
                                let h_key = ModelKey {
                                    self_proto,
                                    target_concept: t_cid,
                                    verb: opt.verb,
                                    param_bucket: pb,
                                };
                                let relieves_need = self
                                    .lookup_model(h_key)
                                    .map(|(m, _)| {
                                        Self::value_of_delta(
                                            m.pred_homeo_delta,
                                            m.pred_social_delta,
                                            needs,
                                        ) + m.delayed_bonus * 0.55
                                            > 0.02
                                    })
                                    .unwrap_or(false);
                                if !relieves_need {
                                    continue;
                                }
                            }
                            let tie = ((mix64(rng_seed ^ (oi as u64).wrapping_mul(31)) >> 48)
                                as f32)
                                * (1.0 / 65536.0)
                                * 0.02;
                            let score = h.strength + h.rigidity * 0.05 + tie;
                            if best_habit.map(|(_, bs)| score > bs).unwrap_or(true) {
                                best_habit = Some((oi, score));
                            }
                        }
                    }
                }
            }

            let mut best_routine: Option<(usize, usize, f32)> = None;
            if self.config.enable_routines && self.has_ready_routine {
                for (ri, r) in self.routines.iter().enumerate() {
                    if r.len < 2 || r.strength <= 0.45 || r.uses < 2 {
                        continue;
                    }
                    if r.trigger_self_proto != 0 && r.trigger_self_proto != self_proto {
                        continue;
                    }
                    let step0 = r.steps[0];
                    if let Some(oi) = self.find_matching_option(step0, obs) {
                        if any_open_cue
                            && self.cue_modifier(step0.verb, step0.param_bucket, step0.target_concept)
                                < -0.12
                        {
                            continue;
                        }
                        if need_check && !self.routine_terminal_relieves_need(r, self_proto, needs) {
                            continue;
                        }
                        let tie = ((mix64(rng_seed ^ (ri as u64).wrapping_mul(53)) >> 48) as f32)
                            * (1.0 / 65536.0)
                            * 0.02;
                        let score = r.strength + r.rigidity * 0.05 + tie;
                        if best_routine.map(|(_, _, bs)| score > bs).unwrap_or(true) {
                            best_routine = Some((ri, oi, score));
                        }
                    }
                }
            }

            match (best_routine, best_habit) {
                (Some((ri, roi, rscore)), Some((hoi, hscore))) => {
                    if rscore > hscore + 0.02 {
                        chosen_idx = Some(roi);
                        self.active_routine_idx = Some(ri);
                        self.active_routine_step = 1;
                        self.active_routine_start_homeo = obs.homeostasis;
                        self.running_routine_this_tick = Some(ri);
                        self.habit_fires += 1;
                        self.routine_fires += 1;
                    } else {
                        chosen_idx = Some(hoi);
                        self.habit_fires += 1;
                    }
                }
                (Some((ri, roi, _)), None) => {
                    chosen_idx = Some(roi);
                    self.active_routine_idx = Some(ri);
                    self.active_routine_step = 1;
                    self.active_routine_start_homeo = obs.homeostasis;
                    self.running_routine_this_tick = Some(ri);
                    self.habit_fires += 1;
                    self.routine_fires += 1;
                }
                (None, Some((hoi, _))) => {
                    chosen_idx = Some(hoi);
                    self.habit_fires += 1;
                }
                (None, None) => {}
            }
        }

        // --- SYSTEM 2: Deliberative World Model (Cached Multi-Hop Rollout + Episodic Caution + Gated Cues) ---
        if chosen_idx.is_none() {
            self.deliberate_fires += 1;
            self.populate_rollout_caches(self_proto, needs);

            // Exploration bonus rises with curiosity, surprise, and youth plasticity; drops with acute fear/injury.
            let injury_caution = (1.0 - (0.85 - obs.homeostasis[2]).max(0.0) * 1.4).clamp(0.22, 1.0);
            let curios_w = ((0.14
                + obs.feelings.curiosity * 0.22
                + self.surprise_ema * 0.35
                + plasticity * 0.14)
                * (1.0 - obs.feelings.fear * 0.55)
                * injury_caution)
                .clamp(0.03, 0.70);

            let mut best_score = f32::NEG_INFINITY;
            let mut best_oi = 0usize;
            let mut h = mix64(rng_seed ^ 0x517cc1b727220a95);
            let use_ep = self.has_episodes;

            for (oi, opt) in obs.options.iter().enumerate() {
                let target_slot_usize = opt.target_slot.map(|s| s as usize);
                let target_ent: Option<&PerceivedEntity> =
                    target_slot_usize.and_then(|s| obs.entities.get(s));
                let t_cid = target_slot_usize
                    .and_then(|s| self.entity_concepts_buf.get(s).copied())
                    .unwrap_or(0);
                let twin_id = target_slot_usize
                    .and_then(|s| self.entity_twin_buf.get(s).copied())
                    .unwrap_or(0);
                let pb = Self::param_bucket(*opt);
                let key = ModelKey {
                    self_proto,
                    target_concept: t_cid,
                    verb: opt.verb,
                    param_bucket: pb,
                };

                let mut pred_closer_opt: Option<f32> = None;
                let (imm_val, rollout_val, mut uncertainty) =
                    if let Some((m, is_exact)) = self.lookup_model(key) {
                        pred_closer_opt = Some(m.pred_closer);
                        let mut imm =
                            Self::value_of_delta(m.pred_homeo_delta, m.pred_social_delta, needs)
                                + m.delayed_bonus * 0.55;
                        let mut roll = 0.0f32;

                        // Multi-hop rollout A: self-state transition (O(1) cached, cycle-free).
                        if m.pred_next_self_proto != 0 && m.pred_next_self_proto != self_proto {
                            let next_v =
                                self.best_value_at_self_proto_cached(m.pred_next_self_proto);
                            roll = roll.max(0.55 * next_v);
                        }

                        // Multi-hop rollout B: distance transition toward/away from an entity concept (O(1) cached).
                        if twin_id != 0 {
                            if m.pred_closer > 0.04 {
                                let (best_pos, _) = self.best_value_at_concept_cached(twin_id);
                                roll = roll.max(0.68 * best_pos);
                            } else if m.pred_closer < -0.04 {
                                let (_, worst_neg) = self.best_value_at_concept_cached(twin_id);
                                roll = roll.max(0.55 * (-worst_neg));
                            }
                        }

                        // Multi-hop rollout C: object-transformation causality (O(1) cached).
                        if self.config.enable_spawn_causality
                            && m.pred_spawned_concept != 0
                            && m.spawn_conf >= 0.30
                        {
                            let (sp_pos, _) =
                                self.best_value_at_concept_cached(m.pred_spawned_concept);
                            if sp_pos > 0.02 {
                                roll = roll.max(0.62 * m.spawn_conf * sp_pos);
                            }
                        }

                        if use_ep && m.uses <= 1 {
                            if let Some(ent) = target_ent {
                                let (ep_val, ep_conf) = self.episodic_estimate(ent, opt.verb, needs);
                                if ep_conf > 0.0 {
                                    imm = imm * 0.60 + ep_val * ep_conf * 0.40;
                                }
                            }
                        }

                        let unc = if is_exact {
                            m.uncertainty / (1.0 + (m.uses as f32) * 0.25)
                        } else {
                            (m.uncertainty + 0.15).min(0.85)
                        };
                        (imm, roll, unc)
                    } else if use_ep {
                        if let Some(ent) = target_ent {
                            let (ep_val, ep_conf) = self.episodic_estimate(ent, opt.verb, needs);
                            if ep_conf > 0.0 {
                                let mut unc = (0.85 * (1.0 - 0.65 * ep_conf)).max(0.15);
                                if ep_val < -0.10 {
                                    unc *= 0.35;
                                }
                                (ep_val * ep_conf, 0.0, unc)
                            } else {
                                (0.0, 0.0, 0.85)
                            }
                        } else {
                            (0.0, 0.0, 0.85)
                        }
                    } else {
                        // Untried (self_proto, concept, verb): high epistemic uncertainty drives exploration.
                        (0.0, 0.0, 0.85)
                    };

                // Attenuate repeated exploration of targetless actions proven to be zero-effect self-loops
                // (especially under bodily deficit, unless the action predicts positive direct/delayed/rollout value).
                if t_cid == 0 && imm_val <= 0.01 && rollout_val <= 0.02 {
                    let sl_cnt = self.self_loop_count(opt.verb, pb);
                    if sl_cnt >= 2 {
                        let floor = if min_vital < 0.50 { 0.0 } else { 0.02 };
                        uncertainty = (uncertainty / (1.0 + 0.85 * (sl_cnt - 1) as f32)).max(floor);
                    }
                }

                // Individual face expectation adjustment (valence, harm/help, competence, signal reliability).
                let mut face_adj = 0.0f32;
                if let Some(ent) = target_ent {
                    if ent.is_agent && ent.identity != 0 {
                        if let Some(fm) = self.face_model(ent.identity) {
                            let comp_pull = plasticity * fm.observed_competence.max(0.0) * 0.14;
                            let sig_adj = if ent.last_signal[0] > 0.05 && fm.signal_obs >= 3 {
                                if fm.signal_reliability > 0.15 {
                                    fm.signal_reliability * 0.18
                                } else if fm.signal_reliability < -0.15 {
                                    fm.signal_reliability * 0.22
                                } else {
                                    0.0
                                }
                            } else {
                                0.0
                            };
                            if let Some(pc) = pred_closer_opt {
                                if pc > 0.04 {
                                    face_adj = fm.valence * 0.35 - fm.expected_harm_prob * 0.45
                                        + fm.expected_help_prob * 0.30
                                        + comp_pull
                                        + sig_adj;
                                } else if pc < -0.04 {
                                    face_adj = -fm.valence * 0.35 + fm.expected_harm_prob * 0.55
                                        - sig_adj * 0.5;
                                } else {
                                    face_adj = fm.valence * 0.15 - fm.expected_harm_prob * 0.25
                                        + sig_adj * 0.5;
                                }
                            } else {
                                face_adj = fm.valence * 0.12 - fm.expected_harm_prob * 0.20
                                    + comp_pull * 0.5
                                    + sig_adj * 0.5;
                            }
                        }
                    }
                }

                // Gated ambient cue adjustment (zero cost / zero bias when no reliable cue is active).
                let cue_adj = if any_open_cue {
                    self.cue_modifier(opt.verb, pb, t_cid)
                } else {
                    0.0
                };

                // Gentle inertial search persistence for targetless scene-shifting exploration.
                let momentum_adj = if self.config.enable_search_momentum
                    && self.search_ttl > 0
                    && t_cid == 0
                    && (opt.verb, pb) == self.search_action
                    && imm_val >= -0.02
                {
                    0.09
                } else {
                    0.0
                };

                h = mix64(h.wrapping_add(oi as u64 + 19));
                let noise = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32) * 0.06;
                let total_score = imm_val
                    + rollout_val
                    + face_adj
                    + cue_adj
                    + momentum_adj
                    + curios_w * uncertainty
                    + noise;
                if total_score > best_score {
                    best_score = total_score;
                    best_oi = oi;
                }
            }
            chosen_idx = Some(best_oi);
        }

        let oi = chosen_idx.unwrap_or(0).min(obs.options.len() - 1);
        let opt = obs.options[oi];
        let target_ent = opt.target_slot.and_then(|s| obs.entities.get(s as usize));
        let t_cid = opt
            .target_slot
            .and_then(|s| self.entity_concepts_buf.get(s as usize).copied())
            .unwrap_or(0);

        self.prev_homeo = obs.homeostasis;
        self.prev_closeness = obs.feelings.closeness;
        self.prev_self_feat = obs.self_features;
        self.prev_self_proto = self_proto;
        self.prev_age_ratio = obs.age_ratio;
        self.prev_key = ModelKey {
            self_proto,
            target_concept: t_cid,
            verb: opt.verb,
            param_bucket: Self::param_bucket(opt),
        };
        self.prev_target_feat = target_ent.map(|e| e.features);
        self.prev_target_is_agent = target_ent.map(|e| e.is_agent).unwrap_or(false);
        self.prev_target_band = target_ent.map(|e| dist_band(e.dist_norm)).unwrap_or(0);
        self.prev_target_handle = target_ent.map(|e| e.handle);
        self.prev_target_identity = target_ent.map(|e| e.identity).unwrap_or(0);
        self.prev_target_dist = target_ent.map(|e| e.dist_norm).unwrap_or(1.0);
        self.prev_near_len = 0;
        if self.config.enable_spawn_causality && t_cid != 0 && !self.prev_target_is_agent {
            let mut n = 0usize;
            for e in &obs.entities {
                if !e.is_agent && dist_band(e.dist_norm) <= 1 && n < self.prev_near_handles.len() {
                    self.prev_near_handles[n] = e.handle;
                    n += 1;
                }
            }
            self.prev_near_len = n as u8;
        }
        self.prev_scene_len = 0;
        if t_cid == 0 {
            let mut n = 0usize;
            for e in &obs.entities {
                if !e.is_agent && n < SCENE_TRACK_CAP {
                    self.prev_scene[n] = (e.handle, Self::pack_scene_rel(e));
                    n += 1;
                }
            }
            self.prev_scene_len = n as u8;
        }
        self.has_prev = true;

        oi
    }

    fn observe_outcome(&mut self, next: &UniversalObservation) {
        if !self.has_prev {
            return;
        }
        let plasticity = lifespan_plasticity(next.age_ratio);
        let delta = [
            next.homeostasis[0] - self.prev_homeo[0],
            next.homeostasis[1] - self.prev_homeo[1],
            next.homeostasis[2] - self.prev_homeo[2],
            next.homeostasis[3] - self.prev_homeo[3],
        ];
        let social_d = next.feelings.closeness - self.prev_closeness;
        let delta3 = [delta[0], delta[1], delta[2]];

        // 1. Update covariance-driven feature salience from realized bodily outcome.
        if let Some(ref feat) = self.prev_target_feat {
            self.salience
                .update_entity_from_delta(feat, delta3, plasticity, self.config.enable_salience);
            if delta[0].abs() + delta[1].abs() + delta[2].abs() >= 0.04 {
                self.episodes[self.episode_pos] = Episode {
                    valid: true,
                    is_agent: self.prev_target_is_agent,
                    dist_band: self.prev_target_band,
                    verb: self.prev_key.verb,
                    feat: *feat,
                    delta,
                };
                self.episode_pos = (self.episode_pos + 1) % MAX_EPISODES;
                self.has_episodes = true;
                self.refresh_episode_verb_mask();
            }
        }
        self.salience.update_self_from_delta(
            &self.prev_self_feat,
            delta3,
            plasticity,
            self.config.enable_salience,
        );

        // 2. Classify next self state & measure whether target moved closer/farther.
        let next_self_proto =
            self.concepts
                .classify_or_mint_self(&next.self_features, &self.salience, plasticity);
        let mut closer_delta = 0.0f32;
        if let Some(th) = self.prev_target_handle {
            if let Some(ent) = next.entities.iter().find(|e| e.handle == th) {
                closer_delta = (self.prev_target_dist - ent.dist_norm).clamp(-0.5, 0.5);
            }
        }

        // 2B. Object-transformation causality: detect newly spawned inanimate entity (novel handle)
        // or genuine same-handle physical transformation (feature shift > 0.04) after stationary action.
        let mut spawned_concept = 0u16;
        if self.config.enable_spawn_causality
            && self.prev_key.target_concept != 0
            && !self.prev_target_is_agent
            && closer_delta.abs() < 0.05
        {
            let prev_len = self.prev_near_len as usize;
            let prev_slice = &self.prev_near_handles[..prev_len];
            let mut best_band = 2u8;
            let mut best_idx: Option<usize> = None;
            for (ei, e) in next.entities.iter().enumerate() {
                if e.is_agent {
                    continue;
                }
                let band = dist_band(e.dist_norm);
                if band > 1 {
                    continue;
                }
                if !prev_slice.contains(&e.handle) && band < best_band {
                    best_band = band;
                    best_idx = Some(ei);
                    if band == 0 {
                        break;
                    }
                }
            }
            if let Some(ei) = best_idx {
                let ent = &next.entities[ei];
                let cid = if best_band == 0 {
                    self.concepts
                        .classify_or_mint_entity(ent, &self.salience, plasticity)
                } else {
                    self.concepts
                        .lookup_contact_twin(ent, &self.salience)
                        .unwrap_or_else(|| {
                            self.concepts
                                .classify_or_mint_entity(ent, &self.salience, plasticity)
                        })
                };
                if cid != self.prev_key.target_concept {
                    spawned_concept = cid;
                }
            } else if let (Some(th), Some(ref prev_f)) =
                (self.prev_target_handle, self.prev_target_feat)
            {
                if let Some(ent) = next.entities.iter().find(|e| e.handle == th && !e.is_agent) {
                    if dist_band(ent.dist_norm) <= 1
                        && self.salience.entity_dist_sq(prev_f, &ent.features) > 0.04
                    {
                        let cid = self
                            .concepts
                            .classify_or_mint_entity(ent, &self.salience, plasticity);
                        if cid != self.prev_key.target_concept {
                            spawned_concept = cid;
                        }
                    }
                }
            }
        }

        // 3. Update face expectation models & detect social expectation violation.
        let mut face_surprise = 0.0f32;
        if next.last_contact_harm_id != 0 {
            let v = self.record_face_contact(next.last_contact_harm_id, next.tick, -0.55, true, false);
            face_surprise = face_surprise.max(v);
        }
        if next.last_contact_help_id != 0 {
            let v = self.record_face_contact(next.last_contact_help_id, next.tick, 0.50, false, true);
            face_surprise = face_surprise.max(v);
        }
        let body_net = delta[0] * 2.2 + delta[1] * 1.6 + delta[2] * 2.5;
        if body_net.abs() > 0.02 {
            for e in &next.entities {
                if e.is_agent && e.identity != 0 && e.dist_norm <= 0.35 {
                    let v = self.record_face_contact(
                        e.identity,
                        next.tick,
                        body_net.clamp(-0.5, 0.5),
                        false,
                        false,
                    );
                    face_surprise = face_surprise.max(v);
                }
            }
        }

        // 4. Update System 2 forward model & surprise EMA (same units: direct model prediction error).
        let (model_err, prev_uses, baseline_pred) = self.update_model(
            self.prev_key,
            delta,
            social_d,
            next_self_proto,
            closer_delta,
            spawned_concept,
            plasticity,
        );
        // Outcome-driven concept splitting when a subtype near a cluster edge yields sharply conflicting outcome.
        if prev_uses >= 3 && model_err > 0.45 && self.prev_key.target_concept != 0 {
            if let Some(feat) = self.prev_target_feat {
                let far_from_center = self
                    .concepts
                    .entity_center(self.prev_key.target_concept)
                    .map(|c| self.salience.entity_dist_sq(&feat, c) > 0.03)
                    .unwrap_or(false);
                if far_from_center {
                    let new_cid = self.concepts.mint_split_entity(
                        feat,
                        self.prev_target_is_agent,
                        self.prev_target_band,
                    );
                    let mut split_key = self.prev_key;
                    split_key.target_concept = new_cid;
                    let _ = self.update_model(
                        split_key,
                        delta,
                        social_d,
                        next_self_proto,
                        closer_delta,
                        spawned_concept,
                        plasticity,
                    );
                }
            }
        }

        let realized_val = Self::neutral_net_delta(delta, social_d);
        let step_surprise = model_err.max(face_surprise).min(1.5);
        // Fast upward spike when expectations break; smooth calm decay when predictions hold.
        if step_surprise > self.surprise_ema {
            self.surprise_ema = (self.surprise_ema * 0.55 + step_surprise * 0.45).min(1.0);
        } else {
            self.surprise_ema = (self.surprise_ema * 0.85 + step_surprise * 0.15).max(0.0);
        }

        // Update per-speaker signal reliability for any recent visible vocalizers.
        if self.config.enable_face_models && realized_val.abs() >= 0.06 {
            let speakers = self.recent_speakers;
            for (sid, stick) in speakers {
                if sid != 0 && next.tick.saturating_sub(stick) <= 3 {
                    self.record_face_signal_outcome(sid, next.tick, realized_val);
                }
            }
        }

        // Update targetless self-loop & optic-flow search-persistence tracker.
        if self.prev_key.target_concept == 0 {
            let (scene_shifted, scene_mix) = self.scene_shifted_from_prev(&next.entities);
            if next_self_proto == self.prev_self_proto && !scene_shifted && realized_val <= 0.01 {
                self.record_self_loop(self.prev_key.verb, self.prev_key.param_bucket);
                if (self.prev_key.verb, self.prev_key.param_bucket) == self.search_action {
                    self.search_ttl = 0;
                }
            } else {
                self.reset_self_loop(self.prev_key.verb, self.prev_key.param_bucket);
                if scene_shifted
                    && next_self_proto == self.prev_self_proto
                    && realized_val.abs() <= 0.04
                {
                    let act = (self.prev_key.verb, self.prev_key.param_bucket);
                    if act != self.search_action || self.search_ttl == 0 {
                        self.search_action = act;
                        self.search_ttl = 5 + ((next.tick ^ scene_mix) % 6) as u8;
                    } else {
                        self.search_ttl = self.search_ttl.saturating_sub(1);
                    }
                } else {
                    self.search_ttl = 0;
                }
            }
        } else {
            self.search_ttl = 0;
        }

        // Update decoupled ambient cue statistics and decay/latch working-memory echo.
        if self.config.enable_cue_stream {
            self.update_cue_stats(
                self.prev_key,
                realized_val,
                baseline_pred,
                prev_uses,
                plasticity,
            );
            for c in 0..CUE_DIM {
                self.cue_echo[c] = (self.cue_echo[c] * 0.60).max(next.ambient_cues[c]);
            }
        }

        // 5. Update System 1 "Second Nature" 1-step habits & active multi-step routine outcome.
        self.update_habit(self.prev_key, realized_val, plasticity);

        let ran_r = self.running_routine_this_tick.take();
        let completing_r = self.routine_completing_this_tick;
        self.routine_completing_this_tick = false;
        if let Some(ridx) = ran_r {
            if ridx < self.routines.len() {
                if realized_val < -0.10 {
                    // Unexpected painful shock mid-routine: abort immediately and erode (resisted by rigidity).
                    self.active_routine_idx = None;
                    self.active_routine_step = 0;
                    let r = &mut self.routines[ridx];
                    let erode =
                        (plasticity * 0.55 + (-realized_val).min(0.8) * 0.30) / (1.0 + r.rigidity);
                    r.strength = (r.strength - erode).max(0.0);
                    r.rigidity = (r.rigidity - plasticity * 0.35).max(0.0);
                    if r.strength <= 0.02 {
                        self.routines.swap_remove(ridx);
                        self.forgotten_models_habits += 1;
                    }
                    self.refresh_ready_routine_flag();
                } else if completing_r {
                    let cum_delta = [
                        next.homeostasis[0] - self.active_routine_start_homeo[0],
                        next.homeostasis[1] - self.active_routine_start_homeo[1],
                        next.homeostasis[2] - self.active_routine_start_homeo[2],
                        next.homeostasis[3] - self.active_routine_start_homeo[3],
                    ];
                    let cum_val = Self::neutral_net_delta(cum_delta, social_d);
                    self.active_routine_idx = None;
                    self.active_routine_step = 0;
                    let mut eroded = false;
                    {
                        let r = &mut self.routines[ridx];
                        if cum_val > 0.04 {
                            let gain = (cum_val * 0.38).clamp(0.04, 0.24);
                            r.strength = (r.strength + plasticity * gain).min(1.0);
                            r.rigidity = (r.rigidity + 0.07).min(3.0);
                            r.mean_payoff = r.mean_payoff * 0.75 + cum_val * 0.25;
                            r.freshness = (r.freshness + 0.20).min(1.0);
                        } else if cum_val < -0.02 {
                            let erode =
                                (plasticity * 0.45 + (-cum_val).min(0.8) * 0.25) / (1.0 + r.rigidity);
                            r.strength = (r.strength - erode).max(0.0);
                            r.rigidity = (r.rigidity - plasticity * 0.30).max(0.0);
                            if r.strength <= 0.02 {
                                self.routines.swap_remove(ridx);
                                self.forgotten_models_habits += 1;
                            }
                            eroded = true;
                        }
                    }
                    if eroded {
                        self.refresh_ready_routine_flag();
                    }
                }
            } else {
                self.active_routine_idx = None;
                self.active_routine_step = 0;
            }
        }

        // 5B. Progressively compress recurring rewarded 2..=4 step sequences into routine chunks.
        self.extract_routines_from_trace(self.prev_key, realized_val, plasticity);

        // 6. Eligibility trace: propagate substantial delayed gains/pains up to 10 steps back
        // without corrupting the 1-step forward prediction of repeated actions.
        if realized_val > 0.08 || realized_val < -0.08 {
            for back in 1..=TRACE_LEN {
                let tidx = (self.trace_pos + TRACE_LEN - back) % TRACE_LEN;
                let step = self.trace[tidx];
                if !step.valid {
                    break;
                }
                let disc = 0.72f32.powi(back as i32) * 0.35;
                if disc < 0.02 {
                    break;
                }
                if step.key != self.prev_key {
                    self.apply_delayed_credit(step.key, realized_val * disc, plasticity);
                    if back <= 2 && self.cue_verb_mask != 0 {
                        let cue_disc = if back == 1 { 0.65 } else { 0.40 };
                        self.update_cue_delayed(
                            step.key,
                            step.active_cue_mask,
                            step.realized_val,
                            realized_val * cue_disc,
                            plasticity,
                        );
                    }
                    if realized_val > 0.08 && step.key.target_concept == 0 {
                        self.reset_self_loop(step.key.verb, step.key.param_bucket);
                    }
                    if realized_val > 0.10 && back <= 3 {
                        self.update_habit(step.key, realized_val * disc, plasticity * 0.5);
                    }
                }
            }
        }
        let mut active_cue_mask = 0u8;
        if self.config.enable_cue_stream && self.prev_any_active_cue {
            for c in 0..CUE_DIM {
                if self.prev_active_cues[c] >= 0.25 {
                    active_cue_mask |= 1u8 << c;
                }
            }
        }
        self.trace[self.trace_pos] = TraceStep {
            key: self.prev_key,
            realized_val,
            active_cue_mask,
            valid: true,
        };
        self.trace_pos = (self.trace_pos + 1) % TRACE_LEN;

        // 7. Observational learning & competence tracking from visible peers.
        self.observe_other_agents(next, next_self_proto, plasticity);

        // 8. Periodic Mill-Principle freshness decay, concept re-clustering & forgetting.
        self.ticks_since_decay += 1;
        if self.ticks_since_decay >= 32 {
            self.periodic_decay(next.tick);
        }
    }

    fn telemetry(&self) -> UniversalMindTelemetry {
        let faces_known = self.faces.iter().filter(|f| f.identity != 0).count();
        let active_gated_cues = self.cue_gate.iter().filter(|&&g| g > 0.10).count();
        let spawn_links_active = self
            .models
            .iter()
            .filter(|m| m.pred_spawned_concept != 0 && m.spawn_conf >= 0.25)
            .count();
        UniversalMindTelemetry {
            concepts_active: self.concepts.entities.len(),
            self_protos_active: self.concepts.self_protos.len(),
            models_active: self.models.len(),
            habits_active: self.habits.len(),
            routines_active: self.routines.len(),
            spawn_links_active,
            active_gated_cues,
            faces_known,
            habit_fires: self.habit_fires,
            routine_fires: self.routine_fires,
            deliberate_fires: self.deliberate_fires,
            social_priors_seeded: self.social_priors_seeded,
            social_routines_seeded: self.social_routines_seeded,
            surprise_ema: self.surprise_ema,
            top_salient_dims: self.salience.top_entity_dims(),
            forgotten_total: self.concepts.forgotten_concepts + self.forgotten_models_habits,
        }
    }

    fn salience_weights(&self) -> &[f32; ENTITY_FEAT_DIM] {
        &self.salience.w_entity
    }

    fn audit_face_valence(&self, identity: u64) -> Option<f32> {
        self.face_model(identity).map(|f| f.valence)
    }

    fn audit_face_competence(&self, identity: u64) -> Option<f32> {
        self.face_model(identity).map(|f| f.observed_competence)
    }

    fn audit_face_signal_reliability(&self, identity: u64) -> Option<f32> {
        self.face_model(identity).map(|f| f.signal_reliability)
    }

    fn audit_faces(&self, out: &mut Vec<(u64, f32)>) {
        out.clear();
        for f in &self.faces {
            if f.identity != 0 {
                out.push((f.identity, f.valence));
            }
        }
    }
}
