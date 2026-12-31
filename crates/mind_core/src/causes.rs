//! Learning what an action really brings about: how much more often something comes about when
//! doing it than it usually does whatever one is doing, and in which circumstances it works.
//! What merely happened at the same time is not a cause.
//!
//! Nothing here knows what any action or any situation bit means. What each action needs before
//! it can be done at all is handed in, and every action and every bit is treated the same way.

use crate::context::Z_SPLIT;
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
/// Most links one mind keeps; the weakest gives way to a new one.
const MAX_LINKS: usize = 128;
/// Circumstances are first compared after this many tries, then each time the tries double.
const FIRST_LOOK: u8 = 8;
/// How much better a circumstance must explain the outcomes before it is believed: the same bar
/// against luck as in `context`, as a likelihood ratio (z squared / 2).
const CLEARLY_BETTER: f32 = Z_SPLIT * Z_SPLIT / 2.0;

const NONE: u8 = u8::MAX;
const ALL_BITS: u64 = (1 << sit::COUNT) - 1;

/// Out of the times a bit was off before an action, how often it was on afterwards.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    tried: u8,
    came: u8,
}

impl Tally {
    #[inline]
    fn add(&mut self, came: bool) {
        self.tried += 1;
        self.came += u8::from(came);
    }

    fn halve(&mut self) {
        self.tried /= 2;
        self.came /= 2;
    }

    fn minus(self, o: Tally) -> Tally {
        Tally {
            tried: self.tried - o.tried,
            came: self.came - o.came,
        }
    }

    /// How much more often it came than `anyway`. Little evidence counts for little.
    fn raise_over(self, anyway: f32) -> f32 {
        if self.tried == 0 {
            return 0.0;
        }
        let tried = f32::from(self.tried);
        (f32::from(self.came) / tried - anyway) * tried / (tried + CAUTION)
    }

    /// Log-likelihood of these outcomes under their own average.
    fn log_likelihood(self) -> f32 {
        let n = f32::from(self.tried);
        let part = |k: f32| if k > 0.0 { k * (k / n).ln() } else { 0.0 };
        part(f32::from(self.came)) + part(n - f32::from(self.came))
    }
}

/// One action bringing about one bit.
#[derive(Clone, Copy, Debug)]
struct Link {
    action: u8,
    bit: u8,
    /// The circumstance that decides whether it works, once one is clear.
    when: u8,
    next_look: u8,
    /// By how much the action raises the chance of the bit without / with that circumstance.
    raise: [f32; 2],
}

/// The outcomes behind a link: overall, and whenever each bit was on before the action.
#[derive(Clone, Copy, Debug)]
struct Evidence {
    all: Tally,
    with: [Tally; sit::COUNT],
}

/// Everything one mind has lived about what follows from what.
#[derive(Clone, Debug)]
pub struct Causes {
    tallies: Box<[[Tally; sit::COUNT]; NUM_TEMPLATES]>,
    /// How often each bit usually comes about, whatever one is doing.
    anyway: [f32; sit::COUNT],
    /// Everything that ever followed something, with the evidence kept apart for speed.
    links: Vec<Link>,
    evidence: Vec<Evidence>,
    /// Where each action and bit is found in `links`.
    link_at: Box<[[u8; sit::COUNT]; NUM_TEMPLATES]>,
}

/// The best known way to reach each wanted bit from the present situation.
#[derive(Clone, Debug)]
pub struct Routes {
    chance: [f32; sit::COUNT],
    via: [Way; sit::COUNT],
}

/// One action, and what must be true for it to work.
#[derive(Clone, Copy, Debug)]
struct Step {
    action: u8,
    required: u64,
}

/// The last step toward a bit and, where it matters how one gets ready for it, the step before.
#[derive(Clone, Copy, Debug)]
struct Way {
    last: Step,
    before: Option<Step>,
}

impl Default for Causes {
    fn default() -> Self {
        Self {
            tallies: Box::new([[Tally::default(); sit::COUNT]; NUM_TEMPLATES]),
            anyway: [0.0; sit::COUNT],
            links: Vec::new(),
            evidence: Vec::new(),
            link_at: Box::new([[NONE; sit::COUNT]; NUM_TEMPLATES]),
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

impl Causes {
    /// Remembers what followed one action. Bodily states are felt, not brought about on the way
    /// to something else, so only the surroundings and what is carried count as outcomes. Any
    /// state can be a circumstance.
    pub fn record(&mut self, action: usize, before: u64, after: u64) {
        self.count(action, !before & sit::ENV_MASK & ALL_BITS, after, Some(before));
    }

    /// Remembers what was seen to follow someone else's action: out of what was `off`, what
    /// `came`. It says how well the action works, but not in which circumstances: what someone
    /// else's situation really was cannot be seen in full.
    pub fn record_seen(&mut self, action: usize, off: u64, came: u64) {
        self.count(action, off & sit::ENV_MASK & ALL_BITS, came, None);
    }

    fn count(&mut self, action: usize, off: u64, after: u64, lived: Option<u64>) {
        each_bit(off, |b| {
            let came = after & (1 << b) != 0;
            let t = &mut self.tallies[action][b];
            if t.tried == FULL {
                t.halve();
            }
            t.add(came);

            let mut at = self.link_at[action][b];
            if at == NONE && came {
                at = self.new_link(action, b);
            }
            if at != NONE {
                match lived {
                    Some(before) => self.add_evidence(usize::from(at), before, came),
                    None => self.weigh(usize::from(at)),
                }
            }
        });
    }

    fn new_link(&mut self, action: usize, b: usize) -> u8 {
        if self.links.len() == MAX_LINKS {
            let strongest = |l: &Link| l.raise[0].max(l.raise[1]);
            let weakest = (0..MAX_LINKS)
                .min_by(|&x, &y| strongest(&self.links[x]).total_cmp(&strongest(&self.links[y])))
                .expect("there are links");
            self.drop_link(weakest);
        }
        let at = self.links.len() as u8;
        self.links.push(Link {
            action: action as u8,
            bit: b as u8,
            when: NONE,
            next_look: FIRST_LOOK,
            raise: [0.0; 2],
        });
        self.evidence.push(Evidence {
            all: Tally::default(),
            with: [Tally::default(); sit::COUNT],
        });
        self.link_at[action][b] = at;
        at
    }

    fn drop_link(&mut self, at: usize) {
        let gone = self.links.swap_remove(at);
        self.evidence.swap_remove(at);
        self.link_at[usize::from(gone.action)][usize::from(gone.bit)] = NONE;
        if let Some(moved) = self.links.get(at) {
            self.link_at[usize::from(moved.action)][usize::from(moved.bit)] = at as u8;
        }
    }

    fn add_evidence(&mut self, at: usize, before: u64, came: bool) {
        let ev = &mut self.evidence[at];
        let link = &mut self.links[at];
        if ev.all.tried == FULL {
            ev.all.halve();
            ev.with.iter_mut().for_each(Tally::halve);
            link.next_look = FULL;
        }
        ev.all.add(came);
        each_bit(before & ALL_BITS, |c| ev.with[c].add(came));
        if ev.all.tried == link.next_look {
            link.next_look = link.next_look.saturating_mul(2).min(FULL);
            link.when = ev.deciding_circumstance();
        }
        self.weigh(at);
    }

    /// Works out how much the action of one link really raises the chance of its bit.
    fn weigh(&mut self, at: usize) {
        let link = &mut self.links[at];
        let (a, b) = (usize::from(link.action), usize::from(link.bit));
        let anyway = self.anyway[b];
        link.raise = if link.when == NONE {
            [self.tallies[a][b].raise_over(anyway); 2]
        } else {
            let ev = &self.evidence[at];
            let with = ev.with[usize::from(link.when)];
            [ev.all.minus(with).raise_over(anyway), with.raise_over(anyway)]
        };
    }

    /// Looks at all evidence afresh, and forgets it for every action the mind no longer knows.
    pub fn reflect(&mut self, knows: impl Fn(usize) -> bool) {
        for action in (0..NUM_TEMPLATES).filter(|&a| !knows(a)) {
            self.tallies[action] = [Tally::default(); sit::COUNT];
        }
        for at in (0..self.links.len()).rev() {
            if !knows(usize::from(self.links[at].action)) {
                self.drop_link(at);
            }
        }
        for b in 0..sit::COUNT {
            self.anyway[b] = self.usual_rate(b);
        }
        for at in 0..self.links.len() {
            self.weigh(at);
        }
    }

    /// How often a bit comes about with the middle one of all tried actions. An action tried only
    /// a few times is judged mostly by the average.
    fn usual_rate(&self, b: usize) -> f32 {
        let mut rates = [0.0f32; NUM_TEMPLATES];
        let mut n = 0;
        let (mut tried, mut came) = (0u32, 0u32);
        for t in self.tallies.iter().map(|t| t[b]).filter(|t| t.tried > 0) {
            tried += u32::from(t.tried);
            came += u32::from(t.came);
        }
        if came == 0 {
            return 0.0;
        }
        let average = came as f32 / tried as f32;
        for t in self.tallies.iter().map(|t| t[b]).filter(|t| t.tried > 0) {
            rates[n] = (f32::from(t.came) + average * CAUTION) / (f32::from(t.tried) + CAUTION);
            n += 1;
        }
        let middle = (n - 1) / 2;
        *rates[..n].select_nth_unstable_by(middle, f32::total_cmp).1
    }

    /// Finds the best chain of actions toward each `wanted` bit, starting from situation `now`.
    /// Each step multiplies the chance, so a true long way beats a lucky short one.
    pub fn routes(&self, now: u64, wanted: u64, needs: &Needs) -> Routes {
        let usable = |l: &Link| needs[usize::from(l.action)] != NEVER;
        let circumstance = |l: &Link| if l.when == NONE { 0 } else { 1u64 << l.when };
        // Everything that could matter on the way there.
        let mut relevant = wanted & !now;
        for _ in 1..MAX_STEPS {
            let mut more = relevant;
            for l in &self.links {
                if relevant & (1 << l.bit) != 0 && usable(l) {
                    more |= (needs[usize::from(l.action)] | circumstance(l)) & !now;
                }
            }
            if more == relevant {
                break;
            }
            relevant = more;
        }

        let mut r = Routes {
            chance: [0.0; sit::COUNT],
            via: [Way { last: Step { action: NONE, required: 0 }, before: None }; sit::COUNT],
        };
        for _ in 0..MAX_STEPS {
            let so_far = r.clone();
            let mut better = false;
            for l in &self.links {
                if relevant & (1 << l.bit) == 0 || !usable(l) {
                    continue;
                }
                let need = needs[usize::from(l.action)];
                let unless = circumstance(l) & !now;
                let mut offer = |chance: f32, required: u64, before: Option<Step>| {
                    if chance > r.chance[usize::from(l.bit)] {
                        r.chance[usize::from(l.bit)] = chance;
                        let last = Step { action: l.action, required };
                        r.via[usize::from(l.bit)] = Way { last, before };
                        better = true;
                    }
                };
                let with = need | circumstance(l);
                offer(so_far.chance(with & !now) * l.raise[1], with, None);
                if unless == 0 {
                    continue;
                }
                // It works differently without the circumstance, which getting ready may bring.
                let mixed = |brought: f32| l.raise[0] * (1.0 - brought) + l.raise[1] * brought;
                let missing = need & !now;
                let brought = 1.0 - self.avoided_on_the_way(&so_far, missing, now, l.when);
                offer(so_far.chance(missing) * mixed(brought), need, None);
                if brought > 0.0 && missing.count_ones() == 1 && l.raise[0] > l.raise[1] {
                    // So look at every way of getting ready, not only at the surest one.
                    for m in self.links.iter().filter(|m| missing == 1 << m.bit && usable(m)) {
                        let first = needs[usize::from(m.action)] | circumstance(m);
                        let ready = so_far.chance(first & !now) * m.raise[1];
                        let avoided = self.avoided(m.action, l.when)
                            * self.avoided_on_the_way(&so_far, first & !now, now, l.when);
                        let step = Step { action: m.action, required: first };
                        offer(ready * mixed(1.0 - avoided), need, Some(step));
                    }
                }
            }
            if !better {
                break;
            }
        }
        r
    }

    /// The chance that an action does not bring about bit `b`.
    #[inline]
    fn avoided(&self, action: u8, b: u8) -> f32 {
        let t = self.tallies[usize::from(action)][usize::from(b)];
        1.0 - f32::from(t.came) / (f32::from(t.tried) + CAUTION)
    }

    /// The chance that nothing done on the way to `missing` brings about bit `b`.
    fn avoided_on_the_way(&self, r: &Routes, mut missing: u64, now: u64, b: u8) -> f32 {
        let mut taken = 0u64;
        for _ in 0..MAX_STEPS {
            let mut earlier = 0;
            each_bit(missing, |m| {
                let way = r.via[m];
                if way.last.action != NONE {
                    let first = way.before.unwrap_or(way.last);
                    taken |= 1 << way.last.action | 1 << first.action;
                    earlier |= first.required & !now;
                }
            });
            missing = earlier;
        }
        let mut avoided = 1.0f32;
        each_bit(taken, |a| avoided *= self.avoided(a as u8, b));
        avoided
    }
}

impl Evidence {
    /// The circumstance that best explains when it worked and when not, if it is beyond luck.
    fn deciding_circumstance(&self) -> u8 {
        let unexplained = self.all.log_likelihood();
        let mut best = (NONE, CLEARLY_BETTER);
        for (c, &with) in self.with.iter().enumerate() {
            let without = self.all.minus(with);
            if with.tried == 0 || without.tried == 0 {
                continue;
            }
            let gain = with.log_likelihood() + without.log_likelihood() - unexplained;
            if gain > best.1 {
                best = (c as u8, gain);
            }
        }
        best.0
    }
}

impl Routes {
    /// The chance of bringing about everything in `missing`: as good as its hardest part, since
    /// one step often brings several things at once.
    pub fn chance(&self, missing: u64) -> f32 {
        let mut c = 1.0f32;
        each_bit(missing, |b| c = c.min(self.chance[b]));
        c
    }

    /// The actions that lead to `missing`, first step first. `None` if no way is known.
    pub fn steps(&self, missing: u64, now: u64, needs: &Needs) -> Option<Vec<usize>> {
        let mut steps = Vec::with_capacity(MAX_STEPS);
        let mut missing = missing & !now;
        while missing != 0 {
            // The hardest part comes first; what is still missing after it is planned again then.
            let mut hardest = missing.trailing_zeros() as usize;
            each_bit(missing, |b| {
                if self.chance[b] < self.chance[hardest] {
                    hardest = b;
                }
            });
            let way = self.via[hardest];
            if way.last.action == NONE || steps.len() > MAX_STEPS {
                return None;
            }
            for step in [Some(way.last), way.before].into_iter().flatten() {
                debug_assert!(needs[usize::from(step.action)] & !step.required == 0);
                steps.push(usize::from(step.action));
                missing = step.required & !now;
            }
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
        c.reflect(|_| true);
        for a in [A, B, C] {
            let raise = c.links[usize::from(c.link_at[a][30])].raise[0];
            assert!(raise < 0.08, "action {a}: {raise}");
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

    /// Every step of a plan is made ready by the steps before it, whatever the history.
    #[test]
    fn every_plan_leads_step_by_step_to_the_goal() {
        let mut plans = 0;
        for world in 0..40u64 {
            let mut c = Causes::default();
            let mut needs = [0; NUM_TEMPLATES];
            for (a, need) in needs.iter_mut().enumerate() {
                // A third of the actions can be done anywhere.
                if a % 3 != 0 {
                    *need = (1 << (8 + hash(world * 991 + a as u64) % 30)) & sit::ENV_MASK;
                }
            }
            for t in 0..3000u64 {
                let h = hash(world * 77_777 + t);
                let action = h as usize % NUM_TEMPLATES;
                let before = hash(h) & hash(h + 1) & ALL_BITS | needs[action];
                let brings = 1u64 << (8 + hash(action as u64 * 13 + world) % 30);
                let spoiled = before & (1 << (8 + action % 30)) != 0;
                c.record(action, before, if spoiled { before } else { before | brings });
            }
            c.reflect(|_| true);
            for b in 8..38 {
                let goal = 1u64 << b & sit::ENV_MASK;
                let r = c.routes(0, goal, &needs);
                let Some(steps) = r.steps(goal, 0, &needs) else { continue };
                if steps.is_empty() {
                    continue;
                }
                let mut have = 0u64;
                for &a in &steps {
                    assert_eq!(needs[a] & !have, 0, "world {world}, bit {b}: {steps:?}");
                    each_bit(!have & ALL_BITS, |x| {
                        if c.link_at[a][x] != NONE {
                            have |= 1 << x;
                        }
                    });
                }
                assert_ne!(have & goal, 0, "world {world}, bit {b}: {steps:?}");
                plans += 1;
            }
        }
        assert!(plans > 200, "{plans}");
    }

    /// When several actions reliably bring the same thing, each of them is a good way to get it.
    #[test]
    fn many_ways_to_the_same_thing_are_all_good_ways() {
        let mut c = Causes::default();
        let ways: Vec<(usize, u64, u64)> = (0..12).map(|a| (a, GOAL, 90)).collect();
        let others: Vec<(usize, u64, u64)> = (12..30).map(|a| (a, GOAL, 1)).collect();
        live(&mut c, 40, &ways);
        live(&mut c, 10, &others);
        c.reflect(|_| true);
        let chance = c.routes(0, GOAL, &[0; NUM_TEMPLATES]).chance(GOAL);
        assert!(chance > 0.7, "{chance}");
    }

    /// Letting go of something puts food at one's feet only if that something was food.
    #[test]
    fn a_cause_is_only_trusted_in_the_circumstances_where_it_works() {
        const HOLDING: u64 = 1 << 8;
        const HOLDING_FOOD: u64 = 1 << 9;
        let (take_stick, take_food, let_go) = (A, B, C);
        let mut c = Causes::default();
        let mut needs = [0; NUM_TEMPLATES];
        needs[let_go] = HOLDING;
        for t in 0..60 {
            // Most of what people do puts nothing in their hands.
            for other in 25..30 {
                c.record(other, 0, 0);
            }
            c.record(take_stick, 0, HOLDING);
            c.record(let_go, HOLDING, 0);
            if t % 4 == 0 {
                c.record(take_food, 0, HOLDING | HOLDING_FOOD);
                c.record(let_go, HOLDING | HOLDING_FOOD, GOAL);
            }
        }
        c.reflect(|_| true);
        let r = c.routes(0, GOAL, &needs);
        assert_eq!(r.steps(GOAL, 0, &needs), Some(vec![take_food, let_go]));
        // Holding a stick, letting go of it is no way to food; holding food, it is.
        assert!(c.routes(HOLDING | HOLDING_FOOD, GOAL, &needs).chance(GOAL) > 0.6);
        let mut only_sticks = needs;
        only_sticks[take_food] = NEVER;
        assert!(c.routes(HOLDING, GOAL, &only_sticks).chance(GOAL) < 0.05);
    }

    /// Letting go works unless one holds a stick. A plan that starts by taking a stick must see
    /// that it spoils its own next step.
    #[test]
    fn a_plan_never_counts_on_what_its_own_steps_undo() {
        const HOLDING: u64 = 1 << 8;
        const HOLDING_STICK: u64 = 1 << 13;
        let (take_stick, take_food, let_go) = (A, B, C);
        let mut c = Causes::default();
        let mut needs = [0; NUM_TEMPLATES];
        needs[let_go] = HOLDING;
        for t in 0..60 {
            for other in 25..30 {
                c.record(other, 0, 0);
            }
            c.record(take_stick, 0, HOLDING | HOLDING_STICK);
            c.record(let_go, HOLDING | HOLDING_STICK, 0);
            if t % 4 == 0 {
                c.record(take_food, 0, HOLDING);
                c.record(let_go, HOLDING, GOAL);
            }
        }
        c.reflect(|_| true);
        let r = c.routes(0, GOAL, &needs);
        assert_eq!(r.steps(GOAL, 0, &needs), Some(vec![take_food, let_go]));
        let mut only_sticks = needs;
        only_sticks[take_food] = NEVER;
        let chance = c.routes(0, GOAL, &only_sticks).chance(GOAL);
        assert!(chance < 0.05, "{chance}");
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
        for (at, l) in c.links.iter().enumerate() {
            assert_eq!(usize::from(c.link_at[usize::from(l.action)][usize::from(l.bit)]), at);
        }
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
                // Each action can bring about three bits, few enough to remember every link.
                let after = (0..3)
                    .filter(|k| h >> (40 + k) & 1 == 1)
                    .map(|k| 1u64 << places[hash(action as u64 * 5 + k) as usize % places.len()])
                    .fold(before, |s, b| s | b);
                c.record(action, before, after);
                d.record(other_action[action], moved(before), moved(after));
            }
            c.reflect(|_| true);
            d.reflect(|_| true);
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
