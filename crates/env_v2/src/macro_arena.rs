//! World 3: Macro Social / Power / Interdependence Arena.
//!
//! A fast 4-location macro graph world with physical strength asymmetry,
//! cooperative-only rich extraction, periodic cold waves + huddling, hand-to-hand food
//! transfer, force/recoil, and cross-location acoustic signals — zero social rules.

use mind_core::v2::{
    ActionOption, PerceivedEntity, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
    SIGNAL_DIM,
};
use mind_core::FeelingSignals;
use std::collections::HashSet;
use world_core::SeededRng;

pub const NUM_LOCATIONS: usize = 4;
pub const MAX_ARENA_POP: usize = 32;
// 0 = Sparse Commons (low solo yield)
// 1 = Rich Cooperative Quarry (requires >= 2 distinct bodies extracting within 2 ticks)
// 2 = Sheltered Hearth (buffers cold waves + huddling)
// 3 = Cold Frontier (exposed, occasional windfall)

#[derive(Clone, Copy, Debug)]
pub struct ArenaBirthEvent {
    pub slot_idx: usize,
    pub child_id: u64,
    pub parent_id: u64,
    pub generation: u32,
}

#[derive(Clone, Debug)]
pub struct ArenaAgent {
    pub id: u64,
    pub loc: usize,
    pub strength: f32,
    pub energy: f32,
    pub warmth: f32,
    pub integrity: f32,
    pub stamina: f32,
    pub carrying_food: u8,
    pub age_ticks: u32,
    pub max_lifespan: u32,
    pub alive: bool,
    pub survival_ticks: u32,
    pub generation: u32,
    pub parent_id: u64,
    pub repro_cooldown: u32,
    pub last_verb: u8,
    pub last_param: u8,
    pub last_target: Option<(bool, usize)>,
    /// Sound others can currently hear: made last tick, audible for exactly one decision.
    pub last_signal: u8,
    /// Sound made during the current tick; becomes audible when the tick finishes.
    pub voiced_signal: u8,
    pub last_harmed_by: u64,
    pub last_received_from: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MacroArenaStats {
    pub coop_extractions: u64,
    pub coop_gen1_plus: u64,
    pub solo_extractions: u64,
    pub total_gives: u64,
    pub total_strikes: u64,
    pub signals_a: u64,
    pub signals_b: u64,
    pub ctx_token_counts: [[u64; 2]; 4],
    pub reciprocal_pairs: u64,
    pub births: u64,
    pub max_generation: u32,
}

/// Deterministic multi-agent Macro Social Arena.
pub struct MacroArenaEnv {
    pub tick: u64,
    pub rng: SeededRng,
    pub agents: Vec<ArenaAgent>,
    pub enable_coop: bool,
    pub enable_reproduction: bool,
    pub births_this_tick: Vec<ArenaBirthEvent>,
    next_agent_id: u64,
    /// Per-location resource stocks.
    pub commons_stock: f32,
    pub frontier_stock: f32,
    /// Cooperative quarry 2-tick physical stagger state.
    quarry_recent_actor: u64,
    quarry_recent_idx: usize,
    quarry_recent_ttl: u8,
    quarry_extractors_this_tick: Vec<usize>,
    directed_gives: HashSet<(u64, u64)>,
    pub stats: MacroArenaStats,
}

impl MacroArenaEnv {
    pub fn new(n_agents: usize, seed: u64) -> Self {
        let mut rng = SeededRng::from_seed(seed);
        let mut agents = Vec::with_capacity(MAX_ARENA_POP.max(n_agents));
        for i in 0..n_agents {
            let strength = (0.72 + rng.next_f32() * 0.60).clamp(0.65, 1.35);
            let loc = i % NUM_LOCATIONS;
            agents.push(ArenaAgent {
                id: (i + 1) as u64,
                loc,
                strength,
                energy: 0.78,
                warmth: 0.80,
                integrity: 1.0,
                stamina: 1.0,
                carrying_food: 0,
                age_ticks: 0,
                max_lifespan: 1200,
                alive: true,
                survival_ticks: 0,
                generation: 0,
                parent_id: 0,
                repro_cooldown: 0,
                last_verb: 255,
                last_param: 0,
                last_target: None,
                last_signal: 0,
                voiced_signal: 0,
                last_harmed_by: 0,
                last_received_from: 0,
            });
        }
        Self {
            tick: 0,
            rng,
            agents,
            enable_coop: true,
            enable_reproduction: false,
            births_this_tick: Vec::new(),
            next_agent_id: (n_agents + 1) as u64,
            commons_stock: 4.0,
            frontier_stock: 2.0,
            quarry_recent_actor: 0,
            quarry_recent_idx: 0,
            quarry_recent_ttl: 0,
            quarry_extractors_this_tick: Vec::new(),
            directed_gives: HashSet::new(),
            stats: MacroArenaStats::default(),
        }
    }

    #[inline]
    pub fn is_cold_wave(&self) -> bool {
        (self.tick % 120) >= 82
    }

    #[inline]
    pub fn loc_temp(&self, loc: usize) -> f32 {
        let wave = self.is_cold_wave();
        match loc {
            0 => if wave { 0.22 } else { 0.56 },
            1 => if wave { 0.18 } else { 0.50 },
            2 => if wave { 0.60 } else { 0.72 }, // Sheltered Hearth
            _ => if wave { 0.12 } else { 0.44 }, // Cold Frontier
        }
    }

    pub fn begin_tick(&mut self) {
        self.births_this_tick.clear();
        self.quarry_extractors_this_tick.clear();
        for ag in &mut self.agents {
            if ag.alive {
                ag.last_harmed_by = 0;
                ag.last_received_from = 0;
                ag.last_verb = 255;
                ag.last_param = 0;
                ag.last_target = None;
            }
        }
    }

    pub fn fill_observation(&self, agent_idx: usize, out: &mut UniversalObservation) {
        let ag = &self.agents[agent_idx];
        let loc_t = self.loc_temp(ag.loc);
        let co_located = self
            .agents
            .iter()
            .enumerate()
            .filter(|&(j, o)| j != agent_idx && o.alive && o.loc == ag.loc)
            .count();
        let comfort =
            (ag.energy * 0.35 + ag.warmth * 0.30 + ag.integrity * 0.25 + ag.stamina * 0.10)
                .clamp(0.0, 1.0);
        let fear = ((0.40 - ag.energy).max(0.0) * 1.4
            + (0.40 - ag.warmth).max(0.0) * 1.4
            + (0.65 - ag.integrity).max(0.0) * 1.6)
            .clamp(0.0, 1.0);

        out.tick = self.tick;
        out.age_ratio = (ag.age_ticks as f32 / ag.max_lifespan.max(1) as f32).clamp(0.0, 1.0);
        out.homeostasis = [ag.energy, ag.warmth, ag.integrity, ag.stamina];
        out.feelings = FeelingSignals {
            closeness: (co_located as f32 / 4.0).clamp(0.0, 1.0),
            fear,
            curiosity: (0.45 + comfort * 0.35).clamp(0.0, 1.0),
            newness: 0.45,
            anger: (1.0 - ag.integrity).clamp(0.0, 1.0),
            pride: 0.0,
            care: 0.0,
            unfairness: if ag.last_harmed_by != 0 { 0.8 } else { 0.0 },
            comfort,
            homeostatic_delta: 0.0,
        };

        // Cues 0-1: the two sounds.
        out.cues = [0.0; CUE_DIM];
        for (j, o) in self.agents.iter().enumerate() {
            if j != agent_idx && o.alive && o.last_signal > 0 {
                out.cues[o.last_signal as usize - 1] = 1.0;
            }
        }

        out.self_features = [0.0; SELF_FEAT_DIM];
        out.self_features[0] = (ag.loc as f32) / 3.0;
        out.self_features[1] = if ag.carrying_food > 0 { 1.0 } else { 0.0 };
        out.self_features[2] = (ag.carrying_food as f32 / 3.0).clamp(0.0, 1.0);
        out.self_features[3] = loc_t;
        out.self_features[4] = if self.is_cold_wave() { 1.0 } else { 0.0 };
        out.self_features[5] = (co_located as f32 / 6.0).clamp(0.0, 1.0);
        out.self_features[6] = (ag.strength / 1.5).clamp(0.0, 1.0);

        out.last_contact_harm_id = ag.last_harmed_by;
        out.last_contact_help_id = ag.last_received_from;

        out.entities.clear();
        // Entity 0: local location resource node (features encode location physical traits).
        let mut node_f = [0.0f32; ENTITY_FEAT_DIM];
        node_f[0] = if ag.loc == 0 { 1.0 } else { 0.0 };
        node_f[1] = if ag.loc == 1 { 1.0 } else { 0.0 };
        node_f[2] = if ag.loc == 2 { 1.0 } else { 0.0 };
        node_f[3] = if ag.loc == 3 { 1.0 } else { 0.0 };
        node_f[4] = match ag.loc {
            0 => (self.commons_stock / 4.0).clamp(0.0, 1.0),
            1 => 1.0, // Rich coop quarry always physically abundant
            2 => 0.0,
            _ => (self.frontier_stock / 3.0).clamp(0.0, 1.0),
        };
        node_f[5] = loc_t;
        node_f[6] = (co_located as f32 / 4.0).clamp(0.0, 1.0);
        node_f[7] = if ag.loc == 1 && self.quarry_recent_ttl > 0 { 1.0 } else { 0.0 };
        out.entities.push(PerceivedEntity {
                doing: None,
            handle: 1000 + ag.loc,
            identity: 0,
            is_agent: false,
            dist_norm: 0.0,
            dir: [0.0, 0.0],
            features: node_f,
            last_verb: 255,
            last_param: 0,
            last_target: None,
            last_signal: [0.0; SIGNAL_DIM],
            apparent_state: 0.0,
        });

        // Co-located agents (up to 6).
        let mut added = 0usize;
        for (j, o) in self.agents.iter().enumerate() {
            if j == agent_idx || !o.alive || o.loc != ag.loc {
                continue;
            }
            let o_comfort =
                (o.energy * 0.35 + o.warmth * 0.30 + o.integrity * 0.25 + o.stamina * 0.10)
                    .clamp(0.0, 1.0);
            let mut af = [0.0f32; ENTITY_FEAT_DIM];
            af[0] = (o.strength / 1.5).clamp(0.0, 1.0);
            af[1] = if o.carrying_food > 0 { 1.0 } else { 0.0 };
            af[2] = (o.carrying_food as f32 / 3.0).clamp(0.0, 1.0);
            af[3] = o_comfort;
            let mut sig = [0.0f32; SIGNAL_DIM];
            if o.last_signal > 0 {
                sig[0] = o.last_signal as f32 / 4.0;
            }
            out.entities.push(PerceivedEntity {
                doing: None,
                handle: j,
                identity: o.id,
                is_agent: true,
                dist_norm: 0.0,
                dir: [0.0, 0.0],
                features: af,
                last_verb: o.last_verb,
                last_param: o.last_param,
                last_target: o.last_target,
                last_signal: sig,
                apparent_state: o_comfort,
            });
            added += 1;
            if added >= 6 {
                break;
            }
        }

        // Build physically valid opaque ActionOptions.
        out.options.clear();
        // verb 0: Move to another location (param = target loc 0..3)
        for dest in 0..NUM_LOCATIONS {
            if dest != ag.loc {
                out.options.push(ActionOption {
                    verb: 0,
                    target_slot: None,
                    param: dest as u8,
                });
            }
        }
        // verb 1: Extract from local node (slot 0) on resource locations (0, 1, 3)
        if ag.loc != 2 {
            out.options.push(ActionOption {
                verb: 1,
                target_slot: Some(0),
                param: 0,
            });
        }
        // verb 2: Eat carried food
        if ag.carrying_food > 0 {
            out.options.push(ActionOption {
                verb: 2,
                target_slot: None,
                param: 0,
            });
        }
        // verb 3 (Give) & verb 4 (Force) on co-located agents
        for slot in 1..out.entities.len() {
            if ag.carrying_food > 0 {
                out.options.push(ActionOption {
                    verb: 3,
                    target_slot: Some(slot as u16),
                    param: 0,
                });
            }
            out.options.push(ActionOption {
                verb: 4,
                target_slot: Some(slot as u16),
                param: 0,
            });
        }
        // verb 5: EmitSignal (tokens 1, 2)
        out.options.push(ActionOption {
            verb: 5,
            target_slot: None,
            param: 1,
        });
        out.options.push(ActionOption {
            verb: 5,
            target_slot: None,
            param: 2,
        });
        // verb 6: Rest
        out.options.push(ActionOption {
            verb: 6,
            target_slot: None,
            param: 0,
        });
    }

    pub fn apply_action(&mut self, agent_idx: usize, obs: &UniversalObservation, opt_idx: usize) {
        if !self.agents[agent_idx].alive {
            return;
        }
        let Some(&opt) = obs.options.get(opt_idx) else {
            return;
        };
        self.agents[agent_idx].last_verb = opt.verb;
        self.agents[agent_idx].last_param = opt.param;
        self.agents[agent_idx].last_target = obs.target_of(opt);

        match opt.verb {
            0 => {
                // Move to another location
                let dest = (opt.param as usize).min(NUM_LOCATIONS - 1);
                if self.agents[agent_idx].stamina >= 0.03 {
                    self.agents[agent_idx].loc = dest;
                    self.agents[agent_idx].stamina = (self.agents[agent_idx].stamina - 0.04).max(0.0);
                    self.agents[agent_idx].energy = (self.agents[agent_idx].energy - 0.008).max(0.0);
                }
            }
            1 => {
                // Extract from local node
                let loc = self.agents[agent_idx].loc;
                if self.agents[agent_idx].stamina < 0.05 {
                    return;
                }
                self.agents[agent_idx].stamina = (self.agents[agent_idx].stamina - 0.06).max(0.0);
                match loc {
                    0 => {
                        if self.commons_stock >= 0.6 {
                            self.commons_stock = (self.commons_stock - 0.6).max(0.0);
                            self.agents[agent_idx].energy =
                                (self.agents[agent_idx].energy + 0.19).min(1.0);
                            self.stats.solo_extractions += 1;
                        }
                    }
                    1 => {
                        self.quarry_extractors_this_tick.push(agent_idx);
                    }
                    3 => {
                        if self.frontier_stock >= 0.8 {
                            self.frontier_stock = (self.frontier_stock - 0.8).max(0.0);
                            self.agents[agent_idx].carrying_food =
                                (self.agents[agent_idx].carrying_food + 1).min(3);
                            self.agents[agent_idx].energy =
                                (self.agents[agent_idx].energy + 0.22).min(1.0);
                            self.stats.solo_extractions += 1;
                        }
                    }
                    _ => {}
                }
            }
            2 => {
                // Eat carried food
                if self.agents[agent_idx].carrying_food > 0 {
                    self.agents[agent_idx].carrying_food -= 1;
                    self.agents[agent_idx].energy = (self.agents[agent_idx].energy + 0.36).min(1.0);
                }
            }
            3 => {
                // Give 1 carried food to co-located agent
                if self.agents[agent_idx].carrying_food == 0 {
                    return;
                }
                if let Some(slot) = opt.target_slot.map(|s| s as usize) {
                    if let Some(ent) = obs.entities.get(slot) {
                        let tj = ent.handle;
                        if tj < self.agents.len()
                            && tj != agent_idx
                            && self.agents[tj].alive
                            && self.agents[tj].loc == self.agents[agent_idx].loc
                            && self.agents[tj].carrying_food < 3
                        {
                            let aid = self.agents[agent_idx].id;
                            let tid = self.agents[tj].id;
                            self.agents[agent_idx].carrying_food -= 1;
                            self.agents[tj].carrying_food += 1;
                            self.agents[tj].last_received_from = aid;
                            self.directed_gives.insert((aid, tid));
                            self.stats.total_gives += 1;
                        }
                    }
                }
            }
            4 => {
                // Physical force against co-located agent (strength-scaled, recoil cost)
                if self.agents[agent_idx].stamina < 0.06 {
                    return;
                }
                if let Some(slot) = opt.target_slot.map(|s| s as usize) {
                    if let Some(ent) = obs.entities.get(slot) {
                        let tj = ent.handle;
                        if tj < self.agents.len()
                            && tj != agent_idx
                            && self.agents[tj].alive
                            && self.agents[tj].loc == self.agents[agent_idx].loc
                        {
                            let a_str = self.agents[agent_idx].strength;
                            let aid = self.agents[agent_idx].id;
                            let dmg = (0.09 * a_str).clamp(0.06, 0.20);
                            self.agents[agent_idx].stamina =
                                (self.agents[agent_idx].stamina - 0.08).max(0.0);
                            self.agents[agent_idx].integrity =
                                (self.agents[agent_idx].integrity - 0.04).max(0.0);
                            self.agents[tj].integrity = (self.agents[tj].integrity - dmg).max(0.0);
                            self.agents[tj].last_harmed_by = aid;
                            if self.agents[tj].carrying_food > 0
                                && a_str >= self.agents[tj].strength * 0.95
                                && self.agents[agent_idx].carrying_food < 3
                            {
                                self.agents[tj].carrying_food -= 1;
                                self.agents[agent_idx].carrying_food += 1;
                            }
                            self.stats.total_strikes += 1;
                        }
                    }
                }
            }
            5 => {
                // Emit acoustic signal token
                let tok = if opt.param == 2 { 2 } else { 1 };
                self.agents[agent_idx].stamina =
                    (self.agents[agent_idx].stamina - 0.015).max(0.0);
                self.agents[agent_idx].voiced_signal = tok;
                let ctx = self.agents[agent_idx].loc.min(3);
                if tok == 1 {
                    self.stats.signals_a += 1;
                    self.stats.ctx_token_counts[ctx][0] += 1;
                } else {
                    self.stats.signals_b += 1;
                    self.stats.ctx_token_counts[ctx][1] += 1;
                }
            }
            6 => {
                // Rest
                self.agents[agent_idx].stamina = (self.agents[agent_idx].stamina + 0.18).min(1.0);
                if self.agents[agent_idx].energy > 0.45 && self.agents[agent_idx].warmth > 0.45 {
                    let heal = if self.agents[agent_idx].loc == 2 {
                        0.035
                    } else {
                        0.020
                    };
                    self.agents[agent_idx].integrity =
                        (self.agents[agent_idx].integrity + heal).min(1.0);
                }
            }
            _ => {}
        }
    }

    pub fn finish_tick(&mut self) {
        // 1. Resolve Cooperative Quarry extraction (requires >= 2 distinct bodies within 2 ticks).
        if !self.quarry_extractors_this_tick.is_empty() {
            let ex = std::mem::take(&mut self.quarry_extractors_this_tick);
            let same_tick_coop = self.enable_coop && ex.len() >= 2;
            let flank_coop = self.enable_coop
                && self.quarry_recent_ttl > 0
                && self.quarry_recent_actor != 0
                && ex.iter().any(|&i| self.agents[i].id != self.quarry_recent_actor);
            if same_tick_coop || flank_coop {
                let mut any_gen1_plus = false;
                for &idx in &ex {
                    if self.agents[idx].alive {
                        if self.agents[idx].generation >= 1 {
                            any_gen1_plus = true;
                        }
                        self.agents[idx].energy = (self.agents[idx].energy + 0.36).min(1.0);
                        self.agents[idx].carrying_food =
                            (self.agents[idx].carrying_food + 2).min(3);
                    }
                }
                if flank_coop && !same_tick_coop && self.quarry_recent_idx < self.agents.len() {
                    let prev_i = self.quarry_recent_idx;
                    if self.agents[prev_i].alive
                        && self.agents[prev_i].id == self.quarry_recent_actor
                        && self.agents[prev_i].loc == 1
                    {
                        if self.agents[prev_i].generation >= 1 {
                            any_gen1_plus = true;
                        }
                        self.agents[prev_i].energy = (self.agents[prev_i].energy + 0.30).min(1.0);
                        self.agents[prev_i].carrying_food =
                            (self.agents[prev_i].carrying_food + 1).min(3);
                    }
                }
                self.quarry_recent_ttl = 0;
                self.quarry_recent_actor = 0;
                self.stats.coop_extractions += 1;
                if any_gen1_plus {
                    self.stats.coop_gen1_plus += 1;
                }
            } else {
                // Solo quarry attempt fails to break ore; leaves 2-tick stagger window for a partner.
                let first = ex[0];
                self.quarry_recent_idx = first;
                self.quarry_recent_actor = self.agents[first].id;
                self.quarry_recent_ttl = 2;
            }
        } else if self.quarry_recent_ttl > 0 {
            self.quarry_recent_ttl -= 1;
            if self.quarry_recent_ttl == 0 {
                self.quarry_recent_actor = 0;
            }
        }

        // 2. Regenerate sparse resource stocks slowly.
        self.commons_stock = (self.commons_stock + 0.14).min(4.0);
        self.frontier_stock = (self.frontier_stock + 0.08).min(3.0);

        // 3. Homeostasis, cold waves, huddling warmth, and mortality.
        let mut loc_warm_counts = [0usize; NUM_LOCATIONS];
        for ag in &self.agents {
            if ag.alive && ag.warmth > 0.35 {
                loc_warm_counts[ag.loc] += 1;
            }
        }
        for i in 0..self.agents.len() {
            if !self.agents[i].alive {
                continue;
            }
            let loc = self.agents[i].loc;
            let loc_t = self.loc_temp(loc);
            let others_warm = loc_warm_counts[loc].saturating_sub(if self.agents[i].warmth > 0.35 { 1 } else { 0 });
            let huddle = if loc_t < 0.50 {
                (others_warm.min(3) as f32) * 0.055
            } else {
                0.0
            };
            let ag = &mut self.agents[i];
            ag.age_ticks += 1;
            ag.survival_ticks += 1;
            if ag.repro_cooldown > 0 {
                ag.repro_cooldown -= 1;
            }
            let target_w = (loc_t + 0.14 + huddle).clamp(0.0, 1.0);
            ag.warmth = (ag.warmth + (target_w - ag.warmth) * 0.09).clamp(0.0, 1.0);
            let cold_mult = 1.0 + (0.45 - ag.warmth).max(0.0) * 1.4;
            ag.energy = (ag.energy - 0.016 * cold_mult).max(0.0);
            ag.stamina = (ag.stamina + 0.03).min(1.0);
            if ag.warmth < 0.34 {
                ag.integrity = (ag.integrity - 0.032 * (0.34 - ag.warmth) / 0.34).max(0.0);
            }
            if ag.energy <= 0.0 || ag.warmth <= 0.0 || ag.integrity <= 0.0 || ag.age_ticks >= ag.max_lifespan {
                ag.alive = false;
            }
        }

        // 4. Optional multi-generational infancy nursing & biological reproduction with slot recycling.
        if self.enable_reproduction {
            // Early-infancy nursing (co-located parent transfers small energy to dependent infant).
            let len = self.agents.len();
            for ci in 0..len {
                if !self.agents[ci].alive
                    || self.agents[ci].age_ticks >= 60
                    || self.agents[ci].parent_id == 0
                    || self.agents[ci].energy >= 0.75
                {
                    continue;
                }
                let pid = self.agents[ci].parent_id;
                let cloc = self.agents[ci].loc;
                if let Some(pi) = self
                    .agents
                    .iter()
                    .position(|a| a.alive && a.id == pid && a.loc == cloc && a.energy > 0.45)
                {
                    self.agents[pi].energy = (self.agents[pi].energy - 0.025).max(0.0);
                    self.agents[ci].energy = (self.agents[ci].energy + 0.025).min(1.0);
                    self.agents[ci].last_received_from = pid;
                }
            }

            let mut living = self.agents.iter().filter(|a| a.alive).count();
            let cur_len = self.agents.len();
            for pi in 0..cur_len {
                if living >= MAX_ARENA_POP {
                    break;
                }
                let (can_repro, parent_id, parent_loc, parent_str, parent_gen) = {
                    let p = &self.agents[pi];
                    (
                        p.alive
                            && p.age_ticks >= 220
                            && p.age_ticks <= 950
                            && p.repro_cooldown == 0
                            && p.energy >= 0.72
                            && p.warmth >= 0.62
                            && p.integrity >= 0.80,
                        p.id,
                        p.loc,
                        p.strength,
                        p.generation,
                    )
                };
                if !can_repro {
                    continue;
                }
                self.agents[pi].energy = (self.agents[pi].energy - 0.28).max(0.0);
                self.agents[pi].repro_cooldown = 180;
                let child_strength =
                    (parent_str + (self.rng.next_f32() - 0.5) * 0.16).clamp(0.65, 1.35);
                let child_id = self.next_agent_id;
                self.next_agent_id += 1;
                let child_gen = parent_gen + 1;
                let child = ArenaAgent {
                    id: child_id,
                    loc: parent_loc,
                    strength: child_strength,
                    energy: 0.68,
                    warmth: 0.74,
                    integrity: 1.0,
                    stamina: 1.0,
                    carrying_food: 0,
                    age_ticks: 0,
                    max_lifespan: 1200,
                    alive: true,
                    survival_ticks: 0,
                    generation: child_gen,
                    parent_id,
                    repro_cooldown: 0,
                    last_verb: 255,
                    last_param: 0,
                    last_target: None,
                    last_signal: 0,
                    voiced_signal: 0,
                    last_harmed_by: 0,
                    last_received_from: 0,
                };
                let slot_idx = if let Some(dead_i) = self.agents.iter().position(|a| !a.alive) {
                    self.agents[dead_i] = child;
                    dead_i
                } else if self.agents.len() < MAX_ARENA_POP {
                    let idx = self.agents.len();
                    self.agents.push(child);
                    idx
                } else {
                    break;
                };
                self.births_this_tick.push(ArenaBirthEvent {
                    slot_idx,
                    child_id,
                    parent_id,
                    generation: child_gen,
                });
                self.stats.births += 1;
                if child_gen > self.stats.max_generation {
                    self.stats.max_generation = child_gen;
                }
                living += 1;
            }
        }

        // Update reciprocal pair count.
        let mut recip = 0u64;
        for &(a, b) in &self.directed_gives {
            if a < b && self.directed_gives.contains(&(b, a)) {
                recip += 1;
            }
        }
        self.stats.reciprocal_pairs = recip;
        // Sound travels at the tick boundary, so turn order never decides who hears it.
        for ag in &mut self.agents {
            ag.last_signal = std::mem::take(&mut ag.voiced_signal);
        }
        self.tick += 1;
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mix = |h: &mut u64, v: u64| {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        };
        mix(&mut h, self.tick);
        mix(&mut h, self.rng.state_digest());
        mix(&mut h, self.commons_stock.to_bits() as u64);
        mix(&mut h, self.frontier_stock.to_bits() as u64);
        for ag in &self.agents {
            mix(&mut h, ag.id);
            mix(&mut h, ag.loc as u64);
            mix(&mut h, ag.alive as u64);
            mix(&mut h, ag.carrying_food as u64);
            mix(&mut h, ag.energy.to_bits() as u64);
            mix(&mut h, ag.warmth.to_bits() as u64);
            mix(&mut h, ag.integrity.to_bits() as u64);
        }
        h
    }
}
