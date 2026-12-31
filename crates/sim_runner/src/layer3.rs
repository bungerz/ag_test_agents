//! Layer 3 experiment runner: observational copying, artifact reverse-engineering,
//! cooperative physics, matched-seed multi-seed ablations, cultural skill auditing,
//! and Mill Principle forgetting/rediscovery (`with_ruins` vs `no_ruins`).

use crate::bridge::{build_audit_provenance, fill_perception, to_world_action};
use mind_core::{ActionTemplate, AuditProvenance, AutonomousMind, GrowingIdeaMind, Perception};
use std::collections::HashMap;
use std::time::Instant;
use world_core::scales::MAX_LIVING_BODIES;
use world_core::{DeathCause, Dna, MatterKind, World, WorldPreset};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer3Condition {
    Full,
    NoCopying,
    NoCombinedForce,
}

impl Layer3Condition {
    pub const ALL: [Layer3Condition; 3] = [
        Layer3Condition::Full,
        Layer3Condition::NoCopying,
        Layer3Condition::NoCombinedForce,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Layer3Condition::Full => "full",
            Layer3Condition::NoCopying => "no_copying",
            Layer3Condition::NoCombinedForce => "no_combined_force",
        }
    }
}

pub fn is_craft_label(label: &str) -> bool {
    const CRAFT_TOKENS: &[&str] = &[
        "ApplyForcePlant",
        "ApplyForceHard",
        "ApplyForceDryFuel",
        "ApplyForceNutritious",
        "ApplyForceFauna",
        "BindFlexible",
        "PlaceCarried",
        "PickUpHard",
        "PickUpFlexible",
        "PickUpDryFuel",
        "PickUpWarm",
    ];
    CRAFT_TOKENS.iter().any(|tok| label.contains(tok))
}

#[derive(Clone, Debug, Default)]
pub struct CulturalLabelStat {
    pub label: String,
    pub holders: usize,
    pub is_chunk: bool,
    pub oldest_origin_gen: u32,
    pub max_hops: u32,
    pub mean_reality: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Layer3WorldReport {
    pub preset: String,
    pub seed: u64,
    pub seed_idx: usize,
    pub condition: String,
    pub final_living: usize,
    pub max_living: usize,
    pub max_generation: u32,
    pub total_births: u64,
    pub total_deaths: u64,
    pub deaths_starvation: u64,
    pub deaths_hypothermia: u64,
    pub deaths_injury: u64,
    pub deaths_old_age: u64,
    pub final_body_vec_len: usize,
    pub early_us_per_agent_tick: f64,
    pub late_us_per_agent_tick: f64,
    pub total_combined_force_hits: u64,
    pub total_large_fauna_coop_kills: u64,
    pub total_heavy_boulder_coop_moves: u64,
    pub total_copied_ideas: u64,
    pub total_reverse_eng_ideas: u64,
    pub final_ancestor_ideas_active: usize,
    pub final_ancestor_chunks_active: usize,
    pub final_craft_anc_ideas: usize,
    pub final_craft_anc_chunks: usize,
    pub max_cultural_hops: u32,
    pub oldest_active_origin_gen: u32,
    pub total_forgotten: u64,
    pub top_cultural_labels: Vec<CulturalLabelStat>,
}

#[inline]
fn agent_seed(world_seed: u64, tick: u64, slot_idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (slot_idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn run_layer3_world(
    preset: WorldPreset,
    seed: u64,
    seed_idx: usize,
    condition: Layer3Condition,
    n_founders: usize,
    total_ticks: u32,
) -> Layer3WorldReport {
    let enable_social_copying = condition != Layer3Condition::NoCopying;
    let enable_combined_force = condition != Layer3Condition::NoCombinedForce;

    let mut world = World::new(48, 48, preset, seed);
    world.enable_reproduction = true;
    world.enable_combined_force = enable_combined_force;

    let mut minds: Vec<Box<dyn AutonomousMind>> = (0..MAX_LIVING_BODIES)
        .map(|_| {
            Box::new(GrowingIdeaMind::new_for_body(0, 0, enable_social_copying))
                as Box<dyn AutonomousMind>
        })
        .collect();
    let mut perceptions: Vec<Perception> = (0..MAX_LIVING_BODIES)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(48),
            nearby_agents: Vec::with_capacity(8),
            ..Default::default()
        })
        .collect();
    let mut audit_buf: Vec<AuditProvenance> = Vec::with_capacity(8);
    let mut slot_was_alive = vec![false; MAX_LIVING_BODIES];
    let mut is_newborn = vec![false; MAX_LIVING_BODIES];
    let empty_snapshot: [(usize, usize, bool); 0] = [];

    let cx = world.width / 2;
    let cy = world.height / 2;
    for _ in 0..n_founders {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.height as i32 - 1) as usize;
        let slot = world.spawn_body(x, y, dna, true);
        let body_id = world.bodies[slot].id;
        let max_life = world.bodies[slot].max_lifespan;
        let min_age = world_core::scales::REPRO_MIN_AGE;
        let max_age = ((max_life as usize) * 45 / 100).max(min_age as usize + 1);
        world.bodies[slot].age_ticks =
            min_age + world.rng.next_range_usize(max_age - min_age as usize) as u32;
        world.bodies[slot].repro_cooldown =
            world.rng.next_range_usize(world_core::scales::REPRO_COOLDOWN_TICKS as usize) as u32;
        minds[slot] = Box::new(GrowingIdeaMind::new_for_body(
            body_id,
            0,
            enable_social_copying,
        ));
        slot_was_alive[slot] = true;
    }
    world.rebuild_body_grid();

    let mut max_living = n_founders;
    let mut total_forgotten = 0u64;
    let mut total_copied = 0u64;
    let mut total_reverse_eng = 0u64;
    let mut peak_cultural_hops = 0u32;
    let mut deaths_starvation = 0u64;
    let mut deaths_hypothermia = 0u64;
    let mut deaths_injury = 0u64;
    let mut deaths_old_age = 0u64;

    let mut early_secs = 0.0f64;
    let mut early_agent_ticks = 0u64;
    let mut late_secs = 0.0f64;
    let mut late_agent_ticks = 0u64;

    for t in 0..total_ticks {
        let in_early = (960..1920).contains(&t);
        let in_late = (10_080..11_040).contains(&t);
        let t_start = if in_early || in_late {
            Some(Instant::now())
        } else {
            None
        };

        world.begin_tick();
        let n_slots = world.bodies.len();
        let mut living_now = 0usize;
        for i in 0..n_slots {
            if !world.bodies[i].alive {
                continue;
            }
            living_now += 1;
            fill_perception(&world, i, &empty_snapshot, &mut perceptions[i]);
            let act = minds[i].decide(&perceptions[i], agent_seed(seed, t as u64, i));
            world.bodies[i].last_visible_schema = minds[i].last_executed_template_u8();
            world.apply_agent_action(i, to_world_action(act));
        }
        if living_now == 0 {
            break;
        }
        max_living = max_living.max(living_now);

        world.finish_tick();

        // Harvest telemetry from newly deceased slots BEFORE any birth recycles them.
        let n_slots_after = world.bodies.len();
        for i in 0..n_slots_after {
            let alive = world.bodies[i].alive;
            is_newborn[i] = false;
            if slot_was_alive[i] && !alive {
                match world.bodies[i].death_cause {
                    DeathCause::Starvation => deaths_starvation += 1,
                    DeathCause::Hypothermia => deaths_hypothermia += 1,
                    DeathCause::Injury => deaths_injury += 1,
                    DeathCause::OldAge => deaths_old_age += 1,
                    DeathCause::Alive => {}
                }
                let tel = minds[i].telemetry();
                total_forgotten += tel.forgotten_count;
                total_copied += tel.copied_ideas_total;
                total_reverse_eng += tel.reverse_eng_ideas_total;
                peak_cultural_hops = peak_cultural_hops.max(tel.max_cultural_hops);
                slot_was_alive[i] = false;
            }
        }

        // Install blank minds for newborns.
        for ev in &world.births_this_tick {
            if slot_was_alive[ev.slot_idx] {
                let tel = minds[ev.slot_idx].telemetry();
                total_forgotten += tel.forgotten_count;
                total_copied += tel.copied_ideas_total;
                total_reverse_eng += tel.reverse_eng_ideas_total;
                peak_cultural_hops = peak_cultural_hops.max(tel.max_cultural_hops);
            }
            minds[ev.slot_idx] = Box::new(GrowingIdeaMind::new_for_body(
                ev.body_id,
                ev.generation,
                enable_social_copying,
            ));
            perceptions[ev.slot_idx].local_objects.clear();
            perceptions[ev.slot_idx].nearby_agents.clear();
            slot_was_alive[ev.slot_idx] = true;
            is_newborn[ev.slot_idx] = true;
        }

        // Build post-tick perceptions once per living body, then learn outcomes.
        for i in 0..n_slots_after {
            if !world.bodies[i].alive {
                continue;
            }
            fill_perception(&world, i, &empty_snapshot, &mut perceptions[i]);
            if !is_newborn[i] {
                minds[i].observe_outcome(&perceptions[i]);
            }
        }

        // Social copying & artifact reverse-engineering using strictly separated audit provenance.
        if enable_social_copying {
            for i in 0..n_slots_after {
                if !world.bodies[i].alive {
                    continue;
                }
                build_audit_provenance(&perceptions[i], &minds, &mut audit_buf);
                minds[i].observe_social(
                    &perceptions[i],
                    agent_seed(seed ^ 0x517cc1b727220a95, t as u64, i),
                    &audit_buf,
                );
            }
        }

        if let Some(ts) = t_start {
            let dt = ts.elapsed().as_secs_f64();
            if in_early {
                early_secs += dt;
                early_agent_ticks += living_now as u64;
            } else if in_late {
                late_secs += dt;
                late_agent_ticks += living_now as u64;
            }
        }
    }

    let mut final_living = 0usize;
    let mut final_ancestor_ideas_active = 0usize;
    let mut final_ancestor_chunks_active = 0usize;
    let mut final_craft_anc_ideas = 0usize;
    let mut final_craft_anc_chunks = 0usize;
    let mut oldest_active_origin_gen = world.max_generation;
    let mut any_active_ancestor = false;
    // label -> (holders, is_chunk, oldest_gen, max_hops, sum_reality)
    let mut label_map: HashMap<String, (usize, bool, u32, u32, f32)> = HashMap::new();

    for i in 0..world.bodies.len() {
        if world.bodies[i].alive {
            final_living += 1;
            let tel = minds[i].telemetry();
            total_forgotten += tel.forgotten_count;
            total_copied += tel.copied_ideas_total;
            total_reverse_eng += tel.reverse_eng_ideas_total;
            final_ancestor_ideas_active += tel.ancestor_ideas_active;
            final_ancestor_chunks_active += tel.ancestor_chunks_active;
            peak_cultural_hops = peak_cultural_hops.max(tel.max_cultural_hops);
            if tel.ancestor_ideas_active > 0 {
                any_active_ancestor = true;
                oldest_active_origin_gen =
                    oldest_active_origin_gen.min(tel.oldest_active_origin_gen);
            }
            for (label, is_chunk, ogen, hops, reality, _uses) in minds[i].audit_cultural_ideas() {
                if is_craft_label(&label) {
                    final_craft_anc_ideas += 1;
                    if is_chunk {
                        final_craft_anc_chunks += 1;
                    }
                }
                let entry = label_map
                    .entry(label)
                    .or_insert((0, is_chunk, ogen, hops, 0.0));
                entry.0 += 1;
                entry.1 |= is_chunk;
                entry.2 = entry.2.min(ogen);
                entry.3 = entry.3.max(hops);
                entry.4 += reality;
            }
        }
    }

    let mut top_cultural_labels: Vec<CulturalLabelStat> = label_map
        .into_iter()
        .map(|(label, (holders, is_chunk, ogen, max_hops, sum_r))| CulturalLabelStat {
            label,
            holders,
            is_chunk,
            oldest_origin_gen: ogen,
            max_hops,
            mean_reality: sum_r / holders.max(1) as f32,
        })
        .collect();
    top_cultural_labels.sort_unstable_by(|a, b| b.holders.cmp(&a.holders).then(a.label.cmp(&b.label)));
    top_cultural_labels.truncate(16);

    let early_us = if early_agent_ticks > 0 {
        (early_secs * 1_000_000.0) / early_agent_ticks as f64
    } else {
        0.0
    };
    let late_us = if late_agent_ticks > 0 {
        (late_secs * 1_000_000.0) / late_agent_ticks as f64
    } else {
        0.0
    };

    Layer3WorldReport {
        preset: preset.name().to_string(),
        seed,
        seed_idx,
        condition: condition.name().to_string(),
        final_living,
        max_living,
        max_generation: world.max_generation,
        total_births: world.total_births,
        total_deaths: world.total_deaths,
        deaths_starvation,
        deaths_hypothermia,
        deaths_injury,
        deaths_old_age,
        final_body_vec_len: world.bodies.len(),
        early_us_per_agent_tick: early_us,
        late_us_per_agent_tick: late_us,
        total_combined_force_hits: world.total_combined_force_hits,
        total_large_fauna_coop_kills: world.total_large_fauna_coop_kills,
        total_heavy_boulder_coop_moves: world.total_heavy_boulder_coop_moves,
        total_copied_ideas: total_copied,
        total_reverse_eng_ideas: total_reverse_eng,
        final_ancestor_ideas_active,
        final_ancestor_chunks_active,
        final_craft_anc_ideas,
        final_craft_anc_chunks,
        max_cultural_hops: peak_cultural_hops,
        oldest_active_origin_gen: if any_active_ancestor {
            oldest_active_origin_gen
        } else {
            world.max_generation
        },
        total_forgotten,
        top_cultural_labels,
    }
}

pub fn run_layer3_suite(worlds: usize, seeds: usize) -> Vec<Layer3WorldReport> {
    let n = worlds.min(WorldPreset::ALL.len());
    let n_seeds = seeds.max(1);
    let mut tasks = Vec::with_capacity(n * n_seeds * Layer3Condition::ALL.len());
    for s in 0..n_seeds {
        for i in 0..n {
            let preset = WorldPreset::ALL[i];
            let seed = 0x3300_2026_0001u64
                .wrapping_add((i as u64).wrapping_mul(0x9e37_79b9))
                .wrapping_add((s as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9));
            for (ci, &cond) in Layer3Condition::ALL.iter().enumerate() {
                tasks.push((s, i, ci, preset, seed, cond));
            }
        }
    }

    let threads = 4.min(tasks.len().max(1));
    let chunk_size = (tasks.len() + threads - 1) / threads;
    let mut keyed: Vec<(usize, usize, usize, Layer3WorldReport)> = Vec::with_capacity(tasks.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = tasks
            .chunks(chunk_size)
            .map(|slice| {
                scope.spawn(move || {
                    let mut local = Vec::with_capacity(slice.len());
                    for &(s, i, ci, preset, seed, cond) in slice {
                        local.push((s, i, ci, run_layer3_world(preset, seed, s, cond, 24, 12_000)));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            keyed.extend(h.join().expect("layer3 worker panicked"));
        }
    });
    keyed.sort_unstable_by_key(|k| (k.0, k.1, k.2));
    keyed.into_iter().map(|(_, _, _, r)| r).collect()
}

pub fn layer3_reports_to_json(reports: &[Layer3WorldReport]) -> String {
    let mut out = String::from("[\n");
    for (idx, r) in reports.iter().enumerate() {
        let mut labels_json = String::from("[");
        for (li, l) in r.top_cultural_labels.iter().enumerate() {
            let escaped = l.label.replace('"', "\\\"");
            labels_json.push_str(&format!(
                "{{\"label\":\"{}\",\"holders\":{},\"is_chunk\":{},\"oldest_origin_gen\":{},\"max_hops\":{},\"mean_reality\":{:.3}}}{}",
                escaped,
                l.holders,
                l.is_chunk,
                l.oldest_origin_gen,
                l.max_hops,
                l.mean_reality,
                if li + 1 == r.top_cultural_labels.len() { "" } else { "," }
            ));
        }
        labels_json.push(']');
        out.push_str(&format!(
            "  {{\"preset\":\"{}\",\"seed\":{},\"seed_idx\":{},\"condition\":\"{}\",\"final_living\":{},\"max_living\":{},\"max_generation\":{},\"total_births\":{},\"total_deaths\":{},\"deaths_starvation\":{},\"deaths_hypothermia\":{},\"deaths_injury\":{},\"deaths_old_age\":{},\"final_body_vec_len\":{},\"early_us_per_agent_tick\":{:.3},\"late_us_per_agent_tick\":{:.3},\"total_combined_force_hits\":{},\"total_large_fauna_coop_kills\":{},\"total_heavy_boulder_coop_moves\":{},\"total_copied_ideas\":{},\"total_reverse_eng_ideas\":{},\"final_ancestor_ideas_active\":{},\"final_ancestor_chunks_active\":{},\"final_craft_anc_ideas\":{},\"final_craft_anc_chunks\":{},\"max_cultural_hops\":{},\"oldest_active_origin_gen\":{},\"total_forgotten\":{},\"top_cultural_labels\":{}}}{}\n",
            r.preset,
            r.seed,
            r.seed_idx,
            r.condition,
            r.final_living,
            r.max_living,
            r.max_generation,
            r.total_births,
            r.total_deaths,
            r.deaths_starvation,
            r.deaths_hypothermia,
            r.deaths_injury,
            r.deaths_old_age,
            r.final_body_vec_len,
            r.early_us_per_agent_tick,
            r.late_us_per_agent_tick,
            r.total_combined_force_hits,
            r.total_large_fauna_coop_kills,
            r.total_heavy_boulder_coop_moves,
            r.total_copied_ideas,
            r.total_reverse_eng_ideas,
            r.final_ancestor_ideas_active,
            r.final_ancestor_chunks_active,
            r.final_craft_anc_ideas,
            r.final_craft_anc_chunks,
            r.max_cultural_hops,
            r.oldest_active_origin_gen,
            r.total_forgotten,
            labels_json,
            if idx + 1 == reports.len() { "" } else { "," }
        ));
    }
    out.push_str("]\n");
    out
}

// --- Mill Principle with Layer 3 Cultural Copying (`with_ruins` vs `no_ruins`) ---

#[derive(Clone, Debug, Default)]
pub struct MillLayer3Report {
    pub preset: String,
    pub seed: u64,
    pub seed_idx: usize,
    pub with_ruins: bool,
    pub p1_living: usize,
    pub p2_living: usize,
    pub p3e_living: usize,
    pub p3_living: usize,
    pub ruins_cleared: usize,
    // Retained idea fractions (freshness > 0.15) at end of P1, P2, early P3 (8400), end P3 (11200)
    pub ret_crush: [f32; 4],
    pub ret_fire: [f32; 4],
    pub ret_bind: [f32; 4],
    pub ret_shelter: [f32; 4],
    // Physical behavior rates (/1k agent-ticks) across P1, P2, early-P3, full-P3
    pub rate_shape: [f32; 4],
    pub rate_fire: [f32; 4],
    pub rate_bind: [f32; 4],
    pub rate_shelter: [f32; 4],
    pub p3_reverse_eng_ideas: u64,
    pub total_forgotten: u64,
}

fn run_mill_layer3_single(
    preset: WorldPreset,
    seed: u64,
    seed_idx: usize,
    with_ruins: bool,
) -> MillLayer3Report {
    let p1_end = 3_200u32;
    let p2_end = 7_600u32;
    let p3e_end = 8_400u32;
    let p3_end = 11_200u32;
    let n_founders = 24usize;

    let tracked = [
        ActionTemplate::ApplyForceNutritious.index(),
        ActionTemplate::ApplyForceDryFuel.index(),
        ActionTemplate::BindFlexible.index(),
        ActionTemplate::PlaceCarried.index(),
    ];

    let mut world = World::new(48, 48, preset, seed);
    world.enable_reproduction = true;
    world.enable_combined_force = true;
    world.shift_resource_regime(true, false);

    let mut minds: Vec<Box<dyn AutonomousMind>> = (0..MAX_LIVING_BODIES)
        .map(|_| Box::new(GrowingIdeaMind::new_for_body(0, 0, true)) as Box<dyn AutonomousMind>)
        .collect();
    let mut perceptions: Vec<Perception> = (0..MAX_LIVING_BODIES)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(48),
            nearby_agents: Vec::with_capacity(8),
            ..Default::default()
        })
        .collect();
    let mut audit_buf: Vec<AuditProvenance> = Vec::with_capacity(8);
    let mut slot_was_alive = vec![false; MAX_LIVING_BODIES];
    let mut is_newborn = vec![false; MAX_LIVING_BODIES];
    let empty_snapshot: [(usize, usize, bool); 0] = [];

    let cx = world.width / 2;
    let cy = world.height / 2;
    for _ in 0..n_founders {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.height as i32 - 1) as usize;
        let slot = world.spawn_body(x, y, dna, true);
        let body_id = world.bodies[slot].id;
        let max_life = world.bodies[slot].max_lifespan;
        let min_age = world_core::scales::REPRO_MIN_AGE;
        let max_age = ((max_life as usize) * 45 / 100).max(min_age as usize + 1);
        world.bodies[slot].age_ticks =
            min_age + world.rng.next_range_usize(max_age - min_age as usize) as u32;
        world.bodies[slot].repro_cooldown =
            world.rng.next_range_usize(world_core::scales::REPRO_COOLDOWN_TICKS as usize) as u32;
        minds[slot] = Box::new(GrowingIdeaMind::new_for_body(body_id, 0, true));
        slot_was_alive[slot] = true;
    }
    world.rebuild_body_grid();

    let snapshot = |world: &World, minds: &[Box<dyn AutonomousMind>]| -> (usize, [f32; 4]) {
        let mut liv = 0usize;
        let mut cnt = [0usize; 4];
        for i in 0..world.bodies.len() {
            if world.bodies[i].alive {
                liv += 1;
                for (k, &tidx) in tracked.iter().enumerate() {
                    if minds[i].has_retained_template_idx(tidx) {
                        cnt[k] += 1;
                    }
                }
            }
        }
        let d = liv.max(1) as f32;
        (
            liv,
            [
                cnt[0] as f32 / d,
                cnt[1] as f32 / d,
                cnt[2] as f32 / d,
                cnt[3] as f32 / d,
            ],
        )
    };

    let mut rep = MillLayer3Report {
        preset: preset.name().to_string(),
        seed,
        seed_idx,
        with_ruins,
        ..Default::default()
    };

    let mut total_forgotten = 0u64;
    let mut rev_at_p2_end = 0u64;
    let mut total_rev_seen = 0u64;
    let mut phase_at = [0u64; 4]; // P1, P2, P3-early, P3-full
    let mut prev = [0u64; 4]; // shape, fire, bind, shelter
    let mut events = [[0u64; 4]; 4];

    for t in 0..p3_end {
        if t == p1_end {
            let (liv, fr) = snapshot(&world, &minds);
            rep.p1_living = liv;
            rep.ret_crush[0] = fr[0];
            rep.ret_fire[0] = fr[1];
            rep.ret_bind[0] = fr[2];
            rep.ret_shelter[0] = fr[3];
            let cur = [
                world.total_shape_events,
                world.total_fire_starts,
                world.total_bind_events,
                world.total_shelter_placements,
            ];
            for k in 0..4 {
                events[0][k] = cur[k] - prev[k];
                prev[k] = cur[k];
            }
            world.shift_resource_regime(false, true);
        } else if t == p2_end {
            let (liv, fr) = snapshot(&world, &minds);
            rep.p2_living = liv;
            rep.ret_crush[1] = fr[0];
            rep.ret_fire[1] = fr[1];
            rep.ret_bind[1] = fr[2];
            rep.ret_shelter[1] = fr[3];
            let cur = [
                world.total_shape_events,
                world.total_fire_starts,
                world.total_bind_events,
                world.total_shelter_placements,
            ];
            for k in 0..4 {
                events[1][k] = cur[k] - prev[k];
                prev[k] = cur[k];
            }
            let mut living_rev = 0u64;
            for i in 0..world.bodies.len() {
                if world.bodies[i].alive {
                    living_rev += minds[i].telemetry().reverse_eng_ideas_total;
                }
            }
            rev_at_p2_end = total_rev_seen + living_rev;
            world.shift_resource_regime(true, false);

            // Control arm: clear leftover worked artifacts (composites, placed shelters, sharp stones).
            if !with_ruins {
                let mut to_clear = Vec::new();
                for (oidx, obj) in world.objects.iter().enumerate() {
                    if !obj.alive || obj.carried_by.is_some() {
                        continue;
                    }
                    let is_composite = obj.kind == MatterKind::Composite || obj.part_count >= 2;
                    let is_placed_shelter = obj.is_placed && obj.props.shelter_factor() > 0.15;
                    let is_sharp_stone = obj.kind == MatterKind::RawMatter
                        && obj.props.hardness >= 0.65
                        && obj.props.sharpness >= 0.40;
                    if is_composite || is_placed_shelter || is_sharp_stone {
                        to_clear.push(oidx);
                    }
                }
                rep.ruins_cleared = to_clear.len();
                for oidx in to_clear {
                    world.destroy_object(oidx);
                }
            }
        } else if t == p3e_end {
            let (liv, fr) = snapshot(&world, &minds);
            rep.p3e_living = liv;
            rep.ret_crush[2] = fr[0];
            rep.ret_fire[2] = fr[1];
            rep.ret_bind[2] = fr[2];
            rep.ret_shelter[2] = fr[3];
            let cur = [
                world.total_shape_events,
                world.total_fire_starts,
                world.total_bind_events,
                world.total_shelter_placements,
            ];
            for k in 0..4 {
                events[2][k] = cur[k] - prev[k];
            }
        }

        world.begin_tick();
        let n_slots = world.bodies.len();
        let mut living_now = 0usize;
        for i in 0..n_slots {
            if !world.bodies[i].alive {
                continue;
            }
            living_now += 1;
            fill_perception(&world, i, &empty_snapshot, &mut perceptions[i]);
            let act = minds[i].decide(&perceptions[i], agent_seed(seed, t as u64, i));
            world.bodies[i].last_visible_schema = minds[i].last_executed_template_u8();
            world.apply_agent_action(i, to_world_action(act));
        }
        if living_now == 0 {
            break;
        }
        if t < p1_end {
            phase_at[0] += living_now as u64;
        } else if t < p2_end {
            phase_at[1] += living_now as u64;
        } else {
            if t < p3e_end {
                phase_at[2] += living_now as u64;
            }
            phase_at[3] += living_now as u64;
        }

        world.finish_tick();

        let n_after = world.bodies.len();
        for i in 0..n_after {
            let alive = world.bodies[i].alive;
            is_newborn[i] = false;
            if slot_was_alive[i] && !alive {
                let tel = minds[i].telemetry();
                total_forgotten += tel.forgotten_count;
                total_rev_seen += tel.reverse_eng_ideas_total;
                slot_was_alive[i] = false;
            }
        }
        for ev in &world.births_this_tick {
            if slot_was_alive[ev.slot_idx] {
                let tel = minds[ev.slot_idx].telemetry();
                total_forgotten += tel.forgotten_count;
                total_rev_seen += tel.reverse_eng_ideas_total;
            }
            minds[ev.slot_idx] = Box::new(GrowingIdeaMind::new_for_body(
                ev.body_id,
                ev.generation,
                true,
            ));
            perceptions[ev.slot_idx].local_objects.clear();
            perceptions[ev.slot_idx].nearby_agents.clear();
            slot_was_alive[ev.slot_idx] = true;
            is_newborn[ev.slot_idx] = true;
        }
        for i in 0..n_after {
            if !world.bodies[i].alive {
                continue;
            }
            fill_perception(&world, i, &empty_snapshot, &mut perceptions[i]);
            if !is_newborn[i] {
                minds[i].observe_outcome(&perceptions[i]);
            }
        }
        for i in 0..n_after {
            if !world.bodies[i].alive {
                continue;
            }
            build_audit_provenance(&perceptions[i], &minds, &mut audit_buf);
            minds[i].observe_social(
                &perceptions[i],
                agent_seed(seed ^ 0x517cc1b727220a95, t as u64, i),
                &audit_buf,
            );
        }
    }

    let (liv, fr) = snapshot(&world, &minds);
    rep.p3_living = liv;
    rep.ret_crush[3] = fr[0];
    rep.ret_fire[3] = fr[1];
    rep.ret_bind[3] = fr[2];
    rep.ret_shelter[3] = fr[3];
    let cur = [
        world.total_shape_events,
        world.total_fire_starts,
        world.total_bind_events,
        world.total_shelter_placements,
    ];
    for k in 0..4 {
        events[3][k] = cur[k] - prev[k];
    }

    let mut living_rev = 0u64;
    for i in 0..world.bodies.len() {
        if world.bodies[i].alive {
            let tel = minds[i].telemetry();
            total_forgotten += tel.forgotten_count;
            living_rev += tel.reverse_eng_ideas_total;
        }
    }
    rep.p3_reverse_eng_ideas = (total_rev_seen + living_rev).saturating_sub(rev_at_p2_end);
    rep.total_forgotten = total_forgotten;

    let rate = |cnt: u64, at: u64| if at > 0 { cnt as f32 * 1000.0 / at as f32 } else { 0.0 };
    for p in 0..4 {
        rep.rate_shape[p] = rate(events[p][0], phase_at[p]);
        rep.rate_fire[p] = rate(events[p][1], phase_at[p]);
        rep.rate_bind[p] = rate(events[p][2], phase_at[p]);
        rep.rate_shelter[p] = rate(events[p][3], phase_at[p]);
    }
    rep
}

pub fn run_mill_layer3_suite(seeds: usize) -> Vec<MillLayer3Report> {
    let presets = [
        WorldPreset::TemperateValley,
        WorldPreset::LushRiver,
        WorldPreset::DenseWoods,
        WorldPreset::WindyCoast,
        WorldPreset::MixedFrontier,
    ];
    let n_seeds = seeds.max(1);
    let mut tasks = Vec::with_capacity(presets.len() * n_seeds * 2);
    for s in 0..n_seeds {
        for (pi, &preset) in presets.iter().enumerate() {
            let seed = 0x7700_3030_0001u64
                .wrapping_add((pi as u64).wrapping_mul(0x9e37_79b9))
                .wrapping_add((s as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9));
            tasks.push((s, pi, true, preset, seed));
            tasks.push((s, pi, false, preset, seed));
        }
    }
    let threads = 4.min(tasks.len().max(1));
    let chunk_size = (tasks.len() + threads - 1) / threads;
    let mut keyed = Vec::with_capacity(tasks.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = tasks
            .chunks(chunk_size)
            .map(|slice| {
                scope.spawn(move || {
                    let mut local = Vec::with_capacity(slice.len());
                    for &(s, pi, with_ruins, preset, seed) in slice {
                        local.push((
                            s,
                            pi,
                            !with_ruins,
                            run_mill_layer3_single(preset, seed, s, with_ruins),
                        ));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            keyed.extend(h.join().expect("mill3 worker panicked"));
        }
    });
    keyed.sort_unstable_by_key(|k| (k.0, k.1, k.2));
    keyed.into_iter().map(|(_, _, _, r)| r).collect()
}

pub fn mill3_reports_to_json(reports: &[MillLayer3Report]) -> String {
    let mut out = String::from("[\n");
    for (i, r) in reports.iter().enumerate() {
        out.push_str(&format!(
            "  {{\"preset\":\"{}\",\"seed\":{},\"seed_idx\":{},\"with_ruins\":{},\"p1_living\":{},\"p2_living\":{},\"p3e_living\":{},\"p3_living\":{},\"ruins_cleared\":{},\"ret_crush\":[{:.4},{:.4},{:.4},{:.4}],\"ret_fire\":[{:.4},{:.4},{:.4},{:.4}],\"ret_bind\":[{:.4},{:.4},{:.4},{:.4}],\"ret_shelter\":[{:.4},{:.4},{:.4},{:.4}],\"rate_shape\":[{:.3},{:.3},{:.3},{:.3}],\"rate_fire\":[{:.3},{:.3},{:.3},{:.3}],\"rate_bind\":[{:.3},{:.3},{:.3},{:.3}],\"rate_shelter\":[{:.3},{:.3},{:.3},{:.3}],\"p3_reverse_eng_ideas\":{},\"total_forgotten\":{}}}{}\n",
            r.preset,
            r.seed,
            r.seed_idx,
            r.with_ruins,
            r.p1_living,
            r.p2_living,
            r.p3e_living,
            r.p3_living,
            r.ruins_cleared,
            r.ret_crush[0], r.ret_crush[1], r.ret_crush[2], r.ret_crush[3],
            r.ret_fire[0], r.ret_fire[1], r.ret_fire[2], r.ret_fire[3],
            r.ret_bind[0], r.ret_bind[1], r.ret_bind[2], r.ret_bind[3],
            r.ret_shelter[0], r.ret_shelter[1], r.ret_shelter[2], r.ret_shelter[3],
            r.rate_shape[0], r.rate_shape[1], r.rate_shape[2], r.rate_shape[3],
            r.rate_fire[0], r.rate_fire[1], r.rate_fire[2], r.rate_fire[3],
            r.rate_bind[0], r.rate_bind[1], r.rate_bind[2], r.rate_bind[3],
            r.rate_shelter[0], r.rate_shelter[1], r.rate_shelter[2], r.rate_shelter[3],
            r.p3_reverse_eng_ideas,
            r.total_forgotten,
            if i + 1 == reports.len() { "" } else { "," }
        ));
    }
    out.push_str("]\n");
    out
}
