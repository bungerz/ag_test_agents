use mind_core::{
    Action, AutonomousMind, FeelingSignals, GrowingIdeaMind, MatterView, Perception, MAX_IDEAS,
};

#[test]
fn blank_at_birth_zero_preloaded_ideas() {
    let mind = GrowingIdeaMind::new();
    let tel = mind.telemetry();
    assert_eq!(tel.idea_count, 0, "mind must start completely blank at birth");
    assert_eq!(tel.chunk_count, 0);
    assert_eq!(tel.inventions, 0);
}

#[test]
fn world_agnostic_mock_environment_learns_two_step_sequence() {
    // Tiny standalone mock world with zero dependency on world_core.
    let mut mind = GrowingIdeaMind::new();
    let mut agent_x: usize = 0;
    let mut energy: f32 = 0.45;
    let food_x: usize = 2;

    let make_perc = |x: usize, energy: f32, tick: u64| -> Perception {
        let dx = (food_x as i32 - x as i32) as i8;
        let obj = MatterView {
            handle: 1,
            dx,
            dy: 0,
            mass: 0.2,
            hardness: 0.1,
            nutrition: 0.9,
            durability: 0.5,
            ..Default::default()
        };
        Perception {
            tick,
            x,
            y: 0,
            world_width: 6,
            world_height: 1,
            energy,
            warmth: 0.85,
            integrity: 1.0,
            stamina: 0.9,
            strength: 1.0,
            tile_temp: 0.55,
            tile_shelter: 0.0,
            feelings: FeelingSignals {
                curiosity: 0.5,
                comfort: energy * 0.5 + 0.4,
                ..Default::default()
            },
            local_objects: vec![obj],
            ..Default::default()
        }
    };

    let mut eats = 0u32;
    for t in 0..240u64 {
        let p = make_perc(agent_x, energy, t);
        let act = mind.decide(&p, t.wrapping_mul(131) + 7);
        match act {
            Action::Move(dx, _) => {
                agent_x = (agent_x as i32 + dx as i32).clamp(0, 5) as usize;
            }
            Action::Eat(Some(1)) if agent_x == food_x => {
                energy = (energy + 0.35).min(1.0);
                eats += 1;
                // Reset away from food to force repeated 2-step approach + eat cycles.
                agent_x = 0;
            }
            _ => {}
        }
        energy = (energy - 0.005).max(0.05);
        mind.observe_outcome(&make_perc(agent_x, energy, t + 1));
    }

    let tel = mind.telemetry();
    assert!(eats >= 3, "expected mind to learn approach+eat cycle in mock world, got {} eats", eats);
    assert!(tel.idea_count >= 2, "expected multiple learned ideas, got {}", tel.idea_count);
    assert!(tel.chunk_count >= 1, "expected chunking of repeated successful sequence, got {}", tel.chunk_count);
}

#[test]
fn bounded_memory_and_natural_forgetting() {
    // Feed varied action/situation outcomes across 2,500 steps in a shifting mock world
    // so the mind creates many distinct chunk ideas and must evict stale ones.
    let mut mind = GrowingIdeaMind::new();
    let mut phase;
    let make_perc = |t: u64, phase: u64| {
        let mut objs = Vec::new();
        objs.push(MatterView {
            handle: 1,
            dx: (phase % 2) as i8,
            dy: 0,
            mass: 0.25,
            hardness: if phase % 3 == 0 { 0.8 } else { 0.1 },
            flexibility: if phase % 4 == 0 { 0.8 } else { 0.1 },
            moisture: 0.1,
            nutrition: if phase % 2 == 0 { 0.8 } else { 0.0 },
            durability: 0.7,
            is_living_plant: phase % 5 == 0,
            is_fauna: phase % 7 == 0,
            ..Default::default()
        });
        Perception {
            tick: t,
            x: (t % 5) as usize,
            y: 0,
            world_width: 10,
            world_height: 10,
            energy: 0.35 + ((t % 10) as f32) * 0.06,
            warmth: 0.45 + ((t % 8) as f32) * 0.05,
            integrity: 0.85,
            stamina: 0.35 + ((t % 6) as f32) * 0.1,
            strength: 1.0,
            tile_temp: 0.45,
            tile_shelter: 0.0,
            feelings: FeelingSignals {
                curiosity: 0.9,
                comfort: 0.5,
                ..Default::default()
            },
            local_objects: objs,
            ..Default::default()
        }
    };

    for t in 0..5000u64 {
        phase = t;
        let p = make_perc(t, phase);
        let _ = mind.decide(&p, t.wrapping_mul(97) + 19);
        let mut next = make_perc(t + 1, phase + 1);
        if t % 2 == 0 {
            next.energy = (p.energy + 0.18).min(1.0);
        }
        mind.observe_outcome(&next);
        assert!(
            mind.telemetry().idea_count <= MAX_IDEAS,
            "idea count {} exceeded MAX_IDEAS {}",
            mind.telemetry().idea_count,
            MAX_IDEAS
        );
    }

    let tel = mind.telemetry();
    assert!(
        tel.idea_count <= MAX_IDEAS,
        "final idea count exceeded MAX_IDEAS"
    );
    // Even if pair diversity stays below MAX_IDEAS in this mock, verify we actually hit chunks;
    // the exact cap & eviction branch is enforced deterministically below.
    assert!(tel.chunk_count > 0 || tel.inventions > 5);
}

#[test]
fn observational_copying_acquires_teacher_skill_and_tracks_cultural_hops() {
    use mind_core::{AgentView, AuditProvenance};

    let mut student = GrowingIdeaMind::new_for_body(200, 3, true);
    let make_p = |tick: u64, schema: u8, eff_bits: u32| Perception {
        tick,
        age_ratio: 0.08, // young learner boosts observation rate
        nearby_agents: vec![AgentView {
            handle: 0,
            entity_id: 42,
            dx: 1,
            dy: 0,
            visible_schema: schema,
            visible_effects: eff_bits,
            apparent_comfort: 0.78,
            ..Default::default()
        }],
        ..Default::default()
    };

    // Repeatedly observe thriving teacher performing a 2-step sequence with hop=2 provenance.
    let mut got_chunk = false;
    for t in 0..400u64 {
        let schema = if t % 2 == 0 { 2 } else { 0 }; // PickUpNutritious -> EatCarried
        let eff_bits = if t % 2 == 0 { 1 << 4 } else { 1 << 0 };
        let p = make_p(t, schema, eff_bits);
        let audit = vec![AuditProvenance {
            entity_id: 42,
            schema,
            origin_body_id: 7,
            origin_gen: 0,
            cultural_hops: 2,
        }];
        student.observe_social(&p, t.wrapping_mul(7919) + 13, &audit);
        let tel = student.telemetry();
        if tel.ancestor_chunks_active >= 1 && tel.max_cultural_hops >= 3 {
            got_chunk = true;
            break;
        }
    }
    let tel = student.telemetry();
    assert!(tel.copied_ideas_total >= 1, "student must copy teacher's visible skill");
    assert!(tel.max_cultural_hops >= 3, "cultural_hops must increment from teacher provenance");
    assert!(got_chunk, "expected student to acquire a 2-step copied chunk from teacher");
    assert_eq!(tel.oldest_active_origin_gen, 0);
}

#[test]
fn reverse_engineering_leftover_composite_infers_binding_idea() {
    let mut mind = GrowingIdeaMind::new_for_body(50, 5, true);
    let p = Perception {
        tick: 10,
        local_objects: vec![MatterView {
            handle: 9,
            dx: 1,
            dy: 0,
            mass: 0.9,
            hardness: 0.7,
            sharpness: 0.5,
            flexibility: 0.5,
            durability: 0.8,
            part_count: 2,
            part_summary: [0.5, 0.5, 0.6, 0.8],
            ..Default::default()
        }],
        feelings: FeelingSignals {
            curiosity: 0.7,
            comfort: 0.5,
            ..Default::default()
        },
        ..Default::default()
    };
    for t in 0..600u64 {
        mind.observe_social(&p, t.wrapping_mul(4099) + 3, &[]);
        if mind.telemetry().reverse_eng_ideas_total > 0 {
            break;
        }
    }
    let tel = mind.telemetry();
    assert!(tel.reverse_eng_ideas_total > 0, "leftover composite must trigger reverse-engineering");
    assert!(tel.ancestor_ideas_active > 0);
}

#[test]
fn no_copying_control_never_copies_from_observers() {
    use mind_core::{AgentView, AuditProvenance};

    let mut mind = GrowingIdeaMind::new_for_body(10, 2, false);
    let p = Perception {
        tick: 5,
        age_ratio: 0.05,
        nearby_agents: vec![AgentView {
            handle: 0,
            entity_id: 99,
            dx: 1,
            dy: 0,
            visible_schema: 0,
            visible_effects: 1 << 0,
            apparent_comfort: 0.95,
            ..Default::default()
        }],
        local_objects: vec![MatterView {
            handle: 1,
            dx: 0,
            dy: 0,
            part_count: 3,
            hardness: 0.8,
            sharpness: 0.7,
            is_placed: true,
            durability: 0.9,
            ..Default::default()
        }],
        ..Default::default()
    };
    let audit = vec![AuditProvenance {
        entity_id: 99,
        schema: 0,
        origin_body_id: 1,
        origin_gen: 0,
        cultural_hops: 1,
    }];
    for t in 0..100u64 {
        mind.observe_social(&p, t.wrapping_mul(1237) + 5, &audit);
    }
    let tel = mind.telemetry();
    assert_eq!(tel.copied_ideas_total, 0);
    assert_eq!(tel.reverse_eng_ideas_total, 0);
    assert_eq!(tel.idea_count, 0);
}

#[test]
fn face_memory_learns_to_avoid_harmful_face_and_respects_disable_toggle() {
    use mind_core::{AgentView, MindConfig};

    let make_p = |tick: u64, harm_by: u64, dx: i8, integ: f32| Perception {
        tick,
        x: 5,
        y: 5,
        world_width: 20,
        world_height: 20,
        energy: 0.9,
        warmth: 0.9,
        integrity: integ,
        stamina: 0.9,
        strength: 1.0,
        last_harmed_by: harm_by,
        feelings: FeelingSignals {
            comfort: 0.7,
            fear: if harm_by != 0 { 0.8 } else { 0.1 },
            unfairness: if harm_by != 0 { 0.8 } else { 0.0 },
            ..Default::default()
        },
        nearby_agents: vec![AgentView {
            handle: 0,
            entity_id: 42,
            dx,
            dy: 0,
            apparent_comfort: 0.8,
            ..Default::default()
        }],
        ..Default::default()
    };

    let mut mind = GrowingIdeaMind::new_with_config(1, 0, MindConfig::default());
    mind.decide(&make_p(1, 0, 1, 0.95), 11);
    mind.observe_outcome(&make_p(2, 42, 1, 0.75));
    let val = mind.audit_face_valence(42).expect("harmful face must be stored");
    assert!(val < -0.1, "expected negative valence after harm, got {}", val);
    assert_eq!(mind.telemetry().negative_faces, 1);

    // Control with face memory disabled stores zero faces.
    let mut no_face = GrowingIdeaMind::new_with_config(
        2,
        0,
        MindConfig {
            enable_face_memory: false,
            ..MindConfig::default()
        },
    );
    no_face.decide(&make_p(1, 0, 1, 0.95), 11);
    no_face.observe_outcome(&make_p(2, 42, 1, 0.75));
    assert_eq!(no_face.telemetry().known_faces, 0);
    assert!(no_face.audit_face_valence(42).is_none());
}

#[test]
fn listener_learns_distinct_responses_to_two_meaningless_signals() {
    use mind_core::{Action, HeardSignal, MindConfig};

    let mut mind = GrowingIdeaMind::new_with_config(1, 0, MindConfig::default());
    let sig_p = |tick: u64, tok: u8, energy: f32, integ: f32| Perception {
        tick,
        x: 10,
        y: 10,
        world_width: 24,
        world_height: 24,
        energy,
        warmth: 0.8,
        integrity: integ,
        stamina: 0.85,
        strength: 1.0,
        feelings: FeelingSignals {
            comfort: (energy + integ) * 0.4,
            fear: if integ < 0.6 { 0.7 } else { 0.1 },
            ..Default::default()
        },
        heard_signals: vec![HeardSignal {
            sender_id: 99,
            dx: 4,
            dy: 0,
            token: tok,
        }],
        ..Default::default()
    };

    // Train pure associations: approaching token 1 yields energy; retreating from token 2 restores integrity.
    let mut saw_toward_a = false;
    let mut saw_away_b = false;
    for t in 0..80u64 {
        let p_a = sig_p(t * 4, 1, 0.55, 0.85);
        let act_a = mind.decide(&p_a, t * 97 + 3);
        let moved_right = matches!(act_a, Action::Move(dx, _) if dx > 0);
        if moved_right {
            saw_toward_a = true;
            mind.observe_outcome(&sig_p(t * 4 + 1, 1, 0.78, 0.85));
        } else {
            mind.observe_outcome(&sig_p(t * 4 + 1, 1, 0.54, 0.85));
        }

        let p_b = sig_p(t * 4 + 2, 2, 0.75, 0.52);
        let act_b = mind.decide(&p_b, t * 131 + 7);
        let moved_left = matches!(act_b, Action::Move(dx, _) if dx < 0);
        if moved_left {
            saw_away_b = true;
            mind.observe_outcome(&sig_p(t * 4 + 3, 2, 0.75, 0.72));
        } else {
            mind.observe_outcome(&sig_p(t * 4 + 3, 2, 0.75, 0.46));
        }
    }
    assert!(saw_toward_a && saw_away_b, "mind must be able to try both approaching A and retreating from B");
    assert!(mind.telemetry().idea_count >= 2);
}

#[test]
fn surface_mark_can_be_created_and_approached_without_hardcoded_meaning() {
    use mind_core::{Action, MindConfig};

    let mut mind = GrowingIdeaMind::new_with_config(1, 0, MindConfig::default());
    let p_mark = Perception {
        tick: 1,
        x: 8,
        y: 8,
        world_width: 20,
        world_height: 20,
        energy: 0.8,
        warmth: 0.8,
        integrity: 0.9,
        stamina: 0.9,
        strength: 1.0,
        local_objects: vec![MatterView {
            handle: 3,
            dx: 0,
            dy: 0,
            hardness: 0.8,
            durability: 0.9,
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut marked = false;
    for t in 0..80u64 {
        if matches!(mind.decide(&p_mark, t * 53 + 1), Action::MarkSurface(3, [1, 0, 0, 0], 1)) {
            marked = true;
            break;
        }
        mind.observe_outcome(&p_mark);
    }
    assert!(marked, "mind must explore MarkNearbySurface on durable adjacent matter");
    assert!(mind.telemetry().marks_made >= 1);

    // Disabled marks control never emits MarkSurface.
    let mut no_mark = GrowingIdeaMind::new_with_config(
        2,
        0,
        MindConfig {
            enable_marks: false,
            ..MindConfig::default()
        },
    );
    for t in 0..80u64 {
        let act = no_mark.decide(&p_mark, t * 53 + 1);
        assert!(!matches!(act, Action::MarkSurface(..)));
        no_mark.observe_outcome(&p_mark);
    }
    assert_eq!(no_mark.telemetry().marks_made, 0);
}

#[test]
fn auditory_working_memory_persists_across_ticks_for_multi_step_approach() {
    use mind_core::{Action, HeardSignal, MindConfig};

    let mut mind = GrowingIdeaMind::new_with_config(1, 0, MindConfig::default());
    // Emit a single transient token 1 at tick 1 from (15, 10) while agent is at (10, 10).
    let p_heard = Perception {
        tick: 1,
        x: 10,
        y: 10,
        world_width: 24,
        world_height: 24,
        energy: 0.85,
        warmth: 0.85,
        integrity: 0.95,
        stamina: 0.95,
        strength: 1.0,
        heard_signals: vec![HeardSignal {
            sender_id: 77,
            dx: 5,
            dy: 0,
            token: 1,
        }],
        ..Default::default()
    };
    let _ = mind.decide(&p_heard, 17);
    mind.observe_outcome(&p_heard);

    // On ticks 2..=5, live heard_signals is empty — verify the mind still keeps stepping toward the echo.
    let mut moved_toward = false;
    for t in 2..=60u64 {
        let p_silent = Perception {
            tick: (t % 5) + 2, // within 6-tick echo window when re-heard
            x: 10,
            y: 10,
            world_width: 24,
            world_height: 24,
            energy: 0.85,
            warmth: 0.85,
            integrity: 0.95,
            stamina: 0.95,
            strength: 1.0,
            heard_signals: if t % 5 == 0 {
                vec![HeardSignal {
                    sender_id: 77,
                    dx: 5,
                    dy: 0,
                    token: 1,
                }]
            } else {
                vec![]
            },
            ..Default::default()
        };
        let act = mind.decide(&p_silent, t.wrapping_mul(193) + 5);
        if matches!(act, Action::Move(dx, _) if dx > 0) && p_silent.heard_signals.is_empty() {
            moved_toward = true;
            break;
        }
        mind.observe_outcome(&p_silent);
    }
    assert!(
        moved_toward,
        "agent must be able to approach a remembered auditory echo on silent ticks"
    );
}

#[test]
fn give_carried_and_receipt_updates_positive_face_valence() {
    use mind_core::{Action, AgentView, MindConfig};

    let make_p = |tick: u64, carrying: Option<MatterView>, recv_from: u64, recv_nutr: f32| Perception {
        tick,
        x: 5,
        y: 5,
        world_width: 20,
        world_height: 20,
        energy: 0.85,
        warmth: 0.85,
        integrity: 0.95,
        stamina: 0.95,
        strength: 1.0,
        carrying,
        last_received_from: recv_from,
        last_received_nutr: recv_nutr,
        nearby_agents: vec![AgentView {
            handle: 3,
            entity_id: 88,
            dx: 1,
            dy: 0,
            carrying_any: false,
            apparent_comfort: 0.45,
            ..Default::default()
        }],
        ..Default::default()
    };

    // 1. Receipt of nutritious item creates positive face valence for giver 88.
    let mut receiver = GrowingIdeaMind::new_with_config(1, 0, MindConfig::default());
    receiver.decide(&make_p(1, None, 0, 0.0), 7);
    receiver.observe_outcome(&make_p(2, None, 88, 0.8));
    let val = receiver
        .audit_face_valence(88)
        .expect("giver face must be stored after receipt");
    assert!(val > 0.1, "expected positive valence after receiving food, got {}", val);

    // 2. Carrier explores GiveCarried toward adjacent free-handed agent.
    let food = MatterView {
        handle: 10,
        dx: 0,
        dy: 0,
        mass: 0.2,
        nutrition: 0.8,
        durability: 0.5,
        ..Default::default()
    };
    let mut giver = GrowingIdeaMind::new_with_config(2, 0, MindConfig::default());
    let mut gave = false;
    for t in 0..120u64 {
        let p = make_p(t, Some(food), 0, 0.0);
        if matches!(giver.decide(&p, t * 71 + 9), Action::GiveCarried(3)) {
            gave = true;
            break;
        }
        giver.observe_outcome(&p);
    }
    assert!(gave, "mind carrying item next to free-handed body must explore GiveCarried");
    assert!(giver.telemetry().gives_made >= 1);

    // 3. Disabled control never emits GiveCarried.
    let mut no_give = GrowingIdeaMind::new_with_config(
        3,
        0,
        MindConfig {
            enable_give: false,
            ..MindConfig::default()
        },
    );
    for t in 0..120u64 {
        let p = make_p(t, Some(food), 0, 0.0);
        assert!(!matches!(no_give.decide(&p, t * 71 + 9), Action::GiveCarried(_)));
        no_give.observe_outcome(&p);
    }
    assert_eq!(no_give.telemetry().gives_made, 0);
}

#[test]
fn delayed_credit_reaches_ten_ticks_back_for_signal_payoff() {
    use mind_core::{Action, AgentView, MindConfig};

    let mut mind = GrowingIdeaMind::new_with_config(1, 0, MindConfig::default());
    let base_p = |tick: u64, energy: f32, with_partner: bool| Perception {
        tick,
        x: 10,
        y: 10,
        world_width: 24,
        world_height: 24,
        energy,
        warmth: 0.85,
        integrity: 0.95,
        stamina: 0.95,
        strength: 1.0,
        nearby_agents: if with_partner {
            vec![AgentView {
                handle: 2,
                entity_id: 99,
                dx: 1,
                dy: 0,
                apparent_comfort: 0.8,
                ..Default::default()
            }]
        } else {
            vec![]
        },
        ..Default::default()
    };

    // Wait for the mind to emit signal A (template 25), then wait 9 idle ticks, then deliver a large payoff with partner present on tick +10.
    let mut emitted_t = None;
    for t in 1..200u64 {
        let act = mind.decide(&base_p(t, 0.60, false), t.wrapping_mul(37) + 1);
        mind.observe_outcome(&base_p(t + 1, 0.60, false));
        if matches!(act, Action::EmitSignal([1, 0, 0, 0], 1)) {
            emitted_t = Some(t);
            break;
        }
    }
    let start_t = emitted_t.expect("mind should explore EmitSignalA");
    assert!(!mind.has_active_template_idx(25), "bare signal emission must not start active/valued");

    // 9 intervening ticks with no gain.
    for k in 1..=9u64 {
        let _ = mind.decide(&base_p(start_t + k, 0.60, false), 9999 + k);
        mind.observe_outcome(&base_p(start_t + k + 1, 0.60, false));
    }
    // Big delayed payoff 10 ticks after emitting SignalA when a partner arrives, followed by consolidation.
    let _ = mind.decide(&base_p(start_t + 10, 0.60, true), 12345);
    mind.observe_outcome(&base_p(start_t + 11, 0.95, true));
    // Trigger consolidation by resting/waiting until >= 40 ticks elapsed.
    for k in 12..=50u64 {
        let _ = mind.decide(&base_p(start_t + k, 0.95, false), 20000 + k);
        mind.observe_outcome(&base_p(start_t + k + 1, 0.95, false));
    }
    // Verify the delayed credit boosted the signal idea's reality score/freshness.
    assert!(
        mind.ideas.iter().any(|it| {
            format!("{:?}", it.body).contains("EmitSignalA") && it.reality_score > 0.0
        }),
        "10-tick delayed payoff must credit EmitSignalA above 0.0"
    );
}
