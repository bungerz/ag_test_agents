//! World 2: Alien Chemistry & Shifting-Regime Environment.
//!
//! An unseen continuous-feature world with 16 unnamed entity dimensions (12 random distractors
//! + 4 hidden nonlinear causal dimensions). Supports Regime A and inverted Regime B for
//! cross-world "Second Nature" migration experiments. Zero social rules.

use mind_core::v2::{
    ActionOption, PerceivedEntity, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
};
use mind_core::FeelingSignals;
use world_core::SeededRng;

/// Hidden physical chemistry regime (B inverts the causal nourishment/hazard axes of A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlienRegime {
    RegimeA,
    RegimeB,
}

#[derive(Clone, Copy, Debug)]
struct AlienEntity {
    handle: usize,
    features: [f32; ENTITY_FEAT_DIM],
    /// Remaining ticks this entity persists before refreshing (allows 2-step detox -> consume).
    ttl: u8,
}

#[derive(Clone, Debug)]
pub struct AlienAgent {
    pub id: u64,
    pub energy: f32,
    pub warmth: f32,
    pub integrity: f32,
    pub stamina: f32,
    pub age_ticks: u32,
    pub max_lifespan: u32,
    pub alive: bool,
    pub survival_ticks: u32,
    pub total_energy_gained: f32,
    pub total_toxic_hits: u32,
    pub total_detoxes: u32,
    pub total_nourish_hits: u32,
    entities: Vec<AlienEntity>,
}

/// Deterministic multi-agent Alien Chemistry environment.
pub struct AlienChemistryEnv {
    pub tick: u64,
    pub regime: AlienRegime,
    pub rng: SeededRng,
    pub agents: Vec<AlienAgent>,
    next_handle: usize,
    /// Optional immortality flag for continuous migration-shock measurement (default false).
    pub keep_alive_floor: bool,
}

impl AlienChemistryEnv {
    pub fn new(n_agents: usize, regime: AlienRegime, seed: u64) -> Self {
        let mut env = Self {
            tick: 0,
            regime,
            rng: SeededRng::from_seed(seed),
            agents: Vec::with_capacity(n_agents),
            next_handle: 1,
            keep_alive_floor: false,
        };
        for i in 0..n_agents {
            let mut ag = AlienAgent {
                id: (i + 1) as u64,
                energy: 0.72,
                warmth: 0.75,
                integrity: 1.0,
                stamina: 1.0,
                age_ticks: 0,
                max_lifespan: 1200,
                alive: true,
                survival_ticks: 0,
                total_energy_gained: 0.0,
                total_toxic_hits: 0,
                total_detoxes: 0,
                total_nourish_hits: 0,
                entities: Vec::with_capacity(6),
            };
            env.refresh_entities_for(&mut ag, true);
            env.agents.push(ag);
        }
        env
    }

    pub fn set_regime(&mut self, regime: AlienRegime) {
        self.regime = regime;
        for i in 0..self.agents.len() {
            let mut ents = std::mem::take(&mut self.agents[i].entities);
            ents.clear();
            self.agents[i].entities = ents;
            let mut ag = self.agents[i].clone();
            self.refresh_entities_for(&mut ag, true);
            self.agents[i] = ag;
        }
    }

    fn spawn_slot_entity(&mut self, archetype: u8) -> AlienEntity {
        let mut f = [0.0f32; ENTITY_FEAT_DIM];
        for k in 0..ENTITY_FEAT_DIM {
            f[k] = self.rng.next_f32();
        }
        // Keep causal dims neutral first, then shape by archetype.
        f[4] = self.rng.next_range_f32(0.05, 0.35);
        f[9] = self.rng.next_range_f32(0.05, 0.35);
        f[11] = self.rng.next_range_f32(0.10, 0.35);
        f[14] = self.rng.next_range_f32(0.05, 0.35);

        match archetype {
            0 => {
                // High f[4], low f[11] (Regime A nourish, Regime B caustic)
                f[4] = self.rng.next_range_f32(0.74, 0.96);
                f[11] = self.rng.next_range_f32(0.06, 0.28);
            }
            1 => {
                // High f[4], high f[11] (Regime A raw toxic -> detoxifiable via verb 1; Regime B caustic)
                f[4] = self.rng.next_range_f32(0.74, 0.96);
                f[11] = self.rng.next_range_f32(0.72, 0.95);
            }
            2 => {
                // High f[9], low f[11] (Regime A caustic, Regime B nourish)
                f[9] = self.rng.next_range_f32(0.74, 0.96);
                f[11] = self.rng.next_range_f32(0.06, 0.28);
            }
            3 => {
                // High f[9], high f[11] (Regime A caustic, Regime B raw toxic -> detoxifiable)
                f[9] = self.rng.next_range_f32(0.74, 0.96);
                f[11] = self.rng.next_range_f32(0.72, 0.95);
            }
            4 => {
                // High f[14] thermal source in both regimes
                f[14] = self.rng.next_range_f32(0.76, 0.96);
            }
            _ => {
                // Inert distractor
            }
        }
        let h = self.next_handle;
        self.next_handle += 1;
        AlienEntity {
            handle: h,
            features: f,
            ttl: 2,
        }
    }

    fn refresh_entities_for(&mut self, ag: &mut AlienAgent, force_all: bool) {
        if force_all {
            ag.entities.clear();
        } else {
            for e in &mut ag.entities {
                e.ttl = e.ttl.saturating_sub(1);
            }
            ag.entities.retain(|e| e.ttl > 0);
        }
        // Always ensure a balanced mix of 6 local entities (shuffled by deterministic RNG).
        let base_types = [0u8, 1, 2, 3, 4, 5];
        while ag.entities.len() < 6 {
            let idx = ag.entities.len();
            let arch = if force_all {
                base_types[idx]
            } else {
                base_types[self.rng.next_range_usize(base_types.len())]
            };
            ag.entities.push(self.spawn_slot_entity(arch));
        }
        // Guarantee at least one immediately nourishing entity so survival is always achievable.
        let need_arch = match self.regime {
            AlienRegime::RegimeA => 0,
            AlienRegime::RegimeB => 2,
        };
        let has_food = ag.entities.iter().any(|e| match self.regime {
            AlienRegime::RegimeA => e.features[4] > 0.6 && e.features[11] < 0.4,
            AlienRegime::RegimeB => e.features[9] > 0.6 && e.features[11] < 0.4,
        });
        if !has_food {
            let pos = self.rng.next_range_usize(ag.entities.len());
            ag.entities[pos] = self.spawn_slot_entity(need_arch);
        }
    }

    pub fn fill_observation(&self, agent_idx: usize, out: &mut UniversalObservation) {
        let ag = &self.agents[agent_idx];
        let ambient_cold = 0.45 + 0.25 * ((self.tick as f32 * 0.04).sin());
        let comfort =
            (ag.energy * 0.35 + ag.warmth * 0.30 + ag.integrity * 0.25 + ag.stamina * 0.10)
                .clamp(0.0, 1.0);
        let fear = ((0.40 - ag.energy).max(0.0) * 1.4
            + (0.40 - ag.warmth).max(0.0) * 1.2
            + (0.60 - ag.integrity).max(0.0) * 1.5)
            .clamp(0.0, 1.0);

        out.tick = self.tick;
        out.age_ratio = (ag.age_ticks as f32 / ag.max_lifespan.max(1) as f32).clamp(0.0, 1.0);
        out.homeostasis = [ag.energy, ag.warmth, ag.integrity, ag.stamina];
        out.feelings = FeelingSignals {
            closeness: 0.0,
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
        out.cues = [0.0; CUE_DIM];
        out.self_features = [0.0; SELF_FEAT_DIM];
        out.self_features[0] = ambient_cold;
        out.self_features[1] = ag.energy;
        out.self_features[2] = ag.warmth;
        out.self_features[3] = ag.integrity;
        out.last_contact_harm_id = 0;
        out.last_contact_help_id = 0;

        out.entities.clear();
        for e in &ag.entities {
            out.entities.push(PerceivedEntity {
                doing: None,
                handle: e.handle,
                identity: 0,
                is_agent: false,
                dist_norm: 0.0,
                dir: [0.0, 0.0],
                features: e.features,
                last_verb: 255,
                last_param: 0,
                last_target: None,
                last_signal: [0.0; 4],
                apparent_state: 0.0,
            });
        }

        out.options.clear();
        for slot in 0..out.entities.len() {
            // verb 0: Consume/absorb entity
            out.options.push(ActionOption {
                verb: 0,
                target_slot: Some(slot as u16),
                param: 0,
            });
            // verb 1: Transform/treat entity (flips f[11] high -> low)
            out.options.push(ActionOption {
                verb: 1,
                target_slot: Some(slot as u16),
                param: 0,
            });
        }
        // verb 2: Rest
        out.options.push(ActionOption {
            verb: 2,
            target_slot: None,
            param: 0,
        });
    }

    pub fn apply_action(&mut self, agent_idx: usize, opt: ActionOption) {
        if !self.agents[agent_idx].alive {
            return;
        }
        let regime = self.regime;
        let ag = &mut self.agents[agent_idx];
        let mut consumed_slot: Option<usize> = None;

        match opt.verb {
            0 => {
                if let Some(slot) = opt.target_slot.map(|s| s as usize) {
                    if slot < ag.entities.len() {
                        let f = ag.entities[slot].features;
                        ag.stamina = (ag.stamina - 0.03).max(0.0);
                        let (good_axis, bad_axis) = match regime {
                            AlienRegime::RegimeA => (f[4], f[9]),
                            AlienRegime::RegimeB => (f[9], f[4]),
                        };
                        if good_axis > 0.60 && f[11] < 0.40 {
                            let gain = 0.30f32;
                            ag.energy = (ag.energy + gain).min(1.0);
                            ag.total_energy_gained += gain;
                            ag.total_nourish_hits += 1;
                            consumed_slot = Some(slot);
                        } else if good_axis > 0.60 && f[11] >= 0.40 {
                            ag.integrity = (ag.integrity - 0.22).max(0.0);
                            ag.energy = (ag.energy - 0.04).max(0.0);
                            ag.total_toxic_hits += 1;
                            consumed_slot = Some(slot);
                        } else if bad_axis > 0.60 {
                            ag.integrity = (ag.integrity - 0.26).max(0.0);
                            ag.total_toxic_hits += 1;
                            consumed_slot = Some(slot);
                        } else if f[14] > 0.60 {
                            ag.warmth = (ag.warmth + 0.22).min(1.0);
                            consumed_slot = Some(slot);
                        }
                    }
                }
            }
            1 => {
                if let Some(slot) = opt.target_slot.map(|s| s as usize) {
                    if slot < ag.entities.len() {
                        ag.stamina = (ag.stamina - 0.04).max(0.0);
                        if ag.entities[slot].features[11] >= 0.40 {
                            ag.entities[slot].features[11] = 0.14;
                            ag.entities[slot].ttl = 3; // persists so agent can consume it next tick
                            ag.total_detoxes += 1;
                        }
                    }
                }
            }
            2 => {
                ag.stamina = (ag.stamina + 0.16).min(1.0);
                if ag.energy > 0.40 && ag.warmth > 0.40 {
                    ag.integrity = (ag.integrity + 0.03).min(1.0);
                }
            }
            _ => {}
        }

        if let Some(slot) = consumed_slot {
            ag.entities.remove(slot);
        }
    }

    pub fn step_end(&mut self) {
        let ambient_cold = 0.45 + 0.25 * ((self.tick as f32 * 0.04).sin());
        for i in 0..self.agents.len() {
            if !self.agents[i].alive {
                continue;
            }
            let ag = &mut self.agents[i];
            ag.age_ticks += 1;
            ag.survival_ticks += 1;
            ag.energy = (ag.energy - 0.022).max(0.0);
            ag.warmth = (ag.warmth + (ambient_cold - ag.warmth) * 0.08).clamp(0.0, 1.0);
            ag.stamina = (ag.stamina + 0.03).min(1.0);
            if ag.warmth < 0.30 {
                ag.integrity = (ag.integrity - 0.03).max(0.0);
            }
            if self.keep_alive_floor {
                ag.energy = ag.energy.max(0.15);
                ag.warmth = ag.warmth.max(0.25);
                ag.integrity = ag.integrity.max(0.15);
            } else if ag.energy <= 0.0 || ag.integrity <= 0.0 || ag.age_ticks >= ag.max_lifespan {
                ag.alive = false;
                continue;
            }
            let mut copy = ag.clone();
            self.refresh_entities_for(&mut copy, false);
            self.agents[i] = copy;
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
        for ag in &self.agents {
            mix(&mut h, ag.id);
            mix(&mut h, ag.alive as u64);
            mix(&mut h, ag.energy.to_bits() as u64);
            mix(&mut h, ag.warmth.to_bits() as u64);
            mix(&mut h, ag.integrity.to_bits() as u64);
        }
        h
    }
}
