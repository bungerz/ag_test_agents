//! Real minds living together in simple worlds that are all different.

mod snowball;
mod tell;
mod together;
mod ways;

use crate::parallel::run_parallel;
use crate::stats::bootstrap_mean_ci;
use crate::v2_life::agent_seed;
use env_v2::simple_land::{Event, LeftOut, SimpleLand, DEEDS, DEED_NAMES, GO, PICK_UP, PUT_DOWN, REST, USE_ON_SELF, WORK_ON, Target};
use mind_core::one::{Lacks, Nature, OneMind};
use mind_core::v2::{MacroHumanMind, UniversalMind, UniversalObservation, UniversalRandomMind};
use std::collections::HashMap;
use together::{together, Together};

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

    fn mind(self, n: &[f32]) -> Box<dyn UniversalMind> {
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
    /// What everybody grown did, if it is to be written down.
    pub acts: Option<Vec<macro_sketch::customs::Act>>,
    luck: u64,
    obs: UniversalObservation,
}

impl Living {
    /// The same world once more.
    pub fn copy(&self) -> Option<Self> {
        Some(Self {
            land: self.land.clone(), minds: self.minds.iter().map(|m| m.copy()).collect::<Option<Vec<_>>>()?, arm: self.arm,
            lives: self.lives.clone(), moments: self.moments, did: self.did, joins: self.joins, acts: None, luck: self.luck,
            obs: UniversalObservation::default(),
        })
    }

    /// From now on chance has it otherwise.
    pub fn other_luck(&mut self, luck: u64) {
        self.luck = luck << 32;
    }

    /// Everybody forgets everything they ever knew.
    pub fn forget(&mut self) {
        self.minds = self.land.people.iter().map(|p| self.arm.mind(&p.nature)).collect();
    }

    #[cfg(test)]
    pub fn settle(seed: u64, luck: u64, arm: Arm) -> Self {
        Self::with_mode(seed, luck, seed, arm, false)
    }

    pub fn settle_mode(seed: u64, luck: u64, arm: Arm, ideal: bool) -> Self {
        Self::with_mode(seed, luck, seed, arm, ideal)
    }

    #[cfg(test)]
    pub fn with_numbers(seed: u64, luck: u64, numbers: u64, arm: Arm) -> Self {
        Self::with_mode(seed, luck, numbers, arm, false)
    }

    pub fn with_mode(seed: u64, luck: u64, numbers: u64, arm: Arm, ideal: bool) -> Self {
        let mut land = SimpleLand::with_mode(seed, luck, numbers, FOUNDERS, arm.land(), ideal);
        land.write_down = true;
        let minds = land.people.iter().map(|p| arm.mind(&p.nature)).collect();
        Self { land, minds, arm, lives: HashMap::new(), moments: 0, did: [0.0; DEEDS], joins: [[0.0; 2]; 2], acts: None, luck: 0, obs: UniversalObservation::default() }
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
                if let Some(acts) = &mut self.acts {
                    acts.push(ways::act(&self.land, i));
                }
            }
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

/// What the food of a stretch of time was: as nature gives it, after one step, after more steps,
/// and out of big things that take several people.
pub fn food_by_steps(land: &SimpleLand, events: &[Event]) -> [f64; 4] {
    let mut all = [0.0; 4];
    for e in events.iter().filter(|e| usize::from(e.deed) == USE_ON_SELF && e.amount > 0.0) {
        let Some(k) = e.kind else { continue };
        let kind = &land.kinds[k as usize];
        let big = kind.from.is_some_and(|(from, with)| with.is_none() && land.kinds[from as usize].hands > 1.0);
        let at = if big { 3 } else { usize::from(kind.steps.min(2)) };
        all[at] += f64::from(e.amount);
    }
    all
}

/// Everything measured in one world.
#[derive(Clone, Debug)]
pub struct Outcome {
    arm: Arm,
    seed: u64,
    people: f64,
    generations: f64,
    /// How long people lived from when they came or were born, on average, and how sure that is.
    life: f64,
    life_err: f64,
    /// Per third of the time: food eaten by a grown person in a hundred moments, by how it was got.
    food: [[f64; 4]; 3],
    /// How many steps from nature the deepest thing is that people ate of, or made.
    deepest: f64,
    did: [f64; DEEDS],
    /// What was done about big things in the last third, and how often people joined in.
    big: Together,
    joins: [[f64; 2]; 2],
    us: f64,
}

impl Outcome {
    /// Food that needed something done first, per grown person, in the last third.
    fn prepared(&self) -> f64 {
        self.food[2][1..].iter().sum()
    }

    fn part_prepared(&self) -> f64 {
        self.prepared() / self.food[2].iter().sum::<f64>().max(1e-9)
    }

    fn line(&self) -> String {
        let food: Vec<String> = self.food.iter().flatten().map(|v| format!("{v:.3}")).collect();
        format!("{:?},{},{},{},{:.1},{:.2},{},{}\n", self.arm, self.seed, self.people, self.generations, self.life,
            self.life_err, self.deepest, food.join(",") + &format!(",{},{},{:.2},{:.2},{},{},{:.2},{:.2},{},{},{},{}", self.big.tries, self.big.with_enough,
                self.big.by_chance, self.big.spread, self.big.opened, self.big.met, self.big.again, self.big.again_by_chance,
                self.joins[0][0], self.joins[0][1], self.joins[1][0], self.joins[1][1]))
    }

    /// Joins in clearly more often at a big thing with food inside than where nothing comes of it.
    fn learned_when_to_join(&self) -> bool {
        let [big, useless] = self.joins;
        big[0].min(useless[0]) >= 100.0 && big[1] / big[0] > 1.5 * useless[1] / useless[0]
    }

    const HEADER: &'static str = "arm,seed,people,generations,life,life_err,deepest,raw1,one1,more1,big1,raw2,one2,more2,big2,raw3,one3,more3,big3,tries,with_enough,by_chance,spread,opened,met,again,again_by_chance,big_begun,big_joined,useless_begun,useless_joined\n";
}

fn live(arm: Arm, seed: u64, moments: u64, ideal: bool) -> Outcome {
    let started = std::time::Instant::now();
    let mut l = Living::settle_mode(seed, 0, arm, ideal);
    let mut food = [[0.0; 4]; 3];
    let mut deepest = 0;
    let mut big = Together::default();
    for third in &mut food {
        l.land.events.clear();
        let before: f64 = l.did.iter().sum();
        for _ in 0..moments / 3 {
            l.moment();
        }
        let grown = (l.did.iter().sum::<f64>() - before).max(1.0);
        *third = food_by_steps(&l.land, &l.land.events).map(|v| 100.0 * v / grown);
        big = together(&l.land, &l.land.events);
        let kinds = l.land.events.iter().filter(|e| usize::from(e.deed) == USE_ON_SELF).filter_map(|e| e.kind);
        deepest = kinds.map(|k| l.land.kinds[k as usize].steps).max().unwrap_or(0).max(deepest);
    }
    let lives: Vec<f64> = l.lives.values().map(|l| (l.until as i64 - l.born.max(0)) as f64).collect();
    let n = lives.len().max(2) as f64;
    let life = lives.iter().sum::<f64>() / n;
    let life_err = (lives.iter().map(|v| (v - life).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt();
    Outcome {
        arm, seed, people: l.land.living().count() as f64,
        generations: l.lives.values().map(|l| l.generation).max().unwrap_or(0).into(),
        life, life_err, food, deepest: deepest.into(), did: l.did, big, joins: l.joins,
        us: started.elapsed().as_secs_f64() * 1e6 / l.moments.max(1) as f64,
    }
}

fn print_report(all: &[Outcome], arms: &[Arm]) {
    let of = |arm: Arm| all.iter().filter(move |o| o.arm == arm);
    let mean = |arm: Arm, what: &dyn Fn(&Outcome) -> f64| of(arm).map(what).sum::<f64>() / of(arm).count().max(1) as f64;
    println!("{:<16} {:>6} {:>7} {:>5} {:>4} | food in 100 moments: as it is, 1 step, more, from big things | {:>7} {:>4}",
        "", "last", "people", "life", "gen", "deepest", "us");
    for &arm in arms {
        let food: Vec<String> = [0, 2].iter().map(|t| (0..4).map(|k| format!("{:>5.2}", mean(arm, &|o| o.food[*t][k]))).collect::<Vec<_>>().join(" ")).collect();
        println!("{:<16} {:>3}/{:<2} {:>7.0} {:>5.0} {:>4.1} | {} | {:>7.1} {:>4.0}", format!("{arm:?}"), of(arm).filter(|o| o.people > 0.0).count(),
            of(arm).count(), mean(arm, &|o| o.people), mean(arm, &|o| o.life), mean(arm, &|o| o.generations), food.join("  ->  "),
            mean(arm, &|o| o.deepest), mean(arm, &|o| o.us));
    }
    println!();
    for &arm in arms {
        let did: [f64; DEEDS] = std::array::from_fn(|k| of(arm).map(|o| o.did[k]).sum());
        let sum: f64 = did.iter().sum::<f64>().max(1.0);
        let line: Vec<String> = (0..DEEDS).map(|k| format!("{} {:.0}%", DEED_NAMES[k], 100.0 * did[k] / sum)).collect();
        println!("{:<16} {}", format!("{arm:?}"), line.join("  "));
    }
    let pairs = |a: Arm, b: Arm| -> Vec<(&Outcome, &Outcome)> {
        of(a).filter_map(|x| of(b).find(|y| y.seed == x.seed).map(|y| (x, y))).collect()
    };
    let (full, random, alone) = (Arm::Full, Arm::Random, Arm::Alone);
    println!("\n{:<16} big things: worked on, with enough others (by chance), opened | with the same people again (by chance) | begun alone, others came | worlds clearly beyond chance", "");
    for &arm in arms {
        let sum = |what: &dyn Fn(&Together) -> f64| of(arm).map(|o| what(&o.big)).sum::<f64>();
        let part = |what: &dyn Fn(&Together) -> f64, all: &dyn Fn(&Together) -> f64| 100.0 * sum(what) / sum(all).max(1.0);
        println!("{:<16} {:>6.0} {:>5.1}% ({:>4.1}%) {:>5.0} | {:>3.0}% ({:>3.0}%) | {:>5.0} {:>3.0}% | {}", format!("{arm:?}"),
            sum(&|b| b.tries), part(&|b| b.with_enough, &|b| b.tries), part(&|b| b.by_chance, &|b| b.tries), sum(&|b| b.opened),
            part(&|b| b.again, &|b| b.met), part(&|b| b.again_by_chance, &|b| b.met),
            sum(&|b| b.starts), part(&|b| b.joined, &|b| b.starts), of(arm).filter(|o| o.big.beyond_chance()).count());
    }
    println!("\n{:<16} joins in when somebody begins to work on: a big thing, a thing nothing comes of | worlds where clearly more the first", "");
    for &arm in arms {
        let all = |k: usize| 100.0 * of(arm).map(|o| o.joins[k][1]).sum::<f64>() / of(arm).map(|o| o.joins[k][0]).sum::<f64>().max(1.0);
        println!("{:<16} {:>4.1}% {:>4.1}% | {} of {}", format!("{arm:?}"), all(0), all(1),
            of(arm).filter(|o| o.learned_when_to_join()).count(),
            of(arm).filter(|o| o.joins[0][0].min(o.joins[1][0]) >= 100.0).count());
    }
    println!("\nthe second question: do they organise themselves?");
    let both = of(full).filter(|o| o.big.beyond_chance() && o.learned_when_to_join()).count();
    println!("1. together beyond chance in {} worlds, learned when joining is worth it in {}, both in {both} of {}",
        of(full).filter(|o| o.big.beyond_chance()).count(), of(full).filter(|o| o.learned_when_to_join()).count(), of(full).count());
    let again = |o: &Outcome| 100.0 * (o.big.again - o.big.again_by_chance) / o.big.met.max(1.0);
    if of(full).count() > 1 {
        let (more, (low, high)) = bootstrap_mean_ci(&of(full).filter(|o| o.big.met >= 10.0).map(again).collect::<Vec<_>>());
        println!("2. with the same people again, beyond chance: {more:+.1} [{low:+.1}, {high:+.1}] points");
    }
    let p: Vec<f64> = pairs(full, Arm::NoKnowingWho).iter().filter(|(x, y)| x.big.met.min(y.big.met) >= 10.0).map(|(x, y)| again(x) - again(y)).collect();
    if p.len() > 1 {
        let (more, (low, high)) = bootstrap_mean_ci(&p);
        println!("   more than if they cannot tell people apart: {more:+.1} [{low:+.1}, {high:+.1}] points");
    }
    println!("\nthe first question: do the simple steps work in any world?");
    let p = pairs(full, random);
    if !p.is_empty() {
        let clearly = p.iter().filter(|(x, y)| x.life - y.life > 1.96 * (x.life_err.powi(2) + y.life_err.powi(2)).sqrt()).count();
        println!("1. clearly live longer than random minds      {clearly} of {} worlds", p.len());
        let random_gets = |y: &Outcome| y.food.iter().map(|f| f[1..].iter().sum::<f64>()).fold(0.0, f64::max);
        let eat = p.iter().filter(|(x, y)| x.part_prepared() >= 0.1 && x.prepared() > random_gets(y)).count();
        println!("2. eat what needs something done to it first  {eat} of {} worlds", p.len());
    }
    let p = pairs(full, alone);
    if !p.is_empty() {
        let eaten = |o: &Outcome| o.people * o.prepared();
        let (more, (low, high)) = bootstrap_mean_ci(&p.iter().map(|(x, y)| eaten(x) - eaten(y)).collect::<Vec<_>>());
        let regular = |o: &&Outcome| o.part_prepared() >= 0.1 && o.people > 0.0;
        println!("3. still eaten when all who came first are dead: {} worlds, {} where nobody sees or tells. Eaten there: {:+.1} [{:+.1}, {:+.1}]",
            of(full).filter(regular).count(), of(alone).filter(regular).count(), more, low, high);
    }
}

/// Looks for customs, with and without the pull to do what others do.
fn print_ways(worlds: u64, first: u64, moments: u64, arms: &[Arm], ideal: bool) {
    println!("\n{:<16} customs: worlds that could be looked at | something lasting | theirs by all checks | false alarms, by shuffling", "");
    for &arm in arms.iter().filter(|a| matches!(a, Arm::Full | Arm::NoFollowing)) {
        let seeds: Vec<u64> = (first..first + worlds).collect();
        let all = run_parallel(&seeds, |&seed| (seed, ways::ways(arm, seed, moments, ideal)));
        let seen: Vec<_> = all.iter().filter_map(|(s, f)| f.as_ref().map(|f| (*s, f))).collect();
        let count = |what: &dyn Fn(&macro_sketch::customs::Findings) -> bool| seen.iter().filter(|f| what(f.1)).count();
        println!("{:<16} {:>4} | {:>4} | {:>4} | {} {}", format!("{arm:?}"), seen.len(), count(&|f| f.lasting > 0),
            count(&|f| !f.theirs.is_empty()), count(&|f| f.false_alarms > 0), count(&|f| f.shuffled > 0));
        for (seed, f) in seen {
            for c in &f.theirs {
                println!("   world {seed}: {}; at place {} {:.0}%, at place {} {:.0}%", ways::in_words(c), c.most.0, 100.0 * c.most.2, c.least.0, 100.0 * c.least.2);
            }
        }
    }
}

/// Whether what people make builds up, with and without learning from each other.
fn print_snowball(worlds: u64, first: u64, moments: u64, arms: &[Arm], ideal: bool, out: Option<&String>) {
    let jobs: Vec<(Arm, u64)> = (first..first + worlds).flat_map(|s| arms.iter().map(move |a| (*a, s))).collect();
    let all = run_parallel(&jobs, |&(arm, seed)| snowball::snowball(arm, seed, moments, ideal));
    println!("\n{:<16} people | deepest thing in use, middle -> end, deeper in | worlds where most use what they never saw being made, on average | when all made things vanish: people, how well", "");
    for &arm in arms {
        let of: Vec<&snowball::Snowball> = all.iter().filter(|o| o.arm == arm).collect();
        let mean = |v: Vec<f64>| v.iter().sum::<f64>() / v.len().max(1) as f64;
        print!("{:<16} {:>6.0} | {:>4.1} -> {:>4.1}, {:>2} of {} | {:>2}, {:>3.0}% |", format!("{arm:?}"), mean(of.iter().map(|o| o.people).collect()),
            mean(of.iter().map(|o| o.deep[0]).collect()), mean(of.iter().map(|o| o.deep[1]).collect()), of.iter().filter(|o| o.deep[1] > o.deep[0]).count(), of.len(),
            of.iter().filter(|o| o.inherit > 0.5).count(), 100.0 * mean(of.iter().map(|o| o.inherit).collect()));
        for k in 0..2 {
            let falls: Vec<f64> = of.iter().filter_map(|o| o.fall.map(|f| f[k])).collect();
            if falls.len() > 1 {
                let (m, (low, high)) = bootstrap_mean_ci(&falls);
                print!(" {m:+.1}% [{low:+.1}, {high:+.1}]");
            }
        }
        println!();
    }
    if let Some(path) = out {
        let lines: String = all.iter().map(|o| {
            let fall = o.fall.map_or(",".to_string(), |f| format!("{:.2},{:.2}", f[0], f[1]));
            format!("{:?},{},{},{},{},{:.3},{fall}\n", o.arm, o.seed, o.people, o.deep[0], o.deep[1], o.inherit)
        }).collect();
        std::fs::write(path, "arm,seed,people,deep_middle,deep_end,inherit,fall_people,fall_well\n".to_string() + &lines).expect("cannot write results");
    }
}

pub fn run_people(worlds: u64, first: u64, moments: u64, arms: &[Arm], look_for: [bool; 2], ideal: bool, out: Option<&String>) {
    let [customs, snowball] = look_for;
    let jobs: Vec<(Arm, u64)> = (first..first + worlds).flat_map(|s| arms.iter().map(move |a| (*a, s))).collect();
    let started = std::time::Instant::now();
    if customs {
        print_ways(worlds, first, moments, arms, ideal);
        return println!("{:.0} s", started.elapsed().as_secs_f64());
    }
    if snowball {
        print_snowball(worlds, first, moments, arms, ideal, out);
        return println!("{:.0} s", started.elapsed().as_secs_f64());
    }
    let all = run_parallel(&jobs, |&(arm, seed)| live(arm, seed, moments, ideal));
    if let Some(path) = out {
        let lines: String = all.iter().map(Outcome::line).collect();
        std::fs::write(path, Outcome::HEADER.to_string() + &lines).expect("cannot write results");
    }
    print_report(&all, arms);
    println!("{:.0} s", started.elapsed().as_secs_f64());
}

/// `--suite people [--ideal] [--worlds 24] [--first 0] [--moments 3000] [--only Full,Random] [--customs | --snowball]`, or `--tell 3` to read a history
pub fn start(args: &[String]) {
    let after = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let number = |name: &str, otherwise: u64| after(name).and_then(|v| v.parse().ok()).unwrap_or(otherwise);
    let ideal = args.iter().any(|a| a == "--ideal");
    if let Some(seed) = after("--tell").and_then(|v| v.parse().ok()) {
        return tell::tell(seed, number("--moments", 3000), ideal);
    }
    let wanted = |a: &Arm| after("--only").map_or(true, |o| o.split(',').any(|n| n == format!("{a:?}")));
    let arms: Vec<Arm> = Arm::ALL.into_iter().filter(wanted).collect();
    run_people(number("--worlds", 24), number("--first", 0), number("--moments", 3000), &arms, ["--customs", "--snowball"].map(|n| args.iter().any(|a| a == n)), ideal, after("--out"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use env_v2::simple_land::BORN_WITH;

    #[test]
    fn everything_given_to_them_is_listed() {
        let path = format!("{}/../../GIVEN.md", env!("CARGO_MANIFEST_DIR"));
        let all = std::fs::read_to_string(path).expect("GIVEN.md is missing");
        let given = all.split("## What we gave, in the simple worlds").nth(1).expect("GIVEN.md has no list for the simple worlds");
        let abilities = ["copying", "imagining", "knowing_who", "telling", "following"];
        let missing: Vec<&str> = DEED_NAMES.into_iter().chain(BORN_WITH).chain(abilities)
            .filter(|n| !given.contains(&format!("`{n}`"))).collect();
        assert!(missing.is_empty(), "given to the people, but not listed in GIVEN.md: {missing:?}");
    }

    #[test]
    fn a_land_does_not_depend_on_which_numbers_stand_for_what() {
        let lived = |numbers| {
            let mut l = Living::with_numbers(4, 0, numbers, Arm::Told);
            (0..400).for_each(|_| l.moment());
            (l.land.state_hash(), l.land.number_of)
        };
        let (a, b) = (lived(1), lived(2));
        assert_eq!(a.0, b.0);
        assert_ne!(a.1, b.1);
    }

    #[test]
    fn the_same_world_has_the_same_history_and_other_luck_another() {
        let lived = |luck| {
            let mut l = Living::settle(3, luck, Arm::Full);
            (0..150).for_each(|_| l.moment());
            l.land.state_hash()
        };
        assert_eq!(lived(0), lived(0));
        assert_ne!(lived(0), lived(1));
    }

    #[test]
    fn every_land_can_be_lived_in_by_someone_who_knows_it() {
        for seed in 0..6 {
            let mut l = Living::settle(seed, 0, Arm::ToldRaw);
            (0..1200).for_each(|_| l.moment());
            assert!(l.land.living().count() >= 5, "land {seed}");
        }
    }
}
