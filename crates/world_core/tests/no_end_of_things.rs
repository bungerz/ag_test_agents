//! Does this nature run out of new things to find? No minds: something that never tires picks up,
//! strikes, joins and puts down whatever lies around, at random, for a very long time.

use world_core::{Dna, World, WorldAction, WorldPreset};

/// How good the best is after so many tries. Ten times as many each time.
const AFTER: [usize; 4] = [400, 4_000, 40_000, 400_000];
const WHAT: [&str; 6] = ["a harder blow", "a sharper edge", "better shelter", "more food in one thing", "what lasts longer", "harder matter"];

/// For each quality, the best ever held or made after so many tries.
fn best_of(seed: u64, preset: WorldPreset) -> [[f32; WHAT.len()]; AFTER.len()] {
    let mut w = World::new(20, 20, preset, seed);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(10, 10, dna, true);
    let rested = w.bodies[a].clone();
    let mut best = [0.0f32; WHAT.len()];
    let mut then = [best; AFTER.len()];
    for t in 1..=AFTER[AFTER.len() - 1] {
        // Never tired, hungry or old, and always next to something.
        let b = &mut w.bodies[a];
        (b.energy, b.warmth, b.integrity, b.stamina) = (1.0, 1.0, 1.0, 1.0);
        (b.age_ticks, b.strength, b.alive) = (rested.age_ticks, rested.strength, true);
        let (x, y, carries) = (b.x, b.y, b.carrying);
        let near: Vec<usize> = (0..9)
            .map(|k| (x as i32 + k % 3 - 1, y as i32 + k / 3 - 1))
            .filter(|&(x, y)| w.in_bounds(x, y))
            .flat_map(|(x, y)| w.tiles[w.tile_idx(x as usize, y as usize)].objects.clone())
            .filter(|&k| w.objects[k].alive)
            .collect();
        let any = (!near.is_empty()).then(|| near[w.rng.next_range_usize(near.len())]);
        let act = match (w.rng.next_range_usize(10), any) {
            (0 | 1, Some(k)) if carries.is_none() => WorldAction::PickUp(k),
            (2 | 3, Some(k)) => WorldAction::Bind(k),
            (4..=6, Some(k)) => WorldAction::ApplyForceMatter(k),
            (7, _) if w.rng.next_range_usize(4) == 0 => WorldAction::Drop,
            _ => WorldAction::Move(
                w.rng.next_range_usize(3) as i8 - 1,
                w.rng.next_range_usize(3) as i8 - 1,
            ),
        };
        w.begin_tick();
        w.apply_agent_action(a, act);
        w.finish_tick();
        for k in near.into_iter().chain(w.bodies[a].carrying) {
            let o = &w.objects[k];
            if !o.alive {
                continue;
            }
            let p = o.props;
            let blow = (0.75 + p.mass * 0.35) * (1.0 + p.sharpness * 0.65);
            let held = if o.carried_by.is_some() { blow } else { 0.0 };
            let now = [held, p.sharpness, p.shelter_factor(), p.usable_nutrition(), p.durability, p.hardness];
            for (b, v) in best.iter_mut().zip(now) {
                *b = b.max(v);
            }
        }
        if let Some(k) = AFTER.iter().position(|a| *a == t) {
            then[k] = best;
        }
    }
    then
}

/// It does run out. Once nature has no end any more, this test has to be turned around.
#[test]
fn this_nature_runs_out_of_better_things() {
    let lands = [WorldPreset::TemperateValley, WorldPreset::ALL[3], WorldPreset::ALL[6]];
    let found: Vec<_> = std::thread::scope(|s| {
        let all: Vec<_> = (0..4)
            .map(|k| s.spawn(move || best_of(50 + k as u64, lands[k % lands.len()])))
            .collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mean = |k: usize, q: usize| found.iter().map(|f| f[k][q]).sum::<f32>() / found.len() as f32;
    for (q, what) in WHAT.iter().enumerate() {
        let each: Vec<String> = (0..AFTER.len()).map(|k| format!("{:.2}", mean(k, q))).collect();
        println!("{what:<24} {}", each.join("  "));
    }
    // There is a best of everything, fixed by the physics, and blind luck alone comes close to it.
    // For the blow: nothing joined weighs more than 4.5, and no edge is sharper than 1. That is 4.4
    // times a bare fist, and nobody will ever strike harder, however much is known.
    let best_possible = [(0.75 + 4.5 * 0.35) * 1.65, 1.0, 1.0, 1.0, 1.0, 1.0];
    for (q, what) in WHAT.iter().enumerate() {
        let reached = mean(AFTER.len() - 1, q) / best_possible[q];
        assert!(reached <= 1.0, "{what}: there is no end to it after all");
        assert!(reached > 0.75, "{what}: luck alone only got {reached} of the way");
    }
}
