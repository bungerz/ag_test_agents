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

#[test]
fn large_fauna_resists_weak_solo_hit_and_retaliates_but_falls_to_combined_force() {
    let make_scene = |enable_cf: bool| {
        let mut w = World::new(16, 16, WorldPreset::ColdSteppe, 131);
        w.enable_combined_force = enable_cf;
        let mut dna = Dna::sample_baseline(&mut w.rng);
        dna.base_frame = 1.0;
        let a = w.spawn_body(8, 8, dna, true);
        let b = w.spawn_body(8, 8, dna, true);
        let fauna_props = MatterProps {
            mass: 1.80,
            hardness: 0.35,
            sharpness: 0.15,
            flexibility: 0.55,
            moisture: 0.60,
            nutrition: 0.95,
            decay: 0.0,
            temperature: 0.62,
            viability: 0.0,
            durability: 0.85,
        };
        let f = w.spawn_object(9, 8, fauna_props, MatterKind::Fauna).unwrap();
        (w, a, b, f)
    };

    // 1. Weak solo bare-handed hit grazes and triggers retaliation.
    let (mut w_solo, a, _b, f) = make_scene(true);
    let hp_before = w_solo.bodies[a].integrity;
    let fe_before = w_solo.objects[f].fauna_energy;
    w_solo.begin_tick();
    w_solo.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
    w_solo.finish_tick();
    assert!(w_solo.bodies[a].integrity < hp_before, "large fauna must retaliate against weak solo strike");
    assert!(
        fe_before - w_solo.objects[f].fauna_energy < 0.05,
        "solo bare-hand strike must only graze large fauna"
    );

    // 2. With enable_combined_force = false, two simultaneous solo hits still fail to combine.
    let (mut w_nocf, a, b, f) = make_scene(false);
    let hp_a = w_nocf.bodies[a].integrity;
    w_nocf.begin_tick();
    w_nocf.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
    w_nocf.apply_agent_action(b, WorldAction::ApplyForceMatter(f));
    w_nocf.finish_tick();
    assert_eq!(w_nocf.total_combined_force_hits, 0);
    assert!(w_nocf.objects[f].alive, "uncombined weak strikes must not defeat large fauna");
    assert!(w_nocf.bodies[a].integrity < hp_a);

    // 3. With enable_combined_force = true, two adults together overpower large fauna & drop 3 meat + 2 sinews.
    let (mut w_coop, a, b, f) = make_scene(true);
    let fauna_id = w_coop.objects[f].id;
    let mut defeated = false;
    let mut drop_pos = (9usize, 8usize);
    for _ in 0..8 {
        drop_pos = (w_coop.objects[f].x, w_coop.objects[f].y);
        w_coop.bodies[a].x = drop_pos.0;
        w_coop.bodies[a].y = drop_pos.1;
        w_coop.bodies[b].x = drop_pos.0;
        w_coop.bodies[b].y = drop_pos.1;
        w_coop.bodies[a].stamina = 1.0;
        w_coop.bodies[b].stamina = 1.0;
        w_coop.bodies[a].integrity = 1.0;
        w_coop.bodies[b].integrity = 1.0;
        w_coop.begin_tick();
        w_coop.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
        w_coop.apply_agent_action(b, WorldAction::ApplyForceMatter(f));
        w_coop.finish_tick();
        if !w_coop.objects[f].alive || w_coop.objects[f].id != fauna_id {
            defeated = true;
            break;
        }
    }
    assert!(defeated, "combined force from two bodies must defeat large fauna");
    assert_eq!(w_coop.total_large_fauna_coop_kills, 1);
    let ti = w_coop.tile_idx(drop_pos.0, drop_pos.1);
    let meat_drops = w_coop.tiles[ti]
        .objects
        .iter()
        .filter(|&&idx| w_coop.objects[idx].alive && w_coop.objects[idx].props.nutrition >= 0.85)
        .count();
    let sinew_drops = w_coop.tiles[ti]
        .objects
        .iter()
        .filter(|&&idx| w_coop.objects[idx].alive && w_coop.objects[idx].props.flexibility >= 0.80)
        .count();
    assert_eq!(meat_drops, 3, "large fauna kill must drop 3 meat");
    assert_eq!(sinew_drops, 2, "large fauna kill must drop 2 sinews");
}

#[test]
fn spatial_body_grid_matches_bruteforce_neighbors() {
    let mut w = World::new(48, 48, WorldPreset::TemperateValley, 2026);
    for _ in 0..40 {
        let dna = Dna::sample_baseline(&mut w.rng);
        let x = w.rng.next_range_usize(48);
        let y = w.rng.next_range_usize(48);
        w.spawn_body(x, y, dna, true);
    }
    w.rebuild_body_grid();

    for &(qx, qy, radius) in &[(0usize, 0usize, 3usize), (15, 22, 4), (47, 47, 4), (24, 24, 2)] {
        let mut grid_hits = Vec::new();
        w.for_each_body_near(qx, qy, radius, |idx| grid_hits.push(idx));
        grid_hits.sort_unstable();

        let mut brute_hits = Vec::new();
        for (idx, b) in w.bodies.iter().enumerate() {
            if b.alive && b.x.abs_diff(qx) <= radius && b.y.abs_diff(qy) <= radius {
                brute_hits.push(idx);
            }
        }
        assert_eq!(
            grid_hits, brute_hits,
            "spatial grid mismatch at ({},{}) r={}",
            qx, qy, radius
        );
    }
}

#[test]
fn signal_emits_for_one_tick_and_respects_enable_signals_toggle() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 401);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let stam_before = w.bodies[a].stamina;

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::EmitSignal([1, 0, 0, 0], 1));
    assert_eq!(w.bodies[a].last_signal, ([1, 0, 0, 0], 1));
    assert_eq!(w.total_signals_emitted, 1);
    assert!(w.bodies[a].stamina < stam_before);
    assert_ne!(w.bodies[a].last_visible_effects & (1 << 23), 0);
    w.finish_tick();

    // Next tick resets the transient acoustic signal.
    w.begin_tick();
    assert_eq!(w.bodies[a].last_signal.1, 0);

    // Control toggle suppresses signal emission.
    w.enable_signals = false;
    w.apply_agent_action(a, WorldAction::EmitSignal([2, 0, 0, 0], 1));
    assert_eq!(w.bodies[a].last_signal.1, 0);
    assert_eq!(w.total_signals_emitted, 1);
}

#[test]
fn surface_mark_persists_weathers_and_respects_enable_marks_toggle() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 402);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let stone_props = MatterProps {
        mass: 0.70,
        hardness: 0.85,
        sharpness: 0.10,
        flexibility: 0.05,
        moisture: 0.10,
        nutrition: 0.0,
        decay: 0.0,
        temperature: 0.45,
        viability: 0.0,
        durability: 0.90,
    };
    let s = w.spawn_object(8, 8, stone_props, MatterKind::RawMatter).unwrap();
    let fauna_props = MatterProps {
        mass: 0.80,
        hardness: 0.30,
        sharpness: 0.05,
        flexibility: 0.50,
        moisture: 0.55,
        nutrition: 0.60,
        decay: 0.0,
        temperature: 0.60,
        viability: 0.0,
        durability: 0.80,
    };
    let f = w.spawn_object(8, 8, fauna_props, MatterKind::Fauna).unwrap();

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::MarkSurface(f, [1, 0, 0, 0], 1));
    assert_eq!(w.objects[f].marks.len, 0, "living fauna must not accept surface marks");

    let stam_before = w.bodies[a].stamina;
    w.apply_agent_action(a, WorldAction::MarkSurface(s, [1, 0, 0, 0], 1));
    assert_eq!(w.objects[s].marks.len, 1);
    assert_eq!(w.objects[s].marks.tokens[0], 1);
    assert_eq!(w.objects[s].marks.clarity, 1.0);
    assert_eq!(w.total_marks_made, 1);
    assert!(w.bodies[a].stamina < stam_before);
    assert_ne!(w.bodies[a].last_visible_effects & (1 << 24), 0);
    w.finish_tick();

    // Mark persists and weathers slowly over time.
    for _ in 0..40 {
        w.begin_tick();
        w.finish_tick();
    }
    assert!(w.objects[s].marks.clarity < 1.0 && w.objects[s].marks.clarity > 0.5);

    // Toggle disables new marks.
    w.enable_marks = false;
    let s2 = w.spawn_object(8, 8, stone_props, MatterKind::RawMatter).unwrap();
    w.begin_tick();
    w.apply_agent_action(a, WorldAction::MarkSurface(s2, [2, 0, 0, 0], 1));
    assert_eq!(w.objects[s2].marks.len, 0);
    assert_eq!(w.total_marks_made, 1);
}

#[test]
fn force_agent_records_last_harmed_by_and_resets_next_tick() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 403);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let b = w.spawn_body(8, 8, dna, true);
    let a_id = w.bodies[a].id;

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::ApplyForceAgent(b));
    assert_eq!(w.bodies[b].last_harmed_by, a_id);
    assert!(w.bodies[b].harm_this_tick > 0.0);
    w.finish_tick();

    w.begin_tick();
    assert_eq!(w.bodies[b].last_harmed_by, 0);
}

#[test]
fn give_carried_transfers_item_sets_provenance_and_respects_toggle() {
    let mut w = World::new(16, 16, WorldPreset::TemperateValley, 501);
    let dna = Dna::sample_baseline(&mut w.rng);
    let a = w.spawn_body(8, 8, dna, true);
    let b = w.spawn_body(9, 8, dna, true);
    let a_id = w.bodies[a].id;
    let food_props = MatterProps {
        mass: 0.20,
        hardness: 0.15,
        sharpness: 0.0,
        flexibility: 0.10,
        moisture: 0.50,
        nutrition: 0.80,
        decay: 0.0,
        temperature: 0.50,
        viability: 0.0,
        durability: 0.50,
    };
    let item = w.spawn_object(8, 8, food_props, MatterKind::RawMatter).unwrap();

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::PickUp(item));
    w.finish_tick();
    assert_eq!(w.bodies[a].carrying, Some(item));

    w.begin_tick();
    w.apply_agent_action(a, WorldAction::GiveCarried(b));
    assert_eq!(w.bodies[a].carrying, None);
    assert_eq!(w.bodies[b].carrying, Some(item));
    assert_eq!(w.objects[item].carried_by, Some(b));
    assert_eq!(w.bodies[b].last_received_from, a_id);
    assert!(w.bodies[b].last_received_nutr > 0.5);
    assert_eq!(w.total_gives, 1);
    assert_eq!(w.total_food_gives, 1);
    assert_ne!(w.bodies[a].last_visible_effects & (1 << 28), 0);
    w.finish_tick();

    // Next tick resets transient receipt provenance.
    w.begin_tick();
    assert_eq!(w.bodies[b].last_received_from, 0);
    assert_eq!(w.bodies[b].last_received_nutr, 0.0);

    // Toggle disables transfer.
    w.enable_give = false;
    w.apply_agent_action(b, WorldAction::GiveCarried(a));
    assert_eq!(w.bodies[b].carrying, Some(item));
    assert_eq!(w.bodies[a].carrying, None);
    assert_eq!(w.total_gives, 1);
}

#[test]
fn huddling_adjacent_warm_bodies_reduces_cold_loss() {
    let make_world = |huddle: bool| {
        let mut w = World::new(16, 16, WorldPreset::HarshWinter, 502);
        let mut dna = Dna::sample_baseline(&mut w.rng);
        dna.cold_tolerance = 1.0;
        let a = w.spawn_body(8, 8, dna, true);
        if huddle {
            w.spawn_body(8, 8, dna, true);
            w.spawn_body(9, 8, dna, true);
            w.spawn_body(8, 9, dna, true);
        }
        // Force cold tile ambient temperature across the center patch.
        for t in &mut w.tiles {
            t.base_temp_offset = -0.35;
            t.temp = 0.12;
        }
        w.bodies[a].warmth = 0.65;
        for b in &mut w.bodies {
            b.warmth = 0.65;
        }
        for _ in 0..10 {
            w.begin_tick();
            for b in &mut w.bodies {
                b.energy = 0.90;
            }
            w.finish_tick();
        }
        w.bodies[a].warmth
    };

    let w_huddle = make_world(true);
    let w_alone = make_world(false);
    assert!(
        w_huddle > w_alone + 0.01,
        "huddling with adjacent warm bodies must retain more warmth ({} vs {})",
        w_huddle,
        w_alone
    );
}

#[test]
fn large_fauna_flanking_within_two_ticks_combines_force_for_two_distinct_bodies_only() {
    let make_scene = |enable_cf: bool| {
        let mut w = World::new(16, 16, WorldPreset::ColdSteppe, 503);
        w.enable_combined_force = enable_cf;
        let mut dna = Dna::sample_baseline(&mut w.rng);
        dna.base_frame = 1.0;
        let a = w.spawn_body(8, 8, dna, true);
        let b = w.spawn_body(8, 8, dna, true);
        let fauna_props = MatterProps {
            mass: 1.65,
            hardness: 0.35,
            sharpness: 0.15,
            flexibility: 0.55,
            moisture: 0.60,
            nutrition: 0.95,
            decay: 0.0,
            temperature: 0.62,
            viability: 0.0,
            durability: 0.85,
        };
        let f = w.spawn_object(9, 8, fauna_props, MatterKind::Fauna).unwrap();
        (w, a, b, f)
    };

    // 1. Same actor striking twice in consecutive ticks still fails & gets retaliated against.
    let (mut w_same, a, _b, f) = make_scene(true);
    w_same.begin_tick();
    w_same.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
    w_same.finish_tick();
    assert!(w_same.objects[f].recent_force_ttl > 0);
    let hp_mid = w_same.bodies[a].integrity;
    w_same.bodies[a].stamina = 1.0;
    w_same.begin_tick();
    w_same.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
    w_same.finish_tick();
    assert!(w_same.bodies[a].integrity < hp_mid, "same actor repeat strike must still draw retaliation");
    assert_eq!(w_same.total_combined_force_hits, 0);

    // 2. Second distinct actor striking on tick t+1 flanks and combines force (stagger kill works!).
    let (mut w_flank, a, b, f) = make_scene(true);
    let fid = w_flank.objects[f].id;
    let mut defeated = false;
    for step in 0..8 {
        w_flank.bodies[a].stamina = 1.0;
        w_flank.bodies[b].stamina = 1.0;
        w_flank.bodies[a].integrity = 1.0;
        w_flank.bodies[b].integrity = 1.0;
        w_flank.begin_tick();
        if step % 2 == 0 {
            w_flank.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
        } else {
            w_flank.apply_agent_action(b, WorldAction::ApplyForceMatter(f));
        }
        w_flank.finish_tick();
        if !w_flank.objects[f].alive || w_flank.objects[f].id != fid {
            defeated = true;
            break;
        }
    }
    assert!(defeated, "alternating strikes by two distinct bodies must flank and defeat large fauna");
    assert!(w_flank.total_combined_force_hits >= 1);
    assert_eq!(w_flank.total_large_fauna_coop_kills, 1);

    // 3. enable_combined_force = false blocks flanking.
    let (mut w_nocf, a, b, f) = make_scene(false);
    w_nocf.begin_tick();
    w_nocf.apply_agent_action(a, WorldAction::ApplyForceMatter(f));
    w_nocf.finish_tick();
    w_nocf.begin_tick();
    w_nocf.apply_agent_action(b, WorldAction::ApplyForceMatter(f));
    w_nocf.finish_tick();
    assert_eq!(w_nocf.total_combined_force_hits, 0);
    assert!(w_nocf.objects[f].alive);
}
