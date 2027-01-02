//! Simple worlds that are all different: a few places, things to handle, and hands.
//!
//! What a body can do is the same everywhere. What comes of it is drawn for each world and told to
//! nobody; even the numbers that stand for looks and deeds are shuffled. There is no giving and no
//! taking from someone: one can pick up anything within reach and put down anything anywhere.
//!
//! What is made stays until it wears out, whoever made it, and can be used by people who could not
//! make it. What two things give together follows one short rule, and there is no last step.

use mind_core::v2::{
    mix64, ActionOption, PerceivedEntity, UniversalObservation, ENTITY_FEAT_DIM, SELF_FEAT_DIM,
};
use std::collections::HashMap;
use world_core::SeededRng;

pub const PLACES: usize = 6;
pub const MOST_PEOPLE: usize = 120;
/// Things that are there by nature.
pub const RAW: usize = 6;
/// A look is this many numbers.
pub const LOOKS: usize = 7;
/// So many different things, and so many people, one can take in at a glance.
const SEES_THINGS: usize = 14;
const SEES_PEOPLE: usize = 10;
/// The most food one can eat in a moment.
const MOUTHFUL: f32 = 0.25;
/// Places are seen as things too. Their handles start here.
const PLACE_HANDLE: usize = 1 << 30;

/// What a body can do. Each world has its own numbers for these.
pub const REST: usize = 0;
pub const PICK_UP: usize = 1;
pub const PUT_DOWN: usize = 2;
pub const USE_ON_SELF: usize = 3;
pub const PUT_TOGETHER: usize = 4;
pub const WORK_ON: usize = 5;
pub const GO: usize = 6;
pub const SHOW: usize = 7;
pub const DEEDS: usize = 8;
pub const DEED_NAMES: [&str; DEEDS] =
    ["REST", "PICK_UP", "PUT_DOWN", "USE_ON_SELF", "PUT_TOGETHER", "WORK_ON", "GO", "SHOW"];

/// What people are born with, each as a strength where 1 is usual. The land uses the feelings;
/// the rest is handed to whatever mind lives in the body.
pub const BORN_WITH: [&str; 10] =
    ["company", "care", "resentment", "curiosity", "whim", "patience", "learning", "likeness", "watching", "following"];
const COMPANY: usize = 0;
const CARE: usize = 1;
const RESENTMENT: usize = 2;
const FOLLOWING: usize = 9;

/// A kind of thing. Nobody is ever told any of this except the look.
#[derive(Clone, Debug)]
pub struct Kind {
    pub look: [f32; LOOKS],
    /// How well it feeds, and how much it helps, both as powers of e.
    pub food: f32,
    pub help: f32,
    /// Stays where it is, and is not used up when something is put together with it.
    pub firm: bool,
    /// How much effort opens it, in people, if it can be opened, and what is then inside.
    pub hands: f32,
    pub inside: Option<(u32, u8)>,
    /// How many steps from what nature gives.
    pub steps: u16,
    /// What it was made of: what was held, and what it was put together with. Or what was opened.
    pub from: Option<(u32, Option<u32>)>,
}

impl Kind {
    /// What eating a whole one gives, or if negative, how much it hurts.
    pub fn feeds(&self) -> f32 {
        match self.food {
            f if f > 0.0 => (0.12 * f.exp()).min(6.0),
            f if f > -0.3 => 0.03,
            f => (0.15 * f).max(-0.3),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub handle: usize,
    pub kind: u32,
    /// How much of it is left.
    pub left: f32,
    pub until: u64,
    /// Who made it, if anybody did. Only for looking at afterwards; nobody in the world is told.
    pub made_by: u64,
}

/// Everything about a world that would otherwise have to be picked by hand.
#[derive(Clone, Debug)]
pub struct Assumed {
    pub plenty: f32,
    pub surprise: f32,
    pub drag: f32,
    /// How many hands the big thing takes, and how much more than a share it holds.
    pub hands: f32,
    pub bigger: f32,
    /// How often two things hold together at all.
    pub fits: f32,
    /// How often what is put together stays in its place, and how often it takes several to finish.
    pub firm: f32,
    pub heavy: f32,
    /// How clearly a look shows what a thing is good for.
    pub telling: f32,
    pub hunger: f32,
    pub danger: f32,
    pub lifespan: f32,
    pub things_last: f32,
    /// How much company, the state of one's children and being treated badly count next to one's own body.
    pub company: f32,
    pub care: f32,
    pub resentment: f32,
    /// How much children differ from their parents.
    pub variation: f32,
    /// How strongly those who come first are drawn to do what others do.
    pub following: f32,
    /// How tiring moving to another place is.
    pub travel: f32,
}

impl Assumed {
    fn drawn(r: &mut SeededRng) -> Self {
        let mut b = |lo, hi| r.next_range_f32(lo, hi);
        Self {
            plenty: b(0.8, 1.8),
            surprise: b(0.15, 0.45),
            drag: b(0.05, 0.3),
            hands: b(2.0, 5.0).floor(),
            bigger: b(1.2, 2.5),
            fits: b(0.1, 0.5),
            firm: b(0.15, 0.4),
            heavy: b(0.05, 0.3),
            telling: b(0.4, 0.9),
            hunger: b(0.010, 0.018),
            danger: b(0.0001, 0.0006),
            lifespan: b(600.0, 1000.0),
            things_last: b(200.0, 3000.0),
            company: b(0.0, 0.015),
            care: b(0.1, 1.0),
            resentment: b(0.0, 0.2),
            variation: b(0.03, 0.2),
            following: 1.0,
            travel: 0.02,
        }
    }
}

/// Parts of a world that can be left out to see what they do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// Nobody can see what others do or how they are.
    pub seeing_deeds: bool,
    /// What is put together falls apart right away when nobody holds it.
    pub lasting_things: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    None,
    Thing(usize, u32),
    Person(usize, u64),
    Place(usize),
}

/// Something that happened, to be read afterwards. Nobody in the world gets to see this.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub when: u64,
    pub who: u64,
    pub place: u8,
    pub deed: u8,
    /// Who it was done to or with, if anybody, and the kind of thing it was about.
    pub whom: u64,
    pub kind: Option<u32>,
    /// What came of it, if something did.
    pub became: Option<u32>,
    /// For working on something big: how many were at it. For eating: how much it fed.
    pub amount: f32,
    /// Who made the thing that was used, if anybody did. For working on something big in vain: which.
    pub made_by: u64,
}

#[derive(Clone, Debug)]
pub struct Person {
    pub id: u64,
    pub alive: bool,
    pub born: i64,
    pub place: usize,
    pub parents: (u64, u64),
    pub generation: u32,
    pub energy: f32,
    pub integrity: f32,
    pub stamina: f32,
    pub holds: Option<Thing>,
    pub nature: [f32; BORN_WITH.len()],
    /// Still carried around by this person.
    carried_by: Option<usize>,
    last_child: i64,
    pub chose: (usize, Target),
    /// Has begun with it, for all to see.
    begun: bool,
    pub did: (usize, Target),
    harmed_by: u64,
    helped_by: u64,
    was_well: f32,
    children_were: f32,
    feels: [f32; 4],
}

impl Person {
    pub fn comfort(&self) -> f32 {
        let fed = 1.0 - (1.0 - self.energy.clamp(0.0, 1.0)).powi(2);
        0.6 * fed + 0.25 * self.integrity + 0.15 * self.stamina
    }

    /// Who carries this child around, as an index. Only to look at from outside, like the next one.
    pub fn is_carried_by(&self) -> Option<usize> {
        self.carried_by
    }

    /// How the last moment felt: getting better or worse, company, how one's children are doing, and
    /// being treated badly.
    pub fn felt(&self) -> [f32; 4] {
        self.feels
    }
}

#[derive(Clone)]
pub struct SimpleLand {
    pub seed: u64,
    pub tick: u64,
    pub ideal: bool,
    pub assumed: Assumed,
    pub left_out: LeftOut,
    pub kinds: Vec<Kind>,
    known: HashMap<(u32, u32), Option<u32>>,
    pub people: Vec<Person>,
    /// What lies at each place.
    pub things: Vec<Vec<Thing>>,
    /// How many of each raw thing come up at each place in a moment.
    pub grows: [[f32; RAW]; PLACES],
    /// This world's own numbers for deeds, and where each part of a look is found.
    pub number_of: [u8; DEEDS],
    spot_of: [usize; SELF_FEAT_DIM],
    /// How what a thing is good for shows in its look.
    shows_as: [[f32; 4]; LOOKS],
    r: SeededRng,
    next_id: u64,
    next_handle: usize,
    pub births: Vec<(usize, u32)>,
    /// Who showed something to whom in the moment that just passed, as `(from, to)`.
    pub shown: Vec<(usize, usize)>,
    /// Written down only if wanted.
    pub write_down: bool,
    pub events: Vec<Event>,
}

fn shuffled<const N: usize>(r: &mut SeededRng) -> [usize; N] {
    let mut all: [usize; N] = std::array::from_fn(|k| k);
    for k in (1..N).rev() {
        all.swap(k, r.next_range_usize(k + 1));
    }
    all
}

impl SimpleLand {
    /// The same `seed` is the same land. It can be settled again with other `luck`.
    pub fn new(seed: u64, luck: u64, founders: usize, left_out: LeftOut) -> Self {
        Self::with_mode(seed, luck, seed, founders, left_out, false)
    }

    /// As `new`, with the numbers for looks and deeds shuffled by `numbers`.
    pub fn with_numbers(seed: u64, luck: u64, numbers: u64, founders: usize, left_out: LeftOut) -> Self {
        Self::with_mode(seed, luck, numbers, founders, left_out, false)
    }

    /// As `with_numbers`, optionally using cleaner cooperation/crafting physics (`ideal`).
    /// Verb IDs, feature indices, looks, and combination tables remain randomly shuffled per seed.
    pub fn with_mode(seed: u64, luck: u64, numbers: u64, founders: usize, left_out: LeftOut, ideal: bool) -> Self {
        let mut r = SeededRng::from_seed(mix64(seed ^ 0x51a9_1e));
        let mut assumed = Assumed::drawn(&mut r);
        assumed.following = SeededRng::from_seed(mix64(seed ^ 0xf0_110e)).next_range_f32(-1.2, 1.2).exp();
        assumed.travel = SeededRng::from_seed(mix64(seed ^ 0x7a7e_1)).next_range_f32(0.04, 0.15);
        if ideal {
            let mut ir = SeededRng::from_seed(mix64(seed ^ 0x1dea_1));
            assumed.hands = ir.next_range_f32(2.0, 4.0).floor();
            assumed.bigger = ir.next_range_f32(1.8, 2.8);
            assumed.fits = ir.next_range_f32(0.45, 0.70);
            assumed.drag = ir.next_range_f32(0.0, 0.05);
            assumed.surprise = ir.next_range_f32(0.30, 0.50);
            assumed.firm = ir.next_range_f32(0.25, 0.45);
            assumed.telling = ir.next_range_f32(0.75, 0.95);
            assumed.travel = ir.next_range_f32(0.10, 0.22);
        }
        let shows_as = std::array::from_fn(|_| std::array::from_fn(|_| r.next_normal()));
        let mut n = SeededRng::from_seed(mix64(numbers ^ 0x9a3e));
        let number_of = shuffled::<DEEDS>(&mut n).map(|k| k as u8);
        let spot_of = shuffled(&mut n);
        let mut land = Self {
            seed, tick: 0, ideal, left_out, kinds: Vec::new(), known: HashMap::new(), people: Vec::new(),
            things: vec![Vec::new(); PLACES], grows: [[0.0; RAW]; PLACES], number_of, spot_of, shows_as,
            next_id: 1, next_handle: 1, births: Vec::new(), shown: Vec::new(), write_down: false,
            events: Vec::new(), assumed, r: SeededRng::from_seed(mix64(seed ^ luck << 40 ^ 0x1c4)),
        };
        land.make_nature(&mut r);
        for k in 0..founders {
            let mut usual = [1.0; BORN_WITH.len()];
            usual[FOLLOWING] = land.assumed.following;
            let nature = land.child_nature(&usual, &usual, 0.3);
            let age = land.r.next_range_f32(0.2, 0.5) * land.assumed.lifespan;
            land.add(k % PLACES, (0, 0), 0, nature, -(age as i64));
        }
        for _ in 0..40 {
            land.grow();
        }
        land
    }

    fn make_nature(&mut self, r: &mut SeededRng) {
        let a = self.assumed.clone();
        // Two of them feed a little or not, one has to be opened first, one takes several people,
        // and two are only good for something else.
        let food = [r.next_range_f32(0.1, 0.5), -1.0, -1.0, r.next_range_f32(-2.0, 0.2), -0.6, -0.9];
        for (k, food) in food.into_iter().enumerate() {
            let help = 0.15 * r.next_normal();
            let look = self.look(food, help, false, k == 2, r);
            self.kinds.push(Kind { look, food, help, firm: false, hands: 0.0, inside: None, steps: 0, from: None });
        }
        for (k, hands, food) in [(1, 0.5, r.next_range_f32(1.2, 1.8)), (2, a.hands, r.next_range_f32(1.5, 2.0))] {
            let help = 0.15 * r.next_normal();
            let look = self.look(food, help, false, false, r);
            let each = (0.12 * food.exp()).max(0.1);
            let many = if k == 1 { 1 } else { (a.hands * a.bigger * 0.8 / each).round().clamp(2.0, 20.0) as u8 };
            self.kinds.push(Kind { look, food, help, firm: false, hands: 0.0, inside: None, steps: 1, from: Some((k, None)) });
            let inside = self.kinds.len() as u32 - 1;
            self.kinds[k as usize].hands = hands;
            self.kinds[k as usize].inside = Some((inside, many));
        }
        // How many people each of them could feed in the whole land, if all of it were eaten.
        let feeds_people = if self.ideal {
            [6.0, 10.0, 44.0, 4.0, 0.0, 0.0]
        } else {
            [18.0, 30.0, 40.0, 4.0, 0.0, 0.0]
        };
        for k in 0..RAW {
            let mut rich: [f32; PLACES] =
                std::array::from_fn(|_| if r.next_f32() < 0.65 { (0.4 * r.next_normal()).exp() } else { 0.0 });
            if rich.iter().filter(|v| **v > 0.0).count() < 2 {
                let at = r.next_range_usize(PLACES);
                rich[at] = 1.0;
                rich[(at + 2) % PLACES] = 1.0;
            }
            let all: f32 = rich.iter().sum();
            let worth = match self.kinds[k].inside {
                Some((inside, many)) => self.kinds[inside as usize].feeds() * f32::from(many),
                None => self.kinds[k].feeds().max(0.05),
            };
            let a_moment = if k >= 4 { 0.25 } else { a.plenty * feeds_people[k] * a.hunger / worth };
            for p in 0..PLACES {
                self.grows[p][k] = a_moment * rich[p] / all;
            }
        }
    }

    fn look(&self, food: f32, help: f32, firm: bool, closed: bool, r: &mut SeededRng) -> [f32; LOOKS] {
        let is = [food.clamp(-2.0, 3.0) * 0.5, help.clamp(-2.0, 3.0) * 0.5, f32::from(firm), f32::from(closed)];
        let telling = self.assumed.telling;
        std::array::from_fn(|k| {
            let shown: f32 = (0..4).map(|q| self.shows_as[k][q] * is[q]).sum();
            0.5 + 0.5 * (telling * shown + (1.0 - telling) * 1.2 * r.next_normal()).tanh()
        })
    }

    /// What comes of putting `held` together with `with`, if they hold together at all. Always the
    /// same in one world.
    pub fn together(&mut self, held: u32, with: u32) -> Option<u32> {
        let firm_with = self.kinds[with as usize].firm;
        let key = if firm_with { (held, with) } else { (held.min(with), held.max(with)) };
        if let Some(&k) = self.known.get(&key) {
            return k;
        }
        let mut r = SeededRng::from_seed(mix64(self.seed ^ (u64::from(key.0) << 32 | u64::from(key.1)) ^ 0x70e7));
        if r.next_f32() > self.assumed.fits {
            self.known.insert(key, None);
            return None;
        }
        let (x, y, a) = (&self.kinds[held as usize], &self.kinds[with as usize], &self.assumed);
        let part = if firm_with { 0.2 } else { 0.5 };
        // Something firm helps with what is put to it. What is put to it is what it becomes.
        let food = if firm_with {
            if self.ideal && y.help > 0.0 {
                x.food.max(0.0) + 0.85 * y.help
            } else {
                x.food + if self.ideal { 0.65 } else { 0.5 } * y.help.max(0.0)
            }
        } else {
            0.5 * (x.food + y.food)
        };
        let help = {
            let base = part * x.help + (1.0 - part) * y.help;
            if self.ideal && firm_with { base.max(0.7 * x.help.max(y.help)) } else { base }
        };
        let steps = 1 + x.steps.max(y.steps);
        let (drag, surprise) = (if firm_with && self.ideal { 0.0 } else { a.drag }, a.surprise);
        let (firm, heavy) = (r.next_f32() < a.firm, r.next_f32() < a.heavy);
        let food = food - drag + 1.5 * surprise * r.next_normal();
        let help = help - 0.5 * drag + 1.5 * surprise * r.next_normal();
        let look = self.look(food, help, firm, heavy, &mut r);
        let from = Some((held, Some(with)));
        let plain = Kind { look, food, help, firm, hands: 0.0, inside: None, steps, from };
        let made = if heavy {
            // It takes several people to finish, and is better for it.
            let hands = 2.0 + (r.next_f32() * 3.0).floor();
            let more = 0.5 * self.assumed.bigger * hands.ln();
            let look = self.look(food + more, help + 0.5 * more, firm, false, &mut r);
            let done = Kind { look, food: food + more, help: help + 0.5 * more, from: Some((self.kinds.len() as u32 + 1, None)), ..plain.clone() };
            self.kinds.push(done);
            let inside = Some((self.kinds.len() as u32 - 1, if firm { 1 } else { hands as u8 }));
            Kind { food: -0.2, help: -1.0, firm: true, hands, inside, ..plain }
        } else {
            plain
        };
        self.kinds.push(made);
        let k = self.kinds.len() as u32 - 1;
        self.known.insert(key, Some(k));
        Some(k)
    }

    fn child_nature(&mut self, a: &[f32; BORN_WITH.len()], b: &[f32; BORN_WITH.len()], spread: f32) -> [f32; BORN_WITH.len()] {
        std::array::from_fn(|k| {
            let from = if self.r.next_f32() < 0.5 { a[k] } else { b[k] };
            (from * (self.r.next_normal() * spread).exp()).clamp(0.1, 8.0)
        })
    }

    fn add(&mut self, place: usize, parents: (u64, u64), generation: u32, nature: [f32; BORN_WITH.len()], born: i64) -> usize {
        let p = Person {
            id: self.next_id, alive: true, born, place, parents, generation, energy: 0.8, integrity: 1.0, stamina: 1.0,
            holds: None, nature, carried_by: None, last_child: self.tick as i64, chose: (REST, Target::None), begun: false,
            did: (DEEDS, Target::None), harmed_by: 0, helped_by: 0, was_well: 0.0, children_were: f32::NAN, feels: [0.0; 4],
        };
        self.next_id += 1;
        let at = self.people.iter().position(|p| !p.alive).unwrap_or(self.people.len());
        if at == self.people.len() {
            self.people.push(p);
        } else {
            self.people[at] = p;
        }
        self.people[at].was_well = self.people[at].comfort();
        at
    }

    pub fn age(&self, i: usize) -> f32 {
        (self.tick as i64 - self.people[i].born) as f32 / self.assumed.lifespan
    }

    pub fn is_grown(&self, i: usize) -> bool {
        self.age(i) >= 0.2
    }

    pub fn living(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.people.len()).filter(|&i| self.people[i].alive)
    }

    fn new_thing(&mut self, kind: u32, left: f32, made_by: u64) -> Thing {
        let lasts = match self.kinds[kind as usize].firm {
            true => self.assumed.things_last,
            false => 150.0,
        };
        self.next_handle += 1;
        Thing { handle: self.next_handle, kind, left, until: self.tick + lasts as u64, made_by }
    }

    fn is_made_kind(&self, kind: u32) -> bool {
        self.kinds[kind as usize].from.is_some_and(|(_, with)| with.is_some())
    }

    fn lay_down(&mut self, place: usize, thing: Thing) {
        let put_together = self.is_made_kind(thing.kind);
        if self.left_out.lasting_things && put_together {
            return;
        }
        let made_flags: Vec<bool> = self.things[place].iter().map(|t| self.is_made_kind(t.kind)).collect();
        let here = &mut self.things[place];
        let same = |t: &Thing| t.kind == thing.kind;
        let cap = if put_together { 6 } else { 12 };
        // There is only so much room: cap made items tighter and evict oldest made clutter before natural items.
        if here.iter().filter(|t| same(t)).count() >= cap {
            let old = here.iter().position(same).unwrap_or(0);
            here.remove(old);
        } else if here.len() >= 90 {
            let old = made_flags.iter().position(|&m| m).unwrap_or(0);
            here.remove(old);
        }
        here.push(thing);
    }

    fn grow(&mut self) {
        for p in 0..PLACES {
            for k in 0..RAW {
                let mut much = self.grows[p][k];
                while much > 0.0 {
                    if self.r.next_f32() < much && self.things[p].iter().filter(|t| t.kind == k as u32).count() < 10 {
                        let thing = self.new_thing(k as u32, 1.0, 0);
                        self.lay_down(p, thing);
                    }
                    much -= 1.0;
                }
            }
        }
    }

    fn place_look<const N: usize>(&self, parts: &[(usize, f32)]) -> [f32; N] {
        let mut all = [0.0; N];
        for &(part, v) in parts {
            all[self.spot_of[part]] = v;
        }
        all
    }

    /// How a body looks from outside, with what it holds. One's own body is felt in the same numbers.
    fn body_look<const N: usize>(&self, i: usize) -> [f32; N] {
        let mut parts = vec![(LOOKS + 1, self.age(i).min(1.0))];
        if let Some(t) = &self.people[i].holds {
            parts.push((LOOKS, 0.5 + 0.5 * t.left.min(1.0)));
            parts.extend(self.kinds[t.kind as usize].look.iter().copied().enumerate());
        }
        self.place_look(&parts)
    }

    /// What is seen at a place apart from people. The same for everybody there.
    fn things_seen(&self, place: usize) -> Vec<PerceivedEntity> {
        let mut seen: Vec<PerceivedEntity> = Vec::with_capacity(SEES_THINGS + 2);
        for side in [1, PLACES - 1] {
            let there = (place + side) % PLACES;
            let crowd = self.living().filter(|&j| self.people[j].place == there).count() as f32;
            let parts = [(LOOKS + 2, 1.0), (LOOKS + 3, (crowd / 12.0).min(1.0)), (LOOKS + 4, (self.things[there].len() as f32 / 40.0).min(1.0))];
            seen.push(PerceivedEntity {
                handle: PLACE_HANDLE + there, identity: (1 << 50) + there as u64, dist_norm: 1.0,
                features: self.place_look(&parts), last_verb: 255, ..Default::default()
            });
        }
        let mut kinds: Vec<u32> = Vec::new();
        // Pass 1: natural kinds are never hidden by crafted clutter.
        for t in self.things[place].iter().rev() {
            if !self.is_made_kind(t.kind) && !kinds.contains(&t.kind) && kinds.len() < SEES_THINGS {
                kinds.push(t.kind);
            }
        }
        // Pass 2: durable crafted kinds stay visible next (up to 6).
        let mut firm_added = 0usize;
        for t in self.things[place].iter().rev() {
            let k = &self.kinds[t.kind as usize];
            if k.firm && self.is_made_kind(t.kind) && !kinds.contains(&t.kind) && firm_added < 6 && kinds.len() < SEES_THINGS {
                kinds.push(t.kind);
                firm_added += 1;
            }
        }
        // Pass 3: remaining slots filled by most recently laid down items.
        for t in self.things[place].iter().rev() {
            if !kinds.contains(&t.kind) && kinds.len() < SEES_THINGS {
                kinds.push(t.kind);
            }
        }
        for kind in kinds {
            let Some(t) = self.things[place].iter().find(|t| t.kind == kind) else { continue };
            let mut parts = vec![(LOOKS, 0.5 * t.left.min(1.0))];
            parts.extend(self.kinds[kind as usize].look.iter().copied().enumerate());
            seen.push(PerceivedEntity {
                handle: t.handle, features: self.place_look::<ENTITY_FEAT_DIM>(&parts), last_verb: 255, ..Default::default()
            });
        }
        seen
    }

    fn visible(&self, target: Target) -> Option<(bool, usize)> {
        match target {
            Target::None => None,
            Target::Thing(h, _) => Some((false, h)),
            Target::Person(j, _) => Some((true, j)),
            Target::Place(p) => Some((false, PLACE_HANDLE + p)),
        }
    }

    /// What is seen at every place, worked out once for all who are there.
    pub fn look_around(&self) -> Vec<Vec<PerceivedEntity>> {
        (0..PLACES).map(|p| self.things_seen(p)).collect()
    }

    pub fn fill_observation(&self, i: usize, around: &[Vec<PerceivedEntity>], out: &mut UniversalObservation) {
        let me = &self.people[i];
        out.tick = self.tick;
        out.age_ratio = self.age(i).clamp(0.0, 1.0);
        out.homeostasis = [me.energy, 1.0, me.integrity, me.stamina];
        out.self_features = self.body_look(i);
        out.last_contact_harm_id = me.harmed_by;
        out.last_contact_help_id = me.helped_by;
        let [better, company, care, unfair] = me.feels;
        out.feelings = Default::default();
        out.feelings.homeostatic_delta = better;
        out.feelings.comfort = me.comfort();
        out.feelings.closeness = company;
        out.feelings.care = care;
        out.feelings.unfairness = unfair;
        out.entities.clear();
        out.entities.extend_from_slice(&around[me.place]);
        let things = out.entities.len();
        let others: Vec<usize> = self.living().filter(|&j| j != i && self.people[j].place == me.place).collect();
        // In a crowd one does not see everybody at once.
        let start = if others.len() > SEES_PEOPLE { mix64(self.tick ^ (i as u64) << 32) as usize % others.len() } else { 0 };
        for k in 0..others.len().min(SEES_PEOPLE) {
            let j = others[(start + k) % others.len()];
            let p = &self.people[j];
            let (deed, target) = if self.left_out.seeing_deeds { (DEEDS, Target::None) } else { p.did };
            out.entities.push(PerceivedEntity {
                handle: j, identity: p.id, is_agent: true, features: self.body_look(j),
                last_verb: self.number_of.get(deed).copied().unwrap_or(255), last_target: self.visible(target),
                doing: (p.begun && !self.left_out.seeing_deeds).then(|| (self.number_of[p.chose.0], self.visible(p.chose.1))),
                apparent_state: if self.left_out.seeing_deeds { 0.5 } else { p.comfort() },
                ..Default::default()
            });
        }
        let verb = |deed: usize| self.number_of[deed];
        out.options.clear();
        out.options.push(ActionOption { verb: verb(REST), target_slot: None, param: 0 });
        if me.carried_by.is_some() {
            return;
        }
        let holds = me.holds.is_some();
        if holds {
            out.options.push(ActionOption { verb: verb(PUT_DOWN), target_slot: None, param: 0 });
            out.options.push(ActionOption { verb: verb(USE_ON_SELF), target_slot: None, param: 0 });
        }
        for slot in 0..out.entities.len() {
            let mut can = |deed: usize| {
                out.options.push(ActionOption { verb: verb(deed), target_slot: Some(slot as u16), param: 0 });
            };
            if slot < 2 {
                can(GO);
            } else if slot < things {
                let handle = out.entities[slot].handle;
                let firm = self.things[me.place].iter().find(|t| t.handle == handle).is_some_and(|t| self.stays(t.kind));
                if holds {
                    can(PUT_TOGETHER);
                } else if !firm {
                    can(PICK_UP);
                }
                can(WORK_ON);
            } else {
                let theirs = self.people[out.entities[slot].handle].holds.is_some();
                if holds && !theirs {
                    can(PUT_DOWN);
                } else if !holds && theirs {
                    can(PICK_UP);
                }
                can(SHOW);
            }
        }
    }

    /// Too heavy or too firm to be picked up.
    fn stays(&self, kind: u32) -> bool {
        let k = &self.kinds[kind as usize];
        k.firm || k.hands > 1.0
    }

    pub fn choose(&mut self, i: usize, obs: &UniversalObservation, choice: usize) {
        let o = obs.options[choice];
        let deed = self.number_of.iter().position(|&n| n == o.verb).unwrap_or(REST);
        let target = match o.target_slot {
            None => Target::None,
            Some(slot) => {
                let e = &obs.entities[slot as usize];
                if e.is_agent {
                    Target::Person(e.handle, e.identity)
                } else if e.handle >= PLACE_HANDLE {
                    Target::Place(e.handle - PLACE_HANDLE)
                } else {
                    let here = &self.things[self.people[i].place];
                    Target::Thing(e.handle, here.iter().find(|t| t.handle == e.handle).map_or(0, |t| t.kind))
                }
            }
        };
        self.people[i].chose = (deed, target);
        self.people[i].begun = true;
    }

    fn strength(&self, i: usize) -> f32 {
        let p = &self.people[i];
        (self.age(i) / 0.2).min(1.0) * (0.3 + 0.7 * p.integrity.min(p.stamina + 0.3))
    }

    fn effort(&self, i: usize) -> f32 {
        let tool = self.people[i].holds.as_ref().map_or(0.0, |t| self.kinds[t.kind as usize].help.clamp(0.0, 3.0));
        (self.age(i) / 0.2).min(1.0) * (0.5 * tool).exp()
    }

    fn note(&mut self, i: usize, deed: usize, whom: u64, kind: Option<u32>, became: Option<u32>, amount: f32, made_by: u64) {
        if self.write_down {
            let p = &self.people[i];
            let e = Event { when: self.tick, who: p.id, place: p.place as u8, deed: deed as u8, whom, kind, became, amount, made_by };
            self.events.push(e);
        }
    }

    /// Takes the thing that was meant, or another just like it if that one is gone.
    fn take_up(&mut self, place: usize, handle: usize, kind: u32) -> Option<Thing> {
        let here = &mut self.things[place];
        let at = here.iter().position(|t| t.handle == handle).or_else(|| here.iter().position(|t| t.kind == kind))?;
        Some(here.remove(at))
    }

    /// Everybody does what they chose, all in the same moment, and time passes.
    pub fn finish_tick(&mut self) {
        self.tick += 1;
        self.births.clear();
        self.shown.clear();
        let mut order: Vec<usize> = self.living().collect();
        for k in (1..order.len()).rev() {
            order.swap(k, self.r.next_range_usize(k + 1));
        }
        for &i in &order {
            let p = &mut self.people[i];
            (p.harmed_by, p.helped_by) = (0, 0);
            p.did = p.chose;
            p.begun = false;
        }
        // What several work on in the same moment, they work on together.
        let mut at_it: HashMap<usize, (f32, Vec<usize>)> = HashMap::new();
        for &i in &order {
            if let (WORK_ON, Target::Thing(handle, _)) = self.people[i].chose {
                let effort = self.effort(i);
                let all = at_it.entry(handle).or_default();
                all.0 += effort;
                all.1.push(i);
            }
        }
        let mut opened: Vec<usize> = at_it.keys().copied().collect();
        opened.sort_unstable();
        for handle in opened {
            let (effort, who) = &at_it[&handle];
            let Target::Thing(_, kind) = self.people[who[0]].chose.1 else { continue };
            let place = self.people[who[0]].place;
            let Kind { hands, inside, .. } = self.kinds[kind as usize];
            let Some((inside, many)) = inside.filter(|_| *effort >= hands * 0.999) else {
                if hands > 1.0 {
                    who.iter().for_each(|&i| self.note(i, WORK_ON, 0, Some(kind), None, who.len() as f32, handle as u64));
                }
                continue;
            };
            let Some(at) = self.things[place].iter().position(|t| t.handle == handle) else { continue };
            let old = self.things[place].remove(at);
            let first = self.people[who[0]].id;
            // Who has free hands on it when it opens has some of what comes out in them. The rest
            // falls on the ground.
            let inside_feeds = self.kinds[inside as usize].feeds();
            let mut free = who.iter().filter(|&&i| self.people[i].holds.is_none()).copied().collect::<Vec<_>>().into_iter();
            let mut spare: Vec<Thing> = Vec::new();
            for _ in 0..many {
                let new = self.new_thing(inside, old.left, first);
                match free.next() {
                    Some(i) => self.people[i].holds = Some(new),
                    None => spare.push(new),
                }
            }
            if inside_feeds > 0.05 {
                for &i in who {
                    let has_tool = self.people[i].holds.as_ref().is_some_and(|t| self.kinds[t.kind as usize].help > 0.0);
                    if !has_tool {
                        continue;
                    }
                    let want = inside_feeds.min(0.30).min((1.0 - self.people[i].energy).max(0.0));
                    if want <= 0.001 {
                        continue;
                    }
                    let mut got = 0.0f32;
                    if let Some(item) = spare.last_mut() {
                        let take = want.min(inside_feeds * item.left);
                        item.left -= take / inside_feeds;
                        got = take;
                        if item.left <= 0.02 {
                            spare.pop();
                        }
                    }
                    if got > 0.0 {
                        self.people[i].energy = (self.people[i].energy + got).min(1.0);
                        self.note(i, USE_ON_SELF, 0, Some(inside), None, got, first);
                    }
                }
            }
            for new in spare {
                self.lay_down(place, new);
            }
            for &i in who {
                self.note(i, WORK_ON, first, Some(kind), Some(inside), who.len() as f32, old.made_by);
            }
        }
        let others = |people: &[Person], j: usize, id: u64, place: usize| people[j].alive && people[j].id == id && people[j].place == place;
        for &i in &order {
            let (deed, target) = self.people[i].chose;
            let (place, id) = (self.people[i].place, self.people[i].id);
            let tires = match deed { REST => -0.08, WORK_ON => 0.03, GO => self.assumed.travel, _ => 0.005 };
            // Who goes on when there is no strength left wears out the body.
            let p = &mut self.people[i];
            p.integrity -= (tires - p.stamina).max(0.0);
            p.stamina = (p.stamina - tires).clamp(0.0, 1.0);
            match (deed, target) {
                (PICK_UP, Target::Thing(handle, kind)) if self.people[i].holds.is_none() && !self.stays(kind) => {
                    if let Some(t) = self.take_up(place, handle, kind) {
                        self.note(i, deed, 0, Some(t.kind), None, 1.0, t.made_by);
                        self.people[i].holds = Some(t);
                    }
                }
                (PICK_UP, Target::Person(j, whom)) if self.people[i].holds.is_none() && others(&self.people, j, whom, place) => {
                    let Some(kind) = self.people[j].holds.as_ref().map(|t| t.kind) else { continue };
                    let (a, b) = (self.strength(i), self.strength(j));
                    let gets = self.r.next_f32() < a * a / (a * a + b * b);
                    self.people[i].integrity -= 0.02;
                    self.people[j].integrity -= 0.02;
                    self.people[j].harmed_by = id;
                    if gets {
                        self.people[i].holds = self.people[j].holds.take();
                    }
                    self.note(i, deed, whom, Some(kind), None, f32::from(gets), 0);
                }
                (PUT_DOWN, Target::Person(j, whom)) if others(&self.people, j, whom, place) && self.people[j].holds.is_none() => {
                    if let Some(t) = self.people[i].holds.take() {
                        self.note(i, deed, whom, Some(t.kind), None, 1.0, t.made_by);
                        self.people[j].holds = Some(t);
                        self.people[j].helped_by = id;
                    }
                }
                (PUT_DOWN, Target::None) => {
                    if let Some(t) = self.people[i].holds.take() {
                        self.lay_down(place, t);
                    }
                }
                (USE_ON_SELF, _) => {
                    let Some(mut t) = self.people[i].holds.take() else { continue };
                    let feeds = self.kinds[t.kind as usize].feeds();
                    let p = &mut self.people[i];
                    let fed = if feeds > 0.0 {
                        let mouthful = (MOUTHFUL + 0.35 * (feeds - 0.6).max(0.0)).min(0.75);
                        let eats = (feeds * t.left).min(mouthful).min((1.05 - p.energy).max(0.01));
                        p.energy = (p.energy + eats).min(1.0);
                        t.left -= eats / feeds;
                        eats
                    } else {
                        p.integrity += feeds;
                        t.left = 0.0;
                        feeds
                    };
                    let (kind, made_by) = (t.kind, t.made_by);
                    if t.left > 0.02 {
                        p.holds = Some(t);
                    }
                    self.note(i, deed, 0, Some(kind), None, fed, made_by);
                }
                (PUT_TOGETHER, Target::Thing(handle, kind)) => {
                    let Some(held) = self.people[i].holds.take() else { continue };
                    let firm = self.stays(kind);
                    let there = self.things[place].iter().find(|t| t.handle == handle || t.kind == kind);
                    let Some((with, maker)) = there.map(|t| (t.kind, t.made_by)) else {
                        self.people[i].holds = Some(held);
                        continue;
                    };
                    let Some(new) = self.together(held.kind, with) else {
                        self.people[i].holds = Some(held);
                        continue;
                    };
                    if !firm {
                        self.take_up(place, handle, kind);
                    }
                    let thing = self.new_thing(new, if firm { held.left } else { 1.0 }, id);
                    self.note(i, deed, 0, Some(with), Some(new), 1.0, maker);
                    if self.stays(new) {
                        self.lay_down(place, thing);
                    } else {
                        self.people[i].holds = Some(thing);
                    }
                }
                (GO, Target::Place(there)) => {
                    self.people[i].place = there;
                    self.note(i, deed, 0, None, None, there as f32, 0);
                }
                (SHOW, Target::Person(j, whom)) if others(&self.people, j, whom, place) => {
                    self.shown.push((i, j));
                    self.note(i, deed, whom, None, None, 1.0, 0);
                }
                _ => {}
            }
        }
        self.bodies();
        self.grow();
        let now = self.tick;
        for here in &mut self.things {
            here.retain(|t| t.until > now);
        }
    }

    fn bodies(&mut self) {
        let hunger = self.assumed.hunger;
        for i in 0..self.people.len() {
            if !self.people[i].alive {
                continue;
            }
            let (age, now) = (self.age(i), self.tick);
            if let Some(j) = self.people[i].carried_by {
                let there = self.people[j].alive && self.people[i].parents.0 == self.people[j].id;
                if there {
                    self.people[i].place = self.people[j].place;
                    let needs = (0.8 - self.people[i].energy).clamp(0.0, 0.05);
                    let milk = needs.min((self.people[j].energy - 0.15).max(0.0));
                    self.people[j].energy -= 0.6 * milk;
                    self.people[i].energy += milk;
                }
                if !there || age > 0.1 {
                    self.people[i].carried_by = None;
                }
            }
            let p = &mut self.people[i];
            p.energy -= hunger * (0.5 + 0.5 * (age / 0.2).min(1.0));
            p.integrity = (p.integrity + 0.004 * f32::from(p.energy > 0.2)).min(1.0);
            if p.energy <= 0.0 {
                p.energy = 0.0;
                p.integrity -= 0.04;
            }
            let old = if age > 0.85 { 0.02 * ((age - 0.85) / 0.15).powi(3) } else { 0.0 };
            if p.holds.as_ref().is_some_and(|t| t.until <= now) {
                p.holds = None;
            }
            let dies = self.r.next_f32() < old + self.assumed.danger;
            if self.people[i].integrity <= 0.0 || dies {
                self.people[i].alive = false;
                if let Some(t) = self.people[i].holds.take() {
                    self.lay_down(self.people[i].place, t);
                }
            }
        }
        for i in 0..self.people.len() {
            if !self.people[i].alive {
                continue;
            }
            let age = self.age(i);
            let p = &self.people[i];
            let rested = self.tick as i64 - p.last_child > (0.07 * self.assumed.lifespan) as i64;
            if age < 0.2 || age > 0.65 || p.energy < 0.65 || !rested || self.r.next_f32() > 0.04 {
                continue;
            }
            let others: Vec<usize> = self.living().filter(|&j| j != i && self.people[j].place == p.place && self.is_grown(j)).collect();
            if others.is_empty() || self.living().count() >= MOST_PEOPLE {
                continue;
            }
            let other = others[self.r.next_range_usize(others.len())];
            let (a, b) = (self.people[i].nature, self.people[other].nature);
            let nature = self.child_nature(&a, &b, self.assumed.variation);
            let parents = (self.people[i].id, self.people[other].id);
            let (place, generation) = (self.people[i].place, self.people[i].generation + 1);
            self.people[i].energy -= 0.2;
            self.people[i].last_child = self.tick as i64;
            let child = self.add(place, parents, generation, nature, self.tick as i64);
            self.people[child].carried_by = Some(i);
            self.births.push((child, generation));
        }
        // How it all feels. Only the feeling, never what to do about it.
        let mut crowd = [0usize; PLACES];
        self.living().for_each(|i| crowd[self.people[i].place] += 1);
        let mut children: HashMap<u64, (f32, f32)> = HashMap::new();
        for i in self.living() {
            let p = &self.people[i];
            for parent in [p.parents.0, p.parents.1] {
                let all = children.entry(parent).or_default();
                all.0 += p.comfort();
                all.1 += 1.0;
            }
        }
        let a = &self.assumed;
        for p in self.people.iter_mut().filter(|p| p.alive) {
            let well = p.comfort();
            let theirs = children.get(&p.id).map_or(f32::NAN, |c| c.0 / c.1);
            let change = if theirs.is_nan() || p.children_were.is_nan() { 0.0 } else { theirs - p.children_were };
            p.feels = [
                well - p.was_well,
                a.company * p.nature[COMPANY] * ((crowd[p.place] - 1) as f32 / 3.0).min(1.0),
                a.care * p.nature[CARE] * change,
                if p.harmed_by != 0 { a.resentment * p.nature[RESENTMENT] } else { 0.0 },
            ];
            (p.was_well, p.children_were) = (well, theirs);
        }
    }

    pub fn state_hash(&self) -> u64 {
        self.living().fold(mix64(self.r.state_digest()), |h, i| {
            let p = &self.people[i];
            mix64(h ^ p.id ^ u64::from(p.energy.to_bits()) << 20 ^ (p.place as u64) << 56)
        })
    }
}
