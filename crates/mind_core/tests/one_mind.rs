//! Each ability of the one mind in the smallest possible setting.

use mind_core::one::{Lacks, Nature, OneMind};
use mind_core::v2::{ActionOption, PerceivedEntity, UniversalMind, UniversalObservation};

const REST: u8 = 3;
const BITE: u8 = 9;
const OPEN: u8 = 6;

fn thing(handle: usize, look: f32) -> PerceivedEntity {
    let mut e = PerceivedEntity { handle, last_verb: 255, ..Default::default() };
    (e.features[2], e.features[7]) = (look, 1.0 - look);
    e
}

fn person(handle: usize) -> PerceivedEntity {
    PerceivedEntity { handle, identity: 100 + handle as u64, is_agent: true, last_verb: 255, apparent_state: 0.5, ..Default::default() }
}

/// Can rest, or do `verb` to any of these.
fn room(entities: Vec<PerceivedEntity>, verb: u8, felt: f32) -> UniversalObservation {
    let mut options = vec![ActionOption { verb: REST, target_slot: None, param: 0 }];
    options.extend((0..entities.len()).map(|s| ActionOption { verb, target_slot: Some(s as u16), param: 0 }));
    let mut obs = UniversalObservation { entities, options, homeostasis: [0.5; 4], ..Default::default() };
    obs.feelings.homeostatic_delta = felt;
    obs.feelings.comfort = 0.5;
    obs
}

/// How often the first of two things was chosen in the last 100 of `moments`, if they feel like this.
fn two_things(mind: &mut OneMind, moments: u64, good: f32, bad: f32) -> usize {
    let (mut felt, mut chose) = (0.0, 0);
    for t in 0..moments {
        let obs = room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, felt);
        let c = mind.decide(&obs, t * 7 + 1);
        felt = [0.0, good, bad][c];
        chose += usize::from(t + 100 >= moments && c == 1);
    }
    chose
}

fn mind(lacks: Lacks) -> OneMind {
    OneMind::new(Nature::USUAL, lacks)
}

#[test]
fn is_born_empty_and_prefers_nothing() {
    let mut first = [0; 3];
    for seed in 0..600 {
        let mut m = mind(Lacks::default());
        assert_eq!(m.memories(), 0);
        first[m.decide(&room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0), seed * 31 + 5)] += 1;
        let w = m.weighed();
        assert!(w.iter().all(|one| *one == w[0]), "{w:?}");
    }
    // The two things are equally likely, and so are the two deeds.
    assert!((first[1] as i32 - first[2] as i32).abs() < 90 && (first[0] - 300i32).abs() < 120, "{first:?}");
}

#[test]
fn learns_which_thing_feels_good_and_learns_anew_when_that_changes() {
    let mut m = mind(Lacks::default());
    assert!(two_things(&mut m, 200, 0.1, -0.1) > 90);
    assert!(two_things(&mut m, 400, -0.1, 0.1) < 10);
}

#[test]
fn finds_out_that_something_pays_only_later() {
    // Opening costs a little, and only then is there something good.
    let mut m = mind(Lacks::default());
    let (mut felt, mut open, mut opened) = (0.0, false, 0);
    for t in 0..600u64 {
        let verb = if open { BITE } else { OPEN };
        let c = m.decide(&room(vec![thing(1, if open { 0.9 } else { 0.1 })], verb, felt), t * 13 + 2);
        felt = match (c, open) { (1, true) => 0.15, (1, false) => -0.02, _ => 0.0 };
        opened += usize::from(t > 400 && c == 1 && !open);
        open = open != (c == 1);
    }
    assert!(opened > 80, "{opened}");
}

/// Somebody else bites the first thing again and again and looks better for it, or the second and worse.
fn sees(m: &mut OneMind) {
    for t in 0..80u64 {
        let mut other = person(5);
        let bit = (t / 2) % 2;
        other.last_verb = if t % 2 == 1 { BITE } else { REST };
        other.last_target = (t % 2 == 1).then_some((false, 1 + bit as usize));
        other.apparent_state = match (t % 2, bit) { (1, 0) => 0.7, (1, _) => 0.3, _ => 0.5 };
        let mut obs = room(vec![thing(1, 0.9), thing(2, 0.1), other], BITE, 0.0);
        obs.options.truncate(1);
        m.decide(&obs, t);
    }
}

#[test]
fn takes_over_what_was_seen_in_others() {
    let weigh = |lacks| {
        let mut m = mind(lacks);
        sees(&mut m);
        m.decide(&room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0), 1);
        (m.weighed()[1].0, m.weighed()[2].0)
    };
    let (good, bad) = weigh(Lacks::default());
    assert!(good > bad + 0.02, "{good} {bad}");
    let (a, b) = weigh(Lacks { copying: true, ..Lacks::default() });
    assert_eq!(a, b);
}

#[test]
fn takes_over_what_is_told() {
    let mut knows = mind(Lacks::default());
    two_things(&mut knows, 200, 0.1, -0.1);
    let weigh = |lacks| {
        let mut m = mind(lacks);
        for k in 0..40 {
            m.is_shown(7, &knows.show(k * 99).expect("has something to tell"));
        }
        m.decide(&room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0), 1);
        (m.weighed()[1].0, m.weighed()[2].0)
    };
    let (good, bad) = weigh(Lacks::default());
    assert!(good > bad + 0.02, "{good} {bad}");
    let (a, b) = weigh(Lacks { telling: true, ..Lacks::default() });
    assert_eq!(a, b);
}

#[test]
fn learns_whom_it_is_good_to_deal_with() {
    let meets = |lacks| {
        let (mut m, mut felt, mut chose) = (mind(lacks), 0.0, [0; 3]);
        for t in 0..800u64 {
            let c = m.decide(&room(vec![person(1), person(2)], BITE, felt), t * 3 + 1);
            felt = [0.0, 0.1, -0.1][c];
            chose[c] += usize::from(t >= 600);
        }
        chose
    };
    let knows = meets(Lacks::default());
    assert!(knows[1] > 150, "{knows:?}");
    let blind = meets(Lacks { knowing_who: true, ..Lacks::default() });
    assert!(blind[1].abs_diff(blind[2]) < 60, "{blind:?}");
}

#[test]
fn a_head_holds_only_so_much_and_the_same_life_gives_the_same_mind() {
    let live = || {
        let (mut m, mut all) = (mind(Lacks::default()), Vec::new());
        for t in 0..3000u64 {
            let look = (t * 37 % 101) as f32 / 101.0;
            all.push(m.decide(&room(vec![thing(1, look), thing(2, 1.0 - look)], BITE, look - 0.5), t));
        }
        (all, m.memories())
    };
    let (a, memories) = live();
    assert!(memories <= 2 * 40);
    assert_eq!(a, live().0);
}

#[test]
fn is_drawn_to_do_what_somebody_just_begins_but_not_if_it_hurts() {
    // Somebody always begins to bite the second thing.
    let bites = |lacks: Lacks, felt: f32| {
        let (mut m, mut before, mut all) = (mind(lacks), 0.0, 0);
        for t in 0..300u64 {
            let mut other = person(5);
            other.doing = Some((BITE, Some((false, 2))));
            let mut obs = room(vec![thing(1, 0.9), thing(2, 0.1), other], BITE, before);
            obs.options.truncate(3);
            let c = m.decide(&obs, t * 11 + 3);
            before = if c == 2 { felt } else { 0.0 };
            all += usize::from(c == 2);
        }
        all
    };
    let (with, without) = (bites(Lacks::default(), 0.0), bites(Lacks { following: true, ..Lacks::default() }, 0.0));
    assert!(with > 150 && with > without + 50, "{with} {without}");
    assert!(bites(Lacks::default(), -0.1) < 40);
}

#[test]
fn watched_experience_transfers_and_is_not_evicted_by_watching() {
    // (a) Watched memories survive varied own lived experience and still transfer.
    let weigh_seen = |lacks| {
        let mut m = mind(lacks);
        for t in 0..80u64 {
            let mut other = person(5);
            let bit = (t / 2) % 2;
            other.last_verb = if t % 2 == 1 { BITE } else { REST };
            other.last_target = (t % 2 == 1).then_some((false, 1 + bit as usize));
            other.apparent_state = match (t % 2, bit) { (1, 0) => 0.7, (1, _) => 0.3, _ => 0.5 };
            let mut obs = room(vec![thing(1, 0.9), thing(2, 0.1), other], BITE, 0.0);
            obs.options.truncate(1);
            m.decide(&obs, t);
        }
        // Acquire 10+ own lived memories near targets 1 and 2 (0.0).
        for t in 80..120u64 {
            let look = if t % 2 == 0 { 0.88 } else { 0.12 };
            let mut obs = room(vec![thing(3, look), thing(4, 1.0 - look)], BITE, 0.0);
            obs.options = vec![
                ActionOption { verb: BITE, target_slot: Some(0), param: 0 },
                ActionOption { verb: BITE, target_slot: Some(1), param: 0 },
            ];
            m.decide(&obs, t);
        }
        m.decide(&room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0), 999);
        (m.weighed()[1].0, m.weighed()[2].0)
    };
    let (good, bad) = weigh_seen(Lacks::default());
    assert!(good > bad + 0.02, "seen survived lived: {good} {bad}");
    let (a, b) = weigh_seen(Lacks { copying: true, ..Lacks::default() });
    assert_eq!(a, b);

    // (b) Lived memories are NOT evicted by a flood of 120 distinct watched memories.
    let mut m = mind(Lacks::default());
    assert!(two_things(&mut m, 200, 0.15, -0.15) > 90);
    m.decide(&room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0), 199);
    let (before_good, before_bad) = (m.weighed()[1].0, m.weighed()[2].0);
    assert!(before_good > 0.3 && before_good > before_bad, "before flood: {before_good} {before_bad}");
    for t in 200..260u64 {
        let mut entities = vec![];
        for j in 0..4usize {
            let look = ((t as usize * 7 + j * 13) % 100) as f32 / 100.0;
            entities.push(thing(20 + j, look));
            let mut o = person(10 + j);
            o.last_verb = if t % 2 == 1 { BITE } else { REST };
            o.last_target = (t % 2 == 1).then_some((false, 20 + j));
            o.apparent_state = 0.5;
            entities.push(o);
        }
        let mut obs = room(entities, BITE, 0.0);
        obs.options.truncate(1);
        m.decide(&obs, t);
    }
    m.decide(&room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0), 1000);
    let (good, bad) = (m.weighed()[1].0, m.weighed()[2].0);
    assert!(good > 0.5 * before_good && good > bad, "lived survived seen flood: before=({before_good}, {before_bad}) after=({good}, {bad})");
}

#[test]
fn learns_to_join_what_pays_and_stop_joining_what_does_not() {
    let run = |nature: Nature, lacks: Lacks| {
        let mut m = OneMind::new(nature, lacks);
        let mut felt = 0.0;
        let mut joined = [0usize; 2];
        for t in 0..800u64 {
            let mut other = person(5);
            let target = (t % 2) as usize + 1;
            other.doing = Some((OPEN, Some((false, target))));
            let obs = room(vec![thing(1, 0.9), thing(2, 0.1), other], OPEN, felt);
            let mut obs = obs;
            obs.options.truncate(3); // REST, OPEN(1), OPEN(2)
            let c = m.decide(&obs, t * 17 + 5);
            felt = match c {
                1 => 0.08,
                2 => -0.005,
                _ => 0.0,
            };
            if t + 100 >= 800 {
                if c == 1 { joined[0] += 1; }
                if c == 2 { joined[1] += 1; }
            }
        }
        joined
    };
    let usual = run(Nature::USUAL, Lacks::default());
    assert!(usual[0] > 40 && usual[0] >= 3 * usual[1], "usual: {usual:?}");
    let no_follow = run(Nature::USUAL, Lacks { following: true, ..Lacks::default() });
    assert!(no_follow[0] > 40 && no_follow[0] >= 3 * no_follow[1], "no_follow: {no_follow:?}");
    let high_follow = run(Nature { following: 4.0, ..Nature::USUAL }, Lacks::default());
    assert!(high_follow[1] < 15, "high_follow still joined useless target: {high_follow:?}");
}

#[test]
fn generalizes_shared_thing_across_different_bystanders() {
    let mut m = mind(Lacks::default());
    let mut felt = 0.0;
    // Learn that opening inanimate thing 1 pays (+0.08) while person 1 is at it.
    for t in 0..80u64 {
        let mut p1 = person(1);
        p1.doing = Some((OPEN, Some((false, 1))));
        let mut obs = room(vec![thing(1, 0.5), p1], OPEN, felt);
        obs.options.truncate(2); // REST, OPEN(1)
        let c = m.decide(&obs, t * 13 + 7);
        felt = if c == 1 { 0.08 } else { 0.0 };
    }
    // Now person 2 (never seen before) is at thing 1: learned value should transfer directly.
    let mut p2 = person(2);
    p2.doing = Some((OPEN, Some((false, 1))));
    let mut obs = room(vec![thing(1, 0.5), p2], OPEN, 0.0);
    obs.options.truncate(2);
    m.decide(&obs, 999);
    assert!(m.weighed()[1].0 > m.weighed()[0].0 + 0.05, "weighed: {:?}", m.weighed());
    assert!(m.weighed()[1].1 > 0.5, "should recognize thing 1 as known: {:?}", m.weighed());
}

#[test]
fn curiosity_fades_on_targets_of_a_deed_that_never_varies() {
    let run = |varies: bool| {
        let mut m = mind(Lacks::default());
        let mut felt = 0.0;
        // Experience 10 distinct targets of BITE (either all 0.0, or varying +0.1/-0.1).
        for t in 0..120u64 {
            let entities: Vec<_> = (0..10).map(|k| thing(1 + k, (k as f32) / 9.0)).collect();
            let obs = room(entities, BITE, felt);
            let c = m.decide(&obs, t * 17 + 3);
            felt = if varies && c > 0 { if c % 2 == 0 { 0.1 } else { -0.1 } } else { 0.0 };
        }
        // Now introduce 10 completely unseen targets (new looks) alongside REST.
        let mut picked_new = 0usize;
        for t in 120..220u64 {
            let entities: Vec<_> = (0..10).map(|k| thing(50 + k, (k as f32) / 9.0)).collect();
            let mut obs = room(entities, BITE, 0.0);
            for (k, e) in obs.entities.iter_mut().enumerate() {
                e.features[3] = 1.0;
                e.features[4] = (k as f32) / 9.0;
            }
            let c = m.decide(&obs, t * 23 + 11);
            picked_new += usize::from(c > 0);
        }
        picked_new
    };
    let flat = run(false);
    let varied = run(true);
    assert!(varied > flat + 20, "varied={varied} flat={flat}");
}

#[test]
fn local_habit_breaks_ties_between_equal_deeds() {
    let run = |lacks: Lacks| {
        let mut m = mind(lacks);
        // Accumulate >FEW distinct lived memories near each neutral target (felt = 0.0).
        for t in 0..60u64 {
            let base = if t % 2 == 0 { 0.9 } else { 0.1 };
            let jitter = ((t / 2) as f32) * 0.006 - 0.09;
            let mut obs = room(vec![
                thing(1, (base + jitter).clamp(0.0, 1.0)),
                thing(2, (1.0 - base - jitter).clamp(0.0, 1.0)),
            ], BITE, 0.0);
            obs.options = vec![
                ActionOption { verb: BITE, target_slot: Some(0), param: 0 },
                ActionOption { verb: BITE, target_slot: Some(1), param: 0 },
            ];
            m.decide(&obs, t * 3 + 1);
        }
        // Watch another agent consistently bite target 1 (felt = 0.0).
        for t in 30..110u64 {
            let mut other = person(5);
            other.last_verb = if t % 2 == 1 { BITE } else { REST };
            other.last_target = (t % 2 == 1).then_some((false, 1));
            other.apparent_state = 0.5;
            let mut obs = room(vec![thing(1, 0.9), thing(2, 0.1), other], BITE, 0.0);
            obs.options.truncate(1);
            m.decide(&obs, t * 5 + 2);
        }
        // Now measure choices between the two equal targets without anyone doing them right now.
        let mut chose = [0usize; 3];
        for t in 110..310u64 {
            let obs = room(vec![thing(1, 0.9), thing(2, 0.1)], BITE, 0.0);
            let c = m.decide(&obs, t * 19 + 11);
            chose[c] += 1;
        }
        chose
    };
    let with = run(Lacks::default());
    assert!(with[1] > with[2] + 30, "with: {with:?}");
    let without = run(Lacks { following: true, ..Lacks::default() });
    assert!(without[1].abs_diff(without[2]) < 45, "without: {without:?}");
}

#[test]
fn multi_target_neutral_deed_does_not_crowd_out_followup_imagination() {
    const NOISE: u8 = 11;
    let mut m = mind(Lacks::default());
    let mut felt = 0.0;
    let mut open = false;
    let mut opened = 0usize;
    for t in 0..800u64 {
        let mut entities = vec![thing(1, if open { 0.9 } else { 0.1 })];
        for k in 0..6usize {
            entities.push(person(10 + k));
        }
        let mut options = vec![ActionOption { verb: REST, target_slot: None, param: 0 }];
        options.push(ActionOption { verb: if open { BITE } else { OPEN }, target_slot: Some(0), param: 0 });
        for s in 1..entities.len() {
            options.push(ActionOption { verb: NOISE, target_slot: Some(s as u16), param: 0 });
        }
        let mut obs = UniversalObservation { entities, options, homeostasis: [0.5; 4], ..Default::default() };
        obs.feelings.homeostatic_delta = felt;
        obs.feelings.comfort = 0.5;
        let c = m.decide(&obs, t * 19 + 5);
        felt = match (c, open) {
            (1, true) => 0.18,
            (1, false) => -0.02,
            _ => 0.0,
        };
        if t >= 500 && c == 1 && !open {
            opened += 1;
        }
        if c == 1 {
            open = !open;
        }
    }
    assert!(opened > 70, "opened={opened}");
}

