//! What deeds do to the things around: which kinds of thing come to lie within reach after them,
//! how often, and what the thing dealt with looked like when something came of it. Kinds and
//! traits are only numbers here; what any of them is good for is not known in here.

use crate::v2::concepts::greater;
use crate::v2::cues::ActionKind;
use crate::v2::protocol::ENTITY_FEAT_DIM;

/// Deeds remembered for bringing something, and kinds of thing remembered for coming.
pub const MAX_BRINGING: usize = 24;
pub const MAX_KINDS: usize = 24;
/// Experiences that what usually happens anyway counts for, as in every other average.
const BORN_WITH: f32 = 2.0;

type Look = [f32; ENTITY_FEAT_DIM];
/// One number for every remembered kind of thing.
type PerKind = [f32; MAX_KINDS];

/// The one trait that best tells the things that gave something from those that did not.
#[derive(Clone, Copy, Debug, Default)]
struct Sign {
    trait_idx: usize,
    /// How much likelier something comes of a thing that shows this much more of it.
    slope: f32,
}

/// One deed that has brought something at least once.
#[derive(Clone, Copy, Debug)]
struct Bringing {
    /// How often anything came of it.
    any: f32,
    /// How things looked on average, how much that varied, and how it went with something coming.
    look: Look,
    varied: Look,
    went_with: Look,
    sign: Sign,
    last_done: u64,
}

impl Bringing {
    fn note(&mut self, tries: f32, look: Option<&Look>, came: bool, slowest: f32) -> f32 {
        let rate = (1.0 / tries).max(slowest);
        let beyond = f32::from(came) - self.any;
        self.any += beyond * rate;
        let Some(look) = look else { return rate };
        for k in 0..ENTITY_FEAT_DIM {
            let off = look[k] - self.look[k];
            self.look[k] += off * rate;
            self.varied[k] = (self.varied[k] + off * off * rate) * (1.0 - rate);
            self.went_with[k] = (self.went_with[k] + off * beyond * rate) * (1.0 - rate);
        }
        self.sign = self.most_telling(tries.min(2.0 / slowest));
        rate
    }

    /// Among this many useless traits one always seems to tell something, by luck alone. Only
    /// what goes beyond that counts.
    fn most_telling(&self, tries: f32) -> Sign {
        let luck = 2.0 * (ENTITY_FEAT_DIM as f32).ln();
        let share: Look = std::array::from_fn(|k| {
            self.went_with[k] * self.went_with[k] / self.varied[k].max(1e-6)
        });
        let best = (0..ENTITY_FEAT_DIM).fold(0, |b, k| if share[k] > share[b] { k } else { b });
        // The share of all differences in what came that goes with this trait.
        let explained = (share[best] / (self.any * (1.0 - self.any)).max(1e-6)).min(0.999);
        let evidence = tries * explained / (1.0 - explained);
        let beyond_luck = (1.0 - luck / evidence.max(1e-6)).max(0.0);
        let slope = beyond_luck * self.went_with[best] / self.varied[best].max(1e-6);
        Sign { trait_idx: best, slope }
    }

    /// How likely something comes of a thing that looks like this, next to the average thing.
    #[inline]
    fn likelihood(&self, look: &Look) -> f32 {
        let Sign { trait_idx: k, slope } = self.sign;
        let chance = self.any + slope * (look[k] - self.look[k]);
        chance.clamp(0.0, 1.0) / self.any.max(1e-6)
    }
}

/// Everything one mind knows about what deeds do to the things around.
#[derive(Clone, Debug)]
pub struct Results {
    /// The kinds of thing that have come within reach (0 where there is room for another one),
    /// and how often each does whatever one does.
    kinds: [u16; MAX_KINDS],
    usually: PerKind,
    /// The deeds that have brought something, how often each was done, and what is known of it.
    deeds: Vec<ActionKind>,
    tries: Vec<f32>,
    bringing: Vec<Bringing>,
    /// For each of these deeds, how often each kind came after it.
    often: Vec<PerKind>,
    /// What each deed brings was worth when last judged, and quick tests for whether a deed, or
    /// anything done to a kind of thing, is among those worth something.
    worth: [f32; MAX_BRINGING],
    worthwhile: u64,
    worthwhile_kinds: u64,
    clock: u64,
}

impl Default for Results {
    fn default() -> Self {
        Self {
            kinds: [0; MAX_KINDS],
            usually: [0.0; MAX_KINDS],
            deeds: Vec::new(),
            tries: Vec::new(),
            bringing: Vec::new(),
            often: Vec::new(),
            worth: [0.0; MAX_BRINGING],
            worthwhile: 0,
            worthwhile_kinds: 0,
            clock: 0,
        }
    }
}

#[inline]
fn bit(deed: ActionKind) -> u64 {
    1 << ((deed.target_concept as u32 * 5 + deed.verb as u32 * 11 + deed.param_bucket as u32) & 63)
}

#[inline]
fn kind_bit(kind: u16) -> u64 {
    1 << (kind & 63)
}

#[inline]
fn towards(often: &mut PerKind, came: &PerKind, rate: f32) {
    for (o, c) in often.iter_mut().zip(came) {
        *o += (c - *o) * rate;
    }
}

impl Results {
    /// Notes what came within reach (kinds, never 0) after a deed done `tries` times by now, on
    /// a thing that looked like `look`.
    pub fn note(
        &mut self,
        deed: ActionKind,
        tries: u32,
        look: Option<&Look>,
        came: &[u16],
        slowest: f32,
    ) {
        self.clock += 1;
        let mut came_here = [0.0; MAX_KINDS];
        for &kind in came {
            came_here[self.place_of(kind)] = 1.0;
        }
        towards(&mut self.usually, &came_here, (1.0 / self.clock as f32).max(slowest));
        let at = match self.deeds.iter().position(|d| *d == deed) {
            Some(at) => at,
            None if came.is_empty() => return,
            None => self.remember(deed, tries.saturating_sub(1), look),
        };
        self.bringing[at].last_done = self.clock;
        self.tries[at] += 1.0;
        let rate = self.bringing[at].note(self.tries[at], look, !came.is_empty(), slowest);
        towards(&mut self.often[at], &came_here, rate);
    }

    /// A new deed that brought something. Until now nothing ever came of it.
    fn remember(&mut self, deed: ActionKind, tries: u32, look: Option<&Look>) -> usize {
        if self.bringing.len() >= MAX_BRINGING {
            let oldest = (0..self.bringing.len()).min_by_key(|&i| self.bringing[i].last_done);
            self.forget(oldest.unwrap_or(0));
        }
        self.deeds.push(deed);
        self.tries.push(tries as f32);
        self.bringing.push(Bringing {
            any: 0.0,
            look: look.copied().unwrap_or([0.0; ENTITY_FEAT_DIM]),
            varied: [0.0; ENTITY_FEAT_DIM],
            went_with: [0.0; ENTITY_FEAT_DIM],
            sign: Sign::default(),
            last_done: 0,
        });
        self.often.push([0.0; MAX_KINDS]);
        self.worth[self.bringing.len() - 1] = 0.0;
        self.bringing.len() - 1
    }

    fn forget(&mut self, at: usize) {
        self.deeds.swap_remove(at);
        self.tries.swap_remove(at);
        self.bringing.swap_remove(at);
        self.often.swap_remove(at);
        self.worth[at] = self.worth[self.bringing.len()];
    }

    /// Where a kind is kept. The kind that comes least makes room for a new one.
    fn place_of(&mut self, kind: u16) -> usize {
        if let Some(at) = self.kinds.iter().position(|&k| k == kind) {
            return at;
        }
        let rarest = |&a: &usize, &b: &usize| self.usually[a].total_cmp(&self.usually[b]);
        let free = self.kinds.iter().position(|&k| k == 0);
        let at = free.or_else(|| (0..MAX_KINDS).min_by(rarest)).unwrap_or(0);
        self.kinds[at] = kind;
        self.usually[at] = 0.0;
        self.often.iter_mut().for_each(|o| o[at] = 0.0);
        at
    }

    /// Judges anew what every deed brings, given what the best deed `at_once` with each kind of
    /// thing is worth. What a thing brings in turn counts as it was judged the last time, so a
    /// chain of deeds is thought through one step further every time.
    pub fn judge(&mut self, next_step: f32, at_once: impl Fn(u16) -> f32) {
        let mut good_for = [0.0; MAX_KINDS];
        for (good, &kind) in good_for.iter_mut().zip(&self.kinds).filter(|(_, k)| **k != 0) {
            *good = at_once(kind);
            if self.worthwhile_kinds & kind_bit(kind) != 0 {
                for (deed, worth) in self.deeds.iter().zip(&self.worth) {
                    if deed.target_concept == kind {
                        *good = good.max(worth * next_step);
                    }
                }
            }
        }
        (self.worthwhile, self.worthwhile_kinds) = (0, 0);
        for (i, (&deed, often)) in self.deeds.iter().zip(&self.often).enumerate() {
            let mut brings = [0.0f32; 4];
            for k in (0..MAX_KINDS).step_by(4) {
                for (lane, sum) in brings.iter_mut().enumerate() {
                    let beyond_usual = often[k + lane] - self.usually[k + lane];
                    *sum += greater(beyond_usual, 0.0) * good_for[k + lane];
                }
            }
            let tries = self.tries[i];
            self.worth[i] = brings.iter().sum::<f32>() * tries / (tries + BORN_WITH);
            if self.worth[i] > 0.0 {
                self.worthwhile |= bit(deed);
                self.worthwhile_kinds |= kind_bit(deed.target_concept);
            }
        }
    }

    /// What this deed brings is worth, done to a thing that looks like this.
    #[inline]
    pub fn worth(&self, deed: ActionKind, look: Option<&Look>) -> f32 {
        if self.worthwhile & bit(deed) == 0 {
            return 0.0;
        }
        let Some(at) = self.deeds.iter().position(|d| *d == deed) else { return 0.0 };
        self.worth[at] * look.map_or(1.0, |l| self.bringing[at].likelihood(l))
    }

    /// The most that anything done to a thing of this kind and this look brings.
    #[inline]
    pub fn best_with(&self, kind: u16, look: &Look) -> f32 {
        if self.worthwhile_kinds & kind_bit(kind) == 0 {
            return 0.0;
        }
        let with = (0..self.len()).filter(|&i| self.deeds[i].target_concept == kind);
        with.filter(|&i| self.worth[i] > 0.0)
            .map(|i| self.worth[i] * self.bringing[i].likelihood(look))
            .fold(0.0, f32::max)
    }

    /// Follows a merge of two kinds; of two memories of one deed, the longer one stays.
    pub fn rename_concept(&mut self, old: u16, new: u16) {
        if let Some(from) = self.kinds.iter().position(|&k| k == old) {
            self.kinds[from] = 0;
            let to = self.kinds.iter().position(|&k| k == new).unwrap_or(from);
            self.kinds[to] = new;
            if to != from {
                for o in self.often.iter_mut().chain([&mut self.usually]) {
                    o[to] = (o[to] + o[from]).min(1.0);
                    o[from] = 0.0;
                }
            }
        }
        for deed in self.deeds.iter_mut().filter(|d| d.target_concept == old) {
            deed.target_concept = new;
        }
        let mut i = 0;
        while i < self.bringing.len() {
            match (i + 1..self.len()).find(|&j| self.deeds[j] == self.deeds[i]) {
                Some(j) => {
                    if self.tries[j] > self.tries[i] {
                        self.tries.swap(i, j);
                        self.bringing.swap(i, j);
                        self.often.swap(i, j);
                    }
                    self.forget(j);
                }
                None => i += 1,
            }
        }
        (self.worthwhile, self.worthwhile_kinds) = (0, 0);
    }

    /// The kinds of thing (0 for none) whose worth matters for judging.
    pub fn kinds(&self) -> &[u16] {
        if self.is_empty() { &[] } else { &self.kinds }
    }

    pub fn len(&self) -> usize {
        self.bringing.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bringing.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::protocol::mix64;

    const STRIKE: ActionKind = ActionKind { target_concept: 3, verb: 8, param_bucket: 0 };
    const WALK: ActionKind = ActionKind { target_concept: 0, verb: 1, param_bucket: 0 };

    fn chance(seed: u64) -> f32 {
        (mix64(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xa5) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn look(seed: u64) -> Look {
        std::array::from_fn(|k| chance(seed * 31 + k as u64 + 1))
    }

    /// Worth of striking, when kind 5 is worth 1 and nothing else is worth anything.
    fn worth_of_striking(r: &mut Results, look: Option<&Look>) -> f32 {
        r.judge(0.68, |kind| f32::from(kind == 5));
        r.worth(STRIKE, look)
    }

    #[test]
    fn only_what_comes_more_often_than_usual_is_a_result() {
        for (always_there, expected) in [(false, 0.6..1.0), (true, 0.0..0.1)] {
            let mut r = Results::default();
            for t in 0..400u32 {
                let strikes = t % 5 == 0;
                let came: &[u16] = if strikes || always_there { &[5] } else { &[] };
                let deed = if strikes { STRIKE } else { WALK };
                r.note(deed, t / 5 + 1, strikes.then_some(&look(t as u64)), came, 0.03);
            }
            let worth = worth_of_striking(&mut r, None);
            assert!(expected.contains(&worth), "always there: {always_there}, worth {worth}");
        }
    }

    /// The trait that decides is found within a few tries; useless traits hardly ever count.
    #[test]
    fn the_look_that_goes_with_a_result_is_noticed_and_luck_is_not() {
        let (mut found, mut fooled) = (0, 0);
        for life in 0..300u64 {
            for decides in [true, false] {
                let mut r = Results::default();
                for t in 0..24u64 {
                    let l = look(life * 1000 + t);
                    let comes = if decides { l[7] > 0.4 } else { chance(life * 77 + t) > 0.4 };
                    let came: &[u16] = if comes { &[5] } else { &[] };
                    r.note(STRIKE, t as u32 + 1, Some(&l), came, 0.03);
                    r.note(WALK, t as u32 + 1, None, &[], 0.03);
                }
                let (mut rich, mut poor) = (look(life), look(life));
                (rich[7], poor[7]) = (0.95, 0.05);
                let [a, b] = [rich, poor].map(|l| worth_of_striking(&mut r, Some(&l)));
                if decides {
                    found += u32::from(a > 2.0 * b);
                } else {
                    fooled += u32::from(a > 2.0 * b || b > 2.0 * a);
                }
            }
        }
        assert!(found > 270, "found in {found} of 300 lives");
        assert!(fooled < 15, "fooled in {fooled} of 300 lives");
    }

    /// Striking the shell bares the kernel, which has to be struck again before it can be used.
    #[test]
    fn a_chain_of_deeds_is_thought_through_step_by_step() {
        let mut r = Results::default();
        let bare = ActionKind { target_concept: 4, ..STRIKE };
        for t in 1..60u32 {
            r.note(STRIKE, t, Some(&look(1)), &[4], 0.03);
            r.note(bare, t, Some(&look(2)), &[5], 0.03);
            (0..4).for_each(|_| r.note(WALK, t, None, &[], 0.03));
        }
        assert_eq!(r.worth(STRIKE, None), 0.0);
        let first = worth_of_striking(&mut r, None);
        let second = worth_of_striking(&mut r, None);
        assert!(first < 0.1 && second > 0.3, "first {first}, then {second}");
    }

    #[test]
    fn memory_is_bounded_and_merged_kinds_share_one_memory() {
        let mut r = Results::default();
        for i in 1..500u16 {
            r.note(ActionKind { target_concept: i, ..STRIKE }, 1, None, &[i], 0.03);
            assert!(r.len() <= MAX_BRINGING);
        }
        let before = r.len();
        r.rename_concept(499, 498);
        assert_eq!(r.len(), before - 1);
    }
}
