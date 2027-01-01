use mind_core::v2::{
    lifespan_plasticity, ActionOption, MacroHumanMind, MacroMindConfig, PerceivedEntity,
    UniversalMind, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, MAX_CONCEPTS, MAX_HABITS,
    MAX_MODELS, MAX_ROUTINES, SELF_FEAT_DIM,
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
    let mut avoided = 0usize;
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
    assert!(
        avoided >= 10,
        "episodic caution should avoid unfamiliar high-f[9] entity after severe hits, avoided {}/12",
        avoided
    );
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

#[test]
fn v2_cue_stream_ignores_random_babbling_and_learns_predictive_cue() {
    // Part A: Random uncorrelated ambient_cues must NOT fragment self_protos or open cue gates.
    let mut babble_mind = MacroHumanMind::new();
    let mut rng = 0x1122_3344_5566_7788u64;
    let opts = vec![
        ActionOption {
            verb: 0,
            target_slot: None,
            param: 0,
        },
        ActionOption {
            verb: 0,
            target_slot: None,
            param: 1,
        },
    ];
    for t in 0..80u64 {
        let mut cues = [0.0f32; CUE_DIM];
        if pseudo_f32(&mut rng) > 0.5 {
            cues[0] = 1.0;
        }
        if pseudo_f32(&mut rng) > 0.5 {
            cues[1] = 1.0;
        }
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.1,
            homeostasis: [0.60, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.72,
                curiosity: 0.45,
                ..Default::default()
            },
            self_features: [0.5, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ambient_cues: cues,
            options: opts.clone(),
            ..Default::default()
        };
        let _ = babble_mind.decide(&obs, t * 41 + 3);
        let good = pseudo_f32(&mut rng) > 0.5;
        babble_mind.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.1,
            homeostasis: [if good { 0.80 } else { 0.55 }, 0.80, if good { 0.90 } else { 0.80 }, 0.90],
            feelings: FeelingSignals {
                comfort: 0.72,
                ..Default::default()
            },
            self_features: [0.5, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ..Default::default()
        });
    }
    let tel_b = babble_mind.telemetry();
    assert_eq!(
        tel_b.self_protos_active, 1,
        "noisy ambient_cues must not fragment bodily self_protos, got {}",
        tel_b.self_protos_active
    );
    assert_eq!(
        tel_b.active_gated_cues, 0,
        "uncorrelated random babbling must keep cue gates closed, got {}",
        tel_b.active_gated_cues
    );

    // Part B: Predictive cues (cue 0 -> param 0 wins; cue 1 -> param 1 wins) must open gates and steer choice.
    let mut mind = MacroHumanMind::new();
    let mut eval_correct = 0usize;
    for t in 0..100u64 {
        let which = (t % 2) as usize;
        let mut cues = [0.0f32; CUE_DIM];
        cues[which] = 1.0;
        let obs = UniversalObservation {
            tick: t * 4,
            age_ratio: 0.08,
            homeostasis: [0.55, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.72,
                curiosity: 0.45,
                ..Default::default()
            },
            self_features: [0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ambient_cues: cues,
            options: opts.clone(),
            ..Default::default()
        };
        let choice = mind.decide(&obs, t * 79 + 11);
        let ok = choice == which;
        if t >= 80 && ok {
            eval_correct += 1;
        }
        let (ne, ni) = if ok { (0.85, 0.90) } else { (0.52, 0.65) };
        // Clear cues on outcome tick (no echo overlap into next trial).
        mind.observe_outcome(&UniversalObservation {
            tick: t * 4 + 1,
            age_ratio: 0.08,
            homeostasis: [ne, 0.80, ni, 0.90],
            feelings: FeelingSignals {
                comfort: if ok { 0.82 } else { 0.55 },
                ..Default::default()
            },
            self_features: [0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ..Default::default()
        });
        // Two silent ticks so cue_echo decays below 0.25 before the alternating trial.
        for s in 0..3u64 {
            let silent = UniversalObservation {
                tick: t * 4 + 2 + s,
                age_ratio: 0.08,
                homeostasis: [0.65, 0.80, 0.90, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.75,
                    ..Default::default()
                },
                self_features: [0.9, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                options: vec![ActionOption {
                    verb: 6,
                    target_slot: None,
                    param: 0,
                }],
                ..Default::default()
            };
            let _ = mind.decide(&silent, t * 13 + s);
            mind.observe_outcome(&silent);
        }
    }
    let tel = mind.telemetry();
    assert!(
        tel.active_gated_cues >= 1,
        "predictive ambient cues must open attentional gate, got {}",
        tel.active_gated_cues
    );
    assert!(
        eval_correct >= 15,
        "mind should follow predictive ambient cues (>= 15/20), got {}/20",
        eval_correct
    );
}

#[test]
fn v2_routine_chunk_crystallizes_executes_multistep_and_interrupts_on_shock() {
    let mut mind = MacroHumanMind::new();
    let mut feat_raw = [0.1f32; ENTITY_FEAT_DIM];
    feat_raw[4] = 0.90;
    feat_raw[11] = 0.90;
    let mut feat_ready = [0.1f32; ENTITY_FEAT_DIM];
    feat_ready[4] = 0.90;
    feat_ready[11] = 0.10;

    let mut tick = 0u64;
    // Phase A: 40 cycles of a 2-step sequence:
    //   step 0: verb 1 on raw entity (-0.03 energy, transforms raw -> ready)
    //   step 1: verb 0 on ready entity (+0.32 energy)
    for _ in 0..40 {
        let obs0 = UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.55, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.74,
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: feat_raw,
                ..Default::default()
            }],
            options: vec![
                ActionOption {
                    verb: 1,
                    target_slot: Some(0),
                    param: 0,
                },
                ActionOption {
                    verb: 2,
                    target_slot: None,
                    param: 0,
                },
            ],
            ..Default::default()
        };
        let c0 = mind.decide(&obs0, tick * 37 + 1);
        tick += 1;
        let transformed = c0 == 0;
        let next_feat = if transformed { feat_ready } else { feat_raw };
        let obs1 = UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [if transformed { 0.52 } else { 0.55 }, 0.85, 0.92, 0.86],
            feelings: FeelingSignals {
                comfort: 0.72,
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: next_feat,
                ..Default::default()
            }],
            options: vec![
                ActionOption {
                    verb: 0,
                    target_slot: Some(0),
                    param: 0,
                },
                ActionOption {
                    verb: 2,
                    target_slot: None,
                    param: 0,
                },
            ],
            ..Default::default()
        };
        mind.observe_outcome(&obs1);
        let c1 = mind.decide(&obs1, tick * 37 + 2);
        tick += 1;
        let ate = transformed && c1 == 0;
        mind.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [if ate { 0.84 } else { 0.52 }, 0.85, 0.92, 0.88],
            feelings: FeelingSignals {
                comfort: if ate { 0.84 } else { 0.70 },
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: feat_raw,
                ..Default::default()
            }],
            ..Default::default()
        });
    }

    let tel_a = mind.telemetry();
    assert!(
        tel_a.routines_active > 0 && tel_a.routine_fires >= 10,
        "2-step preparatory+reward sequence must crystallize and execute as System 1 routine (active={}, fires={})",
        tel_a.routines_active,
        tel_a.routine_fires
    );

    // Phase B: Shock on step 0 (-0.30 integrity) must spike surprise and halt routine execution.
    let fires_before = tel_a.routine_fires;
    let obs_shock = UniversalObservation {
        tick,
        age_ratio: 0.15,
        homeostasis: [0.55, 0.85, 0.92, 0.90],
        feelings: FeelingSignals {
            comfort: 0.74,
            curiosity: 0.40,
            ..Default::default()
        },
        entities: vec![PerceivedEntity {
            handle: 1,
            dist_norm: 0.0,
            features: feat_raw,
            ..Default::default()
        }],
        options: vec![
            ActionOption {
                verb: 1,
                target_slot: Some(0),
                param: 0,
            },
            ActionOption {
                verb: 2,
                target_slot: None,
                param: 0,
            },
        ],
        ..Default::default()
    };
    let _ = mind.decide(&obs_shock, 9001);
    mind.observe_outcome(&UniversalObservation {
        tick: tick + 1,
        age_ratio: 0.15,
        homeostasis: [0.50, 0.85, 0.58, 0.80],
        feelings: FeelingSignals {
            comfort: 0.48,
            fear: 0.55,
            ..Default::default()
        },
        entities: vec![PerceivedEntity {
            handle: 1,
            dist_norm: 0.0,
            features: feat_ready,
            ..Default::default()
        }],
        ..Default::default()
    });
    assert!(
        mind.telemetry().surprise_ema >= 0.22,
        "unexpected pain mid-routine must spike surprise >= 0.22, got {:.3}",
        mind.telemetry().surprise_ema
    );
    // Next tick should NOT continue the aborted routine.
    let fires_after_shock = mind.telemetry().routine_fires;
    let next_obs = UniversalObservation {
        tick: tick + 2,
        age_ratio: 0.15,
        homeostasis: [0.50, 0.85, 0.58, 0.80],
        feelings: FeelingSignals {
            comfort: 0.48,
            fear: 0.55,
            ..Default::default()
        },
        entities: vec![PerceivedEntity {
            handle: 1,
            dist_norm: 0.0,
            features: feat_ready,
            ..Default::default()
        }],
        options: vec![
            ActionOption {
                verb: 0,
                target_slot: Some(0),
                param: 0,
            },
            ActionOption {
                verb: 2,
                target_slot: None,
                param: 0,
            },
        ],
        ..Default::default()
    };
    let _ = mind.decide(&next_obs, 9002);
    assert_eq!(
        mind.telemetry().routine_fires,
        fires_after_shock,
        "aborted routine must not continue firing after shock (before={}, after={})",
        fires_before,
        fires_after_shock
    );
}

#[test]
fn v2_cue_stream_and_routines_respect_bounds_and_disable_toggles() {
    let mut bounded = MacroHumanMind::new();
    let mut no_routines = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_routines: false,
        ..MacroMindConfig::default()
    });
    let mut no_cues = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_cue_stream: false,
        ..MacroMindConfig::default()
    });
    let mut rng = 0x9988_7766_5544_3322u64;

    for t in 0..260u64 {
        let mut f = [0.0f32; ENTITY_FEAT_DIM];
        for k in 0..ENTITY_FEAT_DIM {
            f[k] = pseudo_f32(&mut rng);
        }
        let mut cues = [0.0f32; CUE_DIM];
        cues[(t as usize) % CUE_DIM] = 1.0;
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.10,
            homeostasis: [0.55, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.72,
                curiosity: 0.50,
                ..Default::default()
            },
            ambient_cues: cues,
            entities: vec![PerceivedEntity {
                handle: 1,
                dist_norm: 0.0,
                features: f,
                ..Default::default()
            }],
            options: vec![ActionOption {
                verb: (t % 5) as u8,
                target_slot: Some(0),
                param: 0,
            }],
            ..Default::default()
        };
        let next = UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.10,
            homeostasis: [if t % 2 == 1 { 0.85 } else { 0.54 }, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            ..Default::default()
        };
        let _ = bounded.decide(&obs, t * 17 + 1);
        bounded.observe_outcome(&next);
        let _ = no_routines.decide(&obs, t * 17 + 1);
        no_routines.observe_outcome(&next);
        let _ = no_cues.decide(&obs, t * 17 + 1);
        no_cues.observe_outcome(&next);

        let tel = bounded.telemetry();
        assert!(tel.routines_active <= MAX_ROUTINES);
        assert!(tel.models_active <= MAX_MODELS);
        assert!(tel.habits_active <= MAX_HABITS);
        assert!(tel.concepts_active <= MAX_CONCEPTS);
    }

    assert!(bounded.telemetry().forgotten_total > 0);
    assert_eq!(
        no_routines.telemetry().routines_active,
        0,
        "enable_routines=false must keep routines_active == 0"
    );
    assert_eq!(
        no_routines.telemetry().routine_fires,
        0,
        "enable_routines=false must keep routine_fires == 0"
    );
    assert_eq!(
        no_cues.telemetry().active_gated_cues,
        0,
        "enable_cue_stream=false must keep active_gated_cues == 0"
    );
}

#[test]
fn v2_face_model_tracks_observed_competence_and_signal_reliability() {
    let mut mind = MacroHumanMind::new();
    let self_opt = vec![ActionOption {
        verb: 2,
        target_slot: None,
        param: 0,
    }];

    // Part A: Peer A (id=101) repeatedly gains vitality; Peer B (id=202) repeatedly declines.
    for t in 0..10u64 {
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.15,
            homeostasis: [0.70, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            entities: vec![
                PerceivedEntity {
                    handle: 1,
                    identity: 101,
                    is_agent: true,
                    dist_norm: 0.2,
                    apparent_state: 0.45,
                    last_verb: 255,
                    ..Default::default()
                },
                PerceivedEntity {
                    handle: 2,
                    identity: 202,
                    is_agent: true,
                    dist_norm: 0.3,
                    apparent_state: 0.70,
                    last_verb: 255,
                    ..Default::default()
                },
            ],
            options: self_opt.clone(),
            ..Default::default()
        };
        let _ = mind.decide(&obs, t * 19 + 1);
        mind.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.15,
            homeostasis: [0.70, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            entities: vec![
                PerceivedEntity {
                    handle: 1,
                    identity: 101,
                    is_agent: true,
                    dist_norm: 0.2,
                    apparent_state: 0.75,
                    last_verb: 1,
                    ..Default::default()
                },
                PerceivedEntity {
                    handle: 2,
                    identity: 202,
                    is_agent: true,
                    dist_norm: 0.3,
                    apparent_state: 0.45,
                    last_verb: 1,
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
    }

    let comp_a = mind.audit_face_competence(101).unwrap_or(0.0);
    let comp_b = mind.audit_face_competence(202).unwrap_or(0.0);
    assert!(
        comp_a > 0.25,
        "consistently thriving peer A must accumulate positive observed_competence > 0.25, got {:.3}",
        comp_a
    );
    assert!(
        comp_b < -0.20,
        "consistently declining peer B must accumulate negative observed_competence < -0.20, got {:.3}",
        comp_b
    );

    // Part B: Speaker A (id=303) speaks before positive gains; Speaker B (id=404) speaks before harm.
    let mut tick = 40u64;
    for _ in 0..8 {
        // Reliable speaker A precedes a +0.25 energy gain.
        let obs_a = UniversalObservation {
            tick,
            age_ratio: 0.15,
            homeostasis: [0.55, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.75,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 3,
                identity: 303,
                is_agent: true,
                dist_norm: 0.2,
                apparent_state: 0.70,
                last_signal: [0.9, 0.0, 0.0, 0.0],
                ..Default::default()
            }],
            options: self_opt.clone(),
            ..Default::default()
        };
        let _ = mind.decide(&obs_a, tick * 17 + 3);
        mind.observe_outcome(&UniversalObservation {
            tick: tick + 1,
            age_ratio: 0.15,
            homeostasis: [0.80, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.84,
                ..Default::default()
            },
            ..Default::default()
        });
        // Gap > 3 ticks so recent_speakers does not cross-attribute between A and B.
        tick += 6;

        // Unreliable speaker B precedes a -0.25 integrity hit.
        let obs_b = UniversalObservation {
            tick,
            age_ratio: 0.15,
            homeostasis: [0.70, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.75,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 4,
                identity: 404,
                is_agent: true,
                dist_norm: 0.2,
                apparent_state: 0.70,
                last_signal: [0.9, 1.0, 0.0, 0.0],
                ..Default::default()
            }],
            options: self_opt.clone(),
            ..Default::default()
        };
        let _ = mind.decide(&obs_b, tick * 17 + 5);
        mind.observe_outcome(&UniversalObservation {
            tick: tick + 1,
            age_ratio: 0.15,
            homeostasis: [0.70, 0.80, 0.62, 0.85],
            feelings: FeelingSignals {
                comfort: 0.50,
                fear: 0.40,
                ..Default::default()
            },
            ..Default::default()
        });
        tick += 6;
    }

    let rel_a = mind.audit_face_signal_reliability(303).unwrap_or(0.0);
    let rel_b = mind.audit_face_signal_reliability(404).unwrap_or(0.0);
    assert!(
        rel_a > 0.15,
        "speaker A preceding gains must gain positive signal_reliability > 0.15, got {:.3}",
        rel_a
    );
    assert!(
        rel_b < -0.15,
        "speaker B preceding harm must gain negative signal_reliability < -0.15, got {:.3}",
        rel_b
    );
}

#[test]
fn v2_youth_imitates_competent_elder_multistep_routine_and_requires_self_verification() {
    let mut youth = MacroHumanMind::new();
    let mut no_soc = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_social_obs: false,
        ..MacroMindConfig::default()
    });
    let mut no_rout = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_routines: false,
        ..MacroMindConfig::default()
    });

    let mut feat_raw = [0.1f32; ENTITY_FEAT_DIM];
    feat_raw[4] = 0.90;
    feat_raw[11] = 0.90;
    let mut feat_ready = [0.1f32; ENTITY_FEAT_DIM];
    feat_ready[4] = 0.90;
    feat_ready[11] = 0.10;

    let idle_opt = vec![ActionOption {
        verb: 7,
        target_slot: None,
        param: 0,
    }];

    // Tick 0: Youth watches elder (id=505) execute step 0 (verb 1 near raw entity).
    let obs_t0 = UniversalObservation {
        tick: 0,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.85, 0.92, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            curiosity: 0.45,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 10,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_raw,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 20,
                identity: 505,
                is_agent: true,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                apparent_state: 0.50,
                last_verb: 255,
                ..Default::default()
            },
        ],
        options: idle_opt.clone(),
        ..Default::default()
    };
    let next_t0 = UniversalObservation {
        tick: 1,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.85, 0.92, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            curiosity: 0.45,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 10,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_raw,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 20,
                identity: 505,
                is_agent: true,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                apparent_state: 0.50,
                last_verb: 1,
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    // Tick 1: Youth watches elder execute step 1 (verb 0 near ready entity) and visibly gain vitality.
    let obs_t1 = UniversalObservation {
        tick: 2,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.85, 0.92, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            curiosity: 0.45,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 11,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_ready,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 20,
                identity: 505,
                is_agent: true,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                apparent_state: 0.50,
                last_verb: 255,
                ..Default::default()
            },
        ],
        options: idle_opt.clone(),
        ..Default::default()
    };
    let next_t1 = UniversalObservation {
        tick: 3,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.85, 0.92, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            curiosity: 0.45,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 11,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_ready,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 20,
                identity: 505,
                is_agent: true,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                apparent_state: 0.82,
                last_verb: 0,
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    for m in [&mut youth, &mut no_soc, &mut no_rout] {
        let _ = m.decide(&obs_t0, 101);
        m.observe_outcome(&next_t0);
        let _ = m.decide(&obs_t1, 102);
        m.observe_outcome(&next_t1);
    }

    assert!(
        youth.telemetry().social_routines_seeded >= 1,
        "youth observing elder's 2-step sequence must seed a tentative social routine scaffold, got {}",
        youth.telemetry().social_routines_seeded
    );
    assert_eq!(
        no_soc.telemetry().social_routines_seeded,
        0,
        "enable_social_obs=false must not seed social routines"
    );
    assert_eq!(
        no_rout.telemetry().social_routines_seeded,
        0,
        "enable_routines=false must not seed social routines"
    );

    // Before self-verification, the seeded routine must NOT fire on System 1 autopilot.
    let test_obs = UniversalObservation {
        tick: 4,
        age_ratio: 0.02,
        homeostasis: [0.55, 0.85, 0.92, 0.90],
        feelings: FeelingSignals {
            comfort: 0.75,
            curiosity: 0.45,
            ..Default::default()
        },
        entities: vec![PerceivedEntity {
            handle: 10,
            dist_norm: 0.15,
            dir: [1.0, 0.0],
            features: feat_raw,
            ..Default::default()
        }],
        options: vec![
            ActionOption {
                verb: 1,
                target_slot: Some(0),
                param: 0,
            },
            ActionOption {
                verb: 7,
                target_slot: None,
                param: 0,
            },
        ],
        ..Default::default()
    };
    let _ = youth.decide(&test_obs, 103);
    assert_eq!(
        youth.telemetry().routine_fires,
        0,
        "socially seeded routine must NOT fire on System 1 autopilot before self-verification"
    );

    // Now let the youth personally execute and verify [verb 1 on raw -> verb 0 on ready (+energy)].
    let mut tick = 10u64;
    for _ in 0..8 {
        let step0_obs = UniversalObservation {
            tick,
            age_ratio: 0.03,
            homeostasis: [0.55, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.75,
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 10,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_raw,
                ..Default::default()
            }],
            options: vec![ActionOption {
                verb: 1,
                target_slot: Some(0),
                param: 0,
            }],
            ..Default::default()
        };
        let _ = youth.decide(&step0_obs, tick * 23 + 1);
        tick += 1;
        let step1_obs = UniversalObservation {
            tick,
            age_ratio: 0.03,
            homeostasis: [0.53, 0.85, 0.92, 0.88],
            feelings: FeelingSignals {
                comfort: 0.74,
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 11,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_ready,
                ..Default::default()
            }],
            options: vec![ActionOption {
                verb: 0,
                target_slot: Some(0),
                param: 0,
            }],
            ..Default::default()
        };
        youth.observe_outcome(&step1_obs);
        let _ = youth.decide(&step1_obs, tick * 23 + 2);
        tick += 1;
        youth.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.03,
            homeostasis: [0.85, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.85,
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 10,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: feat_raw,
                ..Default::default()
            }],
            ..Default::default()
        });
    }

    assert!(
        youth.telemetry().routine_fires > 0,
        "after personal verification, the socially scaffolded routine must promote to System 1 autopilot (fires={})",
        youth.telemetry().routine_fires
    );
}

#[test]
fn v2_incompetent_peer_is_discounted_in_social_observation() {
    let mut mind_bad = MacroHumanMind::new();
    let mut mind_good = MacroHumanMind::new();
    let idle_opt = vec![ActionOption {
        verb: 7,
        target_slot: None,
        param: 0,
    }];
    let mut target_feat = [0.1f32; ENTITY_FEAT_DIM];
    target_feat[4] = 0.85;

    // 1. In `mind_bad`, peer 707 declines repeatedly so observed_competence < -0.15.
    //    In `mind_good`, peer 707 thrives repeatedly so observed_competence > 0.15.
    for t in 0..8u64 {
        let obs_b = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.02,
            homeostasis: [0.65, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 2,
                identity: 707,
                is_agent: true,
                dist_norm: 0.15,
                apparent_state: 0.75,
                last_verb: 255,
                ..Default::default()
            }],
            options: idle_opt.clone(),
            ..Default::default()
        };
        let _ = mind_bad.decide(&obs_b, t * 11 + 1);
        mind_bad.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.02,
            homeostasis: [0.65, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 2,
                identity: 707,
                is_agent: true,
                dist_norm: 0.15,
                apparent_state: 0.45,
                last_verb: 255,
                ..Default::default()
            }],
            ..Default::default()
        });

        let obs_g = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.02,
            homeostasis: [0.65, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 2,
                identity: 707,
                is_agent: true,
                dist_norm: 0.15,
                apparent_state: 0.45,
                last_verb: 255,
                ..Default::default()
            }],
            options: idle_opt.clone(),
            ..Default::default()
        };
        let _ = mind_good.decide(&obs_g, t * 11 + 1);
        mind_good.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.02,
            homeostasis: [0.65, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.78,
                ..Default::default()
            },
            entities: vec![PerceivedEntity {
                handle: 2,
                identity: 707,
                is_agent: true,
                dist_norm: 0.15,
                apparent_state: 0.75,
                last_verb: 255,
                ..Default::default()
            }],
            ..Default::default()
        });
    }

    assert!(
        mind_bad.audit_face_competence(707).unwrap_or(0.0) < -0.15,
        "declining peer must have competence < -0.15 before test tick"
    );
    assert!(
        mind_good.audit_face_competence(707).unwrap_or(0.0) > 0.15,
        "thriving peer must have competence > 0.15 before test tick"
    );

    // 2. Now both minds observe peer 707 perform verb 3 near an object with a single small positive gain (+0.10).
    let obs_probe = UniversalObservation {
        tick: 16,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.85, 0.90, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 1,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: target_feat,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 2,
                identity: 707,
                is_agent: true,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                apparent_state: 0.50,
                last_verb: 255,
                ..Default::default()
            },
        ],
        options: idle_opt,
        ..Default::default()
    };
    let next_probe = UniversalObservation {
        tick: 17,
        age_ratio: 0.02,
        homeostasis: [0.65, 0.85, 0.90, 0.90],
        feelings: FeelingSignals {
            comfort: 0.78,
            ..Default::default()
        },
        entities: vec![
            PerceivedEntity {
                handle: 1,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                features: target_feat,
                ..Default::default()
            },
            PerceivedEntity {
                handle: 2,
                identity: 707,
                is_agent: true,
                dist_norm: 0.15,
                dir: [1.0, 0.0],
                apparent_state: 0.60,
                last_verb: 3,
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let _ = mind_bad.decide(&obs_probe, 501);
    mind_bad.observe_outcome(&next_probe);
    let _ = mind_good.decide(&obs_probe, 501);
    mind_good.observe_outcome(&next_probe);

    assert_eq!(
        mind_bad.telemetry().social_priors_seeded,
        0,
        "visibly incompetent/declining peer must be discounted from seeding social priors"
    );
    assert!(
        mind_good.telemetry().social_priors_seeded >= 1,
        "visibly competent peer must seed a social prior on positive action"
    );
}

#[test]
fn v2_object_transformation_causality_plans_three_step_harvest_chain() {
    let mut mind = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_habits: false,
        ..MacroMindConfig::default()
    });
    let mut no_spawn = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_habits: false,
        enable_spawn_causality: false,
        ..MacroMindConfig::default()
    });

    let mut feat_plant = [0.05f32; ENTITY_FEAT_DIM];
    feat_plant[10] = 1.0; // LivingPlant-like distinct axis
    let mut feat_fruit = [0.05f32; ENTITY_FEAT_DIM];
    feat_fruit[5] = 0.95; // Nutritious dropped entity
    let mut feat_rock = [0.05f32; ENTITY_FEAT_DIM];
    feat_rock[1] = 0.95; // Inert distractor

    let mut tick = 0u64;
    for m in [&mut mind, &mut no_spawn] {
        // 1. Learn directly that verb 4 on contact fruit gives +0.30 energy.
        for _ in 0..4 {
            let obs = UniversalObservation {
                tick,
                age_ratio: 0.05,
                homeostasis: [0.45, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.70,
                    curiosity: 0.35,
                    ..Default::default()
                },
                entities: vec![PerceivedEntity {
                    handle: 50,
                    dist_norm: 0.0,
                    features: feat_fruit,
                    ..Default::default()
                }],
                options: vec![ActionOption {
                    verb: 4,
                    target_slot: Some(0),
                    param: 0,
                }],
                ..Default::default()
            };
            let _ = m.decide(&obs, tick * 13 + 1);
            tick += 1;
            m.observe_outcome(&UniversalObservation {
                tick,
                age_ratio: 0.05,
                homeostasis: [0.75, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.85,
                    ..Default::default()
                },
                ..Default::default()
            });
            tick += 1;
        }

        // 2. Learn directly that verb 8 on contact plant has zero immediate delta,
        //    but spawns a new contact fruit handle (99) on the next tick.
        for r in 0..4usize {
            let obs = UniversalObservation {
                tick,
                age_ratio: 0.05,
                homeostasis: [0.45, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.70,
                    curiosity: 0.35,
                    ..Default::default()
                },
                entities: vec![PerceivedEntity {
                    handle: 10,
                    dist_norm: 0.0,
                    features: feat_plant,
                    ..Default::default()
                }],
                options: vec![ActionOption {
                    verb: 8,
                    target_slot: Some(0),
                    param: 0,
                }],
                ..Default::default()
            };
            let _ = m.decide(&obs, tick * 17 + 2);
            tick += 1;
            m.observe_outcome(&UniversalObservation {
                tick,
                age_ratio: 0.05,
                homeostasis: [0.45, 0.85, 0.92, 0.88],
                feelings: FeelingSignals {
                    comfort: 0.70,
                    ..Default::default()
                },
                entities: vec![
                    PerceivedEntity {
                        handle: 10,
                        dist_norm: 0.0,
                        features: feat_plant,
                        ..Default::default()
                    },
                    PerceivedEntity {
                        handle: 100 + r,
                        dist_norm: 0.0,
                        features: feat_fruit,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            });
            tick += 1;
        }

        // 3. Learn that verb 8 on contact rock yields nothing and spawns nothing,
        //    and verb 2 approaches both distant plant and distant rock equally (closer_delta = +0.5).
        for _ in 0..4 {
            let obs_r = UniversalObservation {
                tick,
                age_ratio: 0.05,
                homeostasis: [0.45, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.70,
                    curiosity: 0.35,
                    ..Default::default()
                },
                entities: vec![PerceivedEntity {
                    handle: 20,
                    dist_norm: 0.0,
                    features: feat_rock,
                    ..Default::default()
                }],
                options: vec![ActionOption {
                    verb: 8,
                    target_slot: Some(0),
                    param: 0,
                }],
                ..Default::default()
            };
            let _ = m.decide(&obs_r, tick * 19 + 3);
            tick += 1;
            m.observe_outcome(&UniversalObservation {
                tick,
                age_ratio: 0.05,
                homeostasis: [0.45, 0.85, 0.92, 0.88],
                feelings: FeelingSignals {
                    comfort: 0.70,
                    ..Default::default()
                },
                entities: vec![PerceivedEntity {
                    handle: 20,
                    dist_norm: 0.0,
                    features: feat_rock,
                    ..Default::default()
                }],
                ..Default::default()
            });
            tick += 1;

            for (handle, feat) in [(10usize, feat_plant), (20usize, feat_rock)] {
                let obs_app = UniversalObservation {
                    tick,
                    age_ratio: 0.05,
                    homeostasis: [0.45, 0.85, 0.92, 0.90],
                    feelings: FeelingSignals {
                        comfort: 0.70,
                        curiosity: 0.35,
                        ..Default::default()
                    },
                    entities: vec![PerceivedEntity {
                        handle,
                        dist_norm: 0.75,
                        features: feat,
                        ..Default::default()
                    }],
                    options: vec![ActionOption {
                        verb: 2,
                        target_slot: Some(0),
                        param: 0,
                    }],
                    ..Default::default()
                };
                let _ = m.decide(&obs_app, tick * 23 + 4);
                tick += 1;
                m.observe_outcome(&UniversalObservation {
                    tick,
                    age_ratio: 0.05,
                    homeostasis: [0.45, 0.85, 0.92, 0.89],
                    feelings: FeelingSignals {
                        comfort: 0.70,
                        ..Default::default()
                    },
                    entities: vec![PerceivedEntity {
                        handle,
                        dist_norm: 0.25,
                        features: feat,
                        ..Default::default()
                    }],
                    ..Default::default()
                });
                tick += 1;
            }
        }
    }

    assert!(
        mind.telemetry().spawn_links_active >= 1,
        "object-transformation causality must record >= 1 active spawn link, got {}",
        mind.telemetry().spawn_links_active
    );
    assert_eq!(
        no_spawn.telemetry().spawn_links_active,
        0,
        "enable_spawn_causality=false must keep spawn_links_active == 0"
    );

    // 4. Now offer distant rock (slot 0) vs distant plant (slot 1) to a hungry mind:
    //    3-step chain Approach(plant) -> ApplyForce(plant) -> Eat(fruit) must prefer plant consistently.
    let mut chose_plant = 0usize;
    for trial in 0..10u64 {
        let probe = UniversalObservation {
            tick: tick + trial,
            age_ratio: 0.10,
            homeostasis: [0.30, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.62,
                curiosity: 0.20,
                ..Default::default()
            },
            entities: vec![
                PerceivedEntity {
                    handle: 20,
                    dist_norm: 0.75,
                    features: feat_rock,
                    ..Default::default()
                },
                PerceivedEntity {
                    handle: 10,
                    dist_norm: 0.75,
                    features: feat_plant,
                    ..Default::default()
                },
            ],
            options: vec![
                ActionOption {
                    verb: 2,
                    target_slot: Some(0),
                    param: 0,
                },
                ActionOption {
                    verb: 2,
                    target_slot: Some(1),
                    param: 0,
                },
            ],
            ..Default::default()
        };
        if mind.decide(&probe, 7000 + trial) == 1 {
            chose_plant += 1;
        }
    }
    assert_eq!(
        chose_plant, 10,
        "3-step object-transformation rollout must prefer approaching distant plant over rock (10/10), got {}/10",
        chose_plant
    );
}

#[test]
fn v2_multihop_self_proto_rollout_chains_three_state_transitions() {
    let mut mind = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_habits: false,
        ..MacroMindConfig::default()
    });
    let s0 = [0.0f32; SELF_FEAT_DIM];
    let mut s1 = [0.0f32; SELF_FEAT_DIM];
    s1[0] = 1.0;
    let mut s2 = [0.0f32; SELF_FEAT_DIM];
    s2[0] = 1.0;
    s2[1] = 1.0;
    let mut s_dead = [0.0f32; SELF_FEAT_DIM];
    s_dead[2] = 1.0;

    let mut tick = 0u64;
    // Teach individual transitions in isolation (no eligibility trace connecting S0 -> S2!):
    //   S0 --verb 1--> S1 (neutral)
    //   S0 --verb 2--> S_dead (neutral)
    //   S1 --verb 3--> S2 (neutral)
    //   S2 --verb 4--> S0 (+0.32 energy)
    for _ in 0..4 {
        // S2 -> S0 (+0.32 energy)
        let _ = mind.decide(
            &UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.40, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.68,
                    ..Default::default()
                },
                self_features: s2,
                options: vec![ActionOption {
                    verb: 4,
                    target_slot: None,
                    param: 0,
                }],
                ..Default::default()
            },
            tick * 11 + 1,
        );
        tick += 1;
        mind.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.72, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.84,
                ..Default::default()
            },
            self_features: s0,
            ..Default::default()
        });
        tick += 1;

        // S1 -> S2 (neutral)
        let _ = mind.decide(
            &UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.40, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.68,
                    ..Default::default()
                },
                self_features: s1,
                options: vec![ActionOption {
                    verb: 3,
                    target_slot: None,
                    param: 0,
                }],
                ..Default::default()
            },
            tick * 11 + 2,
        );
        tick += 1;
        mind.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.40, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.68,
                ..Default::default()
            },
            self_features: s2,
            ..Default::default()
        });
        tick += 1;

        // S0 -> S1 (verb 1, neutral) & S0 -> S_dead (verb 2, neutral)
        for (verb, next_sf) in [(1u8, s1), (2u8, s_dead)] {
            let _ = mind.decide(
                &UniversalObservation {
                    tick,
                    age_ratio: 0.10,
                    homeostasis: [0.40, 0.85, 0.92, 0.90],
                    feelings: FeelingSignals {
                        comfort: 0.68,
                        ..Default::default()
                    },
                    self_features: s0,
                    options: vec![ActionOption {
                        verb,
                        target_slot: None,
                        param: 0,
                    }],
                    ..Default::default()
                },
                tick * 11 + 3,
            );
            tick += 1;
            mind.observe_outcome(&UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.40, 0.85, 0.92, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.68,
                    ..Default::default()
                },
                self_features: next_sf,
                ..Default::default()
            });
            tick += 1;
        }
    }

    // From S0, System 2 must chain S0 -> S1 -> S2 -> +energy (verb 1, option 1) over dead-end verb 2 (option 0).
    let mut picked_chain = 0usize;
    for trial in 0..10u64 {
        let obs = UniversalObservation {
            tick: tick + trial,
            age_ratio: 0.10,
            homeostasis: [0.30, 0.85, 0.92, 0.90],
            feelings: FeelingSignals {
                comfort: 0.60,
                curiosity: 0.20,
                ..Default::default()
            },
            self_features: s0,
            options: vec![
                ActionOption {
                    verb: 2,
                    target_slot: None,
                    param: 0,
                },
                ActionOption {
                    verb: 1,
                    target_slot: None,
                    param: 0,
                },
            ],
            ..Default::default()
        };
        if mind.decide(&obs, 8800 + trial) == 1 {
            picked_chain += 1;
        }
    }
    assert_eq!(
        picked_chain, 10,
        "3-hop self_proto relaxation must select S0->S1->S2->Reward over dead-end (10/10), got {}/10",
        picked_chain
    );
}

#[test]
fn v2_bucketed_concepts_match_exact_lookup_and_remap_spawn_links() {
    let mut mind = MacroHumanMind::new();
    let mut rng = 0x55aa_1234_9988_7766u64;

    // Stress bucket invariants across minting, contact-twin lookup, splitting, merging, and decay eviction.
    for t in 0..220u64 {
        let mut f = [0.0f32; ENTITY_FEAT_DIM];
        for k in 0..ENTITY_FEAT_DIM {
            f[k] = pseudo_f32(&mut rng);
        }
        let is_agent = (t % 5) == 0;
        let dist_norm = match t % 3 {
            0 => 0.0,
            1 => 0.25,
            _ => 0.75,
        };
        let ent = PerceivedEntity {
            handle: (t as usize) + 1,
            identity: if is_agent { t + 10 } else { 0 },
            is_agent,
            dist_norm,
            features: f,
            ..Default::default()
        };
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.10,
            homeostasis: [0.55, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.74,
                curiosity: 0.40,
                ..Default::default()
            },
            entities: vec![ent],
            options: vec![ActionOption {
                verb: 1,
                target_slot: Some(0),
                param: 0,
            }],
            ..Default::default()
        };
        let _ = mind.decide(&obs, t * 29 + 7);

        let mut f_spawn = [0.1f32; ENTITY_FEAT_DIM];
        f_spawn[5] = 0.92;
        let next = UniversalObservation {
            tick: t * 2 + 1,
            age_ratio: 0.10,
            homeostasis: [0.58, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.76,
                ..Default::default()
            },
            entities: vec![
                ent,
                PerceivedEntity {
                    handle: 1000 + (t as usize),
                    dist_norm: 0.0,
                    features: f_spawn,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        mind.observe_outcome(&next);

        // Verify bucketed lookup_entity always agrees with brute-force nearest scan in concepts.entities.
        let got = mind.concepts.lookup_entity(&ent, &mind.salience);
        let band = mind_core::v2::concepts::dist_band(ent.dist_norm);
        let mut expected_id = 0u16;
        let mut expected_d2 = f32::INFINITY;
        for c in &mind.concepts.entities {
            if c.is_agent == ent.is_agent && c.dist_band == band {
                let d2 = mind.salience.entity_dist_sq(&ent.features, &c.center);
                if d2 < expected_d2 {
                    expected_d2 = d2;
                    expected_id = c.id;
                }
            }
        }
        let expected = if expected_id != 0 && expected_d2 < 0.1156 {
            Some(expected_id)
        } else {
            None
        };
        assert_eq!(
            got, expected,
            "bucketed lookup_entity must exactly match brute-force scan at tick {}",
            t
        );
    }

    assert!(mind.telemetry().concepts_active <= MAX_CONCEPTS);
}

#[test]
fn v2_survival_deficit_self_loop_hygiene_stops_spam_but_preserves_delayed_payoff() {
    let mut mind = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_habits: false,
        ..MacroMindConfig::default()
    });
    let s0 = [0.0f32; SELF_FEAT_DIM];
    let mut s1 = [0.0f32; SELF_FEAT_DIM];
    s1[0] = 1.0;

    let mut tick = 0u64;
    // 1. Prove verb 3 (param 1) is a zero-effect self-loop 5 times (stays in s0, -0.015 stamina).
    for _ in 0..5 {
        let _ = mind.decide(
            &UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.55, 0.85, 0.90, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.72,
                    curiosity: 0.50,
                    ..Default::default()
                },
                self_features: s0,
                options: vec![ActionOption {
                    verb: 3,
                    target_slot: None,
                    param: 1,
                }],
                ..Default::default()
            },
            tick * 13 + 1,
        );
        tick += 1;
        mind.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.55, 0.85, 0.90, 0.885],
            feelings: FeelingSignals {
                comfort: 0.72,
                ..Default::default()
            },
            self_features: s0,
            ..Default::default()
        });
        tick += 1;
    }

    // 2. Under acute energy deficit (0.30), offer proven zero-effect self-loop verb 3 (slot 0)
    //    vs untried movement verb 0 (slot 1): mind must NOT spam the proven self-loop.
    let mut chose_move = 0usize;
    for trial in 0..10u64 {
        let obs = UniversalObservation {
            tick: tick + trial,
            age_ratio: 0.10,
            homeostasis: [0.30, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.58,
                curiosity: 0.45,
                ..Default::default()
            },
            self_features: s0,
            options: vec![
                ActionOption {
                    verb: 3,
                    target_slot: None,
                    param: 1,
                },
                ActionOption {
                    verb: 0,
                    target_slot: None,
                    param: 1,
                },
            ],
            ..Default::default()
        };
        if mind.decide(&obs, 9100 + trial) == 1 {
            chose_move += 1;
        }
    }
    assert_eq!(
        chose_move, 10,
        "under bodily deficit, mind must prefer untried movement over proven zero-effect self-loop (10/10), got {}/10",
        chose_move
    );

    // Flush the 10-step eligibility trace with neutral idle ticks so Part 1's dead self-loop
    // does not inherit delayed credit from Part 3.
    for _ in 0..10 {
        let idle = UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.55, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.72,
                ..Default::default()
            },
            self_features: s0,
            options: vec![ActionOption {
                verb: 6,
                target_slot: None,
                param: 0,
            }],
            ..Default::default()
        };
        let _ = mind.decide(&idle, tick * 7 + 1);
        tick += 1;
        mind.observe_outcome(&idle);
    }

    // 3. Now reward verb 3 (param 2) via a 1-step delayed payoff (+0.30 energy next tick):
    //    delayed credit must reset self-loop attenuation and make verb 3 (param 2) preferred over verb 3 (param 1).
    for _ in 0..8 {
        let _ = mind.decide(
            &UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.45, 0.85, 0.90, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.68,
                    ..Default::default()
                },
                self_features: s0,
                options: vec![ActionOption {
                    verb: 3,
                    target_slot: None,
                    param: 2,
                }],
                ..Default::default()
            },
            tick * 17 + 2,
        );
        tick += 1;
        let mid = UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.45, 0.85, 0.90, 0.885],
            feelings: FeelingSignals {
                comfort: 0.68,
                ..Default::default()
            },
            self_features: s0,
            options: vec![ActionOption {
                verb: 6,
                target_slot: None,
                param: 0,
            }],
            ..Default::default()
        };
        mind.observe_outcome(&mid);
        let _ = mind.decide(&mid, tick * 17 + 3);
        tick += 1;
        mind.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.10,
            homeostasis: [0.75, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.84,
                ..Default::default()
            },
            self_features: s1,
            ..Default::default()
        });
        tick += 1;
    }

    let mut chose_rewarded_sig = 0usize;
    for trial in 0..10u64 {
        let obs = UniversalObservation {
            tick: tick + trial,
            age_ratio: 0.10,
            homeostasis: [0.35, 0.85, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.62,
                curiosity: 0.20,
                ..Default::default()
            },
            self_features: s0,
            options: vec![
                ActionOption {
                    verb: 3,
                    target_slot: None,
                    param: 1,
                },
                ActionOption {
                    verb: 3,
                    target_slot: None,
                    param: 2,
                },
            ],
            ..Default::default()
        };
        if mind.decide(&obs, 9200 + trial) == 1 {
            chose_rewarded_sig += 1;
        }
    }
    assert!(
        chose_rewarded_sig >= 8,
        "delayed payoff must preserve/prefer rewarded signal over dead self-loop (>= 8/10), got {}/10",
        chose_rewarded_sig
    );
}

#[test]
fn v2_delayed_cue_conditioning_learns_two_step_cue_move_reward() {
    // Two-step instrumental cue conditioning:
    //   cue 0 active -> Move(param 1) (neutral) -> Extract (+0.32 energy next tick)
    //   cue 1 active -> Move(param 2) (neutral) -> Extract (+0.32 energy next tick)
    //   wrong move   -> Extract (0 energy / -0.05)
    let mut mind = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_habits: false,
        ..MacroMindConfig::default()
    });
    let move_opts = vec![
        ActionOption {
            verb: 0,
            target_slot: None,
            param: 1,
        },
        ActionOption {
            verb: 0,
            target_slot: None,
            param: 2,
        },
    ];
    let extract_opt = vec![ActionOption {
        verb: 1,
        target_slot: None,
        param: 0,
    }];
    let idle_opt = vec![ActionOption {
        verb: 6,
        target_slot: None,
        param: 0,
    }];

    let mut tick = 0u64;
    let mut eval_correct = 0usize;
    for trial in 0..80usize {
        let which = trial % 2;
        let mut cues = [0.0f32; CUE_DIM];
        cues[which] = 1.0;

        // Step 0: Hear directional cue at Shelter, choose Move(1) vs Move(2).
        let obs0 = UniversalObservation {
            tick,
            age_ratio: 0.08,
            homeostasis: [0.55, 0.80, 0.90, 0.90],
            feelings: FeelingSignals {
                comfort: 0.72,
                curiosity: 0.35,
                ..Default::default()
            },
            self_features: [0.0; SELF_FEAT_DIM],
            ambient_cues: cues,
            options: move_opts.clone(),
            ..Default::default()
        };
        let choice = mind.decide(&obs0, tick * 47 + 5);
        let ok = choice == which;
        if trial >= 60 && ok {
            eval_correct += 1;
        }
        tick += 1;

        // Step 1: Move itself is slightly costly (-0.02 stamina), then agent runs Extract.
        let mut sf_arrived = [0.0f32; SELF_FEAT_DIM];
        sf_arrived[0] = (choice as f32 + 1.0) / 3.0;
        let obs1 = UniversalObservation {
            tick,
            age_ratio: 0.08,
            homeostasis: [0.54, 0.80, 0.90, 0.86],
            feelings: FeelingSignals {
                comfort: 0.71,
                ..Default::default()
            },
            self_features: sf_arrived,
            options: extract_opt.clone(),
            ..Default::default()
        };
        mind.observe_outcome(&obs1);
        let _ = mind.decide(&obs1, tick * 47 + 6);
        tick += 1;

        // Step 2: Delayed payoff arrives 1 tick after the cue-guided Move.
        let (ne, ni) = if ok { (0.86, 0.90) } else { (0.50, 0.72) };
        mind.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.08,
            homeostasis: [ne, 0.80, ni, 0.86],
            feelings: FeelingSignals {
                comfort: if ok { 0.84 } else { 0.58 },
                ..Default::default()
            },
            self_features: sf_arrived,
            ..Default::default()
        });
        tick += 1;

        // Two silent cooldown ticks so cue_echo decays cleanly between alternating trials.
        for _ in 0..3 {
            let silent = UniversalObservation {
                tick,
                age_ratio: 0.08,
                homeostasis: [0.65, 0.80, 0.90, 0.90],
                feelings: FeelingSignals {
                    comfort: 0.75,
                    ..Default::default()
                },
                self_features: [0.0; SELF_FEAT_DIM],
                options: idle_opt.clone(),
                ..Default::default()
            };
            let _ = mind.decide(&silent, tick * 19 + 1);
            tick += 1;
            mind.observe_outcome(&silent);
        }
    }

    assert!(
        mind.telemetry().active_gated_cues >= 1,
        "2-step delayed cue conditioning must open >= 1 cue gate, got {}",
        mind.telemetry().active_gated_cues
    );
    assert!(
        eval_correct >= 15,
        "mind must follow 2-step delayed directional cues (>= 15/20), got {}/20",
        eval_correct
    );
}

#[test]
fn v2_scene_shift_distinguishes_locomotion_from_dead_self_loop_and_persists_heading() {
    let mut full = MacroHumanMind::new();
    let mut no_mom = MacroHumanMind::new_with_config(MacroMindConfig {
        enable_search_momentum: false,
        ..MacroMindConfig::default()
    });

    let dirs: [(f32, f32); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
    let landmarks: [(usize, f32, f32); 3] = [(101, 12.0, 4.0), (102, -9.0, 11.0), (103, 5.0, -14.0)];
    let make_entities = |px: f32, py: f32| -> Vec<PerceivedEntity> {
        landmarks
            .iter()
            .map(|&(h, lx, ly)| {
                let dx = lx - px;
                let dy = ly - py;
                let d = (dx * dx + dy * dy).sqrt().max(0.1);
                PerceivedEntity {
                    handle: h,
                    dist_norm: (d / 20.0).clamp(0.05, 1.5),
                    dir: [dx / d, dy / d],
                    features: [0.2; ENTITY_FEAT_DIM],
                    ..Default::default()
                }
            })
            .collect()
    };
    let move_opts: Vec<ActionOption> = (0..4)
        .map(|p| ActionOption {
            verb: 9,
            target_slot: None,
            param: p,
        })
        .collect();

    let mut tick = 1u64;
    // Equalize model uses across all 4 headings on both minds (moving in an open field).
    let (mut fx, mut fy) = (0.0f32, 0.0f32);
    for round in 0..4 {
        for p in 0..4usize {
            let obs = UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.40, 0.85, 0.90, 0.85],
                feelings: FeelingSignals {
                    comfort: 0.65,
                    curiosity: 0.15,
                    ..Default::default()
                },
                entities: make_entities(fx, fy),
                options: vec![move_opts[p]],
                ..Default::default()
            };
            let _ = full.decide(&obs, tick * 17 + round as u64);
            let _ = no_mom.decide(&obs, tick * 17 + round as u64);
            fx += dirs[p].0;
            fy += dirs[p].1;
            tick += 1;
            let next = UniversalObservation {
                tick,
                age_ratio: 0.10,
                homeostasis: [0.40, 0.85, 0.90, 0.85],
                feelings: FeelingSignals {
                    comfort: 0.65,
                    curiosity: 0.15,
                    ..Default::default()
                },
                entities: make_entities(fx, fy),
                ..Default::default()
            };
            full.observe_outcome(&next);
            no_mom.observe_outcome(&next);
        }
    }

    // Free choice across 28 ticks: `full` must sustain straight-line streaks via inertial persistence,
    // while `no_mom` wanders randomly.
    let (mut px_f, mut py_f) = (0.0f32, 0.0f32);
    let (mut px_n, mut py_n) = (0.0f32, 0.0f32);
    let mut prev_f: Option<usize> = None;
    let mut prev_n: Option<usize> = None;
    let mut repeats_f = 0usize;
    let mut repeats_n = 0usize;
    let mut streak_f = 0usize;
    let mut max_streak_f = 0usize;

    for step in 0..28u64 {
        let obs_f = UniversalObservation {
            tick,
            age_ratio: 0.12,
            homeostasis: [0.38, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.60,
                curiosity: 0.15,
                ..Default::default()
            },
            entities: make_entities(px_f, py_f),
            options: move_opts.clone(),
            ..Default::default()
        };
        let obs_n = UniversalObservation {
            entities: make_entities(px_n, py_n),
            ..obs_f.clone()
        };
        let cf = full.decide(&obs_f, 7777 + step * 97);
        let cn = no_mom.decide(&obs_n, 7777 + step * 97);

        if prev_f == Some(cf) {
            repeats_f += 1;
            streak_f += 1;
            max_streak_f = max_streak_f.max(streak_f);
        } else {
            streak_f = 1;
        }
        if prev_n == Some(cn) {
            repeats_n += 1;
        }
        prev_f = Some(cf);
        prev_n = Some(cn);

        px_f += dirs[cf].0;
        py_f += dirs[cf].1;
        px_n += dirs[cn].0;
        py_n += dirs[cn].1;
        tick += 1;

        let next_f = UniversalObservation {
            tick,
            age_ratio: 0.12,
            homeostasis: [0.38, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.60,
                curiosity: 0.15,
                ..Default::default()
            },
            entities: make_entities(px_f, py_f),
            ..Default::default()
        };
        let next_n = UniversalObservation {
            entities: make_entities(px_n, py_n),
            ..next_f.clone()
        };
        full.observe_outcome(&next_f);
        no_mom.observe_outcome(&next_n);
    }

    assert!(
        max_streak_f >= 4 && repeats_f >= 16,
        "full mind must sustain straight-line search persistence (max_streak={max_streak_f}, repeats={repeats_f}/27)"
    );
    assert!(
        repeats_f > repeats_n + 5,
        "search persistence must cleanly beat no_search_mom ablation (full={repeats_f}, no_mom={repeats_n})"
    );

    // Reward override: teach a positive food interaction (`verb 0` on a distinct entity),
    // then verify it immediately overrides active search momentum.
    let mut food_feat = [0.05f32; ENTITY_FEAT_DIM];
    food_feat[4] = 0.95;
    for k in 0..4u64 {
        let mut ents = make_entities(px_f, py_f);
        ents.push(PerceivedEntity {
            handle: 555,
            dist_norm: 0.05,
            dir: [0.0, 0.0],
            features: food_feat,
            ..Default::default()
        });
        let fslot = (ents.len() - 1) as u16;
        let obs = UniversalObservation {
            tick,
            age_ratio: 0.12,
            homeostasis: [0.38, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.60,
                ..Default::default()
            },
            entities: ents.clone(),
            options: vec![ActionOption {
                verb: 0,
                target_slot: Some(fslot),
                param: 0,
            }],
            ..Default::default()
        };
        let _ = full.decide(&obs, 9000 + k);
        tick += 1;
        full.observe_outcome(&UniversalObservation {
            tick,
            age_ratio: 0.12,
            homeostasis: [0.75, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.85,
                ..Default::default()
            },
            entities: ents,
            ..Default::default()
        });
    }

    // Re-arm search momentum with 1 scene-shifting step, then offer food alongside move options.
    let step_obs = UniversalObservation {
        tick,
        age_ratio: 0.12,
        homeostasis: [0.38, 0.85, 0.90, 0.85],
        feelings: FeelingSignals {
            comfort: 0.60,
            ..Default::default()
        },
        entities: make_entities(px_f, py_f),
        options: vec![move_opts[0]],
        ..Default::default()
    };
    let _ = full.decide(&step_obs, 9101);
    px_f += 1.0;
    tick += 1;
    full.observe_outcome(&UniversalObservation {
        entities: make_entities(px_f, py_f),
        tick,
        ..step_obs
    });

    let mut ents = make_entities(px_f, py_f);
    ents.push(PerceivedEntity {
        handle: 556,
        dist_norm: 0.05,
        dir: [0.0, 0.0],
        features: food_feat,
        ..Default::default()
    });
    let fslot = (ents.len() - 1) as u16;
    let mut mixed_opts = move_opts.clone();
    mixed_opts.push(ActionOption {
        verb: 0,
        target_slot: Some(fslot),
        param: 0,
    });
    let choice = full.decide(
        &UniversalObservation {
            tick,
            age_ratio: 0.12,
            homeostasis: [0.38, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.60,
                ..Default::default()
            },
            entities: ents,
            options: mixed_opts.clone(),
            ..Default::default()
        },
        9202,
    );
    assert_eq!(
        mixed_opts[choice].verb, 0,
        "positive food reward must immediately override inertial search momentum"
    );
}

#[test]
fn v2_dead_self_loop_without_scene_shift_still_attenuates_under_deficit() {
    let mut mind = MacroHumanMind::new();
    let static_scene = |t: u64| -> Vec<PerceivedEntity> {
        vec![
            PerceivedEntity {
                handle: 201,
                dist_norm: 0.40,
                dir: [1.0, 0.0],
                features: [0.2; ENTITY_FEAT_DIM],
                ..Default::default()
            },
            PerceivedEntity {
                handle: 202,
                dist_norm: 0.60,
                dir: [0.0, 1.0],
                features: [0.3; ENTITY_FEAT_DIM],
                ..Default::default()
            },
            PerceivedEntity {
                handle: 203,
                dist_norm: 0.50,
                dir: [-1.0, 0.0],
                features: [0.4; ENTITY_FEAT_DIM],
                ..Default::default()
            },
            // One wandering background entity must NOT fool optic-flow into thinking the agent moved.
            PerceivedEntity {
                handle: 204,
                dist_norm: 0.30 + ((t % 3) as f32) * 0.15,
                dir: [0.0, -1.0],
                features: [0.5; ENTITY_FEAT_DIM],
                ..Default::default()
            },
        ]
    };

    let dead_opt = ActionOption {
        verb: 6,
        target_slot: None,
        param: 0,
    };
    let fresh_opt = ActionOption {
        verb: 9,
        target_slot: None,
        param: 1,
    };

    for t in 0..8u64 {
        let obs = UniversalObservation {
            tick: t * 2,
            age_ratio: 0.10,
            homeostasis: [0.35, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.55,
                curiosity: 0.20,
                ..Default::default()
            },
            entities: static_scene(t * 2),
            options: vec![dead_opt],
            ..Default::default()
        };
        let _ = mind.decide(&obs, 4000 + t);
        mind.observe_outcome(&UniversalObservation {
            tick: t * 2 + 1,
            entities: static_scene(t * 2 + 1),
            ..obs
        });
    }

    let mut chose_fresh = 0usize;
    for k in 0..10u64 {
        let obs = UniversalObservation {
            tick: 30 + k,
            age_ratio: 0.10,
            homeostasis: [0.35, 0.85, 0.90, 0.85],
            feelings: FeelingSignals {
                comfort: 0.55,
                curiosity: 0.20,
                ..Default::default()
            },
            entities: static_scene(30 + k),
            options: vec![dead_opt, fresh_opt],
            ..Default::default()
        };
        if mind.decide(&obs, 5000 + k * 31) == 1 {
            chose_fresh += 1;
        }
    }
    assert_eq!(
        chose_fresh, 10,
        "dead zero-effect self-loop with stationary background must attenuate under deficit (chose_fresh={chose_fresh}/10)"
    );
}




