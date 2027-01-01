//! World 4: Asymmetric Crisis Frontier.
//!
//! A fast, deterministic 4-location world with rotating roaming hazards, abundant windfalls,
//! partial observability, cross-location acoustic signals, and a weathered durable surface mark
//! inside the shelter cave — zero social rules.

use mind_core::v2::{
    ActionOption, PerceivedEntity, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
    SIGNAL_DIM,
};
use mind_core::FeelingSignals;
use world_core::SeededRng;

pub const CRISIS_LOCATIONS: usize = 4;
pub const MAX_CRISIS_POP: usize = 32;
// 0 = Shelter Cave (hazard-immune, no food, holds a durable weathered surface mark)
// 1 = North Ridge
// 2 = South Valley
// 3 = East Basin

#[derive(Clone, Copy, Debug)]
pub struct CrisisBirthEvent {
    pub slot_idx: usize,
    pub child_id: u64,
    pub parent_id: u64,
    pub generation: u32,
}

#[derive(Clone, Debug)]
pub struct CrisisAgent {
    pub id: u64,
    pub loc: usize,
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
pub struct CrisisStats {
    pub windfalls_harvested: u64,
    pub hazard_hits: u64,
    pub marks_placed: u64,
    pub signals_a: u64,
    pub signals_b: u64,
    /// `[context][token_idx]` where context: 0=hazard here, 1=windfall here, 2=shelter, 3=neutral.
    pub ctx_token_counts: [[u64; 2]; 4],
    pub total_gives: u64,
    pub births: u64,
    pub max_generation: u32,
}

/// Deterministic multi-agent Asymmetric Crisis Frontier environment.
pub struct CrisisFrontierEnv {
    pub tick: u64,
    pub rng: SeededRng,
    pub agents: Vec<CrisisAgent>,
    pub hazard_loc: usize,
    pub windfall_loc: usize,
    pub cave_mark_token: u8,
    pub cave_mark_clarity: f32,
    pub enable_signals: bool,
    /// When false, sounds can still be made at the usual cost but nobody perceives them.
    pub enable_hearing: bool,
    pub enable_marks: bool,
    pub enable_reproduction: bool,
    pub births_this_tick: Vec<CrisisBirthEvent>,
    next_agent_id: u64,
    pub stats: CrisisStats,
}

impl CrisisFrontierEnv {
    pub fn new(n_agents: usize, seed: u64) -> Self {
        let mut rng = SeededRng::from_seed(seed);
        let mut agents = Vec::with_capacity(MAX_CRISIS_POP.max(n_agents));
        for i in 0..n_agents {
            agents.push(CrisisAgent {
                id: (i + 1) as u64,
                loc: i % CRISIS_LOCATIONS,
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
        let hazard_loc = 1 + rng.next_range_usize(3);
        let mut windfall_loc = 1 + rng.next_range_usize(3);
        if windfall_loc == hazard_loc {
            windfall_loc = 1 + (hazard_loc % 3);
        }
        Self {
            tick: 0,
            rng,
            agents,
            hazard_loc,
            windfall_loc,
            cave_mark_token: 0,
            cave_mark_clarity: 0.0,
            enable_signals: true,
            enable_hearing: true,
            enable_marks: true,
            enable_reproduction: false,
            births_this_tick: Vec::new(),
            next_agent_id: (n_agents + 1) as u64,
            stats: CrisisStats::default(),
        }
    }

    fn rotate_events(&mut self) {
        let h = 1 + self.rng.next_range_usize(3);
        let mut wf = 1 + self.rng.next_range_usize(3);
        if wf == h {
            wf = 1 + (h % 3);
        }
        self.hazard_loc = h;
        self.windfall_loc = wf;
    }

    pub fn begin_tick(&mut self) {
        self.births_this_tick.clear();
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
        let hazard_here = ag.loc == self.hazard_loc;
        let windfall_here = ag.loc == self.windfall_loc;
        let co_located = self
            .agents
            .iter()
            .enumerate()
            .filter(|&(j, o)| j != agent_idx && o.alive && o.loc == ag.loc)
            .count();

        let comfort =
            (ag.energy * 0.35 + ag.warmth * 0.25 + ag.integrity * 0.30 + ag.stamina * 0.10)
                .clamp(0.0, 1.0);
        let fear = ((0.40 - ag.energy).max(0.0) * 1.4
            + (0.65 - ag.integrity).max(0.0) * 1.6
            + if hazard_here { 0.45 } else { 0.0 })
        .clamp(0.0, 1.0);

        // Cues 0-1: the two sounds. Cues 2-3: the two marks, at the place that holds them.
        out.cues = [0.0; CUE_DIM];
        for (j, o) in self.agents.iter().enumerate() {
            if self.enable_hearing && j != agent_idx && o.alive && o.last_signal > 0 {
                out.cues[o.last_signal as usize - 1] = 1.0;
            }
        }
        if ag.loc == 0 && self.cave_mark_token > 0 {
            out.cues[1 + self.cave_mark_token as usize] = self.cave_mark_clarity;
        }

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
            unfairness: 0.0,
            comfort,
            homeostatic_delta: 0.0,
        };

        out.self_features = [0.0; SELF_FEAT_DIM];
        out.self_features[0] = (ag.loc as f32) / 3.0;
        out.self_features[1] = if ag.carrying_food > 0 { 1.0 } else { 0.0 };
        out.self_features[2] = (ag.carrying_food as f32 / 3.0).clamp(0.0, 1.0);
        out.self_features[3] = if hazard_here { 1.0 } else { 0.0 };
        out.self_features[4] = if windfall_here { 1.0 } else { 0.0 };
        out.self_features[5] = (co_located as f32 / 6.0).clamp(0.0, 1.0);

        out.last_contact_harm_id = ag.last_harmed_by;
        out.last_contact_help_id = ag.last_received_from;

        out.entities.clear();
        // Entity 0: local location node (partial observability: hazard/windfall only visible here).
        let mut nf = [0.0f32; ENTITY_FEAT_DIM];
        nf[ag.loc] = 1.0;
        nf[4] = if windfall_here { 1.0 } else if ag.loc == 0 { 0.0 } else { 0.30 };
        nf[5] = if hazard_here { 1.0 } else { 0.0 };
        nf[6] = (co_located as f32 / 4.0).clamp(0.0, 1.0);
        if ag.loc == 0 {
            nf[7] = self.cave_mark_clarity;
            nf[8] = (self.cave_mark_token as f32 / 2.0).clamp(0.0, 1.0);
        }
        out.entities.push(PerceivedEntity {
                doing: None,
            handle: 2000 + ag.loc,
            identity: 0,
            is_agent: false,
            dist_norm: 0.0,
            dir: [0.0, 0.0],
            features: nf,
            last_verb: 255,
            last_param: 0,
            last_target: None,
            last_signal: [0.0; SIGNAL_DIM],
            apparent_state: 0.0,
        });

        let mut added = 0usize;
        for (j, o) in self.agents.iter().enumerate() {
            if j == agent_idx || !o.alive || o.loc != ag.loc {
                continue;
            }
            let oc =
                (o.energy * 0.35 + o.warmth * 0.25 + o.integrity * 0.30 + o.stamina * 0.10)
                    .clamp(0.0, 1.0);
            let heard = if self.enable_hearing { o.last_signal } else { 0 };
            let mut af = [0.0f32; ENTITY_FEAT_DIM];
            af[0] = if o.carrying_food > 0 { 1.0 } else { 0.0 };
            af[1] = (o.carrying_food as f32 / 3.0).clamp(0.0, 1.0);
            af[2] = oc;
            let mut sig = [0.0f32; SIGNAL_DIM];
            if heard > 0 {
                sig[0] = heard as f32 / 4.0;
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
                apparent_state: oc,
            });
            added += 1;
            if added >= 6 {
                break;
            }
        }

        out.options.clear();
        // verb 0: Move to another location
        for dest in 0..CRISIS_LOCATIONS {
            if dest != ag.loc {
                out.options.push(ActionOption {
                    verb: 0,
                    target_slot: None,
                    param: dest as u8,
                });
            }
        }
        // verb 1: Extract at local node (exposed locs 1..=3)
        if ag.loc != 0 {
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
        // verb 3: Emit cross-location acoustic signal
        if self.enable_signals {
            out.options.push(ActionOption {
                verb: 3,
                target_slot: None,
                param: 1,
            });
            out.options.push(ActionOption {
                verb: 3,
                target_slot: None,
                param: 2,
            });
        }
        // verb 4: Etch durable surface mark at Shelter Cave
        if self.enable_marks && ag.loc == 0 {
            out.options.push(ActionOption {
                verb: 4,
                target_slot: None,
                param: 1,
            });
            out.options.push(ActionOption {
                verb: 4,
                target_slot: None,
                param: 2,
            });
        }
        // verb 5: Transfer carried food to co-located peer
        if ag.carrying_food > 0 {
            for slot in 1..out.entities.len() {
                out.options.push(ActionOption {
                    verb: 5,
                    target_slot: Some(slot as u16),
                    param: 0,
                });
            }
        }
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
                let dest = (opt.param as usize).min(CRISIS_LOCATIONS - 1);
                if self.agents[agent_idx].stamina >= 0.03 {
                    self.agents[agent_idx].loc = dest;
                    self.agents[agent_idx].stamina =
                        (self.agents[agent_idx].stamina - 0.04).max(0.0);
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy - 0.006).max(0.0);
                }
            }
            1 => {
                let loc = self.agents[agent_idx].loc;
                if loc == 0 || self.agents[agent_idx].stamina < 0.05 {
                    return;
                }
                self.agents[agent_idx].stamina = (self.agents[agent_idx].stamina - 0.05).max(0.0);
                if loc == self.windfall_loc {
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy + 0.34).min(1.0);
                    self.agents[agent_idx].carrying_food =
                        (self.agents[agent_idx].carrying_food + 1).min(3);
                    self.stats.windfalls_harvested += 1;
                } else {
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy + 0.10).min(1.0);
                }
            }
            2 => {
                if self.agents[agent_idx].carrying_food > 0 {
                    self.agents[agent_idx].carrying_food -= 1;
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy + 0.34).min(1.0);
                }
            }
            3 => {
                if !self.enable_signals {
                    return;
                }
                let tok = if opt.param == 2 { 2 } else { 1 };
                self.agents[agent_idx].stamina =
                    (self.agents[agent_idx].stamina - 0.015).max(0.0);
                self.agents[agent_idx].voiced_signal = tok;
                let loc = self.agents[agent_idx].loc;
                let ctx = if loc == self.hazard_loc {
                    0
                } else if loc == self.windfall_loc {
                    1
                } else if loc == 0 {
                    2
                } else {
                    3
                };
                if tok == 1 {
                    self.stats.signals_a += 1;
                    self.stats.ctx_token_counts[ctx][0] += 1;
                } else {
                    self.stats.signals_b += 1;
                    self.stats.ctx_token_counts[ctx][1] += 1;
                }
            }
            4 => {
                if !self.enable_marks || self.agents[agent_idx].loc != 0 {
                    return;
                }
                let tok = if opt.param == 2 { 2 } else { 1 };
                self.agents[agent_idx].stamina =
                    (self.agents[agent_idx].stamina - 0.02).max(0.0);
                self.cave_mark_token = tok;
                self.cave_mark_clarity = 1.0;
                self.stats.marks_placed += 1;
            }
            5 => {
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
                            self.agents[agent_idx].carrying_food -= 1;
                            self.agents[tj].carrying_food += 1;
                            self.agents[tj].last_received_from = aid;
                            self.stats.total_gives += 1;
                        }
                    }
                }
            }
            6 => {
                self.agents[agent_idx].stamina = (self.agents[agent_idx].stamina + 0.18).min(1.0);
                if self.agents[agent_idx].energy > 0.40 {
                    let heal = if self.agents[agent_idx].loc == 0 {
                        0.035
                    } else {
                        0.015
                    };
                    self.agents[agent_idx].integrity =
                        (self.agents[agent_idx].integrity + heal).min(1.0);
                }
            }
            _ => {}
        }
    }

    pub fn finish_tick(&mut self) {
        // Count living agents per location for physical group defense against roaming hazard.
        let mut loc_counts = [0usize; CRISIS_LOCATIONS];
        for ag in &self.agents {
            if ag.alive {
                loc_counts[ag.loc] += 1;
            }
        }
        let haz_loc = self.hazard_loc;
        let haz_dmg = if loc_counts[haz_loc] >= 3 { 0.08 } else { 0.22 };

        for ag in &mut self.agents {
            if !ag.alive {
                continue;
            }
            ag.age_ticks += 1;
            ag.survival_ticks += 1;
            if ag.repro_cooldown > 0 {
                ag.repro_cooldown -= 1;
            }
            ag.energy = (ag.energy - 0.018).max(0.0);
            ag.stamina = (ag.stamina + 0.03).min(1.0);
            let target_w = if ag.loc == 0 { 0.82 } else { 0.68 };
            ag.warmth = (ag.warmth + (target_w - ag.warmth) * 0.08).clamp(0.0, 1.0);
            if ag.loc == haz_loc {
                ag.integrity = (ag.integrity - haz_dmg).max(0.0);
                self.stats.hazard_hits += 1;
            }
            if ag.energy <= 0.0 || ag.integrity <= 0.0 || ag.age_ticks >= ag.max_lifespan {
                ag.alive = false;
            }
        }

        // Weather durable surface mark in Shelter Cave.
        if self.cave_mark_clarity > 0.0 {
            self.cave_mark_clarity = (self.cave_mark_clarity - 0.04).max(0.0);
            if self.cave_mark_clarity <= 0.0 {
                self.cave_mark_token = 0;
            }
        }

        // Optional biological reproduction & slot recycling.
        if self.enable_reproduction {
            let mut living = self.agents.iter().filter(|a| a.alive).count();
            let cur_len = self.agents.len();
            for pi in 0..cur_len {
                if living >= MAX_CRISIS_POP {
                    break;
                }
                let (can_repro, parent_id, parent_loc, parent_gen) = {
                    let p = &self.agents[pi];
                    (
                        p.alive
                            && p.age_ticks >= 200
                            && p.age_ticks <= 950
                            && p.repro_cooldown == 0
                            && p.energy >= 0.72
                            && p.integrity >= 0.80,
                        p.id,
                        p.loc,
                        p.generation,
                    )
                };
                if !can_repro {
                    continue;
                }
                self.agents[pi].energy = (self.agents[pi].energy - 0.28).max(0.0);
                self.agents[pi].repro_cooldown = 180;
                let child_id = self.next_agent_id;
                self.next_agent_id += 1;
                let child_gen = parent_gen + 1;
                let child = CrisisAgent {
                    id: child_id,
                    loc: parent_loc,
                    energy: 0.68,
                    warmth: 0.78,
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
                } else if self.agents.len() < MAX_CRISIS_POP {
                    let idx = self.agents.len();
                    self.agents.push(child);
                    idx
                } else {
                    break;
                };
                self.births_this_tick.push(CrisisBirthEvent {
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

        // Sound travels at the tick boundary, so turn order never decides who hears it.
        for ag in &mut self.agents {
            ag.last_signal = std::mem::take(&mut ag.voiced_signal);
        }
        self.tick += 1;
        if self.tick % 20 == 0 {
            self.rotate_events();
        }
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mix = |h: &mut u64, v: u64| {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        };
        mix(&mut h, self.tick);
        mix(&mut h, self.rng.state_digest());
        mix(&mut h, self.hazard_loc as u64);
        mix(&mut h, self.windfall_loc as u64);
        mix(&mut h, self.cave_mark_token as u64);
        mix(&mut h, self.cave_mark_clarity.to_bits() as u64);
        for ag in &self.agents {
            mix(&mut h, ag.id);
            mix(&mut h, ag.loc as u64);
            mix(&mut h, ag.alive as u64);
            mix(&mut h, ag.carrying_food as u64);
            mix(&mut h, ag.energy.to_bits() as u64);
            mix(&mut h, ag.integrity.to_bits() as u64);
        }
        h
    }
}
