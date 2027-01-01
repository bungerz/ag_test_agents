//! A separate sense for cues: sounds others make, marks they leave, and the feeling a
//! remembered person calls up. A cue never describes the body's own situation, so it cannot
//! blur what is known about that situation.
//!
//! For each action this keeps a tally of how it turned out with and without each cue. A cue
//! starts to matter only once the difference is clearly beyond luck. Nothing here knows what
//! any cue is, and every cue is treated the same way.

use crate::v2::protocol::CUE_DIM;

/// Number of distinct cues: `CUE_DIM` from the world plus two feelings about a person.
pub const CUE_COUNT: usize = CUE_DIM + 2;
/// Cue raised by acting on someone who is remembered as harmful / as helpful.
pub const CUE_DISLIKED: u32 = 1 << CUE_DIM;
pub const CUE_LIKED: u32 = 1 << (CUE_DIM + 1);
/// A cue fainter than this goes unnoticed.
const FAINTEST: f32 = 0.25;
/// Actions whose cues can be studied at the same time.
pub const MAX_CUE_ACTIONS: usize = 48;

/// Standard errors a difference must exceed. Shared between every cue and every look at the
/// evidence of one action, this leaves about a 1% chance of being fooled by luck in a whole life.
const CLEARLY: f32 = 3.80;
/// Evidence is examined at this many outcomes, then each time it has doubled.
const FIRST_LOOK: f32 = 16.0;
/// Fewer outcomes than this with or without a cue say nothing.
const MIN_SIDE: f32 = 5.0;
/// The smallest difference in overall bodily value worth knowing.
const NOTICEABLE: f32 = 0.015;
/// Evidence is halved beyond this, so a cue whose meaning changes can be relearned.
const MAX_EVIDENCE: f32 = 512.0;

/// What an action was done to, and how. The situation is left out: what a cue adds is measured
/// against what was already expected in that situation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ActionKind {
    pub target_concept: u16,
    pub verb: u8,
    pub param_bucket: u8,
}

/// Outcomes beyond expectation in [energy, warmth, integrity, stamina]. Counts are fractional
/// so that fading old evidence keeps every part in step.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    n: f32,
    sum: [f32; 4],
    net_sq: f32,
}

/// Overall bodily value, for a body that needs everything in the usual proportion.
#[inline]
fn net(delta: &[f32; 4]) -> f32 {
    delta[0] * 2.2 + delta[1] * 1.6 + delta[2] * 2.5 + delta[3] * 0.35
}

impl Tally {
    #[inline]
    fn add(&mut self, beyond: &[f32; 4], net: f32) {
        self.n += 1.0;
        for (s, d) in self.sum.iter_mut().zip(beyond) {
            *s += d;
        }
        self.net_sq += net * net;
    }

    fn minus(&self, o: &Self) -> Self {
        Self {
            n: self.n - o.n,
            sum: std::array::from_fn(|k| self.sum[k] - o.sum[k]),
            net_sq: self.net_sq - o.net_sq,
        }
    }

    fn halve(&mut self) {
        self.n *= 0.5;
        self.sum = self.sum.map(|s| s * 0.5);
        self.net_sq *= 0.5;
    }

    fn mean(&self) -> [f32; 4] {
        self.sum.map(|s| s / self.n.max(1.0))
    }

    fn variance(&self) -> f32 {
        (self.net_sq / self.n - net(&self.mean()).powi(2)).max(0.0) * self.n / (self.n - 1.0)
    }
}

/// A cue that really changes how an action turns out.
#[derive(Clone, Copy, Debug)]
struct Meaning {
    cue: u32,
    shift_with: [f32; 4],
    shift_without: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
struct Study {
    action: ActionKind,
    total: Tally,
    with: [Tally; CUE_COUNT],
    next_look: f32,
    last_used: u64,
    meaning: Option<Meaning>,
}

impl Study {
    /// Finds the cue that most clearly separates good outcomes from bad, if any does.
    fn look(&self) -> Option<Meaning> {
        // If a cue makes no difference, both sides share the spread of all outcomes. Using that,
        // a rare cue with a short run of equal outcomes is not mistaken for certainty.
        let variance = self.total.variance();
        let mut best: Option<(usize, f32)> = None;
        for (c, on) in self.with.iter().enumerate() {
            let off = self.total.minus(on);
            let smaller = on.n.min(off.n);
            if smaller < MIN_SIDE {
                continue;
            }
            let diff = (net(&on.mean()) - net(&off.mean())).abs();
            let err = (variance * (1.0 / on.n + 1.0 / off.n)).sqrt();
            if diff <= NOTICEABLE || diff <= small_sample_threshold(smaller) * err {
                continue;
            }
            let strength = diff / (err + 1e-6);
            if best.map_or(true, |(_, s)| strength > s) {
                best = Some((c, strength));
            }
        }
        best.map(|(c, _)| Meaning {
            cue: 1 << c,
            shift_with: self.with[c].mean(),
            shift_without: self.total.minus(&self.with[c]).mean(),
        })
    }
}

/// `CLEARLY` widened for small samples (Cornish-Fisher expansion of Student's t).
fn small_sample_threshold(smaller_side: f32) -> f32 {
    let z = CLEARLY;
    let v = smaller_side - 1.0;
    z + (z.powi(3) + z) / (4.0 * v)
        + (5.0 * z.powi(5) + 16.0 * z.powi(3) + 3.0 * z) / (96.0 * v * v)
}

/// Everything one mind has found out about cues.
#[derive(Clone, Debug, Default)]
pub struct CueSense {
    studies: Vec<Study>,
    clock: u64,
    /// Every cue that has come to mean something for some action.
    meaningful: u32,
}

impl CueSense {
    /// The cues strong enough to be noticed.
    #[inline]
    pub fn noticed(cues: &[f32; CUE_DIM]) -> u32 {
        cues.iter().enumerate().fold(0, |bits, (c, &v)| bits | ((v > FAINTEST) as u32) << c)
    }

    /// Notes how far an outcome was beyond what the mind expected, and which cues were there.
    pub fn record(&mut self, action: ActionKind, cues: u32, beyond: &[f32; 4]) {
        self.clock += 1;
        let at = self.studies.iter().position(|s| s.action == action).unwrap_or_else(|| {
            if self.studies.len() >= MAX_CUE_ACTIONS {
                // Forget the action that has gone unused the longest.
                let oldest =
                    (0..self.studies.len()).min_by_key(|&i| self.studies[i].last_used).unwrap();
                self.studies.swap_remove(oldest);
            }
            self.studies.push(Study {
                action,
                total: Tally::default(),
                with: [Tally::default(); CUE_COUNT],
                next_look: FIRST_LOOK,
                last_used: 0,
                meaning: None,
            });
            self.studies.len() - 1
        });
        let s = &mut self.studies[at];
        s.last_used = self.clock;
        let value = net(beyond);
        s.total.add(beyond, value);
        for (c, tally) in s.with.iter_mut().enumerate() {
            if cues & (1 << c) != 0 {
                tally.add(beyond, value);
            }
        }
        if s.total.n >= s.next_look {
            s.meaning = s.look();
            if s.total.n >= MAX_EVIDENCE {
                s.total.halve();
                s.with.iter_mut().for_each(Tally::halve);
            }
            s.next_look = s.total.n * 2.0;
            self.note_meaningful();
        }
    }

    fn note_meaningful(&mut self) {
        self.meaningful =
            self.studies.iter().filter_map(|s| s.meaning).fold(0, |all, m| all | m.cue);
    }

    /// How much better or worse than usual this action should turn out, given the cues at hand.
    #[inline]
    pub fn shift(&self, action: ActionKind, cues: u32) -> Option<[f32; 4]> {
        if self.meaningful == 0 {
            return None;
        }
        let m = self.studies.iter().find(|s| s.action == action)?.meaning?;
        Some(if cues & m.cue != 0 { m.shift_with } else { m.shift_without })
    }

    /// Read-only: bits of every cue that has come to mean something for some action.
    #[inline]
    pub fn meaningful(&self) -> u32 {
        self.meaningful
    }

    /// Follows a merge of two concepts; the better studied one keeps its evidence.
    pub fn rename_concept(&mut self, old: u16, new: u16) {
        for i in 0..self.studies.len() {
            if self.studies[i].action.target_concept == old {
                self.studies[i].action.target_concept = new;
            }
        }
        let mut i = 0;
        while i < self.studies.len() {
            let twin = (i + 1..self.studies.len())
                .find(|&j| self.studies[j].action == self.studies[i].action);
            match twin {
                Some(j) => {
                    if self.studies[j].total.n > self.studies[i].total.n {
                        self.studies.swap(i, j);
                    }
                    self.studies.swap_remove(j);
                }
                None => i += 1,
            }
        }
        self.note_meaningful();
    }

    pub fn len(&self) -> usize {
        self.studies.len()
    }

    pub fn is_empty(&self) -> bool {
        self.studies.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::protocol::mix64;

    const EAT: ActionKind = ActionKind { target_concept: 3, verb: 1, param_bucket: 0 };

    fn chance(seed: u64) -> f32 {
        (mix64(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xa5) >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Cues that have nothing to do with the outcome must almost never seem to matter,
    /// however common the cue and however rare the luck.
    #[test]
    fn luck_is_rarely_mistaken_for_meaning() {
        let worlds = [("smooth", 0.0, 0.0), ("meals 30%", 0.3, 0.3), ("meals 5%", 0.05, 0.3), ("hurt 5%", 0.05, -0.2)];
        for (name, often, size) in worlds {
            let fooled = (0..300u64)
                .filter(|life| {
                    let mut sense = CueSense::default();
                    (0..1000u64).any(|t| {
                        let u = chance(life * 100_003 + t * 4);
                        let energy = if often == 0.0 {
                            (u - 0.5) * 0.2
                        } else if u < often {
                            size * (1.0 - often)
                        } else {
                            -size * often
                        };
                        // Cue 0 is there half of the time, cue 1 a quarter, cue 2 an eighth, ...
                        let roll = chance(life * 100_003 + t * 4 + 1);
                        let cues = (0..CUE_COUNT)
                            .filter(|&c| (roll * (c + 7) as f32 * 31.0).fract() < 0.5f32.powi(c as i32 / 2 + 1))
                            .fold(0, |m, c| m | 1 << c);
                        sense.record(EAT, cues, &[energy, 0.0, 0.0, 0.0]);
                        sense.meaningful() != 0
                    })
                })
                .count();
            assert!(fooled <= 15, "{name}: fooled in {fooled} of 300 lives");
        }
    }

    #[test]
    fn a_cue_that_matters_is_found_and_can_change_its_meaning() {
        let mut sense = CueSense::default();
        let live = |sense: &mut CueSense, good: u32, from: u64, to: u64| {
            for t in from..to {
                let cues = 1 << (chance(t) * 4.0) as u32;
                let energy = if cues == good { 0.2 } else { -0.05 };
                sense.record(EAT, cues, &[energy, 0.0, 0.0, 0.0]);
            }
        };
        live(&mut sense, 1, 0, 200);
        assert_eq!(sense.meaningful(), 1);
        assert!(sense.shift(EAT, 1).unwrap()[0] > 0.1);
        assert!(sense.shift(EAT, 2).unwrap()[0] < 0.0);
        assert!(sense.shift(ActionKind { verb: 9, ..EAT }, 1).is_none());
        live(&mut sense, 2, 200, 3000);
        assert!(sense.shift(EAT, 2).unwrap()[0] > sense.shift(EAT, 1).unwrap()[0]);
    }

    #[test]
    fn memory_is_bounded_and_merged_concepts_share_one_study() {
        let mut sense = CueSense::default();
        for i in 0..500u16 {
            sense.record(ActionKind { target_concept: i, verb: 1, param_bucket: 0 }, 1, &[0.1; 4]);
            assert!(sense.len() <= MAX_CUE_ACTIONS);
        }
        let before = sense.len();
        sense.rename_concept(499, 498);
        assert_eq!(sense.len(), before - 1);
    }
}
