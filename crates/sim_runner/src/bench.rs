//! Speed budget benchmark for 200 GrowingIdeaMind agents in a 48x48 world.

use crate::bridge::{fill_perception, to_world_action};
use mind_core::{AutonomousMind, GrowingIdeaMind, Perception};
use std::time::Instant;
use world_core::{Dna, World, WorldPreset};

pub struct SpeedBenchResult {
    pub agents: usize,
    pub ticks: usize,
    pub elapsed_secs: f64,
    pub us_per_agent_tick: f64,
    pub extrapolated_50gen_secs: f64,
    pub pass: bool,
}

#[inline]
fn bench_seed(tick: usize, agent_idx: usize) -> u64 {
    let mut z = 0xdead_beef_cafe_u64
        ^ (tick as u64).wrapping_mul(0x9e3779b97f4a7c15)
        ^ (agent_idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub fn run_speed_bench(n_agents: usize, ticks: usize) -> SpeedBenchResult {
    let mut world = World::new(48, 48, WorldPreset::MixedFrontier, 42);
    let mut minds: Vec<GrowingIdeaMind> = (0..n_agents).map(|_| GrowingIdeaMind::new()).collect();
    let mut perceptions: Vec<Perception> = (0..n_agents)
        .map(|_| Perception {
            local_objects: Vec::with_capacity(32),
            nearby_agents: Vec::with_capacity(16),
            ..Default::default()
        })
        .collect();

    for _ in 0..n_agents {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = world.rng.next_range_usize(world.width);
        let y = world.rng.next_range_usize(world.height);
        world.spawn_body(x, y, dna, true);
    }

    let mut body_snapshot: Vec<(usize, usize, bool)> = vec![(0, 0, false); n_agents];
    let start = Instant::now();
    for t in 0..ticks {
        world.begin_tick();
        for (i, b) in world.bodies.iter().enumerate() {
            // Keep agents alive artificially ONLY in this speed bench so steady-state load stays full at 200 agents.
            body_snapshot[i] = (b.x, b.y, b.alive);
        }
        for i in 0..n_agents {
            let b = &mut world.bodies[i];
            if !b.alive {
                b.alive = true;
                b.energy = 0.8;
                b.warmth = 0.7;
                b.integrity = 1.0;
                b.age_ticks = 200;
            }
            body_snapshot[i] = (b.x, b.y, true);
        }
        for i in 0..n_agents {
            fill_perception(&world, i, &body_snapshot, &mut perceptions[i]);
            let act = minds[i].decide(&perceptions[i], bench_seed(t, i));
            world.apply_agent_action(i, to_world_action(act));
        }
        world.finish_tick();
        for (i, b) in world.bodies.iter().enumerate() {
            body_snapshot[i] = (b.x, b.y, b.alive);
        }
        for i in 0..n_agents {
            if world.bodies[i].alive {
                fill_perception(&world, i, &body_snapshot, &mut perceptions[i]);
                minds[i].observe_outcome(&perceptions[i]);
            }
        }
    }
    let elapsed_secs = start.elapsed().as_secs_f64();
    let total_agent_ticks = (n_agents * ticks) as f64;
    let us_per_agent_tick = (elapsed_secs * 1e6) / total_agent_ticks;
    // 200 people x 60,000 ticks (50 generations) on 1 core (worst-case single-thread extrapolation).
    let extrapolated_50gen_secs = elapsed_secs * (60_000.0 / ticks as f64);

    SpeedBenchResult {
        agents: n_agents,
        ticks,
        elapsed_secs,
        us_per_agent_tick,
        extrapolated_50gen_secs,
        pass: extrapolated_50gen_secs < 180.0,
    }
}
