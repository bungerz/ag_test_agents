use mind_core::v2::{
    lifespan_plasticity, mix64, ActionOption, MacroHumanMind, MacroMindConfig, PerceivedEntity,
    UniversalMind, UniversalObservation, ENTITY_FEAT_DIM, MAX_CONCEPTS, MAX_HABITS, MAX_MODELS,
};
use mind_core::FeelingSignals;

fn pseudo_f32(seed: &mut u64) -> f32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 40) as f32) * (1.0 / (1u64 << 24) as f32)
}

#[test]
fn v2_blank_at_birth_and_plasticity_curve() {
    let mind = MacroHumanMind::new();
    let tel = mind.telemetry();
    assert_eq!(tel.concepts_active, 0);
    assert_eq!(tel.models_active, 0);
    assert_eq!(tel.habits_active, 0);
    assert_eq!(tel.faces_known, 0);

    let p_child = lifespan_plasticity(0.05);
    let p_adult = lifespan_plasticity(0.75);
    assert!(p_child > 0.75 && p_adult < 0.30 && p_child > p_adult * 2.5);
}

#[test]
fn v2_salience_discovers_hidden_causal_dimensions_amid_distractors() {
    let mut mind = MacroHumanMind::new();
    let mut rng = 0x1234_5678_9abc_def0u64;
    let mut energy = 0.55f32;

    for t in 0..160u64 {
        let mut ents = Vec::new();
        for slot in 0..4usize {
            let mut feat = [0.0f32; ENTITY_FEAT_DIM];
            for k in 0..ENTITY_FEAT_DIM {
                feat[k] = pseudo_f32(&mut rng);
            }
            if slot == 0 {
                feat[4] = 0.88;
                feat[11] = 0.15; // nutritious
            } else if slot == 1 {
                feat[4] = 0.88;
                feat[11] = 0.88; // toxic
            } else {
                feat[4] = 0.18;
            }
            ents.push(PerceivedEntity {
                handle: slot + 1,
                dist_norm: 0.0,
                features: feat,
                ..Default::default()
            });
        }
        let options: Vec<ActionOption> = (0..4u16)
            .map(|s| ActionOption {
                verb: 0,
                target_slot: Some(s),
                param: 0,
            })
            .collect();
        let obs = UniversalObservation {
            tick: t,
            age_ratio: 0.05,
            homeostasis: [energy, 0.8, 0.85, 0.9],
            feelings: FeelingSignals {
                curiosity: 0.6,
                comfort: energy * 0.5 + 0.4,
                ..Default::default()
            },
            entities: ents.clone(),
            options,
            ..Default::default()
        };
        let choice = mind.decide(&obs, t.wrapping_mul(131) + 7);
        let picked = &ents[choice];
        let mut next_energy = (energy - 0.02).max(0.1);
        let mut next_integ = 0.85f32;
        if picked.features[4] > 0.6 && picked.features[11] < 0.4 {
            next_energy = (next_energy + 0.30).min(1.0);
        } else if picked.features[4] > 0.6 && picked.features[11] >= 0.4 {
            next_integ = 0.60;
        }
        let next_obs = UniversalObservation {
            tick: t + 1,
            age_ratio: 0.05,
            homeostasis: [next_energy, 0.8, next_integ, 0.9],
            feelings: FeelingSignals {
                curiosity: 0.6,
                comfort: next_energy * 0.5 + next_integ * 0.4,
                ..Default::default()
            },
            entities: ents,
            options: vec![],
            ..Default::default()
        };
        mind.observe_outcome(&next_obs);
        energy = next_energy;
    }

    let w = mind.salience_weights();
    let distractor_mean: f32 = (0..ENTITY_FEAT_DIM)
        .filter(|&k| k != 4 && k != 11)
        .map(|k| w[k])
        .sum::<f32>()
        / 14.0;
    assert!(
        w[4] > distractor_mean * 1.4 && w[11] > distractor_mean * 1.4,
        "salience must rank causal dims f[4]={:.2} and f[11]={:.2} above distractor mean={:.2}",
        w[4],
        w[11],
        distractor_mean
    );
}

#[test]
fn v2_system1_habit_crystallizes_and_surprise_wakes_system2_on_inversion() {
    let mut mind = MacroHumanMind::new();
    let mut rng = 0xfeed_face_cafe_1111u64;

    let make_ents = |rng: &mut u64| -> Vec<PerceivedEntity> {
        let mut a = [0.0f32; ENTITY_FEAT_DIM];
        let mut b = [0.0f32; ENTITY_FEAT_DIM];
        for k in 0..ENTITY_FEAT_DIM {
            a[k] = pseudo_f32(rng) * 0.3;
            b[k] = pseudo_f32(rng) * 0.3;
        }
        a[4] = 0.92;
        a[9] = 0.08;
        b[4] = 0.08;
        b[9] = 0.92;
        vec![
            PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: a,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 2,
                dist_norm: 0.0,
                features: b,
                ..Default::default()
            },
        ]
    };

    let options = vec![
        ActionOption {
            verb: 0,
            target_slot: Some(0),
            param: 0,
        },
        ActionOption {
            verb: 0,
            target_slot: Some(1),
            param: 0,
        },
    ];

    // Phase A: slot 0 (f[4] high) is good, slot 1 (f[9] high) hurts.
    for t in 0..120u64 {
        let ents = make_ents(&mut rng);
        let obs = UniversalObservation {
            tick: t,
            age_ratio: 0.10,
            homeostasis: [0.55, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                curiosity: 0.4,
                comfort: 0.72,
                ..Default::default()
            },
            entities: ents.clone(),
            options: options.clone(),
            ..Default::default()
        };
        let c = mind.decide(&obs, t * 73 + 5);
        let (ne, ni) = if c == 0 { (0.85, 0.90) } else { (0.52, 0.65) };
        mind.observe_outcome(&UniversalObservation {
            tick: t + 1,
            age_ratio: 0.10,
            homeostasis: [ne, 0.85, ni, 0.90],
            feelings: FeelingSignals {
                curiosity: 0.4,
                comfort: 0.72,
                ..Default::default()
            },
            entities: ents,
            options: vec![],
            ..Default::default()
        });
    }
    let tel_a = mind.telemetry();
    assert!(
        tel_a.habit_fires > 20,
        "System 1 second-nature habits should fire repeatedly once crystallized, got {}",
        tel_a.habit_fires
    );
    let pre_surprise = tel_a.surprise_ema;

    // Phase B: Sudden inversion! Slot 0 now hurts sharply, slot 1 gives energy.
    let mut peak_surprise = pre_surprise;
    for t in 120..135u64 {
        let ents = make_ents(&mut rng);
        let obs = UniversalObservation {
            tick: t,
            age_ratio: 0.65,
            homeostasis: [0.55, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                curiosity: 0.4,
                comfort: 0.72,
                ..Default::default()
            },
            entities: ents.clone(),
            options: options.clone(),
            ..Default::default()
        };
        let c = mind.decide(&obs, t * 73 + 5);
        let (ne, ni) = if c == 1 { (0.85, 0.90) } else { (0.45, 0.55) };
        mind.observe_outcome(&UniversalObservation {
            tick: t + 1,
            age_ratio: 0.65,
            homeostasis: [ne, 0.85, ni, 0.90],
            feelings: FeelingSignals {
                curiosity: 0.4,
                comfort: 0.72,
                ..Default::default()
            },
            entities: ents,
            options: vec![],
            ..Default::default()
        });
        peak_surprise = peak_surprise.max(mind.telemetry().surprise_ema);
    }
    assert!(
        peak_surprise > pre_surprise * 1.8 && peak_surprise >= 0.18,
        "regime inversion must spike surprise ({:.3} -> {:.3}) to wake System 2",
        pre_surprise,
        peak_surprise
    );
}

#[test]
fn v2_bounded_memory_and_face_expectation_violation() {
    let mut mind = MacroHumanMind::new_with_config(MacroMindConfig::default());
    let mut rng = 0xabcd_1234_5678_9000u64;

    // Feed 500 diverse random entities to confirm hard bounds & Mill-principle forgetting.
    for t in 0..500u64 {
        let mut feat = [0.0f32; ENTITY_FEAT_DIM];
        for k in 0..ENTITY_FEAT_DIM {
            feat[k] = pseudo_f32(&mut rng);
        }
        let obs = UniversalObservation {
            tick: t,
            age_ratio: 0.2,
            homeostasis: [0.6, 0.7, 0.8, 0.9],
            feelings: FeelingSignals {
                comfort: 0.7,
                curiosity: 0.5,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: feat,
                ..Default::default()
            }],
            options: vec![ActionOption {
                verb: (t % 4) as u8,
                target_slot: Some(0),
                param: 0,
            }],
            ..Default::default()
        };
        let _ = mind.decide(&obs, t * 29 + 1);
        mind.observe_outcome(&UniversalObservation {
            tick: t + 1,
            age_ratio: 0.2,
            homeostasis: [0.65, 0.7, 0.8, 0.9],
            feelings: FeelingSignals {
                comfort: 0.72,
                ..Default::default()
            },
            ..Default::default()
        });
        let tel = mind.telemetry();
        assert!(tel.concepts_active <= MAX_CONCEPTS);
        assert!(tel.models_active <= MAX_MODELS);
        assert!(tel.habits_active <= MAX_HABITS);
    }
    assert!(mind.telemetry().forgotten_total > 0);

    // Face expectation violation: repeated help from ID 42, then sudden harm from ID 42.
    let mut fmind = MacroHumanMind::new();
    let step_obs = |tick: u64, help_id: u64, harm_id: u64, integ: f32| UniversalObservation {
        tick,
        age_ratio: 0.3,
        homeostasis: [0.7, 0.8, integ, 0.9],
        feelings: FeelingSignals {
            comfort: 0.75,
            ..Default::default()
        },
        last_contact_help_id: help_id,
        last_contact_harm_id: harm_id,
        options: vec![ActionOption::default()],
        ..Default::default()
    };
    for t in 0..8u64 {
        let _ = fmind.decide(&step_obs(t * 2, 0, 0, 0.9), t + 1);
        fmind.observe_outcome(&step_obs(t * 2 + 1, 42, 0, 0.9));
    }
    assert!(fmind.audit_face_valence(42).unwrap_or(0.0) > 0.25);
    let before_betrayal = fmind.telemetry().surprise_ema;
    let _ = fmind.decide(&step_obs(20, 0, 0, 0.9), 99);
    fmind.observe_outcome(&step_obs(21, 0, 42, 0.65));
    assert!(
        fmind.telemetry().surprise_ema > before_betrayal + 0.15,
        "betrayal by trusted face must spike surprise"
    );
}

#[test]
fn v2_episodic_caution_and_concept_reclustering() {
    // 1. Test sharp salience + concept merge consolidation.
    let mut cmind = MacroHumanMind::new();
    let mut rng = 0x55aa_1122_3344_5566u64;
    for t in 0..16u64 {
        let mut f = [0.2f32; ENTITY_FEAT_DIM];
        f[4] = 0.90;
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.1,
            homeostasis: [0.5, 0.8, 0.9, 0.9],
            feelings: FeelingSignals {
                comfort: 0.7,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: f,
                ..Default::default()
            }],
            options: vec![ActionOption {
                verb: 0,
                target_slot: Some(0),
                param: 0,
            }],
            ..Default::default()
        };
        let _ = cmind.decide(&obs, t + 1);
        cmind.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.1,
            homeostasis: [0.80, 0.8, 0.9, 0.9],
            feelings: FeelingSignals {
                comfort: 0.8,
                ..Default::default()
            },
            ..Default::default()
        });
    }
    let mut c1 = [0.1f32; ENTITY_FEAT_DIM];
    let mut c2 = [0.1f32; ENTITY_FEAT_DIM];
    c1[4] = 0.90;
    c2[4] = 0.91;
    // Different distractor dims that salience should ignore once f[4] dominates.
    c1[0] = 0.0;
    c2[0] = 1.0;
    c1[2] = 0.0;
    c2[2] = 1.0;
    let id1 = cmind.concepts.mint_split_entity(c1, false, 0);
    let id2 = cmind.concepts.mint_split_entity(c2, false, 0);
    let mut remaps = Vec::new();
    cmind
        .concepts
        .merge_redundant_entities(&cmind.salience, &mut remaps, |_, _| true);
    assert!(
        !remaps.is_empty(),
        "redundant prototypes separated only on low-salience distractors must merge (id1={}, id2={})",
        id1,
        id2
    );

    // 2. Test episodic one-shot caution: after 2 severe hits on high f[9], avoid a new high-f[9] entity with fresh distractors.
    //    Counted over 1,000 lives of 12 choices each, because single choices are close to coin flips.
    let mut avoided = 0usize;
    for _ in 0..1000 {
        let mut mind = MacroHumanMind::new();
        let make_toxic = |rng: &mut u64| {
            let mut f = [0.0f32; ENTITY_FEAT_DIM];
            for k in 0..ENTITY_FEAT_DIM {
                f[k] = pseudo_f32(rng);
            }
            f[9] = 0.92;
            f
        };
        let make_safe = |rng: &mut u64| {
            let mut f = [0.0f32; ENTITY_FEAT_DIM];
            for k in 0..ENTITY_FEAT_DIM {
                f[k] = pseudo_f32(rng);
            }
            f[9] = 0.08;
            f[4] = 0.90;
            f
        };

        for t in 0..2u64 {
            let tox = make_toxic(&mut rng);
            let obs = UniversalObservation {
                tick: t * 2,
                age_ratio: 0.05,
                homeostasis: [0.65, 0.8, 0.95, 0.9],
                feelings: FeelingSignals {
                    comfort: 0.78,
                    curiosity: 0.5,
                    ..Default::default()
                },
                entities: vec![PerceivedEntity {
                    handle: 10 + t as usize,
                    dist_norm: 0.0,
                    features: tox,
                    ..Default::default()
                }],
                options: vec![ActionOption {
                    verb: 0,
                    target_slot: Some(0),
                    param: 0,
                }],
                ..Default::default()
            };
            let _ = mind.decide(&obs, 100 + t);
            mind.observe_outcome(&UniversalObservation {
                tick: t * 2 + 1,
                age_ratio: 0.05,
                homeostasis: [0.61, 0.8, 0.55, 0.85],
                feelings: FeelingSignals {
                    comfort: 0.45,
                    fear: 0.5,
                    ..Default::default()
                },
                ..Default::default()
            });
        }

        // Now offer a brand-new high-f[9] entity alongside a safe entity across 12 trials (fresh distractors each time).
        for k in 0..12u64 {
            let tox = make_toxic(&mut rng);
            let safe = make_safe(&mut rng);
            let obs = UniversalObservation {
                tick: 10 + k,
                age_ratio: 0.05,
                homeostasis: [0.65, 0.8, 0.60, 0.85],
                feelings: FeelingSignals {
                    comfort: 0.55,
                    curiosity: 0.5,
                    fear: 0.35,
                    ..Default::default()
                },
                entities: vec![
                    PerceivedEntity {
                        handle: 100 + k as usize,
                        dist_norm: 0.0,
                        features: tox,
                        ..Default::default()
                    },
                    PerceivedEntity {
                        handle: 200 + k as usize,
                        dist_norm: 0.0,
                        features: safe,
                        ..Default::default()
                    },
                ],
                options: vec![
                    ActionOption {
                        verb: 0,
                        target_slot: Some(0),
                        param: 0,
                    },
                    ActionOption {
                        verb: 0,
                        target_slot: Some(1),
                        param: 0,
                    },
                ],
                ..Default::default()
            };
            let c = mind.decide(&obs, 500 + k * 17);
            if c == 1 {
                avoided += 1;
            }
        }
    }
    assert!(avoided >= 9_600, "avoided the kind of thing that hurt {avoided} of 12,000 times");
}

#[test]
fn v2_social_observation_seeds_priors_and_respects_disable_toggle() {
    let mut on = MacroHumanMind::new();
    let mut off = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_social_obs: false,
        ..MacroMindConfig::default()
    });
    let mut flat_obs_mind = MacroHumanMind::new();

    let mut target_f = [0.2f32; ENTITY_FEAT_DIM];
    target_f[4] = 0.85;
    let make_obs = |tick: u64, peer_id: u64, peer_state: f32, peer_verb: u8| UniversalObservation {
        tick,
        age_ratio: 0.02,
        homeostasis: [0.70, 0.80, 0.90, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            curiosity: 0.5,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 1,
                identity: peer_id,
                is_agent: true,
                dist_norm: 0.25,
                dir: [0.25, 0.0],
                last_verb: peer_verb,
                last_param: 2,
                apparent_state: peer_state,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 2,
                is_agent: false,
                dist_norm: 0.25,
                dir: [0.25, 0.0],
                features: target_f,
                last_verb: 255,
                ..Default::default()
            },
        ],
        options: vec![ActionOption {
            verb: 6,
            target_slot: None,
            param: 0,
        }],
        ..Default::default()
    };

    // 1. Flat/idle peer (0.75 -> 0.75) must seed ZERO priors.
    let _ = flat_obs_mind.decide(&make_obs(1, 77, 0.75, 1), 1);
    flat_obs_mind.observe_outcome(&make_obs(2, 77, 0.75, 1));
    assert_eq!(
        flat_obs_mind.telemetry().social_priors_seeded,
        0,
        "flat/idle peer with zero vitality gain must not seed social priors"
    );

    // 2. Peer 99 visibly improves (0.58 -> 0.78) after verb 1 -> seeds prior when enabled, 0 when disabled.
    let _ = on.decide(&make_obs(1, 99, 0.58, 255), 1);
    on.observe_outcome(&make_obs(2, 99, 0.78, 1));
    let _ = off.decide(&make_obs(1, 99, 0.58, 255), 1);
    off.observe_outcome(&make_obs(2, 99, 0.78, 1));

    assert!(
        on.telemetry().social_priors_seeded > 0,
        "visibly improving peer should seed a delta-grounded social prior"
    );
    assert_eq!(
        off.telemetry().social_priors_seeded,
        0,
        "enable_social_obs=false must seed zero social priors"
    );

    // 3. Direct negative experience must never be overwritten by repeated social observation.
    let mut direct_f = [0.2f32; ENTITY_FEAT_DIM];
    direct_f[9] = 0.90;
    let direct_obs = UniversalObservation {
        tick: 10,
        age_ratio: 0.02,
        homeostasis: [0.70, 0.80, 0.95, 0.90],
        feelings: FeelingSignals {
            comfort: 0.80,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 1,
                identity: 99,
                is_agent: true,
                dist_norm: 0.0,
                dir: [0.0, 0.0],
                last_verb: 255,
                apparent_state: 0.55,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 3,
                is_agent: false,
                dist_norm: 0.0,
                features: direct_f,
                last_verb: 255,
                ..Default::default()
            },
        ],
        options: vec![ActionOption {
            verb: 1,
            target_slot: Some(1),
            param: 0,
        }],
        ..Default::default()
    };
    let _ = on.decide(&direct_obs, 7);
    on.observe_outcome(&UniversalObservation {
        tick: 11,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.80, 0.50, 0.85],
        feelings: FeelingSignals {
            comfort: 0.45,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 1,
                identity: 99,
                is_agent: true,
                dist_norm: 0.0,
                dir: [0.0, 0.0],
                last_verb: 1,
                last_param: 0,
                apparent_state: 0.90,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 3,
                is_agent: false,
                dist_norm: 0.0,
                dir: [0.0, 0.0],
                features: direct_f,
                last_verb: 255,
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    let choose_obs = UniversalObservation {
        tick: 12,
        age_ratio: 0.02,
        homeostasis: [0.70, 0.80, 0.70, 0.90],
        feelings: FeelingSignals {
            comfort: 0.65,
            fear: 0.30,
            ..Default::default()
        },
        entities: vec![PerceivedEntity {
            handle: 3,
            is_agent: false,
            dist_norm: 0.0,
            features: direct_f,
            last_verb: 255,
            ..Default::default()
        }],
        options: vec![
            ActionOption {
                verb: 1,
                target_slot: Some(0),
                param: 0,
            },
            ActionOption {
                verb: 6,
                target_slot: None,
                param: 0,
            },
        ],
        ..Default::default()
    };
    let choice = on.decide(&choose_obs, 42);
    assert_eq!(
        choice, 1,
        "verified negative direct experience must not be overwritten by social observation"
    );
}

#[test]
fn v2_need_aware_habit_yields_in_acute_deficit() {
    let mut mind = MacroHumanMind::new();
    let rest_opt = ActionOption {
        verb: 6,
        target_slot: None,
        param: 0,
    };
    let eat_opt = ActionOption {
        verb: 4,
        target_slot: None,
        param: 0,
    };

    // Teach verb 4 gives strong energy (+0.30) when hungry.
    for t in 0..8u64 {
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.1,
            homeostasis: [0.40, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.65,
                ..Default::default()
            },
            options: vec![eat_opt],
            ..Default::default()
        };
        let _ = mind.decide(&obs, t + 1);
        mind.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.1,
            homeostasis: [0.70, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.80,
                ..Default::default()
            },
            ..Default::default()
        });
    }

    // Crystallize a strong Rest habit (verb 6) while healthy (stamina gain only, zero energy).
    for t in 0..45u64 {
        let obs = UniversalObservation {
            tick: 40 + t * 2,
            age_ratio: 0.1,
            homeostasis: [0.75, 0.85, 0.90, 0.60],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            options: vec![rest_opt],
            ..Default::default()
        };
        let _ = mind.decide(&obs, 100 + t);
        mind.observe_outcome(&UniversalObservation {
            tick: 40 + t * 2 + 1,
            age_ratio: 0.1,
            homeostasis: [0.75, 0.85, 0.90, 0.95],
            feelings: FeelingSignals {
                comfort: 0.86,
                ..Default::default()
            },
            ..Default::default()
        });
    }

    // Now drop energy to 0.20 (acute deficit) while offering both Rest (slot 0) and Eat (slot 1).
    let crisis_obs = UniversalObservation {
        tick: 200,
        age_ratio: 0.1,
        homeostasis: [0.20, 0.85, 0.90, 0.95],
        feelings: FeelingSignals {
            comfort: 0.55,
            fear: 0.35,
            ..Default::default()
        },
        options: vec![rest_opt, eat_opt],
        ..Default::default()
    };
    let c = mind.decide(&crisis_obs, 999);
    assert_eq!(
        c, 1,
        "need-aware System 1 must yield in acute energy deficit and select energy-restoring verb 4"
    );
}

/// A person standing two steps away, with options to come closer, go away, or rest.
fn meeting(tick: u64, identity: u64) -> UniversalObservation {
    let option = |verb, target_slot| ActionOption { verb, target_slot, param: 0 };
    UniversalObservation {
        tick,
        age_ratio: 0.3,
        homeostasis: [0.7, 0.8, 0.9, 0.9],
        feelings: FeelingSignals { comfort: 0.75, curiosity: 0.5, ..Default::default() },
        entities: vec![PerceivedEntity {
            handle: 1,
            identity,
            is_agent: true,
            dist_norm: 0.5,
            ..Default::default()
        }],
        options: vec![option(2, Some(0)), option(3, Some(0)), option(0, None)],
        ..Default::default()
    }
}

/// First Rule: liking or disliking someone must never be turned into an action by us.
/// Two minds live exactly the same bodily life; one was hurt by person 42, the other helped.
#[test]
fn v2_liking_or_disliking_someone_never_picks_the_action() {
    for seed in 0..200u64 {
        let choice_after = |harmed: bool| {
            let mut mind = MacroHumanMind::new();
            for t in 0..6 {
                let mut obs = meeting(t * 2, 0);
                obs.entities.clear();
                obs.options.truncate(3);
                obs.options.drain(..2);
                let _ = mind.decide(&obs, seed + t);
                obs.tick += 1;
                if harmed {
                    obs.last_contact_harm_id = 42;
                } else {
                    obs.last_contact_help_id = 42;
                }
                mind.observe_outcome(&obs);
            }
            let felt = mind.audit_face_valence(42).unwrap();
            assert!(if harmed { felt < -0.2 } else { felt > 0.2 });
            mind.decide(&meeting(20, 42), seed)
        };
        assert_eq!(choice_after(true), choice_after(false), "seed {seed}");
    }
}

/// Watching someone get better says "that looked good for them", never what it is good for:
/// a hungry and a freezing watcher must be drawn to it equally.
#[test]
fn v2_a_copied_action_never_promises_what_was_not_seen() {
    let option = |verb, param| ActionOption { verb, target_slot: None, param };
    let scene = |tick, homeostasis, peer_state, peer_verb, options: Vec<ActionOption>| {
        UniversalObservation {
            tick,
            age_ratio: 0.02,
            homeostasis,
            feelings: FeelingSignals { comfort: 0.6, curiosity: 0.5, ..Default::default() },
            entities: vec![PerceivedEntity {
                handle: 1,
                identity: 9,
                is_agent: true,
                dist_norm: 0.25,
                last_verb: peer_verb,
                last_param: 2,
                apparent_state: peer_state,
                ..Default::default()
            }],
            options,
            ..Default::default()
        }
    };
    let (hungry, freezing) = ([0.25, 0.85, 0.9, 0.9], [0.85, 0.25, 0.9, 0.9]);
    let mut copied = 0;
    for seed in 0..200u64 {
        let choice = |body: [f32; 4]| {
            let mut mind = MacroHumanMind::new();
            let _ = mind.decide(&scene(1, body, 0.4, 255, vec![option(6, 0)]), seed);
            mind.observe_outcome(&scene(2, body, 0.7, 1, vec![]));
            assert_eq!(mind.telemetry().social_priors_seeded, 1);
            mind.decide(&scene(3, body, 0.7, 255, vec![option(5, 1), option(1, 2)]), seed)
        };
        assert_eq!(choice(hungry), choice(freezing), "seed {seed}");
        copied += choice(hungry);
    }
    assert!(copied > 150, "copying itself must keep working: {copied} of 200");
}

/// Own tries soon count for more than anything seen: a copied action that then does nothing loses
/// its pull.
#[test]
fn v2_own_tries_soon_count_for_more_than_what_was_seen() {
    let rest = ActionOption { verb: 6, target_slot: None, param: 0 };
    let copied = ActionOption { verb: 1, target_slot: None, param: 2 };
    let scene = |tick, peer_state, peer_verb, options: Vec<ActionOption>| UniversalObservation {
        tick,
        age_ratio: 0.02,
        homeostasis: [0.3, 0.85, 0.9, 0.9],
        feelings: FeelingSignals { comfort: 0.6, curiosity: 0.5, ..Default::default() },
        entities: vec![PerceivedEntity {
            handle: 1,
            identity: 9,
            is_agent: true,
            dist_norm: 0.25,
            last_verb: peer_verb,
            last_param: 2,
            apparent_state: peer_state,
            ..Default::default()
        }],
        options,
        ..Default::default()
    };
    let pull_after = |tries: u64, deed: ActionOption| {
        let mut mind = MacroHumanMind::new();
        let _ = mind.decide(&scene(1, 0.4, 255, vec![rest]), 1);
        mind.observe_outcome(&scene(2, 0.7, 1, vec![]));
        for t in 1..=tries {
            let _ = mind.decide(&scene(2 * t + 1, 0.7, 255, vec![deed]), 1);
            mind.observe_outcome(&scene(2 * t + 2, 0.7, 255, vec![]));
        }
        mind.audit_seen_in_others(1, 2)
    };
    for (tries, left) in [(0, 1.0), (1, 0.67), (20, 0.1)] {
        let (tried, only_seen) = (pull_after(tries, copied), pull_after(tries, rest));
        assert!(only_seen > 0.05 && tried <= left * only_seen, "{tries} tries: {tried} {only_seen}");
    }
}

/// Average learned later value of verbs 0, 1 and 2 over 40 lives of 400 ticks in a place where
/// meals arrive as `meal(tick, last choices)` says.
fn later_values(meal: impl Fn(u64, &[u8]) -> bool) -> [f32; 3] {
    let options: Vec<ActionOption> =
        (0..3).map(|verb| ActionOption { verb, target_slot: None, param: 0 }).collect();
    let mut sums = [0.0f32; 3];
    for life in 0..40u64 {
        let mut mind = MacroHumanMind::new();
        let mut done: Vec<u8> = Vec::new();
        let body = |tick, energy| UniversalObservation {
            tick,
            age_ratio: tick as f32 / 1200.0,
            homeostasis: [energy, 0.8, 0.9, 0.9],
            feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
            options: options.clone(),
            ..Default::default()
        };
        for t in 0..400u64 {
            let choice = mind.decide(&body(t, 0.5), life * 7919 + t);
            done.push(options[choice].verb);
            let fed = meal(life * 10_007 + t, &done);
            mind.observe_outcome(&body(t + 1, if fed { 0.8 } else { 0.49 }));
        }
        for (verb, sum) in sums.iter_mut().enumerate() {
            *sum += mind.audit_learned_value(verb as u8, 0).map_or(0.0, |v| v.1) / 40.0;
        }
    }
    sums
}

/// Meals that come anyway are nobody's doing: whatever came before them must not get credit.
#[test]
fn v2_what_merely_came_before_a_meal_gets_no_credit() {
    let by_luck = later_values(|t, _| {
        let mut h = t.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x51;
        pseudo_f32(&mut h) < 0.2
    });
    assert!(by_luck.iter().all(|v| v.abs() < 0.02), "credit for luck: {by_luck:?}");
}

/// An action that really brings a meal two ticks later must be worth more than the others,
/// also once it has become the usual thing to do.
#[test]
fn v2_a_real_cause_of_a_later_meal_gets_the_credit() {
    let earned = later_values(|_, done| done.len() > 2 && done[done.len() - 3] == 1);
    assert!(earned[1] > earned[0] + 0.05 && earned[1] > earned[2] + 0.05, "{earned:?}");
}

/// One life of `ticks` where verb 0 or verb 1 may bring a meal. `meal(tick, verb, cue)` decides.
/// At each tick one of two cues is there; it is shown to the mind only if `shown`.
/// Returns every `(cue, choice)`.
fn life_among_cues(
    seed: u64,
    ticks: u64,
    shown: bool,
    meal: impl Fn(u64, u8, usize) -> bool,
) -> Vec<(usize, u8)> {
    let options: Vec<ActionOption> =
        (0..2).map(|verb| ActionOption { verb, target_slot: None, param: 0 }).collect();
    let mut mind = MacroHumanMind::new();
    let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x77;
    (0..ticks)
        .map(|t| {
            let cue = (pseudo_f32(&mut rng) < 0.5) as usize;
            let mut obs = UniversalObservation {
                tick: t,
                age_ratio: t as f32 / (ticks * 2) as f32,
                homeostasis: [0.5, 0.8, 0.9, 0.9],
                feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
                options: options.clone(),
                ..Default::default()
            };
            if shown {
                obs.cues[cue] = 1.0;
            }
            let choice = mind.decide(&obs, seed * 7919 + t);
            obs.tick += 1;
            obs.homeostasis[0] = if meal(t, choice as u8, cue) { 0.7 } else { 0.49 };
            mind.observe_outcome(&obs);
            (cue, choice as u8)
        })
        .collect()
}

/// A life among sounds that mean nothing must be the same life as one in silence.
#[test]
fn v2_cues_that_mean_nothing_never_change_a_choice() {
    let changed = (0..60u64)
        .filter(|&seed| {
            let meal = |t: u64, verb: u8, _| {
                let mut h = (seed * 10_007 + t).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x51;
                pseudo_f32(&mut h) < if verb == 0 { 0.35 } else { 0.2 }
            };
            life_among_cues(seed, 1000, true, meal) != life_among_cues(seed, 1000, false, meal)
        })
        .count();
    assert!(changed <= 2, "meaningless cues changed {changed} of 60 lives");
}

/// Cues that really tell which action feeds must come to guide the choice, and since nothing
/// about them is built in, swapping what they mean must swap the behaviour.
#[test]
fn v2_cues_that_mean_something_guide_the_choice_whatever_they_mean() {
    for swapped in [false, true] {
        let feeds = |cue: usize| (cue == 1) != swapped;
        let mut right = 0;
        for seed in 0..20u64 {
            let life = life_among_cues(seed, 600, true, |_, verb, cue| (verb == 1) == feeds(cue));
            right += life[400..].iter().filter(|(cue, c)| (*c == 1) == feeds(*cue)).count();
        }
        let share = right as f32 / 4000.0;
        assert!(share > 0.85, "swapped={swapped}: only {share:.2} of the late choices were right");
    }
}

/// How someone treated us before is a cue like any other: two people who look the same, one who
/// hits whoever comes close and one who feeds them, must come to be treated differently by a
/// mind that remembers faces, because of what happened and not because we said so.
#[test]
fn v2_a_remembered_person_is_treated_by_what_came_of_it() {
    let chosen_well = |enable_face_models: bool| {
        let mut well = 0;
        for seed in 0..20u64 {
            let mut mind = MacroHumanMind::new_with_config(MacroMindConfig {
                enable_face_models,
                ..Default::default()
            });
            let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x3;
            for t in 0..500u64 {
                // The two stand in a random order.
                let kind_first = pseudo_f32(&mut rng) < 0.5;
                let person = |identity| PerceivedEntity {
                    handle: identity as usize,
                    identity,
                    is_agent: true,
                    dist_norm: 0.5,
                    ..Default::default()
                };
                let who = if kind_first { [8, 7] } else { [7, 8] };
                let mut obs = UniversalObservation {
                    tick: t,
                    age_ratio: t as f32 / 1000.0,
                    homeostasis: [0.5, 0.8, 0.8, 0.9],
                    feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
                    entities: who.map(person).to_vec(),
                    options: (0..2)
                        .map(|s| ActionOption { verb: 2, target_slot: Some(s), param: 0 })
                        .collect(),
                    ..Default::default()
                };
                let met = who[mind.decide(&obs, seed * 7919 + t)];
                obs.tick += 1;
                if met == 7 {
                    obs.homeostasis[2] = 0.6;
                    obs.last_contact_harm_id = 7;
                } else {
                    obs.homeostasis[0] = 0.6;
                    obs.last_contact_help_id = 8;
                }
                mind.observe_outcome(&obs);
                well += (t >= 300 && met == 8) as u32;
            }
        }
        well as f32 / 4000.0
    };
    let (remembering, forgetting) = (chosen_well(true), chosen_well(false));
    assert!(remembering > 0.85, "remembering faces: {remembering:.2}");
    assert!((0.4..0.6).contains(&forgetting), "without faces: {forgetting:.2}");
}

/// What an action did elsewhere counts in a new situation too. Someone who has done eight things
/// five times each, at each of four places, and knows that one feeds and seven do nothing, must
/// not try all seven again when they come to a fifth place.
#[test]
fn v2_what_is_known_from_elsewhere_counts_in_a_new_situation() {
    let options: Vec<ActionOption> =
        (0..8).map(|verb| ActionOption { verb, target_slot: None, param: 0 }).collect();
    let mut useful = 0;
    for seed in 0..100u64 {
        let mut mind = MacroHumanMind::new();
        for t in 0..165usize {
            let place = t / 40;
            let learning = place < 4;
            let mut obs = UniversalObservation {
                tick: t as u64,
                age_ratio: t as f32 / 1000.0,
                homeostasis: [0.5, 0.8, 0.9, 0.9],
                feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
                // While learning there is only one thing to do at a time.
                options: if learning { vec![options[t % 8]] } else { options.clone() },
                ..Default::default()
            };
            obs.self_features[place] = 1.0;
            let verb = obs.options[mind.decide(&obs, seed * 7919 + t as u64)].verb;
            obs.tick += 1;
            obs.homeostasis[0] = if verb == 0 { 0.6 } else { 0.49 };
            mind.observe_outcome(&obs);
            useful += (!learning && verb == 0) as u32;
        }
    }
    let share = useful as f32 / 500.0;
    assert!(share > 0.9, "only {share:.2} of the first choices at a new place were the useful one");
}

/// One life of `ticks` among four actions without targets, where nothing ever shows how far one
/// has come. `place(tick)` is where one is, and `outcome(tick, deeds so far)` gives the change of
/// [energy, integrity].
/// Returns the mind and, for every tick, whether the choice was made as part of a skill.
fn life_of_deeds(
    seed: u64,
    ticks: usize,
    enable_routines: bool,
    place: impl Fn(usize) -> f32,
    outcome: impl Fn(usize, &[u8]) -> [f32; 2],
) -> (Vec<u8>, Vec<bool>) {
    let options: Vec<ActionOption> =
        (0..4).map(|verb| ActionOption { verb, target_slot: None, param: 0 }).collect();
    let mut mind =
        MacroHumanMind::new_with_config(MacroMindConfig { enable_routines, ..Default::default() });
    let (mut deeds, mut skilled) = (Vec::new(), Vec::new());
    for t in 0..ticks {
        let mut obs = UniversalObservation {
            tick: t as u64,
            age_ratio: t as f32 / (ticks * 2) as f32,
            homeostasis: [0.5, 0.8, 0.8, 0.9],
            feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
            options: options.clone(),
            ..Default::default()
        };
        obs.self_features[0] = place(t);
        let before = mind.telemetry().routine_fires;
        deeds.push(options[mind.decide(&obs, seed * 7919 + t as u64)].verb);
        skilled.push(mind.telemetry().routine_fires > before);
        let change = outcome(t, &deeds);
        obs.tick += 1;
        obs.homeostasis[0] += change[0] - 0.01;
        obs.homeostasis[2] += change[1];
        mind.observe_outcome(&obs);
    }
    (deeds, skilled)
}

fn ends_with(deeds: &[u8], sequence: &[u8]) -> bool {
    deeds.ends_with(sequence)
}

/// Three steps that only feed when done in order, with nothing to show for it in between, must
/// become one skill. Without skills the same mind cannot keep the order.
#[test]
fn v2_a_sequence_that_keeps_paying_becomes_one_skill() {
    let late_meals = |enable_routines| {
        let meals: usize = (0..30u64)
            .map(|seed| {
                let feeds = |_, d: &[u8]| [if ends_with(d, &[2, 0, 1]) { 0.3 } else { 0.0 }, 0.0];
                let (deeds, _) = life_of_deeds(seed, 1500, enable_routines, |_| 0.0, feeds);
                (1000..1500).filter(|&t| ends_with(&deeds[..=t], &[2, 0, 1])).count()
            })
            .sum();
        meals as f32 / 30.0
    };
    let (with, without) = (late_meals(true), late_meals(false));
    // Doing nothing else would bring 166 meals, acting at random about 8.
    assert!(with > 83.0 && with > 5.0 * without, "with skills {with:.0}, without {without:.0}");
}

/// A skill is judged by everything that came of it: once it stops paying it must be dropped.
#[test]
fn v2_a_skill_that_stops_paying_is_dropped() {
    let (mut used_before, mut used_after) = (0, 0);
    for seed in 0..30u64 {
        let feeds = |t, d: &[u8]| [if t < 1000 && ends_with(d, &[2, 0, 1]) { 0.3 } else { 0.0 }, 0.0];
        let (_, skilled) = life_of_deeds(seed, 2000, true, |_| 0.0, feeds);
        used_before += skilled[700..1000].iter().filter(|s| **s).count();
        used_after += skilled[1700..2000].iter().filter(|s| **s).count();
    }
    assert!(used_before > 3000, "skill barely used while it paid: {used_before}");
    assert!(used_after * 5 < used_before, "before {used_before}, after {used_after}");
}

/// A skill runs without thinking only while the world behaves: after a sudden blow the next
/// choice must be made afresh.
#[test]
fn v2_a_sudden_blow_interrupts_a_skill() {
    let (mut blows, mut skilled_after_blow, mut skilled_otherwise) = (0, 0, 0);
    for seed in 0..30u64 {
        let blow = |t: usize| t > 700 && t % 23 == 0;
        let life = |t, d: &[u8]| {
            [if ends_with(d, &[2, 0, 1]) { 0.3 } else { 0.0 }, if blow(t) { -0.3 } else { 0.0 }]
        };
        let (_, skilled) = life_of_deeds(seed, 1200, true, |_| 0.0, life);
        for t in 701..1199 {
            if blow(t) {
                blows += 1;
                skilled_after_blow += skilled[t + 1] as u32;
            } else {
                skilled_otherwise += skilled[t + 1] as u32;
            }
        }
    }
    assert!(skilled_otherwise > 3000, "skill barely used: {skilled_otherwise}");
    assert_eq!(skilled_after_blow, 0, "of {blows} blows");
}

/// Pain that is expected is no surprise, but it must still stop a skill: at a place where one of
/// its steps is known to hurt, that step must not be taken just because it comes next.
#[test]
fn v2_a_skill_is_not_carried_into_a_known_danger() {
    let harmful_steps = |enable_routines| {
        let mut steps = 0;
        for seed in 0..30u64 {
            let danger = |t: usize| t % 7 == 3;
            let life = |t: usize, d: &[u8]| {
                let hurt = danger(t) && d.last() == Some(&0);
                [if ends_with(d, &[2, 0, 1]) { 0.3 } else { 0.0 }, if hurt { -0.3 } else { 0.0 }]
            };
            let place = |t| danger(t) as u32 as f32;
            let (deeds, _) = life_of_deeds(seed, 1500, enable_routines, place, life);
            steps += (1000..1500).filter(|&t| danger(t) && deeds[t] == 0).count();
        }
        steps
    };
    // There are 2140 dangerous moments in all.
    let (with, without) = (harmful_steps(true), harmful_steps(false));
    assert!(without < 100, "the danger itself was not learned: {without}");
    assert!(with < 150, "with skills {with} harmful steps, without {without}");
}

/// Skills are judged as a whole, so they are left out where single imagined steps are tested.
fn without_skills() -> MacroHumanMind {
    MacroHumanMind::new_with_config(MacroMindConfig { enable_routines: false, ..Default::default() })
}

/// One tick of a life with a given body, place, things around and options. Returns the verb chosen.
fn one_tick(
    mind: &mut MacroHumanMind,
    seed: u64,
    tick: u64,
    place: usize,
    options: &[ActionOption],
    things: &[PerceivedEntity],
    outcome: impl Fn(u8) -> (f32, usize),
) -> u8 {
    let mut obs = UniversalObservation {
        tick,
        age_ratio: tick as f32 / 2000.0,
        homeostasis: [0.4, 0.8, 0.9, 0.9],
        feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
        options: options.to_vec(),
        entities: things.to_vec(),
        ..Default::default()
    };
    obs.self_features[place] = 1.0;
    let verb = options[mind.decide(&obs, seed * 7919 + tick)].verb;
    let (energy, next_place) = outcome(verb);
    obs.tick += 1;
    obs.homeostasis[0] += energy;
    obs.self_features[place] = 0.0;
    obs.self_features[next_place] = 1.0;
    mind.observe_outcome(&obs);
    verb
}

/// An action that does nothing must not look good elsewhere only because it was done at a good
/// place. Verbs 1 and 2 both do nothing; 1 was only ever done where verb 0 feeds, 2 where nothing
/// does. Someone at a third place has no reason to prefer either.
#[test]
fn v2_doing_nothing_at_a_good_place_is_still_doing_nothing() {
    let act = |verb| ActionOption { verb, target_slot: None, param: 0 };
    let mut first = 0;
    for seed in 0..200u64 {
        let mut mind = without_skills();
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x9;
        for t in 0..160u64 {
            let coin = (pseudo_f32(&mut rng) < 0.5) as u8;
            let (place, verb) = if (t / 20) % 2 == 0 { (1, coin) } else { (2, 2) };
            let energy = move |v| (if v == 0 { 0.2 } else { -0.01 }, place);
            one_tick(&mut mind, seed, t, place, &[act(verb)], &[], energy);
        }
        first += (one_tick(&mut mind, seed, 160, 3, &[act(1), act(2)], &[], |_| (0.0, 3)) == 1) as u32;
    }
    assert!((60..=140).contains(&first), "verb 1 chosen {first} of 200 times");
}

/// Only what is really there counts when imagining what one could do next. Verb 3 switches
/// between two states, and in both of them some food is very good; where there is no food,
/// switching back and forth must not look better than resting, which helps a little.
#[test]
fn v2_imagination_does_not_count_on_things_that_are_not_there() {
    let food = PerceivedEntity { handle: 7, features: [0.8; ENTITY_FEAT_DIM], ..Default::default() };
    let eat = ActionOption { verb: 0, target_slot: Some(0), param: 0 };
    let act = |verb| ActionOption { verb, target_slot: None, param: 0 };
    let (mut rested, mut moments) = (0, 0);
    for seed in 0..50u64 {
        let mut mind = without_skills();
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x9;
        let mut state = 0;
        for t in 0..300u64 {
            let outcome = |v| match v {
                0 => (0.25, state),
                3 => (-0.01, 1 - state),
                _ => (0.01, state),
            };
            if t < 240 {
                // Learning: one thing to do at a time, in any order, with the food at hand.
                let only = [eat, act(3), act(5)][(pseudo_f32(&mut rng) * 3.0) as usize];
                let verb = one_tick(&mut mind, seed, t, state, &[only], &[food], outcome);
                state = outcome(verb).1;
            } else {
                let verb = one_tick(&mut mind, seed, t, state, &[act(3), act(5)], &[], outcome);
                state = outcome(verb).1;
                moments += 1;
                rested += (verb == 5) as u32;
            }
        }
    }
    let share = rested as f32 / moments as f32;
    assert!(share > 0.6, "rested only {share:.2} of the time with nothing to eat around");
}

/// Someone who knows verb 0 as a meal (directly, or `steps` ticks later) and verb 1 as warming a
/// little. Lives 200 such lives and returns how often the last choice was the meal, for a body with
/// this much energy. Between learning and choosing, `full_meals` meals are eaten when full.
fn meals_chosen(energy: f32, steps: usize, full_meals: u64) -> u32 {
    let act = |verb| ActionOption { verb, target_slot: None, param: 0 };
    let mut chosen = 0;
    for seed in 0..200u64 {
        // Habits fire without imagining anything, so they are left out as well.
        let mut mind = MacroHumanMind::new_with_config(MacroMindConfig {
            enable_routines: false,
            enable_habits: false,
            ..Default::default()
        });
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x21;
        let (mut tick, mut due) = (0u64, vec![false; steps]);
        let mut live = |energy: f32, options: &[ActionOption]| {
            let mut obs = UniversalObservation {
                tick,
                age_ratio: 0.3,
                homeostasis: [energy, 0.9, 0.9, 0.9],
                feelings: FeelingSignals { comfort: 0.8, curiosity: 0.5, ..Default::default() },
                options: options.to_vec(),
                ..Default::default()
            };
            let verb = options[mind.decide(&obs, seed * 7919 + tick)].verb;
            due.push(verb == 0);
            let fed = due[due.len() - 1 - steps];
            tick += 1;
            obs.tick = tick;
            obs.homeostasis[0] = if fed { (energy + 0.25).min(1.0) } else { energy };
            obs.homeostasis[1] += if verb == 1 { 0.08 } else { 0.0 };
            mind.observe_outcome(&obs);
            verb
        };
        for _ in 0..60 {
            live(0.4, &[act((pseudo_f32(&mut rng) < 0.5) as u8)]);
        }
        for _ in 0..full_meals {
            live(1.0, &[act(0)]);
        }
        for _ in 0..12 {
            live(0.4, &[act(1)]);
        }
        chosen += (live(energy, &[act(0), act(1)]) == 0) as u32;
    }
    chosen
}

/// A full body gains nothing more, so it prefers a little warmth to a meal, whether the meal would
/// come at once or a little later. A hungry body goes for the meal.
#[test]
fn v2_a_full_body_expects_nothing_from_a_meal() {
    for steps in [0, 2] {
        let (hungry, full) = (meals_chosen(0.4, steps, 0), meals_chosen(1.0, steps, 0));
        assert!(hungry > 170, "{steps} steps: hungry, chose the meal {hungry} of 200 times");
        assert!(full < 50, "{steps} steps: full, chose the meal {full} of 200 times");
    }
}

/// That a meal brought a full body nothing says nothing about the meal.
#[test]
fn v2_eating_when_full_does_not_unlearn_the_meal() {
    for steps in [0, 2] {
        let chosen = meals_chosen(0.4, steps, 200);
        assert!(chosen > 170, "{steps} steps: hungry again, chose the meal {chosen} of 200 times");
    }
}

/// A life among endless new things: every tick shows another thing at another place. Verbs 1 to 3
/// do something with the thing, verb 0 only brings a little ease. What comes of the first three is
/// told by `brings(tick, how the thing looks)`, the look from 0 to 1. Returns how often the things were tried in each
/// stretch of 100 ticks, as a share.
fn tries_among_new_things(ticks: u64, brings: impl Fn(u64, f32) -> f32) -> Vec<f32> {
    let mut tried = vec![0.0; (ticks / 100) as usize];
    for seed in 0..40u64 {
        let mut mind = without_skills();
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x33;
        for t in 0..ticks {
            let mut features = [0.0; ENTITY_FEAT_DIM];
            features.iter_mut().for_each(|f| *f = pseudo_f32(&mut rng));
            let thing = PerceivedEntity { handle: t as usize, features, ..Default::default() };
            let mut options: Vec<ActionOption> = (1..4)
                .map(|verb| ActionOption { verb, target_slot: Some(0), param: 0 })
                .collect();
            options.push(ActionOption { verb: 0, target_slot: None, param: 0 });
            let place = (pseudo_f32(&mut rng) * 10.0) as usize;
            let outcome = |v| (if v == 0 { 0.01 } else { brings(t, features[4]) }, place);
            let verb = one_tick(&mut mind, seed, t, place, &options, &[thing], outcome);
            tried[(t / 100) as usize] += (verb != 0) as u32 as f32 / 4_000.0;
        }
    }
    tried
}

/// Where nothing ever comes of trying, one stops trying, however many things are still untried.
/// Where one can learn to tell things apart, one goes on, although it gains nothing on average.
#[test]
fn v2_curiosity_fades_where_trying_teaches_nothing() {
    let dull = tries_among_new_things(600, |_, _| 0.0);
    let telling = tries_among_new_things(600, |_, look| if look < 0.5 { 0.15 } else { -0.15 });
    assert!(dull[0] > 0.3, "the young did not try things at all: {dull:?}");
    assert!(dull[5] < 0.2, "still trying although nothing ever came of it: {dull:?}");
    assert!(telling[5] > 0.5, "stopped trying although there was much to learn: {telling:?}");
}

/// Curiosity that has faded comes back when there is something to learn again.
#[test]
fn v2_curiosity_comes_back_when_the_world_changes() {
    let tried = tries_among_new_things(1200, |t, look| {
        if t < 600 || look > 0.3 { 0.0 } else { 0.2 }
    });
    assert!(tried[5] < 0.2 && tried[11] > 2.0 * tried[5] + 0.1, "{tried:?}");
}

/// Where nothing makes a difference and all of it is known, no option is preferred, in
/// particular not because of its place in the list.
#[test]
fn v2_equal_options_are_chosen_equally() {
    let act = |verb| ActionOption { verb, target_slot: None, param: 0 };
    let options: Vec<ActionOption> = (0..4).map(act).collect();
    let mut chosen = [0u32; 4];
    for seed in 0..40u64 {
        let mut mind = without_skills();
        for t in 0..400 {
            let verb = one_tick(&mut mind, seed, t, 1, &options, &[], |_| (0.0, 1));
            chosen[verb as usize] += (t >= 200) as u32;
        }
    }
    assert!(chosen.iter().all(|&c| (1_400..=2_600).contains(&c)), "{chosen:?} of 8000");
}

/// Someone at full strength who knows three things to do: nothing happens (verb 0), it only takes
/// effort (1), or it takes the same effort and feeds a little (2). Returns how often each of the
/// two offered verbs is chosen by 200 people with this much energy.
fn efforts_made(energy: f32, offered: [u8; 2]) -> [u32; 2] {
    let act = |verb| ActionOption { verb, target_slot: None, param: 0 };
    let mut chosen = [0; 2];
    for seed in 0..200u64 {
        let mut mind = without_skills();
        let mut live = |t: u64, energy: f32, options: &[ActionOption]| {
            let mut obs = UniversalObservation {
                tick: t,
                age_ratio: 0.3,
                homeostasis: [energy, 0.95, 1.0, 1.0],
                feelings: FeelingSignals { comfort: 0.9, closeness: 1.0, ..Default::default() },
                options: options.to_vec(),
                ..Default::default()
            };
            let i = mind.decide(&obs, seed * 7919 + t);
            obs.tick += 1;
            obs.homeostasis[3] -= if options[i].verb > 0 { 0.012 } else { 0.0 };
            obs.homeostasis[0] += if options[i].verb == 2 { 0.01 } else { 0.0 };
            mind.observe_outcome(&obs);
            i
        };
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x51;
        for t in 0..150 {
            live(t, energy, &[act((pseudo_f32(&mut rng) * 3.0) as u8)]);
        }
        chosen[live(150, energy, &offered.map(act))] += 1;
    }
    chosen
}

/// Effort is felt at full strength too, so nobody makes it for nothing. A pressing need drowns
/// that feeling: the hungry make the effort even for a little food.
#[test]
fn v2_effort_is_felt_unless_a_need_presses() {
    let idle = efforts_made(0.97, [0, 1]);
    assert!(idle[1] < 20, "made an effort for nothing {} of 200 times", idle[1]);
    let hungry = efforts_made(0.3, [0, 2]);
    assert!(hungry[1] > 180, "hungry, made the effort for food {} of 200 times", hungry[1]);
}

/// Being comfortable does not make one curious. New surroundings do.
#[test]
fn v2_newness_feeds_curiosity_and_comfort_does_not() {
    let act = |verb| ActionOption { verb, target_slot: None, param: 0 };
    // Verb 1 is known to bring a little, verb 2 was never tried.
    let tries = |feelings: FeelingSignals| -> Vec<bool> {
        (0..400u64).map(|seed| {
            let all = MacroMindConfig::default();
            let config = MacroMindConfig { enable_routines: false, enable_habits: false, ..all };
            let mut mind = MacroHumanMind::new_with_config(config);
            let gain = 0.10 + 0.002 * (seed % 100) as f32;
            for t in 0..20 {
                one_tick(&mut mind, seed, t, 1, &[act(1)], &[], |_| (gain, 1));
            }
            let obs = UniversalObservation {
                tick: 20,
                age_ratio: 0.01,
                homeostasis: [0.4, 0.8, 0.9, 0.9],
                feelings,
                options: vec![act(1), act(2)],
                ..Default::default()
            };
            mind.decide(&obs, seed) == 1
        }).collect()
    };
    // The body's older curiosity rises with comfort.
    let feel = |comfort: f32, newness| FeelingSignals {
        comfort,
        curiosity: 0.7 * newness + 0.3 * comfort,
        newness,
        ..Default::default()
    };
    assert_eq!(tries(feel(0.6, 0.2)), tries(feel(1.0, 0.2)), "comfort changed what was tried");
    let count = |v: Vec<bool>| v.iter().filter(|&&b| b).count();
    let (old, new) = (count(tries(feel(0.6, 0.0))), count(tries(feel(0.6, 1.0))));
    assert!(new > old + 40, "tried something new {new} times in new surroundings, {old} in old");
}

/// Two bushes alike in everything but one unnamed trait, which changes sides all the time. Striking
/// the one that shows a lot of it drops something edible, which still has to be eaten. Returns the
/// strikes on that one and on the other, from tick `from` on, over so many lives.
fn bushes_struck(trait_idx: usize, shown: bool, from: u64, ticks: u64, lives: u64) -> [u32; 2] {
    let thing = |handle, features| PerceivedEntity {
        handle,
        identity: 0,
        is_agent: false,
        dist_norm: if handle == 2 { 0.0 } else { 0.25 },
        dir: [0.0; 2],
        features,
        last_verb: 255,
        last_param: 0,
        last_target: None,
        last_signal: [0.0; 4],
        apparent_state: 0.0,
    };
    let mut bush = [0.4f32; ENTITY_FEAT_DIM];
    let mut food = [0.1f32; ENTITY_FEAT_DIM];
    (bush[10], food[10], food[5]) = (1.0, 0.0, 0.6);
    let mut struck = [0u32; 2];
    for seed in 0..lives {
        let mut mind = MacroHumanMind::new();
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x33;
        let mut dropped = false;
        let mut obs = UniversalObservation::default();
        for tick in 0..ticks {
            let rich = (pseudo_f32(&mut rng) < 0.5) as usize;
            let look = |obs: &mut UniversalObservation, rng: &mut u64, energy: f32, dropped: bool| {
                obs.age_ratio = tick as f32 / 1500.0;
                obs.homeostasis = [energy, 0.9, 0.9, 0.9];
                obs.feelings = FeelingSignals {
                    comfort: 0.7,
                    curiosity: 0.5,
                    newness: 0.3,
                    ..Default::default()
                };
                obs.entities.clear();
                for slot in 0..2 {
                    let mut f = bush;
                    let level = if slot == rich { 0.9 } else { 0.2 };
                    f[trait_idx] = if shown { level + pseudo_f32(rng) * 0.1 } else { 0.4 };
                    obs.entities.push(thing(slot, f));
                }
                if dropped {
                    obs.entities.push(thing(2, food));
                }
            };
            obs.tick = tick;
            look(&mut obs, &mut rng, 0.4, dropped);
            obs.options.clear();
            obs.options.push(ActionOption { verb: 0, target_slot: None, param: 0 });
            for slot in 0..2 {
                obs.options.push(ActionOption { verb: 8, target_slot: Some(slot), param: 0 });
            }
            if dropped {
                obs.options.push(ActionOption { verb: 4, target_slot: Some(2), param: 0 });
            }
            let did = obs.options[mind.decide(&obs, seed * 7919 + tick)];
            let mut energy = 0.394;
            match did.verb {
                8 => {
                    let slot = did.target_slot.unwrap_or(0) as usize;
                    energy -= 0.004;
                    dropped |= slot == rich;
                    if tick >= from {
                        struck[(slot != rich) as usize] += 1;
                    }
                }
                4 => (energy, dropped) = (energy + 0.25, false),
                _ => {}
            }
            obs.tick = tick + 1;
            look(&mut obs, &mut rng, energy, dropped);
            mind.observe_outcome(&obs);
        }
    }
    struck
}

/// Things that look different and turn out different are told apart, also when what they bring comes
/// only later, and whichever trait it is that tells them apart. Nobody is born knowing it.
#[test]
fn v2_what_a_thing_looks_like_guides_what_is_done_with_it() {
    let share = |[rich, other]: [u32; 2]| rich as f32 / (rich + other).max(1) as f32;
    for trait_idx in [3, ENTITY_FEAT_DIM - 1] {
        // A few moments later they have begun to learn it.
        let newborn = share(bushes_struck(trait_idx, true, 0, 4, 2_000));
        assert!((newborn - 0.5).abs() < 0.05, "trait {trait_idx}: newborns already took {newborn:.2}");
        let lived = share(bushes_struck(trait_idx, true, 400, 800, 40));
        assert!(lived > 0.75, "trait {trait_idx}: after a life with both, only {lived:.2} took the rich one");
    }
    let blind = share(bushes_struck(3, false, 400, 800, 40));
    assert!((blind - 0.5).abs() < 0.08, "without seeing the trait, {blind:.2}");
}

/// Out of 400 watchers, how many do with the first kind of thing what they saw someone far away
/// do, rather than with the second kind. `looks_better(kind of thing, tick)` tells how the other
/// person looks after dealing with a thing, next to how they looked before.
fn copied(looks_better: impl Fn(usize, u64) -> f32) -> u32 {
    let thing = |kind: usize, handle, away: f32| {
        let mut features = [0.1; ENTITY_FEAT_DIM];
        features[2 + 4 * kind..][..4].fill(0.9);
        let dir = [away, 0.0];
        PerceivedEntity { handle, dist_norm: away, dir, features, last_verb: 255, ..Default::default() }
    };
    let scene = |tick: u64, entities, options: &[(u8, Option<u16>)]| UniversalObservation {
        tick,
        age_ratio: 0.02,
        homeostasis: [0.6, 0.8, 0.9, 0.9],
        feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
        entities,
        options: options
            .iter()
            .map(|&(verb, target_slot)| ActionOption { verb, target_slot, param: 0 })
            .collect(),
        ..Default::default()
    };
    (0..400u64)
        .filter(|&life| {
            let mut mind = MacroHumanMind::new();
            for t in 0..80u64 {
                let kind = (mix64(life * 1_000 + t) >> 63) as usize;
                let handle = 100 + t as usize;
                let person = |last_verb, apparent_state| PerceivedEntity {
                    handle: 1,
                    identity: 9,
                    is_agent: true,
                    dist_norm: 0.9,
                    dir: [0.9, 0.0],
                    last_verb,
                    last_target: Some((false, handle)),
                    apparent_state,
                    ..Default::default()
                };
                let before = vec![person(255, 0.5), thing(kind, handle, 0.9)];
                let after = vec![person(8, 0.5 + looks_better(kind, t)), thing(kind, handle, 0.9)];
                let _ = mind.decide(&scene(2 * t, before, &[(6, None)]), mix64(life + t));
                mind.observe_outcome(&scene(2 * t + 1, after, &[]));
            }
            let both = vec![thing(0, 1, 0.0), thing(1, 2, 0.0)];
            mind.decide(&scene(200, both, &[(8, Some(0)), (8, Some(1))]), mix64(life)) == 0
        })
        .count() as u32
}

/// What people do is only worth copying as far as they are better off after it than usual.
#[test]
fn v2_what_comes_anyway_makes_nothing_worth_copying() {
    let n = copied(|_, t| if t % 4 == 0 { 0.15 } else { 0.0 });
    assert!((150..=250).contains(&n), "{n} of 400");
}

#[test]
fn v2_what_helps_others_is_tried_and_seen_failures_count() {
    let helps = copied(|kind, _| if kind == 0 { 0.10 } else { 0.0 });
    let harms = copied(|kind, _| if kind == 0 { -0.10 } else { 0.0 });
    // Now and then it goes well, but mostly badly.
    let mostly_harms = copied(|kind, t| match (kind, t % 4) {
        (0, 0) => 0.10,
        (0, _) => -0.10,
        _ => 0.0,
    });
    assert!(helps > 340, "{helps} of 400");
    assert!(harms < 60 && mostly_harms < 60, "{harms} and {mostly_harms} of 400");
}

/// Hard work that feeds people a few moments later is worth copying, though it tires them first.
/// The same work is not worth copying when nothing comes of it.
#[test]
fn v2_what_pays_off_later_is_worth_copying_too() {
    let thing = |kind: usize, handle, away: f32| {
        let mut features = [0.1; ENTITY_FEAT_DIM];
        features[2 + 4 * kind..][..4].fill(0.9);
        PerceivedEntity { handle, dist_norm: away, features, last_verb: 255, ..Default::default() }
    };
    let copied = |pays_off: bool| {
        (0..400u64)
            .filter(|&life| {
                let mut mind = MacroHumanMind::new();
                let mut looks = 0.5;
                let scene = |tick, looks, last: (u8, usize), entities: Vec<PerceivedEntity>, options| {
                    let (last_verb, kind) = last;
                    let person = PerceivedEntity {
                        handle: 1,
                        identity: 9,
                        is_agent: true,
                        dist_norm: 0.9,
                        last_verb,
                        last_target: (last_verb == 8).then_some((false, 100 + kind)),
                        apparent_state: looks,
                        ..Default::default()
                    };
                    UniversalObservation {
                        tick,
                        age_ratio: 0.02,
                        homeostasis: [0.6, 0.8, 0.9, 0.9],
                        feelings: FeelingSignals { comfort: 0.7, curiosity: 0.5, ..Default::default() },
                        entities: [vec![person], entities].concat(),
                        options,
                        ..Default::default()
                    }
                };
                let option = |verb, target_slot| ActionOption { verb, target_slot, param: 0 };
                let far = || vec![thing(0, 100, 0.9), thing(1, 101, 0.9)];
                // Every ten ticks: strikes one of the two things twice, then rests. Striking the
                // first one brings a meal two ticks later.
                for t in 0..300u64 {
                    let kind = (mix64(life * 1_000 + t / 10) >> 63) as usize;
                    let deed = if t % 10 < 2 { (8, kind) } else { (0, 0) };
                    let _ = mind.decide(&scene(2 * t, looks, (255, 0), far(), vec![option(6, None)]), t);
                    looks += match t % 10 {
                        0 | 1 => -0.01,
                        3 if kind == 0 && pays_off => 0.15,
                        _ => 0.0,
                    };
                    mind.observe_outcome(&scene(2 * t + 1, looks, deed, far(), vec![]));
                }
                let near = vec![thing(0, 1, 0.0), thing(1, 2, 0.0)];
                let options = vec![option(8, Some(1)), option(8, Some(2))];
                mind.decide(&scene(900, looks, (255, 0), near, options), mix64(life)) == 0
            })
            .count()
    };
    let (useful, useless) = (copied(true), copied(false));
    // Chance alone would give 200, give or take 10.
    assert!(useful > 280, "useful work was copied by {useful} of 400");
    assert!((150..=250).contains(&useless), "useless work on one of two things: {useless} of 400");
}

/// A life among things of one sort, two at a time. They differ a little in every way, and one
/// unnamed trait tells how much one of them feeds.
///
/// Far away, one first has to walk up to one of them, and can only eat that one or leave it.
/// From tick `turns` on it is the things that show little of the trait that feed.
struct Picking {
    trait_idx: usize,
    far: bool,
    /// How many of them feed at all.
    feeding: f32,
    /// Whether much else happens to the body: weather, and things to get warm at that differ in
    /// another trait.
    busy: bool,
    /// Things further off that look altogether different, in many other traits.
    trees: usize,
    /// How much of the trait the things that feed show, from and to.
    shows: [f32; 2],
    /// Whether the trait has anything to do with what a thing brings. If not, luck decides.
    telling: bool,
    turns: u64,
    from: u64,
    ticks: u64,
    lives: u64,
}

/// The trait that tells how warm a thing of the other sort is.
const WARM_TRAIT: usize = 7;

/// How often the better of two clearly different things was taken from tick `from` on.
fn better_one_taken(p: &Picking) -> f32 {
    let (mut better, mut all) = (0u32, 0u32);
    let option = |verb, slot| ActionOption { verb, target_slot: slot, param: 0 };
    for seed in 0..p.lives {
        let mut mind = MacroHumanMind::new();
        let mut rng = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x71;
        let mut sorts = [[0.0f32; ENTITY_FEAT_DIM]; 2];
        sorts.iter_mut().flatten().for_each(|f| *f = 0.2 + 0.4 * pseudo_f32(&mut rng));
        let mut at_hand: Option<[f32; ENTITY_FEAT_DIM]> = None;
        let mut warmth = 0.5f32;
        for tick in 0..p.ticks {
            let mut looks = [sorts[0], sorts[0], sorts[1]];
            for look in &mut looks {
                look.iter_mut().for_each(|f| *f += 0.2 * pseudo_f32(&mut rng));
            }
            for look in &mut looks[..2] {
                let (feeds, level) = (pseudo_f32(&mut rng) < p.feeding, pseudo_f32(&mut rng));
                look[p.trait_idx] = if feeds { p.shows[0] + (p.shows[1] - p.shows[0]) * level } else { 0.05 * level };
            }
            looks[2][WARM_TRAIT] = pseudo_f32(&mut rng);
            let feeds = |look: &[f32; ENTITY_FEAT_DIM], luck: f32| {
                let shown = if p.telling { look[p.trait_idx] } else { luck };
                let most = if p.shows[1] < 0.6 { 0.85 } else { 0.3 };
                most * if tick < p.turns { shown } else { 1.0 - shown }
            };
            let thing = |slot: usize, features, dist_norm| PerceivedEntity {
                handle: slot + tick as usize * 3,
                identity: 0,
                is_agent: false,
                dist_norm,
                dir: [dist_norm, 0.0],
                features,
                last_verb: 255,
                last_param: 0,
                last_target: None,
                last_signal: [0.0; 4],
                apparent_state: 0.0,
            };
            let mut obs = UniversalObservation {
                tick,
                age_ratio: tick as f32 / 2000.0,
                homeostasis: [0.4, warmth, 0.9, 0.9],
                feelings: FeelingSignals { comfort: 0.7, newness: 0.3, ..Default::default() },
                options: vec![option(0, None)],
                ..Default::default()
            };
            let walks = p.far && at_hand.is_none();
            match at_hand {
                Some(look) => obs.entities.push(thing(0, look, 0.0)),
                None => {
                    let dist = if p.far { 0.75 } else { 0.0 };
                    obs.entities.extend([0, 1].map(|k| thing(k, looks[k], dist)));
                }
            }
            for slot in 0..obs.entities.len() as u16 {
                obs.options.push(option(if walks { 2 } else { 4 }, Some(slot)));
            }
            if p.busy {
                let slot = obs.entities.len() as u16;
                obs.entities.push(thing(2, looks[2], 0.0));
                obs.options.extend([4, 3].map(|verb| option(verb, Some(slot))));
            }
            for tree in 0..p.trees {
                let mut look = sorts[0];
                for k in (0..ENTITY_FEAT_DIM).filter(|k| *k != p.trait_idx && k % 2 == 0) {
                    look[k] = 0.8 + 0.2 * pseudo_f32(&mut rng);
                }
                look[p.trait_idx] = 0.0;
                let mut it = thing(0, look, 0.75);
                it.handle = 1_000_000 + tree * 3 + 2;
                obs.entities.push(it);
            }
            let did = obs.options[mind.decide(&obs, seed * 7919 + tick)];
            let luck = pseudo_f32(&mut rng);
            let taken = did.target_slot.map(|s| s as usize);
            let of_the_two = taken.filter(|&k| k < 2 && obs.entities[k].handle % 3 != 2);
            if let (Some(k), None) = (of_the_two, at_hand) {
                let shown = [k, 1 - k].map(|i| looks[i][p.trait_idx]);
                if tick >= p.from && (shown[0] - shown[1]).abs() > 0.2 {
                    all += 1;
                    better += u32::from((shown[0] > shown[1]) == (tick < p.turns));
                }
            }
            obs.tick += 1;
            obs.homeostasis[0] -= 0.006;
            if p.busy {
                obs.homeostasis[1] += 0.12 * (pseudo_f32(&mut rng) - 0.5) + 0.05 * (0.5 - warmth);
                if did.verb == 3 {
                    obs.homeostasis[1] += 0.2 * (looks[2][WARM_TRAIT] - 0.3);
                }
                warmth = obs.homeostasis[1].clamp(0.2, 0.9);
            }
            at_hand = match of_the_two {
                Some(k) if walks => {
                    obs.entities[k].dist_norm = 0.0;
                    Some(looks[k])
                }
                Some(k) => {
                    obs.homeostasis[0] += feeds(&obs.entities[k].features, luck);
                    obs.entities.remove(k);
                    None
                }
                None => None,
            };
            mind.observe_outcome(&obs);
        }
    }
    better as f32 / all.max(1) as f32
}

const PICKING: Picking = Picking {
    trait_idx: 3,
    far: false,
    feeding: 0.5,
    busy: false,
    trees: 0,
    shows: [0.4, 1.0],
    telling: true,
    turns: u64::MAX,
    from: 300,
    ticks: 600,
    lives: 40,
};

/// Draft for Phase 5 step 2: prints how often the better thing is taken, and decides nothing yet.
/// The checks that must hold are written from it before anything is built.
#[test]
#[ignore = "prints only"]
fn v2_how_often_the_better_one_is_taken() {
    for (trees, busy) in [(0, false), (0, true), (8, false), (8, true)] {
        for (far, feeding) in [(false, 0.5), (false, 0.1), (true, 0.5), (true, 0.1)] {
            for trait_idx in [3, ENTITY_FEAT_DIM - 1] {
                let shares = [0, 300, 900].map(|from| {
                    let shows = [0.25, 0.5];
                    let ticks = from + 300;
                    better_one_taken(&Picking {
                        trait_idx, far, feeding, busy, trees, shows, from, ticks, ..PICKING
                    })
                });
                println!("{shares:.2?} trees {trees} busy {busy} far {far} feeding {feeding} trait {trait_idx}");
            }
        }
    }
}
