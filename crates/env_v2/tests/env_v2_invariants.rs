use env_v2::{AlienChemistryEnv, AlienRegime, MacroArenaEnv, WildernessAdapter};
use mind_core::v2::{MacroHumanMind, UniversalMind, UniversalObservation, CUE_DIM};
use world_core::{Dna, World, WorldPreset};

#[test]
fn alien_world_deterministic_replay_and_regime_inversion() {
    let run = || {
        let mut env = AlienChemistryEnv::new(4, AlienRegime::RegimeA, 777);
        let mut minds: Vec<MacroHumanMind> = (0..4).map(|_| MacroHumanMind::new()).collect();
        let mut obs = UniversalObservation::default();
        for t in 0..80u64 {
            for i in 0..4 {
                if !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                let choice = minds[i].decide(&obs, t * 31 + i as u64);
                let opt = obs.options[choice];
                env.apply_action(i, opt);
            }
            env.step_end();
            for i in 0..4 {
                if env.agents[i].alive {
                    env.fill_observation(i, &mut obs);
                    minds[i].observe_outcome(&obs);
                }
            }
        }
        env.state_hash()
    };
    assert_eq!(run(), run(), "AlienChemistryEnv must be bit-identical deterministic");
}

#[test]
fn macro_arena_deterministic_replay_and_coop_quarry_mechanics() {
    let run = || {
        let mut env = MacroArenaEnv::new(6, 888);
        let mut minds: Vec<MacroHumanMind> = (0..6).map(|_| MacroHumanMind::new()).collect();
        let mut obs = UniversalObservation::default();
        for t in 0..80u64 {
            env.begin_tick();
            for i in 0..6 {
                if !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                let choice = minds[i].decide(&obs, t * 47 + i as u64);
                env.apply_action(i, &obs, choice);
            }
            env.finish_tick();
            for i in 0..6 {
                if env.agents[i].alive {
                    env.fill_observation(i, &mut obs);
                    minds[i].observe_outcome(&obs);
                }
            }
        }
        env.state_hash()
    };
    assert_eq!(run(), run(), "MacroArenaEnv must be bit-identical deterministic");

    // Verify solo quarry fails, while 2 distinct bodies extracting succeed.
    let mut arena = MacroArenaEnv::new(2, 999);
    arena.agents[0].loc = 1;
    arena.agents[1].loc = 1;
    let mut obs = UniversalObservation::default();

    arena.begin_tick();
    arena.fill_observation(0, &mut obs);
    let extract_idx = obs.options.iter().position(|o| o.verb == 1).unwrap();
    arena.apply_action(0, &obs, extract_idx);
    arena.finish_tick();
    assert_eq!(arena.stats.coop_extractions, 0, "solo quarry extraction must not succeed");

    arena.begin_tick();
    arena.fill_observation(1, &mut obs);
    let extract_idx = obs.options.iter().position(|o| o.verb == 1).unwrap();
    arena.apply_action(1, &obs, extract_idx);
    arena.finish_tick();
    assert_eq!(arena.stats.coop_extractions, 1, "second distinct extractor within 2 ticks must trigger coop quarry");
    assert!(arena.agents[1].carrying_food >= 2);
}

#[test]
fn wilderness_adapter_bridges_world_core_to_macro_human_mind() {
    let mut world = World::new(24, 24, WorldPreset::TemperateValley, 555);
    for _ in 0..4 {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = world.rng.next_range_usize(24);
        let y = world.rng.next_range_usize(24);
        world.spawn_body(x, y, dna, true);
    }
    let mut minds: Vec<MacroHumanMind> = (0..4).map(|_| MacroHumanMind::new()).collect();
    let mut obs = UniversalObservation::default();
    for t in 0..60u64 {
        world.begin_tick();
        for i in 0..4 {
            if !world.bodies[i].alive {
                continue;
            }
            WildernessAdapter::fill_observation(&world, i, &mut obs);
            assert!(!obs.options.is_empty());
            let choice = minds[i].decide(&obs, t * 59 + i as u64);
            let (wact, verb) = WildernessAdapter::to_world_action(&obs, choice);
            world.bodies[i].last_visible_schema = verb;
            world.apply_agent_action(i, wact);
        }
        world.finish_tick();
        for i in 0..4 {
            if world.bodies[i].alive {
                WildernessAdapter::fill_observation(&world, i, &mut obs);
                minds[i].observe_outcome(&obs);
            }
        }
    }
    assert!(minds.iter().any(|m| m.telemetry().concepts_active > 0));
}

#[test]
fn macro_arena_multigen_reproduction_deterministic_and_bounded() {
    use env_v2::MAX_ARENA_POP;
    let run = || {
        let mut env = MacroArenaEnv::new(12, 1234);
        env.enable_reproduction = true;
        // Start founders near reproductive age so 450 ticks exercises turnover & gen1+ care.
        for ag in &mut env.agents {
            ag.age_ticks = 210;
        }
        let mut minds: Vec<MacroHumanMind> =
            (0..MAX_ARENA_POP).map(|_| MacroHumanMind::new()).collect();
        let mut obs = UniversalObservation::default();
        let mut born = [false; MAX_ARENA_POP];
        for t in 0..450u64 {
            env.begin_tick();
            for i in 0..env.agents.len() {
                if !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                let c = minds[i].decide(&obs, t * 61 + i as u64);
                env.apply_action(i, &obs, c);
            }
            env.finish_tick();
            born.fill(false);
            for ev in &env.births_this_tick {
                born[ev.slot_idx] = true;
                minds[ev.slot_idx] = MacroHumanMind::new();
            }
            for i in 0..env.agents.len() {
                if born[i] || !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                minds[i].observe_outcome(&obs);
            }
            assert!(env.agents.len() <= MAX_ARENA_POP);
        }
        (env.state_hash(), env.stats.births, env.stats.max_generation)
    };
    let (h1, b1, g1) = run();
    let (h2, b2, g2) = run();
    assert_eq!((h1, b1, g1), (h2, b2, g2), "multi-gen MacroArenaEnv must be bit-identical deterministic");
    assert!(b1 > 0, "expected births during 450 ticks with reproduction enabled");
    assert!(g1 >= 1, "expected max_generation >= 1");
}

#[test]
fn crisis_frontier_deterministic_replay_and_asymmetric_mechanics() {
    use env_v2::{CrisisFrontierEnv, MAX_CRISIS_POP};
    let run = || {
        let mut env = CrisisFrontierEnv::new(8, 2027);
        env.enable_reproduction = true;
        let mut minds: Vec<MacroHumanMind> =
            (0..MAX_CRISIS_POP).map(|_| MacroHumanMind::new()).collect();
        let mut obs = UniversalObservation::default();
        let mut born = [false; MAX_CRISIS_POP];
        for t in 0..160u64 {
            env.begin_tick();
            for i in 0..env.agents.len() {
                if !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                let c = minds[i].decide(&obs, t * 71 + i as u64);
                env.apply_action(i, &obs, c);
            }
            env.finish_tick();
            born.fill(false);
            for ev in &env.births_this_tick {
                born[ev.slot_idx] = true;
                minds[ev.slot_idx] = MacroHumanMind::new();
            }
            for i in 0..env.agents.len() {
                if born[i] || !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                minds[i].observe_outcome(&obs);
            }
        }
        env.state_hash()
    };
    assert_eq!(run(), run(), "CrisisFrontierEnv must be bit-identical deterministic");

    // Verify hazard damages exposed loc while Shelter Cave (loc 0) is immune & mark weathers.
    let mut env = CrisisFrontierEnv::new(2, 42);
    let hl = env.hazard_loc;
    env.agents[0].loc = 0; // Shelter Cave
    env.agents[1].loc = hl; // Hazard loc
    let mut obs = UniversalObservation::default();
    env.begin_tick();
    env.fill_observation(0, &mut obs);
    let mark_idx = obs.options.iter().position(|o| o.verb == 4).unwrap();
    env.apply_action(0, &obs, mark_idx);
    env.finish_tick();
    assert_eq!(env.agents[0].integrity, 1.0, "Shelter Cave must be immune to roaming hazard");
    assert!(env.agents[1].integrity < 0.85, "agent standing in hazard_loc must take integrity damage");
    assert!(env.cave_mark_clarity < 1.0 && env.cave_mark_clarity > 0.9, "surface mark must weather naturally");
}

/// Runs four ticks with two people where only `speaker` makes one sound, in the first tick.
/// Returns whether the other one heard it at each decision.
fn heard_at_each_decision(
    speaker: usize,
    mut begin: impl FnMut(),
    mut perceive: impl FnMut(usize, &mut UniversalObservation) -> bool,
    mut speak: impl FnMut(usize, &UniversalObservation),
    mut finish: impl FnMut(),
) -> Vec<bool> {
    let mut heard = Vec::new();
    let mut obs = UniversalObservation::default();
    for tick in 0..4 {
        begin();
        for i in 0..2 {
            let hears = perceive(i, &mut obs);
            if i != speaker {
                heard.push(hears);
            } else if tick == 0 {
                speak(i, &obs);
            }
        }
        finish();
    }
    heard
}

/// Everyone in earshot must hear a sound when making exactly one decision, whether their turn
/// comes before or after the speaker's.
#[test]
fn a_sound_is_heard_at_exactly_one_decision_whatever_the_turn_order() {
    use env_v2::CrisisFrontierEnv;
    use std::cell::RefCell;
    use world_core::WorldAction;

    for speaker in 0..2 {
        let crisis = RefCell::new(CrisisFrontierEnv::new(2, 5));
        let arena = RefCell::new(MacroArenaEnv::new(2, 5));
        let wild = RefCell::new(World::new(24, 24, WorldPreset::TemperateValley, 1));
        for x in [10, 12] {
            let mut w = wild.borrow_mut();
            let dna = Dna::sample_baseline(&mut w.rng);
            w.spawn_body(x, 10, dna, true);
        }
        let in_crisis = heard_at_each_decision(
            speaker,
            || crisis.borrow_mut().begin_tick(),
            |i, obs| {
                crisis.borrow().fill_observation(i, obs);
                obs.cues[0] > 0.0
            },
            |i, obs| {
                let choice = obs.options.iter().position(|o| o.verb == 3 && o.param == 1).unwrap();
                crisis.borrow_mut().apply_action(i, obs, choice);
            },
            || crisis.borrow_mut().finish_tick(),
        );
        let in_arena = heard_at_each_decision(
            speaker,
            || arena.borrow_mut().begin_tick(),
            |i, obs| {
                arena.borrow().fill_observation(i, obs);
                obs.cues[0] > 0.0
            },
            |i, obs| {
                let choice = obs.options.iter().position(|o| o.verb == 5 && o.param == 1).unwrap();
                arena.borrow_mut().apply_action(i, obs, choice);
            },
            || arena.borrow_mut().finish_tick(),
        );
        let in_wilderness = heard_at_each_decision(
            speaker,
            || wild.borrow_mut().begin_tick(),
            |i, obs| {
                WildernessAdapter::fill_observation(&wild.borrow(), i, obs);
                obs.cues[0] > 0.0
            },
            |i, _| wild.borrow_mut().apply_agent_action(i, WorldAction::EmitSignal([1, 0, 0, 0], 1)),
            || wild.borrow_mut().finish_tick(),
        );
        let once = [false, true, false, false];
        assert_eq!(in_crisis, once, "crisis world, speaker {speaker}");
        assert_eq!(in_arena, once, "arena, speaker {speaker}");
        assert_eq!(in_wilderness, once, "wilderness, speaker {speaker}");
    }
}

/// Sounds and marks at a place are cues. They must leave a person's own situation and the looks
/// of other people exactly as they were, or every sound would seem to be a new situation.
#[test]
fn sounds_and_place_marks_are_cues_and_nothing_else() {
    use env_v2::CrisisFrontierEnv;
    use world_core::WorldAction;

    let same_but_for_cues = |quiet: &UniversalObservation, cued: &UniversalObservation, cue: usize| {
        assert_eq!(quiet.cues, [0.0; CUE_DIM]);
        assert!(cued.cues[cue] > 0.5, "cue {cue} missing: {:?}", cued.cues);
        assert_eq!(quiet.self_features, cued.self_features);
        for (a, b) in quiet.entities.iter().zip(&cued.entities).filter(|(a, _)| a.is_agent) {
            assert_eq!(a.features, b.features);
        }
    };
    let (mut quiet, mut cued) = (UniversalObservation::default(), UniversalObservation::default());
    for token in 1..=2u8 {
        let cue = token as usize - 1;

        let mut crisis = CrisisFrontierEnv::new(2, 5);
        for a in &mut crisis.agents {
            a.loc = 0;
        }
        crisis.fill_observation(0, &mut quiet);
        crisis.agents[1].last_signal = token;
        crisis.fill_observation(0, &mut cued);
        same_but_for_cues(&quiet, &cued, cue);
        crisis.agents[1].last_signal = 0;
        crisis.cave_mark_token = token;
        crisis.cave_mark_clarity = 1.0;
        crisis.fill_observation(0, &mut cued);
        same_but_for_cues(&quiet, &cued, 2 + cue);

        let mut arena = MacroArenaEnv::new(2, 5);
        for a in &mut arena.agents {
            a.loc = 0;
        }
        arena.fill_observation(0, &mut quiet);
        arena.agents[1].last_signal = token;
        arena.fill_observation(0, &mut cued);
        same_but_for_cues(&quiet, &cued, cue);

        let listen = |speak: bool, out: &mut UniversalObservation| {
            let mut wild = World::new(24, 24, WorldPreset::TemperateValley, 1);
            for x in [10, 12] {
                let dna = Dna::sample_baseline(&mut wild.rng);
                wild.spawn_body(x, 10, dna, true);
            }
            wild.begin_tick();
            let sound = if speak { ([token, 0, 0, 0], 1) } else { ([0; 4], 0) };
            wild.apply_agent_action(1, WorldAction::EmitSignal(sound.0, sound.1));
            wild.finish_tick();
            WildernessAdapter::fill_observation(&wild, 0, out);
        };
        listen(false, &mut quiet);
        listen(true, &mut cued);
        same_but_for_cues(&quiet, &cued, cue);
    }
}

/// A laden plant and a stripped one do not look the same, and only that one trait tells them apart.
#[test]
fn eyes_can_tell_a_full_plant_from_a_stripped_one() {
    let mut world = World::new(24, 24, WorldPreset::ALL[0], 3);
    let dna = Dna::sample_baseline(&mut world.rng);
    let slot = world.spawn_body(12, 12, dna, true);
    world.rebuild_body_grid();
    let plant_in = |world: &World| {
        let mut obs = UniversalObservation::default();
        WildernessAdapter::fill_observation(world, slot, &mut obs);
        let p = obs.entities.iter().find(|e| !e.is_agent && e.features[10] > 0.5).copied();
        p.expect("a plant is in view")
    };
    let plant = plant_in(&world).handle;
    let look = |world: &mut World, growth: f32| {
        world.objects[plant].growth = growth;
        plant_in(world).features
    };
    let (full, stripped) = (look(&mut world, 0.9), look(&mut world, 0.2));
    let differ: Vec<usize> = (0..full.len()).filter(|&k| full[k] != stripped[k]).collect();
    assert_eq!(differ.len(), 1);
    world.enable_fullness_sight = false;
    assert_eq!(look(&mut world, 0.9), look(&mut world, 0.2));
}

/// With more to see than one can take in, people see the nearest things, as many on every side.
#[test]
fn eyes_look_to_every_side_alike() {
    let mut world = World::new(24, 24, WorldPreset::ALL[0], 3);
    let dna = Dna::sample_baseline(&mut world.rng);
    let slot = world.spawn_body(12, 12, dna, true);
    world.rebuild_body_grid();
    for near in 0..=4usize {
        // One thing on every tile that is at least this far away, and nothing closer.
        for (i, tile) in world.tiles.iter_mut().enumerate() {
            let away = (i % 24).abs_diff(12).max((i / 24).abs_diff(12));
            tile.objects = if away >= near { vec![i % 50] } else { vec![] };
        }
        world.objects[..50].iter_mut().for_each(|o| o.alive = true);
        let mut obs = UniversalObservation::default();
        WildernessAdapter::fill_observation(&world, slot, &mut obs);
        let farthest = obs.entities.iter().map(|e| e.dist_norm).fold(0.0, f32::max);
        assert!(farthest <= near.max(2) as f32 / 4.0, "the nearest come first");
        let side = |f: &dyn Fn([f32; 2]) -> bool| obs.entities.iter().filter(|e| f(e.dir)).count();
        let east_west = [side(&|d| d[0] > 0.0), side(&|d| d[0] < 0.0)];
        let south_north = [side(&|d| d[1] > 0.0), side(&|d| d[1] < 0.0)];
        for [a, b] in [east_west, south_north] {
            assert!(a.abs_diff(b) <= 1, "from {near} on: {east_west:?} {south_north:?}");
        }
    }
}

/// Others can see what someone does, and to what.
#[test]
fn one_can_see_what_someone_has_their_hands_on() {
    let mut world = World::new(24, 24, WorldPreset::ALL[0], 3);
    let [a, b] = [12, 14].map(|x| {
        let dna = Dna::sample_baseline(&mut world.rng);
        world.spawn_body(x, 12, dna, true)
    });
    world.rebuild_body_grid();
    let mut obs = UniversalObservation::default();
    WildernessAdapter::fill_observation(&world, a, &mut obs);
    let with_target = |o: &mind_core::v2::ActionOption| {
        o.target_slot.is_some_and(|s| !obs.entities[s as usize].is_agent)
    };
    let choice = obs.options.iter().position(with_target).expect("something to deal with");
    let done = obs.options[choice];
    WildernessAdapter::let_it_be_seen(&mut world, a, &obs, choice);
    let mut seen = UniversalObservation::default();
    WildernessAdapter::fill_outcome_observation(&world, b, &mut seen);
    let other = seen.entities.iter().find(|e| e.is_agent).expect("they see each other");
    assert_eq!((other.last_verb, other.last_target), (done.verb, obs.target_of(done)));
}

/// Someone who has just been born, or has just arrived, looks and feels as well as they are. If
/// it took them a moment, whatever they did first would seem to have made them well.
#[test]
fn people_look_and_feel_as_well_as_they_are_from_the_first_moment() {
    for adult in [true, false] {
        let mut world = World::new(24, 24, WorldPreset::ALL[0], 3);
        let [a, b] = [12, 13].map(|x| {
            let dna = Dna::sample_baseline(&mut world.rng);
            world.spawn_body(x, 12, dna, adult)
        });
        world.rebuild_body_grid();
        let look = |world: &World| {
            let mut obs = UniversalObservation::default();
            WildernessAdapter::fill_observation(world, a, &mut obs);
            let other = obs.entities.iter().find(|e| e.handle == b && e.is_agent).unwrap();
            [other.apparent_state, other.features[9], obs.feelings.comfort]
        };
        let at_first = look(&world);
        world.begin_tick();
        world.finish_tick();
        for (first, then) in at_first.iter().zip(look(&world)) {
            assert!((first - then).abs() < 0.02, "adult: {adult}, {first} became {then}");
        }
    }
}

#[test]
fn coop_frontier_deterministic_replay_and_heavy_quarry_physics() {
    use env_v2::{CoopFrontierEnv, MAX_COOP_POP};
    let run = || {
        let mut env = CoopFrontierEnv::new(8, 3033);
        env.enable_reproduction = true;
        let mut minds: Vec<MacroHumanMind> =
            (0..MAX_COOP_POP).map(|_| MacroHumanMind::new()).collect();
        let mut obs = UniversalObservation::default();
        let mut born = [false; MAX_COOP_POP];
        for t in 0..160u64 {
            env.begin_tick();
            for i in 0..env.agents.len() {
                if !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                let c = minds[i].decide(&obs, t * 83 + i as u64);
                env.apply_action(i, &obs, c);
            }
            env.finish_tick();
            born.fill(false);
            for ev in &env.births_this_tick {
                born[ev.slot_idx] = true;
                minds[ev.slot_idx] = MacroHumanMind::new();
            }
            for i in 0..env.agents.len() {
                if born[i] || !env.agents[i].alive {
                    continue;
                }
                env.fill_observation(i, &mut obs);
                minds[i].observe_outcome(&obs);
            }
        }
        env.state_hash()
    };
    assert_eq!(run(), run(), "CoopFrontierEnv must be bit-identical deterministic");

    // Verify solo quarry fails (0 energy gain) while 2 distinct bodies within 2 ticks reward both.
    let mut env = CoopFrontierEnv::new(3, 55);
    let ql = env.quarry_loc;
    env.agents[0].loc = ql;
    env.agents[0].energy = 0.50;
    env.agents[1].loc = ql;
    env.agents[1].energy = 0.50;
    env.agents[2].loc = 0; // Listener at Base Camp
    let mut obs = UniversalObservation::default();

    // Tick 1: Agent 0 tries solo Extract at quarry -> yields 0 energy, sets pending window.
    env.begin_tick();
    env.fill_observation(0, &mut obs);
    let ex_idx = obs.options.iter().position(|o| o.verb == 1).unwrap();
    env.apply_action(0, &obs, ex_idx);
    // Agent 1 emits signal token 1 from quarry valley (loc ql).
    env.fill_observation(1, &mut obs);
    let sig_idx = obs.options.iter().position(|o| o.verb == 3 && o.param == 1).unwrap();
    env.apply_action(1, &obs, sig_idx);
    env.finish_tick();
    assert_eq!(env.stats.coop_extractions, 0, "solo extraction must not lift heavy quarry");
    assert_eq!(env.stats.solo_quarry_attempts, 1);
    assert!(env.agents[0].energy < 0.50, "solo quarry attempt must not grant energy");

    // Tick 2: Listener at Base Camp symmetrically hears token 1 from quarry valley ql,
    // and Agent 1 extracts at quarry_loc within 2 ticks -> BOTH Agent 0 and Agent 1 gain +0.42 energy + 1 food!
    env.begin_tick();
    env.fill_observation(2, &mut obs);
    assert_eq!(
        obs.cues[ql - 1],
        1.0,
        "listener at Base Camp must hear token 1 from valley ql in cues[ql-1]"
    );
    env.fill_observation(1, &mut obs);
    let ex_idx = obs.options.iter().position(|o| o.verb == 1).unwrap();
    env.apply_action(1, &obs, ex_idx);
    env.finish_tick();
    assert_eq!(env.stats.coop_extractions, 1, "second distinct body within 2 ticks must complete heavy quarry lift");
    assert!(env.agents[0].energy > 0.85 && env.agents[0].carrying_food == 1);
    assert!(env.agents[1].energy > 0.85 && env.agents[1].carrying_food == 1);
}


