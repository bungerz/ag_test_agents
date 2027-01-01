//! What things are worth to a body: how a change is weighed, and what every known deed would be
//! worth right now. All deeds are weighed side by side, because that is done at every thought.

use crate::v2::concepts::{greater, lesser, Change};
use crate::v2::macro_mind::{LATER_WEIGHT, MAX_MODELS};

/// The body as it weighs what could happen to it.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// How much each change matters now.
    pub needs: Change,
    /// How much a change that comes later matters.
    pub needs_later: Change,
    /// How much of each there is still room for. A full body gains nothing more.
    pub lacks: Change,
}

impl Body {
    /// What a change at once is worth.
    #[inline]
    pub fn worth(&self, delta: &[f32; 4]) -> f32 {
        (0..4).map(|k| lesser(delta[k], self.lacks[k]) * self.needs[k]).sum()
    }

    /// What a change at once is worth together with what comes later beyond the usual. A usual
    /// gain that a full body could not use anyway is no loss when it does not come.
    #[inline]
    pub fn worth_both(&self, now: &Change, later: &Change, usual: &Change) -> f32 {
        let (usual, total) = weighted_later(later, usual);
        in_order(|k| self.part(k, now[k], usual[k], total[k]))
    }

    #[inline(always)]
    fn part(&self, k: usize, now: f32, usual: f32, total: f32) -> f32 {
        let now = lesser(now, self.lacks[k]);
        let room = self.lacks[k] - greater(now, 0.0);
        let later = lesser(total, room) - lesser(usual, room);
        now * self.needs[k] + later * self.needs_later[k]
    }

    /// What it is worth to end up looking this much better. What made others look better cannot
    /// be seen, so it counts as the same amount of everything.
    #[inline]
    pub fn worth_of_looking_better(&self, by: f32) -> f32 {
        if by == 0.0 { 0.0 } else { self.worth(&[by; 4]) }
    }
}

/// What usually comes later and all that comes later, each counting for less than what comes now.
#[inline(always)]
fn weighted_later(later: &Change, usual: &Change) -> (Change, Change) {
    let usual = usual.map(|u| u * LATER_WEIGHT);
    (usual, std::array::from_fn(|k| usual[k] + later[k] * LATER_WEIGHT))
}

#[inline(always)]
fn in_order(part: impl Fn(usize) -> f32) -> f32 {
    part(0) + part(1) + (part(2) + part(3)) + part(4)
}

type PerDeed = [f32; MAX_MODELS];

/// Kinds of thing, or situations, that can have a place at the same time. There are never more
/// than deeds, apart from a few that were only seen.
const PLACES: usize = 256;
const TABLE: usize = 512;

/// Gives every kind of thing, or every situation, a place of its own.
#[derive(Clone, Debug)]
struct Places {
    table: [(u16, u8); TABLE],
    /// Place 0 stays empty: it stands for everything that has none.
    taken: usize,
}

impl Places {
    const NONE: Self = Self { table: [(0, 0); TABLE], taken: 1 };

    #[inline]
    fn entry(&self, id: u16) -> usize {
        let mut at = (id as usize).wrapping_mul(31) % TABLE;
        while self.table[at].1 != 0 && self.table[at].0 != id {
            at = (at + 1) % TABLE;
        }
        at
    }

    #[inline]
    fn of(&self, id: u16) -> usize {
        self.table[self.entry(id)].1 as usize
    }

    fn of_or_new(&mut self, id: u16) -> usize {
        let at = self.entry(id);
        if self.table[at].1 == 0 && self.taken < PLACES {
            self.table[at] = (id, self.taken as u8);
            self.taken += 1;
        }
        self.table[at].1 as usize
    }
}

/// What every known deed is expected to bring, part by part, and what that is worth now.
#[derive(Clone, Debug)]
pub struct Scales {
    now: [PerDeed; 5],
    usual: [PerDeed; 5],
    total: [PerDeed; 5],
    worth: PerDeed,
    /// The places of the thing each deed is done to, and of the situation it is known for.
    thing: [u8; MAX_MODELS],
    situation: [u8; MAX_MODELS],
    things: Places,
    situations: Places,
    /// The best and the worst one could do with each kind of thing, 0 at least and at most.
    best_with: [f32; PLACES],
    worst_with: [f32; PLACES],
    /// The best one could do in each situation with the things that are around.
    best_in: [f32; PLACES],
}

impl Default for Scales {
    fn default() -> Self {
        let empty = [[0.0; MAX_MODELS]; 5];
        Self {
            now: empty,
            usual: empty,
            total: empty,
            worth: [0.0; MAX_MODELS],
            thing: [0; MAX_MODELS],
            situation: [0; MAX_MODELS],
            things: Places::NONE,
            situations: Places::NONE,
            best_with: [0.0; PLACES],
            worst_with: [0.0; PLACES],
            best_in: [0.0; PLACES],
        }
    }
}

impl Scales {
    /// Forgets which deed is which.
    pub fn clear(&mut self) {
        self.things = Places::NONE;
        self.situations = Places::NONE;
    }

    /// Forgets one deed and puts another in its place.
    pub fn replace(&mut self, at: usize, by: usize) {
        for part in self.now.iter_mut().chain(&mut self.usual).chain(&mut self.total) {
            part[at] = part[by];
        }
        self.thing[at] = self.thing[by];
        self.situation[at] = self.situation[by];
    }

    /// Places are not given back one by one, so now and then all deeds have to be named anew.
    pub fn is_crowded(&self) -> bool {
        self.things.taken.max(self.situations.taken) > PLACES / 2
    }

    /// Takes in what a deed is done to and the situation it is known for, 0 for any.
    pub fn name(&mut self, at: usize, thing: u16, situation: u16) {
        self.thing[at] = self.things.of_or_new(thing) as u8;
        self.situation[at] = if situation == 0 { 0 } else { self.situations.of_or_new(situation) as u8 };
    }

    /// Takes in what one deed is expected to bring at once, and later beyond the usual.
    pub fn put(&mut self, at: usize, now: &Change, later: &Change, usual: &Change) {
        let (usual, total) = weighted_later(later, usual);
        for k in 0..5 {
            self.now[k][at] = now[k];
            self.usual[k][at] = usual[k];
            self.total[k][at] = total[k];
        }
    }

    /// Weighs the first `known` deeds, given the kinds of thing around.
    pub fn weigh(&mut self, known: usize, body: &Body, around: &[u16]) {
        let Self { now, usual, total, worth, .. } = self;
        for at in 0..known.next_multiple_of(4).min(MAX_MODELS) {
            worth[at] = in_order(|k| body.part(k, now[k][at], usual[k][at], total[k][at]));
        }
        self.best_with[..self.things.taken].fill(0.0);
        self.worst_with[..self.things.taken].fill(0.0);
        self.best_in[..self.situations.taken].fill(0.0);
        // What could be done in a situation counts only for things that are really around.
        let mut possible = [0.0f32; PLACES];
        for kind in around.iter().chain(&[0]) {
            possible[self.things.of(*kind)] = 1.0;
        }
        for at in 0..known.min(MAX_MODELS) {
            let (v, thing, situation) = (self.worth[at], self.thing[at] as usize, self.situation[at] as usize);
            self.best_with[thing] = greater(self.best_with[thing], v);
            self.worst_with[thing] = lesser(self.worst_with[thing], v);
            self.best_in[situation] = greater(self.best_in[situation], v * possible[thing]);
        }
    }

    /// Takes in something else one could do with a kind of thing.
    pub fn also_with(&mut self, kind: u16, v: f32) {
        let new = self.things.taken;
        let at = self.things.of_or_new(kind);
        if at == new {
            (self.best_with[at], self.worst_with[at]) = (0.0, 0.0);
        }
        self.best_with[at] = greater(self.best_with[at], v);
        self.worst_with[at] = lesser(self.worst_with[at], v);
    }

    #[inline]
    pub fn worth(&self, at: usize) -> f32 {
        self.worth[at]
    }

    /// The best and the worst one could do with this kind of thing.
    #[inline]
    pub fn with_kind(&self, kind: u16) -> (f32, f32) {
        match self.things.of(kind) {
            0 => (0.0, 0.0),
            at => (self.best_with[at], self.worst_with[at]),
        }
    }

    /// The best one could do in this situation with what is around.
    #[inline]
    pub fn in_situation(&self, situation: u16) -> f32 {
        match self.situations.of(situation) {
            0 => 0.0,
            at => self.best_in[at],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::protocol::mix64;

    #[test]
    fn weighing_side_by_side_changes_nothing() {
        let some = |seed: u64| -> Change {
            std::array::from_fn(|k| (mix64(seed * 5 + k as u64) >> 44) as f32 / (1 << 20) as f32 - 0.5)
        };
        let mut scales = Scales::default();
        let [needs, needs_later, lacks] = [1, 2, 3].map(|n| some(n).map(f32::abs));
        let body = Body { needs, needs_later, lacks };
        let deed = |at: usize| [10, 11, 12].map(|n| some(n + 7 * at as u64));
        for at in 0..MAX_MODELS {
            let [now, later, usual] = deed(at);
            scales.put(at, &now, &later, &usual);
            scales.name(at, at as u16 % 7, at as u16 % 5);
        }
        scales.weigh(MAX_MODELS, &body, &[3, 4]);
        for at in 0..MAX_MODELS {
            let [now, later, usual] = deed(at);
            assert_eq!(scales.worth(at), body.worth_both(&now, &later, &usual));
        }
        let best = |which: &dyn Fn(usize) -> bool| {
            (0..MAX_MODELS).filter(|&at| which(at)).map(|at| scales.worth(at)).fold(0.0, f32::max)
        };
        for kind in 0..7 {
            assert_eq!(scales.with_kind(kind as u16).0, best(&|at| at % 7 == kind));
        }
        for situation in 1..5 {
            let possible = |at: usize| at % 5 == situation && [0, 3, 4].contains(&(at % 7));
            assert_eq!(scales.in_situation(situation as u16), best(&possible));
        }
        assert_eq!((scales.with_kind(99), scales.in_situation(99)), ((0.0, 0.0), 0.0));
        scales.also_with(99, 0.5);
        assert_eq!(scales.with_kind(99), (0.5, 0.0));
    }
}
