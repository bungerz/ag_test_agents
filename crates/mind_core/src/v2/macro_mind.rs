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

use crate::v2::concepts::{
    dist_band, Change, ConceptSpace, FeatureSalience, RunningMean, SAME_KIND,
};
use crate::v2::cues::{ActionKind, CueSense, CUE_DISLIKED, CUE_LIKED};
use crate::v2::results::Results;
use crate::v2::routines::Routines;
use crate::v2::protocol::{
    mix64, ActionOption, PerceivedEntity, UniversalMind, UniversalMindTelemetry,
    UniversalObservation, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
};

pub const MAX_MODELS: usize = 192;
pub const MAX_HABITS: usize = 96;
pub const MAX_FACES: usize = 16;
const MAX_EPISODES: usize = 24;
const TRACE_LEN: usize = 10;
/// Situation of a memory that pools every situation. Real situations are numbered from 1.
const ANYWHERE: u16 = 0;
/// A remembered person calls up a feeling once their valence is beyond this.
const FELT: f32 = 0.08;
/// A tick that turned out this differently from what was expected interrupts a skill.
const STARTLING: f32 = 0.25;
/// A step of a skill that is known to go this much worse here than elsewhere stops the skill.
const MUCH_WORSE: f32 = 0.10;
/// How much later consequences count next to immediate ones.
const LATER_WEIGHT: f32 = 0.55;
/// How much of what could be done with a thing counts while it is still to come within reach.
const NEXT_STEP: f32 = 0.68;
/// The usual proportion of needs.
const USUAL_NEEDS: Change = [2.2, 1.6, 2.5, 0.35, 0.10];
const MODEL_HASH_CAP: usize = 512;
const MODEL_HASH_MASK: usize = MODEL_HASH_CAP - 1;
const VAL_CACHE_CAP: usize = 128;
const VAL_CACHE_MASK: usize = VAL_CACHE_CAP - 1;
const SELF_VAL_CACHE_CAP: usize = 64;
const SELF_VAL_CACHE_MASK: usize = SELF_VAL_CACHE_CAP - 1;

/// Feature toggles for matched-seed scientific ablations.
#[derive(Clone, Copy, Debug)]
pub struct MacroMindConfig {
    pub enable_habits: bool,
    pub enable_social_obs: bool,
    pub enable_face_models: bool,
    pub enable_salience: bool,
    pub enable_routines: bool,
    /// A gain counts only as far as the body still lacks something.
    pub enable_satiety: bool,
    /// One is drawn to what one is unsure of only as far as trying has been teaching something,
    /// and wavers only as long as one is unsure.
    pub enable_learned_doubt: bool,
    /// Effort is felt at full strength too, unless a need presses, and comfort makes nobody curious.
    pub enable_felt_effort: bool,
    /// One notices what a deed does to the things around, and counts on it.
    pub enable_results: bool,
}

impl Default for MacroMindConfig {
    fn default() -> Self {
        Self {
            enable_habits: true,
            enable_social_obs: true,
            enable_face_models: true,
            enable_salience: true,
            enable_routines: true,
            enable_satiety: true,
            enable_learned_doubt: true,
            enable_felt_effort: true,
            enable_results: true,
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

impl ModelKey {
    /// The same action, whatever the situation.
    #[inline]
    fn anywhere(&self) -> Self {
        Self { self_proto: ANYWHERE, ..*self }
    }

    #[inline]
    fn kind(&self) -> ActionKind {
        ActionKind {
            target_concept: self.target_concept,
            verb: self.verb,
            param_bucket: self.param_bucket,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct CausalEntry {
    key: ModelKey,
    pred_homeo_delta: [f32; 4],
    pred_social_delta: f32,
    /// What followed this action within a few ticks (kept apart from the 1-step prediction).
    later: RunningMean,
    /// How much better that is than what usually follows in the same situation.
    beyond_usual: Change,
    /// What usually follows there.
    usual: Change,
    pred_next_self_proto: u16,
    /// Positive when this action moved closer to the target entity, negative when farther.
    pred_closer: f32,
    uncertainty: f32,
    /// Times this mind did it itself. 0 = only seen in someone else.
    uses: u32,
    /// How good it looked for the person who was watched. Counts only until the first own try.
    seen_gain: f32,
    freshness: f32,
}

/// The body as it weighs what could happen to it.
#[derive(Clone, Copy, Debug)]
struct Body {
    /// How much each change matters now.
    needs: Change,
    /// How much a change that comes later matters.
    needs_later: Change,
    /// How much of each there is still room for. A full body gains nothing more.
    lacks: Change,
}

impl Body {
    /// What a change at once is worth.
    #[inline]
    fn worth(&self, delta: &[f32; 4]) -> f32 {
        (0..4).map(|k| delta[k].min(self.lacks[k]) * self.needs[k]).sum()
    }

    /// What a change at once is worth together with what comes later beyond the usual. A usual
    /// gain that a full body could not use anyway is no loss when it does not come.
    #[inline]
    fn worth_both(&self, now: &Change, later: &Change, usual: &Change) -> f32 {
        let mut sum = 0.0;
        for k in 0..5 {
            let now = now[k].min(self.lacks[k]);
            let room = self.lacks[k] - now.max(0.0);
            let usual = usual[k] * LATER_WEIGHT;
            let later = (usual + later[k] * LATER_WEIGHT).min(room) - usual.min(room);
            sum += now * self.needs[k] + later * self.needs_later[k];
        }
        sum
    }
}

impl CausalEntry {
    /// How far what happened is from what was expected.
    #[inline]
    fn misfit(&self, delta: &[f32; 4]) -> f32 {
        (0..4).map(|k| (delta[k] - self.pred_homeo_delta[k]).abs() * USUAL_NEEDS[k]).sum()
    }

    /// What this action is worth to this body.
    #[inline]
    fn value(&self, body: &Body) -> f32 {
        let [e, w, i, s] = self.pred_homeo_delta;
        body.worth_both(&[e, w, i, s, self.pred_social_delta], &self.beyond_usual, &self.usual)
            + if self.uses == 0 { self.seen_gain } else { 0.0 }
    }
}

const NOTHING: Change = [0.0; 5];

/// Everyone is born expecting a lot from trying something new.
const BORN_OPEN: f32 = 0.85;
/// Kinds of action told apart when it comes to how surprising new things are.
const DEEDS: usize = 16;

/// How wrong one usually is about a kind of action. What one is born with counts as one
/// experience.
#[derive(Clone, Copy, Debug)]
struct Wrongness {
    wrong: f32,
    n: u32,
}

impl Wrongness {
    const fn born(wrong: f32) -> Self {
        Self { wrong, n: 1 }
    }

    fn learn(&mut self, wrong: f32, slowest: f32) {
        self.n = self.n.saturating_add(1);
        self.wrong += (wrong.min(1.0) - self.wrong) * (1.0 / self.n as f32).max(slowest);
    }
}

#[inline]
fn minus(a: &Change, b: &Change) -> Change {
    std::array::from_fn(|k| a[k] - b[k])
}

/// Doubt after having been this wrong.
#[inline]
fn less_or_more_sure(doubt: f32, wrong: f32) -> f32 {
    (doubt * 0.72 + wrong.clamp(0.0, 1.0) * 0.28).clamp(0.02, 1.0)
}

/// Overall value of a change, for a body that needs everything in the usual proportion.
#[inline]
fn overall(c: &Change) -> f32 {
    c.iter().zip(USUAL_NEEDS).map(|(c, n)| c * n).sum()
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

/// What one remembered person has brought so far. Only a memory and a feeling:
/// what to do about that person is never decided here.
#[derive(Clone, Copy, Debug, Default)]
struct FaceModel {
    identity: u64,
    valence: f32,
    expected_help_prob: f32,
    encounters: u16,
    last_seen_tick: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct TraceStep {
    key: ModelKey,
    valid: bool,
    /// What has followed this step so far, later ticks counting less.
    followed_by: Change,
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
    concept_val_cache: [(u32, u16, f32, f32); VAL_CACHE_CAP],
    self_val_cache: [(u32, u16, f32); SELF_VAL_CACHE_CAP],
    val_cache_gen: u32,
    habits: Vec<HabitEntry>,
    faces: [FaceModel; MAX_FACES],
    cues: CueSense,
    results: Results,
    routines: Routines,
    /// Recent visible peer apparent_state snapshots `(identity, state, tick)` for delta-grounded learning.
    peer_prev_state: [(u64, f32, u64); 8],
    peer_prev_pos: usize,
    episodes: [Episode; MAX_EPISODES],
    episode_pos: usize,
    has_episodes: bool,
    trace: [TraceStep; TRACE_LEN],
    trace_pos: usize,
    /// How wrong one usually is about things one does not know yet, and about things one does
    /// know, for each kind of action. The difference is what getting to know them teaches.
    unknown: [Wrongness; DEEDS],
    known: [Wrongness; DEEDS],
    /// What usually follows within a few ticks, whatever one does and wherever one is.
    usual_later: RunningMean,
    // Previous tick snapshot for honest causal learning
    has_prev: bool,
    prev_homeo: [f32; 4],
    prev_closeness: f32,
    prev_self_feat: [f32; SELF_FEAT_DIM],
    prev_self_proto: u16,
    prev_age_ratio: f32,
    prev_key: ModelKey,
    /// Cues that were there when the action was chosen.
    prev_cues: u32,
    /// The action as a step of a skill.
    prev_step: ActionKind,
    prev_target_feat: Option<[f32; ENTITY_FEAT_DIM]>,
    prev_target_is_agent: bool,
    prev_target_band: u8,
    prev_target_handle: Option<usize>,
    prev_target_identity: u64,
    prev_target_dist: f32,
    /// Everything that was in view when the action was chosen.
    prev_in_view: Vec<(bool, usize)>,
    // Cognitive state & telemetry
    surprise_ema: f32,
    last_surprise: f32,
    habit_fires: u64,
    routine_fires: u64,
    deliberate_fires: u64,
    social_priors_seeded: u64,
    forgotten_models_habits: u64,
    ticks_since_decay: u32,
    /// Scratch buffers reused across ticks (zero steady-state allocs).
    entity_concepts_buf: Vec<u16>,
    entity_twin_buf: Vec<u16>,
    remap_buf: Vec<(u16, u16)>,
    came_buf: Vec<u16>,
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
            concept_val_cache: [(0, 0, 0.0, 0.0); VAL_CACHE_CAP],
            self_val_cache: [(0, 0, 0.0); SELF_VAL_CACHE_CAP],
            val_cache_gen: 0,
            habits: Vec::with_capacity(MAX_HABITS),
            faces: [FaceModel::default(); MAX_FACES],
            cues: CueSense::default(),
            results: Results::default(),
            routines: Routines::default(),
            peer_prev_state: [(0, 0.0, 0); 8],
            peer_prev_pos: 0,
            episodes: [Episode::default(); MAX_EPISODES],
            episode_pos: 0,
            has_episodes: false,
            trace: [TraceStep::default(); TRACE_LEN],
            trace_pos: 0,
            unknown: [Wrongness::born(BORN_OPEN); DEEDS],
            known: [Wrongness::born(0.0); DEEDS],
            usual_later: RunningMean::default(),
            has_prev: false,
            prev_homeo: [0.0; 4],
            prev_closeness: 0.0,
            prev_self_feat: [0.0; SELF_FEAT_DIM],
            prev_self_proto: 0,
            prev_age_ratio: 0.0,
            prev_key: ModelKey::default(),
            prev_cues: 0,
            prev_step: ActionKind::default(),
            prev_target_feat: None,
            prev_target_is_agent: false,
            prev_target_band: 0,
            prev_target_handle: None,
            prev_target_identity: 0,
            prev_target_dist: 1.0,
            prev_in_view: Vec::with_capacity(32),
            surprise_ema: 0.12,
            last_surprise: 0.0,
            habit_fires: 0,
            routine_fires: 0,
            deliberate_fires: 0,
            social_priors_seeded: 0,
            forgotten_models_habits: 0,
            ticks_since_decay: 0,
            entity_concepts_buf: Vec::with_capacity(32),
            entity_twin_buf: Vec::with_capacity(32),
            remap_buf: Vec::with_capacity(8),
            came_buf: Vec::with_capacity(8),
        }
    }

    #[inline]
    fn body_of(&self, obs: &UniversalObservation) -> Body {
        let e = obs.homeostasis[0];
        let w = obs.homeostasis[1];
        let i = obs.homeostasis[2];
        let s = obs.homeostasis[3];
        let we = (1.0 - e).powf(1.3) * 2.4 + 0.25;
        let ww = (1.0 - w).powf(1.3) * 2.1 + 0.15;
        let wi = (1.0 - i).powf(1.4) * 2.6 + 0.25;
        let mut ws = (1.0 - s).powf(1.5) * 0.7;
        let bodily_ok = ((e - 0.50) * 2.2).clamp(0.0, 1.0)
            * ((w - 0.45) * 2.2).clamp(0.0, 1.0)
            * ((i - 0.65) * 3.0).clamp(0.0, 1.0);
        // Effort is always felt, but a pressing need drowns it, as pain drowns tiredness.
        if self.config.enable_felt_effort {
            ws += USUAL_NEEDS[3] * bodily_ok;
        }
        let w_soc = (1.0 - obs.feelings.closeness).max(0.0) * 0.12 * bodily_ok;
        let needs = [we, ww, wi, ws, w_soc];
        if self.config.enable_satiety {
            let h = &obs.homeostasis;
            let lacks = [1.0 - h[0], 1.0 - h[1], 1.0 - h[2], 1.0 - h[3], f32::INFINITY];
            Body { needs, needs_later: needs, lacks }
        } else {
            Body { needs, needs_later: USUAL_NEEDS, lacks: [f32::INFINITY; 5] }
        }
    }

    #[inline]
    fn neutral_net_delta(delta: [f32; 4], social_d: f32) -> f32 {
        overall(&[delta[0], delta[1], delta[2], delta[3], social_d])
    }

    #[inline]
    fn face_model(&self, identity: u64) -> Option<&FaceModel> {
        if !self.config.enable_face_models || identity == 0 {
            return None;
        }
        self.faces.iter().find(|f| f.identity == identity)
    }

    /// The feeling that meeting this person calls up, as a cue.
    #[inline]
    fn feeling_about(&self, person: &PerceivedEntity) -> u32 {
        if !person.is_agent {
            return 0;
        }
        match self.face_model(person.identity).map_or(0.0, |f| f.valence) {
            v if v < -FELT => CUE_DISLIKED,
            v if v > FELT => CUE_LIKED,
            _ => 0,
        }
    }

    /// What the cues at hand add to or take from the worth of an action.
    #[inline]
    fn value_of_cues(
        &self,
        kind: ActionKind,
        cues: u32,
        target: Option<&PerceivedEntity>,
        body: &Body,
    ) -> f32 {
        if self.cues.meaningful() == 0 {
            return 0.0;
        }
        let at_hand = cues | target.map_or(0, |e| self.feeling_about(e));
        self.cues.shift(kind, at_hand).map_or(0.0, |s| body.worth(&s))
    }

    fn record_face_contact(&mut self, identity: u64, tick: u64, delta_v: f32, is_harm: bool, is_help: bool) -> f32 {
        if !self.config.enable_face_models || identity == 0 {
            return 0.0;
        }
        let mut expectation_violation = 0.0f32;
        if let Some(f) = self.faces.iter_mut().find(|f| f.identity == identity) {
            // Expectation violation: harmed by someone with positive valence / expected help.
            if is_harm && (f.valence > 0.05 || f.expected_help_prob > 0.25) {
                expectation_violation = (f.valence.max(0.0) + f.expected_help_prob).min(1.0);
            }
            let alpha = if is_harm || is_help { 0.45 } else { 0.16 };
            f.valence = (f.valence * (1.0 - alpha) + delta_v * alpha).clamp(-1.0, 1.0);
            if is_help {
                f.expected_help_prob = (f.expected_help_prob * 0.65 + 0.35).clamp(0.0, 1.0);
            } else {
                f.expected_help_prob *= 0.97;
            }
            f.encounters = f.encounters.saturating_add(1);
            f.last_seen_tick = tick;
            return expectation_violation;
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
            valence: (delta_v * 0.5).clamp(-1.0, 1.0),
            expected_help_prob: if is_help { 0.45 } else { 0.0 },
            encounters: 1,
            last_seen_tick: tick,
        };
        0.0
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

    fn rebuild_model_indices(&mut self) {
        self.model_exact_idx.fill(u16::MAX);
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

    /// What is known about an action here, or else what it has done anywhere.
    /// The flag says whether it is known for this very situation.
    #[inline]
    fn lookup_model(&self, key: ModelKey) -> Option<(&CausalEntry, bool)> {
        if let Some(ci) = self.find_model_exact_idx(key) {
            return Some((&self.models[ci], true));
        }
        self.find_model_exact_idx(key.anywhere()).map(|ci| (&self.models[ci], false))
    }

    /// Populates both rollout value caches in a single linear pass over `self.models` per decision.
    /// What could be done in another situation counts only for things that are really around.
    fn populate_rollout_caches(&mut self, body: &Body) {
        self.val_cache_gen = self.val_cache_gen.wrapping_add(1);
        if self.val_cache_gen == 0 {
            self.concept_val_cache.fill((0, 0, 0.0, 0.0));
            self.self_val_cache.fill((0, 0, 0.0));
            self.val_cache_gen = 1;
        }
        let gen = self.val_cache_gen;
        let around = &self.entity_concepts_buf;
        let bits = |bits: u64, concept: &u16| bits | 1 << (concept & 63);
        let maybe_around = around.iter().fold(0, bits);
        // Only what will be asked about is worth thinking about.
        let asked = self.entity_twin_buf.iter().chain(self.results.kinds()).fold(0, bits);
        for m in &self.models {
            let tc = m.key.target_concept;
            let sp = m.key.self_proto;
            let possible =
                tc == 0 || (maybe_around >> (tc & 63) & 1 == 1 && around.contains(&tc));
            let asked_about = tc != 0 && asked >> (tc & 63) & 1 == 1;
            if !asked_about && (sp == 0 || !possible) {
                continue;
            }
            let v = m.value(body);
            if asked_about {
                let mut slot = (tc as usize).wrapping_mul(31) & VAL_CACHE_MASK;
                for _ in 0..VAL_CACHE_CAP {
                    let entry = &mut self.concept_val_cache[slot];
                    if entry.0 != gen {
                        *entry = (gen, tc, v.max(0.0), v.min(0.0));
                        break;
                    }
                    if entry.1 == tc {
                        if v > entry.2 {
                            entry.2 = v;
                        }
                        if v < entry.3 {
                            entry.3 = v;
                        }
                        break;
                    }
                    slot = (slot + 1) & VAL_CACHE_MASK;
                }
            }
            if sp != 0 && possible {
                let mut slot = (sp as usize).wrapping_mul(17) & SELF_VAL_CACHE_MASK;
                for _ in 0..SELF_VAL_CACHE_CAP {
                    let entry = &mut self.self_val_cache[slot];
                    if entry.0 != gen {
                        *entry = (gen, sp, v.max(0.0));
                        break;
                    }
                    if entry.1 == sp {
                        if v > entry.2 {
                            entry.2 = v;
                        }
                        break;
                    }
                    slot = (slot + 1) & SELF_VAL_CACHE_MASK;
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
        body: &Body,
    ) -> (f32, f32) {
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
                w_val += w * body.worth(&ep.delta);
                w_sum += w;
            }
        }
        if w_sum > 0.12 {
            (w_val / w_sum, (w_sum / (w_sum + 0.45)).min(0.88))
        } else {
            (0.0, 0.0)
        }
    }

    /// How wrong one expects to be about an action never done here: as much as one is about it
    /// elsewhere, or about anything new if it was never done at all.
    #[inline]
    fn doubt_about_new(&self, key: ModelKey) -> f32 {
        self.find_model_exact_idx(key.anywhere())
            .map(|ci| &self.models[ci])
            .filter(|m| m.uses > 0)
            .map_or(self.unknown[key.verb as usize % DEEDS].wrong, |m| m.uncertainty)
    }

    /// The part of a doubt that trying would take away. One stays as wrong as one is about
    /// things one knows: that much is luck, and trying teaches nothing about it.
    #[inline]
    fn teachable(&self, doubt: f32, verb: u8) -> f32 {
        (doubt - self.known[verb as usize % DEEDS].wrong).max(0.0)
    }

    /// How wrong one was about an action never done here before, and the doubt that remains.
    fn first_time(&mut self, key: ModelKey, delta: &[f32; 4], plasticity: f32) -> (f32, f32) {
        let doubt = self.doubt_about_new(key);
        let wrong = match self.find_model_exact_idx(key.anywhere()) {
            Some(ci) if self.models[ci].uses > 0 => self.models[ci].misfit(delta),
            _ => CausalEntry::default().misfit(delta),
        };
        if key == key.anywhere() {
            self.unknown[key.verb as usize % DEEDS].learn(wrong, 0.03 + 0.05 * plasticity);
        }
        (wrong, less_or_more_sure(doubt, wrong))
    }

    fn update_model(
        &mut self,
        key: ModelKey,
        delta: [f32; 4],
        social_d: f32,
        next_self_proto: u16,
        closer_delta: f32,
        plasticity: f32,
    ) -> (f32, u32) {
        let lr_base = 0.14 + 0.34 * plasticity;
        let found = self.find_model_exact_idx(key);
        let done_before = found.is_some_and(|ci| self.models[ci].uses > 0);
        // How surprising a first time is, and how much doubt it leaves.
        let (novel, doubt) = if done_before {
            (0.0, 0.0)
        } else if self.config.enable_learned_doubt {
            self.first_time(key, &delta, plasticity)
        } else {
            (Self::neutral_net_delta(delta, social_d).abs().clamp(0.05, 0.50), 0.45)
        };
        let novel = (novel, 0);
        if let Some(ci) = found {
            if !done_before {
                let m = &mut self.models[ci];
                m.pred_homeo_delta = delta;
                m.pred_social_delta = social_d;
                m.pred_next_self_proto = next_self_proto;
                m.pred_closer = closer_delta;
                m.uncertainty = doubt;
                m.uses = 1;
                m.freshness = 0.85;
                return novel;
            }
            let (err, prev_uses) = {
                let m = &mut self.models[ci];
                let prev_uses = m.uses;
                let err = m.misfit(&delta);
                self.known[key.verb as usize % DEEDS].learn(err, 0.03 + 0.05 * plasticity);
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
                m.uncertainty = less_or_more_sure(m.uncertainty, err);
                m.uses = m.uses.saturating_add(1);
                m.freshness = (m.freshness + 0.18).min(1.0);
                (err, prev_uses)
            };
            return (err, prev_uses);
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
        let new_idx = self.models.len();
        self.models.push(CausalEntry {
            key,
            pred_homeo_delta: delta,
            pred_social_delta: social_d,
            later: RunningMean::default(),
            beyond_usual: NOTHING,
            usual: NOTHING,
            pred_next_self_proto: next_self_proto,
            pred_closer: closer_delta,
            uncertainty: doubt,
            uses: 1,
            seen_gain: 0.0,
            freshness: 0.85,
        });
        if evicted {
            self.rebuild_model_indices();
        } else {
            self.index_insert_model(new_idx);
        }
        novel
    }

    /// Notes which things are within reach now that were not in view before, and what the thing
    /// one dealt with has turned into.
    fn notice_what_came(&mut self, next: &UniversalObservation, plasticity: f32) {
        self.came_buf.clear();
        for e in next.entities.iter().filter(|e| dist_band(e.dist_norm) <= 1) {
            let before = self.prev_in_view.contains(&(e.is_agent, e.handle));
            let changed = before
                && self.prev_target_handle == Some(e.handle)
                && self.prev_target_is_agent == e.is_agent
                && self.prev_target_feat.is_some_and(|f| {
                    self.salience.entity_dist_sq(&f, &e.features) > SAME_KIND
                });
            if before && !changed {
                continue;
            }
            let (own, twin) = self.concepts.classify_entity_and_twin(e, &self.salience, plasticity);
            // As in a skill, a thing counts as what it will be once one is next to it.
            let kind = if twin != 0 { twin } else { own };
            if !changed || kind != self.prev_step.target_concept {
                self.came_buf.push(kind);
            }
        }
        let deed = self.prev_key.kind();
        let tries = self.find_model_exact_idx(self.prev_key.anywhere()).map_or(1, |ci| self.models[ci].uses);
        let slowest = 0.03 + 0.05 * plasticity;
        self.results.note(deed, tries, self.prev_target_feat.as_ref(), &self.came_buf, slowest);
    }

    /// Closes the account of a step once all that could follow from it has happened.
    /// Good things that come anyway are nobody's doing, so an action is only worth the difference
    /// from what usually follows in the same situation.
    fn settle_step(&mut self, step: TraceStep, plasticity: f32) {
        let slowest = 0.03 + 0.05 * plasticity;
        self.usual_later.add(&step.followed_by, slowest);
        let mut usual = self.usual_later.held_to(&NOTHING);
        let mut average = self.usual_later.mean();
        let situation = step.key.self_proto;
        if let Some(p) = self.concepts.self_protos.iter_mut().find(|p| p.id == situation) {
            p.usual_later.add(&step.followed_by, slowest);
            usual = p.usual_later.held_to(&usual);
            average = p.usual_later.mean();
        }
        let earned = minus(&step.followed_by, &usual);
        // Pooled over situations, only the difference an action made in each of them counts:
        // what is usual at a good place is not its doing.
        if let Some(ci) = self.find_model_exact_idx(step.key.anywhere()) {
            let m = &mut self.models[ci];
            m.later.add(&minus(&step.followed_by, &average), slowest);
            m.beyond_usual = m.later.held_to(&NOTHING);
            m.usual = usual;
        }
        let mut proven = false;
        for m in self.models.iter_mut().filter(|m| m.key.self_proto == situation) {
            let just_done = m.key == step.key;
            if just_done {
                m.later.add(&step.followed_by, slowest);
            }
            m.beyond_usual = minus(&m.later.held_to(&usual), &usual);
            m.usual = usual;
            if just_done && overall(&m.beyond_usual) > 0.025 {
                m.freshness = (m.freshness + 0.08).min(1.0);
                proven = true;
            }
        }
        let earned = overall(&earned);
        if proven && earned > 0.025 {
            self.update_habit(step.key, earned, plasticity * 0.5);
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
            let h = &mut self.habits[idx];
            if realized_val > 0.025 {
                let gain = (realized_val * 0.45).clamp(0.04, 0.30);
                h.strength = (h.strength + plasticity * gain).min(1.0);
                h.rigidity = (h.rigidity + 0.07).min(3.0);
                h.freshness = (h.freshness + 0.20).min(1.0);
            } else if realized_val < -0.02 {
                // Rigid adult habits resist unlearning until repeated surprises erode them.
                let erode = (plasticity * 0.50 + (-realized_val).min(0.8) * 0.25) / (1.0 + h.rigidity);
                h.strength = (h.strength - erode).max(0.0);
                h.rigidity = (h.rigidity - plasticity * 0.35).max(0.0);
                if h.strength <= 0.02 {
                    self.habits.swap_remove(idx);
                    self.forgotten_models_habits += 1;
                }
            }
            return;
        }

        if realized_val > 0.03 {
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
        }
    }

    #[inline]
    fn record_peer_snapshot(&mut self, id: u64, state: f32, tick: u64) {
        if id == 0 {
            return;
        }
        for slot in &mut self.peer_prev_state {
            if slot.0 == id {
                slot.1 = state;
                slot.2 = tick;
                return;
            }
        }
        self.peer_prev_state[self.peer_prev_pos] = (id, state, tick);
        self.peer_prev_pos = (self.peer_prev_pos + 1) & 7;
    }

    #[inline]
    fn lookup_peer_prev_state(&self, id: u64, tick: u64) -> Option<f32> {
        if id == 0 {
            return None;
        }
        for slot in &self.peer_prev_state {
            if slot.0 == id && tick.saturating_sub(slot.2) <= 2 {
                return Some(slot.1);
            }
        }
        None
    }

    fn observe_other_agents(
        &mut self,
        obs: &UniversalObservation,
        next_self_proto: u16,
        plasticity: f32,
    ) {
        if !self.config.enable_social_obs
            || plasticity < 0.35
            || self.models.len() >= (MAX_MODELS * 3) / 4
        {
            return;
        }
        // Delta-grounded observation: an action becomes worth a try when a visible peer looked
        // better right after it. What it did for that peer cannot be seen, so nothing is promised.
        for (i, ag) in obs.entities.iter().enumerate() {
            if !ag.is_agent || ag.identity == 0 || ag.last_verb == 255 {
                continue;
            }
            let Some(prev_s) = self.lookup_peer_prev_state(ag.identity, obs.tick) else {
                continue;
            };
            let peer_delta = ag.apparent_state - prev_s;
            if peer_delta < 0.025 {
                continue;
            }
            let mut best_target: Option<(usize, f32)> = None;
            for (j, ent) in obs.entities.iter().enumerate() {
                if j == i || ent.is_agent {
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
            let key = ModelKey {
                self_proto: next_self_proto,
                target_concept,
                verb: ag.last_verb,
                param_bucket,
            };
            if self.find_model_exact_idx(key).is_none() {
                let idx = self.models.len();
                self.models.push(CausalEntry {
                    key,
                    pred_homeo_delta: [0.0; 4],
                    pred_social_delta: 0.0,
                    later: RunningMean::default(),
                    beyond_usual: NOTHING,
                    usual: NOTHING,
                    pred_next_self_proto: next_self_proto,
                    pred_closer: 0.0,
                    uncertainty: 0.82,
                    uses: 0,
                    seen_gain: (peer_delta * 0.45 * plasticity).clamp(0.02, 0.14),
                    freshness: 0.45 + 0.25 * plasticity,
                });
                self.index_insert_model(idx);
                self.social_priors_seeded += 1;
                break; // at most 1 delta-grounded social prior seeded per tick
            }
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
        for i in 0..self.remap_buf.len() {
            let (old_id, keep_id) = self.remap_buf[i];
            for m in &mut self.models {
                if m.key.target_concept == old_id {
                    m.key.target_concept = keep_id;
                }
            }
            for h in &mut self.habits {
                if h.target_concept == old_id {
                    h.target_concept = keep_id;
                }
            }
            if self.prev_key.target_concept == old_id {
                self.prev_key.target_concept = keep_id;
            }
            self.cues.rename_concept(old_id, keep_id);
            self.results.rename_concept(old_id, keep_id);
            self.routines.rename_concept(old_id, keep_id);
            if self.prev_step.target_concept == old_id {
                self.prev_step.target_concept = keep_id;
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
                    keep.later = keep.later.joined(&other.later);
                    keep.beyond_usual = std::array::from_fn(|k| {
                        (keep.beyond_usual[k] * wa + other.beyond_usual[k] * wb) * inv
                    });
                    keep.pred_closer = (keep.pred_closer * wa + other.pred_closer * wb) * inv;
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
        self.forgotten_models_habits += (bh - self.habits.len()) as u64;

        self.forgotten_models_habits += self.routines.fade() as u64;

        for f in &mut self.faces {
            if f.identity != 0 {
                if tick.saturating_sub(f.last_seen_tick) > 480 {
                    *f = FaceModel::default();
                } else {
                    f.valence *= 0.97;
                }
            }
        }
    }

    /// Read-only: what this mind expects of an action without a target, `(at once, later)`,
    /// averaged over every situation it knows the action in, for a body that needs everything equally.
    pub fn audit_learned_value(&self, verb: u8, param: u8) -> Option<(f32, f32)> {
        let known: Vec<(f32, f32)> = self
            .models
            .iter()
            .filter(|m| m.key.target_concept == 0 && (m.key.verb, m.key.param_bucket) == (verb, param))
            .map(|m| {
                let seen = if m.uses == 0 { m.seen_gain } else { 0.0 };
                let at_once = m.pred_homeo_delta.iter().sum::<f32>() + m.pred_social_delta + seen;
                (at_once, overall(&m.beyond_usual))
            })
            .collect();
        let n = known.len() as f32;
        let sum = known.iter().fold((0.0, 0.0), |s, v| (s.0 + v.0, s.1 + v.1));
        (n > 0.0).then(|| (sum.0 / n, sum.1 / n))
    }

    /// What this option is called in the memory of a situation.
    #[inline]
    fn key_of(&self, self_proto: u16, opt: ActionOption) -> ModelKey {
        ModelKey {
            self_proto,
            target_concept: opt
                .target_slot
                .and_then(|s| self.entity_concepts_buf.get(s as usize).copied())
                .unwrap_or(0),
            verb: opt.verb,
            param_bucket: Self::param_bucket(opt),
        }
    }

    /// How much better (or worse) an action is known to go in this situation than elsewhere.
    fn better_here(&self, self_proto: u16, opt: ActionOption, body: &Body) -> f32 {
        let key = self.key_of(self_proto, opt);
        let known = |key| self.find_model_exact_idx(key).map(|ci| &self.models[ci]).filter(|m| m.uses > 0);
        match (known(key), known(key.anywhere())) {
            (Some(here), Some(anywhere)) => here.value(body) - anywhere.value(body),
            _ => 0.0,
        }
    }

    /// An option as a step of a skill. Something far away counts as the same kind of thing as
    /// it will be within reach, so that coming closer does not change the step.
    #[inline]
    fn step_of(&self, opt: ActionOption) -> ActionKind {
        let target_concept = opt.target_slot.map_or(0, |s| {
            match self.entity_twin_buf.get(s as usize) {
                Some(&twin) if twin != 0 => twin,
                _ => self.entity_concepts_buf.get(s as usize).copied().unwrap_or(0),
            }
        });
        ActionKind { target_concept, verb: opt.verb, param_bucket: Self::param_bucket(opt) }
    }

    /// The option that carries out `step`, on the thing already being dealt with or else the
    /// nearest of its kind.
    fn option_for_step(&self, obs: &UniversalObservation, step: ActionKind) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (oi, opt) in obs.options.iter().enumerate() {
            if opt.verb != step.verb || self.step_of(*opt) != step {
                continue;
            }
            let Some(ent) = opt.target_slot.and_then(|s| obs.entities.get(s as usize)) else {
                return Some(oi);
            };
            let same = self.prev_target_handle == Some(ent.handle);
            let dist = if same { -1.0 } else { ent.dist_norm };
            if best.map_or(true, |(_, d)| dist < d) {
                best = Some((oi, dist));
            }
        }
        best.map(|(oi, _)| oi)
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

        // Classify all currently visible entities AND resolve contact twins in a single pass.
        self.entity_concepts_buf.clear();
        self.entity_twin_buf.clear();
        let track_peers = self.config.enable_social_obs;
        for e in &obs.entities {
            if track_peers && e.is_agent && e.identity != 0 {
                self.record_peer_snapshot(e.identity, e.apparent_state, obs.tick);
            }
            self.salience.observe_entity_bg(&e.features);
            let (cid, twin_id) =
                self.concepts
                    .classify_entity_and_twin(e, &self.salience, plasticity);
            self.entity_concepts_buf.push(cid);
            self.entity_twin_buf.push(twin_id);
        }

        let body = &self.body_of(obs);
        let comfort = obs.feelings.comfort;
        let cues = CueSense::noticed(&obs.cues);
        // Something that has come to mean something is here: that deserves a thought.
        let wide_awake = self.cues.meaningful() != 0
            && obs
                .entities
                .iter()
                .fold(cues, |all, e| all | self.feeling_about(e))
                & self.cues.meaningful()
                != 0;
        let min_vital = obs.homeostasis[0].min(obs.homeostasis[1]).min(obs.homeostasis[2]);

        // --- SYSTEM 1: "Second Nature" Crystallized Habits ---
        // Fires automatically when a strong habit matches, surprise is low, and comfort isn't in acute crisis.
        // When any vital drops below 0.40, only allow habits whose model predicts positive need-aligned relief.
        let mut chosen_idx: Option<usize> = None;

        // A skill once begun is carried on without a thought, until something startling happens,
        // something meaningful is noticed, the next step is known to go wrong here, or the body
        // urgently needs what the skill does not bring.
        if let Some(expected) = self.routines.expected() {
            let useless_now =
                min_vital < 0.40 && body.worth(&expected) <= 0.02;
            if self.last_surprise > STARTLING || wide_awake || useless_now {
                self.routines.break_off();
            } else {
                let mut routines = std::mem::take(&mut self.routines);
                chosen_idx = routines.carry_on(
                    |step| self.option_for_step(obs, step),
                    |&oi| self.better_here(self_proto, obs.options[oi], body) > -MUCH_WORSE,
                );
                self.routines = routines;
                self.routine_fires += chosen_idx.is_some() as u64;
            }
        }

        if chosen_idx.is_none()
            && self.config.enable_habits
            && !self.habits.is_empty()
            && self.surprise_ema < 0.18
            && comfort > 0.25
            && !wide_awake
        {
            let mut best_habit: Option<(usize, f32)> = None;
            let need_check = min_vital < 0.40;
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
                        if need_check {
                            let h_key = ModelKey {
                                self_proto,
                                target_concept: t_cid,
                                verb: opt.verb,
                                param_bucket: pb,
                            };
                            let relieves_need = self
                                .lookup_model(h_key)
                                .map(|(m, _)| m.value(body) > 0.02)
                                .unwrap_or(false);
                            if !relieves_need {
                                continue;
                            }
                        }
                        let tie = ((mix64(rng_seed ^ (oi as u64).wrapping_mul(31)) >> 48) as f32)
                            * (1.0 / 65536.0)
                            * 0.02;
                        let score = h.strength + h.rigidity * 0.05 + tie;
                        if best_habit.map(|(_, bs)| score > bs).unwrap_or(true) {
                            best_habit = Some((oi, score));
                        }
                    }
                }
            }
            if let Some((oi, _)) = best_habit {
                chosen_idx = Some(oi);
                self.habit_fires += 1;
            }
        }

        // --- SYSTEM 2: Deliberative World Model (Cached 1-2 Step Rollout + Episodic Caution) ---
        if chosen_idx.is_none() {
            self.deliberate_fires += 1;
            self.populate_rollout_caches(body);
            if !self.results.is_empty() {
                let mut results = std::mem::take(&mut self.results);
                results.judge(NEXT_STEP, |kind| self.best_value_at_concept_cached(kind).0);
                self.results = results;
            }
            let best_here = self.best_value_at_self_proto_cached(self_proto);

            // Exploration bonus rises with curiosity, surprise, and youth plasticity; drops with acute fear/injury.
            let injury_caution = (1.0 - (0.85 - obs.homeostasis[2]).max(0.0) * 1.4).clamp(0.22, 1.0);
            let curiosity = if self.config.enable_felt_effort {
                obs.feelings.newness
            } else {
                obs.feelings.curiosity
            };
            let curios_w = ((0.14
                + curiosity * 0.22
                + self.surprise_ema * 0.35
                + plasticity * 0.14)
                * (1.0 - obs.feelings.fear * 0.55)
                * injury_caution)
                .clamp(0.03, 0.70);

            let mut best_score = f32::NEG_INFINITY;
            let mut best_oi = 0usize;
            let mut h = mix64(rng_seed ^ 0x517cc1b727220a95);
            let use_ep = self.has_episodes;
            let learned = self.config.enable_learned_doubt;
            // One is drawn to what one is unsure of, and wavers as long as one is unsure. Between
            // options that are otherwise equal, chance decides.
            let whim = |h: u64, doubt: f32| {
                let chance = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
                let wavering = if learned { (doubt / BORN_OPEN).max(0.002) } else { 1.0 };
                curios_w * doubt + chance * 0.06 * wavering
            };

            for (oi, opt) in obs.options.iter().enumerate() {
                let target_slot_usize = opt.target_slot.map(|s| s as usize);
                let target_ent: Option<&PerceivedEntity> =
                    target_slot_usize.and_then(|s| obs.entities.get(s));
                let t_cid = target_slot_usize
                    .and_then(|s| self.entity_concepts_buf.get(s).copied())
                    .unwrap_or(0);
                let pb = Self::param_bucket(*opt);
                let key = ModelKey {
                    self_proto,
                    target_concept: t_cid,
                    verb: opt.verb,
                    param_bucket: pb,
                };

                let (imm_val, rollout_val, uncertainty) =
                    if let Some((m, is_exact)) = self.lookup_model(key) {
                        let mut imm = m.value(body);
                        let mut roll = 0.0f32;

                        // 2-step rollout A: self-state transition (O(1) cached). Getting there is
                        // only worth how much better it is there than here.
                        if m.pred_next_self_proto != 0 && m.pred_next_self_proto != self_proto {
                            let next_v =
                                self.best_value_at_self_proto_cached(m.pred_next_self_proto);
                            roll = roll.max(0.55 * (next_v - best_here));
                        }

                        // 2-step rollout B: distance transition toward/away from an entity concept (O(1) cached).
                        if let Some(slot_u) = target_slot_usize {
                            let twin_id = self.entity_twin_buf.get(slot_u).copied().unwrap_or(0);
                            if twin_id != 0 {
                                if m.pred_closer > 0.04 {
                                    let (best_pos, _) = self.best_value_at_concept_cached(twin_id);
                                    let brings = target_ent
                                        .map_or(0.0, |e| self.results.best_with(twin_id, &e.features));
                                    roll = roll.max(NEXT_STEP * best_pos.max(NEXT_STEP * brings));
                                } else if m.pred_closer < -0.04 {
                                    let (_, worst_neg) =
                                        self.best_value_at_concept_cached(twin_id);
                                    roll = roll.max(0.55 * (-worst_neg));
                                }
                            }
                        }

                        // 2-step rollout C: what the deed brings within reach.
                        let brings = self.results.worth(key.kind(), target_ent.map(|e| &e.features));
                        roll = roll.max(NEXT_STEP * brings);

                        if use_ep && m.uses <= 1 {
                            if let Some(ent) = target_ent {
                                let (ep_val, ep_conf) = self.episodic_estimate(ent, opt.verb, body);
                                if ep_conf > 0.0 {
                                    imm = imm * 0.60 + ep_val * ep_conf * 0.40;
                                }
                            }
                        }

                        let unc = if learned && m.uses == 0 {
                            self.teachable(self.doubt_about_new(key), opt.verb)
                        } else if learned && !is_exact {
                            self.teachable(m.uncertainty, opt.verb)
                        } else if is_exact {
                            m.uncertainty / (1.0 + (m.uses as f32) * 0.25)
                        } else {
                            (m.uncertainty + 0.15).min(0.85)
                        };
                        (imm, roll, unc)
                    } else {
                        // Never done at all: as interesting as new things have been, less if
                        // something like it is remembered.
                        let unknown = if learned {
                            self.teachable(self.doubt_about_new(key), opt.verb)
                        } else {
                            BORN_OPEN
                        };
                        let (ep_val, ep_conf) = match target_ent {
                            Some(ent) if use_ep => self.episodic_estimate(ent, opt.verb, body),
                            _ => (0.0, 0.0),
                        };
                        if ep_conf > 0.0 {
                            let least = if learned { 0.0 } else { 0.15 };
                            let mut unc = (unknown * (1.0 - 0.65 * ep_conf)).max(least);
                            if ep_val < -0.10 {
                                unc *= 0.35;
                            }
                            (ep_val * ep_conf, 0.0, unc)
                        } else {
                            (0.0, 0.0, unknown)
                        }
                    };

                h = mix64(h.wrapping_add(oi as u64 + 19));
                let cued_val = self.value_of_cues(key.kind(), cues, target_ent, body);
                let total_score =
                    imm_val + cued_val + rollout_val + whim(h, uncertainty);
                if total_score > best_score {
                    best_score = total_score;
                    best_oi = oi;
                }
            }

            // A skill that paid off before competes with every single action.
            if self.config.enable_routines {
                let mut skill: Option<usize> = None;
                for (number, first, result, tried, doubt) in self.routines.ready() {
                    h = mix64(h.wrapping_add(number as u64 + 7));
                    let doubt = if learned { doubt } else { 0.45 } / (1.0 + tried as f32 * 0.25);
                    let score = body.worth(&result) + whim(h, doubt);
                    if score > best_score {
                        if let Some(oi) = self.option_for_step(obs, first) {
                            let opt = obs.options[oi];
                            let target = opt.target_slot.and_then(|s| obs.entities.get(s as usize));
                            let score = score
                                + self.better_here(self_proto, opt, body)
                                + self.value_of_cues(self.key_of(0, opt).kind(), cues, target, body);
                            if score <= best_score {
                                continue;
                            }
                            best_score = score;
                            best_oi = oi;
                            skill = Some(number);
                        }
                    }
                }
                if let Some(number) = skill {
                    self.routines.start(number);
                }
            }
            chosen_idx = Some(best_oi);
        }

        let oi = chosen_idx.unwrap_or(0).min(obs.options.len() - 1);
        let opt = obs.options[oi];
        let target_ent = opt.target_slot.and_then(|s| obs.entities.get(s as usize));

        self.prev_homeo = obs.homeostasis;
        self.prev_closeness = obs.feelings.closeness;
        self.prev_self_feat = obs.self_features;
        self.prev_self_proto = self_proto;
        self.prev_age_ratio = obs.age_ratio;
        self.prev_key = self.key_of(self_proto, opt);
        self.prev_step = self.step_of(opt);
        self.prev_cues = cues | target_ent.map_or(0, |e| self.feeling_about(e));
        self.prev_target_feat = target_ent.map(|e| e.features);
        self.prev_target_is_agent = target_ent.map(|e| e.is_agent).unwrap_or(false);
        self.prev_target_band = target_ent.map(|e| dist_band(e.dist_norm)).unwrap_or(0);
        self.prev_target_handle = target_ent.map(|e| e.handle);
        self.prev_target_identity = target_ent.map(|e| e.identity).unwrap_or(0);
        self.prev_target_dist = target_ent.map(|e| e.dist_norm).unwrap_or(1.0);
        self.prev_in_view.clear();
        self.prev_in_view.extend(obs.entities.iter().map(|e| (e.is_agent, e.handle)));
        self.has_prev = true;

        oi
    }

    fn observe_outcome(&mut self, next: &UniversalObservation) {
        if !self.has_prev {
            return;
        }
        let plasticity = lifespan_plasticity(next.age_ratio);
        let mut delta = [
            next.homeostasis[0] - self.prev_homeo[0],
            next.homeostasis[1] - self.prev_homeo[1],
            next.homeostasis[2] - self.prev_homeo[2],
            next.homeostasis[3] - self.prev_homeo[3],
        ];
        let social_d = next.feelings.closeness - self.prev_closeness;
        let felt = delta;
        // A body that is full now shows only that the gain was at least this big. That says
        // nothing against a bigger gain that was expected.
        if self.config.enable_satiety {
            let expected =
                self.lookup_model(self.prev_key).filter(|(m, _)| m.uses > 0).map(|(m, _)| m.pred_homeo_delta);
            for k in 0..4 {
                if next.homeostasis[k] >= 1.0 {
                    delta[k] = delta[k].max(expected.map_or(delta[k], |e| e[k]));
                }
            }
        }
        let delta3 = [felt[0], felt[1], felt[2]];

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
        let body_net = felt[0] * 2.2 + felt[1] * 1.6 + felt[2] * 2.5;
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

        // What came beyond the expectation may have to do with the cues that were there.
        if let Some(ci) = self.find_model_exact_idx(self.prev_key).filter(|&ci| self.models[ci].uses > 0) {
            let expected = self.models[ci].pred_homeo_delta;
            let beyond = std::array::from_fn(|k| delta[k] - expected[k]);
            self.cues.record(self.prev_key.kind(), self.prev_cues, &beyond);
        }

        // 4. Update System 2 forward model & surprise EMA (same units: direct model prediction error).
        let (model_err, prev_uses) = self.update_model(
            self.prev_key,
            delta,
            social_d,
            next_self_proto,
            closer_delta,
            plasticity,
        );
        // Where one already was is not where the action leads.
        let leads_to = if next_self_proto == self.prev_self_proto { 0 } else { next_self_proto };
        self.update_model(
            self.prev_key.anywhere(),
            delta,
            social_d,
            leads_to,
            closer_delta,
            plasticity,
        );
        if self.config.enable_results {
            self.notice_what_came(next, plasticity);
        }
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
                    for (key, next) in
                        [(split_key, next_self_proto), (split_key.anywhere(), leads_to)]
                    {
                        self.update_model(
                            key,
                            delta,
                            social_d,
                            next,
                            closer_delta,
                            plasticity,
                        );
                    }
                }
            }
        }

        let realized_val = Self::neutral_net_delta(felt, social_d);
        let change = [delta[0], delta[1], delta[2], delta[3], social_d];
        let step_surprise = model_err.max(face_surprise).min(1.5);
        self.last_surprise = step_surprise;
        if self.config.enable_routines {
            self.routines.live_through(self.prev_step, &delta);
        }
        // Fast upward spike when expectations break; smooth calm decay when predictions hold.
        if step_surprise > self.surprise_ema {
            self.surprise_ema = (self.surprise_ema * 0.55 + step_surprise * 0.45).min(1.0);
        } else {
            self.surprise_ema = (self.surprise_ema * 0.85 + step_surprise * 0.15).max(0.0);
        }

        // 5. Update System 1 "Second Nature" habits from realized value.
        self.update_habit(self.prev_key, realized_val, plasticity);

        // 6. Everything that happens also follows from the steps before it, fading with distance.
        let mut share = 0.35;
        for back in 1..=TRACE_LEN {
            share *= 0.72;
            let step = &mut self.trace[(self.trace_pos + TRACE_LEN - back) % TRACE_LEN];
            if !step.valid {
                break;
            }
            for (sum, c) in step.followed_by.iter_mut().zip(&change) {
                *sum += c * share;
            }
        }
        let oldest = self.trace[self.trace_pos];
        if oldest.valid {
            self.settle_step(oldest, plasticity);
        }
        self.trace[self.trace_pos] = TraceStep {
            key: self.prev_key,
            valid: true,
            followed_by: NOTHING,
        };
        self.trace_pos = (self.trace_pos + 1) % TRACE_LEN;

        // 7. Observational learning from visible thriving agents.
        self.observe_other_agents(next, next_self_proto, plasticity);

        // 8. Periodic Mill-Principle freshness decay, concept re-clustering & forgetting.
        self.ticks_since_decay += 1;
        if self.ticks_since_decay >= 32 {
            self.periodic_decay(next.tick);
        }
    }

    fn telemetry(&self) -> UniversalMindTelemetry {
        let faces_known = self.faces.iter().filter(|f| f.identity != 0).count();
        UniversalMindTelemetry {
            concepts_active: self.concepts.entities.len(),
            self_protos_active: self.concepts.self_protos.len(),
            models_active: self.models.len(),
            habits_active: self.habits.len(),
            faces_known,
            habit_fires: self.habit_fires,
            deliberate_fires: self.deliberate_fires,
            routine_fires: self.routine_fires,
            routines_active: self.routines.ready_count(),
            social_priors_seeded: self.social_priors_seeded,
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

    fn audit_faces(&self, out: &mut Vec<(u64, f32)>) {
        out.clear();
        for f in &self.faces {
            if f.identity != 0 {
                out.push((f.identity, f.valence));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Meets 400 new things, does the same with each of them five times, and returns how
    /// interesting the next new thing is. `brings(how the thing is, luck)` tells what comes of it.
    fn interest_after(brings: impl Fn(bool, bool) -> f32) -> f32 {
        let mut mind = MacroHumanMind::new();
        let mut h = 7u64;
        for thing in 1..=400u16 {
            h = mix64(h);
            let good = h >> 63 == 1;
            let key = ModelKey { self_proto: 1, target_concept: thing, verb: 3, param_bucket: 0 };
            for _ in 0..5 {
                h = mix64(h);
                let change = [brings(good, h >> 63 == 1), 0.0, 0.0, 0.0];
                mind.update_model(key.anywhere(), change, 0.0, 1, 0.0, 0.5);
            }
        }
        mind.teachable(mind.unknown[3].wrong, 3)
    }

    /// Luck surprises for ever but teaches nothing. Only what one can get to know is interesting.
    #[test]
    fn new_things_are_interesting_only_if_one_can_get_to_know_them() {
        let good_or_bad = |good: bool| if good { 0.15 } else { -0.15 };
        let nothing = interest_after(|_, _| 0.0);
        let luck = interest_after(|_, luck| good_or_bad(luck));
        let knowable = interest_after(|thing, _| good_or_bad(thing));
        assert!(knowable > 0.15, "{knowable}");
        assert!(nothing < 0.02 && luck < 0.1 * knowable, "{nothing} {luck} {knowable}");
    }
}
