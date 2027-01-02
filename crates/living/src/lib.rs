//! People with real minds living in a simple world, one moment after the other.
//!
//! This is the one place where a land and the minds in it are brought together. The experiments
//! (`sim_runner`) and the viewer (`watch`) both run it, so what one sees is what is measured.

use env_v2::simple_land::{LeftOut, SimpleLand, Target, DEEDS, GO, PICK_UP, PUT_DOWN, REST, USE_ON_SELF, WORK_ON};
use mind_core::one::{Lacks, Nature, OneMind};
use mind_core::v2::{MacroHumanMind, Remembered, UniversalMind, UniversalObservation, UniversalRandomMind};
use std::collections::HashMap;

/// A number for chance that differs for each world, moment and person.
#[inline]
pub fn agent_seed(world_seed: u64, tick: u64, idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub const FOUNDERS: usize = 40;

/// Who lives there, or what is left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Full,
    Random,
    /// The mind before this one, as a measuring stick.
    V2,
    NoCopying,
    NoTelling,
    /// Makes nothing of what others do and of what is shown.
    Alone,
    NoImagining,
    NoKnowingWho,
    NoFollowing,
    NoLastingThings,
    /// No mind at all: is told what nature holds and finds raw food, opening things if it pays. Only to
    /// see whether a land can be lived in.
    Told,
    /// The same, but only knows food that needs nothing done to it.
    ToldRaw,
    /// The same as `Told`, and all who are hungry go at a big thing at once when they are enough. Only
    /// to see whether working together pays in a land.
    ToldTogether,
}

impl Arm {
    pub const ALL: [Arm; 13] = [
        Arm::Full, Arm::Random, Arm::V2, Arm::NoCopying, Arm::NoTelling, Arm::Alone, Arm::NoImagining,
        Arm::NoKnowingWho, Arm::NoFollowing, Arm::NoLastingThings, Arm::Told, Arm::ToldRaw, Arm::ToldTogether,
    ];

    pub fn mind(self, n: &[f32]) -> Box<dyn UniversalMind> {
        let all = Lacks::default();
        let lacks = match self {
            Arm::Random | Arm::Told | Arm::ToldRaw | Arm::ToldTogether => return Box::new(UniversalRandomMind::new()),
            Arm::V2 => return Box::new(MacroHumanMind::new()),
            Arm::NoCopying => Lacks { copying: true, ..all },
            Arm::NoTelling => Lacks { telling: true, ..all },
            Arm::Alone => Lacks { copying: true, telling: true, following: true, ..all },
            Arm::NoImagining => Lacks { imagining: true, ..all },
            Arm::NoKnowingWho => Lacks { knowing_who: true, ..all },
            Arm::NoFollowing => Lacks { following: true, ..all },
            Arm::Full | Arm::NoLastingThings => all,
        };
        let nature = Nature { curiosity: n[3], whim: n[4], patience: n[5], learning: n[6], likeness: n[7], watching: n[8], following: n[9] };
        Box::new(OneMind::new(nature, lacks))
    }

    fn land(self) -> LeftOut {
        LeftOut { seeing_deeds: false, lasting_things: self == Arm::NoLastingThings }
    }
}

/// A life that was lived: from when to when, and whether it is over.
#[derive(Clone, Copy, Debug)]
pub struct Lived {
    pub born: i64,
    pub until: u64,
    pub over: bool,
    pub generation: u32,
}

/// Somebody has just chosen what to do. Only to look at from outside.
pub struct Choice<'a> {
    pub land: &'a SimpleLand,
    pub who: usize,
    pub obs: &'a UniversalObservation,
    /// How good each option seemed, and how well known. Empty for those who have no such mind.
    pub weighed: &'a [(f32, f32)],
    pub choice: usize,
}

/// A land and the minds of those who live in it.
pub struct Living {
    pub land: SimpleLand,
    minds: Vec<Box<dyn UniversalMind>>,
    arm: Arm,
    pub lives: HashMap<u64, Lived>,
    pub moments: u64,
    /// How often each deed was chosen by grown people.
    pub did: [f64; DEEDS],
    /// Somebody is just beginning to work on something, and one could do so too: how often, and how
    /// often one does. For big things with food inside, and for things that nothing ever comes of.
    pub joins: [[f64; 2]; 2],
    luck: u64,
    obs: UniversalObservation,
}

impl Living {
    /// The same world once more.
    pub fn copy(&self) -> Option<Self> {
        Some(Self {
            land: self.land.clone(), minds: self.minds.iter().map(|m| m.copy()).collect::<Option<Vec<_>>>()?, arm: self.arm,
            lives: self.lives.clone(), moments: self.moments, did: self.did, joins: self.joins, luck: self.luck,
            obs: UniversalObservation::default(),
        })
    }

    /// What person `i` remembers, for each deed: its number in this world, how much of it was lived,
    /// seen and told, and how good it has looked. Only to look at from outside.
    pub fn remembers(&self, i: usize) -> Vec<Remembered> {
        self.minds[i].remembered()
    }

    /// From now on chance has it otherwise.
    pub fn other_luck(&mut self, luck: u64) {
        self.luck = luck << 32;
    }

    /// Everybody forgets everything they ever knew.
    pub fn forget(&mut self) {
        self.minds = self.land.people.iter().map(|p| self.arm.mind(&p.nature)).collect();
    }

    pub fn settle(seed: u64, luck: u64, arm: Arm) -> Self {
        Self::with_mode(seed, luck, seed, arm, false)
    }

    pub fn settle_mode(seed: u64, luck: u64, arm: Arm, ideal: bool) -> Self {
        Self::with_mode(seed, luck, seed, arm, ideal)
    }

    pub fn with_numbers(seed: u64, luck: u64, numbers: u64, arm: Arm) -> Self {
        Self::with_mode(seed, luck, numbers, arm, false)
    }

    pub fn with_mode(seed: u64, luck: u64, numbers: u64, arm: Arm, ideal: bool) -> Self {
        let mut land = SimpleLand::with_mode(seed, luck, numbers, FOUNDERS, arm.land(), ideal);
        land.write_down = true;
        let minds = land.people.iter().map(|p| arm.mind(&p.nature)).collect();
        Self { land, minds, arm, lives: HashMap::new(), moments: 0, did: [0.0; DEEDS], joins: [[0.0; 2]; 2], luck: 0, obs: UniversalObservation::default() }
    }

    fn note_joining(&mut self, i: usize) {
        let (land, obs) = (&self.land, &self.obs);
        let p = &land.people[i];
        for o in obs.options.iter().filter(|o| o.verb == land.number_of[WORK_ON]) {
            let Some(e) = o.target_slot.map(|s| &obs.entities[s as usize]).filter(|e| !e.is_agent) else { continue };
            if !obs.entities.iter().any(|b| b.doing == Some((o.verb, Some((false, e.handle))))) {
                continue;
            }
            let Some(t) = land.things[p.place].iter().find(|t| t.handle == e.handle) else { continue };
            let kind = &land.kinds[t.kind as usize];
            let at = match kind.inside {
                Some(_) if kind.hands > 1.0 => 0,
                None => 1,
                _ => continue,
            };
            let does = p.chose.0 == WORK_ON && matches!(p.chose.1, Target::Thing(h, _) if h == t.handle);
            self.joins[at][0] += 1.0;
            self.joins[at][1] += f64::from(does);
        }
    }

    pub fn moment(&mut self) {
        self.moment_seen_by(&mut |_| {});
    }

    /// As `moment`, and whoever looks on from outside sees every choice right when it is made.
    /// Looking on changes nothing.
    pub fn moment_seen_by(&mut self, onlooker: &mut dyn FnMut(&Choice)) {
        let around = self.land.look_around();
        let mut order: Vec<usize> = self.land.living().collect();
        order.sort_by_key(|&i| agent_seed(self.land.seed ^ 0x0d, self.land.tick, i));
        // Beat 1: everyone provisionally begins so others can see what they are up to.
        if !matches!(self.arm, Arm::Told | Arm::ToldRaw | Arm::ToldTogether | Arm::Random | Arm::V2) {
            for &i in &order {
                self.land.fill_observation(i, &around[..], &mut self.obs);
                let luck1 = agent_seed(self.land.seed ^ 0x1e ^ self.luck, self.land.tick, i);
                if let Some(choice) = self.minds[i].intend(&self.obs, luck1) {
                    self.land.choose(i, &self.obs, choice);
                }
            }
        }
        // Beat 2: everyone decides after looking around again, and learns from what follows.
        for i in order {
            self.moments += 1;
            self.land.fill_observation(i, &around[..], &mut self.obs);
            let luck = agent_seed(self.land.seed ^ 0x0e ^ self.luck, self.land.tick, i);
            let choice = match self.arm {
                Arm::Told | Arm::ToldRaw | Arm::ToldTogether => told(&self.land, i, &self.obs, self.arm, luck),
                _ => self.minds[i].decide(&self.obs, luck),
            };
            self.land.choose(i, &self.obs, choice);
            if self.land.is_grown(i) {
                self.did[self.land.people[i].chose.0] += 1.0;
                self.note_joining(i);
            }
            onlooker(&Choice { land: &self.land, who: i, obs: &self.obs, weighed: self.minds[i].weighed(), choice });
        }
        let ids: Vec<(u64, bool)> = self.land.people.iter().map(|p| (p.id, p.alive)).collect();
        self.land.finish_tick();
        if self.arm == Arm::V2 {
            let around = self.land.look_around();
            for i in 0..ids.len() {
                if self.land.people[i].alive && self.land.people[i].id == ids[i].0 {
                    self.land.fill_observation(i, &around[..], &mut self.obs);
                    self.minds[i].observe_outcome(&self.obs);
                }
            }
        }
        for (i, (id, was_alive)) in ids.into_iter().enumerate() {
            let p = &self.land.people[i];
            if was_alive && (p.id != id || !p.alive) {
                if let Some(l) = self.lives.get_mut(&id) {
                    l.over = true;
                }
            }
        }
        let births = std::mem::take(&mut self.land.births);
        for (i, _) in births {
            let mind = self.arm.mind(&self.land.people[i].nature);
            if i == self.minds.len() {
                self.minds.push(mind);
            } else {
                self.minds[i] = mind;
            }
        }
        for (from, to) in std::mem::take(&mut self.land.shown) {
            let said = self.minds[from].show(agent_seed(self.land.seed ^ 0x5a, self.land.tick, from));
            if let Some(said) = said {
                let by = self.land.people[from].id;
                self.minds[to].is_shown(by, &said);
            }
        }
        let now = self.land.tick;
        for p in self.land.people.iter().filter(|p| p.alive) {
            let l = self.lives.entry(p.id).or_insert(Lived { born: p.born, until: now, over: false, generation: p.generation });
            l.until = now;
        }
    }
}

/// What somebody would do who has been told what nature holds.
fn told(land: &SimpleLand, i: usize, obs: &UniversalObservation, arm: Arm, luck: u64) -> usize {
    let opens = arm != Arm::ToldRaw;
    let p = &land.people[i];
    let can = |deed: usize, fits: &dyn Fn(u32) -> bool| {
        obs.options.iter().position(|o| {
            let thing = o.target_slot.map(|s| &obs.entities[s as usize]);
            o.verb == land.number_of[deed] && match thing {
                None => true,
                Some(e) if e.is_agent => false,
                Some(e) => land.things[p.place].iter().find(|t| t.handle == e.handle).is_some_and(|t| fits(t.kind)),
            }
        })
    };
    let feeds = |k: u32| land.kinds[k as usize].feeds() > 0.05;
    let all = |_: u32| true;
    let rest = can(REST, &all).unwrap_or(0);
    if let Some(t) = &p.holds {
        let deed = if !feeds(t.kind) { PUT_DOWN } else if p.energy < 0.8 { USE_ON_SELF } else { REST };
        return can(deed, &all).unwrap_or(rest);
    }
    let holds_food = |k: u32| land.kinds[k as usize].hands <= 1.0 && land.kinds[k as usize].inside.is_some_and(|(i, _)| feeds(i));
    if p.energy < 0.3 && p.stamina < 0.1 || p.energy > 0.85 {
        return rest;
    }
    let go = (1 + luck as usize % 2).min(obs.options.len() - 1);
    let go = if obs.options[go].verb == land.number_of[GO] { go } else { rest };
    let big = |k: u32| land.kinds[k as usize].hands > 1.0 && land.kinds[k as usize].inside.is_some_and(|(i, _)| feeds(i));
    if arm == Arm::ToldTogether && land.tick % 5 == 0 {
        let hungry = land.living().filter(|&j| land.is_grown(j) && land.people[j].place == p.place && land.people[j].holds.is_none()
            && land.people[j].energy <= 0.85 && land.people[j].stamina >= 0.1).count();
        let first = land.things[p.place].iter().find(|t| big(t.kind));
        if let Some(t) = first.filter(|t| hungry as f32 >= land.kinds[t.kind as usize].hands * 1.2) {
            let it = obs.options.iter().position(|o| o.verb == land.number_of[WORK_ON]
                && o.target_slot.is_some_and(|s| !obs.entities[s as usize].is_agent && obs.entities[s as usize].handle == t.handle));
            if let Some(it) = it {
                return it;
            }
        }
    }
    can(PICK_UP, &feeds).or_else(|| can(WORK_ON, &holds_food).filter(|_| opens)).unwrap_or(go)
}
