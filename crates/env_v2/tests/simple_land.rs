//! What hands can do in a simple land, and what stays when people are gone.

use env_v2::simple_land::*;
use mind_core::v2::UniversalObservation;

fn land(seed: u64) -> SimpleLand {
    let mut l = SimpleLand::new(seed, 0, 12, LeftOut::default());
    l.write_down = true;
    for p in &mut l.people {
        p.place = 0;
    }
    l
}

/// Has person `i` do `deed` to a thing of this kind, or to this person, if they can.
fn does(l: &mut SimpleLand, i: usize, deed: usize, fits: impl Fn(Target) -> bool) -> bool {
    let (around, mut obs) = (l.look_around(), UniversalObservation::default());
    l.fill_observation(i, &around, &mut obs);
    for k in 0..obs.options.len() {
        l.choose(i, &obs, k);
        if l.people[i].chose.0 == deed && fits(l.people[i].chose.1) {
            return true;
        }
    }
    l.choose(i, &obs, 0);
    false
}

fn kind(k: u32) -> impl Fn(Target) -> bool {
    move |t| matches!(t, Target::Thing(_, x) if x == k)
}

fn person(j: usize) -> impl Fn(Target) -> bool {
    move |t| matches!(t, Target::Person(x, _) if x == j)
}

fn lay(l: &mut SimpleLand, kind: u32) {
    let handle = 900_000 + l.tick as usize * 100 + l.things[0].len();
    l.things[0].push(Thing { handle, kind, left: 1.0, until: 99_999, made_by: 0 });
}

fn everybody_rests(l: &mut SimpleLand) {
    l.people.iter_mut().for_each(|p| p.chose = (REST, Target::None));
}

#[test]
fn a_big_thing_opens_only_when_enough_people_are_at_it_in_the_same_moment() {
    let mut l = land(5);
    let hands = l.kinds[2].hands as usize;
    let inside = l.kinds[2].inside.unwrap().0;
    l.things[0].clear();
    l.grows = [[0.0; RAW]; PLACES];
    lay(&mut l, 2);
    // One after the other is no use.
    for i in 0..hands {
        everybody_rests(&mut l);
        assert!(does(&mut l, i, WORK_ON, kind(2)));
        l.finish_tick();
    }
    assert!(l.things[0].iter().all(|t| t.kind == 2));
    everybody_rests(&mut l);
    for i in 0..hands {
        assert!(does(&mut l, i, WORK_ON, kind(2)));
    }
    l.finish_tick();
    // Those who opened it have some of it in their hands, and nobody else does.
    for (i, p) in l.people.iter().enumerate() {
        assert_eq!(p.holds.as_ref().map(|t| t.kind), (i < hands && i < l.kinds[2].inside.unwrap().1 as usize).then_some(inside));
    }
    assert!(l.things[0].iter().all(|t| t.kind == inside));
}

#[test]
fn what_one_holds_can_be_put_into_other_hands_and_picked_out_of_them() {
    let mut l = land(6);
    l.things[0].clear();
    l.grows = [[0.0; RAW]; PLACES];
    lay(&mut l, 0);
    everybody_rests(&mut l);
    assert!(does(&mut l, 0, PICK_UP, kind(0)));
    l.finish_tick();
    assert!(l.people[0].holds.is_some());
    everybody_rests(&mut l);
    assert!(does(&mut l, 0, PUT_DOWN, person(1)));
    l.finish_tick();
    assert!(l.people[0].holds.is_none() && l.people[1].holds.is_some());
    let mut tries = 0;
    while l.people[0].holds.is_none() {
        everybody_rests(&mut l);
        assert!(does(&mut l, 0, PICK_UP, person(1)), "can always try");
        l.finish_tick();
        tries += 1;
        assert!(tries < 50);
    }
    assert!(l.people[1].holds.is_none() && l.people[1].integrity < 1.0);
}

#[test]
fn what_was_made_outlasts_its_maker_and_works_for_anybody() {
    // Find a land in which something that stays can be made of two raw things.
    let (mut l, held, with, made) = (0..200).find_map(|seed| {
        let mut l = land(seed);
        for (a, b) in [(0, 4), (4, 5), (0, 5), (3, 4), (3, 5), (0, 3)] {
            if let Some(k) = l.together(a, b) {
                if l.kinds[k as usize].firm && l.kinds[k as usize].hands == 0.0 && l.together(0, k).is_some() {
                    return Some((l, a, b, k));
                }
            }
        }
        None
    }).expect("no such land");
    l.things[0].clear();
    l.grows = [[0.0; RAW]; PLACES];
    lay(&mut l, held);
    lay(&mut l, with);
    everybody_rests(&mut l);
    assert!(does(&mut l, 0, PICK_UP, kind(held)));
    l.finish_tick();
    everybody_rests(&mut l);
    assert!(does(&mut l, 0, PUT_TOGETHER, kind(with)));
    l.finish_tick();
    assert!(l.things[0].iter().any(|t| t.kind == made && t.made_by == l.people[0].id));
    l.people[0].alive = false;
    // Two others, one after the other, put something to it. It is still there afterwards.
    for i in [1, 2] {
        lay(&mut l, 0);
        everybody_rests(&mut l);
        assert!(does(&mut l, i, PICK_UP, kind(0)));
        l.finish_tick();
        everybody_rests(&mut l);
        assert!(does(&mut l, i, PUT_TOGETHER, kind(made)));
        l.finish_tick();
        let now = l.people[i].holds.as_ref().map(|t| t.kind);
        assert!(now != Some(0), "nothing came of it");
        assert!(l.things[0].iter().any(|t| t.kind == made));
    }
}

#[test]
fn there_is_no_last_step() {
    let mut l = land(8);
    let mut r = world_core::SeededRng::from_seed(1);
    for _ in 0..4000 {
        let n = l.kinds.len();
        let (a, b) = (n - 1 - r.next_range_usize(n.min(30)), r.next_range_usize(n));
        l.together(a as u32, b as u32);
    }
    let deepest = |to: usize| l.kinds[..to].iter().map(|k| k.steps).max().unwrap();
    assert!(deepest(l.kinds.len()) > deepest(l.kinds.len() / 2), "stands still");
    assert!(l.kinds.iter().any(|k| k.feeds() > 2.0), "nothing better is ever found");
}

#[test]
fn every_land_is_different() {
    let (a, b) = (land(1), land(2));
    assert_ne!(a.kinds[0].look, b.kinds[0].look);
    assert!((1..30).any(|s| land(s).number_of != a.number_of));
}
