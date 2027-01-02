//! Lets somebody outside look on while people live. Made to run inside a web page.
//!
//! It only ever reads. After each moment all there is to see is written into one list of numbers,
//! in the order given below, and `viewer/src/sim.worker.js` reads it from there. Nothing in the
//! world knows that it is being watched, and the history is the same as without a viewer.
//!
//! The list: `HEAD` numbers, then people, things, events, kinds, newcomers and thoughts, each so many
//! of the same length. Kinds and newcomers are only the ones that were not in an earlier list.

use env_v2::simple_land::{SimpleLand, Target, BORN_WITH, DEED_NAMES, PLACES, RAW};
use living::{Arm, Choice, Living};
use std::cell::RefCell;

const HEAD: usize = 12;
/// How many of the things somebody could do are written down with how good they seemed.
const THOUGHTS: usize = 5;

/// Who lives in the land, in the order in which the page offers them.
pub const WHO: [Arm; 9] = [
    Arm::Full, Arm::Alone, Arm::NoCopying, Arm::NoTelling, Arm::NoImagining, Arm::NoKnowingWho, Arm::NoFollowing,
    Arm::NoLastingThings, Arm::Random,
];

/// A life in a land, and what of it has been written out so far.
pub struct Watching {
    pub life: Living,
    pub seen: Vec<f32>,
    kinds_told: usize,
    last_id: u64,
    thoughts: Vec<f32>,
}

/// What a deed is done to, as what it is (nothing, thing, person, place), which, and its kind.
fn to_what(target: Target) -> [f32; 3] {
    match target {
        Target::None => [0.0, 0.0, -1.0],
        Target::Thing(handle, kind) => [1.0, handle as f32, kind as f32],
        Target::Person(_, id) => [2.0, id as f32, -1.0],
        Target::Place(place) => [3.0, place as f32, -1.0],
    }
}

/// The few options that seemed best, and the one that was chosen first of all.
fn think(c: &Choice, out: &mut Vec<f32>) {
    let (land, me) = (c.land, &c.land.people[c.who]);
    let mut order: Vec<usize> = (0..c.weighed.len().min(c.obs.options.len())).collect();
    order.sort_by(|&a, &b| (b == c.choice).cmp(&(a == c.choice)).then(c.weighed[b].0.total_cmp(&c.weighed[a].0)));
    for k in order.into_iter().take(THOUGHTS) {
        let o = c.obs.options[k];
        let deed = land.number_of.iter().position(|&n| n == o.verb).unwrap_or(0);
        let target = match o.target_slot.map(|s| (s, &c.obs.entities[s as usize])) {
            None => Target::None,
            Some((_, e)) if e.is_agent => Target::Person(e.handle, e.identity),
            // The first two things anybody sees are the ways to the next places.
            Some((s, _)) if s < 2 => Target::Place((me.place + [1, PLACES - 1][s as usize]) % PLACES),
            Some((_, e)) => {
                let there = land.things[me.place].iter().find(|t| t.handle == e.handle);
                Target::Thing(e.handle, there.map_or(0, |t| t.kind))
            }
        };
        out.extend([me.id as f32, deed as f32]);
        out.extend(to_what(target));
        out.extend([c.weighed[k].0, c.weighed[k].1, f32::from(u8::from(k == c.choice))]);
    }
}

impl Watching {
    pub fn settle(seed: u64, luck: u64, arm: Arm, ideal: bool) -> Self {
        let life = Living::settle_mode(seed, luck, arm, ideal);
        let mut all = Self { life, seen: Vec::new(), kinds_told: 0, last_id: 0, thoughts: Vec::new() };
        all.write();
        all
    }

    pub fn moment(&mut self) {
        self.life.land.events.clear();
        let mut thoughts = std::mem::take(&mut self.thoughts);
        thoughts.clear();
        self.life.moment_seen_by(&mut |c| think(c, &mut thoughts));
        self.thoughts = thoughts;
        self.write();
    }

    fn write(&mut self) {
        let Self { life, seen, .. } = self;
        let land: &SimpleLand = &life.land;
        seen.clear();
        seen.resize(HEAD, 0.0);
        let mut counts = [0usize; 6];
        for i in land.living() {
            let p = &land.people[i];
            let holds = p.holds.as_ref();
            let remembers = life.remembers(i);
            let from = |k: usize| remembers.iter().map(|r| r.from[k]).sum::<usize>() as f32;
            seen.extend([
                p.id as f32, p.place as f32, land.age(i), p.energy, p.integrity, p.stamina, p.comfort(),
                holds.map_or(-1.0, |t| t.kind as f32), holds.map_or(0.0, |t| t.left), p.did.0 as f32,
            ]);
            seen.extend(to_what(p.did.1));
            seen.push(p.is_carried_by().map_or(0.0, |j| land.people[j].id as f32));
            seen.extend(p.felt());
            seen.extend([from(0), from(1), from(2)]);
            counts[0] += 1;
        }
        for (place, here) in land.things.iter().enumerate() {
            for t in here {
                seen.extend([t.handle as f32, t.kind as f32, place as f32, t.left, t.made_by as f32]);
                counts[1] += 1;
            }
        }
        for e in &land.events {
            let kind = |k: Option<u32>| k.map_or(-1.0, |k| k as f32);
            seen.extend([
                e.who as f32, f32::from(e.place), f32::from(e.deed), e.whom as f32, kind(e.kind), kind(e.became), e.amount,
                e.made_by as f32,
            ]);
            counts[2] += 1;
        }
        for k in &land.kinds[self.kinds_told..] {
            seen.extend(k.look);
            let (inside, many) = k.inside.map_or((-1.0, 0.0), |(i, n)| (i as f32, f32::from(n)));
            let (held, with) = k.from.map_or((-1.0, -1.0), |(a, b)| (a as f32, b.map_or(-1.0, |b| b as f32)));
            seen.extend([k.feeds(), k.help, f32::from(u8::from(k.firm)), k.hands, inside, many, f32::from(k.steps), held, with]);
            counts[3] += 1;
        }
        self.kinds_told = land.kinds.len();
        for p in land.people.iter().filter(|p| p.alive && p.id > self.last_id) {
            seen.extend([p.id as f32, p.born as f32, p.generation as f32, p.parents.0 as f32, p.parents.1 as f32]);
            seen.extend(p.nature);
            counts[4] += 1;
        }
        self.last_id = land.people.iter().map(|p| p.id).max().unwrap_or(0).max(self.last_id);
        seen.extend(&self.thoughts);
        counts[5] = self.thoughts.len() / 8;
        let head = [land.tick as f32, land.assumed.lifespan, land.assumed.hands];
        seen[..3].copy_from_slice(&head);
        for (k, n) in counts.into_iter().enumerate() {
            seen[3 + k] = n as f32;
        }
    }
}

thread_local! {
    static NOW: RefCell<Option<Watching>> = const { RefCell::new(None) };
    static OUT: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

fn with<T>(what: impl FnOnce(&mut Watching) -> T) -> Option<T> {
    NOW.with_borrow_mut(|w| w.as_mut().map(what))
}

/// Begins a world. Everything before it is gone.
#[no_mangle]
pub extern "C" fn settle(seed: u32, luck: u32, who: u32, ideal: u32) {
    let arm = WHO.get(who as usize).copied().unwrap_or(Arm::Full);
    NOW.set(Some(Watching::settle(seed.into(), luck.into(), arm, ideal != 0)));
}

/// Lets one moment pass.
#[no_mangle]
pub extern "C" fn moment() {
    with(Watching::moment);
}

/// Where the list of all there is to see begins.
#[no_mangle]
pub extern "C" fn seen_at() -> *const f32 {
    with(|w| w.seen.as_ptr()).unwrap_or(std::ptr::null())
}

/// How long it is.
#[no_mangle]
pub extern "C" fn seen_len() -> usize {
    with(|w| w.seen.len()).unwrap_or(0)
}

/// How much of each raw thing comes up at each place, place after place.
#[no_mangle]
pub extern "C" fn land_at() -> *const f32 {
    let grows: Vec<f32> = with(|w| w.life.land.grows.iter().flatten().copied().collect()).unwrap_or_default();
    OUT.with_borrow_mut(|o| {
        *o = grows;
        o.as_ptr()
    })
}

/// A number that stands for the whole state, to check that two runs are the same.
#[no_mangle]
pub extern "C" fn state() -> u64 {
    with(|w| w.life.land.state_hash()).unwrap_or(0)
}

/// So the page can check that it counts as this does: places, raw things, deeds, traits.
#[no_mangle]
pub extern "C" fn sizes() -> u32 {
    (PLACES | RAW << 8 | DEED_NAMES.len() << 16 | BORN_WITH.len() << 24) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looking_on_changes_nothing() {
        let mut watched = Watching::settle(3, 0, Arm::Full, true);
        let mut alone = Living::settle_mode(3, 0, Arm::Full, true);
        for _ in 0..80 {
            watched.moment();
            alone.moment();
        }
        assert_eq!(watched.life.land.state_hash(), alone.land.state_hash());
    }

    #[test]
    fn the_list_is_as_long_as_it_says() {
        let mut w = Watching::settle(5, 0, Arm::Full, true);
        for _ in 0..60 {
            w.moment();
            let n = |k: usize| w.seen[3 + k] as usize;
            let sizes = [21, 5, 8, 16, 5 + BORN_WITH.len(), 8];
            assert_eq!(w.seen.len(), HEAD + (0..6).map(|k| n(k) * sizes[k]).sum::<usize>());
        }
    }
}
