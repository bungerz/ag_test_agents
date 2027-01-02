//! One simple mind with one memory, used for everything.
//!
//! A memory is how things were, what was done to what, how it felt, and what one could do next.
//! Learning is remembering how it went in moments like this one, and what "like this" means is
//! learned too. Imagining is going from a memory to what came next and looking up again from there.
//! Copying is remembering what was seen in others as if one had been in their place. Knowing people
//! is remembering who it was. Nothing is known at birth, and nothing here knows any world.

use std::collections::VecDeque;

use crate::v2::{
    mix64, ActionOption, PerceivedEntity, Remembered, UniversalMind, UniversalMindTelemetry, UniversalObservation,
    CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
};

// Where each part of a moment is found.
const SELF: usize = 4;
const THING: usize = SELF + SELF_FEAT_DIM;
const ALIVE: usize = THING + ENTITY_FEAT_DIM;
const LOOKS_WELL: usize = ALIVE + 1;
const OTHERS_AT_IT: usize = ALIVE + 2;
const HARMED_ME: usize = ALIVE + 3;
const HELPED_ME: usize = ALIVE + 4;
const ITS_DEED: usize = ALIVE + 5;
const TO_ME: usize = ITS_DEED + 4;
const TO_SOMEONE: usize = TO_ME + 1;
const PEOPLE: usize = TO_ME + 2;
// Slots TO_ME + 3 and TO_ME + 4 are left zero; provenance is stored on Memory::source.
const WHO: usize = TO_ME + 5;
const CUES: usize = TO_ME + 6;
/// How many others have just begun to do something to the same.
const JUST_NOW: usize = CUES + CUE_DIM;
const PARTS: usize = JUST_NOW + 8;

/// So many lived memories, and so many seen/told memories, of each deed fit in a head.
const ROOM: usize = 32;
const SEEN_ROOM: usize = 32;
/// So many of the things one could do next are remembered with a moment.
const NEXT: usize = 3;
/// So many moments go by before one judges what was done.
const AWHILE: usize = 4;
/// So many memories come to mind at once from each pool: the ones most like this moment.
const FEW: usize = 5;
/// How much "nothing known" weighs against what is remembered.
const UNKNOWN: f32 = 0.15;
/// How strongly seen/told memories weigh relative to one's own lived memories.
const OTHER_WEIGHT: f32 = 0.5;

/// Where a memory came from, kept separate from physical similarity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Lived,
    Seen,
    Told,
}

/// What one is born with, each as a strength where 1 is usual.
#[derive(Clone, Copy, Debug)]
pub struct Nature {
    pub curiosity: f32,
    pub whim: f32,
    /// How much later moments count.
    pub patience: f32,
    pub learning: f32,
    /// How much alike things must be to be taken for the same, before one knows better.
    pub likeness: f32,
    /// How many people one keeps an eye on.
    pub watching: f32,
    /// How much one is drawn to do what one sees people do, whatever comes of it.
    pub following: f32,
}

impl Nature {
    pub const USUAL: Nature =
        Nature { curiosity: 1.0, whim: 1.0, patience: 1.0, learning: 1.0, likeness: 1.0, watching: 1.0, following: 1.0 };
}

/// Abilities that can be left out to see what they do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lacks {
    /// Does not put oneself in the place of others.
    pub copying: bool,
    /// Does not go over memories again.
    pub imagining: bool,
    /// Cannot tell people or places apart.
    pub knowing_who: bool,
    /// Makes nothing of what is shown.
    pub telling: bool,
    /// Is not drawn to do what others do.
    pub following: bool,
}

/// A moment, as far as it matters for one deed: everything about oneself and what it is done to.
#[derive(Clone, Debug)]
struct Moment {
    /// Which deed, as an index into `deeds`.
    deed: usize,
    who: u64,
    parts: [f32; PARTS],
}

#[derive(Clone, Debug)]
struct Memory {
    was: Moment,
    source: Source,
    felt: f32,
    /// How life went from there, as far as one knows by now.
    worth: f32,
    times: f32,
    used: u64,
    next: Vec<Moment>,
}

/// One deed: what is remembered of it, and how much each part of a moment has mattered for it.
#[derive(Clone, Debug)]
struct Deed {
    verb: u8,
    param: u8,
    matters: [f32; PARTS],
    /// How far off guesses for this deed usually are.
    off: f32,
    lived: Vec<Memory>,
    other: Vec<Memory>,
}

/// What one makes of a moment: how good, and how well known.
#[derive(Clone, Copy, Debug, Default)]
struct Guess {
    worth: f32,
    known: f32,
    lived_known: f32,
    nearest: usize,
    /// How often one has seen others do this in moments like this.
    seen: f32,
}

/// The last few moments of somebody, oneself or someone one keeps an eye on: what was done, how it
/// felt, and what one could do next.
#[derive(Clone, Debug, Default)]
struct Lately(VecDeque<(Moment, f32, Vec<Moment>)>);

#[derive(Clone, Debug)]
struct Watched {
    id: u64,
    /// What they did last, and how they looked before.
    last: Option<(Moment, f32)>,
    lately: Lately,
}

#[derive(Clone)]
pub struct OneMind {
    nature: Nature,
    lacks: Lacks,
    deeds: Vec<Deed>,
    /// How life usually goes on.
    usual: f32,
    now: u64,
    last: Option<Moment>,
    lately: Lately,
    before: UniversalObservation,
    watched: Vec<Watched>,
    /// Who did me harm or good of late.
    dealt: Vec<(u64, f32, f32)>,
    r: u64,
    weighed: Vec<(f32, f32)>,
    no_weights: [f32; ENTITY_FEAT_DIM],
}

fn unlike(a: &[f32; PARTS], b: &[f32; PARTS], matters: &[f32; PARTS]) -> f32 {
    let mut sum = [0.0f32; 8];
    for ((a, b), m) in a.chunks_exact(8).zip(b.chunks_exact(8)).zip(matters.chunks_exact(8)) {
        for k in 0..8 {
            let d = a[k] - b[k];
            sum[k] += m[k] * d * d;
        }
    }
    sum.iter().sum()
}

/// The few memories in `pool` that are most like `m`, and how unlike they are.
fn recall_pool(pool: &[Memory], m: &Moment, matters: &[f32; PARTS]) -> ([(usize, f32); FEW], usize) {
    let (mut few, mut n) = ([(0, f32::MAX); FEW], 0);
    for (k, old) in pool.iter().enumerate() {
        let off = unlike(&m.parts, &old.was.parts, matters) + if old.was.who != m.who { matters[WHO] } else { 0.0 };
        if n == FEW && off >= few[FEW - 1].1 {
            continue;
        }
        let mut at = n.min(FEW - 1);
        while at > 0 && few[at - 1].1 > off {
            few[at] = few[at - 1];
            at -= 1;
        }
        few[at] = (k, off);
        n = (n + 1).min(FEW);
    }
    (few, n)
}

impl OneMind {
    pub fn new(nature: Nature, lacks: Lacks) -> Self {
        Self {
            nature, lacks, deeds: Vec::new(), usual: 0.0, now: 0, last: None, lately: Lately::default(),
            before: UniversalObservation::default(), watched: Vec::new(), dealt: Vec::new(), r: 1, weighed: Vec::new(),
            no_weights: [1.0; ENTITY_FEAT_DIM],
        }
    }

    pub fn memories(&self) -> usize {
        self.deeds.iter().map(|d| d.lived.len() + d.other.len()).sum()
    }

    fn chance(&mut self) -> f32 {
        self.r = mix64(self.r.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.r >> 40) as f32 / (1u64 << 24) as f32
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.chance() * n as f32) as usize).min(n.saturating_sub(1))
    }

    fn deed(&mut self, verb: u8, param: u8) -> usize {
        self.deeds.iter().position(|d| d.verb == verb && d.param == param).unwrap_or_else(|| {
            // At first everything counts the same, except who or which place it is: people are
            // people until one knows better.
            let mut matters = [2.0 * self.nature.likeness; PARTS];
            matters[WHO] = 0.3;
            self.deeds.push(Deed { verb, param, matters, off: 0.005, lived: Vec::new(), other: Vec::new() });
            self.deeds.len() - 1
        })
    }

    /// How much later moments count next to this one.
    fn later(&self) -> f32 {
        (1.0 - 0.08 / self.nature.patience).clamp(0.6, 0.98)
    }

    /// One's own state, the same for everything one could do now.
    fn myself(&self, obs: &UniversalObservation) -> [f32; PARTS] {
        let mut parts = [0.0; PARTS];
        parts[..SELF].copy_from_slice(&obs.homeostasis);
        parts[SELF..THING].copy_from_slice(&obs.self_features);
        parts[PEOPLE] = (obs.entities.iter().filter(|e| e.is_agent).count() as f32 / 8.0).min(1.0);
        parts[CUES..JUST_NOW].copy_from_slice(&obs.cues);
        parts
    }

    /// Adds what a deed is done to. `by` is who does it, if not oneself.
    fn with_target(&self, obs: &UniversalObservation, parts: &mut [f32; PARTS], verb: u8, target: Option<&PerceivedEntity>, by: Option<u64>) -> u64 {
        let Some(e) = target else { return 0 };
        parts[THING..ALIVE].copy_from_slice(&e.features);
        parts[ALIVE] = f32::from(e.is_agent);
        parts[LOOKS_WELL] = e.apparent_state;
        let same = obs.entities.iter().filter(|o| o.last_verb == verb && o.last_target == Some((e.is_agent, e.handle)) && Some(o.identity) != by);
        parts[OTHERS_AT_IT] = (0.5 * same.count() as f32).min(2.0);
        let now = obs.entities.iter().filter(|o| o.doing == Some((verb, Some((e.is_agent, e.handle)))) && Some(o.identity) != by);
        parts[JUST_NOW] = (0.5 * now.count() as f32).min(2.0);
        let who = if e.is_agent {
            if e.last_verb != 255 {
                // A deed as four numbers that stand for nothing.
                let code = mix64(u64::from(e.last_verb) + 77);
                (0..4).for_each(|k| parts[ITS_DEED + k] = (code >> (8 * k) & 1) as f32);
            }
            if let Some((true, whom)) = e.last_target {
                let seen = obs.entities.iter().any(|o| o.is_agent && o.handle == whom);
                parts[if seen { TO_SOMEONE } else { TO_ME }] = 1.0;
            }
            if self.lacks.knowing_who { 0 } else { e.identity }
        } else if self.lacks.knowing_who {
            0
        } else {
            e.identity
        };
        if by.is_none() && !self.lacks.knowing_who {
            if who != 0 {
                if let Some(d) = self.dealt.iter().find(|d| d.0 == who) {
                    (parts[HARMED_ME], parts[HELPED_ME]) = (d.1, d.2);
                }
            } else if !e.is_agent {
                for o in obs.entities.iter().filter(|o| o.is_agent && o.doing == Some((verb, Some((false, e.handle))))) {
                    if let Some(d) = self.dealt.iter().find(|d| d.0 == o.identity) {
                        parts[HARMED_ME] = parts[HARMED_ME].max(d.1);
                        parts[HELPED_ME] = parts[HELPED_ME].max(d.2);
                    }
                }
            }
        }
        who
    }

    fn curiosity_scale(&self, deed: Option<usize>) -> f32 {
        match deed.and_then(|idx| self.deeds.get(idx)) {
            Some(d) if d.lived.len() >= 4 => (d.off / (d.off + 0.0005)).sqrt(),
            _ => 1.0,
        }
    }

    fn option_draw(&self, obs: &UniversalObservation, o: &ActionOption, g: Guess, most_seen: f32, cur_scale: f32, deed_whim: f32, opt_noise: f32) -> f32 {
        let (curious, whim) = (0.01 * self.nature.curiosity, 0.008 * self.nature.whim);
        let follow = self.nature.following / (1.0 + 0.5 * self.nature.following);
        let to = o.target_slot.and_then(|s| obs.entities.get(s as usize)).map(|e| (e.is_agent, e.handle));
        let now = obs.entities.iter().any(|e| e.doing == Some((o.verb, to)));
        let along = if self.lacks.following {
            0.0
        } else if now {
            0.015 * follow * (1.0 - g.lived_known)
        } else {
            0.008 * follow * (g.seen / most_seen)
        };
        along + g.worth + curious * cur_scale * (1.0 - g.known) + whim * (2.0 * deed_whim + 0.15 * opt_noise)
    }

    fn guess(&self, m: &Moment) -> Guess {
        let d = &self.deeds[m.deed];
        let (lived_few, lived_n) = recall_pool(&d.lived, m, &d.matters);
        let (other_few, other_n) = recall_pool(&d.other, m, &d.matters);
        let mut g = Guess { nearest: lived_few[0].0, ..Guess::default() };
        let (mut sum, mut all, mut lived_all) = (UNKNOWN * self.usual, UNKNOWN, 0.0);
        for &(k, off) in &lived_few[..lived_n] {
            let old = &d.lived[k];
            let like = (-off).exp();
            sum += like * old.worth;
            all += like;
            lived_all += like;
        }
        for &(k, off) in &other_few[..other_n] {
            let old = &d.other[k];
            let like = (-off).exp();
            sum += OTHER_WEIGHT * like * old.worth;
            all += OTHER_WEIGHT * like;
            if old.source == Source::Seen {
                g.seen += like;
            }
        }
        g.worth = sum / all;
        g.known = 1.0 - UNKNOWN / all;
        g.lived_known = 1.0 - UNKNOWN / (UNKNOWN + lived_all);
        g
    }

    /// Learns from how it went which parts of such a moment matter, and keeps it in memory.
    fn remember(&mut self, was: Moment, source: Source, felt: f32, next: Vec<Moment>, guess: Guess, worth: f32) {
        let err = worth - guess.worth;
        let fast = self.nature.learning;
        let now = self.now;
        let d = &mut self.deeds[was.deed];
        d.off += 0.05 * (err * err - d.off);
        let usual_off = d.off.max(1e-6);
        let (pool, cap) = match source {
            Source::Lived => (&mut d.lived, ROOM),
            Source::Seen | Source::Told => (&mut d.other, SEEN_ROOM),
        };
        let (few, n) = recall_pool(pool, &was, &d.matters);
        if n > 2 {
            let mut pull = [0.0f32; PARTS];
            let mut all = UNKNOWN;
            for &(k, off) in &few[..n] {
                let old = &pool[k];
                let other = old.was.who != was.who;
                let like = (-off).exp();
                all += like;
                let wrong = like * (old.worth - guess.worth);
                for k in 0..PARTS {
                    let diff = was.parts[k] - old.was.parts[k];
                    pull[k] -= wrong * diff * diff;
                }
                pull[WHO] -= wrong * f32::from(other);
            }
            for k in 0..PARTS {
                // The same step for a deed that moves much and one that moves little.
                let step = (fast * err * pull[k] / all / usual_off * d.matters[k]).clamp(-0.2, 0.2);
                d.matters[k] = (d.matters[k] * step.exp()).clamp(0.02, 40.0);
            }
        }
        if n > 0 && few[0].1 < 0.15 && pool[few[0].0].source == source {
            let m = &mut pool[few[0].0];
            m.times += 1.0;
            let rate = 1.0 / m.times.min(6.0 / fast.min(3.0)).max(1.0);
            m.worth += rate * (worth - m.worth);
            m.felt += rate * (felt - m.felt);
            m.used = now;
            if !next.is_empty() {
                m.next = next;
            }
            return;
        }
        let new = Memory { was, source, felt, worth, times: 1.0, used: now, next };
        if pool.len() < cap {
            pool.push(new);
        } else {
            // What has been of no use for longest goes.
            let old = (0..cap).min_by_key(|&k| pool[k].used).unwrap_or(0);
            pool[old] = new;
        }
    }

    /// Life has gone on by one moment. What was done a few moments ago is now judged by how it has
    /// gone since, and by how good it looks from here.
    fn went_on(&mut self, lately: &mut Lately, source: Source, moment: (Moment, f32, Vec<Moment>), goes_on: f32) {
        lately.0.push_back(moment);
        if lately.0.len() < AWHILE {
            return;
        }
        let worth = lately.0.iter().rev().fold(goes_on, |w, m| m.1 + self.later() * w);
        if let Some((was, felt, next)) = lately.0.pop_front() {
            let guess = self.guess(&was);
            self.remember(was, source, felt, next, guess, worth);
        }
    }

    /// Goes over a few memories again with what one knows by now.
    fn imagine(&mut self) {
        for _ in 0..3 {
            let d = self.below(self.deeds.len());
            let Some((lived_n, total)) = self.deeds.get(d).map(|d| (d.lived.len(), d.lived.len() + d.other.len())) else { continue };
            if total == 0 {
                continue;
            }
            let k = self.below(total);
            let next: Vec<Moment> = if k < lived_n {
                self.deeds[d].lived[k].next.clone()
            } else {
                self.deeds[d].other[k - lived_n].next.clone()
            };
            if next.is_empty() {
                continue;
            }
            let mut best: Option<Guess> = None;
            for n in &next {
                let g = self.guess(n);
                if best.is_none_or(|b| g.worth > b.worth) {
                    best = Some(g);
                }
            }
            if let Some(best) = best.filter(|b| b.known > 0.1) {
                let later = self.later();
                let m = if k < lived_n {
                    &mut self.deeds[d].lived[k]
                } else {
                    &mut self.deeds[d].other[k - lived_n]
                };
                let worth = m.felt + later * best.worth;
                m.worth += 0.3 * best.known * (worth - m.worth);
            }
        }
    }

    /// Puts oneself in the place of those one keeps an eye on.
    fn watch(&mut self, obs: &UniversalObservation) {
        let people: Vec<&PerceivedEntity> = obs.entities.iter().filter(|e| e.is_agent).collect();
        let many = (3.0 * self.nature.watching).round().clamp(1.0, 8.0) as usize;
        let here = |id: u64| people.iter().any(|p| p.identity == id);
        self.watched.retain(|w| here(w.id));
        if self.watched.len() >= many && self.chance() < 0.1 {
            self.watched.remove(0);
        }
        while self.watched.len() < many.min(people.len()) {
            let id = people[self.below(people.len())].identity;
            if self.watched.iter().any(|w| w.id == id) {
                break;
            }
            self.watched.push(Watched { id, last: None, lately: Lately::default() });
        }
        let mut watched = std::mem::take(&mut self.watched);
        for w in &mut watched {
            let before = self.before.entities.iter().find(|p| p.identity == w.id).copied();
            let (Some(now), Some(then)) = (people.iter().find(|p| p.identity == w.id), before) else {
                w.last = None;
                w.lately.0.clear();
                continue;
            };
            if now.last_verb == 255 {
                continue;
            }
            let target = now.last_target.map(|t| self.before.entities.iter().find(|e| (e.is_agent, e.handle) == t));
            let mut parts = self.myself(&self.before);
            parts[..SELF].copy_from_slice(&[then.apparent_state, self.before.homeostasis[1], then.apparent_state, then.apparent_state]);
            parts[SELF..THING].copy_from_slice(&then.features[..SELF_FEAT_DIM]);
            let who = match target {
                // What was done to me is done to someone who looks like me.
                Some(None) => {
                    let mut me = PerceivedEntity { is_agent: true, last_verb: 255, apparent_state: self.before.feelings.comfort, ..Default::default() };
                    me.features[..SELF_FEAT_DIM].copy_from_slice(&self.before.self_features);
                    self.with_target(&self.before, &mut parts, now.last_verb, Some(&me), Some(w.id))
                }
                target => self.with_target(&self.before, &mut parts, now.last_verb, target.flatten(), Some(w.id)),
            };
            // Who else turned out to be at the same thing doing the same deed in that moment.
            let along = people.iter().filter(|p| p.identity != w.id && now.last_target.is_some() && p.last_target == now.last_target && p.last_verb == now.last_verb);
            parts[JUST_NOW] = (0.5 * along.count() as f32).min(2.0);
            let did = Moment { deed: self.deed(now.last_verb, now.last_param), who, parts };
            if let Some((was, looked)) = w.last.take() {
                let felt = then.apparent_state - looked;
                let goes_on = self.guess(&did).worth;
                self.went_on(&mut w.lately, Source::Seen, (was, felt, vec![did.clone()]), goes_on);
            }
            w.last = Some((did, then.apparent_state));
        }
        self.watched = watched;
    }
}

impl UniversalMind for OneMind {
    fn intend(&self, obs: &UniversalObservation, rng_seed: u64) -> Option<usize> {
        if obs.options.is_empty() {
            return None;
        }
        let mut r = mix64(rng_seed ^ 0x1a7e);
        let mut next_f = || {
            r = mix64(r.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (r >> 40) as f32 / (1u64 << 24) as f32
        };
        let myself = self.myself(obs);
        let scored: Vec<(Option<usize>, Guess)> = obs.options.iter().map(|o| {
            let Some(d_idx) = self.deeds.iter().position(|d| d.verb == o.verb && d.param == o.param) else {
                return (None, Guess { worth: self.usual, ..Guess::default() });
            };
            let mut parts = myself;
            let who = self.with_target(obs, &mut parts, o.verb, o.target_slot.and_then(|s| obs.entities.get(s as usize)), None);
            let m = Moment { deed: d_idx, who, parts };
            (Some(d_idx), self.guess(&m))
        }).collect();
        let most_seen = scored.iter().map(|o| o.1.seen).fold(1.0, f32::max);
        let whims: Vec<f32> = (0..self.deeds.len()).map(|_| next_f() + next_f() - 1.0).collect();
        let mut best_choice = 0usize;
        let mut best_draw = f32::NEG_INFINITY;
        for (i, (&(d_opt, g), o)) in scored.iter().zip(&obs.options).enumerate() {
            let deed_whim = match d_opt {
                Some(idx) => whims[idx],
                None => {
                    let h1 = mix64(rng_seed ^ (u64::from(o.verb) << 16) ^ u64::from(o.param) ^ 0x51a1);
                    let h2 = mix64(h1.wrapping_add(0x9e37_79b9_7f4a_7c15));
                    ((h1 >> 40) as f32 + (h2 >> 40) as f32) / (1u64 << 24) as f32 - 1.0
                }
            };
            let draw = self.option_draw(obs, o, g, most_seen, self.curiosity_scale(d_opt), deed_whim, next_f());
            if draw > best_draw {
                best_draw = draw;
                best_choice = i;
            }
        }
        Some(best_choice)
    }

    fn decide(&mut self, obs: &UniversalObservation, rng_seed: u64) -> usize {
        self.now += 1;
        self.r = mix64(rng_seed ^ 0x0ae);
        for d in &mut self.dealt {
            (d.1, d.2) = (0.9 * d.1, 0.9 * d.2);
        }
        self.dealt.retain(|d| d.1 + d.2 > 0.05);
        for (id, harm, help) in [(obs.last_contact_harm_id, 1.0, 0.0), (obs.last_contact_help_id, 0.0, 1.0)] {
            if id != 0 {
                let at = self.dealt.iter().position(|d| d.0 == id).unwrap_or_else(|| {
                    self.dealt.push((id, 0.0, 0.0));
                    self.dealt.len() - 1
                });
                self.dealt[at].1 = self.dealt[at].1.max(harm);
                self.dealt[at].2 = self.dealt[at].2.max(help);
            }
        }
        if !self.lacks.copying {
            self.watch(obs);
        }
        let myself = self.myself(obs);
        let options: Vec<(Moment, Guess)> = obs.options.iter().map(|o: &ActionOption| {
            let mut parts = myself;
            let who = self.with_target(obs, &mut parts, o.verb, o.target_slot.and_then(|s| obs.entities.get(s as usize)), None);
            let m = Moment { deed: self.deed(o.verb, o.param), who, parts };
            let g = self.guess(&m);
            (m, g)
        }).collect();
        self.weighed.clear();
        self.weighed.extend(options.iter().map(|o| (o.1.worth, o.1.known)));
        // A whim is for a deed first, so that a deed is not done more often only because there is
        // more around that it could be done to.
        let whims: Vec<f32> = (0..self.deeds.len()).map(|_| self.chance() + self.chance() - 1.0).collect();
        let most_seen = options.iter().map(|o| o.1.seen).fold(1.0, f32::max);
        let drawn: Vec<f32> = options.iter().zip(&obs.options).map(|((m, g), o)| {
            let opt_noise = self.chance();
            self.option_draw(obs, o, *g, most_seen, self.curiosity_scale(Some(m.deed)), whims[m.deed], opt_noise)
        }).collect();
        let mut order: Vec<usize> = (0..options.len()).collect();
        order.sort_by(|&a, &b| drawn[b].total_cmp(&drawn[a]));
        let Some(&choice) = order.first() else { return 0 };
        let best = options.iter().map(|o| o.1.worth).fold(f32::NEG_INFINITY, f32::max);
        let f = &obs.feelings;
        let felt = f.homeostatic_delta + f.closeness + f.care - f.unfairness;
        if let Some(was) = self.last.take() {
            self.usual += 0.01 * (felt + self.later() * best - self.usual);
            let next = order.iter().take(NEXT).map(|&k| options[k].0.clone()).collect();
            let mut lately = std::mem::take(&mut self.lately);
            self.went_on(&mut lately, Source::Lived, (was, felt, next), best);
            self.lately = lately;
        }
        if !self.lacks.imagining {
            self.imagine();
        }
        let (chosen, g) = options[choice].clone();
        if let Some(m) = self.deeds[chosen.deed].lived.get_mut(g.nearest) {
            m.used = self.now;
        }
        // Who has no choice learns nothing about choosing.
        self.last = (options.len() > 1).then_some(chosen);
        self.before.clone_from(obs);
        choice
    }

    /// All that came of it is there to be seen at the next choice.
    fn observe_outcome(&mut self, _next: &UniversalObservation) {}

    fn show(&self, rng_seed: u64) -> Option<Vec<f32>> {
        // What is on one's mind: of a few memories, the one that stands out most.
        let lived: Vec<(&Deed, &Memory)> = self.deeds.iter().flat_map(|d| d.lived.iter().map(move |m| (d, m))).collect();
        let some = (0..4).filter_map(|k| lived.get(mix64(rng_seed.wrapping_add(k)) as usize % lived.len().max(1)));
        let (d, m) = some.max_by(|a, b| (a.1.worth - self.usual).abs().total_cmp(&(b.1.worth - self.usual).abs()))?;
        let mut said = vec![f32::from(d.verb), f32::from(d.param), m.felt, m.worth];
        said.extend((0..4).map(|k| (m.was.who >> (16 * k) & 0xffff) as f32));
        said.extend_from_slice(&m.was.parts);
        Some(said)
    }

    fn is_shown(&mut self, _by: u64, what: &[f32]) {
        if self.lacks.telling || what.len() != 8 + PARTS {
            return;
        }
        let who = (0..4).fold(0, |all, k| all | (what[4 + k] as u64) << (16 * k));
        let mut parts = [0.0; PARTS];
        parts.copy_from_slice(&what[8..]);
        let was = Moment { deed: self.deed(what[0] as u8, what[1] as u8), who, parts };
        let guess = self.guess(&was);
        self.remember(was, Source::Told, what[2], Vec::new(), guess, what[3]);
    }

    fn copy(&self) -> Option<Box<dyn UniversalMind>> {
        Some(Box::new(self.clone()))
    }

    fn weighed(&self) -> &[(f32, f32)] {
        &self.weighed
    }

    fn remembered(&self) -> Vec<Remembered> {
        self.deeds.iter().map(|d| {
            let all = || d.lived.iter().chain(&d.other);
            let from = [Source::Lived, Source::Seen, Source::Told].map(|s| all().filter(|m| m.source == s).count());
            Remembered { verb: d.verb, from, worth: all().map(|m| m.worth).sum::<f32>() / all().count().max(1) as f32 }
        }).collect()
    }

    fn telemetry(&self) -> UniversalMindTelemetry {
        UniversalMindTelemetry { models_active: self.memories(), ..Default::default() }
    }

    fn salience_weights(&self) -> &[f32; ENTITY_FEAT_DIM] {
        &self.no_weights
    }
}
