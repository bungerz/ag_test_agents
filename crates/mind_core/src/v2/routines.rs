//! Skills of several steps.
//!
//! When something good happens, the last few steps that led there are kept as a candidate. Only
//! what paid off again can be used as a skill. Starting one takes a thought, carrying on does not.
//!
//! A skill promises what comes of setting out to do it, tries that led nowhere included, against
//! what usually happens in the same time. That the same steps now and then happen to follow each
//! other and end well says little: one never notices how often they began and did not go on. So
//! that only counts until one has tried it on purpose.
//!
//! Nothing here knows what any action is or which steps belong together.

use crate::v2::cues::ActionKind;

pub const MAX_ROUTINES: usize = 32;
pub const MAX_STEPS: usize = 4;
/// Overall bodily gain in one tick, beyond the usual, that makes one look back at how one got there.
const PAYOFF: f32 = 0.15;
/// An average result below this is no better than what comes anyway.
const WORTHLESS: f32 = 0.03;
/// What lies one step ahead counts this much, as in any other imagined future.
const LATER: f32 = 0.68;
/// A routine in use keeps adapting at least this fast.
const SLOWEST: f32 = 0.08;
/// Experiences that what one believed before counts for, as in every other average.
const BORN_WITH: u32 = 2;
const FADE: f32 = 0.015;
const FORGOTTEN: f32 = 0.02;

/// Overall bodily value, for a body that needs everything in the usual proportion.
#[inline]
pub fn overall(delta: &[f32; 4]) -> f32 {
    delta[0] * 2.2 + delta[1] * 1.6 + delta[2] * 2.5 + delta[3] * 0.35
}

/// One action kept up for some time. Repeating it, such as walking closer, is still one step.
#[derive(Clone, Copy, Debug, Default)]
struct Deed {
    kind: ActionKind,
    ticks: f32,
    /// What it brought, beyond what usually happens in that time.
    beyond: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
struct Routine {
    steps: [ActionKind; MAX_STEPS],
    len: usize,
    /// How long each step usually takes.
    ticks: [f32; MAX_STEPS],
    /// Average of everything that came of it, beyond what usually happens in that time.
    result: [f32; 4],
    /// How far its result usually is from what was expected of it.
    doubt: f32,
    /// Times it happened since it was first noticed, and how often it paid off.
    tried: u32,
    paid: u32,
    /// Whether one has set out to do it yet.
    on_purpose: bool,
    freshness: f32,
}

impl Routine {
    fn is(&self, deeds: &[Deed]) -> bool {
        self.len == deeds.len() && self.steps.iter().zip(deeds).all(|(s, d)| *s == d.kind)
    }

    fn judge(&mut self, deeds: &[Deed], paid: bool) {
        self.tried = self.tried.saturating_add(1);
        self.paid = self.paid.saturating_add(paid as u32);
        let rate = (1.0 / self.tried as f32).max(SLOWEST);
        let came: [f32; 4] = std::array::from_fn(|k| deeds.iter().map(|d| d.beyond[k]).sum());
        let wrong: [f32; 4] = std::array::from_fn(|k| (came[k] - self.result[k]).abs());
        self.doubt += (overall(&wrong).min(1.0) - self.doubt) * 0.28;
        for (r, c) in self.result.iter_mut().zip(&came) {
            *r += (c - *r) * rate;
        }
        if paid && deeds.iter().all(|d| d.ticks > 0.0) {
            for (t, d) in self.ticks.iter_mut().zip(deeds) {
                *t += (d.ticks - *t) * rate;
            }
        }
        // Every try that leaves it worthless brings it closer to being forgotten.
        let change = if overall(&self.result) > WORTHLESS { 0.2 } else { -0.1 };
        self.freshness = (self.freshness + change).min(1.0);
    }

    /// Paid off again after it was first noticed, and is still worth doing.
    #[inline]
    fn proven(&self) -> bool {
        self.paid > 0 && overall(&self.result) > WORTHLESS
    }

    /// Unproven candidates go first, then whatever has faded most.
    fn worth_keeping(&self) -> f32 {
        self.freshness + self.proven() as u32 as f32
    }
}

/// A skill being carried out.
#[derive(Clone, Copy, Debug)]
struct Running {
    routine: Routine,
    at: usize,
    /// Ticks spent on the current step so far.
    ticks: f32,
    done: [Deed; MAX_STEPS],
}

#[derive(Clone, Debug, Default)]
pub struct Routines {
    known: Vec<Routine>,
    /// The latest deeds since something last paid off, oldest first.
    recent: Vec<Deed>,
    /// What usually happens to the body in one tick.
    usual: [f32; 4],
    ticks_seen: u32,
    running: Option<Running>,
}

impl Routines {
    /// Skills that can be started: `(number, first step, result, times tried, doubt)`.
    /// The result is held back while there is little evidence, counts less the more steps it
    /// takes to get there, and covers one usual tick, so that it compares with a single action.
    pub fn ready(&self) -> impl Iterator<Item = (usize, ActionKind, [f32; 4], u32, f32)> + '_ {
        self.known.iter().enumerate().filter(|(_, r)| r.proven()).map(|(i, r)| {
            let trust = r.tried as f32 / (r.tried as f32 + 2.0);
            let worth = trust * LATER.powi(r.len as i32 - 1);
            let result = std::array::from_fn(|k| r.result[k] * worth + self.usual[k]);
            (i, r.steps[0], result, r.tried, r.doubt)
        })
    }

    pub fn ready_count(&self) -> usize {
        self.known.iter().filter(|r| r.proven()).count()
    }

    pub fn len(&self) -> usize {
        self.known.len()
    }

    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }

    pub fn start(&mut self, number: usize) {
        self.running = Some(Running {
            routine: self.known[number],
            at: 0,
            ticks: 0.0,
            done: [Deed::default(); MAX_STEPS],
        });
    }

    /// What the skill being carried out is expected to bring, if there is one.
    pub fn expected(&self) -> Option<[f32; 4]> {
        self.running.map(|r| r.routine.result)
    }

    /// The next thing to do in the skill being carried out: the next step as soon as it is
    /// possible, else more of the same, but not forever. `possible` finds an option for a step.
    /// The skill is broken off where its next step is not `fine` here and now.
    pub fn carry_on<T>(
        &mut self,
        possible: impl Fn(ActionKind) -> Option<T>,
        fine: impl Fn(&T) -> bool,
    ) -> Option<T> {
        let run = self.running.as_mut()?;
        let next = if run.at + 1 < run.routine.len && run.ticks > 0.0 {
            possible(run.routine.steps[run.at + 1])
        } else {
            None
        };
        let goes_on = next.is_some();
        let patience = run.routine.ticks[run.at] * 2.0 + 1.0;
        let choice = match next {
            None if run.ticks < patience => possible(run.routine.steps[run.at]),
            next => next,
        };
        let Some(choice) = choice.filter(fine) else {
            self.break_off();
            return None;
        };
        if goes_on {
            run.at += 1;
            run.ticks = 0.0;
        }
        Some(choice)
    }

    /// Stops the skill being carried out. What it brought so far counts as its result.
    pub fn break_off(&mut self) {
        self.judge_running(false);
    }

    /// Takes in what one tick of `kind` brought to the body.
    pub fn live_through(&mut self, kind: ActionKind, delta: &[f32; 4]) {
        let beyond: [f32; 4] = std::array::from_fn(|k| delta[k] - self.usual[k]);
        self.ticks_seen = self.ticks_seen.saturating_add(1);
        let rate = (1.0 / self.ticks_seen as f32).max(0.01);
        for (u, b) in self.usual.iter_mut().zip(&beyond) {
            *u += b * rate;
        }

        if let Some(run) = &mut self.running {
            run.ticks += 1.0;
            add(&mut run.done[run.at], kind, &beyond);
        }
        match self.recent.last_mut().filter(|d| d.kind == kind) {
            Some(deed) => add(deed, kind, &beyond),
            None => {
                // The step before is over and nothing came of it.
                self.judge_recent(false);
                if self.recent.len() == MAX_STEPS {
                    self.recent.remove(0);
                }
                self.recent.push(Deed { kind, ticks: 1.0, beyond });
            }
        }
        if overall(&beyond) > PAYOFF {
            self.judge_running(true);
            self.judge_recent(true);
            self.notice_recent();
            self.recent.clear();
        }
    }

    /// Judges every known routine that the latest deeds amount to, unless one knows by now what
    /// comes of doing it on purpose.
    fn judge_recent(&mut self, paid: bool) {
        for len in 2..=self.recent.len() {
            let deeds = &self.recent[self.recent.len() - len..];
            if let Some(r) = self.known.iter_mut().find(|r| r.is(deeds)) {
                if !r.on_purpose {
                    r.judge(deeds, paid);
                }
            }
        }
    }

    /// Judges the skill that was being carried out by all it brought.
    fn judge_running(&mut self, paid: bool) {
        let Some(run) = self.running.take() else { return };
        let of_it = |r: &&mut Routine| r.len == run.routine.len && r.steps == run.routine.steps;
        if let Some(r) = self.known.iter_mut().find(of_it) {
            if !r.on_purpose {
                r.on_purpose = true;
                r.tried = r.tried.min(BORN_WITH);
            }
            r.judge(&run.done[..r.len], paid);
        }
    }

    /// Keeps the latest deeds as candidates. That they paid off this once is no evidence yet.
    fn notice_recent(&mut self) {
        for len in 2..=self.recent.len() {
            let deeds = &self.recent[self.recent.len() - len..];
            if self.known.iter().any(|r| r.is(deeds)) {
                continue;
            }
            if self.known.len() == MAX_ROUTINES {
                let weakest = (0..MAX_ROUTINES)
                    .min_by(|&a, &b| {
                        let of = |i: usize| self.known[i].worth_keeping();
                        of(a).total_cmp(&of(b))
                    })
                    .unwrap();
                self.known.swap_remove(weakest);
            }
            let mut routine = Routine {
                steps: [ActionKind::default(); MAX_STEPS],
                len,
                ticks: [0.0; MAX_STEPS],
                result: [0.0; 4],
                doubt: 0.45,
                tried: 0,
                paid: 0,
                on_purpose: false,
                freshness: 0.5,
            };
            for (i, d) in deeds.iter().enumerate() {
                routine.steps[i] = d.kind;
                routine.ticks[i] = d.ticks;
            }
            self.known.push(routine);
        }
    }

    /// Unused skills fade away.
    pub fn fade(&mut self) -> usize {
        let before = self.known.len();
        self.known.retain_mut(|r| {
            r.freshness -= FADE;
            r.freshness > FORGOTTEN
        });
        before - self.known.len()
    }

    /// Follows a merge of two concepts. Routines that become the same keep the better evidence;
    /// one whose neighbouring steps become the same no longer describes a sequence.
    pub fn rename_concept(&mut self, old: u16, new: u16) {
        let rename = |kind: &mut ActionKind| {
            if kind.target_concept == old {
                kind.target_concept = new;
            }
        };
        self.recent.iter_mut().for_each(|d| rename(&mut d.kind));
        if let Some(run) = &mut self.running {
            run.routine.steps.iter_mut().for_each(rename);
        }
        for r in &mut self.known {
            r.steps.iter_mut().for_each(rename);
        }
        self.known.retain(|r| r.steps[..r.len].windows(2).all(|w| w[0] != w[1]));
        let mut i = 0;
        while i < self.known.len() {
            let r = self.known[i];
            match (i + 1..self.known.len())
                .find(|&j| self.known[j].len == r.len && self.known[j].steps == r.steps)
            {
                Some(j) => {
                    if self.known[j].tried > r.tried {
                        self.known.swap(i, j);
                    }
                    self.known.swap_remove(j);
                }
                None => i += 1,
            }
        }
    }
}

#[inline]
fn add(deed: &mut Deed, kind: ActionKind, beyond: &[f32; 4]) {
    deed.kind = kind;
    deed.ticks += 1.0;
    for (sum, b) in deed.beyond.iter_mut().zip(beyond) {
        *sum += b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::protocol::mix64;

    fn act(verb: u8) -> ActionKind {
        ActionKind { target_concept: 0, verb, param_bucket: 0 }
    }

    fn live(r: &mut Routines, verbs: &[u8], last_brings: f32) {
        for (i, &v) in verbs.iter().enumerate() {
            let energy = if i + 1 == verbs.len() { last_brings } else { 0.0 };
            r.live_through(act(v), &[energy, 0.0, 0.0, 0.0]);
        }
    }

    fn result_of(r: &Routines, steps: &[u8]) -> Option<(f32, u32, u32)> {
        let found = r.known.iter().find(|x| {
            x.len == steps.len() && x.steps.iter().zip(steps).all(|(a, &b)| *a == act(b))
        })?;
        Some((overall(&found.result), found.tried, found.paid))
    }

    /// Once is luck: only what paid off again can be used. Repeating a step is still one step.
    #[test]
    fn a_sequence_is_ready_only_after_it_paid_off_again() {
        let mut r = Routines::default();
        live(&mut r, &[9; 200], 0.0);
        live(&mut r, &[9, 1, 1, 1, 2], 0.3);
        // Two or three steps back: 1 then 2, and 9 then 1 then 2.
        assert_eq!((r.len(), r.ready_count()), (2, 0));
        live(&mut r, &[1, 1, 1, 1, 1, 2], 0.3);
        assert_eq!((r.len(), r.ready_count()), (2, 1));
        r.start(0);
        assert_eq!(r.carry_on(Some, |_| true), Some(act(1)));
        r.live_through(act(1), &[0.0; 4]);
        // The next step is taken as soon as it is possible, and not before.
        assert_eq!(r.carry_on(|k| (k != act(2)).then_some(k), |_| true), Some(act(1)));
        r.live_through(act(1), &[0.0; 4]);
        assert_eq!(r.carry_on(Some, |_| true), Some(act(2)));
        r.start(0);
        r.carry_on(Some, |_| true);
        r.live_through(act(1), &[0.0; 4]);
        assert_eq!(r.carry_on(Some, |k| *k != act(2)), None);
        assert!(r.expected().is_none(), "not fine here: broken off");
    }

    /// Failures count, whether the sequence ran to its end or was broken off.
    #[test]
    fn a_routine_is_judged_by_everything_that_came_of_it() {
        let mut r = Routines::default();
        for _ in 0..3 {
            live(&mut r, &[1, 2, 3], 0.3);
        }
        let (good, tried, paid) = result_of(&r, &[1, 2, 3]).unwrap();
        assert_eq!((tried, paid), (2, 2));
        for _ in 0..3 {
            live(&mut r, &[1, 2, 3, 5], 0.0);
        }
        let (worse, tried, paid) = result_of(&r, &[1, 2, 3]).unwrap();
        assert_eq!((tried, paid), (5, 2));
        assert!(worse < good * 0.6, "{worse} after {good}");

        let number = r.known.iter().position(|x| x.len == 3 && x.steps[0] == act(1)).unwrap();
        r.start(number);
        r.carry_on(Some, |_| true).unwrap();
        r.live_through(act(1), &[0.0, 0.0, -0.2, 0.0]);
        r.break_off();
        let (broken, tried, paid) = result_of(&r, &[1, 2, 3]).unwrap();
        assert_eq!((tried, paid), (BORN_WITH + 1, 2));
        assert!(broken < worse);
    }

    /// 1 then 2 brings a meal whenever 2 is possible after 1, and by chance that is seen often.
    /// But one who sets out to do it mostly finds that 2 is not possible, and 1 is hard work.
    #[test]
    fn a_skill_promises_what_comes_of_setting_out_to_do_it() {
        for possible_every in [1, 10] {
            let mut r = Routines::default();
            let (mut set_out, mut came) = (0.0, 0.0);
            let mut promise = 0.0;
            for round in 0..400u32 {
                live(&mut r, &[9, 9, 9, 9, 1, 2], 0.3);
                live(&mut r, &[9; 6], 0.0);
                let Some((number, ..)) = r.ready().find(|(_, first, ..)| *first == act(1)) else {
                    continue;
                };
                promise = overall(&r.known[number].result);
                r.start(number);
                let can = |k: ActionKind| (k != act(2) || round % possible_every == 0).then_some(k);
                while let Some(step) = r.carry_on(can, |_| true) {
                    let brings = if step == act(2) { 0.3 } else { -0.05 };
                    came += overall(&[brings, 0.0, 0.0, 0.0]);
                    r.live_through(step, &[brings, 0.0, 0.0, 0.0]);
                }
                set_out += 1.0;
            }
            if possible_every == 1 {
                assert!(set_out > 300.0 && promise > 0.3, "{set_out} times, promise {promise}");
            } else {
                assert!(set_out < 40.0, "set out {set_out} times, for {} each", came / set_out);
            }
        }
    }

    /// Where meals come by luck, hardly any sequence ever looks like a skill.
    #[test]
    fn luck_makes_no_skill() {
        let mut r = Routines::default();
        let (mut ready, mut claimed) = (0.0, 0.0);
        for t in 0..20_000u64 {
            let roll = mix64(t.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x17);
            let meal = (roll >> 32) % 5 == 0;
            r.live_through(act((roll % 3) as u8), &[if meal { 0.3 } else { 0.0 }, 0.0, 0.0, 0.0]);
            for (_, _, result, ..) in r.ready() {
                ready += 1.0;
                claimed += overall(&std::array::from_fn(|k| result[k] - r.usual[k]));
            }
        }
        let (ready, claimed) = (ready / 20_000.0, claimed / f32::max(ready, 1.0));
        assert!(ready < 3.0, "on average {ready:.1} lucky skills were ready");
        assert!(claimed < 0.1, "a meal is worth 0.66, lucky skills claim {claimed:.2}");
    }

    /// The same gain is worth less when it takes more steps, as in any other imagined future.
    #[test]
    fn a_longer_way_to_the_same_gain_is_worth_less() {
        let mut r = Routines::default();
        live(&mut r, &[9; 400], 0.0);
        for _ in 0..4 {
            live(&mut r, &[9, 1, 2], 0.3);
            live(&mut r, &[9; 50], 0.0);
        }
        let worth = |len: usize| {
            let (i, _, result, ..) =
                r.ready().find(|(i, ..)| r.known[*i].len == len).expect("skill not ready");
            (overall(&result), r.known[i].tried)
        };
        let ((short, a), (long, b)) = (worth(2), worth(3));
        assert_eq!(a, b);
        assert!(long < short * 0.8, "two steps {short}, three steps {long}");
    }

    #[test]
    fn memory_is_bounded_and_unused_skills_fade() {
        let mut r = Routines::default();
        for t in 0..3_000u64 {
            let roll = mix64(t.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            live(&mut r, &[(roll % 12) as u8, (roll >> 8) as u8 % 12, (roll >> 16) as u8 % 12], 0.3);
            assert!(r.len() <= MAX_ROUTINES && r.recent.len() <= MAX_STEPS);
        }
        while r.fade() > 0 || !r.is_empty() {}
        assert!(r.is_empty());
    }
}
