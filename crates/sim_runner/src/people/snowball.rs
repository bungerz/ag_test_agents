//! Does what one generation makes carry the next one further?

use super::{Arm, Living};
use env_v2::simple_land::{SimpleLand, PUT_TOGETHER, USE_ON_SELF, WORK_ON};
use std::collections::{HashMap, HashSet};

/// So many people must use a kind of thing before it counts as being in use.
const SEVERAL: usize = 3;
/// So long after all made things are gone one looks how people fare, and so often with other luck.
const AFTER: u64 = 300;
const TIMES: u64 = 4;

#[derive(Clone, Debug)]
pub struct Snowball {
    pub arm: Arm,
    pub seed: u64,
    pub people: f64,
    /// How many steps from nature the deepest thing in use is, in the middle and in the last third.
    pub deep: [f64; 2],
    /// How many of those who grew up use something they never made and never saw being made.
    pub inherit: f64,
    /// How people fare after all made things are gone, next to how they would have fared: how many
    /// are there, and how well each is.
    pub fall: Option<[f64; 2]>,
}

/// Somebody put it together, or opened what somebody had put together.
fn is_made(land: &SimpleLand, kind: u32) -> bool {
    match land.kinds[kind as usize].from {
        Some((_, Some(_))) => true,
        Some((from, None)) => land.kinds[from as usize].from.is_some_and(|f| f.1.is_some()),
        None => false,
    }
}

/// How many people there are on average in the time after, and how well they are.
fn fares(l: &mut Living) -> [f64; 2] {
    let (mut many, mut well) = (0.0, 0.0);
    for _ in 0..AFTER {
        l.moment();
        for i in l.land.living() {
            many += 1.0;
            well += f64::from(l.land.people[i].comfort());
        }
    }
    [many / AFTER as f64, well / f64::max(many, 1.0)]
}

fn without_made_things(mut l: Living) -> Living {
    let made: HashSet<u32> = (0..l.land.kinds.len() as u32).filter(|&k| is_made(&l.land, k)).collect();
    l.land.things.iter_mut().for_each(|here| here.retain(|t| !made.contains(&t.kind)));
    l.land.people.iter_mut().filter(|p| p.holds.as_ref().is_some_and(|t| made.contains(&t.kind))).for_each(|p| p.holds = None);
    l
}

pub fn snowball(arm: Arm, seed: u64, moments: u64, ideal: bool) -> Snowball {
    let mut l = Living::settle_mode(seed, 0, arm, ideal);
    let mut deep = [0.0; 2];
    let mut fall = None;
    // What each person has seen being made, and what made things each has used.
    let (mut saw, mut used): (HashMap<u64, HashSet<u32>>, HashMap<u64, HashSet<u32>>) = Default::default();
    for third in 0..3 {
        let mut in_use: HashMap<u32, HashSet<u64>> = HashMap::new();
        for _ in 0..moments / 3 {
            l.land.events.clear();
            l.moment();
            for e in &l.land.events {
                let deed = usize::from(e.deed);
                if let Some(new) = e.became.filter(|k| is_made(&l.land, *k)) {
                    for p in l.land.people.iter().filter(|p| p.alive && p.place == usize::from(e.place)) {
                        saw.entry(p.id).or_default().insert(new);
                    }
                }
                // Eating it and being fed, or putting something to it that holds.
                let uses = deed == USE_ON_SELF && e.amount > 0.0 || deed == PUT_TOGETHER || deed == WORK_ON && e.became.is_some();
                if let Some(k) = e.kind.filter(|k| uses && is_made(&l.land, *k)) {
                    in_use.entry(k).or_default().insert(e.who);
                    used.entry(e.who).or_default().insert(k);
                }
            }
        }
        if third > 0 {
            deep[third - 1] = in_use.iter().filter(|(_, who)| who.len() >= SEVERAL).map(|(k, _)| f64::from(l.land.kinds[*k as usize].steps)).fold(0.0, f64::max);
        }
        if third == 1 && l.land.living().count() > 0 {
            let mut change = [0.0; 2];
            for luck in 1..=TIMES {
                let (Some(mut a), Some(b)) = (l.copy(), l.copy()) else { break };
                let mut b = without_made_things(b);
                a.other_luck(luck);
                b.other_luck(luck);
                let (with, without) = (fares(&mut a), fares(&mut b));
                (0..2).for_each(|k| change[k] += 100.0 * (without[k] / with[k].max(1e-9) - 1.0) / TIMES as f64);
            }
            fall = Some(change);
        }
    }
    let grew_up: Vec<u64> = l.lives.iter().filter(|(_, v)| v.born > 2 * moments as i64 / 3 && v.until as i64 - v.born >= 200).map(|(k, _)| *k).collect();
    let none = HashSet::new();
    let inherits = |id: &&u64| used.get(id).is_some_and(|u| u.difference(saw.get(id).unwrap_or(&none)).next().is_some());
    Snowball {
        arm, seed, people: l.land.living().count() as f64, deep, fall,
        inherit: grew_up.iter().filter(inherits).count() as f64 / grew_up.len().max(1) as f64,
    }
}
