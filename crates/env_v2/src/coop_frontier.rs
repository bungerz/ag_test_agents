//! World 5: Cooperative Partial-Observability Frontier.
//!
//! A fast, deterministic 4-location world combining heavy cooperative-only quarry physics
//! (`>= 2` distinct bodies extracting within 2 ticks) with partial observability, roaming hazards,
//! and symmetric two-ear directional acoustics — zero social rules.

use mind_core::v2::{
    ActionOption, PerceivedEntity, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
    SIGNAL_DIM,
};
use mind_core::FeelingSignals;
use world_core::SeededRng;

pub const COOP_LOCATIONS: usize = 4;
pub const MAX_COOP_POP: usize = 32;
// 0 = Base Camp (hazard-immune, warm, scant emergency forage)
// 1 = North Valley
// 2 = South Valley
// 3 = East Valley

#[derive(Clone, Copy, Debug)]
pub struct CoopBirthEvent {
    pub slot_idx: usize,
    pub child_id: u64,
    pub parent_id: u64,
    pub generation: u32,
}

#[derive(Clone, Debug)]
pub struct CoopAgent {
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
    /// Signal emitted during the previous tick, audible symmetrically to all agents this tick.
    pub heard_signal: u8,
    /// Signal emitted during the current tick, promoted to `heard_signal` at next `begin_tick`.
    pub pending_signal: u8,
    pub last_harmed_by: u64,
    pub last_received_from: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CoopFrontierStats {
    pub coop_extractions: u64,
    pub solo_quarry_attempts: u64,
    pub hazard_hits: u64,
    pub signals_a: u64,
    pub signals_b: u64,
    /// `[context][token_idx]` where context: 0=hazard here, 1=quarry here, 2=base camp, 3=neutral valley.
    pub ctx_token_counts: [[u64; 2]; 4],
    pub total_gives: u64,
    pub births: u64,
    pub max_generation: u32,
}

/// Deterministic multi-agent Cooperative Partial-Observability Frontier environment.
pub struct CoopFrontierEnv {
    pub tick: u64,
    pub rng: SeededRng,
    pub agents: Vec<CoopAgent>,
    pub quarry_loc: usize,
    pub hazard_loc: usize,
    pub quarry_first_actor: Option<usize>,
    pub quarry_pending_ttl: u8,
    pub enable_signals: bool,
    /// Toggle for the no_hearing control: sounds can be made, but nobody hears them.
    pub enable_hearing: bool,
    pub enable_reproduction: bool,
    pub births_this_tick: Vec<CoopBirthEvent>,
    next_agent_id: u64,
    pub stats: CoopFrontierStats,
}

impl CoopFrontierEnv {
    pub fn new(n_agents: usize, seed: u64) -> Self {
        let mut rng = SeededRng::from_seed(seed);
        let mut agents = Vec::with_capacity(MAX_COOP_POP.max(n_agents));
        for i in 0..n_agents {
            agents.push(CoopAgent {
                id: (i + 1) as u64,
                loc: i % COOP_LOCATIONS,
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
                heard_signal: 0,
                pending_signal: 0,
                last_harmed_by: 0,
                last_received_from: 0,
            });
        }
        let quarry_loc = 1 + rng.next_range_usize(3);
        let mut hazard_loc = 1 + rng.next_range_usize(3);
        if hazard_loc == quarry_loc {
            hazard_loc = 1 + (quarry_loc % 3);
        }
        Self {
            tick: 0,
            rng,
            agents,
            quarry_loc,
            hazard_loc,
            quarry_first_actor: None,
            quarry_pending_ttl: 0,
            enable_signals: true,
            enable_hearing: true,
            enable_reproduction: false,
            births_this_tick: Vec::new(),
            next_agent_id: (n_agents + 1) as u64,
            stats: CoopFrontierStats::default(),
        }
    }

    fn rotate_events(&mut self) {
        let q = 1 + self.rng.next_range_usize(3);
        let mut h = 1 + self.rng.next_range_usize(3);
        if h == q {
            h = 1 + (q % 3);
        }
        self.quarry_loc = q;
        self.hazard_loc = h;
        self.quarry_first_actor = None;
        self.quarry_pending_ttl = 0;
    }

    pub fn begin_tick(&mut self) {
        self.births_this_tick.clear();
        for ag in &mut self.agents {
            if ag.alive {
                ag.last_harmed_by = 0;
                ag.last_received_from = 0;
                ag.heard_signal = ag.pending_signal;
                ag.pending_signal = 0;
                ag.last_verb = 255;
                ag.last_param = 0;
                ag.last_target = None;
            } else {
                ag.heard_signal = 0;
                ag.pending_signal = 0;
            }
        }
    }

    pub fn fill_observation(&self, agent_idx: usize, out: &mut UniversalObservation) {
        let ag = &self.agents[agent_idx];
        let quarry_here = ag.loc == self.quarry_loc;
        let hazard_here = ag.loc == self.hazard_loc;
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

        // Two-ear directional acoustics: encode heard token (1 or 2) by source valley (locs 1..=3).
        let mut heard_dir = [0.0f32; 6];
        if self.enable_signals && self.enable_hearing {
            for (j, o) in self.agents.iter().enumerate() {
                if j != agent_idx && o.alive && o.loc >= 1 && o.loc < COOP_LOCATIONS {
                    let v_idx = o.loc - 1;
                    if o.heard_signal == 1 {
                        heard_dir[v_idx] = 1.0;
                    } else if o.heard_signal == 2 {
                        heard_dir[3 + v_idx] = 1.0;
                    }
                }
            }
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
        out.self_features[4] = if quarry_here { 1.0 } else { 0.0 };
        out.self_features[5] = (co_located as f32 / 6.0).clamp(0.0, 1.0);
        out.self_features[6] = if quarry_here && self.quarry_pending_ttl > 0 {
            1.0
        } else {
            0.0
        };

        out.cues = [0.0; CUE_DIM];
        for k in 0..6 {
            out.cues[k] = heard_dir[k];
        }

        out.last_contact_harm_id = ag.last_harmed_by;
        out.last_contact_help_id = ag.last_received_from;

        out.entities.clear();
        // Entity 0: local location node (partial observability: quarry/hazard only visible locally).
        let mut nf = [0.0f32; ENTITY_FEAT_DIM];
        nf[ag.loc] = 1.0;
        nf[4] = if quarry_here {
            1.0
        } else if ag.loc == 0 {
            0.20
        } else {
            0.15
        };
        nf[5] = if hazard_here { 1.0 } else { 0.0 };
        nf[6] = (co_located as f32 / 4.0).clamp(0.0, 1.0);
        nf[7] = if quarry_here && self.quarry_pending_ttl > 0 {
            1.0
        } else {
            0.0
        };
        out.entities.push(PerceivedEntity {
                doing: None,
            handle: 3000 + ag.loc,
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
            let mut af = [0.0f32; ENTITY_FEAT_DIM];
            af[0] = if o.carrying_food > 0 { 1.0 } else { 0.0 };
            af[1] = (o.carrying_food as f32 / 3.0).clamp(0.0, 1.0);
            af[2] = oc;
            let mut sig = [0.0f32; SIGNAL_DIM];
            if o.heard_signal > 0 && self.enable_hearing {
                sig[0] = o.heard_signal as f32 / 4.0;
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
        for dest in 0..COOP_LOCATIONS {
            if dest != ag.loc {
                out.options.push(ActionOption {
                    verb: 0,
                    target_slot: None,
                    param: dest as u8,
                });
            }
        }
        // verb 1: Extract / forage at local node
        out.options.push(ActionOption {
            verb: 1,
            target_slot: Some(0),
            param: 0,
        });
        // verb 2: Eat carried food
        if ag.carrying_food > 0 {
            out.options.push(ActionOption {
                verb: 2,
                target_slot: None,
                param: 0,
            });
        }
        // verb 3: Emit cross-valley directional acoustic signal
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
        // verb 4: Transfer carried food to co-located peer
        if ag.carrying_food > 0 {
            for slot in 1..out.entities.len() {
                out.options.push(ActionOption {
                    verb: 4,
                    target_slot: Some(slot as u16),
                    param: 0,
                });
            }
        }
        // verb 5: Rest
        out.options.push(ActionOption {
            verb: 5,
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
                let dest = (opt.param as usize).min(COOP_LOCATIONS - 1);
                if self.agents[agent_idx].stamina >= 0.03 {
                    self.agents[agent_idx].loc = dest;
                    self.agents[agent_idx].stamina =
                        (self.agents[agent_idx].stamina - 0.04).max(0.0);
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy - 0.005).max(0.0);
                }
            }
            1 => {
                let loc = self.agents[agent_idx].loc;
                if self.agents[agent_idx].stamina < 0.03 {
                    return;
                }
                self.agents[agent_idx].stamina =
                    (self.agents[agent_idx].stamina - 0.03).max(0.0);
                if loc == self.quarry_loc {
                    // Heavy cooperative-only quarry: requires >= 2 distinct bodies within 2 ticks.
                    if let Some(first) = self.quarry_first_actor {
                        if first != agent_idx
                            && self.quarry_pending_ttl > 0
                            && first < self.agents.len()
                            && self.agents[first].alive
                            && self.agents[first].loc == self.quarry_loc
                        {
                            self.agents[first].energy =
                                (self.agents[first].energy + 0.42).min(1.0);
                            self.agents[first].carrying_food =
                                (self.agents[first].carrying_food + 1).min(3);
                            self.agents[agent_idx].energy =
                                (self.agents[agent_idx].energy + 0.42).min(1.0);
                            self.agents[agent_idx].carrying_food =
                                (self.agents[agent_idx].carrying_food + 1).min(3);
                            self.quarry_first_actor = None;
                            self.quarry_pending_ttl = 0;
                            self.stats.coop_extractions += 1;
                            return;
                        }
                    }
                    // Solo attempt: too heavy alone; sets 2-tick physical assistance window.
                    self.quarry_first_actor = Some(agent_idx);
                    self.quarry_pending_ttl = 2;
                    self.stats.solo_quarry_attempts += 1;
                } else if loc == 0 {
                    // Base Camp scant emergency forage: slows starvation without sustaining solo life.
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy + 0.014).min(1.0);
                } else {
                    // Empty exposed valley: negligible scrub forage.
                    self.agents[agent_idx].energy =
                        (self.agents[agent_idx].energy + 0.010).min(1.0);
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
                self.agents[agent_idx].pending_signal = tok;
                let loc = self.agents[agent_idx].loc;
                let ctx = if loc == self.hazard_loc {
                    0
                } else if loc == self.quarry_loc {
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
            5 => {
                self.agents[agent_idx].stamina =
                    (self.agents[agent_idx].stamina + 0.18).min(1.0);
                if self.agents[agent_idx].energy > 0.35 {
                    let heal = if self.agents[agent_idx].loc == 0 {
                        0.04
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
        if self.quarry_pending_ttl > 0 {
            self.quarry_pending_ttl -= 1;
            if self.quarry_pending_ttl == 0 {
                self.quarry_first_actor = None;
            }
        }

        let mut loc_counts = [0usize; COOP_LOCATIONS];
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
            ag.energy = (ag.energy - 0.020).max(0.0);
            ag.stamina = (ag.stamina + 0.03).min(1.0);
            let target_w = if ag.loc == 0 { 0.84 } else { 0.68 };
            ag.warmth = (ag.warmth + (target_w - ag.warmth) * 0.08).clamp(0.0, 1.0);
            if ag.loc == haz_loc {
                ag.integrity = (ag.integrity - haz_dmg).max(0.0);
                self.stats.hazard_hits += 1;
            }
            if ag.energy <= 0.0 || ag.integrity <= 0.0 || ag.age_ticks >= ag.max_lifespan {
                ag.alive = false;
            }
        }

        // Optional biological reproduction & slot recycling.
        if self.enable_reproduction {
            let mut living = self.agents.iter().filter(|a| a.alive).count();
            let cur_len = self.agents.len();
            for pi in 0..cur_len {
                if living >= MAX_COOP_POP {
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
                let child = CoopAgent {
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
                    heard_signal: 0,
                    pending_signal: 0,
                    last_harmed_by: 0,
                    last_received_from: 0,
                };
                let slot_idx = if let Some(dead_i) = self.agents.iter().position(|a| !a.alive) {
                    self.agents[dead_i] = child;
                    dead_i
                } else if self.agents.len() < MAX_COOP_POP {
                    let idx = self.agents.len();
                    self.agents.push(child);
                    idx
                } else {
                    break;
                };
                self.births_this_tick.push(CoopBirthEvent {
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

        self.tick += 1;
        if self.tick % 24 == 0 {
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
        mix(&mut h, self.quarry_loc as u64);
        mix(&mut h, self.hazard_loc as u64);
        mix(&mut h, self.quarry_pending_ttl as u64);
        for ag in &self.agents {
            mix(&mut h, ag.id);
            mix(&mut h, ag.loc as u64);
            mix(&mut h, ag.alive as u64);
            mix(&mut h, ag.carrying_food as u64);
            mix(&mut h, ag.heard_signal as u64);
            mix(&mut h, ag.energy.to_bits() as u64);
            mix(&mut h, ag.integrity.to_bits() as u64);
        }
        h
    }
}
