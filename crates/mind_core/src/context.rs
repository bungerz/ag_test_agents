//! Learning *when* an action works: a tally of lived outcomes with and without each
//! situation bit, and the test that decides whether a difference is real or luck.
//!
//! Nothing here knows what any bit means. Every bit is treated the same way.

use crate::idea::sit;

/// Two-sided normal threshold for a 5% chance of any false split over one action's whole life,
/// shared between every situation bit and every look at the evidence.
/// 0.05 / (44 bits * 8 looks) = 0.00014 -> 3.80 standard errors.
pub(crate) const Z_SPLIT: f32 = 3.80;
/// Evidence is examined when it reaches this many outcomes, then each time it doubles.
/// Eight looks reach 2,048 outcomes, more than one body's lifetime of 1,440 ticks.
const FIRST_LOOK: u32 = 16;
/// Fewer outcomes than this on either side say nothing about spread.
const MIN_SIDE: u32 = 5;
/// The smallest net change a mind counts as something happening (same bar as `observe_outcome`).
const NOTICEABLE: f32 = 0.015;

/// Net bodily value of one change in [energy, warmth, integrity, stamina, closeness].
#[inline]
pub fn net_value(d: &[f32; 5]) -> f32 {
    d[0] * 2.2 + d[1] * 1.6 + d[2] * 2.5 + d[3] * 0.35 + d[4] * 0.08
}

#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    n: u32,
    delta: [f32; 5],
    net_sq: f32,
}

impl Tally {
    #[inline]
    fn add(&mut self, delta: &[f32; 5], net: f32) {
        self.n += 1;
        self.net_sq += net * net;
        for k in 0..5 {
            self.delta[k] += delta[k];
        }
    }

    fn minus(&self, other: &Tally) -> Tally {
        let mut out = *self;
        out.n -= other.n;
        out.net_sq -= other.net_sq;
        for k in 0..5 {
            out.delta[k] -= other.delta[k];
        }
        out
    }

    fn mean_delta(&self) -> [f32; 5] {
        self.delta.map(|d| d / self.n.max(1) as f32)
    }

    /// Spread (variance) of the net outcome.
    fn net_variance(&self) -> f32 {
        let n = self.n as f32;
        let mean = net_value(&self.mean_delta());
        (self.net_sq / n - mean * mean).max(0.0) * n / (n - 1.0)
    }
}

/// How one action has turned out, overall and whenever each situation bit was set.
#[derive(Clone, Debug)]
pub struct ContextEvidence {
    total: Tally,
    with: [Tally; sit::COUNT],
    effects_with: [u32; sit::COUNT],
    effects_without: [u32; sit::COUNT],
    next_look: u32,
}

/// A situation bit that really changes how an action turns out.
#[derive(Clone, Copy, Debug)]
pub struct ContextSplit {
    pub bit: u64,
    /// Difference from the action's overall average when the bit is set / not set.
    pub shift_with: [f32; 5],
    pub shift_without: [f32; 5],
    pub effects_with: u32,
    pub effects_without: u32,
}

impl Default for ContextEvidence {
    fn default() -> Self {
        Self {
            total: Tally::default(),
            with: [Tally::default(); sit::COUNT],
            effects_with: [0; sit::COUNT],
            effects_without: [0; sit::COUNT],
            next_look: FIRST_LOOK,
        }
    }
}

impl ContextEvidence {
    pub fn record(&mut self, situation: u64, delta: &[f32; 5], effects: u32) {
        let net = net_value(delta);
        self.total.add(delta, net);
        for b in 0..sit::COUNT {
            if situation & (1 << b) != 0 {
                self.with[b].add(delta, net);
                self.effects_with[b] |= effects;
            } else {
                self.effects_without[b] |= effects;
            }
        }
    }

    /// Looks for the bit outside `known` that most clearly separates good outcomes from bad.
    /// Returns `None` until enough new evidence has arrived, or when nothing is beyond luck.
    pub fn look_for_split(&mut self, known: u64) -> Option<ContextSplit> {
        if self.total.n < self.next_look {
            return None;
        }
        self.next_look = self.total.n * 2;
        // If a bit makes no difference, both sides share the spread of all outcomes. Using that,
        // a rare situation with a short run of equal outcomes is not mistaken for certainty.
        let variance = self.total.net_variance();
        let mut best: Option<(usize, f32)> = None;
        for b in 0..sit::COUNT {
            let on = self.with[b];
            let off = self.total.minus(&on);
            if known & (1 << b) != 0 || on.n < MIN_SIDE || off.n < MIN_SIDE {
                continue;
            }
            let diff = net_value(&on.mean_delta()) - net_value(&off.mean_delta());
            let err = (variance * (1.0 / on.n as f32 + 1.0 / off.n as f32)).sqrt();
            let clear = diff.abs() > small_sample_threshold(on.n.min(off.n)) * err;
            if !clear || diff.abs() <= NOTICEABLE {
                continue;
            }
            let strength = diff.abs() / (err + 1e-6);
            if best.map(|(_, s)| strength > s).unwrap_or(true) {
                best = Some((b, strength));
            }
        }
        let (b, _) = best?;
        let overall = self.total.mean_delta();
        let shift = |t: &Tally| {
            let m = t.mean_delta();
            std::array::from_fn(|k| m[k] - overall[k])
        };
        Some(ContextSplit {
            bit: 1 << b,
            shift_with: shift(&self.with[b]),
            shift_without: shift(&self.total.minus(&self.with[b])),
            effects_with: self.effects_with[b],
            effects_without: self.effects_without[b],
        })
    }
}

/// `Z_SPLIT` widened for small samples (Cornish-Fisher expansion of Student's t),
/// using the smaller side's degrees of freedom so the test errs on the side of "luck".
fn small_sample_threshold(smaller_side: u32) -> f32 {
    let z = Z_SPLIT;
    let v = (smaller_side - 1) as f32;
    z + (z.powi(3) + z) / (4.0 * v)
        + (5.0 * z.powi(5) + 16.0 * z.powi(3) + 3.0 * z) / (96.0 * v * v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(mut x: u64) -> u64 {
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }

    /// Outcomes that ignore the situation entirely must almost never look like a real context:
    /// not when they vary smoothly, nor when wins or injuries are rare, nor when the situation is.
    #[test]
    fn pure_luck_is_rarely_mistaken_for_context() {
        // (chance of the rare outcome, its size, the usual outcome)
        let worlds = [
            ("smooth", 0.0, 0.0, 0.0),
            ("wins 30%", 0.30, 0.3, -0.006),
            ("wins 10%", 0.10, 0.3, -0.006),
            ("wins 3%", 0.03, 0.3, -0.006),
            ("hurt 5%", 0.05, -0.2, -0.006),
        ];
        let lives = 300u64;
        let mut report = Vec::new();
        for (name, chance, rare, usual) in worlds {
            let mut fooled = 0;
            for life in 0..lives {
                let mut ev = ContextEvidence::default();
                fooled += u64::from((0..600u64).any(|t| {
                    let r = hash(life * 10_007 + t * 31 + 1);
                    let u = (hash(r) >> 40) as f32 / (1u64 << 24) as f32;
                    let energy = if chance == 0.0 {
                        (u - 0.5) * 0.2
                    } else if u < chance {
                        rare
                    } else {
                        usual
                    };
                    // A third of the bits are set half of the time, a third 1/4, a third 1/8.
                    let third = (1u64 << 14) - 1;
                    let (a, b) = (hash(r ^ 5), hash(r ^ 9));
                    let situation = r & third | r & a & third << 14 | r & a & b & third << 28;
                    ev.record(situation, &[energy, 0.0, 0.0, 0.0, 0.0], 0);
                    ev.look_for_split(0).is_some()
                }));
            }
            report.push((name, fooled * 100 / lives));
        }
        assert!(report.iter().all(|(_, pct)| *pct <= 5), "fooled in % of lives: {report:?}");
    }

    #[test]
    fn small_samples_need_a_much_clearer_difference() {
        assert!(small_sample_threshold(5) > 9.0);
        assert!(small_sample_threshold(30) < 4.6);
        assert!(small_sample_threshold(10_000) < Z_SPLIT * 1.001);
    }
}
