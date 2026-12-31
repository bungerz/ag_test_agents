//! GrowingIdeaMind: blank-at-birth autonomous causal learner with backward chaining,
//! delayed credit assignment, hierarchical rest chunking, and natural forgetting.

use crate::causes::{Causes, Needs, NEVER};
use crate::context::{net_value, ContextEvidence};
use crate::idea::{
    eff, encode_situation, SeenSituation, sit, ActionTemplate, Idea, IdeaBody, IdeaSource, MAX_IDEAS,
    NUM_TEMPLATES,
};
use crate::interface::{
    Action, AgentView, AuditProvenance, AutonomousMind, MatterView, MindTelemetry, Perception,
};

/// How new something still feels after `times` tries or meetings.
#[inline]
fn novelty(times: f32) -> f32 {
    1.0 / (1.0 + times * 0.45)
}

/// Every object a body can touch from where it stands, including the one in hand.
fn within_reach(p: &Perception) -> impl Iterator<Item = &MatterView> {
    p.local_objects
        .iter()
        .filter(|o| o.chebyshev_dist() <= 1)
        .chain(p.carrying.as_ref())
}

#[inline]
fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

const EPISODE_CAP: usize = 64;
const FACE_CAP: usize = 16;
/// How many kinds of objects a mind can remember: as many as ideas, and enough for one life.
const KIND_CAP: usize = MAX_IDEAS;
const LOOK_LEN: usize = 16;
/// Two things look like the same kind when no visible quality differs by more than this.
const SAME_LOOK: f32 = 0.25;
/// How strong a feeling about a person must be to be part of the situation.
const FELT: f32 = 0.05;

/// Feature toggles for clean matched-seed scientific controls (default: all enabled).
#[derive(Clone, Copy, Debug)]
pub struct MindConfig {
    pub enable_social_copying: bool,
    pub enable_face_memory: bool,
    pub enable_signals: bool,
    pub enable_marks: bool,
    /// Whether unfamiliar kinds of objects within reach make this mind more curious.
    pub enable_object_curiosity: bool,
}

impl Default for MindConfig {
    fn default() -> Self {
        Self {
            enable_social_copying: true,
            enable_face_memory: true,
            enable_signals: true,
            enable_marks: true,
            enable_object_curiosity: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct FaceEntry {
    entity_id: u64,
    valence: f32,
    encounters: u16,
    last_seen_tick: u64,
}

/// One kind of object this mind has met, known only by how it looks.
#[derive(Clone, Copy, Debug)]
struct KindEntry {
    look: [f32; LOOK_LEN],
    /// Ticks spent within reach of this kind, fading over time.
    met: f32,
    last_met_tick: u64,
}

/// Everything visible about an object, each quality on a scale of about 0 to 1.
/// No quality is singled out: they all count alike when judging whether two things look the same.
fn look_of(o: &MatterView) -> [f32; LOOK_LEN] {
    [
        (o.mass * 0.5).min(1.0),
        o.hardness,
        o.sharpness,
        o.flexibility,
        o.moisture,
        o.nutrition.min(1.0),
        o.decay,
        o.temperature,
        o.viability,
        o.durability,
        o.growth,
        f32::from(u8::from(o.is_living_plant)),
        f32::from(u8::from(o.is_fauna)),
        f32::from(u8::from(o.is_placed)),
        f32::from(o.part_count.min(4)) * 0.5,
        f32::from(u8::from(o.mark_len > 0)),
    ]
}

#[derive(Clone, Copy, Debug, Default)]
struct EpisodeEntry {
    idea_id: u64,
    delta: [f32; 5],
    net_gain: f32,
    valid: bool,
    /// Whether this outcome has already been credited to the steps before it.
    credited: bool,
}

/// A learned sequence being carried out right now, with everything it has brought so far.
#[derive(Clone, Copy, Debug)]
struct RunningSequence {
    idea_id: u64,
    /// Steps still to do before the sequence itself starts. They are judged on their own.
    lead_in: usize,
    steps: u32,
    delta: [f32; 5],
    net_gain: f32,
    effects: u32,
}

/// Completely blank-at-birth general learner.
/// Contains zero preloaded survival policies or social concepts.
#[derive(Clone, Debug)]
pub struct GrowingIdeaMind {
    pub ideas: Vec<Idea>,
    next_id: u64,
    try_counts: [u32; NUM_TEMPLATES],
    /// What this mind has lived about which action brings what about.
    causes: Causes,
    action_needs: Needs,
    /// Short-term episodic ring buffer for rest consolidation & chunk discovery.
    episodes: Vec<EpisodeEntry>,
    ep_cursor: usize,
    /// Previous step snapshot for honest outcome comparison.
    prev_sit: u64,
    prev_food_dist: u8,
    prev_warm_dist: u8,
    prev_min_sig_dist: u8,
    prev_min_mark_dist: u8,
    prev_homeostasis: [f32; 4],
    prev_closeness: f32,
    prev_x: usize,
    prev_y: usize,
    prev_tile_shelter: f32,
    prev_carrying_sharp: f32,
    prev_carrying_parts: u8,
    prev_had_warm: bool,
    prev_adj_usable_nutr: f32,
    has_prev: bool,
    last_template: Option<ActionTemplate>,
    /// Multi-step plan queue (from backward chaining or chunk expansion).
    plan_queue: Vec<ActionTemplate>,
    /// Set while the queued plan is, or leads to, one learned Chunk, so the Chunk is judged by its whole result.
    running_sequence: Option<RunningSequence>,
    /// Consistent exploratory drift direction so wandering covers ground smoothly.
    explore_dir: (i8, i8),
    explore_ttl: u8,
    /// Cumulative honest telemetry.
    inventions: u64,
    forgotten_count: u64,
    backward_chains_used: u64,
    copied_ideas_total: u64,
    reverse_eng_ideas_total: u64,
    signals_emitted: u64,
    marks_made: u64,
    ticks_since_consolidate: u32,
    /// Small memory of recent situation novelty for curiosity.
    recent_sits: [u64; 16],
    recent_sit_pos: usize,
    /// Short observational buffer of recently seen `(entity_id, schema, tick)` for 2-step copying.
    last_seen: [(u64, u8, u64); 8],
    last_seen_pos: usize,
    /// The one person being watched, and their situation when last seen.
    watching: Option<SeenSituation>,
    /// Bounded associative face memory (raw lived valence per encountered individual).
    faces: [FaceEntry; FACE_CAP],
    /// Bounded, fading memory of the kinds of objects met so far, by looks only.
    /// Most recently met first, so everyday things are recognised at once.
    kinds: Vec<KindEntry>,
    /// Audit only: whether the current action was a curious touch of an unfamiliar made thing.
    touching_new_artifact: bool,
    /// Strictly invisible identity & generation stamps for read-only ratchet auditing.
    self_body_id: u64,
    self_gen: u32,
    config: MindConfig,
}

impl Default for GrowingIdeaMind {
    fn default() -> Self {
        Self::new()
    }
}

impl GrowingIdeaMind {
    pub fn new() -> Self {
        Self::new_with_config(0, 0, MindConfig::default())
    }

    pub fn new_for_body(body_id: u64, generation: u32, enable_social_copying: bool) -> Self {
        Self::new_with_config(
            body_id,
            generation,
            MindConfig {
                enable_social_copying,
                ..MindConfig::default()
            },
        )
    }

    pub fn new_with_config(body_id: u64, generation: u32, config: MindConfig) -> Self {
        let mut mind = Self {
            ideas: Vec::new(),
            next_id: 1,
            try_counts: [0; NUM_TEMPLATES],
            causes: Causes::default(),
            action_needs: [NEVER; NUM_TEMPLATES],
            episodes: vec![EpisodeEntry::default(); EPISODE_CAP],
            ep_cursor: 0,
            prev_sit: 0,
            prev_food_dist: 255,
            prev_warm_dist: 255,
            prev_min_sig_dist: 255,
            prev_min_mark_dist: 255,
            prev_homeostasis: [0.0; 4],
            prev_closeness: 0.0,
            prev_x: 0,
            prev_y: 0,
            prev_tile_shelter: 0.0,
            prev_carrying_sharp: 0.0,
            prev_carrying_parts: 0,
            prev_had_warm: false,
            prev_adj_usable_nutr: 0.0,
            has_prev: false,
            last_template: None,
            plan_queue: Vec::new(),
            running_sequence: None,
            explore_dir: (1, 0),
            explore_ttl: 0,
            inventions: 0,
            forgotten_count: 0,
            backward_chains_used: 0,
            copied_ideas_total: 0,
            reverse_eng_ideas_total: 0,
            signals_emitted: 0,
            marks_made: 0,
            ticks_since_consolidate: 0,
            recent_sits: [0; 16],
            recent_sit_pos: 0,
            last_seen: [(0, 255, u64::MAX); 8],
            last_seen_pos: 0,
            watching: None,
            faces: [FaceEntry::default(); FACE_CAP],
            kinds: Vec::new(),
            touching_new_artifact: false,
            self_body_id: body_id,
            self_gen: generation,
            config,
        };
        for t in ActionTemplate::ALL {
            if mind.is_template_enabled(t) {
                mind.action_needs[t.index()] = t.physical_req();
            }
        }
        mind
    }

    #[inline]
    fn is_template_enabled(&self, t: ActionTemplate) -> bool {
        match t {
            ActionTemplate::EmitSignalA
            | ActionTemplate::EmitSignalB
            | ActionTemplate::MoveTowardSignalA
            | ActionTemplate::MoveTowardSignalB
            | ActionTemplate::MoveAwayFromSignalA
            | ActionTemplate::MoveAwayFromSignalB => self.config.enable_signals,
            ActionTemplate::MarkNearbySurface | ActionTemplate::MoveTowardMarked => {
                self.config.enable_marks
            }
            _ => true,
        }
    }

    #[inline]
    fn face_valence(&self, entity_id: u64) -> Option<(f32, u16)> {
        if !self.config.enable_face_memory || entity_id == 0 {
            return None;
        }
        self.faces
            .iter()
            .find(|f| f.entity_id == entity_id)
            .map(|f| (f.valence, f.encounters))
    }

    fn record_face_experience(&mut self, entity_id: u64, tick: u64, delta_v: f32, alpha: f32) {
        if !self.config.enable_face_memory || entity_id == 0 {
            return;
        }
        if let Some(f) = self.faces.iter_mut().find(|f| f.entity_id == entity_id) {
            f.valence = (f.valence * (1.0 - alpha) + delta_v * alpha).clamp(-1.0, 1.0);
            f.encounters = f.encounters.saturating_add(1);
            f.last_seen_tick = tick;
            return;
        }
        let mut slot = 0usize;
        let mut oldest = u64::MAX;
        for (i, f) in self.faces.iter().enumerate() {
            if f.entity_id == 0 {
                slot = i;
                break;
            }
            if f.last_seen_tick < oldest {
                oldest = f.last_seen_tick;
                slot = i;
            }
        }
        self.faces[slot] = FaceEntry {
            entity_id,
            valence: (delta_v * alpha).clamp(-1.0, 1.0),
            encounters: 1,
            last_seen_tick: tick,
        };
    }

    /// How unfamiliar an object looks: 1 for a kind never met, falling with time spent near it.
    fn strangeness(&self, o: &MatterView) -> f32 {
        if !self.config.enable_object_curiosity {
            return 0.0;
        }
        self.kind_of(&look_of(o))
            .map_or(1.0, |k| novelty(self.kinds[k].met))
    }

    fn kind_of(&self, look: &[f32; LOOK_LEN]) -> Option<usize> {
        self.kinds.iter().position(|k| {
            k.look
                .iter()
                .zip(look)
                .all(|(a, b)| (a - b).abs() <= SAME_LOOK)
        })
    }

    /// Gets used to every kind of object within reach, forgetting the longest unseen if full.
    fn get_used_to_objects(&mut self, p: &Perception) {
        if !self.config.enable_object_curiosity {
            return;
        }
        for o in within_reach(p) {
            let look = look_of(o);
            if let Some(k) = self.kind_of(&look) {
                self.kinds[..=k].rotate_right(1);
            } else {
                self.kinds.truncate(KIND_CAP - 1);
                self.kinds.insert(
                    0,
                    KindEntry {
                        look,
                        met: 0.0,
                        last_met_tick: u64::MAX,
                    },
                );
            }
            let kind = &mut self.kinds[0];
            // However many things of one kind are around, it is met once per tick.
            if kind.last_met_tick != p.tick {
                kind.met += 1.0;
                kind.last_met_tick = p.tick;
            }
        }
    }

    /// Kinds of objects fade from memory exactly as faces do.
    fn decay_stale_kinds(&mut self, tick: u64) {
        self.kinds
            .retain(|k| tick.saturating_sub(k.last_met_tick) <= 480);
        for k in &mut self.kinds {
            k.met *= 0.96;
        }
    }

    fn decay_stale_faces(&mut self, tick: u64) {
        if !self.config.enable_face_memory {
            return;
        }
        for f in &mut self.faces {
            if f.entity_id == 0 {
                continue;
            }
            if tick.saturating_sub(f.last_seen_tick) > 480 {
                *f = FaceEntry::default();
            } else {
                f.valence *= 0.96;
            }
        }
    }

    fn social_comfort(&self, p: &Perception) -> f32 {
        if !self.config.enable_face_memory {
            return p.feelings.closeness;
        }
        let mut face_shift = 0.0f32;
        for a in &p.nearby_agents {
            let d = a.dx.unsigned_abs().max(a.dy.unsigned_abs());
            if d <= 3 {
                if let Some((val, _)) = self.face_valence(a.entity_id) {
                    let prox = (4 - d) as f32 / 3.0;
                    face_shift += val.clamp(-0.6, 0.4) * prox * 0.55;
                }
            }
        }
        (p.feelings.closeness + face_shift).clamp(0.0, 1.0)
    }

    fn augment_face_bits(&self, p: &Perception, mut sit_bits: u64) -> u64 {
        // Describes the attended person only, with one bar for good and bad alike.
        if let Some((val, _)) = self
            .attended_person(p, |_| true)
            .and_then(|a| self.face_valence(a.entity_id))
        {
            if val > FELT {
                sit_bits |= sit::NEAR_FAMILIAR_GOOD;
            } else if val < -FELT {
                sit_bits |= sit::NEAR_FAMILIAR_BAD;
            }
        }
        sit_bits
    }

    #[inline]
    fn nearest_signal_dist(p: &Perception) -> u8 {
        p.heard_signals
            .iter()
            .map(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
            .min()
            .unwrap_or(255)
    }

    #[inline]
    fn nearest_mark_dist(p: &Perception) -> u8 {
        p.local_objects
            .iter()
            .filter(|o| o.mark_len > 0 && o.mark_clarity >= 0.15)
            .map(|o| o.chebyshev_dist())
            .min()
            .unwrap_or(255)
    }

    /// Watching is a weaker form of living: what visibly follows another person's action counts
    /// like something lived, half as often, whether it works or fails and whoever they are. Only
    /// an action one knows oneself can be understood this way.
    fn learn_by_watching(&mut self, p: &Perception, rng_seed: u64) {
        if let Some(before) = self.watching.take() {
            let person = p.nearby_agents.iter().find(|a| a.entity_id == before.entity_id);
            if let Some(a) = person.filter(|a| usize::from(a.visible_schema) < NUM_TEMPLATES) {
                let action = ActionTemplate::ALL[usize::from(a.visible_schema)];
                let counts = mix64(rng_seed ^ 0xbf58476d1ce4e5b9) >> 63 == 0;
                if counts && self.general_idea(action).is_some() {
                    if let Some((off, came)) = before.changes(&SeenSituation::of(a, p)) {
                        self.causes.record_seen(action.index(), off, came);
                    }
                }
            }
        }
        self.watching = self.attended_person(p, |_| true).map(|a| SeenSituation::of(a, p));
    }

    /// The person this mind attends to: whoever it feels most strongly about, liked or disliked
    /// alike, then whoever is nearest. What to do about them is never decided here.
    fn attended_person<'a>(
        &self,
        p: &'a Perception,
        eligible: impl Fn(&AgentView) -> bool,
    ) -> Option<&'a AgentView> {
        let strength = |a: &AgentView| self.face_valence(a.entity_id).map_or(0.0, |(v, _)| v.abs());
        p.nearby_agents.iter().filter(|a| eligible(a)).min_by(|a, b| {
            strength(b)
                .total_cmp(&strength(a))
                .then_with(|| a.chebyshev_dist().cmp(&b.chebyshev_dist()))
        })
    }

    #[inline]
    fn find_idea_idx(&self, id: u64) -> Option<usize> {
        self.ideas.iter().position(|it| it.id == id)
    }

    /// Recursively refreshes an active idea and any constituent chunk children.
    fn refresh_idea_tree(&mut self, id: u64, boost: f32, depth_guard: u8) {
        if depth_guard > 4 {
            return;
        }
        let Some(idx) = self.find_idea_idx(id) else {
            return;
        };
        self.ideas[idx].freshness = (self.ideas[idx].freshness + boost).min(1.0);
        if let IdeaBody::Chunk([a, b]) = self.ideas[idx].body {
            self.refresh_idea_tree(a, boost * 0.8, depth_guard + 1);
            self.refresh_idea_tree(b, boost * 0.8, depth_guard + 1);
        }
    }

    fn idea_contains_template(&self, id: u64, target: ActionTemplate, depth_guard: u8) -> bool {
        if depth_guard > 4 {
            return false;
        }
        let Some(idx) = self.find_idea_idx(id) else {
            return false;
        };
        match self.ideas[idx].body {
            IdeaBody::Primitive(t) => t == target,
            IdeaBody::Chunk([a, b]) => {
                self.idea_contains_template(a, target, depth_guard + 1)
                    || self.idea_contains_template(b, target, depth_guard + 1)
            }
        }
    }

    /// Read-only scientific inspection: whether an active, currently-valued idea uses `t`.
    pub fn has_active_template(&self, t: ActionTemplate) -> bool {
        self.ideas.iter().any(|it| {
            let useful = it.reality_score > 0.02
                || it.expected_delta[0] > 0.015
                || it.expected_delta[1] > 0.015;
            it.freshness > 0.15 && useful && self.idea_contains_template(it.id, t, 0)
        })
    }

    /// The object an action would touch: the one in hand, or the nearest one within reach that a
    /// body can physically do it to.
    fn touched_object(t: ActionTemplate, p: &Perception) -> Option<&MatterView> {
        use ActionTemplate::*;
        let lift_cap = p.strength.max(0.2) * 1.15;
        let loose = |o: &MatterView| !o.is_living_plant && !o.is_fauna;
        let liftable = |o: &MatterView| p.carrying.is_none() && loose(o) && o.mass <= lift_cap;
        let fits = |o: &MatterView| match t {
            EatLocalNutritious => o.chebyshev_dist() == 0 && o.usable_nutrition() >= 0.05,
            PickUpNutritious => liftable(o) && o.usable_nutrition() >= 0.06,
            PickUpHard => liftable(o) && o.hardness >= 0.55,
            PickUpFlexible => liftable(o) && o.flexibility >= 0.45,
            PickUpDryFuel => liftable(o) && o.is_dry_fuel(),
            PickUpWarm => liftable(o) && o.is_warm_source(),
            ApplyForcePlant => o.is_living_plant,
            ApplyForceFullPlant => o.is_full_plant(),
            ApplyForceHard => loose(o) && o.hardness >= 0.65,
            ApplyForceDryFuel => o.is_dry_fuel(),
            ApplyForceNutritious => loose(o) && o.usable_nutrition() >= 0.08,
            ApplyForceFauna => o.is_fauna,
            BindFlexible => p.carrying.is_some() && loose(o) && o.flexibility >= 0.45,
            MarkNearbySurface => loose(o) && o.durability >= 0.25,
            _ => false,
        };
        match t {
            EatCarried | Drop | PlaceCarried => p.carrying.as_ref(),
            _ => p
                .local_objects
                .iter()
                .filter(|o| o.chebyshev_dist() <= 1 && fits(o))
                .min_by_key(|o| o.chebyshev_dist()),
        }
    }

    /// Maps an `ActionTemplate` to a concrete physical `Action` using only current `Perception`.
    fn ground_template(&mut self, t: ActionTemplate, p: &Perception, rng_seed: u64) -> Action {
        let touch = |act: &dyn Fn(&MatterView) -> Action| {
            Self::touched_object(t, p).map_or(Action::Idle, act)
        };
        let closest = |pred: &dyn Fn(&MatterView) -> bool| {
            p.local_objects
                .iter()
                .filter(|o| pred(o))
                .min_by_key(|o| o.chebyshev_dist())
                .copied()
        };

        let step_toward = |dx: i8, dy: i8| Action::Move(dx.signum(), dy.signum());

        match t {
            ActionTemplate::EatCarried => touch(&|_| Action::Eat(None)),
            ActionTemplate::Drop => touch(&|_| Action::Drop),
            ActionTemplate::PlaceCarried => touch(&|_| Action::PlaceCarried),
            ActionTemplate::EatLocalNutritious => touch(&|o| Action::Eat(Some(o.handle))),
            ActionTemplate::PickUpNutritious
            | ActionTemplate::PickUpHard
            | ActionTemplate::PickUpFlexible
            | ActionTemplate::PickUpDryFuel
            | ActionTemplate::PickUpWarm => touch(&|o| Action::PickUp(o.handle)),
            ActionTemplate::ApplyForcePlant
            | ActionTemplate::ApplyForceFullPlant
            | ActionTemplate::ApplyForceHard
            | ActionTemplate::ApplyForceDryFuel
            | ActionTemplate::ApplyForceNutritious
            | ActionTemplate::ApplyForceFauna => touch(&|o| Action::ApplyForceMatter(o.handle)),
            ActionTemplate::BindFlexible => touch(&|o| Action::Bind(o.handle)),
            ActionTemplate::MoveTowardNutritious => {
                closest(&|o| o.usable_nutrition() >= 0.06 && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardWarm => {
                closest(&|o| o.is_warm_source() && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardShelter => {
                closest(&|o| o.is_shelter_like() && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardPlant => {
                closest(&|o| o.is_living_plant && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardFullPlant => {
                closest(&|o| o.is_full_plant() && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardHard => {
                closest(&|o| {
                    o.hardness >= 0.65 && !o.is_living_plant && !o.is_fauna && o.chebyshev_dist() >= 1
                })
                .map(|o| step_toward(o.dx, o.dy))
                .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardDryFuel => {
                closest(&|o| o.is_dry_fuel() && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveExplore => self.explore_move(p, rng_seed),
            ActionTemplate::Rest => Action::Rest,
            ActionTemplate::MoveTowardFauna => {
                closest(&|o| o.is_fauna && o.chebyshev_dist() >= 1)
                    .map(|o| step_toward(o.dx, o.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::MoveTowardAgent => {
                self.attended_person(p, |a| a.chebyshev_dist() >= 2)
                    .map(|a| step_toward(a.dx, a.dy))
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::EmitSignalA => {
                self.signals_emitted += 1;
                Action::EmitSignal([1, 0, 0, 0], 1)
            }
            ActionTemplate::EmitSignalB => {
                self.signals_emitted += 1;
                Action::EmitSignal([2, 0, 0, 0], 1)
            }
            ActionTemplate::MoveTowardSignalA => p
                .heard_signals
                .iter()
                .filter(|s| s.token == 1)
                .min_by_key(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
                .map(|s| step_toward(s.dx, s.dy))
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveTowardSignalB => p
                .heard_signals
                .iter()
                .filter(|s| s.token == 2)
                .min_by_key(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
                .map(|s| step_toward(s.dx, s.dy))
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveAwayFromSignalA => p
                .heard_signals
                .iter()
                .filter(|s| s.token == 1)
                .min_by_key(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
                .map(|s| {
                    let rx = -s.dx.signum();
                    let ry = -s.dy.signum();
                    if rx == 0 && ry == 0 {
                        self.explore_move(p, rng_seed)
                    } else {
                        Action::Move(rx, ry)
                    }
                })
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveAwayFromSignalB => p
                .heard_signals
                .iter()
                .filter(|s| s.token == 2)
                .min_by_key(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
                .map(|s| {
                    let rx = -s.dx.signum();
                    let ry = -s.dy.signum();
                    if rx == 0 && ry == 0 {
                        self.explore_move(p, rng_seed)
                    } else {
                        Action::Move(rx, ry)
                    }
                })
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MarkNearbySurface => {
                let action = touch(&|o| Action::MarkSurface(o.handle, [1, 0, 0, 0], 1));
                self.marks_made += u64::from(action != Action::Idle);
                action
            }
            ActionTemplate::MoveTowardMarked => closest(&|o| {
                o.mark_len > 0 && o.mark_clarity >= 0.15 && o.chebyshev_dist() >= 1
            })
            .map(|o| step_toward(o.dx, o.dy))
            .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveAwayFromAgent => {
                self.attended_person(p, |_| true)
                    .map(|a| {
                        let rx = -a.dx.signum();
                        let ry = -a.dy.signum();
                        if rx == 0 && ry == 0 {
                            self.explore_move(p, rng_seed)
                        } else {
                            Action::Move(rx, ry)
                        }
                    })
                    .unwrap_or_else(|| self.explore_move(p, rng_seed))
            }
            ActionTemplate::ApplyForceAgent => {
                self.attended_person(p, |a| a.chebyshev_dist() <= 1)
                    .map(|a| Action::ApplyForceAgent(a.handle))
                    .unwrap_or(Action::Idle)
            }
        }
    }

    fn explore_move(&mut self, p: &Perception, rng_seed: u64) -> Action {
        let near_wall_x = (p.x == 0 && self.explore_dir.0 < 0)
            || (p.x + 1 >= p.world_width && self.explore_dir.0 > 0);
        let near_wall_y = (p.y == 0 && self.explore_dir.1 < 0)
            || (p.y + 1 >= p.world_height && self.explore_dir.1 > 0);
        if self.explore_ttl == 0 || near_wall_x || near_wall_y {
            let dirs = [
                (1i8, 0i8),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ];
            let r = mix64(rng_seed);
            self.explore_dir = dirs[(r as usize) % dirs.len()];
            self.explore_ttl = 4 + ((r >> 12) % 8) as u8;
        } else {
            self.explore_ttl -= 1;
        }
        Action::Move(self.explore_dir.0, self.explore_dir.1)
    }

    /// Computes raw need weights strictly from current bodily deficits (not hardcoded actions).
    fn need_weights(p: &Perception) -> [f32; 5] {
        let w_energy = (1.0 - p.energy).powf(1.3) * 2.4;
        let w_warmth = (1.0 - p.warmth).powf(1.3) * 2.1;
        let w_integ = (1.0 - p.integrity).powf(1.4) * 2.6;
        let w_stam = (1.0 - p.stamina).powf(1.5) * 0.7;
        let bodily_ok = ((p.energy - 0.55) * 2.5).clamp(0.0, 1.0)
            * ((p.warmth - 0.50) * 2.5).clamp(0.0, 1.0)
            * ((p.integrity - 0.70) * 3.3).clamp(0.0, 1.0);
        let w_close = (1.0 - p.feelings.closeness).max(0.0) * 0.08 * bodily_ok;
        [w_energy, w_warmth, w_integ, w_stam, w_close]
    }

    /// Returns whether an idea's learned preconditions are currently met.
    #[inline]
    fn can_run_idea(&self, idea: &Idea, sit_bits: u64) -> bool {
        (sit_bits & idea.precondition) == idea.precondition
    }

    /// Whether another, more specific idea speaks for this action right now.
    #[inline]
    fn is_silent(idx: usize, idea: &Idea, speakers: &[Option<usize>; NUM_TEMPLATES]) -> bool {
        matches!(idea.body, IdeaBody::Primitive(t) if speakers[t.index()] != Some(idx))
    }

    /// Expands an Idea (possibly hierarchical Chunk) into executable steps.
    fn expand_idea(&self, id: u64, out: &mut Vec<ActionTemplate>, depth_guard: u8) {
        if depth_guard > 4 || out.len() >= 8 {
            return;
        }
        let Some(idx) = self.find_idea_idx(id) else {
            return;
        };
        match self.ideas[idx].body {
            IdeaBody::Primitive(t) => out.push(t),
            IdeaBody::Chunk([a, b]) => {
                self.expand_idea(a, out, depth_guard + 1);
                self.expand_idea(b, out, depth_guard + 1);
            }
        }
    }

    /// For each action, the idea that speaks for it in this situation: the most specific one
    /// whose learned conditions hold. A general idea stays silent where a more specific one
    /// knows better. Ties go to the more used idea, then the older one.
    fn speakers(&self, sit_bits: u64) -> [Option<usize>; NUM_TEMPLATES] {
        let mut best: [Option<usize>; NUM_TEMPLATES] = [None; NUM_TEMPLATES];
        for (idx, it) in self.ideas.iter().enumerate() {
            let IdeaBody::Primitive(t) = it.body else {
                continue;
            };
            if !self.can_run_idea(it, sit_bits) {
                continue;
            }
            let rank = |i: &Idea| (i.precondition.count_ones(), i.uses, u64::MAX - i.id);
            let slot = &mut best[t.index()];
            if slot.map(|s| rank(it) > rank(&self.ideas[s])).unwrap_or(true) {
                *slot = Some(idx);
            }
        }
        best
    }

    /// The most general idea this mind holds about action `t`, whatever the situation.
    fn general_idea(&self, t: ActionTemplate) -> Option<u64> {
        self.ideas
            .iter()
            .filter(|it| matches!(it.body, IdeaBody::Primitive(pt) if pt == t))
            .min_by_key(|it| (it.precondition.count_ones(), it.id))
            .map(|it| it.id)
    }

    fn pick_curious_template(
        &self,
        cur_sit: u64,
        speakers: &[Option<usize>; NUM_TEMPLATES],
        p: &Perception,
        strangest: f32,
        rng_seed: u64,
    ) -> ActionTemplate {
        let mut best_score = -1.0f32;
        let mut best_t = ActionTemplate::MoveExplore;
        let mut h = mix64(rng_seed);
        for t in ActionTemplate::ALL {
            if !self.is_template_enabled(t) {
                continue;
            }
            let req = t.physical_req();
            if (cur_sit & req) != req {
                continue;
            }
            h = mix64(h.wrapping_add(t.index() as u64 + 17));
            let noise = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
            let eff_tries = if t == ActionTemplate::MoveExplore {
                self.try_counts[t.index()].min(3)
            } else {
                self.try_counts[t.index()]
            };
            let known_penalty = speakers[t.index()]
                .map(|i| self.ideas[i].reality_score.min(0.0))
                .unwrap_or(0.0);
            // Doing something to an unfamiliar thing feels less tried, whatever the action is.
            let score_if = |strange: f32| {
                novelty(eff_tries as f32 * (1.0 - strange)) * 0.8 + noise * 0.35 + known_penalty * 2.5
            };
            // Looking up what an action would touch is slow, so skip actions that cannot win anyway.
            if score_if(strangest) <= best_score {
                continue;
            }
            let score =
                score_if(Self::touched_object(t, p).map_or(0.0, |o| self.strangeness(o)));
            if score > best_score {
                best_score = score;
                best_t = t;
            }
        }
        best_t
    }

    /// Learns from one lived outcome of action `t`. The idea that speaks for this situation is
    /// updated; if there is none and something noticeable happened, a new idea is born.
    fn learn_action(
        &mut self,
        t: ActionTemplate,
        situation: u64,
        effects: u32,
        delta: [f32; 5],
        noticeable: bool,
    ) -> Option<u64> {
        let net = net_value(&delta);
        if let Some(idx) = self.speakers(situation)[t.index()] {
            let it = &mut self.ideas[idx];
            it.evidence
                .get_or_insert_default()
                .record(situation, &delta, effects);
            it.expected_effects |= effects;
            for k in 0..5 {
                it.expected_delta[k] = it.expected_delta[k] * 0.72 + delta[k] * 0.28;
            }
            it.reality_score =
                (it.reality_score * 0.8 + net.clamp(-1.0, 1.0) * 0.2).clamp(-1.0, 1.0);
            it.uses += 1;
            if net > 0.005 || (effects != 0 && it.reality_score > -0.02) {
                it.freshness = (it.freshness + 0.18).min(1.0);
            } else if net < -0.005 && effects == 0 {
                it.freshness = (it.freshness - 0.04).max(0.0);
            }
            return Some(it.id);
        }
        if !noticeable {
            return None;
        }

        let source = if self.touching_new_artifact {
            self.reverse_eng_ideas_total += 1;
            IdeaSource::ArtifactReverseEng
        } else {
            self.inventions += 1;
            IdeaSource::SelfInvented
        };
        let id = self.next_id;
        self.next_id += 1;
        let init_fresh = if net < -0.03 && effects == 0 { 0.65 } else { 0.90 };
        let mut evidence = Box::<ContextEvidence>::default();
        evidence.record(situation, &delta, effects);
        self.ideas.push(Idea {
            id,
            lineage_id: id,
            origin_body_id: self.self_body_id,
            origin_gen: self.self_gen,
            cultural_hops: 0,
            source,
            depth: 1,
            precondition: t.physical_req(),
            body: IdeaBody::Primitive(t),
            expected_effects: effects,
            expected_delta: delta,
            reality_score: net.clamp(-1.0, 1.0),
            uses: 1,
            freshness: init_fresh,
            evidence: Some(evidence),
        });
        self.enforce_memory_cap();
        Some(id)
    }

    /// Splits off a more specific idea wherever lived evidence shows that one situation bit
    /// really changes how an action turns out. The original idea then stands for "otherwise".
    fn learn_contexts(&mut self) {
        let mut learned = Vec::new();
        for it in &mut self.ideas {
            let Some(split) = it
                .evidence
                .as_mut()
                .and_then(|ev| ev.look_for_split(it.precondition))
            else {
                continue;
            };
            // The specific idea is this mind's own discovery, even if the action was copied.
            let mut specific = Idea {
                id: self.next_id,
                origin_body_id: self.self_body_id,
                origin_gen: self.self_gen,
                cultural_hops: 0,
                source: IdeaSource::SelfInvented,
                precondition: it.precondition | split.bit,
                expected_effects: split.effects_with,
                evidence: None,
                ..it.clone()
            };
            self.next_id += 1;
            // Shifting keeps any credit the idea earned for what it later made possible.
            let shift = |idea: &mut Idea, by: &[f32; 5]| {
                for k in 0..5 {
                    idea.expected_delta[k] += by[k];
                }
                idea.reality_score = (idea.reality_score + net_value(by)).clamp(-1.0, 1.0);
            };
            shift(&mut specific, &split.shift_with);
            shift(it, &split.shift_without);
            it.expected_effects = split.effects_without;
            it.evidence = None;
            learned.push(specific);
        }
        self.inventions += learned.len() as u64;
        self.ideas.extend(learned);
    }

    /// Inserts a tentatively copied primitive idea.
    /// Does NOT bump freshness when the primitive already exists — only lived use keeps a skill alive.
    /// Stamps strictly invisible audit metadata only; `decide()` never inspects provenance.
    fn insert_social_primitive(
        &mut self,
        t: ActionTemplate,
        effects: u32,
        init_score: f32,
        origin_body_id: u64,
        origin_gen: u32,
        cultural_hops: u32,
    ) -> u64 {
        if let Some(existing) = self.general_idea(t) {
            return existing;
        }
        let id = self.next_id;
        self.next_id += 1;
        // Expect for oneself what was seen to happen to the other's body, and nothing more.
        let mut init_delta = [0.0f32; 5];
        if (effects & eff::ENERGY_ROSE) != 0 {
            init_delta[0] = 0.06;
        }
        if (effects & eff::WARMTH_ROSE) != 0 {
            init_delta[1] = 0.05;
        }
        self.ideas.push(Idea {
            id,
            lineage_id: id,
            origin_body_id,
            origin_gen,
            cultural_hops,
            source: IdeaSource::ObservedCopy,
            depth: 1,
            precondition: t.physical_req(),
            body: IdeaBody::Primitive(t),
            expected_effects: effects,
            expected_delta: init_delta,
            reality_score: init_score,
            uses: 0,
            freshness: 0.45,
            evidence: None,
        });
        self.copied_ideas_total += 1;
        self.enforce_memory_cap();
        id
    }

    fn insert_social_chunk(
        &mut self,
        a_id: u64,
        b_id: u64,
        effects: u32,
        origin_body_id: u64,
        origin_gen: u32,
        cultural_hops: u32,
    ) {
        if a_id == b_id {
            return;
        }
        let exists = self
            .ideas
            .iter()
            .any(|it| matches!(it.body, IdeaBody::Chunk([a, b]) if a == a_id && b == b_id));
        if exists {
            return;
        }
        let (Some(ia), Some(ib)) = (self.find_idea_idx(a_id), self.find_idea_idx(b_id)) else {
            return;
        };
        let new_depth = self.ideas[ia].depth.max(self.ideas[ib].depth).saturating_add(1);
        if new_depth > 4 {
            return;
        }
        let precond = self.ideas[ia].precondition;
        let mut delta = [0.0f32; 5];
        for k in 0..5 {
            delta[k] = (self.ideas[ia].expected_delta[k] + self.ideas[ib].expected_delta[k]) * 0.5;
        }
        let id = self.next_id;
        self.next_id += 1;
        let lineage = self.ideas[ia].lineage_id;
        self.ideas.push(Idea {
            id,
            lineage_id: lineage,
            origin_body_id,
            origin_gen,
            cultural_hops,
            source: IdeaSource::ObservedCopy,
            depth: new_depth,
            precondition: precond,
            body: IdeaBody::Chunk([a_id, b_id]),
            expected_effects: effects | self.ideas[ia].expected_effects | self.ideas[ib].expected_effects,
            expected_delta: delta,
            reality_score: 0.02,
            uses: 0,
            freshness: 0.50,
            evidence: None,
        });
        self.copied_ideas_total += 1;
        self.enforce_memory_cap();
    }

    fn enforce_memory_cap(&mut self) {
        while self.ideas.len() > MAX_IDEAS {
            // Forget stalest, lowest-reality unused idea.
            let mut worst_idx = 0usize;
            let mut worst_val = f32::INFINITY;
            for (i, it) in self.ideas.iter().enumerate() {
                let retention = it.freshness * 1.2 + it.reality_score.max(0.0) * 0.5;
                if retention < worst_val {
                    worst_val = retention;
                    worst_idx = i;
                }
            }
            self.ideas.swap_remove(worst_idx);
            self.forgotten_count += 1;
        }
    }

    /// Moves a sequence's expectations toward what it just brought.
    fn learn_from_outcome(&mut self, id: u64, delta: [f32; 5], effects: u32, net_gain: f32) {
        let Some(idx) = self.find_idea_idx(id) else {
            return;
        };
        let it = &mut self.ideas[idx];
        for k in 0..5 {
            it.expected_delta[k] = it.expected_delta[k] * 0.78 + delta[k] * 0.22;
        }
        it.expected_effects |= effects;
        it.reality_score =
            (it.reality_score * 0.82 + net_gain.clamp(-1.0, 1.0) * 0.18).clamp(-1.0, 1.0);
        if net_gain > 0.0 || effects != 0 {
            it.freshness = (it.freshness + 0.10).min(1.0);
            self.refresh_idea_tree(id, 0.08, 0);
        }
    }

    /// Starts executing `steps`, queueing everything after the first.
    fn begin_steps(&mut self, mut steps: Vec<ActionTemplate>) -> ActionTemplate {
        let t = steps.remove(0);
        self.plan_queue = steps;
        self.try_counts[t.index()] = self.try_counts[t.index()].saturating_add(1);
        self.last_template = Some(t);
        t
    }

    /// Starts keeping account of a learned Chunk that begins after `lead_in` other steps.
    fn begin_sequence(&mut self, idx: usize, lead_in: usize) {
        if matches!(self.ideas[idx].body, IdeaBody::Chunk(_)) {
            self.running_sequence = Some(RunningSequence {
                idea_id: self.ideas[idx].id,
                lead_in,
                steps: 0,
                delta: [0.0; 5],
                net_gain: 0.0,
                effects: 0,
            });
        }
    }

    /// Ends the running sequence, whether finished or interrupted, and learns from all it brought.
    /// Expected change is per step, so it compares fairly with single actions; the track record and
    /// the remembered episode use the total.
    fn settle_running_sequence(&mut self) {
        let Some(run) = self.running_sequence.take().filter(|r| r.steps > 0) else {
            return;
        };
        let per_step = run.delta.map(|d| d / run.steps as f32);
        self.learn_from_outcome(run.idea_id, per_step, run.effects, run.net_gain);
        self.record_episode(run.idea_id, run.delta, run.net_gain);
    }

    fn record_episode(&mut self, idea_id: u64, delta: [f32; 5], net_gain: f32) {
        self.episodes[self.ep_cursor] = EpisodeEntry {
            idea_id,
            delta,
            net_gain,
            valid: true,
            credited: false,
        };
        self.ep_cursor = (self.ep_cursor + 1) % EPISODE_CAP;
    }

    /// Periodic rest consolidation: delayed credit assignment, hierarchical chunking, and forgetting.
    fn consolidate(&mut self, tick: u64) {
        self.ticks_since_consolidate = 0;
        self.decay_stale_faces(tick);
        self.decay_stale_kinds(tick);

        // 1. Decay freshness of all ideas (time-based natural forgetting).
        for it in &mut self.ideas {
            it.freshness = (it.freshness - 0.018).max(0.0);
        }
        let before_expire = self.ideas.len();
        self.ideas.retain(|it| it.freshness > 0.01);
        self.forgotten_count += (before_expire - self.ideas.len()) as u64;

        // Referential integrity: prune any Chunk whose constituent child was forgotten.
        loop {
            let live_ids: Vec<u64> = self.ideas.iter().map(|it| it.id).collect();
            let before_orphan = self.ideas.len();
            self.ideas.retain(|it| match it.body {
                IdeaBody::Primitive(_) => true,
                IdeaBody::Chunk([a, b]) => live_ids.contains(&a) && live_ids.contains(&b),
            });
            let removed = before_orphan - self.ideas.len();
            if removed == 0 {
                break;
            }
            self.forgotten_count += removed as u64;
        }

        // 2. Delayed credit assignment backward over recent steps whose transition enabled a real gain.
        let n = EPISODE_CAP;
        for offset in 0..n {
            let idx = (self.ep_cursor + n - 1 - offset) % n;
            let entry = self.episodes[idx];
            if !entry.valid || entry.credited {
                continue;
            }
            self.episodes[idx].credited = true;
            if entry.net_gain <= 0.04 {
                continue;
            }
            // Stop at the oldest episode: beyond it the ring wraps to steps that came later.
            for back in 1..=3.min(n - 1 - offset) {
                let prev_idx = (idx + n - back) % n;
                let pe = self.episodes[prev_idx];
                if !pe.valid || pe.idea_id == 0 {
                    break;
                }
                let discount = 0.40f32.powi(back as i32);
                if let Some(ii) = self.find_idea_idx(pe.idea_id) {
                    let it = &mut self.ideas[ii];
                    // Require prior step to have actually produced a physical effect that links forward.
                    if it.expected_effects == 0 {
                        continue;
                    }
                    it.reality_score =
                        (it.reality_score + entry.net_gain * discount * 0.08).min(1.0);
                    for k in 0..5 {
                        if entry.delta[k] > 0.02 {
                            it.expected_delta[k] =
                                it.expected_delta[k] * 0.94 + entry.delta[k] * discount * 0.06;
                        }
                    }
                }
            }
        }

        // 3. Compress recurring adjacent successful pairs into reusable Chunk Ideas (depth >= 2).
        let mut best_pair: Option<((u64, u64), u32, f32)> = None;
        let mut counts: Vec<((u64, u64), u32, f32)> = Vec::with_capacity(16);
        for offset in 0..(n - 1) {
            let i2 = (self.ep_cursor + n - 1 - offset) % n;
            let i1 = (i2 + n - 1) % n;
            let e1 = self.episodes[i1];
            let e2 = self.episodes[i2];
            if !e1.valid || !e2.valid || e1.idea_id == 0 || e2.idea_id == 0 || e1.idea_id == e2.idea_id {
                continue;
            }
            let combined_gain = e2.net_gain + e1.net_gain * 0.5;
            if combined_gain <= 0.02 {
                continue;
            }
            let key = (e1.idea_id, e2.idea_id);
            if let Some(slot) = counts.iter_mut().find(|(k, _, _)| *k == key) {
                slot.1 += 1;
                slot.2 += combined_gain;
            } else {
                counts.push((key, 1, combined_gain));
            }
        }
        for (pair, cnt, gain_sum) in counts {
            if cnt >= 2 && gain_sum > 0.06 {
                let exists = self
                    .ideas
                    .iter()
                    .any(|it| matches!(it.body, IdeaBody::Chunk([a, b]) if a == pair.0 && b == pair.1));
                if !exists
                    && best_pair
                        .map(|(_, bc, bg)| gain_sum > bg || (gain_sum == bg && cnt > bc))
                        .unwrap_or(true)
                {
                    best_pair = Some((pair, cnt, gain_sum));
                }
            }
        }

        if let Some(((a_id, b_id), cnt, gain_sum)) = best_pair {
            if let (Some(ia), Some(ib)) = (self.find_idea_idx(a_id), self.find_idea_idx(b_id)) {
                let depth_a = self.ideas[ia].depth;
                let depth_b = self.ideas[ib].depth;
                let new_depth = depth_a.max(depth_b).saturating_add(1);
                if new_depth <= 4 {
                    let precond = self.ideas[ia].precondition;
                    let effects = self.ideas[ia].expected_effects | self.ideas[ib].expected_effects;
                    let mut delta = [0.0f32; 5];
                    for k in 0..5 {
                        // Per-step expected delta (avoids exponential inflation across chunk depths).
                        delta[k] = (self.ideas[ia].expected_delta[k] + self.ideas[ib].expected_delta[k]) * 0.5;
                    }
                    let avg_gain = (gain_sum / cnt as f32).clamp(0.05, 1.0);
                    let lineage = self.ideas[ia].lineage_id;
                    let (origin_body_id, origin_gen, cultural_hops, source) =
                        if self.ideas[ib].cultural_hops > self.ideas[ia].cultural_hops {
                            (
                                self.ideas[ib].origin_body_id,
                                self.ideas[ib].origin_gen,
                                self.ideas[ib].cultural_hops,
                                self.ideas[ib].source,
                            )
                        } else if self.ideas[ia].cultural_hops > 0 {
                            (
                                self.ideas[ia].origin_body_id,
                                self.ideas[ia].origin_gen,
                                self.ideas[ia].cultural_hops,
                                self.ideas[ia].source,
                            )
                        } else {
                            (self.self_body_id, self.self_gen, 0, IdeaSource::SelfInvented)
                        };
                    let new_id = self.next_id;
                    self.next_id += 1;
                    self.ideas.push(Idea {
                        id: new_id,
                        lineage_id: lineage,
                        origin_body_id,
                        origin_gen,
                        cultural_hops,
                        source,
                        depth: new_depth,
                        precondition: precond,
                        body: IdeaBody::Chunk([a_id, b_id]),
                        expected_effects: effects,
                        expected_delta: delta,
                        reality_score: avg_gain,
                        uses: 1,
                        freshness: 0.95,
                        evidence: None,
                    });
                    self.inventions += 1;
                }
            }
        }

        // 4. Learn which situations change how an action turns out, and what really follows from what.
        self.learn_contexts();
        let mut knows = [false; NUM_TEMPLATES];
        for it in &self.ideas {
            if let IdeaBody::Primitive(t) = it.body {
                knows[t.index()] = true;
            }
        }
        self.causes.reflect(|a| knows[a]);

        // 5. Prune deadwood if over cap.
        self.enforce_memory_cap();
    }

    /// Chooses and grounds the next action.
    fn choose_action(&mut self, perception: &Perception, rng_seed: u64) -> Action {
        let (raw_sit, food_dist, warm_dist) = encode_situation(perception);
        let sit_bits = self.augment_face_bits(perception, raw_sit);
        self.prev_sit = sit_bits;
        self.prev_food_dist = food_dist;
        self.prev_warm_dist = warm_dist;
        self.prev_min_sig_dist = Self::nearest_signal_dist(perception);
        self.prev_min_mark_dist = Self::nearest_mark_dist(perception);
        self.prev_homeostasis = [
            perception.energy,
            perception.warmth,
            perception.integrity,
            perception.stamina,
        ];
        self.prev_closeness = self.social_comfort(perception);
        self.prev_x = perception.x;
        self.prev_y = perception.y;
        self.prev_tile_shelter = perception.tile_shelter;
        self.prev_carrying_sharp = perception.carrying.map(|c| c.sharpness).unwrap_or(0.0);
        self.prev_carrying_parts = perception.carrying.map(|c| c.part_count).unwrap_or(0);
        self.prev_had_warm = perception.local_objects.iter().any(|o| o.is_warm_source());
        self.prev_adj_usable_nutr = perception
            .local_objects
            .iter()
            .filter(|o| o.chebyshev_dist() <= 1)
            .map(|o| o.usable_nutrition())
            .fold(0.0f32, f32::max);
        self.has_prev = true;

        // Track recent situation novelty for curiosity.
        let sit_novel = !self.recent_sits.contains(&sit_bits);
        self.recent_sits[self.recent_sit_pos] = sit_bits;
        self.recent_sit_pos = (self.recent_sit_pos + 1) % self.recent_sits.len();

        // Continue an active multi-step plan (from a Chunk or backward chain) unless urgent surprise.
        if let Some(t) = self.plan_queue.first().copied() {
            let req = t.physical_req();
            if self.is_template_enabled(t) && (sit_bits & req) == req {
                self.plan_queue.remove(0);
                self.try_counts[t.index()] = self.try_counts[t.index()].saturating_add(1);
                self.last_template = Some(t);
                return self.ground_template(t, perception, rng_seed);
            } else {
                self.plan_queue.clear();
                self.settle_running_sequence();
            }
        }

        let strangest = within_reach(perception)
            .map(|o| self.strangeness(o))
            .fold(0.0f32, f32::max);

        // Exploration probability rises with raw curiosity, unfamiliar things in reach, anger/unfairness, and drops when raw fear is high.
        let base_eps = if self.ideas.len() < 8 {
            0.55
        } else {
            let agg = if perception.feelings.anger > 0.25 || perception.feelings.unfairness > 0.25 {
                0.08
            } else {
                0.0
            };
            (0.10
                + (perception.feelings.curiosity + strangest).min(1.0) * 0.14
                + if sit_novel { 0.08 } else { 0.0 }
                + agg)
                .clamp(0.06, 0.40)
        };
        let eps = (base_eps * (1.0 - perception.feelings.fear * 0.78)).max(0.03);
        let r = ((mix64(rng_seed ^ 0x517cc1b727220a95) >> 40) as f32) * (1.0 / (1u64 << 24) as f32);

        let needs = Self::need_weights(perception);
        let max_need = needs[0].max(needs[1]).max(needs[2]).max(needs[3]);

        let speakers = self.speakers(sit_bits);

        // Fast path: pick the best currently applicable idea weighted by raw need deficits.
        if r > eps && !self.ideas.is_empty() {
            let mut best_run: Option<(usize, f32)> = None;
            let mut goals: Vec<(usize, u64, f32)> = Vec::new();
            let mut wanted = 0u64;

            for (idx, idea) in self.ideas.iter().enumerate() {
                let mut val = 0.0f32;
                for k in 0..5 {
                    val += idea.expected_delta[k] * needs[k];
                }
                // Score strictly by how well this idea serves actual current needs,
                // weighted by its lived track record (no unconditional depth/gorging bonus).
                let reliability = 0.45 + 0.55 * idea.reality_score.clamp(0.0, 1.0);
                let score = if val > 0.0 {
                    val * reliability
                } else {
                    val
                };
                // A bodily state (hunger, cold...) can be felt but not travelled to, so an idea that
                // needs one is no goal while the body is not in it.
                let bodily = idea.precondition & !sit::ENV_MASK;
                if self.can_run_idea(idea, sit_bits) {
                    if Self::is_silent(idx, idea, &speakers) {
                        continue;
                    }
                    if best_run.map(|(_, s)| score > s).unwrap_or(true) {
                        best_run = Some((idx, score));
                    }
                } else if val > 0.04 && (sit_bits & bodily) == bodily {
                    let missing = idea.precondition & !sit_bits;
                    wanted |= missing;
                    goals.push((idx, missing, score));
                }
            }

            // A goal out of reach is worth what it promises times the chance of getting there.
            let routes = self.causes.routes(sit_bits, wanted, &self.action_needs);
            let best_goal = goals
                .into_iter()
                .map(|(idx, missing, score)| (idx, missing, score * routes.chance(missing)))
                .filter(|&(_, _, score)| score > 0.0)
                .fold(None, |best: Option<(usize, u64, f32)>, g| match best {
                    Some(b) if b.2 >= g.2 => best,
                    _ => Some(g),
                });
            if let Some((gi, missing, gscore)) = best_goal {
                let run_score = best_run.map(|(_, s)| s).unwrap_or(-1.0);
                if gscore > run_score + 0.02 || (max_need > 0.45 && run_score <= 0.02) {
                    if let Some(way) = routes.steps(missing, sit_bits, &self.action_needs) {
                        let mut steps: Vec<ActionTemplate> =
                            way.into_iter().map(|a| ActionTemplate::ALL[a]).collect();
                        self.begin_sequence(gi, steps.len());
                        self.expand_idea(self.ideas[gi].id, &mut steps, 0);
                        self.backward_chains_used += 1;
                        let t = self.begin_steps(steps);
                        return self.ground_template(t, perception, rng_seed);
                    }
                }
            }

            if let Some((bi, bscore)) = best_run {
                if bscore > 0.025 {
                    let chosen_id = self.ideas[bi].id;
                    let mut steps = Vec::new();
                    self.expand_idea(chosen_id, &mut steps, 0);
                    if !steps.is_empty() {
                        self.ideas[bi].uses += 1;
                        self.refresh_idea_tree(chosen_id, 0.16, 0);
                        self.begin_sequence(bi, 0);
                        let t = self.begin_steps(steps);
                        return self.ground_template(t, perception, rng_seed);
                    }
                }
            }
        }

        // Slow path: curiosity-driven exploration of untried/rare physical motor schemas.
        let t = self.pick_curious_template(sit_bits, &speakers, perception, strangest, rng_seed);
        self.touching_new_artifact = Self::touched_object(t, perception)
            .is_some_and(|o| (o.part_count >= 2 || o.is_placed) && self.strangeness(o) >= 0.5);
        self.try_counts[t.index()] = self.try_counts[t.index()].saturating_add(1);
        self.last_template = Some(t);
        self.ground_template(t, perception, rng_seed)
    }
}

impl AutonomousMind for GrowingIdeaMind {
    fn decide(&mut self, perception: &Perception, rng_seed: u64) -> Action {
        self.touching_new_artifact = false;
        let action = self.choose_action(perception, rng_seed);
        self.get_used_to_objects(perception);
        action
    }

    fn observe_outcome(&mut self, next: &Perception) {
        if !self.has_prev {
            return;
        }
        let (raw_next_sit, next_food_dist, next_warm_dist) = encode_situation(next);
        let delta0 = next.energy - self.prev_homeostasis[0];
        let delta1 = next.warmth - self.prev_homeostasis[1];
        let delta2 = next.integrity - self.prev_homeostasis[2];
        let delta3 = next.stamina - self.prev_homeostasis[3];

        // Update associative face memory strictly from lived bodily outcomes near each face.
        if self.config.enable_face_memory {
            if next.last_harmed_by != 0 {
                self.record_face_experience(next.last_harmed_by, next.tick, -0.45, 0.50);
            }
            let body_d = delta0 * 2.2 + delta1 * 1.6 + delta2 * 3.0;
            for a in &next.nearby_agents {
                let d = a.dx.unsigned_abs().max(a.dy.unsigned_abs());
                if d <= 2 && a.entity_id != 0 {
                    if body_d.abs() > 0.015 {
                        self.record_face_experience(
                            a.entity_id,
                            next.tick,
                            body_d.clamp(-0.6, 0.6),
                            0.14,
                        );
                    } else if let Some(f) =
                        self.faces.iter_mut().find(|f| f.entity_id == a.entity_id)
                    {
                        f.last_seen_tick = next.tick;
                    }
                }
            }
        }

        let next_sit = self.augment_face_bits(next, raw_next_sit);
        let delta = [
            delta0,
            delta1,
            delta2,
            delta3,
            self.social_comfort(next) - self.prev_closeness,
        ];

        let mut effects = 0u32;
        if delta[0] > 0.025 {
            effects |= eff::ENERGY_ROSE;
        }
        if delta[1] > 0.008 {
            effects |= eff::WARMTH_ROSE;
        }
        if delta[2] > 0.004 {
            effects |= eff::INTEGRITY_ROSE;
        }
        if delta[3] > 0.03 {
            effects |= eff::STAMINA_ROSE;
        }
        if delta[4] > 0.05 {
            effects |= eff::CLOSENESS_ROSE;
        }
        if (self.prev_sit & sit::CARRY_ANY) == 0 && (next_sit & sit::CARRY_ANY) != 0 {
            effects |= eff::GAINED_CARRY;
        }
        if (self.prev_sit & sit::CARRY_NUTR) == 0 && (next_sit & sit::CARRY_NUTR) != 0 {
            effects |= eff::GAINED_CARRY_NUTR;
        }
        if (self.prev_sit & sit::TILE_NUTR) == 0 && (next_sit & sit::TILE_NUTR) != 0 {
            effects |= eff::REACHED_TILE_NUTR;
        }
        if (self.prev_sit & sit::NEAR_NUTR) == 0 && (next_sit & sit::NEAR_NUTR) != 0 {
            effects |= eff::NEAR_NUTR_GAINED;
        }
        if (self.prev_sit & sit::TILE_WARM) == 0 && (next_sit & sit::TILE_WARM) != 0 {
            effects |= eff::REACHED_TILE_WARM;
        }
        if (self.prev_sit & sit::ON_SHELTER) == 0 && (next_sit & sit::ON_SHELTER) != 0 {
            effects |= eff::REACHED_SHELTER;
        }
        if next.tile_shelter > self.prev_tile_shelter + 0.05 {
            effects |= eff::SHELTER_ROSE;
        }
        let now_warm = next.local_objects.iter().any(|o| o.is_warm_source());
        if !self.prev_had_warm && now_warm {
            effects |= eff::FIRE_STARTED;
        }
        let now_sharp = next.carrying.map(|c| c.sharpness).unwrap_or(0.0);
        if now_sharp > self.prev_carrying_sharp + 0.04 {
            effects |= eff::SHARP_ROSE;
        }
        let now_parts = next.carrying.map(|c| c.part_count).unwrap_or(0);
        if now_parts > self.prev_carrying_parts {
            effects |= eff::BOUND_COMPOSITE;
        }
        if (self.prev_sit & sit::ADJ_PLANT) == 0 && (next_sit & sit::ADJ_PLANT) != 0 {
            effects |= eff::ADJ_PLANT_GAINED;
        }
        if (self.prev_sit & sit::ADJ_FUEL) == 0 && (next_sit & sit::ADJ_FUEL) != 0 {
            effects |= eff::ADJ_FUEL_GAINED;
        }
        if (self.prev_sit & sit::ADJ_HARD) == 0 && (next_sit & sit::ADJ_HARD) != 0 {
            effects |= eff::ADJ_HARD_GAINED;
        }
        if (self.prev_sit & sit::ADJ_FAUNA) == 0 && (next_sit & sit::ADJ_FAUNA) != 0 {
            effects |= eff::ADJ_FAUNA_GAINED;
        }
        if next_food_dist < self.prev_food_dist && self.prev_food_dist < 255 {
            effects |= eff::FOOD_CLOSER;
        }
        if next_warm_dist < self.prev_warm_dist && self.prev_warm_dist < 255 {
            effects |= eff::WARM_CLOSER;
        }
        let next_sig_dist = Self::nearest_signal_dist(next);
        if next_sig_dist < self.prev_min_sig_dist && self.prev_min_sig_dist < 255 {
            effects |= eff::SIGNAL_CLOSER;
        }
        let next_mark_dist = Self::nearest_mark_dist(next);
        if next_mark_dist < self.prev_min_mark_dist && self.prev_min_mark_dist < 255 {
            effects |= eff::MARK_CLOSER;
        }
        if matches!(
            self.last_template,
            Some(ActionTemplate::EmitSignalA | ActionTemplate::EmitSignalB)
        ) {
            effects |= eff::SIGNAL_EMITTED;
        }
        if self.last_template == Some(ActionTemplate::MarkNearbySurface) {
            effects |= eff::SURFACE_MARKED;
        }
        if next.x != self.prev_x || next.y != self.prev_y {
            effects |= eff::MOVED;
        } else {
            let now_adj_nutr = next
                .local_objects
                .iter()
                .filter(|o| o.chebyshev_dist() <= 1)
                .map(|o| o.usable_nutrition())
                .fold(0.0f32, f32::max);
            if now_adj_nutr > self.prev_adj_usable_nutr + 0.04 {
                effects |= eff::MATTER_SOFTENED;
            }
        }

        let net_gain = net_value(&delta);

        if let Some(t) = self.last_template {
            self.causes.record(t.index(), self.prev_sit, next_sit);
            let noticeable = effects != 0 || net_gain > 0.015 || net_gain < -0.03;
            let learned = self.learn_action(t, self.prev_sit, effects, delta, noticeable);

            if let Some(run) = self.running_sequence.as_mut().filter(|r| r.lead_in > 0) {
                run.lead_in -= 1;
                self.record_episode(learned.unwrap_or(0), delta, net_gain);
            } else if let Some(run) = &mut self.running_sequence {
                run.steps += 1;
                run.net_gain += net_gain;
                run.effects |= effects;
                for k in 0..5 {
                    run.delta[k] += delta[k];
                }
                if self.plan_queue.is_empty() {
                    self.settle_running_sequence();
                }
            } else {
                self.record_episode(learned.unwrap_or(0), delta, net_gain);
            }
        }

        self.ticks_since_consolidate += 1;
        let resting = self.last_template == Some(ActionTemplate::Rest);
        if (resting && self.ticks_since_consolidate >= 8) || self.ticks_since_consolidate >= 40 {
            self.consolidate(next.tick);
        }
    }

    fn observe_social(
        &mut self,
        perception: &Perception,
        rng_seed: u64,
        audit_origins: &[AuditProvenance],
    ) {
        if !self.config.enable_social_copying {
            return;
        }
        self.learn_by_watching(perception, rng_seed);

        let mut h = mix64(rng_seed ^ 0x9e3779b97f4a7c15);
        let copy_p = if perception.age_ratio < 0.25 {
            0.06f32
        } else {
            0.02f32
        };

        // Observational copying from thriving nearby bodies (at most 1 copy per tick).
        for agent in &perception.nearby_agents {
            let s_u8 = agent.visible_schema;
            if s_u8 as usize >= NUM_TEMPLATES || agent.apparent_comfort < 0.48 {
                continue;
            }

            // Record visible step history BEFORE filtering on visible_effects so 2-step
            // sequences like (MoveToward/ApplyForce -> Eat/Harvest) are captured cleanly.
            let prev_step_opt = self
                .last_seen
                .iter()
                .find(|&&(eid, prev_s, prev_t)| {
                    eid == agent.entity_id
                        && prev_s < NUM_TEMPLATES as u8
                        && prev_s != s_u8
                        && (perception.tick == prev_t.saturating_add(1)
                            || perception.tick == prev_t.saturating_add(2))
                })
                .map(|&(_, ps, _)| ps);

            self.last_seen[self.last_seen_pos] = (agent.entity_id, s_u8, perception.tick);
            self.last_seen_pos = (self.last_seen_pos + 1) % self.last_seen.len();

            // Only something that visibly did something is worth copying, whatever it was.
            if agent.visible_effects == 0 {
                continue;
            }

            h = mix64(h.wrapping_add(agent.entity_id).wrapping_add(s_u8 as u64));
            let roll = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
            if roll > copy_p {
                continue;
            }

            // Look up strictly invisible provenance only for read-only audit stamping.
            let (orig_id, orig_gen, hops) = audit_origins
                .iter()
                .find(|ao| ao.entity_id == agent.entity_id && ao.schema == s_u8)
                .map(|ao| (ao.origin_body_id, ao.origin_gen, ao.cultural_hops.saturating_add(1)))
                .unwrap_or((agent.entity_id, self.self_gen, 1));

            // 10% realistic copying error: substitute a nearby physical schema index.
            h = mix64(h ^ 0xd1b54a32d192ed03);
            let err_roll = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
            let copied_idx = if err_roll < 0.10 {
                let delta = if (h & 1) == 0 { 1usize } else { NUM_TEMPLATES - 1 };
                (s_u8 as usize + delta) % NUM_TEMPLATES
            } else {
                s_u8 as usize
            };
            let copied_t = ActionTemplate::ALL[copied_idx];
            if !self.is_template_enabled(copied_t) {
                continue;
            }
            let new_id = self.insert_social_primitive(
                copied_t,
                agent.visible_effects,
                0.03,
                orig_id,
                orig_gen,
                hops,
            );

            // 2-step sequence chunk copying from the same thriving body across consecutive ticks.
            if err_roll >= 0.10 && self.ideas.len() < 96 {
                if let Some(prev_s) = prev_step_opt {
                    let prev_t = ActionTemplate::ALL[prev_s as usize];
                    if self.is_template_enabled(prev_t) {
                        let prev_id = self.insert_social_primitive(
                            prev_t,
                            0,
                            0.02,
                            orig_id,
                            orig_gen,
                            hops,
                        );
                        self.insert_social_chunk(
                            prev_id,
                            new_id,
                            agent.visible_effects,
                            orig_id,
                            orig_gen,
                            hops,
                        );
                    }
                }
            }
            break;
        }
    }

    fn telemetry(&self) -> MindTelemetry {
        let mut chunk_count = 0usize;
        let mut max_chunk_depth = 0u8;
        let mut positive_chunks = 0usize;
        let mut ancestor_ideas_active = 0usize;
        let mut ancestor_chunks_active = 0usize;
        let mut max_cultural_hops = 0u32;
        let mut oldest_active_origin_gen = self.self_gen;
        let mut lineages = Vec::new();
        for it in &self.ideas {
            if !lineages.contains(&it.lineage_id) {
                lineages.push(it.lineage_id);
            }
            if it.cultural_hops > 0 {
                ancestor_ideas_active += 1;
                if it.cultural_hops > max_cultural_hops {
                    max_cultural_hops = it.cultural_hops;
                }
                if it.origin_gen < oldest_active_origin_gen {
                    oldest_active_origin_gen = it.origin_gen;
                }
            }
            if matches!(it.body, IdeaBody::Chunk(_)) {
                chunk_count += 1;
                if it.depth > max_chunk_depth {
                    max_chunk_depth = it.depth;
                }
                if it.reality_score > 0.0 {
                    positive_chunks += 1;
                }
                if it.cultural_hops > 0 {
                    ancestor_chunks_active += 1;
                }
            }
        }
        let mut known_faces = 0usize;
        let mut positive_faces = 0usize;
        let mut negative_faces = 0usize;
        for f in &self.faces {
            if f.entity_id != 0 {
                known_faces += 1;
                if f.valence > 0.04 {
                    positive_faces += 1;
                } else if f.valence < -0.05 {
                    negative_faces += 1;
                }
            }
        }
        MindTelemetry {
            idea_count: self.ideas.len(),
            chunk_count,
            max_chunk_depth,
            positive_chunks,
            inventions: self.inventions,
            forgotten_count: self.forgotten_count,
            backward_chains_used: self.backward_chains_used,
            active_lineages: lineages.len(),
            copied_ideas_total: self.copied_ideas_total,
            reverse_eng_ideas_total: self.reverse_eng_ideas_total,
            ancestor_ideas_active,
            ancestor_chunks_active,
            max_cultural_hops,
            oldest_active_origin_gen,
            known_faces,
            positive_faces,
            negative_faces,
            signals_emitted: self.signals_emitted,
            marks_made: self.marks_made,
            learned_contexts: self
                .ideas
                .iter()
                .filter(|it| {
                    matches!(it.body, IdeaBody::Primitive(t) if it.precondition != t.physical_req())
                })
                .count(),
        }
    }

    fn has_active_template_idx(&self, template_idx: usize) -> bool {
        if template_idx >= NUM_TEMPLATES {
            return false;
        }
        self.has_active_template(ActionTemplate::ALL[template_idx])
    }

    fn last_executed_template_u8(&self) -> u8 {
        self.last_template.map(|t| t as u8).unwrap_or(255)
    }

    fn audit_origin_for_schema(&self, schema: u8) -> Option<(u64, u32, u32)> {
        if schema as usize >= NUM_TEMPLATES {
            return None;
        }
        let t = ActionTemplate::ALL[schema as usize];
        self.ideas
            .iter()
            .filter(|it| matches!(it.body, IdeaBody::Primitive(pt) if pt == t))
            .max_by_key(|it| it.cultural_hops)
            .map(|it| (it.origin_body_id, it.origin_gen, it.cultural_hops))
    }

    fn audit_cultural_ideas(&self) -> Vec<(String, bool, u32, u32, f32, u32)> {
        self.ideas
            .iter()
            .filter(|it| it.freshness > 0.15 && it.cultural_hops > 0)
            .map(|it| {
                let label = format_idea_label(&self.ideas, it.id, 0);
                let is_chunk = matches!(it.body, IdeaBody::Chunk(_));
                (
                    label,
                    is_chunk,
                    it.origin_gen,
                    it.cultural_hops,
                    it.reality_score,
                    it.uses,
                )
            })
            .collect()
    }

    fn has_retained_template_idx(&self, template_idx: usize) -> bool {
        if template_idx >= NUM_TEMPLATES {
            return false;
        }
        let target = ActionTemplate::ALL[template_idx];
        self.ideas
            .iter()
            .any(|it| it.freshness > 0.15 && self.idea_contains_template(it.id, target, 0))
    }

    fn audit_face_valence(&self, entity_id: u64) -> Option<f32> {
        self.face_valence(entity_id).map(|(v, _)| v)
    }
}

fn format_idea_label(ideas: &[Idea], id: u64, depth_guard: u8) -> String {
    if depth_guard > 4 {
        return "...".to_string();
    }
    let Some(it) = ideas.iter().find(|x| x.id == id) else {
        return "?".to_string();
    };
    match it.body {
        IdeaBody::Primitive(t) => format!("{:?}", t),
        IdeaBody::Chunk([a, b]) => format!(
            "{} -> {}",
            format_idea_label(ideas, a, depth_guard + 1),
            format_idea_label(ideas, b, depth_guard + 1)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_evicts_stalest_ideas_and_increments_forgotten() {
        let mut mind = GrowingIdeaMind::new();
        for i in 0..320u64 {
            mind.ideas.push(Idea {
                id: i + 1,
                lineage_id: i + 1,
                origin_body_id: 0,
                origin_gen: 0,
                cultural_hops: 0,
                source: IdeaSource::SelfInvented,
                depth: 2,
                precondition: 0,
                body: IdeaBody::Chunk([1, 2]),
                expected_effects: 0,
                expected_delta: [0.0; 5],
                reality_score: 0.1,
                uses: 1,
                freshness: if i < 128 { 0.05 } else { 0.95 },
                evidence: None,
            });
            mind.enforce_memory_cap();
        }
        assert_eq!(mind.ideas.len(), MAX_IDEAS);
        assert!(mind.forgotten_count > 100);
        assert!(
            mind.ideas.iter().all(|it| it.freshness > 0.5),
            "stale low-freshness ideas should have been forgotten first"
        );
    }

    #[test]
    fn unused_idea_decays_and_is_forgotten_while_active_idea_persists() {
        let mut mind = GrowingIdeaMind::new();
        mind.ideas.push(Idea {
            id: 1,
            lineage_id: 1,
            origin_body_id: 0,
            origin_gen: 0,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 1,
            precondition: 0,
            body: IdeaBody::Primitive(ActionTemplate::EatLocalNutritious),
            expected_effects: 0,
            expected_delta: [0.3, 0.0, 0.0, 0.0, 0.0],
            reality_score: 0.6,
            uses: 10,
            freshness: 0.85,
            evidence: None,
        });
        mind.ideas.push(Idea {
            id: 2,
            lineage_id: 2,
            origin_body_id: 0,
            origin_gen: 0,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 1,
            precondition: 0,
            body: IdeaBody::Primitive(ActionTemplate::ApplyForceNutritious),
            expected_effects: 0,
            expected_delta: [0.1, 0.0, 0.0, 0.0, 0.0],
            reality_score: 0.4,
            uses: 10,
            freshness: 0.85,
            evidence: None,
        });
        for _ in 0..85 {
            mind.refresh_idea_tree(1, 0.05, 0);
            mind.consolidate(0);
        }
        assert!(
            mind.has_active_template(ActionTemplate::EatLocalNutritious),
            "actively refreshed idea must persist"
        );
        assert!(
            !mind.has_active_template(ActionTemplate::ApplyForceNutritious),
            "unused idea must decay and be forgotten even below MAX_IDEAS"
        );
        assert!(mind.forgotten_count >= 1);
    }

    #[test]
    fn forgetting_child_prunes_orphan_chunk_cleanly() {
        let mut mind = GrowingIdeaMind::new();
        mind.ideas.push(Idea {
            id: 1,
            lineage_id: 1,
            origin_body_id: 0,
            origin_gen: 0,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 1,
            precondition: 0,
            body: IdeaBody::Primitive(ActionTemplate::MoveTowardNutritious),
            expected_effects: 0,
            expected_delta: [0.0; 5],
            reality_score: 0.3,
            uses: 2,
            freshness: 0.90,
            evidence: None,
        });
        mind.ideas.push(Idea {
            id: 2,
            lineage_id: 2,
            origin_body_id: 0,
            origin_gen: 0,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 1,
            precondition: 0,
            body: IdeaBody::Primitive(ActionTemplate::ApplyForceDryFuel),
            expected_effects: 0,
            expected_delta: [0.0; 5],
            reality_score: 0.3,
            uses: 2,
            freshness: 0.015,
            evidence: None,
        });
        mind.ideas.push(Idea {
            id: 3,
            lineage_id: 1,
            origin_body_id: 0,
            origin_gen: 0,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 2,
            precondition: 0,
            body: IdeaBody::Chunk([1, 2]),
            expected_effects: 0,
            expected_delta: [0.0; 5],
            reality_score: 0.4,
            uses: 2,
            freshness: 0.95,
            evidence: None,
        });
        mind.consolidate(0);
        assert_eq!(mind.ideas.len(), 1, "expired child and orphan chunk must both be pruned");
        assert_eq!(mind.ideas[0].id, 1);
        assert_eq!(mind.forgotten_count, 2);
    }

    /// A bare idea for tests: one action, given expected change, already well used.
    fn known(id: u64, t: ActionTemplate, expected_delta: [f32; 5], effects: u32) -> Idea {
        Idea {
            id,
            lineage_id: id,
            origin_body_id: 0,
            origin_gen: 0,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 1,
            precondition: t.physical_req(),
            body: IdeaBody::Primitive(t),
            expected_effects: effects,
            expected_delta,
            reality_score: 0.5,
            uses: 5,
            freshness: 0.9,
            evidence: None,
        }
    }

    #[test]
    fn one_gain_is_credited_to_earlier_steps_only_once() {
        let mut mind = GrowingIdeaMind::new();
        mind.ideas.push(known(1, ActionTemplate::Drop, [0.0; 5], eff::MOVED));
        let gain = [0.3, 0.0, 0.0, 0.0, 0.0];
        mind.record_episode(1, [0.0; 5], 0.0);
        mind.record_episode(999, gain, 0.66);
        let mut scores = vec![mind.ideas[0].reality_score];
        for tick in 0..4 {
            mind.consolidate(tick);
            scores.push(mind.ideas[0].reality_score);
        }
        assert!(scores[1] > scores[0], "the enabling step must be credited");
        assert!(
            scores[2..].iter().all(|s| *s == scores[1]),
            "the same gain must not be paid out again: {scores:?}"
        );
    }

    #[test]
    fn credit_never_reaches_a_step_that_came_later() {
        let mut mind = GrowingIdeaMind::new();
        mind.ideas.push(known(1, ActionTemplate::Drop, [0.0; 5], eff::MOVED));
        // Oldest episode in a full buffer is the gain; every later step is idea 1.
        mind.record_episode(999, [0.3, 0.0, 0.0, 0.0, 0.0], 0.66);
        for _ in 1..EPISODE_CAP {
            mind.record_episode(1, [0.0; 5], 0.0);
        }
        let before = mind.ideas[0].reality_score;
        mind.consolidate(0);
        assert_eq!(mind.ideas[0].reality_score, before);
    }

    #[test]
    fn chosen_action_learns_from_its_outcome_exactly_once() {
        let mut mind = GrowingIdeaMind::new();
        mind.ideas
            .push(known(1, ActionTemplate::Rest, [0.0, 0.5, 0.0, 0.0, 0.0], eff::WARMTH_ROSE));
        let at = |warmth: f32| Perception {
            energy: 0.9,
            warmth,
            integrity: 1.0,
            stamina: 0.9,
            ..Default::default()
        };
        let chosen = (0..200u64).any(|seed| {
            mind.decide(&at(0.2), seed);
            mind.last_template == Some(ActionTemplate::Rest)
        });
        assert!(chosen, "a strongly needed idea must be chosen sometimes");
        mind.observe_outcome(&at(0.3));
        let one_step = 0.5 * 0.72 + 0.1 * 0.28;
        let got = mind.ideas[0].expected_delta[1];
        assert!((got - one_step).abs() < 1e-4, "expected one learning step {one_step}, got {got}");
    }

    /// Runs the "walk to food, then eat" sequence `runs` times and returns its expected energy
    /// change before and after. `food_energy` is what eating gives each time.
    fn run_walk_eat_sequence(runs: usize, food_energy: f32) -> (f32, f32, GrowingIdeaMind) {
        use crate::interface::MatterView;
        let per = |food_dx: i8, energy: f32| Perception {
            x: (5 - food_dx) as usize,
            y: 5,
            world_width: 20,
            world_height: 20,
            energy,
            warmth: 0.9,
            integrity: 1.0,
            stamina: 1.0,
            strength: 1.0,
            local_objects: vec![MatterView {
                handle: 7,
                dx: food_dx,
                mass: 0.2,
                nutrition: 0.6,
                durability: 0.4,
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut mind = GrowingIdeaMind::new();
        let mut sequence = known(3, ActionTemplate::Rest, [0.15, 0.0, 0.0, 0.0, 0.0], 0);
        sequence.body = IdeaBody::Chunk([1, 2]);
        sequence.precondition = sit::NEAR_NUTR;
        sequence.depth = 2;
        let start = sequence.expected_delta[0];
        mind.ideas = vec![
            known(1, ActionTemplate::MoveTowardNutritious, [0.0; 5], eff::FOOD_CLOSER),
            known(2, ActionTemplate::EatLocalNutritious, [0.0; 5], eff::ENERGY_ROSE),
            sequence,
        ];
        mind.next_id = 4;
        let mut done = 0;
        for seed in 0..100_000u64 {
            if done == runs {
                break;
            }
            // Keep single actions uninteresting so only the sequence is under test.
            for it in mind.ideas.iter_mut().filter(|it| it.id != 3) {
                it.expected_delta = [0.0; 5];
                it.freshness = 0.9;
            }
            mind.decide(&per(1, 0.5), seed);
            if mind.plan_queue.is_empty() {
                continue; // a curiosity draw, not the sequence
            }
            mind.observe_outcome(&per(0, 0.5));
            mind.decide(&per(0, 0.5), seed);
            assert_eq!(mind.last_template, Some(ActionTemplate::EatLocalNutritious));
            mind.observe_outcome(&per(0, 0.5 + food_energy));
            done += 1;
        }
        assert_eq!(done, runs, "the sequence must still be worth choosing");
        let end = mind.ideas[mind.find_idea_idx(3).unwrap()].expected_delta[0];
        (start, end, mind)
    }

    #[test]
    fn sequence_that_always_pays_keeps_its_value() {
        // Each run gives 0.30 over two steps: exactly the 0.15 per step it promises.
        let (start, end, _) = run_walk_eat_sequence(30, 0.30);
        assert!((end - start).abs() < 0.01, "promised {start}, ended at {end}");
    }

    #[test]
    fn sequence_that_stops_paying_loses_its_value() {
        let (start, end, _) = run_walk_eat_sequence(3, 0.0);
        assert!(end < start * 0.6, "promised {start}, still at {end} after three empty runs");
    }

    /// Putting something down and eating once worked. Someone who first has to pick up a dry twig
    /// for it, and never finds food at their feet afterwards, must stop believing in it.
    #[test]
    fn a_sequence_reached_through_a_plan_learns_from_how_it_went() {
        use crate::interface::MatterView;
        let twig = MatterView {
            handle: 7,
            mass: 0.2,
            hardness: 0.3,
            flexibility: 0.1,
            moisture: 0.05,
            durability: 0.4,
            ..Default::default()
        };
        assert!(twig.is_dry_fuel());
        let see = |holding: bool| Perception {
            x: 5,
            y: 5,
            world_width: 20,
            world_height: 20,
            energy: 0.2,
            warmth: 0.9,
            integrity: 1.0,
            stamina: 1.0,
            strength: 1.0,
            carrying: holding.then_some(twig),
            local_objects: if holding { vec![] } else { vec![twig] },
            ..Default::default()
        };
        let mut mind = GrowingIdeaMind::new();
        let mut sequence = known(3, ActionTemplate::Rest, [0.15, 0.0, 0.0, 0.0, 0.0], 0);
        sequence.body = IdeaBody::Chunk([1, 2]);
        sequence.precondition = sit::CARRY_ANY;
        sequence.depth = 2;
        let start = sequence.expected_delta[0];
        mind.ideas = vec![
            known(1, ActionTemplate::Drop, [0.0; 5], 0),
            known(2, ActionTemplate::EatLocalNutritious, [0.0; 5], eff::ENERGY_ROSE),
            sequence,
            known(4, ActionTemplate::PickUpDryFuel, [0.0; 5], eff::GAINED_CARRY),
        ];
        mind.next_id = 5;
        for _ in 0..20 {
            mind.causes.record(ActionTemplate::PickUpDryFuel.index(), 0, sit::CARRY_ANY);
        }
        let mut done = 0;
        for seed in 0..10_000u64 {
            if done == 3 {
                break;
            }
            mind.plan_queue.clear();
            mind.running_sequence = None;
            mind.decide(&see(false), seed);
            if mind.plan_queue != [ActionTemplate::Drop, ActionTemplate::EatLocalNutritious] {
                continue; // a curiosity draw, not the plan
            }
            mind.observe_outcome(&see(true));
            mind.decide(&see(true), seed);
            assert_eq!(mind.last_template, Some(ActionTemplate::Drop));
            mind.observe_outcome(&see(false));
            mind.decide(&see(false), seed); // no food at their feet: the rest falls through
            done += 1;
        }
        assert_eq!(done, 3, "the sequence must be tried");
        let end = mind.ideas[mind.find_idea_idx(3).unwrap()].expected_delta[0];
        assert!(end < start * 0.6, "promised {start}, still at {end} after three failures");
    }

    #[test]
    fn finished_sequence_is_remembered_as_one_episode_with_its_whole_result() {
        let (_, _, mind) = run_walk_eat_sequence(1, 0.30);
        let kept: Vec<_> = mind.episodes.iter().filter(|e| e.valid).collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].idea_id, 3);
        assert!((kept[0].delta[0] - 0.30).abs() < 1e-4);
    }

    /// Lives through `n` outcomes of one action, resting often enough to reflect on them.
    /// `outcome` returns the situation and the change it brought.
    fn live_through(
        mind: &mut GrowingIdeaMind,
        t: ActionTemplate,
        n: u64,
        outcome: impl Fn(u64) -> (u64, [f32; 5]),
    ) {
        for k in 0..n {
            let (situation, delta) = outcome(mix64(k * 7919 + 1));
            mind.learn_action(t, situation | t.physical_req(), 0, delta, true);
            if k % 10 == 9 {
                mind.consolidate(k);
            }
        }
    }

    fn expectation(mind: &GrowingIdeaMind, t: ActionTemplate, situation: u64) -> [f32; 5] {
        let idx = mind.speakers(situation | t.physical_req())[t.index()].expect("an idea must apply");
        mind.ideas[idx].expected_delta
    }

    /// Situation bits that vary at random and have nothing to do with the outcome.
    fn unrelated(r: u64) -> u64 {
        r & (sit::HUNGRY | sit::NEAR_PLANT | sit::NEAR_HARD | sit::CARRY_ANY | sit::NEAR_AGENT)
    }

    #[test]
    fn learns_that_resting_warms_only_in_shelter() {
        let mut mind = GrowingIdeaMind::new();
        live_through(&mut mind, ActionTemplate::Rest, 200, |r| {
            let sheltered = r >> 60 & 1 == 1;
            let place = if sheltered { sit::ON_SHELTER } else { 0 };
            (unrelated(r) | place, [0.0, if sheltered { 0.05 } else { -0.02 }, 0.0, 0.0, 0.0])
        });
        let warmth = |s: u64| expectation(&mind, ActionTemplate::Rest, s)[1];
        assert!(warmth(sit::ON_SHELTER) > 0.04, "in shelter: {}", warmth(sit::ON_SHELTER));
        assert!(warmth(0) < -0.01, "outside: {}", warmth(0));
        assert_eq!(mind.telemetry().learned_contexts, 1, "only the condition that matters");
    }

    #[test]
    fn learns_that_striking_big_prey_alone_hurts() {
        let mut mind = GrowingIdeaMind::new();
        live_through(&mut mind, ActionTemplate::ApplyForceFauna, 400, |r| {
            let big = r >> 60 & 1 == 1;
            let company = r >> 61 & 1 == 1;
            let mut s = unrelated(r) & !sit::NEAR_AGENT;
            s |= if big { sit::NEAR_LARGE_FAUNA } else { 0 };
            s |= if company { sit::ADJ_AGENT } else { 0 };
            let hurt = if big && !company { -0.06 } else { 0.0 };
            (s, [if hurt < 0.0 { 0.0 } else { 0.10 }, 0.0, hurt, 0.0, 0.0])
        });
        let value = |s: u64| net_value(&expectation(&mind, ActionTemplate::ApplyForceFauna, s));
        assert!(value(sit::NEAR_LARGE_FAUNA) < -0.05, "big prey, alone");
        assert!(value(sit::NEAR_LARGE_FAUNA | sit::ADJ_AGENT) > 0.05, "big prey, in company");
        assert!(value(0) > 0.05, "small prey, alone");
    }

    #[test]
    fn a_bodily_state_is_never_treated_as_a_place_to_go() {
        // Eating is only worth it when very hungry; a well-fed body must not plan toward hunger.
        let mut mind = GrowingIdeaMind::new();
        let mut eat = known(1, ActionTemplate::EatLocalNutritious, [0.4, 0.0, 0.0, 0.0, 0.0], 0);
        eat.precondition |= sit::VERY_HUNGRY;
        mind.ideas.push(eat);
        let p = Perception {
            energy: 0.6,
            warmth: 0.9,
            integrity: 1.0,
            stamina: 1.0,
            ..Default::default()
        };
        for seed in 0..200 {
            mind.decide(&p, seed);
            assert_ne!(mind.last_template, Some(ActionTemplate::EatLocalNutritious));
        }
        assert_eq!(mind.telemetry().backward_chains_used, 0);
    }

    /// People at the given offsets; entity ids are 1, 2, 3...
    fn people_at(offsets: &[(i8, i8)]) -> Perception {
        use crate::interface::AgentView;
        Perception {
            x: 10,
            y: 10,
            world_width: 30,
            world_height: 30,
            energy: 0.9,
            warmth: 0.9,
            integrity: 1.0,
            stamina: 1.0,
            strength: 1.0,
            nearby_agents: offsets
                .iter()
                .enumerate()
                .map(|(i, &(dx, dy))| AgentView {
                    handle: i + 1,
                    entity_id: i as u64 + 1,
                    dx,
                    dy,
                    visible_schema: 255,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    /// A blank mind that feels `valences[i]` about person `i + 1`.
    fn blank_mind_feeling(valences: &[f32]) -> GrowingIdeaMind {
        let mut mind = GrowingIdeaMind::new();
        for (i, &valence) in valences.iter().enumerate() {
            mind.faces[i] = FaceEntry {
                entity_id: i as u64 + 1,
                valence,
                encounters: 1,
                last_seen_tick: 0,
            };
        }
        mind
    }

    /// Permanent guard for the First Rule: nothing we wrote may turn liking or disliking someone
    /// into an action. Flip every feeling and a mind that has learned nothing acts the same.
    #[test]
    fn flipping_every_feeling_never_changes_what_a_blank_mind_does() {
        let feelings = [0.045f32, -0.3, 0.2, -0.06];
        let flipped = feelings.map(|v| -v);
        let places = [
            [(1, 0), (0, -1), (3, 2), (-4, 1)],
            [(2, 2), (-1, 1), (1, -1), (0, 3)],
            [(-5, 0), (4, 4), (-2, -3), (1, 1)],
        ];
        let (mut a, mut b) = (blank_mind_feeling(&feelings), blank_mind_feeling(&flipped));
        let mut person_actions = 0;
        for seed in 0..3000u64 {
            let p = people_at(&places[seed as usize % places.len()]);
            assert_eq!(a.decide(&p, seed), b.decide(&p, seed), "seed {seed}");
            person_actions += u32::from(matches!(
                a.last_template,
                Some(
                    ActionTemplate::MoveTowardAgent
                        | ActionTemplate::MoveAwayFromAgent
                        | ActionTemplate::ApplyForceAgent
                )
            ));
        }
        assert!(person_actions > 100, "the test must exercise actions aimed at people");
    }

    #[test]
    fn what_counts_as_something_happening_never_depends_on_feelings() {
        let effects = [-0.3, 0.0, 0.3].map(|valence| {
            let mut mind = blank_mind_feeling(&[valence]);
            mind.decide(&people_at(&[(2, 0)]), 1);
            mind.last_template = Some(ActionTemplate::Rest);
            // The person walks a step further away; nothing else changes.
            mind.observe_outcome(&people_at(&[(3, 0)]));
            let noticed = mind.ideas.first().map_or(0, |it| it.expected_effects);
            noticed & !eff::CLOSENESS_ROSE
        });
        assert_eq!(effects, [0, 0, 0]);
    }

    #[test]
    fn attention_goes_to_the_strongest_feeling_then_to_the_nearest() {
        let p = people_at(&[(1, 0), (4, 0), (2, 0)]);
        let attended = |valences: &[f32]| {
            let mind = blank_mind_feeling(valences);
            let person = mind.attended_person(&p, |_| true).unwrap();
            (person.entity_id, mind.augment_face_bits(&p, 0))
        };
        assert_eq!(attended(&[0.1, -0.4, 0.2]), (2, sit::NEAR_FAMILIAR_BAD));
        assert_eq!(attended(&[-0.1, 0.4, -0.2]), (2, sit::NEAR_FAMILIAR_GOOD));
        assert_eq!(attended(&[0.0, 0.0, 0.0]), (1, 0));
    }

    /// A sharp stone beside a mind that has already tried everything many times.
    fn beside_a_stone(tick: u64, sharpness: f32) -> Perception {
        Perception {
            tick,
            local_objects: vec![MatterView {
                handle: 7,
                dx: 1,
                mass: 0.4,
                hardness: 0.8,
                sharpness,
                durability: 0.9,
                part_count: 1,
                ..Default::default()
            }],
            ..people_at(&[])
        }
    }

    /// How often a mind that has tried everything 40 times touches the stone, out of 2000 moments.
    fn touches(mind: &GrowingIdeaMind, p: &Perception) -> usize {
        (0..2000u64)
            .filter(|&seed| {
                let mut m = mind.clone();
                m.try_counts = [40; NUM_TEMPLATES];
                m.decide(p, seed);
                GrowingIdeaMind::touched_object(m.last_template.unwrap(), p).is_some()
            })
            .count()
    }

    #[test]
    fn an_unfamiliar_kind_of_object_is_touched_more_until_it_becomes_familiar() {
        let new_mind = GrowingIdeaMind::new();
        let mut used_to_it = new_mind.clone();
        for tick in 0..60 {
            used_to_it.get_used_to_objects(&beside_a_stone(tick, 0.2));
        }
        let new = touches(&new_mind, &beside_a_stone(60, 0.2));
        let familiar = touches(&used_to_it, &beside_a_stone(60, 0.2));
        let similar = touches(&used_to_it, &beside_a_stone(60, 0.3));
        let different = touches(&used_to_it, &beside_a_stone(60, 0.9));
        assert!(new > familiar * 3 / 2, "new {new}, familiar {familiar}");
        assert_eq!(similar, familiar, "a similar-looking stone is the same kind");
        assert_eq!(different, new, "a very different-looking stone is a new kind");

        let mut incurious = new_mind;
        incurious.config.enable_object_curiosity = false;
        let without = touches(&incurious, &beside_a_stone(60, 0.2));
        assert!(new > without * 3 / 2, "new {new}, control {without}");
    }

    #[test]
    fn unfamiliar_things_raise_exploration_of_an_experienced_mind() {
        let explores = |curious: bool| {
            let mut mind = GrowingIdeaMind::new();
            mind.config.enable_object_curiosity = curious;
            let mut rest = known(1, ActionTemplate::Rest, [0.0, 0.5, 0.0, 0.0, 0.0], 0);
            rest.uses = 100;
            mind.ideas = (2..10)
                .map(|id| known(id, ActionTemplate::EatCarried, [0.0; 5], 0))
                .chain([rest])
                .collect();
            let p = Perception {
                warmth: 0.2,
                ..beside_a_stone(1, 0.2)
            };
            (0..4000u64)
                .filter(|&seed| {
                    let mut m = mind.clone();
                    m.decide(&p, seed);
                    m.ideas.last().unwrap().uses == 100
                })
                .count()
        };
        let (curious, control) = (explores(true), explores(false));
        // One whole step of strangeness adds the curiosity weight, 0.14, to the chance of exploring.
        let added = (curious as f32 - control as f32) / 4000.0;
        assert!((added - 0.14).abs() < 0.03, "added {added}");
    }

    /// One of 256 clearly different-looking stones.
    fn stone_of_kind(tick: u64, kind: u64) -> Perception {
        let level = |place: u32| (kind / 4u64.pow(place) % 4) as f32 / 3.0;
        let mut p = beside_a_stone(tick, level(0));
        p.local_objects[0].moisture = level(1);
        p.local_objects[0].temperature = level(2);
        p.local_objects[0].decay = level(3);
        p
    }

    /// Nature shows one person about 100 kinds of things in a life (measured in live worlds).
    /// Everyday things must become familiar, or everything stays strange and curiosity means nothing.
    #[test]
    fn a_life_of_everyday_things_becomes_familiar() {
        let mut mind = GrowingIdeaMind::new();
        for tick in 0..400 {
            mind.get_used_to_objects(&stone_of_kind(tick, tick % 100));
        }
        for kind in 0..100 {
            let strange = mind.strangeness(&stone_of_kind(400, kind).local_objects[0]);
            assert!(strange < 0.5, "kind {kind} met four times still feels {strange} strange");
        }
    }

    #[test]
    fn memory_for_kinds_is_bounded_and_fades() {
        let mut mind = GrowingIdeaMind::new();
        for kind in 0..256 {
            mind.get_used_to_objects(&stone_of_kind(kind, kind));
        }
        assert_eq!(mind.kinds.len(), KIND_CAP);
        mind.decay_stale_kinds(256 + 481);
        assert!(mind.kinds.is_empty(), "kinds unseen for long are forgotten");
    }

    #[test]
    fn every_discovery_is_first_remembered_equally_firmly() {
        let first_memory = |t: ActionTemplate| {
            let mut mind = GrowingIdeaMind::new();
            mind.learn_action(t, t.physical_req(), eff::MOVED, [0.0; 5], true);
            mind.ideas[0].freshness
        };
        for t in ActionTemplate::ALL {
            assert_eq!(first_memory(t), first_memory(ActionTemplate::Rest), "{t:?}");
        }
    }

    /// Watching someone may show that their body gained something. It must never tell the watcher
    /// what fire, shelter or a cracked shell is good for: that has to be lived.
    #[test]
    fn a_copied_action_promises_only_what_was_seen_to_happen_to_a_body() {
        for bit in 0..32 {
            let seen = 1u32 << bit;
            let mut mind = GrowingIdeaMind::new();
            mind.insert_social_primitive(ActionTemplate::Rest, seen, 0.03, 1, 0, 1);
            let promises_something = mind.ideas[0].expected_delta != [0.0; 5];
            let body_gained = seen & (eff::ENERGY_ROSE | eff::WARMTH_ROSE) != 0;
            assert_eq!(promises_something, body_gained, "effect bit {bit}");
        }
    }

    /// A feeling is only a feeling: being afraid, hurt, angry, proud or caring must not decide what
    /// a person needs. Only the wish for company answers to closeness, its own feeling. If caring or
    /// pride ever becomes a felt need of its own, it may change that need and no other.
    #[test]
    fn no_feeling_decides_what_a_person_needs() {
        let needs_when = |change: fn(&mut crate::interface::FeelingSignals)| {
            let mut p = people_at(&[(1, 0)]);
            p.feelings.closeness = 0.5;
            change(&mut p.feelings);
            GrowingIdeaMind::need_weights(&p)
        };
        let calm = needs_when(|_| {});
        assert_eq!(needs_when(|f| f.fear = 1.0), calm, "fear");
        assert_eq!(needs_when(|f| f.unfairness = 1.0), calm, "being treated badly");
        assert_eq!(needs_when(|f| f.anger = 1.0), calm, "anger");
        assert_eq!(needs_when(|f| f.pride = 1.0), calm, "pride");
        assert_eq!(needs_when(|f| f.care = 1.0), calm, "care");
    }

    /// A hungry life beside a plant. Striking the plant often drops fruit; fruit also falls by
    /// itself now and then, whatever the person is doing. Returns what the person did whenever no
    /// food was in sight, after `learning` ticks of such a life.
    fn live_beside_a_plant(learning: u64, watched: u64) -> [u32; NUM_TEMPLATES] {
        let at = |food: Option<i8>, energy: f32, tick: u64| {
            let mut p = Perception {
                tick,
                x: 5,
                y: 5,
                world_width: 20,
                world_height: 20,
                energy,
                warmth: 0.9,
                integrity: 1.0,
                stamina: 1.0,
                strength: 1.0,
                ..Default::default()
            };
            p.local_objects.push(MatterView {
                handle: 1,
                dx: 1,
                mass: 2.0,
                hardness: 0.5,
                durability: 0.9,
                is_living_plant: true,
                ..Default::default()
            });
            if let Some(dx) = food {
                p.local_objects.push(MatterView {
                    handle: 2,
                    dx,
                    mass: 0.2,
                    nutrition: 0.6,
                    durability: 0.4,
                    ..Default::default()
                });
            }
            p
        };
        let mut mind = GrowingIdeaMind::new();
        let mut did = [0u32; NUM_TEMPLATES];
        let mut food: Option<i8> = None;
        for tick in 0..learning + watched {
            let luck = mix64(tick * 7919 + 3) % 100;
            let action = mind.decide(&at(food, 0.3, tick), tick * 31 + 7);
            if tick >= learning && food.is_none() {
                did[mind.last_template.unwrap().index()] += 1;
            }
            let mut energy = 0.3;
            match (action, food) {
                (Action::Eat(_), Some(0)) => {
                    energy = 0.6;
                    food = None;
                }
                (Action::Move(dx, _), Some(d)) => {
                    let d = d - dx;
                    food = (d.unsigned_abs() <= 4).then_some(d);
                }
                (Action::ApplyForceMatter(1), None) if luck < 50 => food = Some(2),
                (_, None) if luck < 4 => food = Some(2),
                _ => {}
            }
            mind.observe_outcome(&at(food, energy, tick + 1));
        }
        did
    }

    #[test]
    fn what_merely_happened_at_the_same_time_is_never_used_to_get_food() {
        let did = live_beside_a_plant(1500, 1500);
        let total: u32 = did.iter().sum();
        let share = |ts: &[ActionTemplate]| {
            ts.iter().map(|t| did[t.index()]).sum::<u32>() as f32 / total as f32
        };
        let strikes = share(&[ActionTemplate::ApplyForcePlant]);
        let voices = share(&[ActionTemplate::EmitSignalA, ActionTemplate::EmitSignalB]);
        assert!(strikes > 0.6, "striking the plant is what brings fruit: {strikes}");
        assert!(voices < 0.08, "sounds never brought any: {voices}");
    }

    /// Eyes can tell a full plant from a stripped one, and that is all: nothing suggests that a
    /// full plant is good for anything. A mind that has lived nothing favours neither.
    #[test]
    fn a_blank_mind_does_not_favour_full_plants() {
        let plant = |dx: i8, growth: f32| MatterView {
            handle: dx as usize,
            dx,
            mass: 2.0,
            hardness: 0.5,
            durability: 0.8,
            is_living_plant: true,
            growth,
            ..Default::default()
        };
        let p = Perception {
            energy: 0.2,
            warmth: 0.9,
            integrity: 1.0,
            stamina: 1.0,
            strength: 1.0,
            world_width: 20,
            world_height: 20,
            local_objects: vec![plant(0, 0.2), plant(1, 0.9)],
            ..Default::default()
        };
        let mut strikes = [0u32; 2];
        for seed in 0..20_000 {
            let mut mind = GrowingIdeaMind::new();
            mind.decide(&p, seed);
            match mind.last_template {
                Some(ActionTemplate::ApplyForcePlant) => strikes[0] += 1,
                Some(ActionTemplate::ApplyForceFullPlant) => strikes[1] += 1,
                _ => {}
            }
        }
        let ratio = strikes[1] as f32 / strikes[0] as f32;
        assert!(strikes[0] > 200 && (0.8..1.25).contains(&ratio), "any plant, full plant: {strikes:?}");
    }

    /// What a still watcher sees: a person two steps away with a full plant beside them, and
    /// perhaps a fruit fallen next to that person.
    fn watching(tick: u64, did: Option<ActionTemplate>, fruit: bool, comfort: f32) -> Perception {
        let mut p = beside_a_full_plant(tick, 3);
        if fruit {
            p.local_objects.push(MatterView {
                handle: 2,
                dx: 3,
                mass: 0.2,
                nutrition: 0.6,
                durability: 0.4,
                ..Default::default()
            });
        }
        p.nearby_agents.push(AgentView {
            handle: 9,
            entity_id: 9,
            dx: 2,
            visible_schema: did.map_or(255, |t| t.index() as u8),
            visible_effects: eff::MOVED,
            apparent_comfort: comfort,
            ..Default::default()
        });
        p
    }

    fn beside_a_full_plant(tick: u64, dx: i8) -> Perception {
        Perception {
            tick,
            x: 5,
            y: 5,
            world_width: 20,
            world_height: 20,
            energy: 0.3,
            warmth: 0.9,
            integrity: 1.0,
            stamina: 1.0,
            strength: 1.0,
            local_objects: vec![MatterView {
                handle: 1,
                dx,
                mass: 2.0,
                hardness: 0.5,
                durability: 0.9,
                is_living_plant: true,
                growth: 0.9,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    /// Watches one person for `ticks`. Fruit falls beside them with `when_striking` percent chance
    /// as they strike the plant, and with `otherwise` percent as they do anything else.
    fn watch(mind: &mut GrowingIdeaMind, from: u64, ticks: u64, when_striking: u64, otherwise: u64) {
        use ActionTemplate::*;
        for tick in from..from + ticks {
            let r = mix64(tick * 7919 + 5);
            let did = [ApplyForceFullPlant, MoveExplore, Rest, EmitSignalA][(r % 4) as usize];
            let chance = if did == ApplyForceFullPlant { when_striking } else { otherwise };
            // Every other moment the fruit is gone again, and nothing happens.
            let fruit = tick % 2 == 1 && (r >> 20) % 100 < chance;
            let did = (tick % 2 == 1).then_some(did);
            mind.observe_social(&watching(tick, did, fruit, 0.8), r, &[]);
            if tick % 40 == 39 {
                mind.consolidate(tick);
            }
        }
    }

    /// How surely this mind expects food to appear if it strikes the full plant next to it.
    fn belief_in_striking(mind: &GrowingIdeaMind) -> f32 {
        let mut only_striking = [NEVER; NUM_TEMPLATES];
        only_striking[ActionTemplate::ApplyForceFullPlant.index()] = sit::ADJ_FULL_PLANT;
        mind.causes
            .routes(sit::ADJ_FULL_PLANT | sit::NEAR_FULL_PLANT, sit::NEAR_NUTR, &only_striking)
            .chance(sit::NEAR_NUTR)
    }

    /// A child that knows how to walk to food and eat it, but has never struck a plant, sees
    /// someone else do it. Hungry beside a full plant, it does the same.
    #[test]
    fn a_child_that_watched_someone_get_food_does_the_same_when_hungry() {
        let strikes = |watches: bool| {
            let mut struck = 0;
            for child in 0..200u64 {
                let mut mind = GrowingIdeaMind::new();
                let walk = ActionTemplate::MoveTowardNutritious;
                let eat = ActionTemplate::EatLocalNutritious;
                mind.ideas = vec![
                    known(1, walk, [0.0; 5], eff::REACHED_TILE_NUTR),
                    known(2, eat, [0.3, 0.0, 0.0, 0.0, 0.0], eff::ENERGY_ROSE),
                ];
                mind.next_id = 3;
                for _ in 0..30 {
                    mind.causes.record(walk.index(), sit::NEAR_NUTR, sit::NEAR_NUTR | sit::TILE_NUTR);
                }
                if watches {
                    watch(&mut mind, child * 10_000, 600, 50, 2);
                }
                mind.decide(&beside_a_full_plant(child * 10_000 + 700, 1), child);
                struck += u32::from(mind.last_template == Some(ActionTemplate::ApplyForceFullPlant));
            }
            struck
        };
        let (watched, alone) = (strikes(true), strikes(false));
        // Without having watched, only curiosity leads there.
        assert!(watched >= 120 && watched >= 2 * alone, "of 200: watched {watched}, alone {alone}");
    }

    #[test]
    fn watching_failures_lowers_belief() {
        let mut mind = GrowingIdeaMind::new();
        watch(&mut mind, 0, 800, 60, 2);
        let before = belief_in_striking(&mind);
        watch(&mut mind, 800, 1600, 2, 2);
        let after = belief_in_striking(&mind);
        assert!(before > 0.3 && after < before * 0.6, "{before} -> {after}");
    }

    #[test]
    fn watching_a_coincidence_teaches_nothing() {
        let mut mind = GrowingIdeaMind::new();
        watch(&mut mind, 0, 3000, 30, 30);
        let belief = belief_in_striking(&mind);
        assert!(belief < 0.1, "{belief}");
    }

    /// How someone looks or feels changes nothing about what their action is seen to bring, and
    /// what comes into view because the watcher itself moved is never put down to them.
    #[test]
    fn nothing_unseen_leaks_into_what_is_learned_by_watching() {
        let strike = ActionTemplate::ApplyForceFullPlant;
        let learn = |comfort: f32, watcher_moves: bool, config: MindConfig| {
            let mut mind = GrowingIdeaMind::new_with_config(1, 0, config);
            mind.ideas = vec![known(1, strike, [0.0; 5], 0)];
            mind.next_id = 2;
            for t in 0..200u64 {
                mind.observe_social(&watching(2 * t, None, false, comfort), 2 * t, &[]);
                let mut after = watching(2 * t + 1, Some(strike), false, comfort);
                if watcher_moves {
                    after.x += 1;
                    after.local_objects.iter_mut().for_each(|o| o.dx -= 1);
                    after.nearby_agents[0].dx -= 1;
                }
                // Fruit lying three steps beyond the person.
                after.local_objects.push(MatterView {
                    handle: 2,
                    dx: after.nearby_agents[0].dx - 1,
                    dy: 3,
                    mass: 0.2,
                    nutrition: 0.6,
                    durability: 0.4,
                    ..Default::default()
                });
                mind.observe_social(&after, 2 * t + 1, &[]);
            }
            belief_in_striking(&mind)
        };
        let still = learn(0.9, false, MindConfig::default());
        assert!(still > 0.8, "a still watcher sees it come: {still}");
        assert_eq!(still, learn(0.1, false, MindConfig::default()), "looks change nothing");
        assert_eq!(learn(0.9, true, MindConfig::default()), 0.0, "its own step brought it into view");
        let off = MindConfig { enable_social_copying: false, ..Default::default() };
        assert_eq!(learn(0.9, false, off), 0.0);
    }
}
