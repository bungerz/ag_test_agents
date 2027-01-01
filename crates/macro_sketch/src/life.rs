//! People, and one season of their life at a time. Nobody is told whom to follow, what to share or
//! what is worth doing: each deed is as good as it has felt, in situations like this one.

use macro_sketch::customs::Act;
use crate::nature::{Assumed, Nature, Way, EASE, FOOD, FORCE, PLACES, SAFETY};
use macro_sketch::rng::{mix, Rng};
use std::collections::HashMap;

/// Seasons in a year.
pub const YEAR: u32 = 4;
const GROWN: u32 = 12 * YEAR;
/// More than this the computer does not carry. Reported when reached.
pub const MOST_PEOPLE: usize = 2_000;
const KNOWN_PEOPLE: usize = 16;

/// What one can do with a season.
pub const WORK: usize = 0;
pub const COME_ALONG: usize = 1;
pub const TRY: usize = 2;
pub const WATCH: usize = 3;
pub const TAKE: usize = 4;
pub const GIVE: usize = 5;
pub const MOVE: usize = 6;
pub const MAKE: usize = 7;
pub const DEEDS: usize = 8;
#[cfg(test)]
pub const DEED_NAMES: [&str; DEEDS] = ["WORK", "COME_ALONG", "TRY", "WATCH", "TAKE", "GIVE", "MOVE", "MAKE"];

/// What one may have been part of last season, or seen.
pub const NOTHING: usize = 0;
pub const WAS_GIVEN: usize = 1;
pub const WAS_TAKEN_FROM: usize = 2;
pub const SAW_TAKING: usize = 3;
/// Each of these either with enough to eat or without.
pub const SITUATIONS: usize = 8;
/// Who a deed is done to: anybody, whoever did it last season, whoever it was done to, or somebody
/// who can be seen to go hungry.
pub const ANYBODY: usize = 0;
pub const WHO_DID_IT: usize = 1;
pub const WHOM_IT_HIT: usize = 2;
pub const THE_HUNGRY: usize = 3;
const ROLES: usize = 4;
pub const WAYS_TO_ACT: usize = DEEDS * ROLES;

/// So many things one person can keep.
const CAN_HOLD: usize = 4;

/// How often in a season one looks around and may change one's mind.
const LOOKS: usize = 4;

/// How many one sees gathered, roughly: one, two, three or four, up to seven, or more.
const SIZES: usize = 5;

fn size_seen(together: usize) -> usize {
    match together {
        0 | 1 => 0,
        2 => 1,
        3 | 4 => 2,
        5..=7 => 3,
        _ => 4,
    }
}

/// How much of what was made together the one others came along with keeps, beyond an equal part.
pub const KEEPS: [f32; 4] = [0.0, 0.25, 0.5, 0.75];

/// Which part of the idea is left out, to see what it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Without {
    Nothing,
    Watching,
    LastingThings,
    PuttingTogether,
    HeavyThings,
    SeeingGatherings,
    ThinkingAhead,
    Talking,
    LookingAgain,
    OthersLikeMe,
    KnownFaces,
    Feelings,
    InheritedNature,
    BadYears,
    MoreToWant,
    Situations,
    PickingUpHabits,
}

impl Without {
    pub const ALL: [Without; 17] = [
        Without::Nothing,
        Without::Watching,
        Without::LastingThings,
        Without::PuttingTogether,
        Without::HeavyThings,
        Without::SeeingGatherings,
        Without::ThinkingAhead,
        Without::Talking,
        Without::LookingAgain,
        Without::OthersLikeMe,
        Without::KnownFaces,
        Without::Feelings,
        Without::InheritedNature,
        Without::BadYears,
        Without::MoreToWant,
        Without::Situations,
        Without::PickingUpHabits,
    ];
}

/// How strongly one feels and learns, from birth. 1 is usual.
#[derive(Clone, Copy, Debug)]
pub struct Temper {
    pub curiosity: f32,
    pub company: f32,
    pub care: f32,
    pub resentment: f32,
    pub learning: f32,
    pub whim: f32,
    pub ease: f32,
    pub worry: f32,
    pub valued: f32,
}

impl Temper {
    const USUAL: Temper = Temper {
        curiosity: 1.0, company: 1.0, care: 1.0, resentment: 1.0, learning: 1.0, whim: 1.0,
        ease: 1.0, worry: 1.0, valued: 1.0,
    };
    #[cfg(test)]
    pub const NAMES: [&'static str; 9] =
        ["curiosity", "company", "care", "resentment", "learning", "whim", "ease", "worry", "valued"];

    fn each(&self) -> [f32; 9] {
        [self.curiosity, self.company, self.care, self.resentment, self.learning, self.whim, self.ease,
            self.worry, self.valued]
    }

    fn child_of(a: &Temper, b: &Temper, spread: f32, r: &mut Rng) -> Self {
        let (a, b) = (a.each(), b.each());
        let [curiosity, company, care, resentment, learning, whim, ease, worry, valued] = std::array::from_fn(|k| {
            let from = if r.chance(0.5) { a[k] } else { b[k] };
            (from * (r.bell() * spread).exp()).clamp(0.1, 8.0)
        });
        Self { curiosity, company, care, resentment, learning, whim, ease, worry, valued }
    }
}

/// Something made that one can keep, use, lose or pass on.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    way: u32,
    until: i64,
}

#[derive(Clone, Debug)]
pub struct Person {
    pub id: u64,
    pub born: i64,
    pub place: usize,
    pub parents: (u64, u64),
    pub food: f32,
    pub temper: Temper,
    /// Ways known, and the season each was last of use.
    pub knows: Vec<(u32, i64)>,
    /// How each deed has felt, next to how life usually feels.
    felt: [f32; DEEDS],
    lately: [f32; DEEDS],
    usual: f32,
    /// How coming along has felt by how many were seen to be there already.
    felt_by_size: [f32; SIZES],
    saw_size: usize,
    /// How many there were in the end when so many were seen, and what part of an equal share
    /// was left for oneself.
    ends_up: [f32; SIZES],
    gets: f32,
    /// How far others have done what one would have done in their place.
    like_me: f32,
    counted_on: f32,
    /// How much better or worse than working alone one imagined the chosen deed to be.
    imagined: f32,
    /// How dealing with each known person has felt.
    ties: Vec<(u64, f32)>,
    pub keeps: usize,
    keeping_felt: [f32; KEEPS.len()],
    last_child: i64,
    last_host: u64,
    /// How many have come along with this person, of late.
    pub followed: f32,
    hurt: f32,
    did: [u32; DEEDS],
    using: u32,
    /// What others can see one is busy with.
    shows: u32,
    pub has: Vec<Thing>,
    /// How much more or less than usual a deed has felt in each situation, by whom it was done to.
    felt_then: Vec<f32>,
    /// What one did last, the season before, and the one before that, each in its situation.
    acted: [usize; 3],
    /// What happened last season, who did it, and to whom.
    happened: (usize, u64, u64),
    /// The leanest seasons one remembers, and how others have dealt with one of late.
    lean: f32,
    valued: f32,
}

impl Person {
    fn tie(&self, id: u64) -> f32 {
        self.ties.iter().find(|t| t.0 == id).map_or(0.0, |t| t.1)
    }

    fn remember_person(&mut self, id: u64, felt: f32, rate: f32) {
        if let Some(t) = self.ties.iter_mut().find(|t| t.0 == id) {
            t.1 += (felt - t.1) * rate;
            return;
        }
        if self.ties.len() >= KNOWN_PEOPLE {
            let least = (0..self.ties.len()).min_by(|&a, &b| {
                self.ties[a].1.abs().total_cmp(&self.ties[b].1.abs())
            });
            self.ties.swap_remove(least.unwrap_or(0));
        }
        self.ties.push((id, felt * rate));
    }

    fn well(&self) -> f32 {
        1.0 - (-self.food.max(0.0) / 1.5).exp()
    }
}

/// What is counted in the last third of a run.
#[derive(Clone, Debug, Default)]
pub struct Counted {
    pub came_along: f64,
    pub had_a_choice: f64,
    pub same_again: f64,
    pub same_by_chance: f64,
    pub most_followed: f64,
    pub most_by_chance: f64,
    pub gatherings: f64,
    pub person_seasons: f64,
    pub did: [f64; DEEDS],
    pub kept: [f64; KEEPS.len()],
    pub lives: f64,
    pub own_variety: f64,
    pub chance_variety: f64,
    pub successions: f64,
    pub child_followed: f64,
    pub child_by_chance: f64,
    pub group_size: f64,
    pub groups: f64,
    pub well: f64,
    /// Seasons of work by grown people, and how many of those were spent working with others.
    pub worked: f64,
    pub worked_together: f64,
    /// Of those, with something that takes several people, and how much more than alone it brought.
    pub worked_big: f64,
    pub more_than_alone: f64,
    pub big_groups: f64,
    /// How much more those who were come along with knew than others there.
    pub knew_more: f64,
}

/// How things stand, every ten years.
#[derive(Clone, Debug)]
pub struct Then {
    pub depth: f32,
    pub food_power: f32,
    pub ways_alive: usize,
    /// Part of all work that was done together with something that takes several people, and how
    /// many were at it, over these ten years.
    pub for_big: f32,
    pub big_size: f32,
    /// How much hosts keep at each place, if anyone comes along with anyone there.
    pub keeping: [Option<f32>; PLACES],
}

#[derive(Clone)]
pub struct Life {
    pub assumed: Assumed,
    pub nature: Nature,
    pub people: Vec<Person>,
    pub now: i64,
    pub history: Vec<Then>,
    pub counted: Counted,
    pub was_full: bool,
    /// Company is counted from this season on.
    count_from: i64,
    without: [Without; 2],
    /// How good the year is at each place.
    year: [f32; PLACES],
    /// What people do is written down for `customs` in these seasons, long ago and today.
    pub write_down: [(i64, i64); 2],
    pub acts: [Vec<Act>; 2],
    /// Things lying around at each place, and until when.
    things: Vec<Vec<(u32, i64)>>,
    r: Rng,
    next_id: u64,
    awaited: Vec<(usize, u64, i64, f32)>,
    /// How much the land at each place gave to someone without any skill, last season.
    lands: [f32; PLACES],
    /// Work in these ten years: all, for big things, and groups at those.
    lately_worked: [f64; 3],
}

fn variety(did: &[u32; DEEDS]) -> f64 {
    let all: u32 = did.iter().sum();
    let part = |n: &u32| f64::from(*n) / f64::from(all.max(1));
    -did.iter().filter(|n| **n > 0).map(|n| part(n) * part(n).log2()).sum::<f64>()
}

impl Life {
    /// The same `seed` is the same land. The same land can be settled again with other `luck`.
    pub fn new(seed: u64, luck: u64, without: [Without; 2], count_from: i64) -> Self {
        let mut r = Rng::new(seed ^ 0x51ce);
        let assumed = Assumed::drawn(&mut r);
        let nature = Nature::new(seed, &mut r);
        let r = Rng::new(mix(seed ^ 0xface) ^ luck << 48);
        let mut life = Self {
            assumed,
            nature,
            people: Vec::new(),
            now: 0,
            history: Vec::new(),
            counted: Counted::default(),
            was_full: false,
            count_from,
            without,
            year: [1.0; PLACES],
            write_down: [(0, 0); 2],
            acts: [Vec::new(), Vec::new()],
            things: vec![Vec::new(); PLACES],
            r,
            next_id: 1,
            awaited: Vec::new(),
            lands: [1.5; PLACES],
            lately_worked: [0.0; 3],
        };
        let usual = Temper::USUAL;
        for k in 0..72 {
            let temper = Temper::child_of(&usual, &usual, 0.3, &mut life.r);
            let born = -((GROWN + life.r.below(20 * YEAR as usize) as u32) as i64);
            life.add(k % 6, (0, 0), temper, born);
        }
        life
    }

    fn add(&mut self, place: usize, parents: (u64, u64), temper: Temper, born: i64) {
        self.people.push(Person {
            id: self.next_id,
            born,
            place,
            parents,
            food: 1.5,
            temper,
            knows: Vec::new(),
            felt: [0.0; DEEDS],
            lately: [0.0; DEEDS],
            usual: 0.5,
            felt_by_size: [0.0; SIZES],
            saw_size: 0,
            ends_up: [2.0, 3.0, 4.5, 7.0, 9.0],
            gets: 1.0,
            like_me: 1.0,
            counted_on: 0.0,
            imagined: 0.0,
            ties: Vec::new(),
            keeps: self.r.below(KEEPS.len()),
            keeping_felt: [0.0; KEEPS.len()],
            last_child: born,
            last_host: 0,
            followed: 0.0,
            hurt: 0.0,
            did: [0; DEEDS],
            using: 0,
            shows: 0,
            has: Vec::new(),
            felt_then: vec![0.0; SITUATIONS * WAYS_TO_ACT],
            acted: [usize::MAX; 3],
            happened: (NOTHING, 0, 0),
            lean: 0.0,
            valued: 0.0,
        });
        self.next_id += 1;
    }

    /// How good this year is, over all places.
    pub fn year_on_average(&self) -> f32 {
        self.year.iter().sum::<f32>() / PLACES as f32
    }

    /// The same world from here on with other luck. If `forget`, everybody forgets once how every
    /// deed and every person has felt. They still know and have the same.
    pub fn split(&self, luck: u64, forget: bool) -> Self {
        let mut other = self.clone();
        other.r = Rng::new(mix(self.r.clone().bits()) ^ luck);
        if forget {
            for p in &mut other.people {
                p.felt = [0.0; DEEDS];
                p.lately = [0.0; DEEDS];
                p.felt_then.fill(0.0);
                p.felt_by_size = [0.0; SIZES];
                p.keeping_felt = [0.0; KEEPS.len()];
                p.ties.clear();
                p.acted = [usize::MAX; 3];
            }
        }
        other
    }

    fn lacks(&self, part: Without) -> bool {
        self.without.contains(&part)
    }

    /// How easy life is with these things: the first matters most.
    fn ease_of<'a>(&self, things: impl Iterator<Item = &'a Thing>) -> f32 {
        let sum: f32 = things.map(|t| self.nature.ways[t.way as usize].good_for[EASE].min(6.0).exp()).sum();
        1.0 - (-0.4 * sum).exp()
    }

    /// How much ease counts for this person next to food.
    fn wants_ease(&self, i: usize) -> f32 {
        if self.lacks(Without::MoreToWant) || self.lacks(Without::Feelings) {
            return 0.0;
        }
        self.assumed.ease_counts * self.people[i].temper.ease
    }

    /// How well someone is off, in food and in things.
    fn well_off(&self, i: usize) -> f32 {
        self.people[i].well() + self.wants_ease(i) * self.ease_of(self.people[i].has.iter())
    }

    /// Keeps a thing. Who cannot hold more leaves the least good lying around.
    fn keep(&mut self, i: usize, thing: Thing) {
        self.people[i].has.push(thing);
        if self.people[i].has.len() > CAN_HOLD {
            let good = |t: &Thing| self.nature.ways[t.way as usize].good_for[EASE];
            let has = &self.people[i].has;
            let least = (0..has.len()).min_by(|&a, &b| good(&has[a]).total_cmp(&good(&has[b])));
            self.people[i].has.swap_remove(least.unwrap_or(0));
        }
    }

    fn is_grown(&self, i: usize) -> bool {
        self.now - self.people[i].born >= GROWN as i64
    }

    fn learn_way(&mut self, i: usize, way: u32) {
        let now = self.now;
        let most = self.assumed.memory as usize;
        let knows = &mut self.people[i].knows;
        if knows.iter().any(|k| k.0 == way) {
            return;
        }
        if knows.len() >= most {
            let oldest = (0..knows.len()).min_by_key(|&k| knows[k].1).unwrap_or(0);
            knows.swap_remove(oldest);
        }
        knows.push((way, now));
    }

    /// The best known way for something that `hands` people can do here, and its power of e.
    fn best_way(&self, i: usize, what: usize, hands: usize) -> (Option<usize>, f32) {
        let p = &self.people[i];
        let mut best = (None, 0.0f32);
        for (k, &(way, _)) in p.knows.iter().enumerate() {
            if !self.nature.possible_at(way, p.place) {
                continue;
            }
            let Way { good_for, hands: takes, .. } = self.nature.ways[way as usize];
            let short = (hands as f32 / f32::from(takes)).min(1.0);
            let good = good_for[what] + self.assumed.needs_all * short.ln();
            if good > best.1 {
                best = (Some(k), good);
            }
        }
        best
    }

    /// How well one would be after a season that brings this much food.
    fn well_after(&self, i: usize, food: f32) -> f32 {
        1.0 - (-(self.people[i].food + food - 1.0).clamp(0.0, 4.0) / 1.5).exp()
    }

    /// Uses a way: it stays fresh in mind, and something of it is left lying around.
    fn use_way(&mut self, i: usize, at: Option<usize>) {
        let Some(at) = at else { return };
        self.people[i].knows[at].1 = self.now;
        let way = self.people[i].knows[at].0;
        let place = self.people[i].place;
        if !self.lacks(Without::LastingThings) && self.r.chance(0.1) {
            let until = self.now + self.assumed.things_last as i64;
            let things = &mut self.things[place];
            if !things.iter().any(|t| t.0 == way) {
                if things.len() >= 24 {
                    things.remove(0);
                }
                things.push((way, until));
            }
        }
    }

    /// Tries to take over a way of `from`, who may be someone to watch or a thing to look at.
    fn imitate(&mut self, i: usize, way: u32, clearly: f32) {
        let Way { depth, parts, .. } = self.nature.ways[way as usize];
        if self.r.chance(clearly * self.assumed.copying * (-self.assumed.harder * f32::from(depth)).exp()) {
            self.learn_way(i, way);
        } else if depth > 0 && self.r.chance(0.15 * clearly) {
            // A mistake makes something else of it.
            let how = self.r.below(4) as u8;
            let light = self.lacks(Without::HeavyThings);
            let other = self.nature.put_together(parts.0, parts.1, how, &self.assumed, light);
            self.learn_way(i, other);
        }
    }

    fn watch(&mut self, i: usize, whom: usize, clearly: f32) {
        if self.lacks(Without::Watching) {
            return;
        }
        let way = if self.r.chance(0.5) && self.people[whom].shows != 0 {
            Some(self.people[whom].shows)
        } else {
            let n = self.people[whom].knows.len();
            (n > 0).then(|| self.people[whom].knows[self.r.below(n)].0)
        };
        if let Some(way) = way {
            self.imitate(i, way, clearly);
        }
        if self.r.chance(0.3 * clearly * self.assumed.copying) {
            let (keeps, well) = (self.people[whom].keeps, self.people[whom].well());
            let me = &mut self.people[i];
            me.keeping_felt[keeps] += 0.1 * (well - me.well());
            if me.keeping_felt[keeps] >= me.keeping_felt[me.keeps] {
                me.keeps = keeps;
            }
        }
    }

    /// Puts two known things together, or looks closely at something left lying around.
    fn try_something(&mut self, i: usize) {
        let place = self.people[i].place;
        if !self.things[place].is_empty() && self.r.chance(0.3) {
            let n = self.things[place].len();
            let way = self.things[place][self.r.below(n)].0;
            return self.imitate(i, way, 0.5);
        }
        if self.lacks(Without::PuttingTogether) {
            return;
        }
        let any = |life: &mut Self| {
            let p = &life.people[i];
            if !p.knows.is_empty() && life.r.chance(0.75) {
                p.knows[life.r.below(p.knows.len())].0
            } else {
                let here = life.nature.materials[place];
                let m = life.r.below(8) as u32;
                (0..6).map(|k| (m + k) % 6).find(|k| here >> k & 1 == 1).unwrap_or(0)
            }
        };
        let (a, b) = (any(self), any(self));
        let light = self.lacks(Without::HeavyThings);
        let how = self.r.below(4) as u8;
        let depth = self.nature.ways[a as usize].depth.max(self.nature.ways[b as usize].depth);
        if self.r.chance((-self.assumed.harder * f32::from(depth)).exp()) {
            let way = self.nature.put_together(a, b, how, &self.assumed, light);
            self.learn_way(i, way);
        }
    }

    /// Remembers how it felt to be treated by someone. Being treated badly is minded more than the
    /// harm alone, if one has feelings.
    fn was_treated(&mut self, i: usize, by: usize, felt: f32) {
        if self.lacks(Without::KnownFaces) {
            return;
        }
        let id = self.people[by].id;
        let t = self.people[i].temper;
        let minds = if felt < 0.0 && !self.lacks(Without::Feelings) { 1.0 + t.resentment } else { 1.0 };
        let rate = (self.assumed.learning * t.learning).min(0.8);
        self.people[i].remember_person(id, felt * minds, rate);
    }

    pub fn season(&mut self) {
        self.now += 1;
        let counting = self.now > self.count_from;
        let n = self.people.len();
        let now = self.now;
        let feelings = f32::from(!self.lacks(Without::Feelings));
        let index: HashMap<u64, usize> = self.people.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        let mut here: Vec<Vec<usize>> = vec![Vec::new(); PLACES];
        for i in (0..n).filter(|&i| self.is_grown(i)) {
            here[self.people[i].place].push(i);
        }
        let grown: Vec<bool> = (0..n).map(|i| self.is_grown(i)).collect();
        let crowd: Vec<usize> = (0..PLACES)
            .map(|p| here[p].len())
            .collect();
        for things in &mut self.things {
            things.retain(|t| t.1 > now);
        }

        if self.now % YEAR as i64 == 1 {
            let everywhere = self.r.bell();
            for p in 0..PLACES {
                let good = 0.7 * (everywhere + self.r.bell()) * self.assumed.swing;
                self.year[p] = if self.lacks(Without::BadYears) { 1.0 } else { good.exp() };
            }
        }
        for p in &mut self.people {
            p.has.retain(|t| t.until > now);
        }
        // What each of them is in: what happened last season, and whether there is enough to eat.
        let situation: Vec<usize> = (0..n)
            .map(|i| 2 * self.people[i].happened.0 + usize::from(self.people[i].food < 1.0))
            .collect();
        let knows_faces = !self.lacks(Without::KnownFaces);
        let role = |people: &[Person], i: usize, j: usize| {
            let ((what, by, to), id) = (people[i].happened, people[j].id);
            if knows_faces && what != NOTHING && id == by {
                WHO_DID_IT
            } else if knows_faces && what == SAW_TAKING && id == to {
                WHOM_IT_HIT
            } else if people[j].food < 0.5 {
                THE_HUNGRY
            } else {
                ANYBODY
            }
        };
        let minds_situation = !self.lacks(Without::Situations);

        // Everyone makes up their mind.
        let mut deed = vec![WORK; n];
        let mut whom = vec![usize::MAX; n];
        // One after the other, so that those who come later can see who is gathering with whom.
        let mut decided = vec![false; n];
        let mut with_whom: Vec<usize> = (0..n).collect();
        let mut together = vec![1usize; n];
        let people_here = here.clone();
        // What each could do alone, and with all the hands it takes, if there are so many here.
        let alone_of: Vec<f32> = (0..n).map(|i| self.best_way(i, FOOD, 1).1.min(12.0).exp()).collect();
        let big: Vec<(f32, usize)> = (0..n).map(|i| {
            let p = &self.people[i];
            p.knows.iter().filter(|k| self.nature.possible_at(k.0, p.place))
                .map(|k| &self.nature.ways[k.0 as usize])
                .filter(|w| usize::from(w.hands) <= crowd[p.place])
                .fold((0.0f32, 1), |b, w| if w.good_for[FOOD] > b.0 { (w.good_for[FOOD], usize::from(w.hands)) } else { b })
        }).collect();
        let whims: Vec<u64> = (0..n).map(|_| self.r.bits()).collect();
        let rounds = if self.lacks(Without::LookingAgain) { 1 } else { LOOKS };
        for round in 0..rounds {
        for place in 0..PLACES {
            for k in (1..here[place].len()).rev() {
                let other = self.r.below(k + 1);
                here[place].swap(k, other);
            }
            for &i in &here[place] {
                // The same whims all season; only what one sees changes.
                let mut r = Rng::new(whims[i]);
                let mut around: Vec<usize> = Vec::with_capacity(8);
                for _ in 0..3 {
                    let j = people_here[place][r.below(people_here[place].len())];
                    if j != i && !around.contains(&j) {
                        around.push(j);
                    }
                }
                if knows_faces && self.people[i].happened.0 != NOTHING {
                    let (_, by, to) = self.people[i].happened;
                    for id in [by, to] {
                        if let Some(&j) = index.get(&id) {
                            if j != i && grown[j] && self.people[j].place == place && !around.contains(&j) {
                                around.push(j);
                            }
                        }
                    }
                }
                if knows_faces {
                    let start = r.below(KNOWN_PEOPLE);
                    let ties = &self.people[i].ties;
                    for k in 0..ties.len() {
                        let id = ties[(start + k) % ties.len()].0;
                        if let Some(&j) = index.get(&id) {
                            if j != i && crowd[place] > 0 && self.people[j].place == place && deed[j] < DEEDS
                                && here[place].contains(&j) && !around.contains(&j)
                            {
                                around.push(j);
                                if around.len() >= 9 {
                                    break;
                                }
                            }
                        }
                    }
                }
                let me = &self.people[i];
                let whim = self.assumed.whim * me.temper.whim;
                let own_whim = r.bell() * whim;
                let thinks = !self.lacks(Without::ThinkingAhead);
                let alone = self.lands[place] * self.best_way(i, FOOD, 1).1.min(12.0).exp();
                let working = self.well_after(i, alone);
                let imagine = |food: f32| if thinks { self.well_after(i, food) - working } else { 0.0 };
                // Those who have come along already are there to be seen.
                let mine = if with_whom[i] == i { together[i] } else { 1 };
                let as_host = if !self.lacks(Without::SeeingGatherings) && mine > 1 {
                    let each = 1.0 / mine as f32;
                    let kept = each + (1.0 - each) * KEEPS[me.keeps];
                    imagine(self.lands[place] * mine as f32 * kept * self.best_way(i, FOOD, mine).1.min(12.0).exp())
                } else { 0.0 };
                let here_and_now = |deed: usize, role: usize| {
                    if minds_situation { me.felt_then[(situation[i] * DEEDS + deed) * ROLES + role] } else { 0.0 }
                };
                let wants_ease = self.wants_ease(i);
                let ease = self.ease_of(me.has.iter());
                let mut best = (me.felt[WORK] + here_and_now(WORK, ANYBODY) + as_host + own_whim, WORK, usize::MAX);
                let mut weigh = |score: f32, deed: usize, whom: usize| {
                    if score > best.0 {
                        best = (score, deed, whom);
                    }
                };
                let curious = 0.05 * me.temper.curiosity;
                // What one can imagine, from the ways one knows oneself: food after each deed.
                let on_the_side = imagine(0.55 * alone);
                let mut imagined = [[0.0f32; 4]; 10];
                let mut counts_on = [0.0f32; 10];
                let (a, b, c) = (r.bell() * whim, r.bell() * whim, r.bell() * whim);
                let one_more = Thing { way: self.best_way(i, EASE, 1).0.map_or(0, |k| me.knows[k].0), until: 0 };
                let made = if thinks {
                    on_the_side + wants_ease * (self.ease_of(me.has.iter().chain([&one_more])) - ease)
                } else { 0.0 };
                weigh(me.felt[MAKE] + here_and_now(MAKE, ANYBODY) + made + c, MAKE, usize::MAX);
                weigh(me.felt[TRY] + here_and_now(TRY, ANYBODY) + on_the_side + curious + a, TRY, usize::MAX);
                weigh(me.felt[MOVE] + here_and_now(MOVE, ANYBODY) + on_the_side - self.assumed.leaving + b, MOVE, usize::MAX);
                for (at, &j) in around.iter().enumerate() {
                    // Dealing with this person has felt good or bad. Which deed that speaks for or
                    // against is not said anywhere: it counts the same for all of them.
                    let tie = me.tie(self.people[j].id);
                    let sees = decided[j] && !self.lacks(Without::SeeingGatherings);
                    let size = if sees { size_seen(together[with_whom[j]]) } else { 0 };
                    let mut in_the_end = me.ends_up[size].round().max(2.0) as usize;
                    if sees {
                        let joins = usize::from(with_whom[i] != with_whom[j]);
                        in_the_end = in_the_end.max(together[with_whom[j]] + joins);
                    }
                    // Someone who can talk can say what they are up to. Otherwise one only knows
                    // what one could do with so many oneself.
                    let says = if self.lacks(Without::Talking) { i } else { with_whom[j] };
                    let root = if self.lacks(Without::Talking) { i } else { with_whom[j] };
                    let (power, takes) = big[root];
                    if !self.lacks(Without::OthersLikeMe) && thinks && takes > 1 {
                        // Would the others here come too, if they were me?
                        let share = me.gets * power.min(12.0).exp();
                        let would = around.iter().filter(|&&k| share > alone_of[k]).count() as f32 / around.len() as f32;
                        let come = (would * (crowd[place] - 1) as f32).min((takes - 1) as f32);
                        in_the_end = in_the_end.max(1 + (me.like_me * come).round() as usize);
                    }
                    counts_on[at] = in_the_end as f32;
                    let as_many = self.lands[place] * self.best_way(says, FOOD, in_the_end).1.min(12.0).exp();
                    imagined[at] = [
                        match deed[with_whom[j]] {
                            WORK if !(sees && with_whom[j] == i) => imagine(me.gets * as_many),
                            _ if !sees => imagine(me.gets * as_many),
                            MOVE => on_the_side,
                            _ => 0.0,
                        },
                        on_the_side,
                        // Food or a thing, whichever one gets hold of.
                        imagine(0.55 * alone + 0.25 * self.people[j].food.clamp(0.0, 3.0))
                            + self.people[j].has.first().map_or(0.0, |t| {
                                let more = self.ease_of(me.has.iter().chain([t])) - ease;
                                if thinks { 0.25 * wants_ease * more } else { 0.0 }
                            }),
                        imagine(0.55 * alone - if me.has.is_empty() { 0.4 } else { 0.2 })
                            - me.has.first().map_or(0.0, |_| {
                                let less = ease - self.ease_of(me.has.iter().skip(1));
                                if thinks { 0.5 * wants_ease * less } else { 0.0 }
                            }),
                    ];
                    let to = role(&self.people, i, j);
                    for (k, with_someone) in [COME_ALONG, WATCH, TAKE, GIVE].into_iter().enumerate() {
                        let mut felt = me.felt[with_someone] + here_and_now(with_someone, to) + tie + imagined[at][k];
                        if with_someone == COME_ALONG && sees {
                            felt += me.felt_by_size[size];
                        }
                        weigh(felt + r.bell() * whim, with_someone, j);
                    }
                }
                let counted_on = around.iter().position(|&j| j == best.2).map_or(0.0, |at| counts_on[at]);
                let expected = match best.1 {
                    WORK => as_host,
                    TRY | MOVE => on_the_side,
                    MAKE => made,
                    other => {
                        let at = around.iter().position(|&j| j == best.2).unwrap_or(0);
                        let k = [COME_ALONG, WATCH, TAKE, GIVE].iter().position(|&d| d == other);
                        imagined[at][k.unwrap_or(0)]
                    }
                };
                (deed[i], whom[i]) = (best.1, best.2);
                self.people[i].imagined = expected;
                self.people[i].counted_on = counted_on;
                decided[i] = true;
                if with_whom[i] != i {
                    together[with_whom[i]] -= 1;
                    with_whom[i] = i;
                }
                if best.1 == COME_ALONG {
                    let with = with_whom[best.2];
                    self.people[i].saw_size = size_seen(together[with]);
                    if with != i {
                        with_whom[i] = with;
                        together[with] += 1;
                    }
                }
            }
        }
        if round + 1 < rounds {
            // Who is with whom by now.
            together.fill(1);
            for i in 0..n {
                let (mut at, mut steps) = (i, 0);
                while deed[at] == COME_ALONG && steps < 64 {
                    at = whom[at];
                    steps += 1;
                }
                with_whom[i] = if steps < 64 { at } else { i };
            }
            for i in 0..n {
                if with_whom[i] != i {
                    together[with_whom[i]] += 1;
                }
            }
        }
        }

        // Who ends up with whom. Coming along with someone who moves means moving.
        // People who come along with each other are a group too. Chance decides who starts.
        let mut seen_from = vec![usize::MAX; n];
        for i in 0..n {
            let mut at = i;
            while deed[at] == COME_ALONG && seen_from[at] == usize::MAX {
                seen_from[at] = i;
                at = whom[at];
            }
            if deed[at] == COME_ALONG && seen_from[at] == i {
                let mut round = vec![at];
                let mut next = whom[at];
                while next != at {
                    round.push(next);
                    next = whom[next];
                }
                deed[round[self.r.below(round.len())]] = WORK;
            }
        }
        let chosen = deed.clone();
        for i in (0..n).filter(|&i| grown[i]) {
            let to = match whom[i] {
                j if [COME_ALONG, WATCH, TAKE, GIVE].contains(&chosen[i]) && j < n => role(&self.people, i, j),
                _ => ANYBODY,
            };
            let what = chosen[i] * ROLES + to;
            let p = &mut self.people[i];
            p.acted = [situation[i] * WAYS_TO_ACT + what, p.acted[0], p.acted[1]];
            let act = Act { who: p.id, place: p.place as u8, situation: situation[i] as u8, what: what as u16 };
            for (k, (from, to)) in self.write_down.into_iter().enumerate() {
                if from < now && now <= to {
                    self.acts[k].push(act);
                }
            }
        }
        let mut host = vec![usize::MAX; n];
        let mut goes_to: Vec<Option<usize>> = vec![None; n];
        for i in (0..n).filter(|&i| deed[i] == MOVE) {
            goes_to[i] = Some(Nature::next_to(self.people[i].place, self.r.below(4)));
        }
        for i in 0..n {
            if chosen[i] != COME_ALONG {
                continue;
            }
            let mut with = whom[i];
            while chosen[with] == COME_ALONG {
                with = whom[with];
            }
            match chosen[with] {
                WORK if with != i => host[i] = with,
                MOVE => {
                    goes_to[i] = goes_to[with];
                    host[i] = with;
                }
                _ => {}
            }
        }
        let mut team = vec![1usize; n];
        for i in 0..n {
            if host[i] != usize::MAX && chosen[host[i]] == WORK {
                team[host[i]] += 1;
            }
        }
        // What a host leaves to each of those who came along.
        let mut left = vec![0.0f32; n];
        if counting {
            self.count_company(&here, &chosen, &host, &team, &big);
        }

        // Work, and what becomes of it.
        // The land answers to skill, but not without end: the more is taken, the less is left.
        let mut taken = [0.0f32; PLACES];
        for i in (0..n).filter(|&i| self.is_grown(i)) {
            taken[self.people[i].place] += self.best_way(i, FOOD, team[i]).1.min(12.0).exp();
        }
        let lands: [f32; PLACES] = std::array::from_fn(|p| {
            let many = crowd[p].max(1) as f32;
            let pressure = many * (taken[p] / many).max(1.0).powf(1.0 - self.assumed.answers);
            self.assumed.plenty * self.nature.rich[p] * self.year[p] / (1.0 + pressure / self.assumed.room)
        });
        self.lands = lands;
        let lands_then: Vec<f32> = (0..n).map(|i| lands[self.people[i].place]).collect();
        let before: Vec<f32> = self.people.iter().map(|p| p.food).collect();
        let mut gain = vec![0.0f32; n];
        let mut company = vec![0.0f32; n];
        for i in 0..n {
            let place = self.people[i].place;
            let land = lands[place];
            if !self.is_grown(i) {
                let age = now - self.people[i].born;
                if age > 6 * YEAR as i64 {
                    gain[i] += 0.3 * land;
                }
                continue;
            }
            let works = chosen[i] == WORK || (chosen[i] == COME_ALONG && host[i] == usize::MAX);
            if works {
                let (at, power) = self.best_way(i, FOOD, team[i]);
                self.use_way(i, at);
                self.people[i].using = at.map_or(0, |k| self.people[i].knows[k].0);
                self.people[i].shows = self.people[i].using;
                let made = team[i] as f32 * land * power.min(12.0).exp();
                if team[i] > 1 {
                    let (each, keep) = (1.0 / team[i] as f32, KEEPS[self.people[i].keeps]);
                    let kept = each + (1.0 - each) * keep;
                    gain[i] += made * kept;
                    left[i] = made * (1.0 - kept) / (team[i] - 1) as f32;
                    company[i] = 1.0;
                } else {
                    gain[i] += made;
                }
            } else if chosen[i] != COME_ALONG || goes_to[i].is_some() {
                // Half the season is left for looking after oneself.
                let (at, power) = self.best_way(i, FOOD, 1);
                self.use_way(i, at);
                gain[i] += 0.55 * land * power.min(12.0).exp();
            }
            if host[i] != usize::MAX {
                company[i] = 1.0;
                self.watch(i, host[i], 0.4);
            }
            let (at, _) = self.best_way(i, SAFETY, 1);
            self.use_way(i, at);
        }

        for i in (0..n).filter(|&i| host[i] != usize::MAX) {
            gain[i] += left[host[i]];
        }

        // Who was given something or had it taken, by whom last, and how often.
        let mut given = vec![(usize::MAX, 0u32); n];
        let mut taken_from = vec![(usize::MAX, 0u32); n];
        let mut takings: Vec<Vec<(usize, usize)>> = vec![Vec::new(); PLACES];
        // Everything else one can do with a season.
        for i in 0..n {
            match chosen[i] {
                TRY => self.try_something(i),
                WATCH => {
                    self.watch(i, whom[i], 1.0);
                    company[i] = 0.5;
                }
                MAKE => {
                    let (at, _) = self.best_way(i, EASE, 1);
                    self.use_way(i, at);
                    let way = at.map_or(0, |k| self.people[i].knows[k].0);
                    self.people[i].shows = way;
                    self.keep(i, Thing { way, until: now + self.assumed.things_last as i64 });
                }
                GIVE => {
                    let j = whom[i];
                    let before = self.well_off(j);
                    let things = self.people[i].has.len();
                    if things > 0 && self.r.chance(0.5) {
                        let k = self.r.below(things);
                        let thing = self.people[i].has.swap_remove(k);
                        self.keep(j, thing);
                    } else if self.people[i].food > 0.5 {
                        self.people[i].food -= 0.4;
                        self.people[j].food += 0.4;
                    } else {
                        continue;
                    }
                    company[i] = 1.0;
                    given[j] = (i, given[j].1 + 1);
                    let better = self.well_off(j) - before;
                    self.was_treated(j, i, better);
                }
                TAKE => {
                    let j = whom[i];
                    let force = |life: &mut Self, k: usize| {
                        let (at, power) = life.best_way(k, FORCE, 1);
                        life.use_way(k, at);
                        (power.min(6.0) + 0.3 * life.people[k].well()).exp()
                    };
                    let (mine, theirs) = (force(self, i), force(self, j));
                    taken_from[j] = (i, taken_from[j].1 + 1);
                    takings[self.people[i].place].push((i, j));
                    if self.r.chance(mine * mine / (mine * mine + theirs * theirs)) {
                        let before = self.well_off(j);
                        let things = self.people[j].has.len();
                        if things > 0 && self.r.chance(0.5) {
                            let k = self.r.below(things);
                            let thing = self.people[j].has.swap_remove(k);
                            self.keep(i, thing);
                        } else {
                            let loot = (0.5 * self.people[j].food).clamp(0.0, 1.5);
                            self.people[j].food -= loot;
                            self.people[i].food += loot;
                        }
                        self.people[j].hurt += 0.5;
                        let worse = self.well_off(j) - before - 0.25;
                        self.was_treated(j, i, worse);
                    } else {
                        self.people[i].hurt += 0.5;
                        self.people[j].hurt += 0.2;
                        self.was_treated(j, i, -0.1);
                    }
                }
                _ => {}
            }
        }

        // Children are fed by a parent, as by nature, and watch whoever is around.
        let mut child_well: Vec<(f32, f32)> = vec![(0.0, 0.0); n];
        for i in 0..n {
            if self.is_grown(i) {
                continue;
            }
            let (a, b) = self.people[i].parents;
            let parent = [a, b].iter().find_map(|id| index.get(id)).copied();
            let needs = (0.6 - gain[i]).max(0.0);
            if let Some(p) = parent {
                let fed = needs.min((self.people[p].food + gain[p]).max(0.0));
                self.people[p].food -= fed;
                gain[i] += fed;
                let well = self.people[i].well();
                child_well[p].0 += well;
                child_well[p].1 += 1.0;
                self.people[i].place = self.people[p].place;
            }
            let place = self.people[i].place;
            let model = match parent {
                Some(p) if self.r.chance(0.5) => Some(p),
                _ => self.r.pick(&here[place]).copied(),
            };
            if let Some(model) = model {
                self.watch(i, model, 0.6);
            }
        }

        let more_to_want = f32::from(!self.lacks(Without::MoreToWant));
        if more_to_want > 0.0 {
            for i in (0..n).filter(|&i| grown[i]) {
                let (a, b) = self.people[i].parents;
                for p in [a, b].iter().filter_map(|id| index.get(id)) {
                    child_well[*p].0 += self.people[i].well();
                    child_well[*p].1 += 1.0;
                }
            }
        }
        // Everyone, from birth on, sees others do many things in a season. How those feel about what
        // they do shows, and rubs off, with mistakes.
        if !self.lacks(Without::PickingUpHabits) && !self.lacks(Without::Watching) {
            for i in 0..n {
                let place = self.people[i].place;
                for _ in 0..self.assumed.sees as usize {
                    let Some(&j) = self.r.pick(&here[place]) else { break };
                    let act = self.people[j].acted[0];
                    if j == i || act == usize::MAX || !self.r.chance(self.assumed.copying) {
                        continue;
                    }
                    let theirs = self.people[j].felt_then[act] + 0.02 * self.r.bell();
                    let mine = &mut self.people[i].felt_then[act];
                    *mine += 0.5 * (theirs - *mine);
                }
            }
        }
        // What everyone was part of or saw, for the next season. One's own matters more.
        for i in (0..n).filter(|&i| grown[i]) {
            let (place, id) = (self.people[i].place, |k: usize| self.people[k].id);
            let seen = takings[place].len();
            let sees = 1.0 - (1.0 - (7.0 / crowd[place].max(1) as f32).min(1.0)).powi(seen as i32);
            self.people[i].happened = if taken_from[i].1 > 0 {
                (WAS_TAKEN_FROM, id(taken_from[i].0), id(i))
            } else if given[i].1 > 0 {
                (WAS_GIVEN, id(given[i].0), id(i))
            } else if seen > 0 && self.r.chance(sees) {
                let (by, to) = takings[place][self.r.below(seen)];
                if by == i { (NOTHING, 0, 0) } else { (SAW_TAKING, self.people[by].id, self.people[to].id) }
            } else {
                (NOTHING, 0, 0)
            };
        }
        // How the season felt, and what one makes of that.
        let keeps_of: Vec<usize> = self.people.iter().map(|p| p.keeps).collect();
        for i in 0..n {
            let eats = if self.is_grown(i) { 1.0 } else { 0.5 };
            self.people[i].food = (self.people[i].food + gain[i] - eats).min(4.0);
            if !self.is_grown(i) {
                continue;
            }
            let t = self.people[i].temper;
            let ease = self.wants_ease(i) * self.ease_of(self.people[i].has.iter());
            let dealt = (0.5 * ((team[i] - 1) as f32 + given[i].1 as f32 - taken_from[i].1 as f32)).tanh();
            let children = if child_well[i].1 > 0.0 { child_well[i].0 / child_well[i].1 } else { 0.0 };
            let me = &mut self.people[i];
            let hunger = if me.food < 0.0 { 0.5 } else { 0.0 };
            me.lean = (0.99 * me.lean).max(1.0 - gain[i]);
            me.valued = 0.8 * me.valued + 0.2 * dealt;
            let worry = (4.0 * me.lean - me.food).clamp(0.0, 4.0) / 4.0;
            let wants = feelings * more_to_want
                * (self.assumed.others_count * t.valued * me.valued - self.assumed.worry_counts * t.worry * worry);
            let felt = me.well() - hunger + ease + wants
                + feelings * (0.1 * t.company * company[i] + 0.2 * t.care * children)
                - 0.5 * me.hurt * (1.0 + feelings * 0.5 * t.resentment);
            me.hurt = 0.0;
            let beyond = felt - me.usual - me.imagined + 0.2 * (me.food.min(4.0) - before[i].min(4.0));
            me.usual += 0.1 * (felt - me.usual);
            let rate = (self.assumed.learning * t.learning).min(0.8);
            for d in 0..DEEDS {
                me.lately[d] = 0.8 * me.lately[d] + f32::from(d == chosen[i]);
                me.felt[d] += rate * me.lately[d].min(1.0) * 0.5 * (beyond - me.felt[d]);
            }
            // What one did counts for what it brings now, and a little for what comes of it later.
            for (k, late) in me.acted.into_iter().zip([1.0, 0.5, 0.25]) {
                if k != usize::MAX {
                    let deed = k % WAYS_TO_ACT / ROLES;
                    me.felt_then[k] += rate * late * (beyond - me.felt[deed] - me.felt_then[k]);
                }
            }
            if chosen[i] == COME_ALONG {
                let k = me.saw_size;
                let h = host[i];
                if h != usize::MAX && team[h] > 1 && me.counted_on > 1.5 {
                    let came = ((team[h] - 1) as f32 / (me.counted_on - 1.0)).min(1.0);
                    me.like_me += rate * (came - me.like_me);
                }
                if h != usize::MAX && team[h] > 1 {
                    me.ends_up[k] += rate * (team[h] as f32 - me.ends_up[k]);
                    me.gets += rate * ((1.0 - KEEPS[keeps_of[h]]) - me.gets);
                }
                me.felt_by_size[k] += rate * (beyond - me.felt[COME_ALONG] - me.felt_by_size[k]);
            }
            me.did[chosen[i]] += 1;
            me.followed = 0.8 * me.followed + (team[i] - 1) as f32;
            if team[i] > 1 {
                let k = me.keeps;
                me.keeping_felt[k] += rate * (beyond - me.keeping_felt[k]);
                if self.r.chance(0.1) {
                    me.keeps = (0..KEEPS.len()).fold(k, |b, c| {
                        if me.keeping_felt[c] + self.r.bell() * self.assumed.whim * 0.3 > me.keeping_felt[b] { c } else { b }
                    });
                }
            }
            if !self.lacks(Without::KnownFaces) && host[i] != usize::MAX {
                let (h, mine) = (host[i], self.people[i].id);
                let id = self.people[h].id;
                self.people[i].remember_person(id, beyond, rate);
                let theirs = 0.5 * (self.people[h].well() - self.people[h].usual);
                self.people[h].remember_person(mine, theirs, rate);
            }
            if host[i] != usize::MAX {
                self.people[i].last_host = self.people[host[i]].id;
            }
            if let Some(to) = goes_to[i] {
                self.people[i].place = to;
            }
        }
        let used: Vec<u32> = self.people.iter().map(|p| p.using).collect();
        self.births_and_deaths(&here, counting);
        // Children do not choose what they do yet, so they are not counted here.
        let mut c = Counted::default();
        for i in (0..n).filter(|&i| grown[i]) {
            c.did[chosen[i]] += 1.0;
            let came = chosen[i] == COME_ALONG && host[i] != usize::MAX && chosen[host[i]] == WORK;
            let alone = chosen[i] == COME_ALONG && host[i] == usize::MAX;
            let hosts = chosen[i] == WORK && team[i] > 1;
            c.worked += f64::from(chosen[i] == WORK || came || alone);
            if came || hosts {
                let host = if came { host[i] } else { i };
                c.worked_together += 1.0;
                c.more_than_alone += f64::from((gain[i] / (lands_then[i] * alone_of[i])).max(0.01).ln());
                if self.nature.ways[used[host] as usize].hands > 1 {
                    c.worked_big += 1.0;
                    c.big_groups += f64::from(hosts);
                }
            }
        }
        let now = [c.worked, c.worked_big, c.big_groups];
        (0..3).for_each(|k| self.lately_worked[k] += now[k]);
        if self.now % (10 * YEAR as i64) == 0 {
            self.take_stock();
        }
        if counting {
            let all = &mut self.counted;
            (0..DEEDS).for_each(|d| all.did[d] += c.did[d]);
            all.worked += c.worked;
            all.worked_together += c.worked_together;
            all.more_than_alone += c.more_than_alone;
            all.worked_big += c.worked_big;
            all.big_groups += c.big_groups;
            all.person_seasons += self.people.len() as f64;
            all.well += self.people.iter().map(|p| f64::from(p.well())).sum::<f64>();
        }
    }

    fn count_company(&mut self, here: &[Vec<usize>], chosen: &[usize], host: &[usize], team: &[usize], big: &[(f32, usize)]) {
        for grown in here.iter().filter(|h| h.len() >= 6) {
            let c = &mut self.counted;
            let mut came = 0usize;
            let usual = grown.iter().map(|&i| f64::from(big[i].0)).sum::<f64>() / grown.len() as f64;
            let mut with = HashMap::<usize, usize>::new();
            for &i in grown {
                if team[i] > 1 {
                    c.groups += 1.0;
                    c.group_size += team[i] as f64;
                    c.kept[self.people[i].keeps] += 1.0;
                }
                if host[i] == usize::MAX || chosen[host[i]] != WORK {
                    continue;
                }
                came += 1;
                *with.entry(host[i]).or_default() += 1;
                c.came_along += 1.0;
                c.knew_more += f64::from(big[host[i]].0) - usual;
                let last = self.people[i].last_host;
                let is_here = grown.iter().any(|&j| self.people[j].id == last && team[j] > 1);
                let could_go_with = grown.iter().filter(|&&j| team[j] > 1).count();
                if is_here && could_go_with > 1 {
                    c.had_a_choice += 1.0;
                    c.same_again += f64::from(self.people[host[i]].id == last);
                    c.same_by_chance += 1.0 / could_go_with as f64;
                }
            }
            if came >= 4 {
                c.gatherings += 1.0;
                c.most_followed += *with.values().max().unwrap_or(&0) as f64 / came as f64;
                let could: Vec<usize> = grown.iter().copied().filter(|&j| chosen[j] == WORK).collect();
                let mut by_chance = HashMap::<usize, usize>::new();
                for _ in 0..came {
                    *by_chance.entry(self.r.below(could.len().max(1))).or_default() += 1;
                }
                c.most_by_chance += *by_chance.values().max().unwrap_or(&0) as f64 / came as f64;
            }
        }
    }

    fn births_and_deaths(&mut self, here: &[Vec<usize>], counting: bool) {
        let now = self.now;
        let mut dead = vec![false; self.people.len()];
        for i in 0..self.people.len() {
            let age = (now - self.people[i].born) as f32 / YEAR as f32;
            let (_, safe) = self.best_way(i, SAFETY, 1);
            let old = (0.1 * (age - self.assumed.lifespan)).min(0.0).exp() * 0.05
                + 0.05 * f32::from(age > self.assumed.lifespan);
            let risk = self.assumed.danger * (-safe).exp() * if age < 5.0 { 4.0 } else { 1.0 } + old;
            let starving = if self.people[i].food < -1.0 { 0.5 } else { 0.0 };
            dead[i] = self.r.chance(risk + starving);
        }
        for place in 0..PLACES {
            let grown: Vec<usize> = here[place].iter().copied()
                .filter(|&i| !dead[i] && self.people[i].place == place).collect();
            for &i in &grown {
                let age = (now - self.people[i].born) as f32 / YEAR as f32;
                let ready = age > 16.0 && age < 45.0 && self.people[i].food > 1.8
                    && now - self.people[i].last_child > 10;
                if !ready || grown.len() < 2 || !self.r.chance(0.12) {
                    continue;
                }
                if self.people.len() >= MOST_PEOPLE {
                    self.was_full = true;
                    continue;
                }
                let others = (0..3).map(|_| grown[self.r.below(grown.len())]).filter(|&j| j != i);
                let others: Vec<usize> = others.collect();
                let liked = others.iter().copied()
                    .max_by(|&a, &b| {
                        let tie = |j: usize| self.people[i].tie(self.people[j].id);
                        tie(a).total_cmp(&tie(b))
                    });
                let Some(j) = liked else { continue };
                let spread = if self.lacks(Without::InheritedNature) { 0.0 } else { self.assumed.variation };
                let (a, b) = (self.people[i].temper, self.people[j].temper);
                let temper = if spread == 0.0 {
                    // Everybody is born with the usual nature, spread as among the first people.
                    let usual = Temper::USUAL;
                    Temper::child_of(&usual, &usual, 0.3, &mut self.r)
                } else {
                    Temper::child_of(&a, &b, spread, &mut self.r)
                };
                let parents = (self.people[i].id, self.people[j].id);
                self.people[i].food -= 0.8;
                self.people[i].last_child = now;
                self.add(place, parents, temper, now);
                dead.push(false);
            }
        }
        if counting {
            self.count_successions(here, &dead);
        }
        let mut k = 0;
        self.people.retain(|_| {
            k += 1;
            !dead[k - 1]
        });
        let forget = self.assumed.forgetting as i64;
        for p in &mut self.people {
            p.knows.retain(|w| now - w.1 <= forget);
        }
    }

    fn count_successions(&mut self, here: &[Vec<usize>], dead: &[bool]) {
        let now = self.now;
        for (place, grown) in here.iter().enumerate() {
            let most = grown.iter().copied()
                .max_by(|&a, &b| self.people[a].followed.total_cmp(&self.people[b].followed));
            let Some(top) = most else { continue };
            for &i in grown.iter().filter(|&&i| dead[i]) {
                let did = self.people[i].did;
                let all: u32 = did.iter().sum();
                if all >= 40 {
                    let sum: f64 = self.counted.did.iter().sum();
                    let mut by_chance = [0u32; DEEDS];
                    for _ in 0..all {
                        let mut at = f64::from(self.r.part()) * sum;
                        let d = (0..DEEDS).find(|&d| {
                            at -= self.counted.did[d];
                            at < 0.0
                        });
                        by_chance[d.unwrap_or(0)] += 1;
                    }
                    self.counted.lives += 1.0;
                    self.counted.own_variety += variety(&did);
                    self.counted.chance_variety += variety(&by_chance);
                }
            }
            if dead[top] && self.people[top].followed > 4.0 && grown.len() >= 8 {
                let id = self.people[top].id;
                let is_child = |&&i: &&usize| self.people[i].parents.0 == id || self.people[i].parents.1 == id;
                let children = grown.iter().filter(is_child).count() as f32;
                if children > 0.0 {
                    self.awaited.push((place, id, now + 8, children / (grown.len() - 1) as f32));
                }
            }
        }
        let due: Vec<_> = self.awaited.iter().copied().filter(|a| a.2 <= now).collect();
        self.awaited.retain(|a| a.2 > now);
        for (place, id, _, by_chance) in due {
            let next = self.people.iter().filter(|p| p.place == place && p.followed > 0.0)
                .max_by(|a, b| a.followed.total_cmp(&b.followed));
            if let Some(next) = next {
                self.counted.successions += 1.0;
                self.counted.child_by_chance += f64::from(by_chance);
                self.counted.child_followed += f64::from(next.parents.0 == id || next.parents.1 == id);
            }
        }
    }

    fn take_stock(&mut self) {
        let grown: Vec<usize> = (0..self.people.len()).filter(|&i| self.is_grown(i)).collect();
        let many = grown.len().max(1) as f32;
        let (mut depth, mut power) = (0.0, 0.0);
        let mut alive = std::collections::HashSet::new();
        let mut keeping = [(0.0f32, 0.0f32); PLACES];
        for &i in &grown {
            let p = &self.people[i];
            let using = &self.nature.ways[p.using as usize];
            depth += f32::from(using.depth);
            power += if p.using == 0 { 0.0 } else { using.good_for[FOOD] };
            alive.extend(p.knows.iter().map(|k| k.0));
            if p.followed > 0.5 {
                keeping[p.place].0 += KEEPS[p.keeps] * p.followed;
                keeping[p.place].1 += p.followed;
            }
        }
        let [worked, big, groups] = std::mem::take(&mut self.lately_worked);
        self.history.push(Then {
            for_big: (big / worked.max(1.0)) as f32,
            big_size: (big / groups.max(1.0)) as f32,
            depth: depth / many,
            food_power: power / many,
            ways_alive: alive.len(),
            keeping: keeping.map(|(sum, n)| (n > 2.0).then(|| sum / n)),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lived(seed: u64, without: Without, seasons: u32) -> Life {
        let mut life = Life::new(seed, 0, [without, Without::Nothing], 0);
        (0..seasons).for_each(|_| life.season());
        life
    }

    #[test]
    fn the_same_seed_gives_the_same_life() {
        let [a, b] = [0, 1].map(|_| lived(3, Without::Nothing, 400));
        let all = |l: &Life| -> Vec<_> {
            l.people.iter().map(|p| (p.id, p.food.to_bits(), p.knows.clone())).collect()
        };
        assert!(!a.people.is_empty());
        assert_eq!(all(&a), all(&b));
    }

    #[test]
    fn nobody_is_born_knowing_or_preferring_anything() {
        let life = lived(3, Without::Nothing, 400);
        let newborn: Vec<_> = life.people.iter().filter(|p| p.born == life.now).collect();
        assert!(!newborn.is_empty(), "nobody was born in the last season");
        for p in newborn {
            assert!(p.knows.is_empty() && p.ties.is_empty());
            assert_eq!(p.felt, [0.0; DEEDS]);
            assert!(p.felt_then.iter().all(|f| *f == 0.0) && p.has.is_empty());
        }
    }

    #[test]
    fn what_is_left_out_is_really_gone() {
        let deepest = |w| {
            let life = lived(3, w, 400);
            let ways = life.people.iter().flat_map(|p| &p.knows);
            ways.map(|k| life.nature.ways[k.0 as usize].depth).max().unwrap_or(0)
        };
        assert!(deepest(Without::Nothing) > 0);
        assert_eq!(deepest(Without::PuttingTogether), 0);
        let light = lived(3, Without::HeavyThings, 400);
        assert!(light.nature.ways.iter().all(|w| w.hands == 1));
        let strangers = lived(3, Without::KnownFaces, 400);
        assert!(strangers.people.iter().all(|p| p.ties.is_empty()));
    }

    #[test]
    fn heads_hold_only_so_much() {
        let life = lived(5, Without::Nothing, 800);
        let most = life.assumed.memory as usize;
        assert!(life.people.iter().all(|p| p.knows.len() <= most && p.ties.len() <= KNOWN_PEOPLE));
    }
    #[test]
    fn only_work_by_grown_people_counts_as_work() {
        let mut life = Life::new(3, 0, [Without::Nothing; 2], 0);
        let mut grown = 0.0;
        for _ in 0..400 {
            life.now += 1;
            grown += (0..life.people.len()).filter(|&i| life.is_grown(i)).count() as f64;
            life.now -= 1;
            life.season();
        }
        let c = &life.counted;
        assert_eq!(c.did.iter().sum::<f64>(), grown);
        assert!(0.0 < c.worked_big && c.worked_big <= c.worked_together);
        assert!(c.worked_together <= c.worked && c.worked <= c.did[WORK] + c.did[COME_ALONG]);
        assert_eq!(lived(3, Without::HeavyThings, 400).counted.worked_big, 0.0);
    }
}
