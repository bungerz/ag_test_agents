//! Is there a custom? A custom is a way of acting in a situation that belongs to a place and not to
//! the single people in it, and that is still there when all who began it are dead.
//!
//! This only looks. Nothing in here ever reaches the people.

use crate::rng::Rng;
use std::collections::HashMap;

/// Somebody at a place did something in some situation.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub who: u64,
    pub place: u8,
    pub situation: u8,
    /// What was done and to whom, as one number.
    pub what: u16,
}

/// So often must a situation have come up at a place to say anything about it.
const ENOUGH: f32 = 60.0;
/// A difference between places that nobody would notice is not a custom.
const NOTICEABLE: f32 = 0.10;
const SHUFFLES: usize = 200;

#[derive(Clone, Debug)]
pub struct Custom {
    pub situation: u8,
    pub what: u16,
    /// How often it is done in this situation where it is done most, and where least: first by
    /// the people of long ago, then by those of today.
    pub most: (usize, f32, f32),
    pub least: (usize, f32, f32),
    /// How alike the places are to themselves over that time.
    alike: f32,
    then: Vec<Option<f32>>,
    now: Vec<Option<f32>>,
}

/// More of either than anybody has told apart so far.
pub const SITUATIONS: usize = 16;
pub const WHATS: usize = 64;

/// How often each thing is done in each situation at each place.
struct Rates {
    places: usize,
    did: Vec<f32>,
    came_up: Vec<f32>,
}

impl Rates {
    fn of(places: usize, acts: impl Iterator<Item = (usize, usize, usize, f32)>) -> Self {
        let mut did = vec![0.0; places * SITUATIONS * WHATS];
        let mut came_up = vec![0.0; places * SITUATIONS];
        for (place, situation, what, times) in acts {
            debug_assert!(situation < SITUATIONS && what < WHATS);
            did[(situation * WHATS + what) * places + place] += times;
            came_up[situation * places + place] += times;
        }
        Self { places, did, came_up }
    }

    fn here(places: usize, acts: &[Act]) -> Self {
        Self::of(places, acts.iter().map(|a| (a.place as usize, a.situation as usize, a.what as usize, 1.0)))
    }

    /// How often this is done at each place, where the situation came up often enough.
    fn at(&self, (situation, what): (u8, u16)) -> Vec<Option<f32>> {
        let (s, k) = (situation as usize, situation as usize * WHATS + what as usize);
        (0..self.places).map(|p| {
            let n = self.came_up[s * self.places + p];
            (n >= ENOUGH).then(|| self.did[k * self.places + p] / n)
        }).collect()
    }
}

/// Everything each person did at each place, added up.
struct Lives {
    places: Vec<usize>,
    /// Who, in which situation, what, and how often.
    did: Vec<(usize, usize, usize, f32)>,
}

impl Lives {
    fn of(acts: &[Act]) -> Self {
        let mut all: Vec<(u64, u8, u8, u16)> = acts.iter().map(|a| (a.who, a.place, a.situation, a.what)).collect();
        all.sort_unstable();
        let (mut places, mut did) = (Vec::new(), Vec::<(usize, usize, usize, f32)>::new());
        let mut last = None;
        for (who, place, s, w) in all {
            if last != Some((who, place)) {
                places.push(place as usize);
                last = Some((who, place));
            }
            let key = (places.len() - 1, s as usize, w as usize);
            match did.last_mut() {
                Some(d) if (d.0, d.1, d.2) == key => d.3 += 1.0,
                _ => did.push((key.0, key.1, key.2, 1.0)),
            }
        }
        Self { places, did }
    }

    /// The same lives, each of them lived at somebody else's place.
    fn shuffled(&self, places: usize, r: &mut Rng) -> Rates {
        let mut to = self.places.clone();
        for k in (1..to.len()).rev() {
            to.swap(k, r.below(k + 1));
        }
        Rates::of(places, self.did.iter().map(|d| (to[d.0], d.1, d.2, d.3)))
    }
}

/// How far places that do something more than others in the one also do so in the other.
fn alike(a: &[Option<f32>], b: &[Option<f32>]) -> Option<f32> {
    let both: Vec<(f32, f32)> = a.iter().zip(b).filter_map(|(x, y)| Some(((*x)?, (*y)?))).collect();
    if both.len() < 3 {
        return None;
    }
    let n = both.len() as f32;
    let (ma, mb) = (both.iter().map(|v| v.0).sum::<f32>() / n, both.iter().map(|v| v.1).sum::<f32>() / n);
    Some(both.iter().map(|v| (v.0 - ma) * (v.1 - mb)).sum::<f32>() / n)
}

/// The same acts by the same people, but each of them put at somebody else's place.
pub fn shuffled(acts: &[Act], r: &mut Rng) -> Vec<Act> {
    let to = places_shuffled(acts, r);
    acts.iter().map(|a| Act { place: to[&(a.who, a.place)] as u8, ..*a }).collect()
}

fn places_shuffled(acts: &[Act], r: &mut Rng) -> HashMap<(u64, u8), usize> {
    let mut people: Vec<(u64, u8)> = acts.iter().map(|a| (a.who, a.place)).collect();
    people.sort_unstable();
    people.dedup();
    let mut places: Vec<usize> = people.iter().map(|p| p.1 as usize).collect();
    for k in (1..places.len()).rev() {
        places.swap(k, r.below(k + 1));
    }
    people.into_iter().zip(places).collect()
}

/// Ways of acting in which places differ more than if their people were shuffled, and still differ
/// in the same way after everybody has died. Chance alone finds any at all in 1 of 20 worlds.
pub fn find(long_ago: &[Act], today: &[Act], places: usize, r: &mut Rng) -> Vec<Custom> {
    let (then, now) = (Rates::here(places, long_ago), Rates::here(places, today));
    let mut keys: Vec<(u8, u16)> = today.iter().map(|a| (a.situation, a.what)).collect();
    keys.sort_unstable();
    keys.dedup();
    keys.retain(|k| alike(&then.at(*k), &now.at(*k)).is_some());
    if keys.is_empty() {
        return Vec::new();
    }
    let (old, new) = (Lives::of(long_ago), Lives::of(today));
    let by_chance: Vec<Vec<f32>> = (0..SHUFFLES).map(|_| {
        let (a, b) = (old.shuffled(places, r), new.shuffled(places, r));
        keys.iter().map(|k| alike(&a.at(*k), &b.at(*k)).unwrap_or(0.0)).collect()
    }).collect();
    let spread: Vec<f32> = (0..keys.len())
        .map(|k| (by_chance.iter().map(|s| s[k] * s[k]).sum::<f32>() / SHUFFLES as f32).sqrt().max(1e-7))
        .collect();
    // So much does the luckiest of all ways of acting stand out by chance.
    let mut luckiest: Vec<f32> = by_chance.iter()
        .map(|s| s.iter().zip(&spread).map(|(v, d)| v / d).fold(f32::MIN, f32::max))
        .collect();
    luckiest.sort_by(f32::total_cmp);
    let bar = luckiest[SHUFFLES * 95 / 100];
    keys.iter().enumerate().filter_map(|(k, key)| {
        let (a, b) = (then.at(*key), now.at(*key));
        let alike = alike(&a, &b)?;
        let both: Vec<(usize, f32, f32)> = (0..places).filter_map(|p| Some((p, a[p]?, b[p]?))).collect();
        let most = *both.iter().max_by(|x, y| (x.1 + x.2).total_cmp(&(y.1 + y.2)))?;
        let least = *both.iter().min_by(|x, y| (x.1 + x.2).total_cmp(&(y.1 + y.2)))?;
        let seen = most.1 - least.1 >= NOTICEABLE && most.2 - least.2 >= NOTICEABLE;
        (seen && alike / spread[k] > bar)
            .then(|| Custom { situation: key.0, what: key.1, most, least, alike, then: a, now: b })
    }).collect()
}

/// Whether the same places do this in the same way when the land is settled again with other luck.
/// Then it comes from the land and is not theirs. `None` if the other life says nothing about it.
pub fn comes_from_the_land(c: &Custom, other_life: &[Act], places: usize) -> Option<bool> {
    let other = Rates::here(places, other_life);
    alike(&c.now, &other.at((c.situation, c.what))).map(|v| v > 0.5 * c.alike)
}

/// What was found in one world: all that outlives people, how much of it also goes on if the world is
/// split, what is theirs by all checks, and two looks at what chance alone would find: in shuffled
/// lives, and if the split worlds are compared with each other instead of with the forgetful ones.
#[derive(Clone, Debug)]
pub struct Findings {
    pub lasting: usize,
    pub goes_on: usize,
    pub theirs: Vec<Custom>,
    pub shuffled: usize,
    pub false_alarms: usize,
}

/// How much of this is still there on average in these lives.
fn kept(c: &Custom, lives: &[Vec<Act>], places: usize) -> f32 {
    let each = lives.iter().map(|acts| {
        alike(&c.then, &Rates::here(places, acts).at((c.situation, c.what))).unwrap_or(0.0)
    });
    each.sum::<f32>() / lives.len().max(1) as f32
}

/// Whether people carry this, and not the circumstances. Long ago the world was split, several times,
/// each time with the same people in the same land who know and have the same, but other luck from
/// then on. In `going_on` life goes on. In `forgot` everybody forgot once how any deed and any person
/// had felt. What comes from how things are at a place comes back; what people carry does not.
pub fn is_carried(c: &Custom, going_on: &[Vec<Act>], forgot: &[Vec<Act>], places: usize) -> bool {
    let (with, without) = (kept(c, going_on, places), kept(c, forgot, places));
    with > 0.5 * c.alike && without < 0.5 * with
}

/// Looks for customs in a life that was split as told at `is_carried`. `other_luck` is another life in
/// the same land.
pub fn look(
    life: &[Vec<Act>; 2], going_on: &[Vec<Act>], forgot: &[Vec<Act>], other_luck: &[Act], places: usize, seed: u64,
) -> Findings {
    let mut r = Rng::new(seed ^ 0xc057);
    let found = find(&life[0], &life[1], places, &mut r);
    let [a, b] = [&life[0], &life[1]].map(|acts| shuffled(acts, &mut r));
    let by_chance = find(&a, &b, places, &mut r).len();
    let theirs = |going_on: &[Vec<Act>], forgot: &[Vec<Act>]| -> Vec<Custom> {
        let all = found.iter().filter(|c| is_carried(c, going_on, forgot, places));
        all.filter(|c| comes_from_the_land(c, other_luck, places) == Some(false)).cloned().collect()
    };
    let (some, others) = going_on.split_at(going_on.len() / 2);
    Findings {
        lasting: found.len(),
        goes_on: found.iter().filter(|c| kept(c, going_on, places) > 0.5 * c.alike).count(),
        theirs: theirs(going_on, forgot),
        shuffled: by_chance,
        false_alarms: theirs(some, others).len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// People at six places who do one of five things in one of two situations. In situation 1
    /// thing 3 is done as often as `here(place, person)` says.
    fn made_up(first: u64, r: &mut Rng, here: impl Fn(usize, u64) -> f32) -> Vec<Act> {
        let mut acts = Vec::new();
        for who in first..first + 180 {
            let place = (who % 6) as usize;
            for k in 0..30 {
                let situation = (k % 2) as u8;
                let does = situation == 1 && r.chance(here(place, who));
                let what = if does { 3 } else { r.below(3) as u16 };
                acts.push(Act { who, place: place as u8, situation, what });
            }
        }
        acts
    }

    #[test]
    fn finds_a_planted_custom() {
        let mut r = Rng::new(1);
        let here = |p: usize, _| if p < 3 { 0.1 } else { 0.5 };
        let (a, b) = (made_up(0, &mut r, here), made_up(1_000, &mut r, here));
        let found = find(&a, &b, 6, &mut r);
        assert!(found.iter().any(|c| c.situation == 1 && c.what == 3 && c.most.0 >= 3 && c.least.0 < 3));
        assert!(found.iter().all(|c| c.situation == 1), "{found:?}");
        let c = found.iter().find(|c| c.what == 3).unwrap();
        // The same again with other luck: then it is the land. Elsewhere, or not at all: theirs.
        let same = made_up(2_000, &mut r, here);
        let turned = made_up(2_000, &mut r, |p, _| if p < 3 { 0.5 } else { 0.1 });
        assert_eq!(comes_from_the_land(c, &same, 6), Some(true));
        assert_eq!(comes_from_the_land(c, &turned, 6), Some(false));
        assert_eq!(comes_from_the_land(c, &[], 6), None);
        // Gone once everybody forgot: people carry it. Back again: how things are.
        let level = made_up(3_000, &mut r, |_, _| 0.3);
        assert!(is_carried(c, &[same.clone()], &[level.clone()], 6));
        assert!(!is_carried(c, &[same.clone()], &[same], 6));
        assert!(!is_carried(c, &[level.clone()], &[level], 6));
    }

    #[test]
    fn finds_nothing_that_is_only_personal_or_dies_out() {
        let mut r = Rng::new(2);
        // Every person has strong habits of their own, whatever the place.
        let own = |_: usize, who: u64| if who % 7 < 3 { 0.7 } else { 0.05 };
        // A place has a custom once, and another one later.
        let (then, later) = (|p: usize, _| if p < 3 { 0.1 } else { 0.5 }, |p: usize, _| if p % 2 == 0 { 0.1 } else { 0.5 });
        let (mut personal, mut dies) = (0, 0);
        for k in 0..30 {
            let first = k * 10_000;
            let (a, b) = (made_up(first, &mut r, own), made_up(first + 1_000, &mut r, own));
            personal += usize::from(!find(&a, &b, 6, &mut r).is_empty());
            if k < 5 {
                let (a, b) = (made_up(first, &mut r, then), made_up(first + 1_000, &mut r, |p, w| {
                    // As alike to before as not at all.
                    0.5 * (later(p, w) + later((p + 1) % 6, w))
                }));
                dies += usize::from(find(&a, &b, 6, &mut r).iter().any(|c| c.what == 3));
            }
        }
        assert!(personal <= 4, "{personal} of 30 worlds without any custom seemed to have one");
        assert_eq!(dies, 0);
    }
}
