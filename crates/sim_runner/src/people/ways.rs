//! Do people have ways of their own? The same search as in the rough model, on what real minds do.
//!
//! Situations and doings are told apart here only to look at them. Nobody in the world has them.

use super::{Arm, Living};
use env_v2::simple_land::{DEED_NAMES, SimpleLand, Target, PLACES, RAW};
use macro_sketch::customs::{find, look, Act, Custom, Findings};
use macro_sketch::rng::Rng;

/// So often a world is split to see what people carry.
const SPLITS: u64 = 4;
/// What is compared: two stretches of this many moments, so far apart that all who were there in
/// the first are dead in the second.
const STRETCH: u64 = 600;
const APART: u64 = 1_000;

/// What person `i` has just chosen, as somebody who looks on would tell it.
pub fn act(land: &SimpleLand, i: usize) -> Act {
    let p = &land.people[i];
    let feeds = |k: u32| land.kinds[k as usize].feeds() > 0.05;
    let holds = p.holds.as_ref().map_or(0, |t| if feeds(t.kind) { 1 } else { 2 });
    let others_eat = land.living().any(|j| j != i && land.people[j].place == p.place && land.people[j].holds.as_ref().is_some_and(|t| feeds(t.kind)));
    let (deed, to) = p.chose;
    let to = match to {
        Target::None | Target::Place(_) => 0,
        Target::Person(..) => 1,
        Target::Thing(_, k) if land.kinds[k as usize].hands > 1.0 => 2,
        Target::Thing(_, k) if (k as usize) < RAW => 3,
        Target::Thing(_, k) if land.kinds[k as usize].from.is_some_and(|f| f.1.is_some()) => 4,
        Target::Thing(..) => 5,
    };
    Act {
        who: p.id, place: p.place as u8,
        situation: (holds * 4 + 2 * usize::from(p.energy < 0.5) + usize::from(others_eat)) as u8,
        what: (deed * 6 + to) as u16,
    }
}

pub fn in_words(c: &Custom) -> String {
    let (s, w) = (c.situation as usize, c.what as usize);
    format!("{}, holding {}{}: {} {}", if s % 4 >= 2 { "hungry" } else { "fed" }, ["nothing", "food", "something else"][s / 4],
        if s % 2 == 1 { ", others have food" } else { "" }, DEED_NAMES[w / 6],
        ["", "a person", "a big thing", "what grows", "what was made", "what was opened"][w % 6])
}

fn live_until(l: &mut Living, moment: u64) {
    while l.land.tick < moment {
        l.moment();
    }
}

fn stretch(l: &mut Living, until: u64) -> Vec<Act> {
    live_until(l, until - STRETCH);
    let mut acts = Vec::new();
    while l.land.tick < until {
        l.moment_seen_by(&mut |c| {
            if c.land.is_grown(c.who) {
                acts.push(act(c.land, c.who));
            }
        });
    }
    acts
}

/// Looks for customs in one world. `None` if nobody is left, or if it cannot be told whether people
/// carry what was found, because those who forgot everything died out.
pub fn ways(arm: Arm, seed: u64, moments: u64, ideal: bool) -> Option<Findings> {
    let mut life = Living::settle_mode(seed, 0, arm, ideal);
    let then = stretch(&mut life, moments - STRETCH - APART);
    let split_at = life.copy()?;
    let now = stretch(&mut life, moments);
    if now.len() < 1_000 {
        return None;
    }
    let none = Findings { lasting: 0, goes_on: 0, theirs: Vec::new(), shuffled: 0, false_alarms: 0 };
    if find(&then, &now, PLACES, &mut Rng::new(seed ^ 0xc057)).is_empty() {
        return Some(none);
    }
    let splits = |forget: bool| -> Vec<Vec<Act>> {
        (1..=SPLITS).filter_map(|luck| {
            let mut other = split_at.copy()?;
            other.other_luck(luck);
            if forget {
                other.forget();
            }
            Some(stretch(&mut other, moments)).filter(|acts| acts.len() > 1_000)
        }).collect()
    };
    let (going_on, forgot) = (splits(false), splits(true));
    if going_on.len() < 2 || forgot.len() < 2 {
        return None;
    }
    let other = stretch(&mut Living::settle_mode(seed, 1, arm, ideal), moments);
    Some(look(&[then, now], &going_on, &forgot, &other, PLACES, seed))
}
