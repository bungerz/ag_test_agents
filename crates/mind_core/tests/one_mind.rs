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
