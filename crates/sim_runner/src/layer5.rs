//! Layer 5 experiment runner: mutual dependency, physical transfer, auditory working memory,
//! and longer social credit assignment across 5 matched-seed conditions.

use crate::bridge::{build_audit_provenance, fill_perception, to_world_action};
use crate::layer4::compute_mutual_info_bits;
use mind_core::{
    Action, AuditProvenance, AutonomousMind, GrowingIdeaMind, MindConfig, Perception,
};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use world_core::scales::MAX_LIVING_BODIES;
use world_core::{DeathCause, Dna, MatterKind, World, WorldPreset};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer5Condition {
    Full,
    NoGive,
    NoSignals,
    NoFaceMemory,
    NoCombinedForce,
}

impl Layer5Condition {
    pub const ALL: [Layer5Condition; 5] = [
        Layer5Condition::Full,
        Layer5Condition::NoGive,
        Layer5Condition::NoSignals,
        Layer5Condition::NoFaceMemory,
        Layer5Condition::NoCombinedForce,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Layer5Condition::Full => "full",
            Layer5Condition::NoGive => "no_give",
            Layer5Condition::NoSignals => "no_signals",
            Layer5Condition::NoFaceMemory => "no_face_memory",
            Layer5Condition::NoCombinedForce => "no_combined_force",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Layer5WorldReport {
    pub preset: String,
    pub seed: u64,
    pub seed_idx: usize,
    pub condition: String,
    pub final_living: usize,
    pub max_living: usize,
    pub max_generation: u32,
    pub total_births: u64,
    pub deaths_starvation: u64,
    pub deaths_hypothermia: u64,
    pub deaths_injury: u64,
    pub deaths_old_age: u64,
    pub final_body_vec_len: usize,
    pub early_us_per_agent_tick: f64,
    pub late_us_per_agent_tick: f64,
    pub total_large_fauna_coop_kills: u64,
    pub total_heavy_boulder_coop_moves: u64,
    pub final_ancestor_chunks_active: usize,
    pub max_cultural_hops: u32,
    // Transfer & reciprocity metrics
    pub total_gives: u64,
    pub total_food_gives: u64,
    pub gives_to_distressed: u64,
    pub receiver_ate_within_5: u64,
    pub reciprocal_pairs: u64,
    // Face metrics
    pub mean_known_faces: f64,
    pub mean_pos_faces: f64,
    pub mean_neg_faces: f64,
    pub agent_strikes_total: u64,
    pub dist_pos_face_sum: f64,
    pub dist_pos_face_cnt: u64,
    pub dist_neg_face_sum: f64,
    pub dist_neg_face_cnt: u64,
    pub post_harm_dist_sum: f64,
    pub post_harm_dist_cnt: u64,
    pub pair_repeat_hits: u64,
    pub pair_repeat_total: u64,
    // Signal grounding & listener metrics (1-tick and 5-tick)
    pub signals_emitted_a: u64,
    pub signals_emitted_b: u64,
    pub signals_heard: u64,
    pub ctx_token_counts: [[u64; 2]; 4],
    pub speaker_mi_bits: f64,
    pub listener_a_approach: u64,
    pub listener_a_retreat: u64,
    pub listener_a_total: u64,
    pub listener_b_approach: u64,
    pub listener_b_retreat: u64,
    pub listener_b_total: u64,
    pub lis_a_d5_sum: f64,
    pub lis_a_d5_cnt: u64,
    pub lis_b_d5_sum: f64,
    pub lis_b_d5_cnt: u64,
    // Mark clustering metrics
    pub marks_made: u64,
    pub active_marked_end: u64,
    pub marked_near_useful_end: u64,
    pub unmarked_total_end: u64,
    pub unmarked_near_useful_end: u64,
}

#[inline]
fn agent_seed(world_seed: u64, tick: u64, slot_idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (slot_idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[inline]
fn speaker_context_bucket(p: &Perception) -> usize {
    if p.local_objects.iter().any(|o| o.is_fauna && o.mass >= 1.4) {
        0
    } else if p.local_objects.iter().any(|o| o.usable_nutrition() >= 0.08) {
        1
    } else if p.integrity < 0.70 || p.warmth < 0.45 {
        2
    } else {
        3
    }
}

pub fn run_layer5_world(
    preset: WorldPreset,
    seed: u64,
    seed_idx: usize,
    condition: Layer5Condition,
    n_founders: usize,
    total_ticks: u32,
) -> Layer5WorldReport {
    let config = MindConfig {
        enable_social_copying: true,
        enable_face_memory: condition != Layer5Condition::NoFaceMemory,
        enable_signals: condition != Layer5Condition::NoSignals,
        enable_marks: true,
        enable_give: condition != Layer5Condition::NoGive,
    };

    let mut world = World::new(48, 48, preset, seed);
    world.enable_reproduction = true;
    world.enable_combined_force = condition != Layer5Condition::NoCombinedForce;
    world.enable_signals = config.enable_signals;
    world.enable_marks = config.enable_marks;
    world.enable_give = config.enable_give;

    let mut minds: Vec<Box<dyn AutonomousMind>> = (0..MAX_LIVING_BODIES)
        .map(|_| Box::new(GrowingIdeaMind::new_with_config(0, 0, config)) as Box<dyn AutonomousMind>)
        .collect();
    let mut perceptions: Vec<Perception> = (0..MAX_LIVING_BODIES)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(48),
            nearby_agents: Vec::with_capacity(8),
            heard_signals: Vec::with_capacity(6),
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
        minds[slot] = Box::new(GrowingIdeaMind::new_with_config(body_id, 0, config));
        slot_was_alive[slot] = true;
    }
    world.rebuild_body_grid();

    let mut max_living = n_founders;
    let mut peak_cultural_hops = 0u32;
    let mut deaths_starvation = 0u64;
    let mut deaths_hypothermia = 0u64;
    let mut deaths_injury = 0u64;
    let mut deaths_old_age = 0u64;

    let mut early_secs = 0.0f64;
    let mut early_agent_ticks = 0u64;
    let mut late_secs = 0.0f64;
    let mut late_agent_ticks = 0u64;

    // Layer 5 transfer & reciprocity trackers
    let mut pending_food_rec: Vec<(u64, u32)> = Vec::new();
    let mut receiver_ate_within_5 = 0u64;
    let mut directed_gives: HashSet<(u64, u64)> = HashSet::new();

    // Face measurement trackers
    let mut agent_strikes_total = 0u64;
    let mut dist_pos_face_sum = 0.0f64;
    let mut dist_pos_face_cnt = 0u64;
    let mut dist_neg_face_sum = 0.0f64;
    let mut dist_neg_face_cnt = 0u64;
    let mut post_harm_pending: Vec<(u64, u64, u32)> = Vec::new();
    let mut post_harm_dist_sum = 0.0f64;
    let mut post_harm_dist_cnt = 0u64;
    let mut prev_closest_pair: HashMap<u64, u64> = HashMap::new();
    let mut pair_repeat_hits = 0u64;
    let mut pair_repeat_total = 0u64;
    let mut body_pos_by_id: HashMap<u64, (usize, usize)> = HashMap::with_capacity(MAX_LIVING_BODIES);

    // Signal grounding & 1-tick + 5-tick listener trackers
    let mut signals_emitted_a = 0u64;
    let mut signals_emitted_b = 0u64;
    let mut signals_heard = 0u64;
    let mut ctx_token_counts = [[0u64; 2]; 4];
    let mut pending_heard: Vec<(u64, u64, u8, u8)> = Vec::new();
    let mut pending_heard_d5: Vec<(u64, u64, u8, u8, u32)> = Vec::new();
    let mut listener_a_approach = 0u64;
    let mut listener_a_retreat = 0u64;
    let mut listener_a_total = 0u64;
    let mut listener_b_approach = 0u64;
    let mut listener_b_retreat = 0u64;
    let mut listener_b_total = 0u64;
    let mut lis_a_d5_sum = 0.0f64;
    let mut lis_a_d5_cnt = 0u64;
    let mut lis_b_d5_sum = 0.0f64;
    let mut lis_b_d5_cnt = 0u64;

    for t in 0..total_ticks {
        let in_early = (960..1920).contains(&t);
        let in_late = (10_080..11_040).contains(&t);
        let t_start = if in_early || in_late {
            Some(Instant::now())
        } else {
            None
        };

        // Prune expired pending food receipt entries.
        pending_food_rec.retain(|&(_, exp)| exp >= t);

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
            let bid = world.bodies[i].id;
            match act {
                Action::EmitSignal(tok, len) if config.enable_signals && len > 0 => {
                    let ctx = speaker_context_bucket(&perceptions[i]);
                    if tok[0] == 1 {
                        signals_emitted_a += 1;
                        ctx_token_counts[ctx][0] += 1;
                    } else if tok[0] == 2 {
                        signals_emitted_b += 1;
                        ctx_token_counts[ctx][1] += 1;
                    }
                }
                Action::ApplyForceAgent(_) => {
                    agent_strikes_total += 1;
                }
                Action::Eat(_) => {
                    if let Some(pos) = pending_food_rec
                        .iter()
                        .position(|&(rid, exp)| rid == bid && exp >= t)
                    {
                        receiver_ate_within_5 += 1;
                        pending_food_rec.swap_remove(pos);
                    }
                }
                _ => {}
            }
            world.bodies[i].last_visible_schema = minds[i].last_executed_template_u8();
            world.apply_agent_action(i, to_world_action(act));
        }
        if living_now == 0 {
            break;
        }
        max_living = max_living.max(living_now);

        world.finish_tick();

        // Harvest deaths before slot recycling.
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
                peak_cultural_hops = peak_cultural_hops.max(tel.max_cultural_hops);
                slot_was_alive[i] = false;
            }
        }

        // Install fresh blank minds for newborns.
        for ev in &world.births_this_tick {
            if slot_was_alive[ev.slot_idx] {
                let tel = minds[ev.slot_idx].telemetry();
                peak_cultural_hops = peak_cultural_hops.max(tel.max_cultural_hops);
            }
            minds[ev.slot_idx] = Box::new(GrowingIdeaMind::new_with_config(
                ev.body_id,
                ev.generation,
                config,
            ));
            perceptions[ev.slot_idx].local_objects.clear();
            perceptions[ev.slot_idx].nearby_agents.clear();
            perceptions[ev.slot_idx].heard_signals.clear();
            slot_was_alive[ev.slot_idx] = true;
            is_newborn[ev.slot_idx] = true;
        }

        let need_pos_map = !pending_heard.is_empty()
            || !pending_heard_d5.is_empty()
            || !post_harm_pending.is_empty()
            || (t % 20 == 0);
        if need_pos_map {
            body_pos_by_id.clear();
            for i in 0..n_slots_after {
                let b = &world.bodies[i];
                if b.alive {
                    body_pos_by_id.insert(b.id, (b.x, b.y));
                }
            }
        }

        // Evaluate 1-tick listener reactions from tick t-1 signals.
        if !pending_heard.is_empty() {
            for (listener_id, sender_id, tok, prev_dist) in pending_heard.drain(..) {
                if let (Some(&(lx, ly)), Some(&(sx, sy))) =
                    (body_pos_by_id.get(&listener_id), body_pos_by_id.get(&sender_id))
                {
                    let nd = lx.abs_diff(sx).max(ly.abs_diff(sy)) as u8;
                    if tok == 1 {
                        listener_a_total += 1;
                        if nd < prev_dist {
                            listener_a_approach += 1;
                        } else if nd > prev_dist {
                            listener_a_retreat += 1;
                        }
                    } else if tok == 2 {
                        listener_b_total += 1;
                        if nd < prev_dist {
                            listener_b_approach += 1;
                        } else if nd > prev_dist {
                            listener_b_retreat += 1;
                        }
                    }
                }
            }
        }

        // Evaluate 5-tick listener distance delta: d(t+5) - d(t).
        if !pending_heard_d5.is_empty() {
            let mut idx = 0usize;
            while idx < pending_heard_d5.len() {
                if pending_heard_d5[idx].4 <= t {
                    let (lid, sid, tok, prev_d, _) = pending_heard_d5.swap_remove(idx);
                    if let (Some(&(lx, ly)), Some(&(sx, sy))) =
                        (body_pos_by_id.get(&lid), body_pos_by_id.get(&sid))
                    {
                        let nd = lx.abs_diff(sx).max(ly.abs_diff(sy)) as f64;
                        let delta = nd - prev_d as f64;
                        if tok == 1 {
                            lis_a_d5_sum += delta;
                            lis_a_d5_cnt += 1;
                        } else if tok == 2 {
                            lis_b_d5_sum += delta;
                            lis_b_d5_cnt += 1;
                        }
                    }
                } else {
                    idx += 1;
                }
            }
        }

        // Evaluate 5-tick post-harm separation distance.
        if !post_harm_pending.is_empty() {
            let mut idx = 0usize;
            while idx < post_harm_pending.len() {
                if post_harm_pending[idx].2 <= t {
                    let (vid, aid, _) = post_harm_pending.swap_remove(idx);
                    if let (Some(&(vx, vy)), Some(&(ax, ay))) =
                        (body_pos_by_id.get(&vid), body_pos_by_id.get(&aid))
                    {
                        post_harm_dist_sum += vx.abs_diff(ax).max(vy.abs_diff(ay)) as f64;
                        post_harm_dist_cnt += 1;
                    }
                } else {
                    idx += 1;
                }
            }
        }

        // Post-tick perception + outcome learning + transfer/signal/harm sampling.
        for i in 0..n_slots_after {
            if !world.bodies[i].alive {
                continue;
            }
            fill_perception(&world, i, &empty_snapshot, &mut perceptions[i]);
            if !is_newborn[i] {
                minds[i].observe_outcome(&perceptions[i]);
            }
            let b_id = world.bodies[i].id;
            if world.bodies[i].last_harmed_by != 0 {
                post_harm_pending.push((b_id, world.bodies[i].last_harmed_by, t + 5));
            }
            if world.bodies[i].last_received_from != 0 {
                directed_gives.insert((world.bodies[i].last_received_from, b_id));
                if world.bodies[i].last_received_nutr >= 0.06 {
                    pending_food_rec.push((b_id, t + 5));
                }
            }
            if let Some(sig) = perceptions[i].heard_signals.first() {
                signals_heard += 1;
                let sd = sig.dx.unsigned_abs().max(sig.dy.unsigned_abs());
                if sd >= 2 && sd <= 7 && (sig.token == 1 || sig.token == 2) {
                    pending_heard.push((b_id, sig.sender_id, sig.token, sd));
                    pending_heard_d5.push((b_id, sig.sender_id, sig.token, sd, t + 5));
                }
            }
        }

        // Periodic face-distance and dyad persistence sampling every 20 ticks.
        if t % 20 == 0 {
            let mut next_closest: HashMap<u64, u64> = HashMap::new();
            for i in 0..n_slots_after {
                if !world.bodies[i].alive {
                    continue;
                }
                let bid = world.bodies[i].id;
                let mut closest_near: Option<(u8, u64)> = None;
                for a in &perceptions[i].nearby_agents {
                    let d = a.dx.unsigned_abs().max(a.dy.unsigned_abs());
                    if d <= 2 && closest_near.map(|(bd, _)| d < bd).unwrap_or(true) {
                        closest_near = Some((d, a.entity_id));
                    }
                    if let Some(val) = minds[i].audit_face_valence(a.entity_id) {
                        if val > 0.04 {
                            dist_pos_face_sum += d as f64;
                            dist_pos_face_cnt += 1;
                        } else if val < -0.05 {
                            dist_neg_face_sum += d as f64;
                            dist_neg_face_cnt += 1;
                        }
                    }
                }
                if let Some((_, nid)) = closest_near {
                    next_closest.insert(bid, nid);
                    if let Some(&prev_nid) = prev_closest_pair.get(&bid) {
                        pair_repeat_total += 1;
                        if prev_nid == nid {
                            pair_repeat_hits += 1;
                        }
                    }
                }
            }
            prev_closest_pair = next_closest;
        }

        // Social copying & artifact reverse-engineering.
        for i in 0..n_slots_after {
            if !world.bodies[i].alive {
                continue;
            }
            build_audit_provenance(&perceptions[i], &minds, &mut audit_buf);
            minds[i].observe_social(
                &perceptions[i],
                agent_seed(seed ^ 0x55aa55aa, t as u64, i),
                &audit_buf,
            );
        }

        if let Some(ts) = t_start {
            let dt = ts.elapsed().as_secs_f64();
            if in_early {
                early_secs += dt;
                early_agent_ticks += living_now as u64;
            } else {
                late_secs += dt;
                late_agent_ticks += living_now as u64;
            }
        }
    }

    // Count unordered reciprocal transfer pairs.
    let mut reciprocal_pairs = 0u64;
    for &(a, b) in &directed_gives {
        if a < b && directed_gives.contains(&(b, a)) {
            reciprocal_pairs += 1;
        }
    }

    // Final alive snapshots.
    let mut final_living = 0usize;
    let mut known_sum = 0usize;
    let mut pos_sum = 0usize;
    let mut neg_sum = 0usize;
    let mut final_ancestor_chunks_active = 0usize;
    for i in 0..world.bodies.len() {
        if world.bodies[i].alive {
            final_living += 1;
            let tel = minds[i].telemetry();
            known_sum += tel.known_faces;
            pos_sum += tel.positive_faces;
            neg_sum += tel.negative_faces;
            final_ancestor_chunks_active += tel.ancestor_chunks_active;
            peak_cultural_hops = peak_cultural_hops.max(tel.max_cultural_hops);
        }
    }
    let denom = final_living.max(1) as f64;

    // Mark clustering audit at tick end.
    let mut useful_sites: Vec<(usize, usize)> = Vec::new();
    for obj in &world.objects {
        if !obj.alive || obj.carried_by.is_some() {
            continue;
        }
        let is_useful = obj.props.usable_nutrition() >= 0.45
            || obj.props.temperature >= 0.65
            || (obj.is_placed
                && obj.props.mass >= 0.35
                && obj.props.hardness >= 0.5
                && obj.props.durability >= 0.4);
        if is_useful {
            useful_sites.push((obj.x, obj.y));
        }
    }
    let near_useful = |ox: usize, oy: usize| -> bool {
        useful_sites
            .iter()
            .any(|&(ux, uy)| ux.abs_diff(ox) <= 1 && uy.abs_diff(oy) <= 1)
    };
    let mut active_marked_end = 0u64;
    let mut marked_near_useful_end = 0u64;
    let mut unmarked_total_end = 0u64;
    let mut unmarked_near_useful_end = 0u64;
    for obj in &world.objects {
        if !obj.alive
            || obj.carried_by.is_some()
            || obj.kind == MatterKind::LivingPlant
            || obj.kind == MatterKind::Fauna
        {
            continue;
        }
        if obj.marks.len > 0 && obj.marks.clarity >= 0.15 {
            active_marked_end += 1;
            if near_useful(obj.x, obj.y) {
                marked_near_useful_end += 1;
            }
        } else if obj.props.durability >= 0.25 {
            unmarked_total_end += 1;
            if near_useful(obj.x, obj.y) {
                unmarked_near_useful_end += 1;
            }
        }
    }

    let early_us = if early_agent_ticks > 0 {
        (early_secs * 1e6) / early_agent_ticks as f64
    } else {
        0.0
    };
    let late_us = if late_agent_ticks > 0 {
        (late_secs * 1e6) / late_agent_ticks as f64
    } else {
        0.0
    };

    Layer5WorldReport {
        preset: preset.name().to_string(),
        seed,
        seed_idx,
        condition: condition.name().to_string(),
        final_living,
        max_living,
        max_generation: world.max_generation,
        total_births: world.total_births,
        deaths_starvation,
        deaths_hypothermia,
        deaths_injury,
        deaths_old_age,
        final_body_vec_len: world.bodies.len(),
        early_us_per_agent_tick: early_us,
        late_us_per_agent_tick: late_us,
        total_large_fauna_coop_kills: world.total_large_fauna_coop_kills,
        total_heavy_boulder_coop_moves: world.total_heavy_boulder_coop_moves,
        final_ancestor_chunks_active,
        max_cultural_hops: peak_cultural_hops,
        total_gives: world.total_gives,
        total_food_gives: world.total_food_gives,
        gives_to_distressed: world.total_give_to_distressed,
        receiver_ate_within_5,
        reciprocal_pairs,
        mean_known_faces: known_sum as f64 / denom,
        mean_pos_faces: pos_sum as f64 / denom,
        mean_neg_faces: neg_sum as f64 / denom,
        agent_strikes_total,
        dist_pos_face_sum,
        dist_pos_face_cnt,
        dist_neg_face_sum,
        dist_neg_face_cnt,
        post_harm_dist_sum,
        post_harm_dist_cnt,
        pair_repeat_hits,
        pair_repeat_total,
        signals_emitted_a,
        signals_emitted_b,
        signals_heard,
        ctx_token_counts,
        speaker_mi_bits: compute_mutual_info_bits(&ctx_token_counts),
        listener_a_approach,
        listener_a_retreat,
        listener_a_total,
        listener_b_approach,
        listener_b_retreat,
        listener_b_total,
        lis_a_d5_sum,
        lis_a_d5_cnt,
        lis_b_d5_sum,
        lis_b_d5_cnt,
        marks_made: world.total_marks_made,
        active_marked_end,
        marked_near_useful_end,
        unmarked_total_end,
        unmarked_near_useful_end,
    }
}

pub fn run_layer5_suite(n_worlds: usize, n_seeds: usize) -> Vec<Layer5WorldReport> {
    let presets = &WorldPreset::ALL[..n_worlds.min(WorldPreset::ALL.len())];
    let mut jobs: Vec<(usize, WorldPreset, usize, u64, Layer5Condition)> = Vec::new();
    let mut job_idx = 0usize;
    for s_idx in 0..n_seeds {
        for (wi, &preset) in presets.iter().enumerate() {
            let base_seed = 0x51a5_2026_0000_0000u64
                .wrapping_add((s_idx as u64).wrapping_mul(100_003))
                .wrapping_add((wi as u64).wrapping_mul(1_009));
            for cond in Layer5Condition::ALL {
                jobs.push((job_idx, preset, s_idx, base_seed, cond));
                job_idx += 1;
            }
        }
    }

    let n_threads = 4usize.min(jobs.len().max(1));
    let chunk_size = (jobs.len() + n_threads - 1) / n_threads;
    let mut collected: Vec<(usize, Layer5WorldReport)> = Vec::with_capacity(jobs.len());
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in jobs.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity(chunk.len());
                for &(ji, preset, s_idx, base_seed, cond) in chunk {
                    local.push((ji, run_layer5_world(preset, base_seed, s_idx, cond, 24, 12_000)));
                }
                local
            }));
        }
        for h in handles {
            collected.extend(h.join().expect("layer5 worker panicked"));
        }
    });
    collected.sort_by_key(|(ji, _)| *ji);
    collected.into_iter().map(|(_, r)| r).collect()
}

pub fn layer5_reports_to_json(reports: &[Layer5WorldReport]) -> String {
    let mut out = String::from("[\n");
    for (idx, r) in reports.iter().enumerate() {
        let comma = if idx + 1 < reports.len() { "," } else { "" };
        let pair_rate = if r.pair_repeat_total > 0 {
            r.pair_repeat_hits as f64 / r.pair_repeat_total as f64
        } else {
            0.0
        };
        let post_harm = if r.post_harm_dist_cnt > 0 {
            r.post_harm_dist_sum / r.post_harm_dist_cnt as f64
        } else {
            0.0
        };
        out.push_str(&format!(
            "  {{\"preset\":\"{}\",\"seed\":{},\"seed_idx\":{},\"condition\":\"{}\",\"final_living\":{},\"max_living\":{},\"max_generation\":{},\"total_births\":{},\"deaths_starvation\":{},\"deaths_hypothermia\":{},\"deaths_injury\":{},\"deaths_old_age\":{},\"final_body_vec_len\":{},\"early_us\":{:.3},\"late_us\":{:.3},\"coop_fauna\":{},\"coop_boulder\":{},\"anc_chunks\":{},\"max_hops\":{},\"gives\":{},\"food_gives\":{},\"distressed_gives\":{},\"ate_within_5\":{},\"reciprocal_pairs\":{},\"known_faces\":{:.2},\"pos_faces\":{:.2},\"neg_faces\":{:.2},\"strikes\":{},\"post_harm_d5\":{:.3},\"pair_repeat\":{:.4},\"sig_a\":{},\"sig_b\":{},\"sig_heard\":{},\"speaker_mi_bits\":{:.5},\"lis_a_app\":{},\"lis_a_ret\":{},\"lis_a_tot\":{},\"lis_b_app\":{},\"lis_b_ret\":{},\"lis_b_tot\":{},\"lis_a_d5_sum\":{:.3},\"lis_a_d5_cnt\":{},\"lis_b_d5_sum\":{:.3},\"lis_b_d5_cnt\":{},\"marks_made\":{},\"active_marked_end\":{},\"marked_near_useful_end\":{},\"unmarked_total_end\":{},\"unmarked_near_useful_end\":{}}}{}\n",
            r.preset,
            r.seed,
            r.seed_idx,
            r.condition,
            r.final_living,
            r.max_living,
            r.max_generation,
            r.total_births,
            r.deaths_starvation,
            r.deaths_hypothermia,
            r.deaths_injury,
            r.deaths_old_age,
            r.final_body_vec_len,
            r.early_us_per_agent_tick,
            r.late_us_per_agent_tick,
            r.total_large_fauna_coop_kills,
            r.total_heavy_boulder_coop_moves,
            r.final_ancestor_chunks_active,
            r.max_cultural_hops,
            r.total_gives,
            r.total_food_gives,
            r.gives_to_distressed,
            r.receiver_ate_within_5,
            r.reciprocal_pairs,
            r.mean_known_faces,
            r.mean_pos_faces,
            r.mean_neg_faces,
            r.agent_strikes_total,
            post_harm,
            pair_rate,
            r.signals_emitted_a,
            r.signals_emitted_b,
            r.signals_heard,
            r.speaker_mi_bits,
            r.listener_a_approach,
            r.listener_a_retreat,
            r.listener_a_total,
            r.listener_b_approach,
            r.listener_b_retreat,
            r.listener_b_total,
            r.lis_a_d5_sum,
            r.lis_a_d5_cnt,
            r.lis_b_d5_sum,
            r.lis_b_d5_cnt,
            r.marks_made,
            r.active_marked_end,
            r.marked_near_useful_end,
            r.unmarked_total_end,
            r.unmarked_near_useful_end,
            comma
        ));
    }
    out.push_str("]\n");
    out
}
