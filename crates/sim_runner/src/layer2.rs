//! Layer 2 multi-generation experiment runner and 3-phase Mill Principle resource-shift test.

use crate::bridge::{fill_perception, to_world_action};
use crate::doings::Wilderness;
use crate::runner::MindKind;
use mind_core::{ActionTemplate, AutonomousMind, Perception};
use std::time::Instant;
use world_core::scales::MAX_LIVING_BODIES;
use world_core::{Dna, World, WorldPreset};

#[derive(Clone, Debug, Default)]
pub struct Layer2WorldReport {
    pub preset: String,
    pub seed: u64,
    pub mind: String,
    pub ticks_run: u32,
    pub initial_pop: usize,
    pub final_living: usize,
    pub min_living: usize,
    pub max_living: usize,
    pub mean_living: f32,
    pub total_births: u64,
    pub total_deaths: u64,
    pub max_generation: u32,
    pub mean_final_generation: f32,
    pub hit_pop_cap: bool,
    pub early_us_per_agent_tick: f64,
    pub late_us_per_agent_tick: f64,
    pub final_body_vec_len: usize,
    pub gen0_cold_tol: f32,
    pub final_cold_tol: f32,
    pub gen0_metab: f32,
    pub final_metab: f32,
    pub gen0_curiosity: f32,
    pub final_curiosity: f32,
    pub gen0_frame: f32,
    pub final_frame: f32,
    pub mean_final_strength: f32,
    pub mean_final_cold_acclimation: f32,
    pub mean_childhood_malnutrition: f32,
    pub total_forgotten_across_lives: u64,
    pub mean_final_ideas: f32,
    pub mean_final_chunks: f32,
    pub final_objects: usize,
    pub final_plants: usize,
    pub final_edible_items: usize,
}

#[derive(Clone, Debug, Default)]
pub struct MillPhaseReport {
    pub preset: String,
    pub seed: u64,
    pub p1_living: usize,
    pub p2_living: usize,
    pub p3_living: usize,
    pub p1_crush_idea_frac: f32,
    pub p2_crush_idea_frac: f32,
    pub p3_crush_idea_frac: f32,
    pub p1_fire_idea_frac: f32,
    pub p2_fire_idea_frac: f32,
    pub p3_fire_idea_frac: f32,
    pub p1_shape_per_1k: f32,
    pub p2_shape_per_1k: f32,
    pub p3_shape_per_1k: f32,
    pub p1_fire_per_1k: f32,
    pub p2_fire_per_1k: f32,
    pub p3_fire_per_1k: f32,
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

/// A land where children can be born, settled by adults of mixed ages near its middle.
pub fn settle_founders(preset: WorldPreset, seed: u64, n_founders: usize) -> World {
    let mut world = World::new(48, 48, preset, seed);
    world.enable_reproduction = true;
    let cx = world.width / 2;
    let cy = world.height / 2;
    for _ in 0..n_founders {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.height as i32 - 1) as usize;
        let slot = world.spawn_body(x, y, dna, true);
        let max_life = world.bodies[slot].max_lifespan;
        let min_age = world_core::scales::REPRO_MIN_AGE;
        let max_age = ((max_life as usize) * 45 / 100).max(min_age as usize + 1);
        world.bodies[slot].age_ticks =
            min_age + world.rng.next_range_usize(max_age - min_age as usize) as u32;
        world.bodies[slot].repro_cooldown =
            world.rng.next_range_usize(world_core::scales::REPRO_COOLDOWN_TICKS as usize) as u32;
    }
    world
}

pub fn run_layer2_world(
    preset: WorldPreset,
    seed: u64,
    mind_kind: MindKind,
    n_founders: usize,
    total_ticks: u32,
) -> Layer2WorldReport {
    let mut land = Wilderness::new(settle_founders(preset, seed, n_founders));
    live_in(&mut land, preset, seed, mind_kind, n_founders, total_ticks)
}

/// Phase 1 minds live in `land` for up to `total_ticks`.
pub fn live_in(
    land: &mut Wilderness,
    preset: WorldPreset,
    seed: u64,
    mind_kind: MindKind,
    n_founders: usize,
    total_ticks: u32,
) -> Layer2WorldReport {
    let Wilderness { world, doings } = land;

    let mut minds: Vec<Box<dyn AutonomousMind>> = (0..MAX_LIVING_BODIES)
        .map(|_| mind_kind.make())
        .collect();
    let mut perceptions: Vec<Perception> = (0..MAX_LIVING_BODIES)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(32),
            nearby_agents: Vec::with_capacity(16),
            ..Default::default()
        })
        .collect();
    let mut slot_was_alive = vec![false; MAX_LIVING_BODIES];
    let mut body_snapshot: Vec<(usize, usize, bool)> = vec![(0, 0, false); MAX_LIVING_BODIES];

    let mut g0_cold = 0.0f32;
    let mut g0_metab = 0.0f32;
    let mut g0_cur = 0.0f32;
    let mut g0_frame = 0.0f32;
    for (slot, b) in world.bodies.iter().enumerate() {
        g0_cold += b.dna.cold_tolerance;
        g0_metab += b.dna.metabolism_rate;
        g0_cur += b.dna.curiosity_sens;
        g0_frame += b.dna.base_frame;
        slot_was_alive[slot] = b.alive;
    }

    let nf = n_founders.max(1) as f32;
    let mut min_living = n_founders;
    let mut max_living = n_founders;
    let mut sum_living = 0u64;
    let mut ticks_actually_run = 0u32;
    let mut total_forgotten = 0u64;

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
            let b = &world.bodies[i];
            body_snapshot[i] = (b.x, b.y, b.alive);
            if b.alive {
                living_now += 1;
            }
        }
        if living_now == 0 {
            break;
        }
        ticks_actually_run = t + 1;
        min_living = min_living.min(living_now);
        max_living = max_living.max(living_now);
        sum_living += living_now as u64;

        for i in 0..n_slots {
            if !body_snapshot[i].2 {
                continue;
            }
            fill_perception(world, i, &body_snapshot[..n_slots], &mut perceptions[i]);
            let act = to_world_action(minds[i].decide(&perceptions[i], agent_seed(seed, t as u64, i)));
            doings.before(world, i, &act);
            world.apply_agent_action(i, act);
        }

        world.finish_tick();
        doings.after_tick(world);

        // Harvest telemetry from newly deceased slots BEFORE any birth recycles them.
        let n_slots_after = world.bodies.len();
        for i in 0..n_slots_after {
            let alive = world.bodies[i].alive;
            body_snapshot[i] = (world.bodies[i].x, world.bodies[i].y, alive);
            if slot_was_alive[i] && !alive {
                total_forgotten += minds[i].telemetry().forgotten_count;
                slot_was_alive[i] = false;
            }
        }

        // Track newborns and install brand-new blank minds.
        let newborn_slots: Vec<usize> = world.births_this_tick.iter().map(|ev| ev.slot_idx).collect();
        for ev in &world.births_this_tick {
            if slot_was_alive[ev.slot_idx] {
                total_forgotten += minds[ev.slot_idx].telemetry().forgotten_count;
            }
            minds[ev.slot_idx] = mind_kind.make();
            perceptions[ev.slot_idx].local_objects.clear();
            perceptions[ev.slot_idx].nearby_agents.clear();
            slot_was_alive[ev.slot_idx] = true;
        }

        for i in 0..n_slots_after {
            if !world.bodies[i].alive || newborn_slots.contains(&i) {
                continue;
            }
            fill_perception(world, i, &body_snapshot[..n_slots_after], &mut perceptions[i]);
            minds[i].observe_outcome(&perceptions[i]);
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
    let mut sum_gen = 0u64;
    let mut f_cold = 0.0f32;
    let mut f_metab = 0.0f32;
    let mut f_cur = 0.0f32;
    let mut f_frame = 0.0f32;
    let mut f_str = 0.0f32;
    let mut f_acc = 0.0f32;
    let mut f_mal = 0.0f32;
    let mut f_ideas = 0usize;
    let mut f_chunks = 0usize;

    for i in 0..world.bodies.len() {
        let b = &world.bodies[i];
        if b.alive {
            final_living += 1;
            sum_gen += b.generation as u64;
            f_cold += b.dna.cold_tolerance;
            f_metab += b.dna.metabolism_rate;
            f_cur += b.dna.curiosity_sens;
            f_frame += b.dna.base_frame;
            f_str += b.strength;
            f_acc += b.cold_acclimation;
            f_mal += b.childhood_malnutrition;
            let tel = minds[i].telemetry();
            f_ideas += tel.idea_count;
            f_chunks += tel.chunk_count;
            total_forgotten += tel.forgotten_count;
        }
    }

    let fl = final_living.max(1) as f32;
    if ticks_actually_run < total_ticks {
        min_living = 0;
    }

    let mut final_objects = 0usize;
    let mut final_plants = 0usize;
    let mut final_edible_items = 0usize;
    for obj in &world.objects {
        if !obj.alive {
            continue;
        }
        final_objects += 1;
        if obj.kind == world_core::MatterKind::LivingPlant {
            final_plants += 1;
        } else if obj.kind != world_core::MatterKind::Fauna && obj.props.usable_nutrition() >= 0.05
        {
            final_edible_items += 1;
        }
    }

    Layer2WorldReport {
        preset: preset.name().to_string(),
        seed,
        mind: mind_kind.name().to_string(),
        ticks_run: ticks_actually_run,
        initial_pop: n_founders,
        final_living,
        min_living,
        max_living,
        mean_living: sum_living as f32 / total_ticks.max(1) as f32,
        total_births: world.total_births,
        total_deaths: world.total_deaths,
        max_generation: world.max_generation,
        mean_final_generation: if final_living > 0 { sum_gen as f32 / fl } else { 0.0 },
        hit_pop_cap: max_living >= MAX_LIVING_BODIES,
        early_us_per_agent_tick: if early_agent_ticks > 0 {
            (early_secs * 1e6) / early_agent_ticks as f64
        } else {
            0.0
        },
        late_us_per_agent_tick: if late_agent_ticks > 0 {
            (late_secs * 1e6) / late_agent_ticks as f64
        } else {
            0.0
        },
        final_body_vec_len: world.bodies.len(),
        gen0_cold_tol: g0_cold / nf,
        final_cold_tol: if final_living > 0 { f_cold / fl } else { 0.0 },
        gen0_metab: g0_metab / nf,
        final_metab: if final_living > 0 { f_metab / fl } else { 0.0 },
        gen0_curiosity: g0_cur / nf,
        final_curiosity: if final_living > 0 { f_cur / fl } else { 0.0 },
        gen0_frame: g0_frame / nf,
        final_frame: if final_living > 0 { f_frame / fl } else { 0.0 },
        mean_final_strength: if final_living > 0 { f_str / fl } else { 0.0 },
        mean_final_cold_acclimation: if final_living > 0 { f_acc / fl } else { 0.0 },
        mean_childhood_malnutrition: if final_living > 0 { f_mal / fl } else { 0.0 },
        total_forgotten_across_lives: total_forgotten,
        mean_final_ideas: if final_living > 0 { f_ideas as f32 / fl } else { 0.0 },
        mean_final_chunks: if final_living > 0 { f_chunks as f32 / fl } else { 0.0 },
        final_objects,
        final_plants,
        final_edible_items,
    }
}

pub fn run_layer2_suite(num_worlds: usize) -> Vec<Layer2WorldReport> {
    let total_ticks = 12_000u32; // 25 simulated years
    let n_founders = 24usize;
    let kinds = [MindKind::GrowingIdea, MindKind::SimpleReflex, MindKind::Random];

    let mut tasks = Vec::with_capacity(num_worlds * kinds.len());
    for w in 0..num_worlds {
        let preset = WorldPreset::ALL[w % WorldPreset::ALL.len()];
        let seed = 0x2027_0002_0000_u64 + (w as u64) * 131 + 29;
        for &kind in &kinds {
            tasks.push((preset, seed, kind));
        }
    }

    let threads = 4.min(tasks.len().max(1));
    let chunk_size = (tasks.len() + threads - 1) / threads;
    let mut results = Vec::with_capacity(tasks.len());
    std::thread::scope(|s| {
        let handles: Vec<_> = tasks
            .chunks(chunk_size)
            .map(|slice| {
                s.spawn(move || {
                    let mut local = Vec::with_capacity(slice.len());
                    for &(preset, seed, kind) in slice {
                        local.push(run_layer2_world(preset, seed, kind, n_founders, total_ticks));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            results.extend(h.join().expect("layer2 worker panicked"));
        }
    });
    results
}

/// 3-Phase Mill Principle experiment:
/// Phase 1 (0..3200): hard nuts + winter cold.
/// Phase 2 (3200..7200): mild climate + soft food only (habits no longer needed).
/// Phase 3 (7200..11200): hard nuts + winter cold return.
pub fn run_mill_principle_suite() -> Vec<MillPhaseReport> {
    let presets = [
        WorldPreset::TemperateValley,
        WorldPreset::HarshWinter,
        WorldPreset::PatchyHighlands,
        WorldPreset::ColdSteppe,
        WorldPreset::MixedFrontier,
    ];
    let mut reports = Vec::with_capacity(presets.len());

    std::thread::scope(|s| {
        let handles: Vec<_> = presets
            .iter()
            .enumerate()
            .map(|(idx, &preset)| {
                let seed = 0x9999_0001_u64 + (idx as u64) * 409;
                s.spawn(move || run_mill_single(preset, seed))
            })
            .collect();
        for h in handles {
            reports.push(h.join().expect("mill worker panicked"));
        }
    });
    reports
}

fn run_mill_single(preset: WorldPreset, seed: u64) -> MillPhaseReport {
    let p1_end = 3_200u32;
    let p2_end = 7_200u32;
    let p3_end = 11_200u32;
    let n_founders = 24usize;
    let crush_idx = ActionTemplate::ApplyForceNutritious.index();
    let fire_idx = ActionTemplate::ApplyForceDryFuel.index();

    let mut world = World::new(48, 48, preset, seed);
    world.enable_reproduction = true;
    world.shift_resource_regime(true, false);

    let mut minds: Vec<Box<dyn AutonomousMind>> = (0..MAX_LIVING_BODIES)
        .map(|_| MindKind::GrowingIdea.make())
        .collect();
    let mut perceptions: Vec<Perception> = (0..MAX_LIVING_BODIES)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(32),
            nearby_agents: Vec::with_capacity(16),
            ..Default::default()
        })
        .collect();
    let mut slot_was_alive = vec![false; MAX_LIVING_BODIES];
    let mut body_snapshot: Vec<(usize, usize, bool)> = vec![(0, 0, false); MAX_LIVING_BODIES];

    let cx = world.width / 2;
    let cy = world.height / 2;
    for _ in 0..n_founders {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(17) as i32 - 8)
            .clamp(0, world.height as i32 - 1) as usize;
        let slot = world.spawn_body(x, y, dna, true);
        let max_life = world.bodies[slot].max_lifespan;
        let min_age = world_core::scales::REPRO_MIN_AGE;
        let max_age = ((max_life as usize) * 45 / 100).max(min_age as usize + 1);
        world.bodies[slot].age_ticks =
            min_age + world.rng.next_range_usize(max_age - min_age as usize) as u32;
        world.bodies[slot].repro_cooldown =
            world.rng.next_range_usize(world_core::scales::REPRO_COOLDOWN_TICKS as usize) as u32;
        slot_was_alive[slot] = true;
    }

    let mut total_forgotten = 0u64;
    let mut phase_at = [0u64; 3];
    let mut prev_shape = 0u64;
    let mut prev_fire = 0u64;
    let mut shape_p = [0u64; 3];
    let mut fire_p = [0u64; 3];

    let snapshot_ideas = |world: &World, minds: &[Box<dyn AutonomousMind>]| {
        let mut liv = 0usize;
        let mut crush = 0usize;
        let mut fire = 0usize;
        for i in 0..world.bodies.len() {
            if world.bodies[i].alive {
                liv += 1;
                if minds[i].has_active_template_idx(crush_idx) {
                    crush += 1;
                }
                if minds[i].has_active_template_idx(fire_idx) {
                    fire += 1;
                }
            }
        }
        let d = liv.max(1) as f32;
        (liv, crush as f32 / d, fire as f32 / d)
    };

    let mut rep = MillPhaseReport {
        preset: preset.name().to_string(),
        seed,
        ..Default::default()
    };

    for t in 0..p3_end {
        if t == p1_end {
            let (liv, cf, ff) = snapshot_ideas(&world, &minds);
            rep.p1_living = liv;
            rep.p1_crush_idea_frac = cf;
            rep.p1_fire_idea_frac = ff;
            shape_p[0] = world.total_shape_events - prev_shape;
            fire_p[0] = world.total_fire_starts - prev_fire;
            prev_shape = world.total_shape_events;
            prev_fire = world.total_fire_starts;
            world.shift_resource_regime(false, true);
        } else if t == p2_end {
            let (liv, cf, ff) = snapshot_ideas(&world, &minds);
            rep.p2_living = liv;
            rep.p2_crush_idea_frac = cf;
            rep.p2_fire_idea_frac = ff;
            shape_p[1] = world.total_shape_events - prev_shape;
            fire_p[1] = world.total_fire_starts - prev_fire;
            prev_shape = world.total_shape_events;
            prev_fire = world.total_fire_starts;
            world.shift_resource_regime(true, false);
        }

        let phase = if t < p1_end {
            0
        } else if t < p2_end {
            1
        } else {
            2
        };

        world.begin_tick();
        let n_slots = world.bodies.len();
        let mut living_now = 0usize;
        for i in 0..n_slots {
            let b = &world.bodies[i];
            body_snapshot[i] = (b.x, b.y, b.alive);
            if b.alive {
                living_now += 1;
            }
        }
        if living_now == 0 {
            break;
        }
        phase_at[phase] += living_now as u64;

        for i in 0..n_slots {
            if !body_snapshot[i].2 {
                continue;
            }
            fill_perception(&world, i, &body_snapshot[..n_slots], &mut perceptions[i]);
            let act = minds[i].decide(&perceptions[i], agent_seed(seed, t as u64, i));
            world.apply_agent_action(i, to_world_action(act));
        }
        world.finish_tick();

        let n_after = world.bodies.len();
        for i in 0..n_after {
            let alive = world.bodies[i].alive;
            body_snapshot[i] = (world.bodies[i].x, world.bodies[i].y, alive);
            if slot_was_alive[i] && !alive {
                total_forgotten += minds[i].telemetry().forgotten_count;
                slot_was_alive[i] = false;
            }
        }
        let newborns: Vec<usize> = world.births_this_tick.iter().map(|ev| ev.slot_idx).collect();
        for ev in &world.births_this_tick {
            if slot_was_alive[ev.slot_idx] {
                total_forgotten += minds[ev.slot_idx].telemetry().forgotten_count;
            }
            minds[ev.slot_idx] = MindKind::GrowingIdea.make();
            perceptions[ev.slot_idx].local_objects.clear();
            perceptions[ev.slot_idx].nearby_agents.clear();
            slot_was_alive[ev.slot_idx] = true;
        }
        for i in 0..n_after {
            if !world.bodies[i].alive || newborns.contains(&i) {
                continue;
            }
            fill_perception(&world, i, &body_snapshot[..n_after], &mut perceptions[i]);
            minds[i].observe_outcome(&perceptions[i]);
        }
    }

    let (liv, cf, ff) = snapshot_ideas(&world, &minds);
    rep.p3_living = liv;
    rep.p3_crush_idea_frac = cf;
    rep.p3_fire_idea_frac = ff;
    shape_p[2] = world.total_shape_events - prev_shape;
    fire_p[2] = world.total_fire_starts - prev_fire;
    for i in 0..world.bodies.len() {
        if world.bodies[i].alive {
            total_forgotten += minds[i].telemetry().forgotten_count;
        }
    }
    let rate = |cnt: u64, at: u64| if at > 0 { cnt as f32 * 1000.0 / at as f32 } else { 0.0 };
    rep.p1_shape_per_1k = rate(shape_p[0], phase_at[0]);
    rep.p2_shape_per_1k = rate(shape_p[1], phase_at[1]);
    rep.p3_shape_per_1k = rate(shape_p[2], phase_at[2]);
    rep.p1_fire_per_1k = rate(fire_p[0], phase_at[0]);
    rep.p2_fire_per_1k = rate(fire_p[1], phase_at[1]);
    rep.p3_fire_per_1k = rate(fire_p[2], phase_at[2]);
    rep.total_forgotten = total_forgotten;
    rep
}

pub fn layer2_reports_to_json(reports: &[Layer2WorldReport], mill: &[MillPhaseReport]) -> String {
    let mut s = String::from("{\n  \"worlds\": [\n");
    for (i, r) in reports.iter().enumerate() {
        let comma = if i + 1 < reports.len() { "," } else { "" };
        s.push_str(&format!(
            "    {{\"preset\":\"{}\",\"seed\":{},\"mind\":\"{}\",\"ticks_run\":{},\"initial_pop\":{},\"final_living\":{},\"min_living\":{},\"max_living\":{},\"mean_living\":{:.2},\"total_births\":{},\"total_deaths\":{},\"max_generation\":{},\"mean_final_generation\":{:.2},\"hit_pop_cap\":{},\"early_us_per_agent_tick\":{:.3},\"late_us_per_agent_tick\":{:.3},\"final_body_vec_len\":{},\"gen0_cold_tol\":{:.4},\"final_cold_tol\":{:.4},\"gen0_metab\":{:.4},\"final_metab\":{:.4},\"gen0_curiosity\":{:.4},\"final_curiosity\":{:.4},\"gen0_frame\":{:.4},\"final_frame\":{:.4},\"mean_final_strength\":{:.4},\"mean_final_cold_acclimation\":{:.4},\"mean_childhood_malnutrition\":{:.4},\"total_forgotten_across_lives\":{},\"mean_final_ideas\":{:.2},\"mean_final_chunks\":{:.2},\"final_objects\":{},\"final_plants\":{},\"final_edible_items\":{}}}{}\n",
            r.preset,
            r.seed,
            r.mind,
            r.ticks_run,
            r.initial_pop,
            r.final_living,
            r.min_living,
            r.max_living,
            r.mean_living,
            r.total_births,
            r.total_deaths,
            r.max_generation,
            r.mean_final_generation,
            r.hit_pop_cap,
            r.early_us_per_agent_tick,
            r.late_us_per_agent_tick,
            r.final_body_vec_len,
            r.gen0_cold_tol,
            r.final_cold_tol,
            r.gen0_metab,
            r.final_metab,
            r.gen0_curiosity,
            r.final_curiosity,
            r.gen0_frame,
            r.final_frame,
            r.mean_final_strength,
            r.mean_final_cold_acclimation,
            r.mean_childhood_malnutrition,
            r.total_forgotten_across_lives,
            r.mean_final_ideas,
            r.mean_final_chunks,
            r.final_objects,
            r.final_plants,
            r.final_edible_items,
            comma
        ));
    }
    s.push_str("  ],\n  \"mill_principle\": [\n");
    for (i, m) in mill.iter().enumerate() {
        let comma = if i + 1 < mill.len() { "," } else { "" };
        s.push_str(&format!(
            "    {{\"preset\":\"{}\",\"seed\":{},\"p1_living\":{},\"p2_living\":{},\"p3_living\":{},\"p1_crush_idea_frac\":{:.4},\"p2_crush_idea_frac\":{:.4},\"p3_crush_idea_frac\":{:.4},\"p1_fire_idea_frac\":{:.4},\"p2_fire_idea_frac\":{:.4},\"p3_fire_idea_frac\":{:.4},\"p1_shape_per_1k\":{:.3},\"p2_shape_per_1k\":{:.3},\"p3_shape_per_1k\":{:.3},\"p1_fire_per_1k\":{:.3},\"p2_fire_per_1k\":{:.3},\"p3_fire_per_1k\":{:.3},\"total_forgotten\":{}}}{}\n",
            m.preset,
            m.seed,
            m.p1_living,
            m.p2_living,
            m.p3_living,
            m.p1_crush_idea_frac,
            m.p2_crush_idea_frac,
            m.p3_crush_idea_frac,
            m.p1_fire_idea_frac,
            m.p2_fire_idea_frac,
            m.p3_fire_idea_frac,
            m.p1_shape_per_1k,
            m.p2_shape_per_1k,
            m.p3_shape_per_1k,
            m.p1_fire_per_1k,
            m.p2_fire_per_1k,
            m.p3_fire_per_1k,
            m.total_forgotten,
            comma
        ));
    }
    s.push_str("  ]\n}\n");
    s
}
