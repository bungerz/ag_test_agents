//! Phase 2 Multi-World Generalization Suite (`--suite v2`).
//!
//! Tests the exact same blank-at-birth `MacroHumanMind` (zero per-world code) across:
//! 1. World 2 — Alien Chemistry (unseen nonlinear continuous physics + 12 distractors)
//! 2. Test 4 — Cross-World "Second Nature" Migration (Regime A -> inverted Regime B: adults vs newborns)
//! 3. World 1 — `world_core` Wilderness via `WildernessAdapter` (10 presets + speed)
//! 4. World 3 — Macro Social / Power / Interdependence Arena (4-node graph)

use crate::layer4::compute_mutual_info_bits;
use env_v2::{
    AlienChemistryEnv, AlienRegime, CoopFrontierEnv, CrisisFrontierEnv, MacroArenaEnv,
    WildernessAdapter, MAX_ARENA_POP, MAX_COOP_POP, MAX_CRISIS_POP,
};
use mind_core::v2::{
    MacroHumanMind, MacroMindConfig, UniversalMind, UniversalObservation, UniversalRandomMind,
    ENTITY_FEAT_DIM,
};
use std::time::Instant;
use world_core::scales::MAX_LIVING_BODIES;
use world_core::{DeathCause, Dna, World, WorldPreset};

#[inline]
fn agent_seed(world_seed: u64, tick: u64, idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[derive(Clone, Debug, Default)]
pub struct AlienBenchSummary {
    pub mean_surv_macro: f64,
    pub mean_surv_no_sal: f64,
    pub mean_surv_rand: f64,
    pub mean_energy_macro: f64,
    pub mean_energy_rand: f64,
    pub mean_toxic_macro: f64,
    pub mean_toxic_rand: f64,
    pub mean_detox_macro: f64,
    pub salience_f4: f64,
    pub salience_f9: f64,
    pub salience_f11: f64,
    pub salience_f14: f64,
    pub salience_distractor_mean: f64,
}

#[derive(Clone, Debug, Default)]
pub struct MigrationSummary {
    pub late_a_habit_rate: f64,
    pub pre_mig_surprise: f64,
    pub post_mig_peak_surprise: f64,
    pub early_b_adult_habit_rate: f64,
    pub early_b_adult_net_hits: f64, // nourish - toxic per agent
    pub late_b_adult_net_hits: f64,
    pub early_b_newborn_net_hits: f64,
    pub late_b_newborn_net_hits: f64,
}

#[derive(Clone, Debug, Default)]
pub struct WildernessV2Summary {
    pub mean_surv_macro: f64,
    pub mean_surv_rand: f64,
    pub total_eats_macro: u64,
    pub total_eats_rand: u64,
    pub us_per_agent_tick: f64,
    pub mean_concepts: f64,
    pub mean_habits: f64,
    pub habit_fire_frac: f64,
}

#[derive(Clone, Debug, Default)]
pub struct ArenaCondSummary {
    pub name: &'static str,
    pub mean_surv: f64,
    pub coop_extractions: u64,
    pub solo_extractions: u64,
    pub total_gives: u64,
    pub reciprocal_pairs: u64,
    pub total_strikes: u64,
    pub speaker_mi_bits: f64,
}

#[derive(Clone, Debug, Default)]
pub struct ArenaMultiGenSummary {
    pub name: &'static str,
    pub persisted_seeds: usize,
    pub mean_end_pop: f64,
    pub total_births: u64,
    pub max_generation: u32,
    pub coop_total: u64,
    pub coop_gen1_plus: u64,
    pub mean_gen1_surv: f64,
    pub social_priors_seeded: u64,
    pub social_routines_seeded: u64,
    pub habit_fire_frac: f64,
}

#[derive(Clone, Debug, Default)]
pub struct WildernessMultiGenSummary {
    pub name: &'static str,
    pub persisted_worlds: usize,
    pub total_births: u64,
    pub max_generation: u32,
    pub social_priors_seeded: u64,
    pub social_routines_seeded: u64,
    pub mean_spawn_links: f64,
    pub mean_habits: f64,
    pub habit_fire_frac: f64,
    pub routine_fires: u64,
    pub deaths_s: u64,
    pub deaths_h: u64,
    pub deaths_i: u64,
    pub deaths_o: u64,
    pub us_per_agent_tick: f64,
}

#[derive(Clone, Debug, Default)]
pub struct CrisisCondSummary {
    pub name: &'static str,
    pub mean_surv: f64,
    pub births: u64,
    pub windfalls: u64,
    pub hazard_hits: u64,
    pub marks_placed: u64,
    pub signal_mi_bits: f64,
    pub habit_fire_frac: f64,
    pub routine_fires: u64,
    pub active_gated_cues: u64,
}

#[derive(Clone, Debug, Default)]
pub struct CoopCommCondSummary {
    pub name: &'static str,
    pub mean_surv: f64,
    pub births: u64,
    pub coop_extractions: u64,
    pub solo_attempts: u64,
    pub hazard_hits: u64,
    pub signals_total: u64,
    pub signal_mi_bits: f64,
    pub habit_fire_frac: f64,
    pub routine_fires: u64,
    pub active_gated_cues: u64,
}

#[derive(Clone, Debug, Default)]
pub struct V2SuiteReport {
    pub seeds: usize,
    pub alien: AlienBenchSummary,
    pub migration: MigrationSummary,
    pub wilderness: WildernessV2Summary,
    pub arena: Vec<ArenaCondSummary>,
    pub arena_multigen: Vec<ArenaMultiGenSummary>,
    pub wilderness_multigen: Vec<WildernessMultiGenSummary>,
    pub crisis: Vec<CrisisCondSummary>,
    pub coop_frontier: Vec<CoopCommCondSummary>,
}

fn run_alien_condition(n_seeds: usize, kind: u8) -> (f64, f64, f64, f64, [f64; ENTITY_FEAT_DIM]) {
    let n_agents = 12usize;
    let ticks = 600u64;
    let mut surv_sum = 0.0f64;
    let mut energy_sum = 0.0f64;
    let mut toxic_sum = 0.0f64;
    let mut detox_sum = 0.0f64;
    let mut sal_sum = [0.0f64; ENTITY_FEAT_DIM];
    let mut total_agents = 0usize;

    for s in 0..n_seeds {
        let seed = 0x2a11_e000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(7919));
        let mut env = AlienChemistryEnv::new(n_agents, AlienRegime::RegimeA, seed);
        let mut minds: Vec<Box<dyn UniversalMind>> = (0..n_agents)
            .map(|_| match kind {
                0 => Box::new(MacroHumanMind::new()) as Box<dyn UniversalMind>,
                1 => Box::new(MacroHumanMind::new_with_config(MacroMindConfig {
                    enable_salience: false,
                    ..MacroMindConfig::default()
                })) as Box<dyn UniversalMind>,
                _ => Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>,
            })
            .collect();
        let mut obs = UniversalObservation::default();

        for t in 0..ticks {
            let mut any_alive = false;
            for i in 0..n_agents {
                if !env.agents[i].alive {
                    continue;
                }
                any_alive = true;
                env.fill_observation(i, &mut obs);
                let choice = minds[i].decide(&obs, agent_seed(seed, t, i));
                let opt = obs.options[choice];
                env.apply_action(i, opt);
            }
            if !any_alive {
                break;
            }
            env.step_end();
            for i in 0..n_agents {
                if env.agents[i].alive {
                    env.fill_observation(i, &mut obs);
                    minds[i].observe_outcome(&obs);
                }
            }
        }

        for i in 0..n_agents {
            surv_sum += env.agents[i].survival_ticks as f64;
            energy_sum += env.agents[i].total_energy_gained as f64;
            toxic_sum += env.agents[i].total_toxic_hits as f64;
            detox_sum += env.agents[i].total_detoxes as f64;
            let w = minds[i].salience_weights();
            for k in 0..ENTITY_FEAT_DIM {
                sal_sum[k] += w[k] as f64;
            }
            total_agents += 1;
        }
    }

    let denom = total_agents.max(1) as f64;
    for k in 0..ENTITY_FEAT_DIM {
        sal_sum[k] /= denom;
    }
    (
        surv_sum / denom,
        energy_sum / denom,
        toxic_sum / denom,
        detox_sum / denom,
        sal_sum,
    )
}

fn run_migration_test(n_seeds: usize) -> MigrationSummary {
    let n_per_group = 16usize;
    let mut late_a_h = 0u64;
    let mut late_a_tot = 0u64;
    let mut pre_surp_sum = 0.0f64;
    let mut post_peak_surp_sum = 0.0f64;
    let mut early_b_h = 0u64;
    let mut early_b_tot = 0u64;
    let mut early_b_adult_net = 0.0f64;
    let mut late_b_adult_net = 0.0f64;
    let mut early_b_newborn_net = 0.0f64;
    let mut late_b_newborn_net = 0.0f64;
    let mut samples = 0usize;

    for s in 0..n_seeds {
        let seed = 0x2b22_0000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(10_007));
        // Phase A (ticks 0..400): raise adult cohort in Regime A.
        let mut env_a = AlienChemistryEnv::new(n_per_group, AlienRegime::RegimeA, seed);
        env_a.keep_alive_floor = true;
        let mut adults: Vec<MacroHumanMind> = (0..n_per_group).map(|_| MacroHumanMind::new()).collect();
        let mut obs = UniversalObservation::default();
        let mut pre_h = vec![0u64; n_per_group];
        let mut pre_d = vec![0u64; n_per_group];

        for t in 0..400u64 {
            if t == 250 {
                for i in 0..n_per_group {
                    let tel = adults[i].telemetry();
                    pre_h[i] = tel.habit_fires;
                    pre_d[i] = tel.deliberate_fires;
                }
            }
            for i in 0..n_per_group {
                env_a.fill_observation(i, &mut obs);
                let c = adults[i].decide(&obs, agent_seed(seed, t, i));
                let opt = obs.options[c];
                env_a.apply_action(i, opt);
            }
            env_a.step_end();
            for i in 0..n_per_group {
                env_a.fill_observation(i, &mut obs);
                adults[i].observe_outcome(&obs);
            }
        }
        for i in 0..n_per_group {
            let tel = adults[i].telemetry();
            let dh = tel.habit_fires.saturating_sub(pre_h[i]);
            let dd = tel.deliberate_fires.saturating_sub(pre_d[i]);
            late_a_h += dh;
            late_a_tot += dh + dd;
            pre_surp_sum += tel.surprise_ema as f64;
        }

        // Phase B (ticks 400..850): migrate adults (age_ratio ~ 0.65) + fresh newborns (age_ratio 0.0) into inverted Regime B!
        let mut env_b = AlienChemistryEnv::new(n_per_group * 2, AlienRegime::RegimeB, seed ^ 0x5555);
        env_b.keep_alive_floor = true;
        for i in 0..n_per_group {
            env_b.agents[i].age_ticks = 780; // migrated adult (age_ratio = 0.65)
        }
        let mut newborns: Vec<MacroHumanMind> = (0..n_per_group).map(|_| MacroHumanMind::new()).collect();

        let mut b_start_h = vec![0u64; n_per_group];
        let mut b_start_d = vec![0u64; n_per_group];
        for i in 0..n_per_group {
            let tel = adults[i].telemetry();
            b_start_h[i] = tel.habit_fires;
            b_start_d[i] = tel.deliberate_fires;
        }
        let mut peak_surp = vec![0.0f64; n_per_group];
        let mut early_a_n = 0i64;
        let mut early_a_t = 0i64;
        let mut late_a_n = 0i64;
        let mut late_a_t = 0i64;
        let mut early_nb_n = 0i64;
        let mut early_nb_t = 0i64;
        let mut late_nb_n = 0i64;
        let mut late_nb_t = 0i64;

        for t in 0..450u64 {
            let prev_hits: Vec<(u32, u32)> = env_b
                .agents
                .iter()
                .map(|a| (a.total_nourish_hits, a.total_toxic_hits))
                .collect();

            for i in 0..n_per_group {
                env_b.fill_observation(i, &mut obs);
                let c = adults[i].decide(&obs, agent_seed(seed ^ 0x9999, t, i));
                let opt = obs.options[c];
                env_b.apply_action(i, opt);
            }
            for i in 0..n_per_group {
                let idx = n_per_group + i;
                env_b.fill_observation(idx, &mut obs);
                let c = newborns[i].decide(&obs, agent_seed(seed ^ 0x9999, t, i));
                let opt = obs.options[c];
                env_b.apply_action(idx, opt);
            }
            env_b.step_end();
            for i in 0..n_per_group {
                env_b.fill_observation(i, &mut obs);
                adults[i].observe_outcome(&obs);
                if t < 40 {
                    peak_surp[i] = peak_surp[i].max(adults[i].telemetry().surprise_ema as f64);
                }
            }
            for i in 0..n_per_group {
                let idx = n_per_group + i;
                env_b.fill_observation(idx, &mut obs);
                newborns[i].observe_outcome(&obs);
            }

            if t == 60 {
                for i in 0..n_per_group {
                    let tel = adults[i].telemetry();
                    let dh = tel.habit_fires.saturating_sub(b_start_h[i]);
                    let dd = tel.deliberate_fires.saturating_sub(b_start_d[i]);
                    early_b_h += dh;
                    early_b_tot += dh + dd;
                }
            }

            for i in 0..n_per_group {
                let dn = (env_b.agents[i].total_nourish_hits - prev_hits[i].0) as i64;
                let dt = (env_b.agents[i].total_toxic_hits - prev_hits[i].1) as i64;
                if t < 150 {
                    early_a_n += dn;
                    early_a_t += dt;
                } else if t >= 300 {
                    late_a_n += dn;
                    late_a_t += dt;
                }
                let nb_i = n_per_group + i;
                let ndn = (env_b.agents[nb_i].total_nourish_hits - prev_hits[nb_i].0) as i64;
                let ndt = (env_b.agents[nb_i].total_toxic_hits - prev_hits[nb_i].1) as i64;
                if t < 150 {
                    early_nb_n += ndn;
                    early_nb_t += ndt;
                } else if t >= 300 {
                    late_nb_n += ndn;
                    late_nb_t += ndt;
                }
            }
        }

        for i in 0..n_per_group {
            post_peak_surp_sum += peak_surp[i];
            samples += 1;
        }
        early_b_adult_net += (early_a_n - early_a_t) as f64;
        late_b_adult_net += (late_a_n - late_a_t) as f64;
        early_b_newborn_net += (early_nb_n - early_nb_t) as f64;
        late_b_newborn_net += (late_nb_n - late_nb_t) as f64;
    }

    let denom = samples.max(1) as f64;
    MigrationSummary {
        late_a_habit_rate: if late_a_tot > 0 {
            late_a_h as f64 / late_a_tot as f64
        } else {
            0.0
        },
        pre_mig_surprise: pre_surp_sum / denom,
        post_mig_peak_surprise: post_peak_surp_sum / denom,
        early_b_adult_habit_rate: if early_b_tot > 0 {
            early_b_h as f64 / early_b_tot as f64
        } else {
            0.0
        },
        early_b_adult_net_hits: early_b_adult_net / denom,
        late_b_adult_net_hits: late_b_adult_net / denom,
        early_b_newborn_net_hits: early_b_newborn_net / denom,
        late_b_newborn_net_hits: late_b_newborn_net / denom,
    }
}

fn run_wilderness_v2_bench() -> WildernessV2Summary {
    let n_agents = 20usize;
    let total_ticks = 1440u64; // 3 full seasonal years (same as Layer 1)

    let run_kind = |is_macro: bool| -> (f64, u64, f64, f64, f64, f64) {
        let mut surv_sum = 0.0f64;
        let mut total_agents = 0usize;
        let mut eats = 0u64;
        let mut elapsed_secs = 0.0f64;
        let mut agent_ticks = 0u64;
        let mut concepts_sum = 0.0f64;
        let mut habits_sum = 0.0f64;
        let mut h_fires = 0u64;
        let mut d_fires = 0u64;

        for (wi, &preset) in WorldPreset::ALL.iter().enumerate() {
            let seed = 0x2c33_0000_0000_0000u64.wrapping_add((wi as u64).wrapping_mul(1009));
            let mut world = World::new(48, 48, preset, seed);
            let cx = world.width / 2;
            let cy = world.height / 2;
            for _ in 0..n_agents {
                let dna = Dna::sample_baseline(&mut world.rng);
                let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
                    .clamp(0, world.width as i32 - 1) as usize;
                let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
                    .clamp(0, world.height as i32 - 1) as usize;
                world.spawn_body(x, y, dna, true);
            }
            let mut minds: Vec<Box<dyn UniversalMind>> = (0..n_agents)
                .map(|_| {
                    if is_macro {
                        Box::new(MacroHumanMind::new()) as Box<dyn UniversalMind>
                    } else {
                        Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>
                    }
                })
                .collect();
            let mut obs: Vec<UniversalObservation> = (0..n_agents)
                .map(|_| UniversalObservation {
                    entities: Vec::with_capacity(20),
                    options: Vec::with_capacity(48),
                    ..Default::default()
                })
                .collect();
            let mut surv = vec![0u32; n_agents];

            let t0 = Instant::now();
            for t in 0..total_ticks {
                world.begin_tick();
                let mut living = 0usize;
                for i in 0..n_agents {
                    if !world.bodies[i].alive {
                        continue;
                    }
                    living += 1;
                    surv[i] += 1;
                    WildernessAdapter::fill_observation(&world, i, &mut obs[i]);
                    let choice = minds[i].decide(&obs[i], agent_seed(seed, t, i));
                    let (wact, verb) = WildernessAdapter::to_world_action(&obs[i], choice);
                    world.bodies[i].last_visible_schema = verb;
                    world.apply_agent_action(i, wact);
                }
                if living == 0 {
                    break;
                }
                agent_ticks += living as u64;
                world.finish_tick();
                for i in 0..n_agents {
                    if world.bodies[i].alive {
                        WildernessAdapter::fill_outcome_observation(&world, i, &mut obs[i]);
                        minds[i].observe_outcome(&obs[i]);
                    }
                }
            }
            elapsed_secs += t0.elapsed().as_secs_f64();

            for i in 0..n_agents {
                surv_sum += surv[i] as f64;
                eats += world.bodies[i].eat_count as u64;
                let tel = minds[i].telemetry();
                concepts_sum += tel.concepts_active as f64;
                habits_sum += tel.habits_active as f64;
                h_fires += tel.habit_fires;
                d_fires += tel.deliberate_fires;
                total_agents += 1;
            }
        }
        let denom = total_agents.max(1) as f64;
        let us = if agent_ticks > 0 {
            (elapsed_secs * 1e6) / agent_ticks as f64
        } else {
            0.0
        };
        let hf = if h_fires + d_fires > 0 {
            h_fires as f64 / (h_fires + d_fires) as f64
        } else {
            0.0
        };
        (
            surv_sum / denom,
            eats,
            us,
            concepts_sum / denom,
            habits_sum / denom,
            hf,
        )
    };

    let (sm, em, us, mc, mh, hf) = run_kind(true);
    let (sr, er, _, _, _, _) = run_kind(false);
    WildernessV2Summary {
        mean_surv_macro: sm,
        mean_surv_rand: sr,
        total_eats_macro: em,
        total_eats_rand: er,
        us_per_agent_tick: us,
        mean_concepts: mc,
        mean_habits: mh,
        habit_fire_frac: hf,
    }
}

fn run_arena_suite(n_seeds: usize) -> Vec<ArenaCondSummary> {
    let conditions: [(&'static str, Option<MacroMindConfig>); 4] = [
        ("full", Some(MacroMindConfig::default())),
        (
            "no_face_models",
            Some(MacroMindConfig {
                enable_face_models: false,
                ..MacroMindConfig::default()
            }),
        ),
        (
            "no_habits",
            Some(MacroMindConfig {
                enable_habits: false,
                ..MacroMindConfig::default()
            }),
        ),
        ("random", None),
    ];

    let n_agents = 16usize;
    let ticks = 1000u64;
    let mut out = Vec::new();

    for (name, cfg_opt) in conditions {
        let mut surv_sum = 0.0f64;
        let mut total_agents = 0usize;
        let mut coop = 0u64;
        let mut solo = 0u64;
        let mut gives = 0u64;
        let mut recip = 0u64;
        let mut strikes = 0u64;
        let mut agg_ct = [[0u64; 2]; 4];

        for s in 0..n_seeds {
            let seed = 0x2d44_0000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(12_347));
            let mut env = MacroArenaEnv::new(n_agents, seed);
            let mut minds: Vec<Box<dyn UniversalMind>> = (0..n_agents)
                .map(|_| match cfg_opt {
                    Some(cfg) => Box::new(MacroHumanMind::new_with_config(cfg)) as Box<dyn UniversalMind>,
                    None => Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>,
                })
                .collect();
            let mut obs: Vec<UniversalObservation> = (0..n_agents)
                .map(|_| UniversalObservation {
                    entities: Vec::with_capacity(10),
                    options: Vec::with_capacity(28),
                    ..Default::default()
                })
                .collect();

            for t in 0..ticks {
                env.begin_tick();
                let mut living = 0usize;
                for i in 0..n_agents {
                    if !env.agents[i].alive {
                        continue;
                    }
                    living += 1;
                    env.fill_observation(i, &mut obs[i]);
                    let choice = minds[i].decide(&obs[i], agent_seed(seed, t, i));
                    env.apply_action(i, &obs[i], choice);
                }
                if living == 0 {
                    break;
                }
                env.finish_tick();
                for i in 0..n_agents {
                    if env.agents[i].alive {
                        env.fill_observation(i, &mut obs[i]);
                        minds[i].observe_outcome(&obs[i]);
                    }
                }
            }

            for ag in &env.agents {
                surv_sum += ag.survival_ticks as f64;
                total_agents += 1;
            }
            coop += env.stats.coop_extractions;
            solo += env.stats.solo_extractions;
            gives += env.stats.total_gives;
            recip += env.stats.reciprocal_pairs;
            strikes += env.stats.total_strikes;
            for c in 0..4 {
                agg_ct[c][0] += env.stats.ctx_token_counts[c][0];
                agg_ct[c][1] += env.stats.ctx_token_counts[c][1];
            }
        }

        out.push(ArenaCondSummary {
            name,
            mean_surv: surv_sum / total_agents.max(1) as f64,
            coop_extractions: coop,
            solo_extractions: solo,
            total_gives: gives,
            reciprocal_pairs: recip,
            total_strikes: strikes,
            speaker_mi_bits: compute_mutual_info_bits(&agg_ct),
        });
    }
    out
}

fn run_arena_multigen_suite(n_seeds: usize) -> Vec<ArenaMultiGenSummary> {
    let conditions: [(&'static str, Option<MacroMindConfig>); 4] = [
        ("full", Some(MacroMindConfig::default())),
        (
            "no_social_obs",
            Some(MacroMindConfig {
                enable_social_obs: false,
                ..MacroMindConfig::default()
            }),
        ),
        (
            "no_habits",
            Some(MacroMindConfig {
                enable_habits: false,
                ..MacroMindConfig::default()
            }),
        ),
        ("random", None),
    ];

    let n_founders = 16usize;
    let ticks = 2400u64;
    let mut out = Vec::new();

    for (name, cfg_opt) in conditions {
        let mut persisted_seeds = 0usize;
        let mut end_pop_sum = 0usize;
        let mut total_births = 0u64;
        let mut max_generation = 0u32;
        let mut coop_total = 0u64;
        let mut coop_gen1_plus = 0u64;
        let mut gen1_surv_sum = 0u64;
        let mut gen1_count = 0u64;
        let mut social_priors = 0u64;
        let mut social_routines = 0u64;
        let mut h_fires = 0u64;
        let mut d_fires = 0u64;

        let make_mind = |cfg_opt: Option<MacroMindConfig>| -> Box<dyn UniversalMind> {
            match cfg_opt {
                Some(cfg) => Box::new(MacroHumanMind::new_with_config(cfg)) as Box<dyn UniversalMind>,
                None => Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>,
            }
        };

        for s in 0..n_seeds {
            let seed = 0x2e55_0000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(15_401));
            let mut env = MacroArenaEnv::new(n_founders, seed);
            env.enable_reproduction = true;
            let mut minds: Vec<Box<dyn UniversalMind>> =
                (0..MAX_ARENA_POP).map(|_| make_mind(cfg_opt)).collect();
            let mut obs: Vec<UniversalObservation> = (0..MAX_ARENA_POP)
                .map(|_| UniversalObservation {
                    entities: Vec::with_capacity(10),
                    options: Vec::with_capacity(28),
                    ..Default::default()
                })
                .collect();
            let mut born_this_tick = vec![false; MAX_ARENA_POP];
            let mut slot_gen = vec![0u32; MAX_ARENA_POP];
            let mut slot_surv = vec![0u32; MAX_ARENA_POP];
            let mut slot_alive_prev = vec![false; MAX_ARENA_POP];
            for i in 0..n_founders {
                slot_alive_prev[i] = true;
            }

            for t in 0..ticks {
                env.begin_tick();
                let mut living = 0usize;
                let cur_len = env.agents.len();
                for i in 0..cur_len {
                    if !env.agents[i].alive {
                        continue;
                    }
                    living += 1;
                    slot_gen[i] = env.agents[i].generation;
                    slot_surv[i] = env.agents[i].survival_ticks;
                    env.fill_observation(i, &mut obs[i]);
                    let choice = minds[i].decide(&obs[i], agent_seed(seed, t, i));
                    env.apply_action(i, &obs[i], choice);
                }
                if living == 0 {
                    break;
                }
                env.finish_tick();

                born_this_tick.fill(false);
                let births = env.births_this_tick.clone();
                for ev in &births {
                    let si = ev.slot_idx;
                    born_this_tick[si] = true;
                    // Harvest old occupant's telemetry before resetting the recycled slot to a blank mind.
                    if slot_alive_prev[si] {
                        let tel = minds[si].telemetry();
                        social_priors += tel.social_priors_seeded;
                        social_routines += tel.social_routines_seeded;
                        h_fires += tel.habit_fires;
                        d_fires += tel.deliberate_fires;
                        if slot_gen[si] >= 1 {
                            gen1_surv_sum += slot_surv[si] as u64;
                            gen1_count += 1;
                        }
                    }
                    minds[si] = make_mind(cfg_opt);
                    slot_alive_prev[si] = true;
                    slot_gen[si] = ev.generation;
                    slot_surv[si] = 0;
                }

                let post_len = env.agents.len();
                for i in 0..post_len {
                    if born_this_tick[i] {
                        continue;
                    }
                    if env.agents[i].alive {
                        slot_gen[i] = env.agents[i].generation;
                        slot_surv[i] = env.agents[i].survival_ticks;
                        env.fill_observation(i, &mut obs[i]);
                        minds[i].observe_outcome(&obs[i]);
                        slot_alive_prev[i] = true;
                    } else if slot_alive_prev[i] {
                        let tel = minds[i].telemetry();
                        social_priors += tel.social_priors_seeded;
                        social_routines += tel.social_routines_seeded;
                        h_fires += tel.habit_fires;
                        d_fires += tel.deliberate_fires;
                        if slot_gen[i] >= 1 {
                            gen1_surv_sum += slot_surv[i] as u64;
                            gen1_count += 1;
                        }
                        slot_alive_prev[i] = false;
                    }
                }
            }

            let end_living = env.agents.iter().filter(|a| a.alive).count();
            if end_living > 0 {
                persisted_seeds += 1;
            }
            end_pop_sum += end_living;
            total_births += env.stats.births;
            max_generation = max_generation.max(env.stats.max_generation);
            coop_total += env.stats.coop_extractions;
            coop_gen1_plus += env.stats.coop_gen1_plus;

            // Harvest remaining active minds at episode end.
            for i in 0..env.agents.len() {
                if slot_alive_prev[i] {
                    let tel = minds[i].telemetry();
                    social_priors += tel.social_priors_seeded;
                    social_routines += tel.social_routines_seeded;
                    h_fires += tel.habit_fires;
                    d_fires += tel.deliberate_fires;
                    if slot_gen[i] >= 1 {
                        gen1_surv_sum += env.agents[i].survival_ticks as u64;
                        gen1_count += 1;
                    }
                }
            }
        }

        out.push(ArenaMultiGenSummary {
            name,
            persisted_seeds,
            mean_end_pop: end_pop_sum as f64 / n_seeds.max(1) as f64,
            total_births,
            max_generation,
            coop_total,
            coop_gen1_plus,
            mean_gen1_surv: if gen1_count > 0 {
                gen1_surv_sum as f64 / gen1_count as f64
            } else {
                0.0
            },
            social_priors_seeded: social_priors,
            social_routines_seeded: social_routines,
            habit_fire_frac: if h_fires + d_fires > 0 {
                h_fires as f64 / (h_fires + d_fires) as f64
            } else {
                0.0
            },
        });
    }
    out
}

fn run_wilderness_multigen_suite() -> Vec<WildernessMultiGenSummary> {
    let conditions: [(&'static str, Option<MacroMindConfig>); 6] = [
        ("full", Some(MacroMindConfig::default())),
        (
            "no_spawn_caus",
            Some(MacroMindConfig {
                enable_spawn_causality: false,
                ..MacroMindConfig::default()
            }),
        ),
        (
            "no_routines",
            Some(MacroMindConfig {
                enable_routines: false,
                ..MacroMindConfig::default()
            }),
        ),
        (
            "no_social_obs",
            Some(MacroMindConfig {
                enable_social_obs: false,
                ..MacroMindConfig::default()
            }),
        ),
        (
            "no_search_mom",
            Some(MacroMindConfig {
                enable_search_momentum: false,
                ..MacroMindConfig::default()
            }),
        ),
        ("random", None),
    ];

    let n_founders = 20usize;
    let total_ticks = 3600u64; // 7.5 seasonal years
    let mut out = Vec::new();

    for (name, cfg_opt) in conditions {
        let mut persisted_worlds = 0usize;
        let mut total_births = 0u64;
        let mut max_generation = 0u32;
        let mut social_priors = 0u64;
        let mut social_routines = 0u64;
        let mut spawns_sum = 0.0f64;
        let mut habits_sum = 0.0f64;
        let mut minds_harvested = 0u64;
        let mut h_fires = 0u64;
        let mut r_fires = 0u64;
        let mut d_fires = 0u64;
        let mut deaths_s = 0u64;
        let mut deaths_h = 0u64;
        let mut deaths_i = 0u64;
        let mut deaths_o = 0u64;
        let mut elapsed_secs = 0.0f64;
        let mut agent_ticks = 0u64;

        let make_mind = |cfg_opt: Option<MacroMindConfig>| -> Box<dyn UniversalMind> {
            match cfg_opt {
                Some(cfg) => Box::new(MacroHumanMind::new_with_config(cfg)) as Box<dyn UniversalMind>,
                None => Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>,
            }
        };

        for (wi, &preset) in WorldPreset::ALL.iter().enumerate() {
            let seed = 0x2f66_0000_0000_0000u64.wrapping_add((wi as u64).wrapping_mul(1031));
            let mut world = World::new(48, 48, preset, seed);
            world.enable_reproduction = true;
            let cx = world.width / 2;
            let cy = world.height / 2;
            let mut minds: Vec<Box<dyn UniversalMind>> =
                (0..MAX_LIVING_BODIES).map(|_| make_mind(cfg_opt)).collect();
            let mut obs: Vec<UniversalObservation> = (0..MAX_LIVING_BODIES)
                .map(|_| UniversalObservation {
                    entities: Vec::with_capacity(20),
                    options: Vec::with_capacity(48),
                    ..Default::default()
                })
                .collect();
            let mut born_this_tick = vec![false; MAX_LIVING_BODIES];
            let mut slot_alive_prev = vec![false; MAX_LIVING_BODIES];

            for _ in 0..n_founders {
                let dna = Dna::sample_baseline(&mut world.rng);
                let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
                    .clamp(0, world.width as i32 - 1) as usize;
                let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
                    .clamp(0, world.height as i32 - 1) as usize;
                let slot = world.spawn_body(x, y, dna, true);
                world.bodies[slot].repro_cooldown =
                    world.rng.next_range_usize(200) as u32;
                slot_alive_prev[slot] = true;
            }

            let t0 = Instant::now();
            for t in 0..total_ticks {
                world.begin_tick();
                let mut living = 0usize;
                let blen = world.bodies.len();
                for i in 0..blen {
                    if !world.bodies[i].alive {
                        continue;
                    }
                    living += 1;
                    WildernessAdapter::fill_observation(&world, i, &mut obs[i]);
                    let choice = minds[i].decide(&obs[i], agent_seed(seed, t, i));
                    let (wact, verb) = WildernessAdapter::to_world_action(&obs[i], choice);
                    world.bodies[i].last_visible_schema = verb;
                    world.apply_agent_action(i, wact);
                }
                if living == 0 {
                    break;
                }
                agent_ticks += living as u64;
                world.finish_tick();

                born_this_tick.fill(false);
                let births = world.births_this_tick.clone();
                for ev in &births {
                    let si = ev.slot_idx;
                    if si >= MAX_LIVING_BODIES {
                        continue;
                    }
                    born_this_tick[si] = true;
                    if slot_alive_prev[si] {
                        let tel = minds[si].telemetry();
                        social_priors += tel.social_priors_seeded;
                        social_routines += tel.social_routines_seeded;
                        spawns_sum += tel.spawn_links_active as f64;
                        habits_sum += tel.habits_active as f64;
                        h_fires += tel.habit_fires;
                        r_fires += tel.routine_fires;
                        d_fires += tel.deliberate_fires;
                        minds_harvested += 1;
                    }
                    minds[si] = make_mind(cfg_opt);
                    slot_alive_prev[si] = true;
                }

                let post_len = world.bodies.len().min(MAX_LIVING_BODIES);
                for i in 0..post_len {
                    if born_this_tick[i] {
                        continue;
                    }
                    if world.bodies[i].alive {
                        WildernessAdapter::fill_outcome_observation(&world, i, &mut obs[i]);
                        minds[i].observe_outcome(&obs[i]);
                        slot_alive_prev[i] = true;
                    } else if slot_alive_prev[i] {
                        match world.bodies[i].death_cause {
                            DeathCause::Starvation => deaths_s += 1,
                            DeathCause::Hypothermia => deaths_h += 1,
                            DeathCause::Injury => deaths_i += 1,
                            DeathCause::OldAge => deaths_o += 1,
                            DeathCause::Alive => {}
                        }
                        let tel = minds[i].telemetry();
                        social_priors += tel.social_priors_seeded;
                        social_routines += tel.social_routines_seeded;
                        spawns_sum += tel.spawn_links_active as f64;
                        habits_sum += tel.habits_active as f64;
                        h_fires += tel.habit_fires;
                        r_fires += tel.routine_fires;
                        d_fires += tel.deliberate_fires;
                        minds_harvested += 1;
                        slot_alive_prev[i] = false;
                    }
                }
            }
            elapsed_secs += t0.elapsed().as_secs_f64();

            let end_living = world.bodies.iter().filter(|b| b.alive).count();
            if end_living > 0 {
                persisted_worlds += 1;
            }
            total_births += world.total_births;
            for b in &world.bodies {
                max_generation = max_generation.max(b.generation);
            }
            for i in 0..world.bodies.len().min(MAX_LIVING_BODIES) {
                if slot_alive_prev[i] {
                    let tel = minds[i].telemetry();
                    social_priors += tel.social_priors_seeded;
                    social_routines += tel.social_routines_seeded;
                    spawns_sum += tel.spawn_links_active as f64;
                    habits_sum += tel.habits_active as f64;
                    h_fires += tel.habit_fires;
                    r_fires += tel.routine_fires;
                    d_fires += tel.deliberate_fires;
                    minds_harvested += 1;
                }
            }
        }

        out.push(WildernessMultiGenSummary {
            name,
            persisted_worlds,
            total_births,
            max_generation,
            social_priors_seeded: social_priors,
            social_routines_seeded: social_routines,
            mean_spawn_links: spawns_sum / minds_harvested.max(1) as f64,
            mean_habits: habits_sum / minds_harvested.max(1) as f64,
            habit_fire_frac: if h_fires + d_fires > 0 {
                h_fires as f64 / (h_fires + d_fires) as f64
            } else {
                0.0
            },
            routine_fires: r_fires,
            deaths_s,
            deaths_h,
            deaths_i,
            deaths_o,
            us_per_agent_tick: if agent_ticks > 0 {
                (elapsed_secs * 1e6) / agent_ticks as f64
            } else {
                0.0
            },
        });
    }
    out
}

fn run_crisis_suite(n_seeds: usize) -> Vec<CrisisCondSummary> {
    let conditions: [(&'static str, Option<MacroMindConfig>, bool, bool); 6] = [
        ("full", Some(MacroMindConfig::default()), true, true),
        (
            "no_cue_stream",
            Some(MacroMindConfig {
                enable_cue_stream: false,
                ..MacroMindConfig::default()
            }),
            true,
            true,
        ),
        ("no_signals", Some(MacroMindConfig::default()), false, true),
        ("no_marks", Some(MacroMindConfig::default()), true, false),
        (
            "no_habits",
            Some(MacroMindConfig {
                enable_habits: false,
                ..MacroMindConfig::default()
            }),
            true,
            true,
        ),
        ("random", None, true, true),
    ];

    let n_founders = 16usize;
    let ticks = 1200u64;
    let mut out = Vec::new();

    for (name, cfg_opt, enable_signals, enable_marks) in conditions {
        let mut surv_sum = 0.0f64;
        let mut total_agents = 0usize;
        let mut births = 0u64;
        let mut windfalls = 0u64;
        let mut hazard_hits = 0u64;
        let mut marks = 0u64;
        let mut h_fires = 0u64;
        let mut r_fires = 0u64;
        let mut d_fires = 0u64;
        let mut gated_cues = 0u64;
        let mut agg_ct = [[0u64; 2]; 4];

        let make_mind = |cfg_opt: Option<MacroMindConfig>| -> Box<dyn UniversalMind> {
            match cfg_opt {
                Some(cfg) => Box::new(MacroHumanMind::new_with_config(cfg)) as Box<dyn UniversalMind>,
                None => Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>,
            }
        };

        for s in 0..n_seeds {
            let seed = 0x3a77_0000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(17_389));
            let mut env = CrisisFrontierEnv::new(n_founders, seed);
            env.enable_signals = enable_signals;
            env.enable_marks = enable_marks;
            env.enable_reproduction = true;

            let mut minds: Vec<Box<dyn UniversalMind>> =
                (0..MAX_CRISIS_POP).map(|_| make_mind(cfg_opt)).collect();
            let mut obs: Vec<UniversalObservation> = (0..MAX_CRISIS_POP)
                .map(|_| UniversalObservation {
                    entities: Vec::with_capacity(10),
                    options: Vec::with_capacity(24),
                    ..Default::default()
                })
                .collect();
            let mut born = vec![false; MAX_CRISIS_POP];
            let mut slot_alive_prev = vec![false; MAX_CRISIS_POP];
            let mut slot_surv = vec![0u32; MAX_CRISIS_POP];
            for i in 0..n_founders {
                slot_alive_prev[i] = true;
            }

            for t in 0..ticks {
                env.begin_tick();
                let mut living = 0usize;
                for i in 0..env.agents.len() {
                    if !env.agents[i].alive {
                        continue;
                    }
                    living += 1;
                    slot_surv[i] = env.agents[i].survival_ticks;
                    env.fill_observation(i, &mut obs[i]);
                    let c = minds[i].decide(&obs[i], agent_seed(seed, t, i));
                    env.apply_action(i, &obs[i], c);
                }
                if living == 0 {
                    break;
                }
                env.finish_tick();

                born.fill(false);
                let bt = env.births_this_tick.clone();
                for ev in &bt {
                    let si = ev.slot_idx;
                    born[si] = true;
                    if slot_alive_prev[si] {
                        let tel = minds[si].telemetry();
                        h_fires += tel.habit_fires;
                        r_fires += tel.routine_fires;
                        d_fires += tel.deliberate_fires;
                        gated_cues += tel.active_gated_cues as u64;
                        surv_sum += slot_surv[si] as f64;
                        total_agents += 1;
                    }
                    minds[si] = make_mind(cfg_opt);
                    slot_alive_prev[si] = true;
                    slot_surv[si] = 0;
                }

                for i in 0..env.agents.len() {
                    if born[i] {
                        continue;
                    }
                    if env.agents[i].alive {
                        slot_surv[i] = env.agents[i].survival_ticks;
                        env.fill_observation(i, &mut obs[i]);
                        minds[i].observe_outcome(&obs[i]);
                        slot_alive_prev[i] = true;
                    } else if slot_alive_prev[i] {
                        let tel = minds[i].telemetry();
                        h_fires += tel.habit_fires;
                        r_fires += tel.routine_fires;
                        d_fires += tel.deliberate_fires;
                        gated_cues += tel.active_gated_cues as u64;
                        surv_sum += slot_surv[i] as f64;
                        total_agents += 1;
                        slot_alive_prev[i] = false;
                    }
                }
            }

            for i in 0..env.agents.len() {
                if slot_alive_prev[i] {
                    let tel = minds[i].telemetry();
                    h_fires += tel.habit_fires;
                    r_fires += tel.routine_fires;
                    d_fires += tel.deliberate_fires;
                    gated_cues += tel.active_gated_cues as u64;
                    surv_sum += env.agents[i].survival_ticks as f64;
                    total_agents += 1;
                }
            }
            births += env.stats.births;
            windfalls += env.stats.windfalls_harvested;
            hazard_hits += env.stats.hazard_hits;
            marks += env.stats.marks_placed;
            for c in 0..4 {
                agg_ct[c][0] += env.stats.ctx_token_counts[c][0];
                agg_ct[c][1] += env.stats.ctx_token_counts[c][1];
            }
        }

        out.push(CrisisCondSummary {
            name,
            mean_surv: surv_sum / total_agents.max(1) as f64,
            births,
            windfalls,
            hazard_hits,
            marks_placed: marks,
            signal_mi_bits: compute_mutual_info_bits(&agg_ct),
            habit_fire_frac: if h_fires + d_fires > 0 {
                h_fires as f64 / (h_fires + d_fires) as f64
            } else {
                0.0
            },
            routine_fires: r_fires,
            active_gated_cues: gated_cues,
        });
    }
    out
}

pub fn run_coop_frontier_suite(n_seeds: usize) -> Vec<CoopCommCondSummary> {
    let conditions: [(&'static str, Option<MacroMindConfig>, bool); 5] = [
        ("full", Some(MacroMindConfig::default()), true),
        ("no_signals", Some(MacroMindConfig::default()), false),
        (
            "no_cue_stream",
            Some(MacroMindConfig {
                enable_cue_stream: false,
                ..MacroMindConfig::default()
            }),
            true,
        ),
        (
            "no_habits",
            Some(MacroMindConfig {
                enable_habits: false,
                ..MacroMindConfig::default()
            }),
            true,
        ),
        ("random", None, true),
    ];

    let n_founders = 16usize;
    let ticks = 1200u64;
    let mut out = Vec::new();

    for (name, cfg_opt, enable_signals) in conditions {
        let mut surv_sum = 0.0f64;
        let mut total_agents = 0usize;
        let mut births = 0u64;
        let mut coop_ex = 0u64;
        let mut solo_att = 0u64;
        let mut hazard_hits = 0u64;
        let mut signals_tot = 0u64;
        let mut h_fires = 0u64;
        let mut r_fires = 0u64;
        let mut d_fires = 0u64;
        let mut gated_cues = 0u64;
        let mut agg_ct = [[0u64; 2]; 4];

        let make_mind = |cfg_opt: Option<MacroMindConfig>| -> Box<dyn UniversalMind> {
            match cfg_opt {
                Some(cfg) => Box::new(MacroHumanMind::new_with_config(cfg)) as Box<dyn UniversalMind>,
                None => Box::new(UniversalRandomMind::new()) as Box<dyn UniversalMind>,
            }
        };

        for s in 0..n_seeds {
            let seed = 0x4b99_0000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(1777));
            let mut env = CoopFrontierEnv::new(n_founders, seed);
            env.enable_signals = enable_signals;
            env.enable_reproduction = true;
            let mut minds: Vec<Box<dyn UniversalMind>> =
                (0..MAX_COOP_POP).map(|_| make_mind(cfg_opt)).collect();
            let mut obs: Vec<UniversalObservation> = (0..MAX_COOP_POP)
                .map(|_| UniversalObservation {
                    entities: Vec::with_capacity(10),
                    options: Vec::with_capacity(24),
                    ..Default::default()
                })
                .collect();
            let mut born = [false; MAX_COOP_POP];
            let mut slot_alive_prev = [false; MAX_COOP_POP];
            let mut slot_surv = [0u32; MAX_COOP_POP];
            for i in 0..n_founders {
                slot_alive_prev[i] = true;
            }

            for t in 0..ticks {
                env.begin_tick();
                let mut living = 0usize;
                for i in 0..env.agents.len() {
                    if !env.agents[i].alive {
                        continue;
                    }
                    living += 1;
                    slot_surv[i] = env.agents[i].survival_ticks;
                    env.fill_observation(i, &mut obs[i]);
                    let c = minds[i].decide(&obs[i], agent_seed(seed, t, i));
                    env.apply_action(i, &obs[i], c);
                }
                if living == 0 {
                    break;
                }
                env.finish_tick();

                born.fill(false);
                let bt = env.births_this_tick.clone();
                for ev in &bt {
                    let si = ev.slot_idx;
                    born[si] = true;
                    if slot_alive_prev[si] {
                        let tel = minds[si].telemetry();
                        h_fires += tel.habit_fires;
                        r_fires += tel.routine_fires;
                        d_fires += tel.deliberate_fires;
                        gated_cues += tel.active_gated_cues as u64;
                        surv_sum += slot_surv[si] as f64;
                        total_agents += 1;
                    }
                    minds[si] = make_mind(cfg_opt);
                    slot_alive_prev[si] = true;
                    slot_surv[si] = 0;
                }

                for i in 0..env.agents.len() {
                    if born[i] {
                        continue;
                    }
                    if env.agents[i].alive {
                        slot_surv[i] = env.agents[i].survival_ticks;
                        env.fill_observation(i, &mut obs[i]);
                        minds[i].observe_outcome(&obs[i]);
                        slot_alive_prev[i] = true;
                    } else if slot_alive_prev[i] {
                        let tel = minds[i].telemetry();
                        h_fires += tel.habit_fires;
                        r_fires += tel.routine_fires;
                        d_fires += tel.deliberate_fires;
                        gated_cues += tel.active_gated_cues as u64;
                        surv_sum += slot_surv[i] as f64;
                        total_agents += 1;
                        slot_alive_prev[i] = false;
                    }
                }
            }

            for i in 0..env.agents.len() {
                if slot_alive_prev[i] {
                    let tel = minds[i].telemetry();
                    h_fires += tel.habit_fires;
                    r_fires += tel.routine_fires;
                    d_fires += tel.deliberate_fires;
                    gated_cues += tel.active_gated_cues as u64;
                    surv_sum += env.agents[i].survival_ticks as f64;
                    total_agents += 1;
                }
            }
            births += env.stats.births;
            coop_ex += env.stats.coop_extractions;
            solo_att += env.stats.solo_quarry_attempts;
            hazard_hits += env.stats.hazard_hits;
            signals_tot += env.stats.signals_a + env.stats.signals_b;
            for c in 0..4 {
                agg_ct[c][0] += env.stats.ctx_token_counts[c][0];
                agg_ct[c][1] += env.stats.ctx_token_counts[c][1];
            }
        }

        out.push(CoopCommCondSummary {
            name,
            mean_surv: surv_sum / total_agents.max(1) as f64,
            births,
            coop_extractions: coop_ex,
            solo_attempts: solo_att,
            hazard_hits,
            signals_total: signals_tot,
            signal_mi_bits: compute_mutual_info_bits(&agg_ct),
            habit_fire_frac: if h_fires + d_fires > 0 {
                h_fires as f64 / (h_fires + d_fires) as f64
            } else {
                0.0
            },
            routine_fires: r_fires,
            active_gated_cues: gated_cues,
        });
    }
    out
}

pub fn run_v2_suite(n_seeds: usize) -> V2SuiteReport {
    let seeds = n_seeds.max(1);
    let (sm, em, tm, dm, sal) = run_alien_condition(seeds, 0);
    let (sn, _, _, _, _) = run_alien_condition(seeds, 1);
    let (sr, er, tr, _, _) = run_alien_condition(seeds, 2);
    let dist_mean = (0..ENTITY_FEAT_DIM)
        .filter(|&k| k != 4 && k != 9 && k != 11 && k != 14)
        .map(|k| sal[k])
        .sum::<f64>()
        / 12.0;

    let alien = AlienBenchSummary {
        mean_surv_macro: sm,
        mean_surv_no_sal: sn,
        mean_surv_rand: sr,
        mean_energy_macro: em,
        mean_energy_rand: er,
        mean_toxic_macro: tm,
        mean_toxic_rand: tr,
        mean_detox_macro: dm,
        salience_f4: sal[4],
        salience_f9: sal[9],
        salience_f11: sal[11],
        salience_f14: sal[14],
        salience_distractor_mean: dist_mean,
    };

    let migration = run_migration_test(seeds);
    let wilderness = run_wilderness_v2_bench();
    let arena = run_arena_suite(seeds);
    let arena_multigen = run_arena_multigen_suite(seeds);
    let wilderness_multigen = run_wilderness_multigen_suite();
    let crisis = run_crisis_suite(seeds);
    let coop_frontier = run_coop_frontier_suite(seeds);

    V2SuiteReport {
        seeds,
        alien,
        migration,
        wilderness,
        arena,
        arena_multigen,
        wilderness_multigen,
        crisis,
        coop_frontier,
    }
}

pub fn run_v2_comm_only(n_seeds: usize) -> Vec<CoopCommCondSummary> {
    run_coop_frontier_suite(n_seeds.max(1))
}

pub fn run_v2_multigen_only(
    n_seeds: usize,
) -> (Vec<ArenaMultiGenSummary>, Vec<WildernessMultiGenSummary>) {
    let seeds = n_seeds.max(1);
    (
        run_arena_multigen_suite(seeds),
        run_wilderness_multigen_suite(),
    )
}

pub fn print_v2_multigen_summary(
    arena_mg: &[ArenaMultiGenSummary],
    wild_mg: &[WildernessMultiGenSummary],
    seeds: usize,
) {
    println!(
        "\n--- PHASE 2.2: WORLD 3 MULTI-GEN CULTURE & HABIT TRANSMISSION ({} seed(s), 2400t) ---",
        seeds
    );
    for c in arena_mg {
        println!(
            "  {:<15}: persisted={}/{} end_pop={:.1} | births={} max_gen={} | coop={} (gen1+={}) | gen1_surv={:.1}t | priors={} s_rout={} | habit_rate={:.1}%",
            c.name,
            c.persisted_seeds,
            seeds,
            c.mean_end_pop,
            c.total_births,
            c.max_generation,
            c.coop_total,
            c.coop_gen1_plus,
            c.mean_gen1_surv,
            c.social_priors_seeded,
            c.social_routines_seeded,
            c.habit_fire_frac * 100.0
        );
    }

    println!("\n--- PHASE 2.2: WORLD 1 MULTI-GEN WILDERNESS (10 presets, 3600t) ---");
    for c in wild_mg {
        println!(
            "  {:<15}: persisted={}/10 | births={} max_gen={} | deaths={}/{}/{}/{} | priors={} s_rout={} spawns={:.1} | habits={:.1} habit_rate={:.1}% rout={} | speed={:.2} us/at",
            c.name,
            c.persisted_worlds,
            c.total_births,
            c.max_generation,
            c.deaths_s,
            c.deaths_h,
            c.deaths_i,
            c.deaths_o,
            c.social_priors_seeded,
            c.social_routines_seeded,
            c.mean_spawn_links,
            c.mean_habits,
            c.habit_fire_frac * 100.0,
            c.routine_fires,
            c.us_per_agent_tick
        );
    }

    let am_full = arena_mg.iter().find(|c| c.name == "full");
    let am_ns = arena_mg.iter().find(|c| c.name == "no_social_obs");
    let am_rand = arena_mg.iter().find(|c| c.name == "random");
    let g6 = match (am_full, am_ns, am_rand) {
        (Some(f), Some(ns), Some(ra)) => {
            f.total_births > 0
                && f.max_generation >= 2
                && f.social_priors_seeded > 0
                && ns.social_priors_seeded == 0
                && f.coop_gen1_plus > 0
                && f.total_births >= ra.total_births.saturating_mul(2)
        }
        _ => false,
    };

    let wm_full = wild_mg.iter().find(|c| c.name == "full");
    let wm_ns = wild_mg.iter().find(|c| c.name == "no_social_obs");
    let wm_rand = wild_mg.iter().find(|c| c.name == "random");
    let g7 = match (wm_full, wm_ns, wm_rand) {
        (Some(f), Some(ns), Some(ra)) => {
            f.persisted_worlds >= 2
                && f.total_births > 0
                && f.max_generation >= 2
                && f.total_births > ra.total_births
                && ns.social_priors_seeded == 0
                && f.us_per_agent_tick < 15.0
        }
        _ => false,
    };

    println!(
        "6. Macro Arena Multi-Gen Culture & Turnover: {}",
        if g6 { "PASS" } else { "NULL" }
    );
    println!(
        "7. Wilderness Multi-Gen Zero-Domain (< 15.0 us/at): {}",
        if g7 { "PASS" } else { "FAIL" }
    );
}

pub fn print_v2_summary(r: &V2SuiteReport) {
    println!("=== PHASE 2: MACRO-HUMAN V2 MULTI-WORLD SUITE ({} seed(s)) ===", r.seeds);

    // 1. Alien Chemistry
    let a = &r.alien;
    let alien_ratio = a.mean_surv_macro / a.mean_surv_rand.max(1.0);
    let g2_sal = a.salience_f4 > a.salience_distractor_mean
        && a.salience_f11 > a.salience_distractor_mean;
    let g2 = alien_ratio >= 2.0 && g2_sal;
    println!("\n--- WORLD 2: ALIEN CHEMISTRY (16 unnamed dims, 12 distractors) ---");
    println!(
        "  MacroHumanMind : surv={:.1}t | energy={:.2} | toxic={:.1} | detox={:.1}",
        a.mean_surv_macro, a.mean_energy_macro, a.mean_toxic_macro, a.mean_detox_macro
    );
    println!("  no_salience    : surv={:.1}t", a.mean_surv_no_sal);
    println!(
        "  Random         : surv={:.1}t | energy={:.2} | toxic={:.1}  (Macro/Random = {:.2}x)",
        a.mean_surv_rand, a.mean_energy_rand, a.mean_toxic_rand, alien_ratio
    );
    println!(
        "  Learned salience: f[4]={:.2}, f[11]={:.2}, f[9]={:.2}, f[14]={:.2} vs 12-distractor mean={:.2}",
        a.salience_f4, a.salience_f11, a.salience_f9, a.salience_f14, a.salience_distractor_mean
    );

    // 2. Cross-World Migration ("Second Nature")
    let m = &r.migration;
    let surp_ratio = m.post_mig_peak_surprise / m.pre_mig_surprise.max(0.001);
    let g3 = m.late_a_habit_rate >= 0.30
        && surp_ratio >= 2.0
        && m.early_b_adult_habit_rate < m.late_a_habit_rate
        && m.late_b_adult_net_hits > m.early_b_adult_net_hits
        && m.early_b_newborn_net_hits > m.early_b_adult_net_hits;
    println!("\n--- TEST 4: CROSS-WORLD 'SECOND NATURE' MIGRATION (Regime A -> Inverted Regime B) ---");
    println!(
        "  Regime A late habit rate : {:.1}% | pre-migration surprise={:.3}",
        m.late_a_habit_rate * 100.0,
        m.pre_mig_surprise
    );
    println!(
        "  Regime B adult shock     : peak surprise={:.3} ({:.2}x) | early-B habit rate={:.1}%",
        m.post_mig_peak_surprise,
        surp_ratio,
        m.early_b_adult_habit_rate * 100.0
    );
    println!(
        "  Regime B net hits (nourish-toxic): Adults early={:+.2} -> late={:+.2} | Newborns early={:+.2} -> late={:+.2}",
        m.early_b_adult_net_hits,
        m.late_b_adult_net_hits,
        m.early_b_newborn_net_hits,
        m.late_b_newborn_net_hits
    );

    // 3. Wilderness (`world_core` 10 presets)
    let w = &r.wilderness;
    let wild_ratio = w.mean_surv_macro / w.mean_surv_rand.max(1.0);
    let g4 = wild_ratio >= 1.50 && w.us_per_agent_tick < 15.0;
    println!("\n--- WORLD 1: WILDERNESS (`world_core`, 10 presets, ZERO domain predicates/templates) ---");
    println!(
        "  MacroHumanMind : surv={:.1}t | eats={} | concepts={:.1} habits={:.1} habit_rate={:.1}% | speed={:.2} us/at",
        w.mean_surv_macro,
        w.total_eats_macro,
        w.mean_concepts,
        w.mean_habits,
        w.habit_fire_frac * 100.0,
        w.us_per_agent_tick
    );
    println!(
        "  Random         : surv={:.1}t | eats={}  (Macro/Random = {:.2}x)",
        w.mean_surv_rand, w.total_eats_rand, wild_ratio
    );

    // 4. Macro Social Arena
    println!("\n--- WORLD 3: MACRO SOCIAL / POWER / INTERDEPENDENCE ARENA (4 locations) ---");
    for c in &r.arena {
        println!(
            "  {:<15}: surv={:.1}t | coop={} solo={} | give={} recip={} | strikes={} | signal_MI={:.5} bits",
            c.name,
            c.mean_surv,
            c.coop_extractions,
            c.solo_extractions,
            c.total_gives,
            c.reciprocal_pairs,
            c.total_strikes,
            c.speaker_mi_bits
        );
    }

    let full_a = r.arena.iter().find(|c| c.name == "full");
    let rand_a = r.arena.iter().find(|c| c.name == "random");
    let noface_a = r.arena.iter().find(|c| c.name == "no_face_models");
    let g5 = match (full_a, rand_a, noface_a) {
        (Some(f), Some(ra), Some(nf)) => {
            f.mean_surv > ra.mean_surv * 1.25 && (f.coop_extractions > ra.coop_extractions || f.mean_surv > nf.mean_surv)
        }
        _ => false,
    };

    println!("\n=== PRE-COMMITTED PHASE 2 (V2) GATES ===");
    println!(
        "2. Alien Chemistry Generalization ({:.2}x >= 2.0x, f4={:.2} & f11={:.2} > dist={:.2}): {}",
        alien_ratio,
        a.salience_f4,
        a.salience_f11,
        a.salience_distractor_mean,
        if g2 { "PASS" } else { "FAIL" }
    );
    println!(
        "3. Cross-World Second Nature Migration (habit {:.1}%->{:.1}%, surp {:.2}x, adult {:+.2}->{:+.2}, newborn early {:+.2}): {}",
        m.late_a_habit_rate * 100.0,
        m.early_b_adult_habit_rate * 100.0,
        surp_ratio,
        m.early_b_adult_net_hits,
        m.late_b_adult_net_hits,
        m.early_b_newborn_net_hits,
        if g3 { "PASS" } else { "NULL" }
    );
    println!(
        "4. Wilderness Zero-Domain Transfer ({:.2}x >= 1.50x, {:.2} us/at < 15.0): {}",
        wild_ratio,
        w.us_per_agent_tick,
        if g4 { "PASS" } else { "FAIL" }
    );
    println!(
        "5. Macro Social Arena (exploratory): {}",
        if g5 { "PASS" } else { "NULL" }
    );

    print_v2_multigen_summary(&r.arena_multigen, &r.wilderness_multigen, r.seeds);

    println!(
        "\n--- PHASE 2.4: WORLD 4 ASYMMETRIC CRISIS FRONTIER ({} seed(s), 1200t) ---",
        r.seeds
    );
    for c in &r.crisis {
        println!(
            "  {:<15}: surv={:.1}t | births={} | windfalls={} hazard_hits={} marks={} | signal_MI={:.5} bits | habit_rate={:.1}% rout={} cues={}",
            c.name,
            c.mean_surv,
            c.births,
            c.windfalls,
            c.hazard_hits,
            c.marks_placed,
            c.signal_mi_bits,
            c.habit_fire_frac * 100.0,
            c.routine_fires,
            c.active_gated_cues
        );
    }
    let cr_full = r.crisis.iter().find(|c| c.name == "full");
    let cr_rand = r.crisis.iter().find(|c| c.name == "random");
    let g8 = match (cr_full, cr_rand) {
        (Some(f), Some(ra)) => f.mean_surv >= ra.mean_surv * 1.50,
        _ => false,
    };
    let cr_ratio = match (cr_full, cr_rand) {
        (Some(f), Some(ra)) => f.mean_surv / ra.mean_surv.max(1.0),
        _ => 0.0,
    };
    println!(
        "8. Asymmetric Crisis Frontier ({:.2}x >= 1.50x): {}",
        cr_ratio,
        if g8 { "PASS" } else { "FAIL" }
    );

    print_v2_comm_summary(&r.coop_frontier, r.seeds);
}

pub fn print_v2_comm_summary(coop: &[CoopCommCondSummary], seeds: usize) {
    println!(
        "\n--- PHASE 4B: WORLD 5 COOPERATIVE FRONTIER COMMUNICATION ({} seed(s), 1200t) ---",
        seeds
    );
    for c in coop {
        println!(
            "  {:<15}: surv={:.1}t | births={} | coop={} solo={} hazard_hits={} | sigs={} MI={:.5} bits | habit_rate={:.1}% rout={} cues={}",
            c.name,
            c.mean_surv,
            c.births,
            c.coop_extractions,
            c.solo_attempts,
            c.hazard_hits,
            c.signals_total,
            c.signal_mi_bits,
            c.habit_fire_frac * 100.0,
            c.routine_fires,
            c.active_gated_cues
        );
    }
    let cf_full = coop.iter().find(|c| c.name == "full");
    let cf_nosig = coop.iter().find(|c| c.name == "no_signals");
    let cf_rand = coop.iter().find(|c| c.name == "random");
    let (surv_ratio, g9a_surv, g9a_sig, mi_bits) = match (cf_full, cf_nosig, cf_rand) {
        (Some(f), Some(ns), Some(ra)) => {
            let ratio = f.mean_surv / ra.mean_surv.max(1.0);
            let s_pass = ratio >= 1.50 && f.coop_extractions > ra.coop_extractions;
            let sig_pass = f.signal_mi_bits >= 0.01 && f.mean_surv >= ns.mean_surv;
            (ratio, s_pass, sig_pass, f.signal_mi_bits)
        }
        _ => (0.0, false, false, 0.0),
    };
    println!(
        "9A. CoopFrontier Survival & Coop ({:.2}x >= 1.50x): {} | Emergent Signaling (MI={:.5} >= 0.01 & full>=no_signals): {}",
        surv_ratio,
        if g9a_surv { "PASS" } else { "FAIL" },
        mi_bits,
        if g9a_sig { "PASS" } else { "NULL" }
    );
}

