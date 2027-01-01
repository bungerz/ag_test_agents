//! GrowingIdeaMind: blank-at-birth autonomous causal learner with backward chaining,
//! delayed credit assignment, hierarchical rest chunking, and natural forgetting.

use crate::idea::{
    eff, encode_situation, sit, ActionTemplate, Idea, IdeaBody, IdeaSource, MAX_IDEAS,
    NUM_TEMPLATES,
};
use crate::interface::{Action, AuditProvenance, AutonomousMind, MindTelemetry, Perception};

#[inline]
fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

const EPISODE_CAP: usize = 64;
const FACE_CAP: usize = 16;

/// Feature toggles for clean matched-seed scientific controls (default: all enabled).
#[derive(Clone, Copy, Debug)]
pub struct MindConfig {
    pub enable_social_copying: bool,
    pub enable_face_memory: bool,
    pub enable_signals: bool,
    pub enable_marks: bool,
    pub enable_give: bool,
}

impl Default for MindConfig {
    fn default() -> Self {
        Self {
            enable_social_copying: true,
            enable_face_memory: true,
            enable_signals: true,
            enable_marks: true,
            enable_give: true,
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

#[derive(Clone, Copy, Debug, Default)]
struct HeardEcho {
    sender_id: u64,
    x: usize,
    y: usize,
    token: u8,
    heard_tick: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct EpisodeEntry {
    idea_id: u64,
    effects: u32,
    delta: [f32; 5],
    net_gain: f32,
    valid: bool,
    credited: bool,
    had_near_agent: bool,
}

const TAG_ONLY_EFFECTS: u32 = eff::SIGNAL_EMITTED | eff::SURFACE_MARKED | eff::GAVE_ITEM;
const DELAYED_LINK_EFFECTS: u32 = eff::SIGNAL_EMITTED
    | eff::SURFACE_MARKED
    | eff::GAVE_ITEM
    | eff::SIGNAL_CLOSER
    | eff::MARK_CLOSER;

/// Completely blank-at-birth general learner.
/// Contains zero preloaded survival policies or social concepts.
#[derive(Clone, Debug)]
pub struct GrowingIdeaMind {
    pub ideas: Vec<Idea>,
    next_id: u64,
    try_counts: [u32; NUM_TEMPLATES],
    /// Short-term episodic ring buffer for rest consolidation & chunk discovery.
    episodes: Vec<EpisodeEntry>,
    ep_cursor: usize,
    /// Previous step snapshot for honest outcome comparison.
    prev_sit: u64,
    prev_food_dist: u8,
    prev_warm_dist: u8,
    prev_min_sig_dist: u8,
    prev_min_mark_dist: u8,
    prev_min_bad_dist: u8,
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
    last_idea_id: Option<u64>,
    /// Multi-step plan queue (from backward chaining or chunk expansion).
    plan_queue: Vec<(u64, ActionTemplate)>,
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
    gives_made: u64,
    ticks_since_consolidate: u32,
    /// Small memory of recent situation novelty for curiosity.
    recent_sits: [u64; 16],
    recent_sit_pos: usize,
    /// Short observational buffer of recently seen `(entity_id, schema, tick)` for 2-step copying.
    last_seen: [(u64, u8, u64); 8],
    last_seen_pos: usize,
    /// Bounded associative face memory (raw lived valence per encountered individual).
    faces: [FaceEntry; FACE_CAP],
    /// Short-lived auditory working memory so heard sounds stay actionable across multiple steps.
    heard_echoes: [HeardEcho; 4],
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
        Self {
            ideas: Vec::new(),
            next_id: 1,
            try_counts: [0; NUM_TEMPLATES],
            episodes: vec![EpisodeEntry::default(); EPISODE_CAP],
            ep_cursor: 0,
            prev_sit: 0,
            prev_food_dist: 255,
            prev_warm_dist: 255,
            prev_min_sig_dist: 255,
            prev_min_mark_dist: 255,
            prev_min_bad_dist: 255,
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
            last_idea_id: None,
            plan_queue: Vec::new(),
            explore_dir: (1, 0),
            explore_ttl: 0,
            inventions: 0,
            forgotten_count: 0,
            backward_chains_used: 0,
            copied_ideas_total: 0,
            reverse_eng_ideas_total: 0,
            signals_emitted: 0,
            marks_made: 0,
            gives_made: 0,
            ticks_since_consolidate: 0,
            recent_sits: [0; 16],
            recent_sit_pos: 0,
            last_seen: [(0, 255, u64::MAX); 8],
            last_seen_pos: 0,
            faces: [FaceEntry::default(); FACE_CAP],
            heard_echoes: [HeardEcho::default(); 4],
            self_body_id: body_id,
            self_gen: generation,
            config,
        }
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
            ActionTemplate::GiveCarried => self.config.enable_give,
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

    fn record_heard_signals(&mut self, p: &Perception) {
        if !self.config.enable_signals {
            return;
        }
        let max_x = p.world_width.saturating_sub(1) as i32;
        let max_y = p.world_height.saturating_sub(1) as i32;
        for s in &p.heard_signals {
            if s.token != 1 && s.token != 2 {
                continue;
            }
            let sx = (p.x as i32 + s.dx as i32).clamp(0, max_x) as usize;
            let sy = (p.y as i32 + s.dy as i32).clamp(0, max_y) as usize;
            if let Some(slot) = self
                .heard_echoes
                .iter_mut()
                .find(|e| e.sender_id == s.sender_id && e.token == s.token)
            {
                slot.x = sx;
                slot.y = sy;
                slot.heard_tick = p.tick;
                continue;
            }
            let mut pick = 0usize;
            let mut oldest = u64::MAX;
            for (i, e) in self.heard_echoes.iter().enumerate() {
                if e.token == 0 {
                    pick = i;
                    break;
                }
                if e.heard_tick < oldest {
                    oldest = e.heard_tick;
                    pick = i;
                }
            }
            self.heard_echoes[pick] = HeardEcho {
                sender_id: s.sender_id,
                x: sx,
                y: sy,
                token: s.token,
                heard_tick: p.tick,
            };
        }
    }

    fn active_echo_for_token(&self, p: &Perception, token: u8) -> Option<(i8, i8)> {
        if !self.config.enable_signals {
            return None;
        }
        self.heard_echoes
            .iter()
            .filter(|e| {
                e.token == token
                    && p.tick.saturating_sub(e.heard_tick) <= 6
                    && (e.x != p.x || e.y != p.y)
            })
            .max_by_key(|e| e.heard_tick)
            .map(|e| {
                (
                    (e.x as i32 - p.x as i32).clamp(-127, 127) as i8,
                    (e.y as i32 - p.y as i32).clamp(-127, 127) as i8,
                )
            })
    }

    fn augment_sensory_bits(&self, p: &Perception, mut sit_bits: u64) -> u64 {
        if self.config.enable_face_memory {
            for a in &p.nearby_agents {
                if let Some((val, enc)) = self.face_valence(a.entity_id) {
                    if val > 0.04 && enc >= 2 {
                        sit_bits |= sit::NEAR_FAMILIAR_GOOD;
                    }
                    if val < -0.05 {
                        sit_bits |= sit::NEAR_FAMILIAR_BAD;
                    }
                }
            }
        }
        if self.active_echo_for_token(p, 1).is_some() {
            sit_bits |= sit::HEARD_SIG_A;
        }
        if self.active_echo_for_token(p, 2).is_some() {
            sit_bits |= sit::HEARD_SIG_B;
        }
        sit_bits
    }

    #[inline]
    fn nearest_signal_dist(&self, p: &Perception) -> u8 {
        let live = p
            .heard_signals
            .iter()
            .map(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
            .min()
            .unwrap_or(255);
        if !self.config.enable_signals {
            return live;
        }
        let echo = self
            .heard_echoes
            .iter()
            .filter(|e| (e.token == 1 || e.token == 2) && p.tick.saturating_sub(e.heard_tick) <= 6)
            .map(|e| {
                e.x.abs_diff(p.x).max(e.y.abs_diff(p.y)).min(255) as u8
            })
            .min()
            .unwrap_or(255);
        live.min(echo)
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

    #[inline]
    fn nearest_bad_agent_dist(&self, p: &Perception) -> u8 {
        if !self.config.enable_face_memory {
            return 255;
        }
        p.nearby_agents
            .iter()
            .filter(|a| self.face_valence(a.entity_id).map(|(v, _)| v < -0.05).unwrap_or(false))
            .map(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()))
            .min()
            .unwrap_or(255)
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

    /// Maps an `ActionTemplate` to a concrete physical `Action` using only current `Perception`.
    fn ground_template(&mut self, t: ActionTemplate, p: &Perception, rng_seed: u64) -> Action {
        let strength = p.strength.max(0.2);
        let lift_cap = strength * 1.15;
        let has_carry = p.carrying.is_some();

        let closest = |pred: &dyn Fn(&crate::interface::MatterView) -> bool| {
            p.local_objects
                .iter()
                .filter(|o| pred(o))
                .min_by_key(|o| o.chebyshev_dist())
                .copied()
        };

        let step_toward = |dx: i8, dy: i8| Action::Move(dx.signum(), dy.signum());

        match t {
            ActionTemplate::EatCarried => {
                if has_carry {
                    Action::Eat(None)
                } else {
                    Action::Idle
                }
            }
            ActionTemplate::EatLocalNutritious => closest(&|o| o.chebyshev_dist() == 0 && o.usable_nutrition() >= 0.05)
                .map(|o| Action::Eat(Some(o.handle)))
                .unwrap_or(Action::Idle),
            ActionTemplate::PickUpNutritious => {
                if has_carry {
                    Action::Idle
                } else {
                    closest(&|o| {
                        o.chebyshev_dist() <= 1
                            && !o.is_living_plant
                            && !o.is_fauna
                            && o.mass <= lift_cap
                            && o.usable_nutrition() >= 0.06
                    })
                    .map(|o| Action::PickUp(o.handle))
                    .unwrap_or(Action::Idle)
                }
            }
            ActionTemplate::PickUpHard => {
                if has_carry {
                    Action::Idle
                } else {
                    closest(&|o| {
                        o.chebyshev_dist() <= 1
                            && !o.is_living_plant
                            && !o.is_fauna
                            && o.mass <= lift_cap
                            && o.hardness >= 0.55
                    })
                    .map(|o| Action::PickUp(o.handle))
                    .unwrap_or(Action::Idle)
                }
            }
            ActionTemplate::PickUpFlexible => {
                if has_carry {
                    Action::Idle
                } else {
                    closest(&|o| {
                        o.chebyshev_dist() <= 1
                            && !o.is_living_plant
                            && !o.is_fauna
                            && o.mass <= lift_cap
                            && o.flexibility >= 0.45
                    })
                    .map(|o| Action::PickUp(o.handle))
                    .unwrap_or(Action::Idle)
                }
            }
            ActionTemplate::PickUpDryFuel => {
                if has_carry {
                    Action::Idle
                } else {
                    closest(&|o| o.chebyshev_dist() <= 1 && o.mass <= lift_cap && o.is_dry_fuel())
                        .map(|o| Action::PickUp(o.handle))
                        .unwrap_or(Action::Idle)
                }
            }
            ActionTemplate::PickUpWarm => {
                if has_carry {
                    Action::Idle
                } else {
                    closest(&|o| {
                        o.chebyshev_dist() <= 1
                            && !o.is_living_plant
                            && !o.is_fauna
                            && o.mass <= lift_cap
                            && o.is_warm_source()
                    })
                    .map(|o| Action::PickUp(o.handle))
                    .unwrap_or(Action::Idle)
                }
            }
            ActionTemplate::Drop => {
                if has_carry {
                    Action::Drop
                } else {
                    Action::Idle
                }
            }
            ActionTemplate::PlaceCarried => {
                if has_carry {
                    Action::PlaceCarried
                } else {
                    Action::Idle
                }
            }
            ActionTemplate::ApplyForcePlant => {
                closest(&|o| o.chebyshev_dist() <= 1 && o.is_living_plant)
                    .map(|o| Action::ApplyForceMatter(o.handle))
                    .unwrap_or(Action::Idle)
            }
            ActionTemplate::ApplyForceHard => {
                closest(&|o| {
                    o.chebyshev_dist() <= 1 && !o.is_living_plant && !o.is_fauna && o.hardness >= 0.65
                })
                .map(|o| Action::ApplyForceMatter(o.handle))
                .unwrap_or(Action::Idle)
            }
            ActionTemplate::ApplyForceDryFuel => {
                closest(&|o| o.chebyshev_dist() <= 1 && o.is_dry_fuel())
                    .map(|o| Action::ApplyForceMatter(o.handle))
                    .unwrap_or(Action::Idle)
            }
            ActionTemplate::ApplyForceNutritious => {
                closest(&|o| {
                    o.chebyshev_dist() <= 1
                        && !o.is_living_plant
                        && !o.is_fauna
                        && o.usable_nutrition() >= 0.08
                })
                .map(|o| Action::ApplyForceMatter(o.handle))
                .unwrap_or(Action::Idle)
            }
            ActionTemplate::ApplyForceFauna => {
                closest(&|o| o.chebyshev_dist() <= 1 && o.is_fauna)
                    .map(|o| Action::ApplyForceMatter(o.handle))
                    .unwrap_or(Action::Idle)
            }
            ActionTemplate::BindFlexible => {
                if has_carry {
                    closest(&|o| {
                        o.chebyshev_dist() <= 1
                            && !o.is_living_plant
                            && !o.is_fauna
                            && o.flexibility >= 0.45
                    })
                    .map(|o| Action::Bind(o.handle))
                    .unwrap_or(Action::Idle)
                } else {
                    Action::Idle
                }
            }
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
                let target = if self.config.enable_face_memory {
                    p.nearby_agents
                        .iter()
                        .filter(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()) >= 2)
                        .max_by(|a, b| {
                            let da = a.dx.unsigned_abs().max(a.dy.unsigned_abs()) as f32;
                            let db = b.dx.unsigned_abs().max(b.dy.unsigned_abs()) as f32;
                            let va = self.face_valence(a.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                            let vb = self.face_valence(b.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                            (va * 2.0 - da * 0.15)
                                .partial_cmp(&(vb * 2.0 - db * 0.15))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                } else {
                    p.nearby_agents
                        .iter()
                        .filter(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()) >= 2)
                        .min_by_key(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()))
                };
                target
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
                .map(|s| (s.dx, s.dy))
                .or_else(|| self.active_echo_for_token(p, 1))
                .map(|(dx, dy)| step_toward(dx, dy))
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveTowardSignalB => p
                .heard_signals
                .iter()
                .filter(|s| s.token == 2)
                .min_by_key(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
                .map(|s| (s.dx, s.dy))
                .or_else(|| self.active_echo_for_token(p, 2))
                .map(|(dx, dy)| step_toward(dx, dy))
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveAwayFromSignalA => p
                .heard_signals
                .iter()
                .filter(|s| s.token == 1)
                .min_by_key(|s| s.dx.unsigned_abs().max(s.dy.unsigned_abs()))
                .map(|s| (s.dx, s.dy))
                .or_else(|| self.active_echo_for_token(p, 1))
                .map(|(dx, dy)| {
                    let rx = -dx.signum();
                    let ry = -dy.signum();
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
                .map(|s| (s.dx, s.dy))
                .or_else(|| self.active_echo_for_token(p, 2))
                .map(|(dx, dy)| {
                    let rx = -dx.signum();
                    let ry = -dy.signum();
                    if rx == 0 && ry == 0 {
                        self.explore_move(p, rng_seed)
                    } else {
                        Action::Move(rx, ry)
                    }
                })
                .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MarkNearbySurface => closest(&|o| {
                o.chebyshev_dist() <= 1
                    && !o.is_living_plant
                    && !o.is_fauna
                    && o.durability >= 0.25
            })
            .map(|o| {
                self.marks_made += 1;
                Action::MarkSurface(o.handle, [1, 0, 0, 0], 1)
            })
            .unwrap_or(Action::Idle),
            ActionTemplate::MoveTowardMarked => closest(&|o| {
                o.mark_len > 0 && o.mark_clarity >= 0.15 && o.chebyshev_dist() >= 1
            })
            .map(|o| step_toward(o.dx, o.dy))
            .unwrap_or_else(|| self.explore_move(p, rng_seed)),
            ActionTemplate::MoveAwayFromAgent => {
                let target = if self.config.enable_face_memory {
                    p.nearby_agents
                        .iter()
                        .filter(|a| self.face_valence(a.entity_id).map(|(v, _)| v < -0.05).unwrap_or(false))
                        .min_by(|a, b| {
                            let va = self.face_valence(a.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                            let vb = self.face_valence(b.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                            va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .or_else(|| {
                            p.nearby_agents
                                .iter()
                                .min_by_key(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()))
                        })
                } else {
                    p.nearby_agents
                        .iter()
                        .min_by_key(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()))
                };
                target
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
                let target = if self.config.enable_face_memory {
                    p.nearby_agents
                        .iter()
                        .filter(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()) <= 1)
                        .min_by(|a, b| {
                            let va = self.face_valence(a.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                            let vb = self.face_valence(b.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                            va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                        })
                } else {
                    p.nearby_agents
                        .iter()
                        .find(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()) <= 1)
                };
                target
                    .map(|a| Action::ApplyForceAgent(a.handle))
                    .unwrap_or(Action::Idle)
            }
            ActionTemplate::GiveCarried => {
                if !has_carry {
                    Action::Idle
                } else {
                    let target = if self.config.enable_face_memory {
                        p.nearby_agents
                            .iter()
                            .filter(|a| {
                                a.dx.unsigned_abs().max(a.dy.unsigned_abs()) <= 1
                                    && !a.carrying_any
                            })
                            .max_by(|a, b| {
                                let va =
                                    self.face_valence(a.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                                let vb =
                                    self.face_valence(b.entity_id).map(|(v, _)| v).unwrap_or(0.0);
                                va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                            })
                    } else {
                        p.nearby_agents.iter().find(|a| {
                            a.dx.unsigned_abs().max(a.dy.unsigned_abs()) <= 1 && !a.carrying_any
                        })
                    };
                    if let Some(a) = target {
                        self.gives_made += 1;
                        Action::GiveCarried(a.handle)
                    } else {
                        Action::Idle
                    }
                }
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
        let alarm_boost = if p.feelings.fear > 0.30 || p.feelings.unfairness > 0.20 {
            0.18 * (p.feelings.fear + p.feelings.unfairness).min(1.0)
        } else {
            0.0
        };
        let w_close = (1.0 - p.feelings.closeness).max(0.0) * 0.08 * bodily_ok + alarm_boost;
        [w_energy, w_warmth, w_integ, w_stam, w_close]
    }

    /// Returns whether an idea's learned preconditions are currently met.
    #[inline]
    fn can_run_idea(&self, idea: &Idea, sit_bits: u64) -> bool {
        (sit_bits & idea.precondition) == idea.precondition
    }

    /// Expands an Idea (possibly hierarchical Chunk) into executable `(idea_id, ActionTemplate)` steps.
    fn expand_idea(&self, id: u64, out: &mut Vec<(u64, ActionTemplate)>, depth_guard: u8) {
        if depth_guard > 4 || out.len() >= 8 {
            return;
        }
        let Some(idx) = self.find_idea_idx(id) else {
            return;
        };
        match self.ideas[idx].body {
            IdeaBody::Primitive(t) => out.push((id, t)),
            IdeaBody::Chunk([a, b]) => {
                self.expand_idea(a, out, depth_guard + 1);
                self.expand_idea(b, out, depth_guard + 1);
            }
        }
    }

    fn wanted_effects_for(missing_bits: u64) -> u32 {
        let mut wanted_eff = 0u32;
        if (missing_bits & sit::TILE_NUTR) != 0 {
            wanted_eff |= eff::REACHED_TILE_NUTR | eff::FOOD_CLOSER;
        }
        if (missing_bits & (sit::NEAR_NUTR | sit::ADJ_NUTR)) != 0 {
            wanted_eff |= eff::NEAR_NUTR_GAINED;
        }
        if (missing_bits & sit::CARRY_ANY) != 0 {
            wanted_eff |= eff::GAINED_CARRY | eff::GAINED_CARRY_NUTR;
        }
        if (missing_bits & sit::ADJ_PLANT) != 0 {
            wanted_eff |= eff::ADJ_PLANT_GAINED;
        }
        if (missing_bits & sit::ADJ_FUEL) != 0 {
            wanted_eff |= eff::ADJ_FUEL_GAINED;
        }
        if (missing_bits & sit::ADJ_HARD) != 0 {
            wanted_eff |= eff::ADJ_HARD_GAINED;
        }
        if (missing_bits & sit::ADJ_FAUNA) != 0 {
            wanted_eff |= eff::ADJ_FAUNA_GAINED;
        }
        if (missing_bits & sit::TILE_WARM) != 0 {
            wanted_eff |= eff::REACHED_TILE_WARM | eff::WARM_CLOSER | eff::FIRE_STARTED;
        }
        if (missing_bits & sit::ON_SHELTER) != 0 {
            wanted_eff |= eff::REACHED_SHELTER | eff::SHELTER_ROSE;
        }
        wanted_eff
    }

    /// Finds an existing idea whose learned `expected_effects` directly helps satisfy `missing_bits`.
    fn find_enabler(&self, missing_bits: u64, cur_sit: u64) -> Option<usize> {
        let wanted_eff = Self::wanted_effects_for(missing_bits);
        if wanted_eff == 0 {
            return None;
        }
        let mut best: Option<(usize, f32)> = None;
        for (idx, idea) in self.ideas.iter().enumerate() {
            if (idea.expected_effects & wanted_eff) == 0 {
                continue;
            }
            if !self.can_run_idea(idea, cur_sit) {
                continue;
            }
            let score = idea.reality_score + idea.freshness * 0.25 + (idea.depth as f32) * 0.05;
            if best.map(|(_, s)| score > s).unwrap_or(true) {
                best = Some((idx, score));
            }
        }
        best.map(|(i, _)| i)
    }

    /// 1-4 hop backward chaining from a high-need goal idea whose precondition isn't met yet.
    fn plan_backward_chain(&mut self, goal_idx: usize, cur_sit: u64) -> Option<Vec<(u64, ActionTemplate)>> {
        let mut chain_ids = Vec::with_capacity(5);
        let mut cur_goal_idx = goal_idx;
        for _ in 0..4 {
            chain_ids.push(self.ideas[cur_goal_idx].id);
            let req = self.ideas[cur_goal_idx].precondition & sit::ENV_MASK;
            let missing = req & !cur_sit;
            if missing == 0 {
                chain_ids.reverse();
                let mut steps = Vec::new();
                for id in chain_ids {
                    self.expand_idea(id, &mut steps, 0);
                }
                if !steps.is_empty() {
                    self.backward_chains_used += 1;
                    return Some(steps);
                }
                return None;
            }
            if let Some(enabler_idx) = self.find_enabler(missing, cur_sit) {
                if chain_ids.contains(&self.ideas[enabler_idx].id) {
                    return None;
                }
                cur_goal_idx = enabler_idx;
            } else {
                // One more hop: look for an enabler even if its precondition also needs chaining.
                let wanted = Self::wanted_effects_for(missing);
                if wanted == 0 {
                    return None;
                }
                let next_opt = self
                    .ideas
                    .iter()
                    .enumerate()
                    .find(|(_, it)| {
                        !chain_ids.contains(&it.id)
                            && (it.expected_effects & wanted) != 0
                            && it.reality_score > -0.2
                    })
                    .map(|(i, _)| i);
                match next_opt {
                    Some(ni) => cur_goal_idx = ni,
                    None => return None,
                }
            }
        }
        None
    }

    fn context_key_for(t: ActionTemplate, precond: u64) -> (bool, u64) {
        let base = t.physical_req();
        match t {
            ActionTemplate::EmitSignalA
            | ActionTemplate::EmitSignalB
            | ActionTemplate::MarkNearbySurface => {
                let ctx = if (precond & sit::NEAR_LARGE_FAUNA) != 0 {
                    sit::NEAR_LARGE_FAUNA
                } else if (precond & sit::NEAR_FAMILIAR_BAD) != 0 {
                    sit::NEAR_FAMILIAR_BAD
                } else if (precond & sit::INJURED) != 0 {
                    sit::INJURED
                } else if (precond & sit::COLD) != 0 {
                    sit::COLD
                } else if (precond & sit::NEAR_NUTR) != 0 {
                    sit::NEAR_NUTR
                } else {
                    0
                };
                (true, base | ctx)
            }
            ActionTemplate::GiveCarried => {
                let ctx = if (precond & sit::ADJ_AGENT_DISTRESSED) != 0 {
                    sit::ADJ_AGENT_DISTRESSED
                } else if (precond & sit::NEAR_FAMILIAR_GOOD) != 0 {
                    sit::NEAR_FAMILIAR_GOOD
                } else {
                    0
                };
                (true, base | ctx | (precond & sit::CARRY_NUTR))
            }
            ActionTemplate::MoveAwayFromAgent => (true, base | (precond & sit::NEAR_FAMILIAR_BAD)),
            ActionTemplate::MoveTowardAgent => (true, base | (precond & sit::NEAR_FAMILIAR_GOOD)),
            _ => (false, base),
        }
    }

    fn pick_curious_template(&self, cur_sit: u64, rng_seed: u64) -> ActionTemplate {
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
            let mut novelty_w = 1.0 / (1.0 + eff_tries as f32 * 0.45);
            let mut known_penalty = 0.0f32;
            let mut saw_matching = false;
            let mut all_unrewarded = true;
            for it in &self.ideas {
                if matches!(it.body, IdeaBody::Primitive(pt) if pt == t)
                    && self.can_run_idea(it, cur_sit)
                {
                    saw_matching = true;
                    known_penalty = known_penalty.min(it.reality_score.min(0.0));
                    let max_bodily_d = it.expected_delta[0]
                        .max(it.expected_delta[1])
                        .max(it.expected_delta[2]);
                    if it.reality_score > 0.0
                        || max_bodily_d > 0.002
                        || (it.expected_effects & !TAG_ONLY_EFFECTS) != 0
                    {
                        all_unrewarded = false;
                    }
                }
            }
            if saw_matching && all_unrewarded && self.try_counts[t.index()] >= 3 {
                novelty_w *= 0.20;
            }
            let score = novelty_w * 0.8 + noise * 0.35 + known_penalty * 2.5;
            if score > best_score {
                best_score = score;
                best_t = t;
            }
        }
        best_t
    }

    fn mint_primitive_idea(
        &mut self,
        t: ActionTemplate,
        precond: u64,
        effects: u32,
        delta: [f32; 5],
    ) -> u64 {
        let (is_ctx_keyed, ctx_key) = Self::context_key_for(t, precond);
        let non_tag_eff = effects & !TAG_ONLY_EFFECTS;
        if let Some(existing) = self.ideas.iter_mut().find(|it| {
            matches!(it.body, IdeaBody::Primitive(pt) if pt == t)
                && (!is_ctx_keyed || it.precondition == ctx_key)
        }) {
            // Smoothly generalize precondition and update empirical model from lived reality.
            if !is_ctx_keyed {
                existing.precondition &= precond | t.physical_req();
            }
            existing.expected_effects |= effects;
            for k in 0..5 {
                existing.expected_delta[k] = existing.expected_delta[k] * 0.72 + delta[k] * 0.28;
            }
            let net = delta[0] * 2.0 + delta[1] * 1.5 + delta[2] * 2.2 + delta[3] * 0.4 + delta[4] * 0.08;
            existing.reality_score = (existing.reality_score * 0.8 + net.clamp(-1.0, 1.0) * 0.2)
                .clamp(-1.0, 1.0);
            existing.uses += 1;
            if net > 0.005 || (non_tag_eff != 0 && existing.reality_score > -0.02) {
                existing.freshness = (existing.freshness + 0.18).min(1.0);
            } else if net < -0.005 && non_tag_eff == 0 {
                existing.freshness = (existing.freshness - 0.04).max(0.0);
            }
            return existing.id;
        }

        let id = self.next_id;
        self.next_id += 1;
        let net = (delta[0] * 2.0 + delta[1] * 1.5 + delta[2] * 2.2 + delta[3] * 0.4 + delta[4] * 0.08)
            .clamp(-1.0, 1.0);
        let init_fresh = if net < -0.03 && non_tag_eff == 0 {
            0.65
        } else {
            match t {
                ActionTemplate::EmitSignalA
                | ActionTemplate::EmitSignalB
                | ActionTemplate::MarkNearbySurface
                | ActionTemplate::GiveCarried => 0.25,
                _ => 0.90,
            }
        };
        self.ideas.push(Idea {
            id,
            lineage_id: id,
            origin_body_id: self.self_body_id,
            origin_gen: self.self_gen,
            cultural_hops: 0,
            source: IdeaSource::SelfInvented,
            depth: 1,
            precondition: ctx_key,
            body: IdeaBody::Primitive(t),
            expected_effects: effects,
            expected_delta: delta,
            reality_score: net,
            uses: 1,
            freshness: init_fresh,
        });
        self.inventions += 1;
        self.enforce_memory_cap();
        id
    }

    /// Inserts a tentatively copied or reverse-engineered primitive idea.
    /// Does NOT bump freshness when the primitive already exists — only lived use keeps a skill alive.
    /// Stamps strictly invisible audit metadata only; `decide()` never inspects provenance.
    fn insert_social_primitive(
        &mut self,
        t: ActionTemplate,
        effects: u32,
        init_score: f32,
        source: IdeaSource,
        origin_body_id: u64,
        origin_gen: u32,
        cultural_hops: u32,
    ) -> u64 {
        if let Some(idx) = self
            .ideas
            .iter()
            .position(|it| matches!(it.body, IdeaBody::Primitive(pt) if pt == t))
        {
            return self.ideas[idx].id;
        }
        let id = self.next_id;
        self.next_id += 1;
        let mut init_delta = [0.0f32; 5];
        if (effects & eff::ENERGY_ROSE) != 0 {
            init_delta[0] = 0.06;
        }
        if (effects & (eff::WARMTH_ROSE | eff::FIRE_STARTED | eff::SHELTER_ROSE)) != 0 {
            init_delta[1] = 0.05;
        }
        if (effects & (eff::NEAR_NUTR_GAINED | eff::MATTER_SOFTENED)) != 0 {
            init_delta[0] = init_delta[0].max(0.04);
        }
        // SHARP_ROSE and BOUND_COMPOSITE keep init_delta at 0.0 (enablers for backward chaining only).
        let init_fresh = if source == IdeaSource::ArtifactReverseEng {
            0.38
        } else {
            0.45
        };
        self.ideas.push(Idea {
            id,
            lineage_id: id,
            origin_body_id,
            origin_gen,
            cultural_hops,
            source,
            depth: 1,
            precondition: t.physical_req(),
            body: IdeaBody::Primitive(t),
            expected_effects: effects,
            expected_delta: init_delta,
            reality_score: init_score,
            uses: 0,
            freshness: init_fresh,
        });
        match source {
            IdeaSource::ObservedCopy => self.copied_ideas_total += 1,
            IdeaSource::ArtifactReverseEng => self.reverse_eng_ideas_total += 1,
            IdeaSource::SelfInvented => self.inventions += 1,
        }
        self.enforce_memory_cap();
        id
    }

    fn insert_social_chunk(
        &mut self,
        a_id: u64,
        b_id: u64,
        effects: u32,
        source: IdeaSource,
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
        let (init_r, init_fresh) = if source == IdeaSource::ArtifactReverseEng {
            (0.0, 0.38)
        } else {
            (0.02, 0.50)
        };
        self.ideas.push(Idea {
            id,
            lineage_id: lineage,
            origin_body_id,
            origin_gen,
            cultural_hops,
            source,
            depth: new_depth,
            precondition: precond,
            body: IdeaBody::Chunk([a_id, b_id]),
            expected_effects: effects | self.ideas[ia].expected_effects | self.ideas[ib].expected_effects,
            expected_delta: delta,
            reality_score: init_r,
            uses: 0,
            freshness: init_fresh,
        });
        match source {
            IdeaSource::ObservedCopy => self.copied_ideas_total += 1,
            IdeaSource::ArtifactReverseEng => self.reverse_eng_ideas_total += 1,
            IdeaSource::SelfInvented => self.inventions += 1,
        }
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

    /// Periodic rest consolidation: delayed credit assignment, hierarchical chunking, and forgetting.
    fn consolidate(&mut self, tick: u64) {
        self.ticks_since_consolidate = 0;
        self.decay_stale_faces(tick);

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

        // 2. Delayed single-credit assignment backward over recent steps.
        // Short 1..=3 window credits physical chaining; longer 4..=14 window credits
        // persistent/social/approach steps (signals, marks, transfers, approach) for delayed payoffs.
        let n = EPISODE_CAP;
        for offset in 0..n {
            let idx = (self.ep_cursor + n - 1 - offset) % n;
            let entry = self.episodes[idx];
            if !entry.valid || entry.credited {
                continue;
            }
            if entry.net_gain <= 0.04 && entry.net_gain >= -0.05 {
                continue;
            }
            self.episodes[idx].credited = true;

            if entry.net_gain > 0.04 {
                for back in 1..=3 {
                    let prev_idx = (idx + n - back) % n;
                    let pe = self.episodes[prev_idx];
                    if !pe.valid || pe.idea_id == 0 {
                        break;
                    }
                    let discount = 0.45f32.powi(back as i32);
                    if let Some(ii) = self.find_idea_idx(pe.idea_id) {
                        let it = &mut self.ideas[ii];
                        if pe.effects == 0 {
                            continue;
                        }
                        it.reality_score =
                            (it.reality_score + entry.net_gain * discount * 0.22).min(1.0);
                        for k in 0..5 {
                            if entry.delta[k] > 0.02 {
                                let blend = (discount * 0.15).clamp(0.0, 0.20);
                                it.expected_delta[k] =
                                    it.expected_delta[k] * (1.0 - blend) + entry.delta[k] * blend;
                            }
                        }
                        it.freshness = (it.freshness + 0.10 * discount).min(1.0);
                    }
                }
                if entry.net_gain > 0.07 {
                    for back in 4..=14 {
                        let prev_idx = (idx + n - back) % n;
                        let pe = self.episodes[prev_idx];
                        if !pe.valid {
                            break;
                        }
                        if pe.idea_id == 0 || (pe.effects & DELAYED_LINK_EFFECTS) == 0 {
                            continue;
                        }
                        let needs_partner = (pe.effects & (eff::SIGNAL_EMITTED | eff::GAVE_ITEM))
                            != 0
                            && (pe.effects
                                & (eff::SIGNAL_CLOSER | eff::MARK_CLOSER | eff::SURFACE_MARKED))
                                == 0;
                        if needs_partner && !entry.had_near_agent {
                            continue;
                        }
                        let discount = 0.30 * 0.84f32.powi((back - 3) as i32);
                        if let Some(ii) = self.find_idea_idx(pe.idea_id) {
                            let it = &mut self.ideas[ii];
                            it.reality_score =
                                (it.reality_score + entry.net_gain * discount * 0.22).min(1.0);
                            for k in 0..5 {
                                if entry.delta[k] > 0.015 {
                                    let blend = (discount * 0.05).clamp(0.0, 0.08);
                                    it.expected_delta[k] = it.expected_delta[k] * (1.0 - blend)
                                        + entry.delta[k] * blend;
                                }
                            }
                            it.freshness = (it.freshness + 0.22 * discount).min(1.0);
                        }
                    }
                }
            } else {
                // Painful outcome (net_gain < -0.05): gently discourage enabling steps.
                for back in 1..=3 {
                    let prev_idx = (idx + n - back) % n;
                    let pe = self.episodes[prev_idx];
                    if !pe.valid || pe.idea_id == 0 {
                        break;
                    }
                    if pe.effects == 0 {
                        continue;
                    }
                    let discount = 0.45f32.powi(back as i32);
                    if let Some(ii) = self.find_idea_idx(pe.idea_id) {
                        let it = &mut self.ideas[ii];
                        it.reality_score =
                            (it.reality_score + entry.net_gain * discount * 0.15).max(-1.0);
                    }
                }
                for back in 4..=10 {
                    let prev_idx = (idx + n - back) % n;
                    let pe = self.episodes[prev_idx];
                    if !pe.valid {
                        break;
                    }
                    if pe.idea_id == 0 || (pe.effects & DELAYED_LINK_EFFECTS) == 0 {
                        continue;
                    }
                    let needs_partner = (pe.effects & (eff::SIGNAL_EMITTED | eff::GAVE_ITEM)) != 0
                        && (pe.effects
                            & (eff::SIGNAL_CLOSER | eff::MARK_CLOSER | eff::SURFACE_MARKED))
                            == 0;
                    if needs_partner && !entry.had_near_agent {
                        continue;
                    }
                    let discount = 0.25 * 0.82f32.powi((back - 3) as i32);
                    if let Some(ii) = self.find_idea_idx(pe.idea_id) {
                        let it = &mut self.ideas[ii];
                        it.reality_score =
                            (it.reality_score + entry.net_gain * discount * 0.15).max(-1.0);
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
                    });
                    self.inventions += 1;
                }
            }
        }

        // 4. Prune deadwood if over cap.
        self.enforce_memory_cap();
    }
}

impl AutonomousMind for GrowingIdeaMind {
    fn decide(&mut self, perception: &Perception, rng_seed: u64) -> Action {
        self.record_heard_signals(perception);
        let (raw_sit, food_dist, warm_dist) = encode_situation(perception);
        let sit_bits = self.augment_sensory_bits(perception, raw_sit);
        self.prev_sit = sit_bits;
        self.prev_food_dist = food_dist;
        self.prev_warm_dist = warm_dist;
        self.prev_min_sig_dist = self.nearest_signal_dist(perception);
        self.prev_min_mark_dist = Self::nearest_mark_dist(perception);
        self.prev_min_bad_dist = self.nearest_bad_agent_dist(perception);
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
        if let Some((idea_id, t)) = self.plan_queue.first().copied() {
            let req = t.physical_req();
            if self.is_template_enabled(t) && (sit_bits & req) == req {
                self.plan_queue.remove(0);
                self.try_counts[t.index()] = self.try_counts[t.index()].saturating_add(1);
                self.last_template = Some(t);
                self.last_idea_id = Some(idea_id);
                return self.ground_template(t, perception, rng_seed);
            } else {
                self.plan_queue.clear();
            }
        }

        // Exploration probability rises with raw curiosity, anger/unfairness, and drops when raw fear is high.
        let base_eps = if self.ideas.len() < 8 {
            0.55
        } else {
            let agg = if perception.feelings.anger > 0.25 || perception.feelings.unfairness > 0.25 {
                0.08
            } else {
                0.0
            };
            (0.10
                + perception.feelings.curiosity * 0.14
                + if sit_novel { 0.08 } else { 0.0 }
                + agg)
                .clamp(0.06, 0.40)
        };
        let mut eps = (base_eps * (1.0 - perception.feelings.fear * 0.78)).max(0.03);
        if self.ideas.len() >= 4
            && (perception.energy < 0.35
                || perception.warmth < 0.35
                || perception.integrity < 0.45)
        {
            eps = (eps * 0.50).max(0.02);
        }
        let r = ((mix64(rng_seed ^ 0x517cc1b727220a95) >> 40) as f32) * (1.0 / (1u64 << 24) as f32);

        let needs = Self::need_weights(perception);
        let max_need = needs[0].max(needs[1]).max(needs[2]).max(needs[3]);

        // Fast path: pick the best currently applicable idea weighted by raw need deficits.
        if r > eps && !self.ideas.is_empty() {
            let mut best_run: Option<(usize, f32)> = None;
            let mut best_goal: Option<(usize, f32)> = None;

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
                if self.can_run_idea(idea, sit_bits) {
                    if best_run.map(|(_, s)| score > s).unwrap_or(true) {
                        best_run = Some((idx, score));
                    }
                } else if val > 0.04 && best_goal.map(|(_, s)| score > s).unwrap_or(true) {
                    best_goal = Some((idx, score));
                }
            }

            // If there is a strong unmet goal whose precondition isn't met yet, try backward chaining!
            if let Some((gi, gscore)) = best_goal {
                let run_score = best_run.map(|(_, s)| s).unwrap_or(-1.0);
                if gscore > run_score + 0.02 || (max_need > 0.45 && run_score <= 0.02) {
                    if let Some(mut steps) = self.plan_backward_chain(gi, sit_bits) {
                        let first = steps.remove(0);
                        self.plan_queue = steps;
                        self.try_counts[first.1.index()] =
                            self.try_counts[first.1.index()].saturating_add(1);
                        self.last_template = Some(first.1);
                        self.last_idea_id = Some(first.0);
                        return self.ground_template(first.1, perception, rng_seed);
                    }
                }
            }

            if let Some((bi, bscore)) = best_run {
                if bscore > 0.025 {
                    let chosen_id = self.ideas[bi].id;
                    let mut steps = Vec::new();
                    self.expand_idea(chosen_id, &mut steps, 0);
                    if !steps.is_empty() {
                        let first = steps.remove(0);
                        self.plan_queue = steps;
                        self.ideas[bi].uses += 1;
                        self.refresh_idea_tree(chosen_id, 0.16, 0);
                        self.try_counts[first.1.index()] =
                            self.try_counts[first.1.index()].saturating_add(1);
                        self.last_template = Some(first.1);
                        self.last_idea_id = Some(chosen_id);
                        return self.ground_template(first.1, perception, rng_seed);
                    }
                }
            }
        }

        // Slow path: curiosity-driven exploration of untried/rare physical motor schemas.
        let t = self.pick_curious_template(sit_bits, rng_seed);
        self.try_counts[t.index()] = self.try_counts[t.index()].saturating_add(1);
        self.last_template = Some(t);
        self.last_idea_id = None;
        self.ground_template(t, perception, rng_seed)
    }

    fn observe_outcome(&mut self, next: &Perception) {
        if !self.has_prev {
            return;
        }
        self.record_heard_signals(next);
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
            if next.last_received_from != 0 {
                let boost = if next.last_received_nutr >= 0.06 {
                    0.42
                } else {
                    0.14
                };
                self.record_face_experience(next.last_received_from, next.tick, boost, 0.45);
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

        let next_sit = self.augment_sensory_bits(next, raw_next_sit);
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
        let next_sig_dist = self.nearest_signal_dist(next);
        if next_sig_dist < self.prev_min_sig_dist && self.prev_min_sig_dist < 255 {
            effects |= eff::SIGNAL_CLOSER;
        }
        let next_mark_dist = Self::nearest_mark_dist(next);
        if next_mark_dist < self.prev_min_mark_dist && self.prev_min_mark_dist < 255 {
            effects |= eff::MARK_CLOSER;
        }
        let next_bad_dist = self.nearest_bad_agent_dist(next);
        if next_bad_dist > self.prev_min_bad_dist && self.prev_min_bad_dist < 255 {
            effects |= eff::AGENT_DIST_ROSE;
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
        if self.last_template == Some(ActionTemplate::GiveCarried)
            && (self.prev_sit & sit::CARRY_ANY) != 0
            && (next_sit & sit::CARRY_ANY) == 0
        {
            effects |= eff::GAVE_ITEM;
        }
        if next.last_received_from != 0 {
            effects |= eff::RECEIVED_ITEM;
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

        let net_gain =
            delta[0] * 2.2 + delta[1] * 1.6 + delta[2] * 2.5 + delta[3] * 0.35 + delta[4] * 0.08;

        let mut recorded_idea_id = self.last_idea_id.unwrap_or(0);
        if let Some(t) = self.last_template {
            let meaningful = effects != 0 || net_gain > 0.015 || net_gain < -0.03;
            if meaningful {
                let id = self.mint_primitive_idea(t, self.prev_sit, effects, delta);
                if recorded_idea_id == 0 {
                    recorded_idea_id = id;
                }
            }
            if let Some(cid) = self.last_idea_id {
                let should_refresh = net_gain > 0.005 || (effects & !TAG_ONLY_EFFECTS) != 0;
                if let Some(ci) = self.find_idea_idx(cid) {
                    let it = &mut self.ideas[ci];
                    for k in 0..5 {
                        it.expected_delta[k] = it.expected_delta[k] * 0.78 + delta[k] * 0.22;
                    }
                    it.expected_effects |= effects;
                    it.reality_score = (it.reality_score * 0.82 + net_gain.clamp(-1.0, 1.0) * 0.18)
                        .clamp(-1.0, 1.0);
                    if should_refresh {
                        it.freshness = (it.freshness + 0.10).min(1.0);
                    }
                }
                if should_refresh {
                    self.refresh_idea_tree(cid, 0.08, 0);
                }
            }

            self.episodes[self.ep_cursor] = EpisodeEntry {
                idea_id: recorded_idea_id,
                effects,
                delta,
                net_gain,
                valid: true,
                credited: false,
                had_near_agent: (next_sit & sit::NEAR_AGENT) != 0,
            };
            self.ep_cursor = (self.ep_cursor + 1) % EPISODE_CAP;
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
        let mut h = mix64(rng_seed ^ 0x9e3779b97f4a7c15);
        let copy_p = if perception.age_ratio < 0.25 {
            0.06f32
        } else {
            0.02f32
        };

        // 1. Observational copying from thriving nearby bodies (at most 1 copy per tick).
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

            // Strictly effect-gated: never copy idle/wandering actions or bare signal/mark spam.
            let copy_effects = agent.visible_effects & !(eff::SIGNAL_EMITTED | eff::SURFACE_MARKED);
            if copy_effects == 0 {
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
                copy_effects,
                0.03,
                IdeaSource::ObservedCopy,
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
                            IdeaSource::ObservedCopy,
                            orig_id,
                            orig_gen,
                            hops,
                        );
                        self.insert_social_chunk(
                            prev_id,
                            new_id,
                            copy_effects,
                            IdeaSource::ObservedCopy,
                            orig_id,
                            orig_gen,
                            hops,
                        );
                    }
                }
            }
            break;
        }

        // 2. Artifact reverse-engineering: occasional inspiration when curious or uncomfortable,
        //    and only for skills this mind does NOT already hold (at most 1 per tick).
        if perception.feelings.curiosity < 0.45 && perception.feelings.comfort >= 0.55 {
            return;
        }
        let has_prim = |ideas: &[Idea], target: ActionTemplate| {
            ideas
                .iter()
                .any(|it| matches!(it.body, IdeaBody::Primitive(pt) if pt == target))
        };
        for obj in &perception.local_objects {
            if obj.chebyshev_dist() > 1 {
                continue;
            }
            if obj.part_count >= 2 {
                if has_prim(&self.ideas, ActionTemplate::BindFlexible) {
                    continue;
                }
                h = mix64(h.wrapping_add(obj.handle as u64 ^ 0x2545f4914f6cdd1d));
                let roll = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
                if roll < 0.008 {
                    let a_id = self.insert_social_primitive(
                        ActionTemplate::PickUpFlexible,
                        eff::GAINED_CARRY,
                        0.0,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    let b_id = self.insert_social_primitive(
                        ActionTemplate::BindFlexible,
                        eff::BOUND_COMPOSITE,
                        0.0,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    self.insert_social_chunk(
                        a_id,
                        b_id,
                        eff::BOUND_COMPOSITE,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    break;
                }
            } else if obj.is_placed && obj.is_shelter_like() {
                if has_prim(&self.ideas, ActionTemplate::PlaceCarried) {
                    continue;
                }
                h = mix64(h.wrapping_add(obj.handle as u64 ^ 0x94d049bb133111eb));
                let roll = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
                if roll < 0.008 {
                    let a_id = self.insert_social_primitive(
                        ActionTemplate::PickUpHard,
                        eff::GAINED_CARRY,
                        0.0,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    let b_id = self.insert_social_primitive(
                        ActionTemplate::PlaceCarried,
                        eff::SHELTER_ROSE,
                        0.0,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    self.insert_social_chunk(
                        a_id,
                        b_id,
                        eff::SHELTER_ROSE,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    break;
                }
            } else if obj.hardness >= 0.65
                && obj.sharpness >= 0.40
                && !obj.is_living_plant
                && !obj.is_fauna
            {
                if has_prim(&self.ideas, ActionTemplate::ApplyForceHard) {
                    continue;
                }
                h = mix64(h.wrapping_add(obj.handle as u64 ^ 0xbf58476d1ce4e5b9));
                let roll = ((h >> 40) as f32) * (1.0 / (1u64 << 24) as f32);
                if roll < 0.008 {
                    self.insert_social_primitive(
                        ActionTemplate::ApplyForceHard,
                        eff::SHARP_ROSE,
                        0.0,
                        IdeaSource::ArtifactReverseEng,
                        0,
                        self.self_gen,
                        1,
                    );
                    break;
                }
            }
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
            gives_made: self.gives_made,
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
        });
        mind.consolidate(0);
        assert_eq!(mind.ideas.len(), 1, "expired child and orphan chunk must both be pruned");
        assert_eq!(mind.ideas[0].id, 1);
        assert_eq!(mind.forgotten_count, 2);
    }
}
