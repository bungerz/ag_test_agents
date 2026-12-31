//! Single-world and parallel 10-world experiment runner with honest diagnostics.

use crate::bridge::{fill_perception, to_world_action};
use mind_core::{AutonomousMind, GrowingIdeaMind, Perception, RandomMind, SimpleReflexMind};
use world_core::scales::{COLD_DAMAGE_THRESHOLD, LIFESPAN_TICKS, YEAR_TICKS};
use world_core::{DeathCause, Dna, World, WorldPreset};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MindKind {
    GrowingIdea,
    SimpleReflex,
    Random,
}

impl MindKind {
    pub fn name(self) -> &'static str {
        match self {
            MindKind::GrowingIdea => "growing_idea",
            MindKind::SimpleReflex => "simple_reflex",
            MindKind::Random => "random",
        }
    }

    pub fn make(self) -> Box<dyn AutonomousMind> {
        match self {
            MindKind::GrowingIdea => Box::new(GrowingIdeaMind::new()),
            MindKind::SimpleReflex => Box::new(SimpleReflexMind::new()),
            MindKind::Random => Box::new(RandomMind::new()),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WorldRunReport {
    pub preset: String,
    pub seed: u64,
    pub mind: String,
    pub agents: usize,
    pub ticks_run: u32,
    pub mean_survival_ticks: f32,
    pub survival_rate_y1: f32,
    pub survival_rate_y2: f32,
    pub survival_rate_y3: f32,
    /// Mean warmth during winter of Year 1 vs Year 2 (across agents alive in that winter).
    pub winter_y1_mean_warmth: f32,
    pub winter_y2_mean_warmth: f32,
    pub winter_y1_cold_dmg_per_agent_tick: f32,
    pub winter_y2_cold_dmg_per_agent_tick: f32,
    pub winter_y1_samples: u64,
    pub winter_y2_samples: u64,
    /// Mind learning & snowballing metrics (captured at death or end of run).
    pub mean_ideas: f32,
    pub mean_chunks: f32,
    pub max_chunk_depth: u8,
    pub positive_chunk_agents: usize,
    pub mean_inventions: f32,
    pub total_forgotten: u64,
    pub total_backward_chains: u64,
    /// Physical discoveries observed across the world.
    pub total_eats: u64,
    pub total_fire_starts: u64,
    pub total_shape_events: u64,
    pub total_bind_events: u64,
    pub total_shelter_placements: u64,
    pub total_germinations: u64,
    /// Death causes.
    pub deaths_starvation: usize,
    pub deaths_hypothermia: usize,
    pub deaths_injury: usize,
    pub deaths_old_age: usize,
    pub alive_at_end: usize,
}

#[inline]
fn agent_seed(world_seed: u64, tick: u64, agent_idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (agent_idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn run_world_experiment(
    preset: WorldPreset,
    seed: u64,
    mind_kind: MindKind,
    n_agents: usize,
    total_ticks: u32,
) -> WorldRunReport {
    let mut world = World::new(48, 48, preset, seed);
    let mut minds: Vec<Box<dyn AutonomousMind>> = Vec::with_capacity(n_agents);
    let mut perceptions: Vec<Perception> = Vec::with_capacity(n_agents);
    let mut survival_ticks: Vec<u32> = vec![total_ticks; n_agents];
    let mut recorded_alive: Vec<bool> = vec![true; n_agents];

    let cx = world.width / 2;
    let cy = world.height / 2;
    for _ in 0..n_agents {
        let dna = Dna::sample_baseline(&mut world.rng);
        // Spawn across the forgiving central basin (within 10 tiles of center).
        let x = (cx as i32 + world.rng.next_range_usize(21) as i32 - 10)
            .clamp(0, world.width as i32 - 1) as usize;
        let y = (cy as i32 + world.rng.next_range_usize(21) as i32 - 10)
            .clamp(0, world.height as i32 - 1) as usize;
        world.spawn_body(x, y, dna, true);
        minds.push(mind_kind.make());
        perceptions.push(Perception::default());
    }

    let mut body_snapshot: Vec<(usize, usize, bool)> = vec![(0, 0, false); n_agents];
    let mut w1_warmth_sum = 0.0f64;
    let mut w1_dmg_sum = 0.0f64;
    let mut w1_samples = 0u64;
    let mut w2_warmth_sum = 0.0f64;
    let mut w2_dmg_sum = 0.0f64;
    let mut w2_samples = 0u64;

    let y1_tick = YEAR_TICKS;
    let y2_tick = YEAR_TICKS * 2;
    let y3_tick = YEAR_TICKS * 3;
    let mut alive_y1 = 0usize;
    let mut alive_y2 = 0usize;
    let mut alive_y3 = 0usize;

    for t in 0..total_ticks {
        world.begin_tick();

        for (i, b) in world.bodies.iter().enumerate() {
            body_snapshot[i] = (b.x, b.y, b.alive);
        }

        let mut any_alive = false;
        for i in 0..n_agents {
            if !world.bodies[i].alive {
                continue;
            }
            any_alive = true;
            fill_perception(&world, i, &body_snapshot, &mut perceptions[i]);
            let act = minds[i].decide(&perceptions[i], agent_seed(seed, t as u64, i));
            world.apply_agent_action(i, to_world_action(act));
        }

        if !any_alive {
            break;
        }

        world.finish_tick();

        let year = (t / YEAR_TICKS) as u32;
        let season = ((t % YEAR_TICKS) / (YEAR_TICKS / 4)) as u32;
        let is_winter = season == 3;

        for (i, b) in world.bodies.iter().enumerate() {
            body_snapshot[i] = (b.x, b.y, b.alive);
        }

        for i in 0..n_agents {
            let b = &world.bodies[i];
            if b.alive {
                if is_winter {
                    let cold_dmg = if b.warmth < COLD_DAMAGE_THRESHOLD {
                        b.harm_this_tick as f64
                    } else {
                        0.0
                    };
                    if year == 0 {
                        w1_warmth_sum += b.warmth as f64;
                        w1_dmg_sum += cold_dmg;
                        w1_samples += 1;
                    } else if year == 1 {
                        w2_warmth_sum += b.warmth as f64;
                        w2_dmg_sum += cold_dmg;
                        w2_samples += 1;
                    }
                }
                fill_perception(&world, i, &body_snapshot, &mut perceptions[i]);
                minds[i].observe_outcome(&perceptions[i]);
            } else if recorded_alive[i] {
                recorded_alive[i] = false;
                survival_ticks[i] = t + 1;
            }
        }

        if t + 1 == y1_tick {
            alive_y1 = world.bodies.iter().filter(|b| b.alive).count();
        } else if t + 1 == y2_tick {
            alive_y2 = world.bodies.iter().filter(|b| b.alive).count();
        } else if t + 1 == y3_tick {
            alive_y3 = world.bodies.iter().filter(|b| b.alive).count();
        }
    }

    let surv_sum: u64 = survival_ticks.iter().map(|&v| v as u64).sum();
    let mean_survival_ticks = surv_sum as f32 / n_agents as f32;

    let mut idea_sum = 0usize;
    let mut chunk_sum = 0usize;
    let mut max_depth = 0u8;
    let mut pos_chunk_agents = 0usize;
    let mut inv_sum = 0u64;
    let mut forg_sum = 0u64;
    let mut bwd_sum = 0u64;
    for m in &minds {
        let tel = m.telemetry();
        idea_sum += tel.idea_count;
        chunk_sum += tel.chunk_count;
        if tel.max_chunk_depth > max_depth {
            max_depth = tel.max_chunk_depth;
        }
        if tel.positive_chunks > 0 {
            pos_chunk_agents += 1;
        }
        inv_sum += tel.inventions;
        forg_sum += tel.forgotten_count;
        bwd_sum += tel.backward_chains_used;
    }

    let mut ds = 0;
    let mut dh = 0;
    let mut di = 0;
    let mut doa = 0;
    let mut alive_end = 0;
    let mut eats = 0u64;
    for b in &world.bodies {
        eats += b.eat_count as u64;
        match b.death_cause {
            DeathCause::Alive => alive_end += 1,
            DeathCause::Starvation => ds += 1,
            DeathCause::Hypothermia => dh += 1,
            DeathCause::Injury => di += 1,
            DeathCause::OldAge => doa += 1,
        }
    }

    WorldRunReport {
        preset: preset.name().to_string(),
        seed,
        mind: mind_kind.name().to_string(),
        agents: n_agents,
        ticks_run: total_ticks,
        mean_survival_ticks,
        survival_rate_y1: alive_y1 as f32 / n_agents as f32,
        survival_rate_y2: alive_y2 as f32 / n_agents as f32,
        survival_rate_y3: alive_y3 as f32 / n_agents as f32,
        winter_y1_mean_warmth: if w1_samples > 0 {
            (w1_warmth_sum / w1_samples as f64) as f32
        } else {
            0.0
        },
        winter_y2_mean_warmth: if w2_samples > 0 {
            (w2_warmth_sum / w2_samples as f64) as f32
        } else {
            0.0
        },
        winter_y1_cold_dmg_per_agent_tick: if w1_samples > 0 {
            (w1_dmg_sum / w1_samples as f64) as f32
        } else {
            0.0
        },
        winter_y2_cold_dmg_per_agent_tick: if w2_samples > 0 {
            (w2_dmg_sum / w2_samples as f64) as f32
        } else {
            0.0
        },
        winter_y1_samples: w1_samples,
        winter_y2_samples: w2_samples,
        mean_ideas: idea_sum as f32 / n_agents as f32,
        mean_chunks: chunk_sum as f32 / n_agents as f32,
        max_chunk_depth: max_depth,
        positive_chunk_agents: pos_chunk_agents,
        mean_inventions: inv_sum as f32 / n_agents as f32,
        total_forgotten: forg_sum,
        total_backward_chains: bwd_sum,
        total_eats: eats,
        total_fire_starts: world.total_fire_starts,
        total_shape_events: world.total_shape_events,
        total_bind_events: world.total_bind_events,
        total_shelter_placements: world.total_shelter_placements,
        total_germinations: world.total_germinations,
        deaths_starvation: ds,
        deaths_hypothermia: dh,
        deaths_injury: di,
        deaths_old_age: doa,
        alive_at_end: alive_end,
    }
}

pub fn run_layer1_suite(num_worlds: usize) -> Vec<WorldRunReport> {
    let total_ticks = LIFESPAN_TICKS; // 1,440 ticks = 3 full years
    let n_agents = 20;
    let kinds = [MindKind::GrowingIdea, MindKind::SimpleReflex, MindKind::Random];

    let mut tasks = Vec::with_capacity(num_worlds * kinds.len());
    for w in 0..num_worlds {
        let preset = WorldPreset::ALL[w % WorldPreset::ALL.len()];
        let seed = 0x2026_1231_0000_u64 + (w as u64) * 97 + 13;
        for &kind in &kinds {
            tasks.push((preset, seed, kind));
        }
    }

    // Run deterministically in parallel across up to 4 worker chunks.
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
                        local.push(run_world_experiment(preset, seed, kind, n_agents, total_ticks));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            results.extend(h.join().expect("worker panicked"));
        }
    });
    results
}

pub fn reports_to_json(reports: &[WorldRunReport]) -> String {
    let mut s = String::from("[\n");
    for (i, r) in reports.iter().enumerate() {
        let comma = if i + 1 < reports.len() { "," } else { "" };
        s.push_str(&format!(
            "  {{\"preset\":\"{}\",\"seed\":{},\"mind\":\"{}\",\"agents\":{},\"ticks_run\":{},\"mean_survival_ticks\":{:.2},\"survival_rate_y1\":{:.3},\"survival_rate_y2\":{:.3},\"survival_rate_y3\":{:.3},\"winter_y1_mean_warmth\":{:.4},\"winter_y2_mean_warmth\":{:.4},\"winter_y1_cold_dmg\":{:.6},\"winter_y2_cold_dmg\":{:.6},\"winter_y1_samples\":{},\"winter_y2_samples\":{},\"mean_ideas\":{:.2},\"mean_chunks\":{:.2},\"max_chunk_depth\":{},\"positive_chunk_agents\":{},\"mean_inventions\":{:.2},\"total_backward_chains\":{},\"total_eats\":{},\"total_fire_starts\":{},\"total_shape_events\":{},\"total_bind_events\":{},\"total_shelter_placements\":{},\"total_germinations\":{},\"deaths_starvation\":{},\"deaths_hypothermia\":{},\"deaths_old_age\":{},\"alive_at_end\":{}}}{}\n",
            r.preset,
            r.seed,
            r.mind,
            r.agents,
            r.ticks_run,
            r.mean_survival_ticks,
            r.survival_rate_y1,
            r.survival_rate_y2,
            r.survival_rate_y3,
            r.winter_y1_mean_warmth,
            r.winter_y2_mean_warmth,
            r.winter_y1_cold_dmg_per_agent_tick,
            r.winter_y2_cold_dmg_per_agent_tick,
            r.winter_y1_samples,
            r.winter_y2_samples,
            r.mean_ideas,
            r.mean_chunks,
            r.max_chunk_depth,
            r.positive_chunk_agents,
            r.mean_inventions,
            r.total_backward_chains,
            r.total_eats,
            r.total_fire_starts,
            r.total_shape_events,
            r.total_bind_events,
            r.total_shelter_placements,
            r.total_germinations,
            r.deaths_starvation,
            r.deaths_hypothermia,
            r.deaths_old_age,
            r.alive_at_end,
            comma
        ));
    }
    s.push_str("]\n");
    s
}
