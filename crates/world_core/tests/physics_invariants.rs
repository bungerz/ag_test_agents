use world_core::scales::{IGNITION_TEMP, LIFT_RATIO};
use world_core::{Dna, MatterKind, MatterProps, World, WorldAction, WorldPreset};

#[test]
fn deterministic_replay_bit_identical() {
    let run = || {
        let mut w = World::new(32, 32, WorldPreset::TemperateValley, 0xCAFE_BABE_1234);
        for _ in 0..4 {
            let dna = Dna::sample_baseline(&mut w.rng);
            let x = w.rng.next_range_usize(32);
            let y = w.rng.next_range_usize(32);
            w.spawn_body(x, y, dna, true);
        }
        for t in 0..1000 {
            w.begin_tick();
            for i in 0..4 {
                let act = match (t + i) % 5 {
                    0 => WorldAction::Move(((t + i) % 3) as i8 - 1, ((t * 2 + i) % 3) as i8 - 1),
                    1 => WorldAction::Rest,
                    _ => WorldAction::Idle,
                };
                w.apply_agent_action(i, act);
            }
            w.finish_tick();
        }
        w.state_hash()
    };

    assert_eq!(run(), run(), "same seed must produce bit-identical state hash");
}

#[test]
fn hard_strikes_increase_sharpness() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 7);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let stone_props = MatterProps {
        mass: 0.5,
        hardness: 0.90,
        sharpness: 0.05,
        flexibility: 0.0,
        moisture: 0.02,
        nutrition: 0.0,
        decay: 0.0,
        temperature: 0.5,
        viability: 0.0,
        durability: 0.95,
    };
    let hammer = w.spawn_object(8, 8, stone_props, MatterKind::RawMatter).unwrap();
    let target = w.spawn_object(8, 8, stone_props, MatterKind::RawMatter).unwrap();

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::PickUp(hammer));
    w.finish_tick();

    let before = w.objects[target].props.sharpness;
    w.begin_tick();
    w.apply_agent_action(a, WorldAction::ApplyForceMatter(target));
    w.finish_tick();
    let after = w.objects[target].props.sharpness;

    assert!(after > before, "expected sharpness to rise ({} -> {})", before, after);
}

#[test]
fn dry_friction_raises_temp_and_ignites_fire() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 11);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let wood_props = MatterProps {
        mass: 0.45,
        hardness: 0.45,
        sharpness: 0.05,
        flexibility: 0.2,
        moisture: 0.08,
        nutrition: 0.0,
        decay: 0.0,
        temperature: 0.50,
        viability: 0.0,
        durability: 0.90,
    };
    let stick = w.spawn_object(8, 8, wood_props, MatterKind::RawMatter).unwrap();
    let fuel = w.spawn_object(8, 8, wood_props, MatterKind::RawMatter).unwrap();

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::PickUp(stick));
    w.finish_tick();

    let mut ignited = false;
    for _ in 0..8 {
        w.bodies[a].stamina = 1.0;
        w.begin_tick();
        w.apply_agent_action(a, WorldAction::ApplyForceMatter(fuel));
        w.finish_tick();
        if w.objects[fuel].props.temperature >= IGNITION_TEMP {
            ignited = true;
            break;
        }
    }
    assert!(ignited, "repeated dry wood friction should ignite fire");
    assert!(w.total_fire_starts >= 1);
}

#[test]
fn fire_dries_moisture_and_slows_decay() {
    let make_world = |with_fire: bool| {
        let mut w = World::new(16, 16, WorldPreset::LushRiver, 19);
        let ti = w.tile_idx(8, 8);
        w.tiles[ti].objects.clear();
        let food = MatterProps {
            mass: 0.25,
            hardness: 0.15,
            sharpness: 0.0,
            flexibility: 0.1,
            moisture: 0.85,
            nutrition: 0.80,
            decay: 0.0,
            temperature: 0.50,
            viability: 0.0,
            durability: 0.90,
        };
        let food_idx = w.spawn_object(8, 8, food, MatterKind::RawMatter).unwrap();
        if with_fire {
            let log = MatterProps {
                mass: 0.6,
                hardness: 0.45,
                sharpness: 0.0,
                flexibility: 0.1,
                moisture: 0.05,
                nutrition: 0.0,
                decay: 0.0,
                temperature: 0.95,
                viability: 0.0,
                durability: 0.95,
            };
            w.spawn_object(8, 8, log, MatterKind::RawMatter);
        }
        // Step 12 ticks while fire dries food, then check decay over 200 ticks.
        for _ in 0..12 {
            w.begin_tick();
            w.finish_tick();
        }
        let moisture_after_fire = w.objects[food_idx].props.moisture;
        for _ in 0..200 {
            w.begin_tick();
            w.finish_tick();
        }
        (moisture_after_fire, w.objects[food_idx].props.decay)
    };

    let (m_dry, d_dry) = make_world(true);
    let (m_wet, d_wet) = make_world(false);
    assert!(m_dry < m_wet, "fire should dry moisture ({} vs {})", m_dry, m_wet);
    assert!(d_dry < d_wet, "dried food should decay slower ({} vs {})", d_dry, d_wet);
}

#[test]
fn viable_seeds_sprout_on_moist_ground() {
    let mut w = World::new(16, 16, WorldPreset::LushRiver, 23);
    // Clear existing plants on a moist mild patch and drop 25 viable seeds.
    let mut coords = Vec::new();
    for y in 4..9 {
        for x in 4..9 {
            let ti = w.tile_idx(x, y);
            w.tiles[ti].plant_count = 0;
            w.tiles[ti].soil_moisture = 0.85;
            w.tiles[ti].base_temp_offset = 0.10;
            coords.push((x, y));
            let seed = MatterProps {
                mass: 0.12,
                hardness: 0.25,
                sharpness: 0.0,
                flexibility: 0.1,
                moisture: 0.2,
                nutrition: 0.3,
                decay: 0.0,
                temperature: 0.55,
                viability: 0.95,
                durability: 0.80,
            };
            w.spawn_object(x, y, seed, MatterKind::RawMatter);
        }
    }
    for _ in 0..240 {
        w.begin_tick();
        w.finish_tick();
    }
    assert!(w.total_germinations > 0, "expected viable seeds to sprout on moist warm soil");
}

#[test]
fn placed_heavy_durable_objects_increase_shelter() {
    let mut w = World::new(16, 16, WorldPreset::ColdSteppe, 29);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let ti = w.tile_idx(8, 8);
    let before = w.tiles[ti].shelter;
    let rock = MatterProps {
        mass: 0.85,
        hardness: 0.90,
        sharpness: 0.0,
        flexibility: 0.0,
        moisture: 0.0,
        nutrition: 0.0,
        decay: 0.0,
        temperature: 0.4,
        viability: 0.0,
        durability: 0.95,
    };
    let r = w.spawn_object(8, 8, rock, MatterKind::RawMatter).unwrap();
    w.begin_tick();
    w.apply_agent_action(a, WorldAction::PickUp(r));
    w.finish_tick();

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::PlaceCarried);
    w.finish_tick();

    let after = w.tiles[ti].shelter;
    assert!(after > before + 0.5, "placing heavy durable object should raise shelter ({} -> {})", before, after);
}

#[test]
fn heavy_object_solo_lift_blocked_but_combined_force_moves_it() {
    let mut w = World::new(16, 16, WorldPreset::MixedFrontier, 31);
    let mut dna = Dna::sample_baseline(&mut w.rng);
    dna.base_frame = 1.0;
    let a = w.spawn_body(7, 8, dna, true);
    let b = w.spawn_body(7, 8, dna, true);
    let boulder_props = MatterProps {
        mass: 1.55,
        hardness: 0.90,
        sharpness: 0.0,
        flexibility: 0.0,
        moisture: 0.0,
        nutrition: 0.0,
        decay: 0.0,
        temperature: 0.5,
        viability: 0.0,
        durability: 0.98,
    };
    assert!(boulder_props.mass > w.bodies[a].strength * LIFT_RATIO);
    let boulder = w.spawn_object(8, 8, boulder_props, MatterKind::RawMatter).unwrap();

    // Solo lift must fail.
    w.begin_tick();
    w.apply_agent_action(a, WorldAction::PickUp(boulder));
    w.finish_tick();
    assert!(w.bodies[a].carrying.is_none(), "solo body must not lift heavy boulder");

    // Combined force from two bodies in the same tick must displace it.
    let bx_before = w.objects[boulder].x;
    w.begin_tick();
    w.apply_agent_action(a, WorldAction::ApplyForceMatter(boulder));
    w.apply_agent_action(b, WorldAction::ApplyForceMatter(boulder));
    w.finish_tick();
    assert!(w.total_combined_force_hits >= 1);
    assert_ne!(w.objects[boulder].x, bx_before, "combined force should move heavy boulder");
}

#[test]
fn apply_force_agent_injures_body() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 37);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let b = w.spawn_body(8, 8, dna, true);
    let before = w.bodies[b].integrity;

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::ApplyForceAgent(b));
    w.finish_tick();

    assert!(w.bodies[b].integrity < before, "force against agent should reduce integrity");
    assert!(w.bodies[b].feelings.fear > 0.0);
    assert!(w.bodies[b].feelings.unfairness > 0.0);
}

#[test]
fn reproduction_inherits_dna_recycles_slots_and_increments_generation() {
    use world_core::scales::MAX_LIVING_BODIES;
    let mut w = World::new(24, 24, WorldPreset::LushRiver, 101);
    w.enable_reproduction = true;
    let mut dna_a = Dna::sample_baseline(&mut w.rng);
    dna_a.cold_tolerance = 1.32;
    let mut dna_b = Dna::sample_baseline(&mut w.rng);
    dna_b.cold_tolerance = 1.30;
    let a = w.spawn_body(12, 12, dna_a, true);
    let b = w.spawn_body(13, 12, dna_b, true);
    w.bodies[a].energy = 0.95;
    w.bodies[b].energy = 0.95;

    // Kill one slot beforehand to verify slot recycling works on birth.
    let c = w.spawn_body(2, 2, dna_a, true);
    w.bodies[c].energy = 0.0001;
    w.bodies[a].age_ticks = world_core::scales::REPRO_MIN_AGE + 20;
    w.bodies[b].age_ticks = world_core::scales::REPRO_MIN_AGE + 20;
    w.bodies[a].energy = 0.50; // Prevent reproducing on tick 1 before c dies.
    w.begin_tick();
    w.finish_tick();
    assert!(!w.bodies[c].alive);
    assert!(w.free_body_slots.contains(&c));

    // Next tick: a and b reproduce, reusing slot c!
    w.bodies[a].energy = 0.95;
    w.bodies[b].energy = 0.95;
    w.bodies[a].warmth = 0.85;
    w.bodies[b].warmth = 0.85;
    w.begin_tick();
    w.finish_tick();

    assert_eq!(w.total_births, 1, "expected 1 birth");
    assert_eq!(w.births_this_tick[0].slot_idx, c, "birth must recycle freed slot");
    assert_eq!(w.bodies[c].generation, 1);
    assert_eq!(w.bodies[c].parent_ids, [w.bodies[a].id, w.bodies[b].id]);
    assert!(w.bodies[c].dna.cold_tolerance > 1.05, "child DNA should inherit from high-tolerance parents");
    assert!(w.bodies.len() <= MAX_LIVING_BODIES);
}

#[test]
fn childhood_malnutrition_reduces_adult_strength_ceiling() {
    let mut dna = Dna::sample_baseline(&mut world_core::SeededRng::from_seed(55));
    dna.base_frame = 1.0;
    let mut well_fed = World::new(16, 16, WorldPreset::TemperateValley, 55);
    let wf = well_fed.spawn_body_with_lineage(8, 8, dna, false, 1, [0, 0]).unwrap();
    let mut starved = World::new(16, 16, WorldPreset::TemperateValley, 55);
    let st = starved.spawn_body_with_lineage(8, 8, dna, false, 1, [0, 0]).unwrap();

    for _ in 0..80 {
        well_fed.bodies[wf].energy = 0.90;
        well_fed.begin_tick();
        well_fed.finish_tick();

        starved.bodies[st].energy = 0.18;
        starved.begin_tick();
        starved.finish_tick();
    }

    assert!(starved.bodies[st].childhood_malnutrition > 0.2);
    assert!(
        starved.bodies[st].adult_strength_ceiling() < well_fed.bodies[wf].adult_strength_ceiling(),
        "malnourished child must have a lower adult strength ceiling"
    );
}

#[test]
fn infancy_nursing_transfers_energy_from_adjacent_parent() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 77);
    let dna = Dna::sample_baseline(&mut w.rng);
    let p = w.spawn_body(8, 8, dna, true);
    let pid = w.bodies[p].id;
    let inf = w.spawn_body_with_lineage(8, 8, dna, false, 1, [pid, 0]).unwrap();
    w.bodies[p].energy = 0.90;
    w.bodies[inf].energy = 0.40;
    let inf_before = w.bodies[inf].energy;
    let par_before = w.bodies[p].energy;

    w.begin_tick();
    w.finish_tick();

    assert!(w.bodies[inf].energy > inf_before, "adjacent parent must nurse infant energy upward");
    assert!(w.bodies[p].energy < par_before, "nursing must cost parent energy");
}
