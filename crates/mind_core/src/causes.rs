//! Learning what an action really brings about: how much more often something comes about when
//! doing it than when doing anything else. What merely happened at the same time is not a cause.
//!
//! Nothing here knows what any action or any situation bit means. What each action needs before
//! it can be done at all is handed in, and every action and every bit is treated the same way.

use crate::idea::{sit, NUM_TEMPLATES};

/// What each action needs, as situation bits, indexed by action.
pub type Needs = [u64; NUM_TEMPLATES];
/// Marks an action that can never be done.
pub const NEVER: u64 = u64::MAX;

/// A tally this full is halved, so what happened long ago slowly stops counting.
const FULL: u8 = 250;
/// How many tries it takes before evidence counts for half.
const CAUTION: f32 = 3.0;
/// The longest chain of steps a mind thinks through before the goal itself.
const MAX_STEPS: usize = 4;

/// Out of the times a bit was off before an action, how often it was on afterwards.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    tried: u8,
    came: u8,
}

#[derive(Clone, Copy, Debug, Default)]
struct Sum {
    tried: u32,
    came: u32,
}

/// Everything one mind has lived about what follows from what.
#[derive(Clone, Debug)]
pub struct Causes {
    tallies: Box<[[Tally; sit::COUNT]; NUM_TEMPLATES]>,
    /// The same, over all actions together.
    overall: [Sum; sit::COUNT],
    /// By how much each action raises the chance of each bit.
    raises: Box<[[f32; sit::COUNT]; NUM_TEMPLATES]>,
    /// The bits each action raises at all.
    brings: [u64; NUM_TEMPLATES],
}

/// The best known way to reach each wanted bit from the present situation.
#[derive(Clone, Debug)]
pub struct Routes {
    chance: [f32; sit::COUNT],
    via: [u8; sit::COUNT],
}

impl Default for Causes {
    fn default() -> Self {
        Self {
            tallies: Box::new([[Tally::default(); sit::COUNT]; NUM_TEMPLATES]),
            overall: [Sum::default(); sit::COUNT],
            raises: Box::new([[0.0; sit::COUNT]; NUM_TEMPLATES]),
            brings: [0; NUM_TEMPLATES],
        }
    }
}

/// Calls `f` with the position of every set bit.
#[inline]
fn each_bit(mut bits: u64, mut f: impl FnMut(usize)) {
    while bits != 0 {
        f(bits.trailing_zeros() as usize);
        bits &= bits - 1;
    }
}

const ALL_BITS: u64 = (1 << sit::COUNT) - 1;

impl Causes {
    /// Remembers what followed one action. Bodily states are felt, not brought about on the way
    /// to something else, so only the surroundings and what is carried count.
    pub fn record(&mut self, action: usize, before: u64, after: u64) {
        each_bit(!before & sit::ENV_MASK & ALL_BITS, |b| {
            let t = &mut self.tallies[action][b];
            let sum = &mut self.overall[b];
            if t.tried == FULL {
                sum.tried -= u32::from(t.tried - t.tried / 2);
                sum.came -= u32::from(t.came - t.came / 2);
                t.tried /= 2;
                t.came /= 2;
            }
            t.tried += 1;
            sum.tried += 1;
            if after & (1 << b) != 0 {
                t.came += 1;
                sum.came += 1;
            }
            if t.came > 0 {
                self.weigh(action, b);
            }
        });
    }

    /// How much more often `b` comes about with `action` than without it. Little evidence counts
    /// for little.
    fn weigh(&mut self, action: usize, b: usize) {
        let t = self.tallies[action][b];
        let without_tried = (self.overall[b].tried - u32::from(t.tried)) as f32;
        let without_came = (self.overall[b].came - u32::from(t.came)) as f32;
        let without = (without_came + 0.5) / (without_tried + 2.0);
        let tried = f32::from(t.tried);
        let raise = if t.came == 0 {
            0.0
        } else {
            (f32::from(t.came) / tried - without) * tried / (tried + CAUTION)
        };
        self.raises[action][b] = raise.max(0.0);
        if raise > 0.0 {
            self.brings[action] |= 1 << b;
        } else {
            self.brings[action] &= !(1 << b);
        }
    }

    /// Looks at all evidence afresh, and forgets it for every action the mind no longer knows.
    pub fn reflect(&mut self, knows: impl Fn(usize) -> bool) {
        for action in 0..NUM_TEMPLATES {
            if knows(action) {
                continue;
            }
            for (t, sum) in self.tallies[action].iter_mut().zip(&mut self.overall) {
                sum.tried -= u32::from(t.tried);
                sum.came -= u32::from(t.came);
                *t = Tally::default();
            }
        }
        for action in 0..NUM_TEMPLATES {
            for b in 0..sit::COUNT {
                self.weigh(action, b);
            }
        }
    }

    /// Finds the best chain of actions toward each `wanted` bit, starting from situation `now`.
    /// A chain is worth the product of its chances, so a true long way beats a lucky short one.
    pub fn routes(&self, now: u64, wanted: u64, needs: &Needs) -> Routes {
        // Everything that could matter on the way there.
        let mut relevant = wanted & !now;
        for _ in 1..MAX_STEPS {
            let mut more = relevant;
            for a in 0..NUM_TEMPLATES {
                if self.brings[a] & relevant != 0 && needs[a] != NEVER {
                    more |= needs[a] & !now;
                }
            }
            if more == relevant {
                break;
            }
            relevant = more;
        }

        let mut r = Routes {
            chance: [0.0; sit::COUNT],
            via: [u8::MAX; sit::COUNT],
        };
        for _ in 0..MAX_STEPS {
            let so_far = r.chance;
            let mut better = false;
            for a in 0..NUM_TEMPLATES {
                let useful = self.brings[a] & relevant;
                if useful == 0 || needs[a] == NEVER {
                    continue;
                }
                let mut possible = 1.0f32;
                each_bit(needs[a] & !now, |m| possible *= so_far[m]);
                if possible <= 0.0 {
                    continue;
                }
                each_bit(useful, |b| {
                    let c = possible * self.raises[a][b];
                    if c > r.chance[b] {
                        r.chance[b] = c;
                        r.via[b] = a as u8;
                        better = true;
                    }
                });
            }
            if !better {
                break;
            }
        }
        r
    }
}

impl Routes {
    /// The chance of bringing about everything in `missing`.
    pub fn chance(&self, missing: u64) -> f32 {
        let mut c = 1.0;
        each_bit(missing, |b| c *= self.chance[b]);
        c
    }

    /// The actions that lead to `missing`, first step first. `None` if no way is known.
    pub fn steps(&self, missing: u64, now: u64, needs: &Needs) -> Option<Vec<usize>> {
        let mut steps = Vec::with_capacity(MAX_STEPS);
        let mut missing = missing & !now;
        while missing != 0 {
            let action = self.via[missing.trailing_zeros() as usize];
            if action == u8::MAX || steps.len() > MAX_STEPS {
                return None;
            }
            steps.push(usize::from(action));
            missing = needs[usize::from(action)] & !now;
        }
        steps.reverse();
        Some(steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(mut x: u64) -> u64 {
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }

    const A: usize = 3;
    const B: usize = 8;
    const C: usize = 20;
    const HERE: u64 = 1 << 10;
    const GOAL: u64 = 1 << 30;

    /// Lives `n` moments in which each action in turn brings each bit with its own chance (%).
    fn live(c: &mut Causes, n: u64, chances: &[(usize, u64, u64)]) {
        for t in 0..n {
            for &(action, bit, percent) in chances {
                let came = hash(t * 131 + action as u64 * 7 + bit) % 100 < percent;
                c.record(action, 0, if came { bit } else { 0 });
            }
        }
    }

    fn first_step(c: &Causes, needs: &Needs) -> Option<usize> {
        c.routes(0, GOAL, needs).steps(GOAL, 0, needs).map(|s| s[0])
    }

    #[test]
    fn something_that_happens_anyway_has_no_cause() {
        let mut c = Causes::default();
        live(&mut c, 200, &[(A, GOAL, 20), (B, GOAL, 20), (C, GOAL, 20)]);
        for a in [A, B, C] {
            assert!(c.raises[a][30] < 0.08, "action {a}: {}", c.raises[a][30]);
        }
    }

    #[test]
    fn a_true_long_way_beats_a_lucky_short_one() {
        // A brings HERE, and B, which needs HERE, brings the goal. C once coincided with the goal.
        let mut c = Causes::default();
        live(&mut c, 60, &[(A, HERE, 70), (B, GOAL, 70), (C, GOAL, 3)]);
        let mut needs = [0; NUM_TEMPLATES];
        needs[B] = HERE;
        let steps = c.routes(0, GOAL, &needs).steps(GOAL, 0, &needs);
        assert_eq!(steps, Some(vec![A, B]));
    }

    #[test]
    fn a_cause_that_stops_working_is_dropped() {
        let mut c = Causes::default();
        live(&mut c, 300, &[(A, GOAL, 80), (B, GOAL, 30), (C, GOAL, 0)]);
        assert_eq!(first_step(&c, &[0; NUM_TEMPLATES]), Some(A));
        live(&mut c, 400, &[(A, GOAL, 0), (B, GOAL, 30), (C, GOAL, 0)]);
        assert_eq!(first_step(&c, &[0; NUM_TEMPLATES]), Some(B));
    }

    #[test]
    fn evidence_is_forgotten_together_with_the_action() {
        let mut c = Causes::default();
        live(&mut c, 50, &[(A, GOAL, 80), (B, GOAL, 5)]);
        c.reflect(|a| a != A);
        assert_ne!(first_step(&c, &[0; NUM_TEMPLATES]), Some(A));
        let total: u32 = c.tallies.iter().map(|t| u32::from(t[30].tried)).sum();
        assert_eq!(total, c.overall[30].tried, "sums stay true");
    }

    /// First Rule: a mind plans from what it lived, never from what an action or a thing *is*.
    /// Give every action and every bit another's history and needs, and the plan changes places
    /// in exactly the same way.
    #[test]
    fn swapping_histories_swaps_plans() {
        let places: Vec<usize> = (0..sit::COUNT).filter(|b| sit::ENV_MASK & (1 << b) != 0).collect();
        for world in 0..200u64 {
            let shuffled = |n: usize, salt: u64| {
                let mut v: Vec<usize> = (0..n).collect();
                v.sort_by_key(|&i| hash(world * 997 + salt + i as u64));
                v
            };
            let other_action = shuffled(NUM_TEMPLATES, 1);
            let order = shuffled(places.len(), 5000);
            let mut other_bit: Vec<usize> = (0..sit::COUNT).collect();
            for (i, &p) in places.iter().enumerate() {
                other_bit[p] = places[order[i]];
            }
            let moved = |bits: u64| {
                let mut out = 0;
                each_bit(bits, |b| out |= 1u64 << other_bit[b]);
                out
            };

            let (mut c, mut d) = (Causes::default(), Causes::default());
            let (mut c_needs, mut d_needs) = ([0; NUM_TEMPLATES], [0; NUM_TEMPLATES]);
            for a in 0..NUM_TEMPLATES {
                let h = hash(world * 31 + a as u64);
                c_needs[a] = if h % 3 == 0 { 0 } else { 1 << places[h as usize / 3 % places.len()] };
                d_needs[other_action[a]] = moved(c_needs[a]);
            }
            for t in 0..600 {
                let h = hash(world * 100_003 + t);
                let action = h as usize % NUM_TEMPLATES;
                let before = hash(h) & hash(h + 1) & sit::ENV_MASK & ALL_BITS;
                let after = hash(h + action as u64 * 3) & hash(h + 2) & sit::ENV_MASK & ALL_BITS;
                c.record(action, before, after);
                d.record(other_action[action], moved(before), moved(after));
            }
            for goal in places.iter().map(|&b| 1u64 << b) {
                let rc = c.routes(0, goal, &c_needs);
                let rd = d.routes(0, moved(goal), &d_needs);
                assert_eq!(rc.chance(goal), rd.chance(moved(goal)));
                // Equal chances may be broken either way; otherwise the steps must correspond.
                let there = rc.steps(goal, 0, &c_needs).map(|s| s.len());
                assert_eq!(there.is_some(), rc.chance(goal) > 0.0);
                assert_eq!(there.is_some(), rd.steps(moved(goal), 0, &d_needs).is_some());
            }
        }
    }
}
