//! What other people's deeds seem to do for them.
//!
//! All one sees of others is what they do, to what, and whether they look better or worse after
//! it. They look a little better or worse from one moment to the next whatever they do, so a deed
//! counts only as far as it differs from what usually happens to people at the time, failures
//! included, and only as far as that is more than luck. As with one's own deeds, what follows
//! over the next few moments counts too: hard work tires people before it feeds them.

use crate::v2::concepts::greater;
use crate::v2::cues::ActionKind;
use crate::v2::macro_mind::{FOLLOWS, LATER_WEIGHT, TRACE_LEN};

/// Deeds remembered. Each has a few places where it can be kept.
pub const MAX_WATCHED: usize = 128;
const PLACES: usize = 4;
/// People kept an eye on at the same time.
const MAX_PEOPLE: usize = 8;
/// Experiences that what one believed before counts for, as in every other average.
const BORN_WITH: f32 = 2.0;

/// How much better people look: at once, and over the next few moments.
const AT_ONCE: usize = 0;
const LATER: usize = 1;
const WEIGHTS: [f32; 2] = [1.0, LATER_WEIGHT];

/// A deed as one number.
type Deed = u32;
const NO_DEED: Deed = Deed::MAX;

#[inline]
fn number_of(deed: ActionKind) -> Deed {
    (deed.target_concept as u32) << 16 | (deed.verb as u32) << 8 | deed.param_bucket as u32
}

#[inline]
fn kind_in(deed: Deed) -> u16 {
    (deed >> 16) as u16
}

/// What usually happens to people whatever they do, and how far off that usually is, squared.
#[derive(Clone, Copy, Debug, Default)]
struct Usual {
    better: f32,
    luck: f32,
    seen: u32,
}

impl Usual {
    /// Returns how much better than usual this is.
    #[inline]
    fn beyond(&mut self, better: f32, slowest: f32) -> f32 {
        self.seen = self.seen.saturating_add(1);
        let rate = (1.0 / (self.seen as f32 + BORN_WITH)).max(slowest);
        let beyond = better - self.better;
        self.better += beyond * rate;
        self.luck += (beyond * beyond - self.luck) * rate;
        beyond
    }
}

/// Someone being watched, and what has followed from each of their latest deeds so far.
#[derive(Clone, Copy, Debug)]
struct Person {
    who: u64,
    last: u32,
    /// Moments they have been in view without a break.
    moments: u32,
    deeds: [Deed; TRACE_LEN],
    followed: [f32; TRACE_LEN],
}

impl Person {
    const fn new(who: u64) -> Self {
        Self { who, last: 0, moments: 0, deeds: [NO_DEED; TRACE_LEN], followed: [0.0; TRACE_LEN] }
    }
}

/// `FOLLOWS` for the deeds of a `Person` in the order they are kept in, whichever is the next to
/// be written over.
const SHARES: [[f32; TRACE_LEN]; TRACE_LEN] = {
    let mut shares = [[0.0; TRACE_LEN]; TRACE_LEN];
    let mut now = 0;
    while now < TRACE_LEN {
        let mut back = 0;
        while back < TRACE_LEN {
            shares[now][(now + TRACE_LEN - 1 - back) % TRACE_LEN] = FOLLOWS[back];
            back += 1;
        }
        now += 1;
    }
    shares
};

/// What is known of each deed stands side by side, so that all can be weighed up at once.
#[derive(Clone, Debug)]
pub struct Watching {
    deeds: [Deed; MAX_WATCHED],
    /// How much better than usual people look after it, on average, and how often that was seen.
    better: [[f32; MAX_WATCHED]; 2],
    seen: [[f32; MAX_WATCHED]; 2],
    /// Times one has done it oneself.
    own: [f32; MAX_WATCHED],
    last: [u32; MAX_WATCHED],
    /// How much one is drawn to do it as well, when one last weighed it up.
    pulls: [f32; MAX_WATCHED],
    usual: [Usual; 2],
    people: [Person; MAX_PEOPLE],
    clock: u32,
}

impl Default for Watching {
    fn default() -> Self {
        Self {
            deeds: [NO_DEED; MAX_WATCHED],
            better: [[0.0; MAX_WATCHED]; 2],
            seen: [[0.0; MAX_WATCHED]; 2],
            own: [0.0; MAX_WATCHED],
            last: [0; MAX_WATCHED],
            pulls: [0.0; MAX_WATCHED],
            usual: [Usual::default(); 2],
            people: [Person::new(0); MAX_PEOPLE],
            clock: 0,
        }
    }
}

impl Watching {
    #[inline]
    fn places(deed: Deed) -> usize {
        let mixed = (deed >> 16) * 7 + (deed >> 8 & 0xFF) * 5 + (deed & 0xFF);
        mixed as usize % (MAX_WATCHED / PLACES) * PLACES
    }

    /// Where a deed is kept. For a new one the one that was not met for the longest time makes room.
    fn place_of(&mut self, deed: Deed) -> usize {
        let first = Self::places(deed);
        let places = first..first + PLACES;
        places.clone().find(|&i| self.deeds[i] == deed).unwrap_or_else(|| {
            let oldest = places.min_by_key(|&i| self.last[i]).unwrap_or(first);
            self.forget(oldest);
            self.deeds[oldest] = deed;
            oldest
        })
    }

    fn forget(&mut self, at: usize) {
        self.deeds[at] = NO_DEED;
        for when in [AT_ONCE, LATER] {
            self.better[when][at] = 0.0;
            self.seen[when][at] = 0.0;
        }
        self.own[at] = 0.0;
        self.last[at] = 0;
        self.pulls[at] = 0.0;
    }

    pub fn a_moment_passes(&mut self) {
        self.clock = self.clock.saturating_add(1);
    }

    /// Takes in what someone in view just did, if that could be seen, and how much better they
    /// look than a moment ago.
    pub fn look(&mut self, who: u64, deed: Option<ActionKind>, better: f32, slowest: f32) {
        let deed = deed.map_or(NO_DEED, number_of);
        self.note(AT_ONCE, deed, better, slowest);
        let at = self.people.iter().position(|p| p.who == who).unwrap_or_else(|| {
            (0..MAX_PEOPLE).min_by_key(|&i| self.people[i].last).unwrap_or(0)
        });
        let p = &mut self.people[at];
        // What happened out of sight is not known, so the account starts anew.
        if p.who != who || p.last + 1 != self.clock {
            *p = Person::new(who);
        }
        p.last = self.clock;
        let now = p.moments as usize % TRACE_LEN;
        for (followed, share) in p.followed.iter_mut().zip(&SHARES[now]) {
            *followed += better * share;
        }
        let over = (p.deeds[now], p.followed[now]);
        (p.deeds[now], p.followed[now]) = (deed, 0.0);
        p.moments += 1;
        if p.moments as usize > TRACE_LEN {
            self.note(LATER, over.0, over.1, slowest);
        }
    }

    fn note(&mut self, when: usize, deed: Deed, better: f32, slowest: f32) {
        let beyond = self.usual[when].beyond(better, slowest);
        if deed == NO_DEED {
            return;
        }
        let at = self.place_of(deed);
        // Old impressions fade, so no more than so many of them count.
        let seen = (self.seen[when][at] + 1.0).min((2.0 / slowest).floor());
        self.seen[when][at] = seen;
        self.better[when][at] += (beyond - self.better[when][at]) * (1.0 / seen).max(slowest);
        self.last[at] = self.clock;
    }

    /// Takes in that one has done it oneself.
    #[inline]
    pub fn tried(&mut self, deed: ActionKind) {
        let at = self.place_of(number_of(deed));
        self.own[at] += 1.0;
        self.last[at] = self.clock.max(1);
    }

    /// How much better off than usual the deed kept here seems to make people, as far as that is
    /// more than luck. It counts for less the more one has tried it oneself.
    #[inline(always)]
    fn weigh(&self, at: usize) -> f32 {
        let mut pull = 0.0;
        for when in [AT_ONCE, LATER] {
            // So many impressions are off by this much, squared, by luck alone.
            let times = self.seen[when][at];
            let luck = self.usual[when].luck / greater(times, 1.0);
            let better = self.better[when][at];
            let squared = better * better;
            let sure = if squared > luck { 1.0 - luck / squared } else { 0.0 };
            pull += better * sure * WEIGHTS[when];
        }
        pull * BORN_WITH / (self.own[at] + BORN_WITH)
    }

    /// Weighs up every deed, to be asked about with `pull` and `done_with`.
    pub fn weigh_up(&mut self) {
        for at in 0..MAX_WATCHED {
            self.pulls[at] = self.weigh(at);
        }
    }

    /// How much one is drawn to do it as well.
    #[inline]
    pub fn pull(&self, deed: ActionKind) -> f32 {
        let deed = number_of(deed);
        let first = Self::places(deed);
        let mut pull = 0.0;
        for i in first..first + PLACES {
            if self.deeds[i] == deed {
                pull = self.pulls[i];
            }
        }
        pull
    }

    /// Everything seen done with the kinds of thing asked about: `(kind, pull)`.
    pub fn done_with<'a>(
        &'a self,
        asked: impl Fn(u16) -> bool + 'a,
    ) -> impl Iterator<Item = (u16, f32)> + 'a {
        let drawn = self.deeds.iter().zip(&self.pulls).filter(|(_, &pull)| pull != 0.0);
        drawn.map(|(&deed, &pull)| (kind_in(deed), pull)).filter(move |&(kind, _)| asked(kind))
    }

    /// Follows a merge of two kinds; of two memories of one deed, the longer one stays.
    pub fn rename_concept(&mut self, old: u16, new: u16) {
        let renamed = |deed: Deed| (new as u32) << 16 | deed & 0xFFFF;
        let of_old = |deed: Deed| deed != NO_DEED && kind_in(deed) == old;
        for i in 0..MAX_WATCHED {
            if !of_old(self.deeds[i]) {
                continue;
            }
            let deed = renamed(self.deeds[i]);
            let better = [self.better[AT_ONCE][i], self.better[LATER][i]];
            let seen = [self.seen[AT_ONCE][i], self.seen[LATER][i]];
            let (own, last) = (self.own[i], self.last[i]);
            self.forget(i);
            let at = self.place_of(deed);
            if self.seen[AT_ONCE][at] <= seen[AT_ONCE] {
                for when in [AT_ONCE, LATER] {
                    self.better[when][at] = better[when];
                    self.seen[when][at] = seen[when];
                }
                (self.own[at], self.last[at]) = (own, last);
            }
        }
        for deed in self.people.iter_mut().flat_map(|p| &mut p.deeds).filter(|d| of_old(**d)) {
            *deed = renamed(*deed);
        }
    }

    /// Deeds that look good in others and that one has never done oneself.
    pub fn only_seen(&self) -> usize {
        (0..MAX_WATCHED).filter(|&i| self.own[i] == 0.0 && self.weigh(i) > 0.0).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::protocol::mix64;

    fn deed(target_concept: u16, verb: u8) -> ActionKind {
        ActionKind { target_concept, verb, param_bucket: 0 }
    }

    fn pull(w: &Watching, deed: ActionKind) -> f32 {
        let mut w = w.clone();
        w.weigh_up();
        w.pull(deed)
    }

    fn see(w: &mut Watching, deed: ActionKind, better: f32) {
        w.a_moment_passes();
        w.look(9, Some(deed), better, 0.03);
    }

    #[test]
    fn only_what_differs_from_usual_has_a_pull() {
        let mut w = Watching::default();
        for _ in 0..200 {
            see(&mut w, deed(1, 4), 0.02);
            see(&mut w, deed(2, 4), 0.11);
            see(&mut w, deed(0, 0), 0.02);
            see(&mut w, deed(0, 1), 0.02);
        }
        assert!(pull(&w, deed(2, 4)) > 0.05);
        assert!(pull(&w, deed(1, 4)) < 0.0 && pull(&w, deed(0, 0)) < 0.0);
        assert_eq!(pull(&w, deed(3, 4)), 0.0);
        assert!({ w.weigh_up(); &w }.done_with(|k| k == 2).any(|(_, pull)| pull > 0.05));
    }

    /// People look better or worse at random, and everybody looks better in the first half of the
    /// day. Neither may make a deed look good, except now and then.
    #[test]
    fn luck_and_the_time_of_day_are_no_reason_to_copy() {
        let chance = |x: u64| (mix64(x) >> 40) as f32 / (1u64 << 24) as f32 - 0.5;
        let (mut fooled, mut rewarded) = (0, 0);
        for life in 0..300u64 {
            let mut w = Watching::default();
            for t in 0..400u64 {
                let x = life * 1_000 + t;
                let day = if t % 100 < 50 { 0.005 } else { -0.005 };
                let verb = 1 + (mix64(x + 7) % 3) as u8;
                let helps = if verb == 3 { 0.01 } else { 0.0 };
                see(&mut w, deed(1, verb), day + helps + 0.01 * chance(x));
            }
            fooled += [1, 2].iter().filter(|&&v| pull(&w, deed(1, v)) > 0.002).count();
            rewarded += usize::from(pull(&w, deed(1, 3)) > 0.002);
        }
        assert!(fooled < 30 && rewarded > 270, "fooled {fooled} of 600, rewarded {rewarded} of 300");
    }

    /// Deed 1 tires, and two moments later a meal comes. Deed 2 only tires. What happens while the
    /// other is out of sight is never counted.
    #[test]
    fn what_follows_counts_too() {
        for always_in_view in [true, false] {
            let mut w = Watching::default();
            for t in 0..400u32 {
                let verb = if t % 20 == 0 { 1 } else if t % 20 == 10 { 2 } else { 0 };
                let meal = if t % 20 == 2 { 0.3 } else { 0.0 };
                w.a_moment_passes();
                if always_in_view || t % 20 != 5 {
                    w.look(9, Some(deed(0, verb)), meal - if verb > 0 { 0.01 } else { 0.0 }, 0.03);
                }
            }
            assert!(pull(&w, deed(0, 2)) < 0.0);
            assert_eq!(pull(&w, deed(0, 1)) > 0.01, always_in_view);
        }
    }

    #[test]
    fn own_tries_soon_count_for_more() {
        let mut w = Watching::default();
        (0..9).for_each(|_| see(&mut w, deed(1, 4), 0.1));
        let before = pull(&w, deed(1, 4));
        (0..18).for_each(|_| w.tried(deed(1, 4)));
        assert!((pull(&w, deed(1, 4)) - before * 0.1).abs() < 1e-5);
    }

    #[test]
    fn merged_kinds_share_one_memory() {
        let mut w = Watching::default();
        (0..3).for_each(|_| see(&mut w, deed(1, 4), 0.1));
        for _ in 0..9 {
            see(&mut w, deed(2, 4), 0.1);
            see(&mut w, deed(2, 5), 0.1);
        }
        let longer = [pull(&w, deed(2, 4)), pull(&w, deed(2, 5))];
        w.rename_concept(2, 1);
        assert_eq!([pull(&w, deed(2, 4)), pull(&w, deed(2, 5))], [0.0, 0.0]);
        assert_eq!([pull(&w, deed(1, 4)), pull(&w, deed(1, 5))], longer);
    }
}
