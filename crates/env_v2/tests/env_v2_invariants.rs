use env_v2::{AlienChemistryEnv, AlienRegime, MacroArenaEnv, WildernessAdapter};
use mind_core::v2::{MacroHumanMind, UniversalMind, UniversalObservation};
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

#[test]
fn crisis_and_wilderness_expose_two_ear_directional_acoustics() {
    // Part A: CrisisFrontierEnv encodes heard token by source ridge (locs 1..=3) in ambient_cues[0..6]
    //         and Shelter Cave weathered marks in ambient_cues[6..8].
    let mut env = env_v2::CrisisFrontierEnv::new(3, 99);
    env.agents[0].loc = 0; // Listener in Shelter Cave
    env.agents[1].loc = 2; // Speaker A at South Valley (loc 2 -> ridge idx 1)
    env.agents[2].loc = 3; // Speaker B at East Basin (loc 3 -> ridge idx 2)
    env.begin_tick();
    env.agents[1].last_signal = 1;
    env.agents[2].last_signal = 2;
    env.cave_mark_token = 1;
    env.cave_mark_clarity = 0.80;

    let mut obs = UniversalObservation::default();
    env.fill_observation(0, &mut obs);
    assert_eq!(obs.ambient_cues[1], 1.0, "token 1 from loc 2 must set ambient_cues[1]");
    assert_eq!(obs.ambient_cues[5], 1.0, "token 2 from loc 3 must set ambient_cues[5]");
    assert!(
        obs.ambient_cues[6] > 0.75,
        "Shelter Cave mark 1 must appear in ambient_cues[6], got {}",
        obs.ambient_cues[6]
    );
    assert_eq!(obs.ambient_cues[0], 0.0, "silent ridge 1 must remain 0.0");

    // Part B: WildernessAdapter encodes nearest vocalizer's cardinal direction in ambient_cues[4..8].
    let mut world = World::new(24, 24, WorldPreset::TemperateValley, 77);
    let dna = Dna::sample_baseline(&mut world.rng);
    let listener = world.spawn_body(10, 10, dna, true);
    let speaker = world.spawn_body(13, 10, dna, true); // +x direction, dist=3 <= HEAR_RADIUS
    world.begin_tick();
    world.bodies[speaker].last_signal = ([1, 0, 0, 0], 1);

    let mut wobs = UniversalObservation::default();
    WildernessAdapter::fill_observation(&world, listener, &mut wobs);
    assert_eq!(wobs.ambient_cues[0], 1.0, "heard token 1 must set ambient_cues[0]");
    assert_eq!(wobs.ambient_cues[4], 1.0, "speaker at +x must set ambient_cues[4]");
    assert_eq!(wobs.ambient_cues[5], 0.0, "opposite -x sector must remain 0.0");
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
        obs.ambient_cues[ql - 1],
        1.0,
        "listener at Base Camp must hear token 1 from valley ql in ambient_cues[ql-1]"
    );
    env.fill_observation(1, &mut obs);
    let ex_idx = obs.options.iter().position(|o| o.verb == 1).unwrap();
    env.apply_action(1, &obs, ex_idx);
    env.finish_tick();
    assert_eq!(env.stats.coop_extractions, 1, "second distinct body within 2 ticks must complete heavy quarry lift");
    assert!(env.agents[0].energy > 0.85 && env.agents[0].carrying_food == 1);
    assert!(env.agents[1].energy > 0.85 && env.agents[1].carrying_food == 1);
}


