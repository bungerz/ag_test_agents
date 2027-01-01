//! Phase 4C: Isolated-Biome Cultural Divergence, Contact Shock & Convergence (`--suite v2-culture`).
//!
//! Spawns isolated cohorts with identical baseline DNA and blank-at-birth `MacroHumanMind`
//! in contrasting `world_core` biomes (`ColdSteppe` vs `LushRiver`) plus an independent
//! within-biome matched-ecology control (`LushRiver` #2), then transplants living adults
//! across biomes to measure surprise shock and behavioral convergence.
//!
//! Strictly isolated scientific audit: ZERO cohort/culture/biome tags ever enter `UniversalObservation`.

use crate::parallel::run_parallel;
use crate::stats::bootstrap_mean_ci;
use crate::v2_life::agent_seed;
use env_v2::WildernessAdapter;
use mind_core::v2::{MacroHumanMind, UniversalMind, UniversalObservation, ENTITY_FEAT_DIM};
use world_core::scales::MAX_LIVING_BODIES;
use world_core::{Dna, World, WorldPreset};

pub const NUM_WILDERNESS_VERBS: usize = 14;

/// Jensen-Shannon Divergence in bits (`[0.0, 1.0]`) between two discrete count histograms.
pub fn jensen_shannon_divergence(a: &[u64], b: &[u64]) -> f64 {
    let n = a.len().min(b.len());
    let sa: f64 = a[..n].iter().map(|&v| v as f64).sum();
    let sb: f64 = b[..n].iter().map(|&v| v as f64).sum();
    if sa <= 0.0 || sb <= 0.0 {
        return 0.0;
    }
    let mut jsd = 0.0f64;
    for i in 0..n {
        let p = a[i] as f64 / sa;
        let q = b[i] as f64 / sb;
        let m = 0.5 * (p + q);
        if p > 0.0 && m > 0.0 {
            jsd += 0.5 * p * (p / m).log2();
        }
        if q > 0.0 && m > 0.0 {
            jsd += 0.5 * q * (q / m).log2();
        }
    }
    jsd.clamp(0.0, 1.0)
}

/// Cosine distance `1.0 - cos(u, v)` in `[0.0, 1.0]` for non-negative salience vectors.
pub fn cosine_distance(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for i in 0..n {
        dot += a[i] * b[i];
        na += a[i] * a[i];
        nb += b[i] * b[i];
    }
    let denom = (na * nb).sqrt();
    if denom <= 1e-12 {
        return 0.0;
    }
    (1.0 - (dot / denom).clamp(-1.0, 1.0)).clamp(0.0, 2.0)
}

struct CohortOutcome {
    verb_counts: [u64; NUM_WILDERNESS_VERBS],
    mean_salience: [f64; ENTITY_FEAT_DIM],
    pre_mig_surprise: f64,
    living_minds: Vec<MacroHumanMind>,
    births: u64,
}

fn run_isolated_cohort(preset: WorldPreset, seed: u64, ticks: u64) -> CohortOutcome {
    let n_founders = 24usize;
    let mut world = World::new(48, 48, preset, seed);
    world.enable_reproduction = true;
    let cx = world.width / 2;
    let cy = world.height / 2;

    let mut minds: Vec<MacroHumanMind> = (0..MAX_LIVING_BODIES)
        .map(|_| MacroHumanMind::new())
        .collect();
    let mut obs: Vec<UniversalObservation> = (0..MAX_LIVING_BODIES)
        .map(|_| UniversalObservation {
            entities: Vec::with_capacity(20),
            options: Vec::with_capacity(48),
            ..Default::default()
        })
        .collect();
    let mut born = vec![false; MAX_LIVING_BODIES];
    let mut verb_counts = [0u64; NUM_WILDERNESS_VERBS];
    let mut pre_surp_sum = 0.0f64;
    let mut pre_surp_cnt = 0u64;

    for _ in 0..n_founders {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.height as i32 - 1) as usize;
        world.spawn_body(x, y, dna, true);
    }

    let mature_start = ticks / 2;
    let late_surp_start = ticks.saturating_sub(80);
    let mut last_sal_sum = [0.0f64; ENTITY_FEAT_DIM];
    let mut last_sal_cnt = 0u64;

    for t in 0..ticks {
        world.begin_tick();
        let blen = world.bodies.len().min(MAX_LIVING_BODIES);
        let mut living = 0usize;
        for i in 0..blen {
            if !world.bodies[i].alive {
                continue;
            }
            living += 1;
            WildernessAdapter::fill_observation(&world, i, &mut obs[i]);
            let c = minds[i].decide(&obs[i], agent_seed(seed, t, i));
            let (wact, verb) = WildernessAdapter::to_world_action(&obs[i], c);
            WildernessAdapter::let_it_be_seen(&mut world, i, &obs[i], c);
            if t >= mature_start && (verb as usize) < NUM_WILDERNESS_VERBS {
                verb_counts[verb as usize] += 1;
            }
            world.apply_agent_action(i, wact);
        }
        if living == 0 {
            break;
        }
        world.finish_tick();
        born.fill(false);
        for ev in &world.births_this_tick {
            if ev.slot_idx < MAX_LIVING_BODIES {
                born[ev.slot_idx] = true;
                minds[ev.slot_idx] = MacroHumanMind::new();
            }
        }
        let post_len = world.bodies.len().min(MAX_LIVING_BODIES);
        for i in 0..post_len {
            if born[i] || !world.bodies[i].alive {
                continue;
            }
            WildernessAdapter::fill_outcome_observation(&world, i, &mut obs[i]);
            minds[i].observe_outcome(&obs[i]);
            if t >= late_surp_start {
                pre_surp_sum += minds[i].telemetry().surprise_ema as f64;
                pre_surp_cnt += 1;
            }
            if t == ticks - 1 {
                let sw = minds[i].salience_weights();
                for k in 0..ENTITY_FEAT_DIM {
                    last_sal_sum[k] += sw[k] as f64;
                }
                last_sal_cnt += 1;
            }
        }
    }

    let mut mean_salience = [1.0f64; ENTITY_FEAT_DIM];
    if last_sal_cnt > 0 {
        for k in 0..ENTITY_FEAT_DIM {
            mean_salience[k] = last_sal_sum[k] / last_sal_cnt as f64;
        }
    }

    let mut living_minds = Vec::new();
    for i in 0..world.bodies.len().min(MAX_LIVING_BODIES) {
        if world.bodies[i].alive {
            living_minds.push(minds[i].clone());
        }
    }

    CohortOutcome {
        verb_counts,
        mean_salience,
        pre_mig_surprise: if pre_surp_cnt > 0 {
            pre_surp_sum / pre_surp_cnt as f64
        } else {
            0.12
        },
        living_minds,
        births: world.total_births,
    }
}

/// What one set of separated groups showed.
#[derive(Clone, Copy, Debug, Default)]
pub struct CultureOutcome {
    /// How differently the two lands' people act, and two groups in the same land (the control).
    pub between_verb_jsd: f64,
    pub within_control_verb_jsd: f64,
    /// The same for what they pay attention to.
    pub between_salience_cos_dist: f64,
    pub within_control_salience_cos_dist: f64,
    pub pre_mig_migrant_surprise: f64,
    pub post_contact_migrant_peak_surprise: f64,
    pub post_contact_native_peak_surprise: f64,
    pub contact_early_jsd: f64,
    pub contact_late_jsd: f64,
    pub migrant_contact_surv: f64,
    pub native_contact_surv: f64,
    pub births_a: u64,
    pub births_b: u64,
}

/// Groups grow up apart (`ColdSteppe`, `LushRiver`, and a second `LushRiver` as control), then
/// adults of the first two meet in a land that is new to both.
pub fn run_v2_culture_suite(seed_offset: usize, n_seeds: usize) -> Vec<CultureOutcome> {
    let seeds: Vec<usize> = (seed_offset..seed_offset + n_seeds.max(1)).collect();
    run_parallel(&seeds, |&s| run_one_meeting(s))
}

fn run_one_meeting(s: usize) -> CultureOutcome {
    let isolate_ticks = 480u64; // 1 full seasonal year in isolation
    let contact_ticks = 360u64;
    let base_seed = 0x7c11_0000_0000_0000u64.wrapping_add((s as u64).wrapping_mul(3137));
    let coh_a = run_isolated_cohort(WorldPreset::ColdSteppe, base_seed ^ 0x1111, isolate_ticks);
    let coh_b = run_isolated_cohort(WorldPreset::LushRiver, base_seed ^ 0x2222, isolate_ticks);
    let coh_b2 = run_isolated_cohort(WorldPreset::LushRiver, base_seed ^ 0x3333, isolate_ticks);


    // Contact Phase: transplant up to 10 living Cohort A (ColdSteppe) adults alongside
    // up to 10 living Cohort B (LushRiver) native adults into Biome B (`LushRiver`).
    let n_mig = coh_a.living_minds.len().min(10);
    let n_nat = coh_b.living_minds.len().min(10);
    let contact_seed = base_seed ^ 0x9999;
    let mut world = World::new(48, 48, WorldPreset::LushRiver, contact_seed);
    world.enable_reproduction = false;
    let cx = world.width / 2;
    let cy = world.height / 2;

    let total = n_mig + n_nat;
    let mut minds: Vec<MacroHumanMind> = Vec::with_capacity(total);
    let mut is_migrant: Vec<bool> = Vec::with_capacity(total);
    for m in coh_a.living_minds.iter().take(n_mig) {
        minds.push(m.clone());
        is_migrant.push(true);
    }
    for m in coh_b.living_minds.iter().take(n_nat) {
        minds.push(m.clone());
        is_migrant.push(false);
    }

    for _ in 0..total {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(15) as i32 - 7)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(15) as i32 - 7)
            .clamp(0, world.height as i32 - 1) as usize;
        let slot = world.spawn_body(x, y, dna, true);
        world.bodies[slot].age_ticks = 480; // Experienced adults entering contact
    }

    let mut obs: Vec<UniversalObservation> = (0..total)
        .map(|_| UniversalObservation {
            entities: Vec::with_capacity(20),
            options: Vec::with_capacity(48),
            ..Default::default()
        })
        .collect();
    let mut mig_early = [0u64; NUM_WILDERNESS_VERBS];
    let mut nat_early = [0u64; NUM_WILDERNESS_VERBS];
    let mut mig_late = [0u64; NUM_WILDERNESS_VERBS];
    let mut nat_late = [0u64; NUM_WILDERNESS_VERBS];
    let mut mig_peak_s = 0.0f64;
    let mut nat_peak_s = 0.0f64;
    let mut surv_ticks = vec![0u64; total];

    for t in 0..contact_ticks {
        world.begin_tick();
        let mut living = 0usize;
        for i in 0..total {
            if !world.bodies[i].alive {
                continue;
            }
            living += 1;
            surv_ticks[i] += 1;
            WildernessAdapter::fill_observation(&world, i, &mut obs[i]);
            let c = minds[i].decide(&obs[i], agent_seed(contact_seed, t, i));
            let (wact, verb) = WildernessAdapter::to_world_action(&obs[i], c);
            WildernessAdapter::let_it_be_seen(&mut world, i, &obs[i], c);
            if (verb as usize) < NUM_WILDERNESS_VERBS {
                if t < 120 {
                    if is_migrant[i] {
                        mig_early[verb as usize] += 1;
                    } else {
                        nat_early[verb as usize] += 1;
                    }
                } else if t >= 240 {
                    if is_migrant[i] {
                        mig_late[verb as usize] += 1;
                    } else {
                        nat_late[verb as usize] += 1;
                    }
                }
            }
            world.apply_agent_action(i, wact);
        }
        if living == 0 {
            break;
        }
        world.finish_tick();

        let mut m_sum = 0.0f64;
        let mut m_cnt = 0usize;
        let mut n_sum = 0.0f64;
        let mut n_cnt = 0usize;
        for i in 0..total {
            if !world.bodies[i].alive {
                continue;
            }
            WildernessAdapter::fill_outcome_observation(&world, i, &mut obs[i]);
            minds[i].observe_outcome(&obs[i]);
            if t < 80 {
                let sr = minds[i].telemetry().surprise_ema as f64;
                if is_migrant[i] {
                    m_sum += sr;
                    m_cnt += 1;
                } else {
                    n_sum += sr;
                    n_cnt += 1;
                }
            }
        }
        if m_cnt > 0 {
            mig_peak_s = mig_peak_s.max(m_sum / m_cnt as f64);
        }
        if n_cnt > 0 {
            nat_peak_s = nat_peak_s.max(n_sum / n_cnt as f64);
        }
    }

    let mean = |t: &[u64]| t.iter().sum::<u64>() as f64 / t.len().max(1) as f64;
    CultureOutcome {
        between_verb_jsd: jensen_shannon_divergence(&coh_a.verb_counts, &coh_b.verb_counts),
        within_control_verb_jsd: jensen_shannon_divergence(&coh_b.verb_counts, &coh_b2.verb_counts),
        between_salience_cos_dist: cosine_distance(&coh_a.mean_salience, &coh_b.mean_salience),
        within_control_salience_cos_dist: cosine_distance(&coh_b.mean_salience, &coh_b2.mean_salience),
        pre_mig_migrant_surprise: coh_a.pre_mig_surprise,
        post_contact_migrant_peak_surprise: mig_peak_s,
        post_contact_native_peak_surprise: nat_peak_s,
        contact_early_jsd: jensen_shannon_divergence(&mig_early, &nat_early),
        contact_late_jsd: jensen_shannon_divergence(&mig_late, &nat_late),
        migrant_contact_surv: mean(&surv_ticks[..n_mig]),
        native_contact_surv: mean(&surv_ticks[n_mig..]),
        births_a: coh_a.births,
        births_b: coh_b.births,
    }
}

/// Mean difference between two readings of the same runs, with its 95% range.
fn apart(all: &[CultureOutcome], f: impl Fn(&CultureOutcome) -> f64) -> (f64, (f64, f64)) {
    bootstrap_mean_ci(&all.iter().map(f).collect::<Vec<_>>())
}

pub fn print_v2_culture_summary(all: &[CultureOutcome]) {
    let mean = |f: &dyn Fn(&CultureOutcome) -> f64| apart(all, f).0;
    let births = |f: &dyn Fn(&CultureOutcome) -> u64| all.iter().map(f).sum::<u64>();
    let show = |(m, (lo, hi)): (f64, (f64, f64))| format!("{m:+.5} [{lo:+.5}, {hi:+.5}]");
    println!("\n=== GROUPS THAT GROW UP APART ({} sets) ===", all.len());
    println!(
        "  births: cold steppe {} | lush river {}",
        births(&|r| r.births_a),
        births(&|r| r.births_b)
    );
    let acts = apart(all, |r| r.between_verb_jsd - r.within_control_verb_jsd);
    let looks = apart(all, |r| r.between_salience_cos_dist - r.within_control_salience_cos_dist);
    let shock = apart(all, |r| r.post_contact_migrant_peak_surprise - r.post_contact_native_peak_surprise);
    println!(
        "  how they act      : between lands {:.5} bits, same land {:.5} | difference {}",
        mean(&|r| r.between_verb_jsd),
        mean(&|r| r.within_control_verb_jsd),
        show(acts)
    );
    println!(
        "  what they look at : between lands {:.5}, same land {:.5} | difference {}",
        mean(&|r| r.between_salience_cos_dist),
        mean(&|r| r.within_control_salience_cos_dist),
        show(looks)
    );
    println!(
        "  surprise on meeting: migrants {:.3} -> {:.3}, natives reach {:.3} | migrants beyond natives {}",
        mean(&|r| r.pre_mig_migrant_surprise),
        mean(&|r| r.post_contact_migrant_peak_surprise),
        mean(&|r| r.post_contact_native_peak_surprise),
        show(shock)
    );
    println!(
        "  living together   : act differently by {:.5} bits early, {:.5} late | life {:.1}t migrants, {:.1}t natives",
        mean(&|r| r.contact_early_jsd),
        mean(&|r| r.contact_late_jsd),
        mean(&|r| r.migrant_contact_surv),
        mean(&|r| r.native_contact_surv)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jensen_shannon_divergence_and_cosine_distance_invariants() {
        let p = [10u64, 20, 30, 40];
        let q = [40u64, 30, 20, 10];
        assert!(jensen_shannon_divergence(&p, &p).abs() < 1e-12);
        let d_pq = jensen_shannon_divergence(&p, &q);
        let d_qp = jensen_shannon_divergence(&q, &p);
        assert!((d_pq - d_qp).abs() < 1e-12, "JSD must be symmetric");
        assert!(d_pq > 0.05 && d_pq < 1.0);

        let a = [100u64, 0, 0];
        let b = [0u64, 100, 0];
        assert!(
            (jensen_shannon_divergence(&a, &b) - 1.0).abs() < 1e-9,
            "disjoint distributions must have JSD == 1.0 bit"
        );

        let u = [1.0f64, 2.0, 3.0];
        let v = [2.0f64, 4.0, 6.0];
        let w = [3.0f64, 0.0, 0.0];
        assert!(cosine_distance(&u, &v).abs() < 1e-12);
        assert!(cosine_distance(&u, &w) > 0.10 && cosine_distance(&u, &w) < 1.0);
    }

    #[test]
    fn culture_suite_is_deterministic_on_single_seed() {
        let all = [0, 1].map(|_| run_v2_culture_suite(0, 1)[0]);
        assert_eq!(all[0].between_verb_jsd.to_bits(), all[1].between_verb_jsd.to_bits());
        assert_eq!(
            all[0].post_contact_migrant_peak_surprise.to_bits(),
            all[1].post_contact_migrant_peak_surprise.to_bits()
        );
    }
}
