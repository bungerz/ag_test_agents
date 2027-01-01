//! Deterministic JSON replay exporter for the standalone Macro-Human v2 viewer.
//! Runs genuine `World`, `MacroArenaEnv`, and `AlienChemistryEnv` episodes with `MacroHumanMind`
//! and writes compact snapshots (zero simulation logic duplicated in JS).

use env_v2::{AlienChemistryEnv, AlienRegime, MacroArenaEnv, WildernessAdapter, MAX_ARENA_POP};
use mind_core::v2::{MacroHumanMind, UniversalMind, UniversalObservation, ENTITY_FEAT_DIM};
use std::fmt::Write;
use std::fs;
use world_core::scales::{MAX_LIVING_BODIES, YEAR_TICKS};
use world_core::{Dna, MatterKind, World, WorldPreset};

#[inline]
fn agent_seed(world_seed: u64, tick: u64, idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn push_salience(buf: &mut String, w: &[f32; ENTITY_FEAT_DIM]) {
    buf.push('[');
    for (k, &v) in w.iter().enumerate() {
        if k > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{:.2}", v);
    }
    buf.push(']');
}

fn push_faces(buf: &mut String, faces: &[(u64, f32)]) {
    buf.push('[');
    for (k, &(id, val)) in faces.iter().take(6).enumerate() {
        if k > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "[{},{:.2}]", id, val);
    }
    buf.push(']');
}

fn export_wilderness_replay(out: &mut String) {
    let seed = 0x51de_2027_0001u64;
    let mut world = World::new(48, 48, WorldPreset::TemperateValley, seed);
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
    let mut faces_buf: Vec<(u64, f32)> = Vec::with_capacity(16);

    for _ in 0..16 {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(15) as i32 - 7)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(15) as i32 - 7)
            .clamp(0, world.height as i32 - 1) as usize;
        world.spawn_body(x, y, dna, true);
    }

    out.push_str("{\"w\":48,\"h\":48,\"frames\":[");
    let mut first_frame = true;

    for t in 0..2400u64 {
        world.begin_tick();
        let blen = world.bodies.len();
        let mut living = 0usize;
        for i in 0..blen {
            if !world.bodies[i].alive {
                continue;
            }
            living += 1;
            WildernessAdapter::fill_observation(&world, i, &mut obs[i]);
            let c = minds[i].decide(&obs[i], agent_seed(seed, t, i));
            let (wact, _) = WildernessAdapter::to_world_action(&obs[i], c);
            WildernessAdapter::let_it_be_seen(&mut world, i, &obs[i], c);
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
        for i in 0..world.bodies.len().min(MAX_LIVING_BODIES) {
            if born[i] || !world.bodies[i].alive {
                continue;
            }
            WildernessAdapter::fill_outcome_observation(&world, i, &mut obs[i]);
            minds[i].observe_outcome(&obs[i]);
        }

        if t % 16 == 0 {
            if !first_frame {
                out.push(',');
            }
            first_frame = false;
            let season = ((world.tick % YEAR_TICKS as u64) as f32) / YEAR_TICKS as f32;
            let amb_t = world.tiles[cy * world.width + cx].temp;
            let _ = write!(out, "{{\"t\":{},\"s\":{:.2},\"temp\":{:.2},\"p\":[", t, season, amb_t);
            let mut np = 0usize;
            let mut first_o = true;
            // Compact sample of plants, food items, and active fires (up to 90 total for crisp rendering).
            for obj in &world.objects {
                if !obj.alive || np >= 90 {
                    continue;
                }
                let kind_code = if obj.props.temperature > 0.72 {
                    3u8 // fire / hot
                } else if obj.kind == MatterKind::LivingPlant {
                    0u8
                } else if obj.props.usable_nutrition() > 0.18 {
                    1u8
                } else if obj.kind == MatterKind::Fauna {
                    2u8
                } else {
                    continue;
                };
                if !first_o {
                    out.push(',');
                }
                first_o = false;
                let _ = write!(out, "[{},{},{}]", obj.x, obj.y, kind_code);
                np += 1;
            }
            out.push_str("],\"a\":[");
            let mut first_a = true;
            for i in 0..world.bodies.len().min(MAX_LIVING_BODIES) {
                let b = &world.bodies[i];
                if !b.alive {
                    continue;
                }
                let tel = minds[i].telemetry();
                let htot = (tel.habit_fires + tel.deliberate_fires).max(1) as f32;
                let hr = tel.habit_fires as f32 / htot;
                minds[i].audit_faces(&mut faces_buf);
                if !first_a {
                    out.push(',');
                }
                first_a = false;
                let _ = write!(
                    out,
                    "{{\"id\":{},\"x\":{},\"y\":{},\"g\":{},\"p\":{},\"e\":{:.2},\"w\":{:.2},\"i\":{:.2},\"c\":{},\"v\":{},\"cn\":{},\"hb\":{},\"hr\":{:.2},\"sr\":{:.2},\"sal\":",
                    b.id,
                    b.x,
                    b.y,
                    b.generation,
                    b.parent_ids[0],
                    b.energy,
                    b.warmth,
                    b.integrity,
                    if b.carrying.is_some() { 1 } else { 0 },
                    if b.last_visible_schema == 255 { -1 } else { b.last_visible_schema as i32 },
                    tel.concepts_active,
                    tel.habits_active,
                    hr,
                    tel.surprise_ema,
                );
                push_salience(out, minds[i].salience_weights());
                out.push_str(",\"f\":");
                push_faces(out, &faces_buf);
                out.push('}');
            }
            out.push_str("]}");
        }
    }
    out.push_str("]}");
}

fn export_arena_replay(out: &mut String) {
    let seed = 0x51de_2027_0002u64;
    let mut env = MacroArenaEnv::new(16, seed);
    env.enable_reproduction = true;
    let mut minds: Vec<MacroHumanMind> = (0..MAX_ARENA_POP)
        .map(|_| MacroHumanMind::new())
        .collect();
    let mut obs: Vec<UniversalObservation> = (0..MAX_ARENA_POP)
        .map(|_| UniversalObservation {
            entities: Vec::with_capacity(10),
            options: Vec::with_capacity(28),
            ..Default::default()
        })
        .collect();
    let mut born = [false; MAX_ARENA_POP];
    let mut faces_buf: Vec<(u64, f32)> = Vec::with_capacity(16);
    let mut lineage: Vec<(u64, u64, u64, u32)> = Vec::new();
    for ag in &env.agents {
        lineage.push((0, ag.id, 0, 0));
    }

    out.push_str("{\"frames\":[");
    let mut first_frame = true;
    let mut prev_coop = 0u64;

    for t in 0..1200u64 {
        env.begin_tick();
        let mut living = 0usize;
        for i in 0..env.agents.len() {
            if !env.agents[i].alive {
                continue;
            }
            living += 1;
            env.fill_observation(i, &mut obs[i]);
            let c = minds[i].decide(&obs[i], agent_seed(seed, t, i));
            env.apply_action(i, &obs[i], c);
        }
        if living == 0 {
            break;
        }
        env.finish_tick();
        born.fill(false);
        for ev in &env.births_this_tick {
            born[ev.slot_idx] = true;
            minds[ev.slot_idx] = MacroHumanMind::new();
            lineage.push((t, ev.child_id, ev.parent_id, ev.generation));
        }
        for i in 0..env.agents.len() {
            if born[i] || !env.agents[i].alive {
                continue;
            }
            env.fill_observation(i, &mut obs[i]);
            minds[i].observe_outcome(&obs[i]);
        }

        if t % 8 == 0 {
            let coop_delta = env.stats.coop_extractions.saturating_sub(prev_coop);
            prev_coop = env.stats.coop_extractions;
            if !first_frame {
                out.push(',');
            }
            first_frame = false;
            let _ = write!(
                out,
                "{{\"t\":{},\"cw\":{},\"cs\":{:.2},\"fs\":{:.2},\"cd\":{},\"ct\":{},\"g\":{},\"st\":{},\"a\":[",
                t,
                if env.is_cold_wave() { 1 } else { 0 },
                env.commons_stock,
                env.frontier_stock,
                coop_delta,
                env.stats.coop_extractions,
                env.stats.total_gives,
                env.stats.total_strikes,
            );
            let mut first_a = true;
            for i in 0..env.agents.len() {
                let ag = &env.agents[i];
                if !ag.alive {
                    continue;
                }
                let tel = minds[i].telemetry();
                let htot = (tel.habit_fires + tel.deliberate_fires).max(1) as f32;
                let hr = tel.habit_fires as f32 / htot;
                minds[i].audit_faces(&mut faces_buf);
                if !first_a {
                    out.push(',');
                }
                first_a = false;
                let _ = write!(
                    out,
                    "{{\"id\":{},\"l\":{},\"g\":{},\"p\":{},\"e\":{:.2},\"w\":{:.2},\"i\":{:.2},\"c\":{},\"v\":{},\"hb\":{},\"hr\":{:.2},\"sr\":{:.2},\"sal\":",
                    ag.id,
                    ag.loc,
                    ag.generation,
                    ag.parent_id,
                    ag.energy,
                    ag.warmth,
                    ag.integrity,
                    ag.carrying_food,
                    if ag.last_verb == 255 { -1 } else { ag.last_verb as i32 },
                    tel.habits_active,
                    hr,
                    tel.surprise_ema,
                );
                push_salience(out, minds[i].salience_weights());
                out.push_str(",\"f\":");
                push_faces(out, &faces_buf);
                out.push('}');
            }
            out.push_str("]}");
        }
    }

    out.push_str("],\"lineage\":[");
    for (k, &(t, id, pid, g)) in lineage.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        let _ = write!(out, "[{},{},{},{}]", t, id, pid, g);
    }
    out.push_str("]}");
}

fn export_migration_series(out: &mut String) {
    let seed = 0x51de_2027_0003u64;
    let n = 16usize;
    let mut env_a = AlienChemistryEnv::new(n, AlienRegime::RegimeA, seed);
    env_a.keep_alive_floor = true;
    let mut adults: Vec<MacroHumanMind> = (0..n).map(|_| MacroHumanMind::new()).collect();
    let mut obs = UniversalObservation::default();
    let mut prev_h = vec![0u64; n];
    let mut prev_d = vec![0u64; n];

    out.push('[');
    let mut first = true;

    for t in 0..400u64 {
        for i in 0..n {
            env_a.fill_observation(i, &mut obs);
            let c = adults[i].decide(&obs, agent_seed(seed, t, i));
            let opt = obs.options[c];
            env_a.apply_action(i, opt);
        }
        env_a.step_end();
        for i in 0..n {
            env_a.fill_observation(i, &mut obs);
            adults[i].observe_outcome(&obs);
        }
        if t % 10 == 9 {
            let mut s_sum = 0.0f64;
            let mut dh = 0u64;
            let mut dd = 0u64;
            for i in 0..n {
                let tel = adults[i].telemetry();
                s_sum += tel.surprise_ema as f64;
                dh += tel.habit_fires.saturating_sub(prev_h[i]);
                dd += tel.deliberate_fires.saturating_sub(prev_d[i]);
                prev_h[i] = tel.habit_fires;
                prev_d[i] = tel.deliberate_fires;
            }
            let hr = if dh + dd > 0 { dh as f64 / (dh + dd) as f64 } else { 0.0 };
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(
                out,
                "{{\"t\":{},\"ph\":\"A\",\"as\":{:.3},\"ah\":{:.3},\"an\":0,\"nn\":0}}",
                t + 1,
                s_sum / n as f64,
                hr
            );
        }
    }

    // Migrate adults + fresh newborns into inverted Regime B!
    let mut env_b = AlienChemistryEnv::new(n * 2, AlienRegime::RegimeB, seed ^ 0x5555);
    env_b.keep_alive_floor = true;
    for i in 0..n {
        env_b.agents[i].age_ticks = 780;
    }
    let mut newborns: Vec<MacroHumanMind> = (0..n).map(|_| MacroHumanMind::new()).collect();
    for i in 0..n {
        let tel = adults[i].telemetry();
        prev_h[i] = tel.habit_fires;
        prev_d[i] = tel.deliberate_fires;
    }

    for t in 0..450u64 {
        for i in 0..n {
            env_b.fill_observation(i, &mut obs);
            let c = adults[i].decide(&obs, agent_seed(seed ^ 0x9999, t, i));
            let opt = obs.options[c];
            env_b.apply_action(i, opt);
        }
        for i in 0..n {
            env_b.fill_observation(n + i, &mut obs);
            let c = newborns[i].decide(&obs, agent_seed(seed ^ 0x9999, t, i));
            let opt = obs.options[c];
            env_b.apply_action(n + i, opt);
        }
        env_b.step_end();
        for i in 0..n {
            env_b.fill_observation(i, &mut obs);
            adults[i].observe_outcome(&obs);
        }
        for i in 0..n {
            env_b.fill_observation(n + i, &mut obs);
            newborns[i].observe_outcome(&obs);
        }
        if t % 10 == 9 {
            let mut s_sum = 0.0f64;
            let mut dh = 0u64;
            let mut dd = 0u64;
            let mut a_net = 0i64;
            let mut n_net = 0i64;
            for i in 0..n {
                let tel = adults[i].telemetry();
                s_sum += tel.surprise_ema as f64;
                dh += tel.habit_fires.saturating_sub(prev_h[i]);
                dd += tel.deliberate_fires.saturating_sub(prev_d[i]);
                prev_h[i] = tel.habit_fires;
                prev_d[i] = tel.deliberate_fires;
                a_net += env_b.agents[i].total_nourish_hits as i64
                    - env_b.agents[i].total_toxic_hits as i64;
                n_net += env_b.agents[n + i].total_nourish_hits as i64
                    - env_b.agents[n + i].total_toxic_hits as i64;
            }
            let hr = if dh + dd > 0 { dh as f64 / (dh + dd) as f64 } else { 0.0 };
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(
                out,
                "{{\"t\":{},\"ph\":\"B\",\"as\":{:.3},\"ah\":{:.3},\"an\":{:.2},\"nn\":{:.2}}}",
                400 + t + 1,
                s_sum / n as f64,
                hr,
                a_net as f64 / n as f64,
                n_net as f64 / n as f64
            );
        }
    }
    out.push(']');
}

/// Runs deterministic Wilderness (2400t), MacroArena, Migration A->B, and Cultural Divergence
/// simulations and writes compact JSON for `v2_replay_viewer.html`.
pub fn export_v2_replay(path: &str) {
    let mut buf = String::with_capacity(327_680);
    buf.push_str("{\"wilderness\":");
    export_wilderness_replay(&mut buf);
    buf.push_str(",\"arena\":");
    export_arena_replay(&mut buf);
    buf.push_str(",\"migration\":");
    export_migration_series(&mut buf);
    let cul = crate::v2_culture::run_v2_culture_suite(0, 1)[0];
    let _ = write!(
        buf,
        ",\"culture\":{{\"biome_a\":\"{}\",\"biome_b\":\"{}\",\"between_jsd\":{:.5},\"within_jsd\":{:.5},\"between_sal_dist\":{:.5},\"within_sal_dist\":{:.5},\"migrant_pre_surp\":{:.3},\"migrant_peak_surp\":{:.3},\"native_peak_surp\":{:.3},\"contact_early_jsd\":{:.5},\"contact_late_jsd\":{:.5}}}",
        "cold_steppe",
        "lush_river",
        cul.between_verb_jsd,
        cul.within_control_verb_jsd,
        cul.between_salience_cos_dist,
        cul.within_control_salience_cos_dist,
        cul.pre_mig_migrant_surprise,
        cul.post_contact_migrant_peak_surprise,
        cul.post_contact_native_peak_surprise,
        cul.contact_early_jsd,
        cul.contact_late_jsd,
    );
    buf.push('}');
    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    fs::write(path, &buf).expect("failed to write replay JSON");
    println!("Exported v2 replay JSON ({} bytes) to {}", buf.len(), path);
}
