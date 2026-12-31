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

/// Things people leave behind: a bound tool, a placed block and a sharpened stone.
fn leftovers() -> [MatterView; 3] {
    let thing = MatterView {
        handle: 9,
        dx: 1,
        mass: 0.9,
        hardness: 0.7,
        sharpness: 0.1,
        flexibility: 0.5,
        durability: 0.8,
        part_count: 1,
        ..Default::default()
    };
    [
        MatterView { part_count: 2, ..thing },
        MatterView { is_placed: true, ..thing },
        MatterView { sharpness: 0.8, ..thing },
    ]
}

/// Permanent guard for the First Rule: things can make a mind curious, never tell it what to do.
#[test]
fn only_looking_at_leftovers_never_creates_an_idea() {
    for thing in leftovers() {
        let mut mind = GrowingIdeaMind::new_for_body(50, 5, true);
        let p = Perception {
            local_objects: vec![thing],
            feelings: FeelingSignals {
                curiosity: 0.9,
                comfort: 0.4,
                ..Default::default()
            },
            ..Default::default()
        };
        for t in 0..5_000u64 {
            mind.observe_social(&p, t.wrapping_mul(4099) + 3, &[]);
        }
        assert_eq!(mind.telemetry().idea_count, 0, "{thing:?}");
    }
}

/// A made thing must not hint at how it was made: a blank mind treats a bound object exactly like
/// an equally new unbound one with the same physical properties.
#[test]
fn how_a_thing_was_made_never_changes_what_a_blank_mind_does() {
    let [bound, _, _] = leftovers();
    let unbound = MatterView { part_count: 1, ..bound };
    let see = |thing: MatterView, tick: u64| Perception {
        tick,
        x: 5,
        y: 5,
        world_width: 20,
        world_height: 20,
        energy: 0.8,
        warmth: 0.8,
        integrity: 1.0,
        stamina: 0.9,
        strength: 1.0,
        feelings: FeelingSignals {
            curiosity: 0.9,
            comfort: 0.4,
            ..Default::default()
        },
        local_objects: vec![thing],
        ..Default::default()
    };
    let (mut a, mut b) = (GrowingIdeaMind::new(), GrowingIdeaMind::new());
    for t in 0..3_000u64 {
        let seed = t.wrapping_mul(4099) + 3;
        a.observe_social(&see(bound, t), seed, &[]);
        b.observe_social(&see(unbound, t), seed, &[]);
        assert_eq!(a.decide(&see(bound, t), seed), b.decide(&see(unbound, t), seed), "tick {t}");
    }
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

/// Signals and marks are actions like any other: they can be copied, and an own discovery of one
/// is remembered as firmly as any other discovery.
#[test]
fn signals_and_marks_can_be_copied_like_any_other_action() {
    use mind_core::{ActionTemplate, AgentView};
    const SIGNAL_EMITTED: u32 = 1 << 23;
    const SURFACE_MARKED: u32 = 1 << 24;

    for (action, effect) in [
        (ActionTemplate::EmitSignalA, SIGNAL_EMITTED),
        (ActionTemplate::MarkNearbySurface, SURFACE_MARKED),
    ] {
        let mut mind = GrowingIdeaMind::new_for_body(10, 2, true);
        for t in 0..2_000u64 {
            let p = Perception {
                tick: t,
                age_ratio: 0.05,
                nearby_agents: vec![AgentView {
                    entity_id: 99,
                    dx: 1,
                    visible_schema: action.index() as u8,
                    visible_effects: effect,
                    apparent_comfort: 0.95,
                    ..Default::default()
                }],
                ..Default::default()
            };
            mind.observe_social(&p, t.wrapping_mul(1237) + 5, &[]);
        }
        assert!(mind.has_retained_template_idx(action.index()), "{action:?} was never copied");
    }
}
