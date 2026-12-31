//! Layer 3 experiment runner: observational copying, artifact reverse-engineering,
//! cooperative physics, and matched-seed ablation controls across 10 varied worlds.

use crate::bridge::{build_audit_provenance, fill_perception, to_world_action};
use mind_core::{AuditProvenance, AutonomousMind, GrowingIdeaMind, Perception};
use std::time::Instant;
use world_core::scales::MAX_LIVING_BODIES;
use world_core::{DeathCause, Dna, World, WorldPreset};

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

#[derive(Clone, Debug, Default)]
pub struct Layer3WorldReport {
    pub preset: String,
    pub seed: u64,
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
    pub max_cultural_hops: u32,
    pub oldest_active_origin_gen: u32,
    pub total_forgotten: u64,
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
        .map(|_| Box::new(GrowingIdeaMind::new_for_body(0, 0, enable_social_copying)) as Box<dyn AutonomousMind>)
        .collect();
    let mut perceptions: Vec<Perception> = (0..MAX_LIVING_BODIES)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(32),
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
        minds[slot] = Box::new(GrowingIdeaMind::new_for_body(body_id, 0, enable_social_copying));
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
    let mut oldest_active_origin_gen = world.max_generation;
    let mut any_active_ancestor = false;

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
                oldest_active_origin_gen = oldest_active_origin_gen.min(tel.oldest_active_origin_gen);
            }
        }
    }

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
        max_cultural_hops: peak_cultural_hops,
        oldest_active_origin_gen: if any_active_ancestor {
            oldest_active_origin_gen
        } else {
            world.max_generation
        },
        total_forgotten,
    }
}

pub fn run_layer3_suite(worlds: usize) -> Vec<Layer3WorldReport> {
    let n = worlds.min(WorldPreset::ALL.len());
    let mut reports = Vec::with_capacity(n * Layer3Condition::ALL.len());
    for i in 0..n {
        let preset = WorldPreset::ALL[i];
        let seed = 0x3300_2026_0001u64.wrapping_add((i as u64).wrapping_mul(0x9e37_79b9));
        for cond in Layer3Condition::ALL {
            reports.push(run_layer3_world(preset, seed, cond, 24, 12_000));
        }
    }
    reports
}

pub fn layer3_reports_to_json(reports: &[Layer3WorldReport]) -> String {
    let mut out = String::from("[\n");
    for (idx, r) in reports.iter().enumerate() {
        out.push_str(&format!(
            "  {{\"preset\":\"{}\",\"seed\":{},\"condition\":\"{}\",\"final_living\":{},\"max_living\":{},\"max_generation\":{},\"total_births\":{},\"total_deaths\":{},\"deaths_starvation\":{},\"deaths_hypothermia\":{},\"deaths_injury\":{},\"deaths_old_age\":{},\"final_body_vec_len\":{},\"early_us_per_agent_tick\":{:.3},\"late_us_per_agent_tick\":{:.3},\"total_combined_force_hits\":{},\"total_large_fauna_coop_kills\":{},\"total_heavy_boulder_coop_moves\":{},\"total_copied_ideas\":{},\"total_reverse_eng_ideas\":{},\"final_ancestor_ideas_active\":{},\"final_ancestor_chunks_active\":{},\"max_cultural_hops\":{},\"oldest_active_origin_gen\":{},\"total_forgotten\":{}}}{}\n",
            r.preset,
            r.seed,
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
            r.max_cultural_hops,
            r.oldest_active_origin_gen,
            r.total_forgotten,
            if idx + 1 == reports.len() { "" } else { "," }
        ));
    }
    out.push_str("]\n");
    out
}
