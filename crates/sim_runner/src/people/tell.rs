//! The history of one world in plain words. Only for reading; nobody in the world knows any of this.

use super::{food_by_steps, Arm, Living};
use env_v2::simple_land::{Event, PICK_UP, PLACES, PUT_DOWN, PUT_TOGETHER, SHOW, USE_ON_SELF, WORK_ON};
use std::collections::{HashMap, HashSet};

/// Who did something most, and how often, from a list of who did it.
fn most(who: impl Iterator<Item = u64>) -> Option<(u64, usize)> {
    let mut times: HashMap<u64, usize> = HashMap::new();
    who.for_each(|w| *times.entry(w).or_default() += 1);
    times.into_iter().max_by_key(|(w, n)| (*n, *w))
}

pub fn tell(seed: u64, moments: u64, ideal: bool) {
    let mut l = Living::settle_mode(seed, 0, Arm::Full, ideal);
    let hands = |l: &Living| l.land.kinds[2].hands;
    println!("World {seed}. Nobody knows anything yet. The big things here need {} people.\n", hands(&l));
    let (mut alive_then, mut ate_before) = (HashSet::new(), HashSet::new());
    const WHILE: u64 = 300;
    while l.land.tick < moments {
        l.land.events.clear();
        let births = l.lives.len();
        (0..WHILE).for_each(|_| l.moment());
        let e = &l.land.events;
        let alive: HashSet<u64> = l.land.living().map(|i| l.land.people[i].id).collect();
        let did = |deed: usize| e.iter().filter(move |e| usize::from(e.deed) == deed);
        let places: Vec<String> = (0..PLACES).map(|p| l.land.living().filter(|&i| l.land.people[i].place == p).count().to_string()).collect();
        println!("Moments {}-{}: {} people ({} at the six places), {} born, {} of those from before still there.",
            l.land.tick - WHILE, l.land.tick, alive.len(), places.join(", "), l.lives.len() - births, alive.intersection(&alive_then).count());
        if alive.is_empty() {
            return println!("  Nobody is left.");
        }
        let food = food_by_steps(&l.land, e);
        let all = food.iter().sum::<f64>().max(1e-9);
        println!("  Of what they eat, {:.0}% is as it grows, {:.0}% was opened by one, {:.0}% came out of big things, {:.0}% was made.",
            100.0 * food[0] / all, 100.0 * food[1] / all, 100.0 * food[3] / all, 100.0 * food[2] / all);
        let opened: Vec<&Event> = did(WORK_ON).filter(|e| e.became.is_some() && e.kind.is_some_and(|k| l.land.kinds[k as usize].hands > 1.0)).collect();
        let times: HashSet<(u64, u8, u64)> = opened.iter().map(|e| (e.when, e.place, e.whom)).collect();
        if let Some((who, n)) = most(opened.iter().map(|e| e.who)) {
            println!("  {} big things were opened together, by {} people. Number {who} was there most often, {n} times.",
                times.len(), opened.iter().map(|e| e.who).collect::<HashSet<_>>().len());
        }
        let given: Vec<&Event> = did(PUT_DOWN).filter(|e| e.whom != 0).collect();
        let food_given = given.iter().filter(|e| e.kind.is_some_and(|k| l.land.kinds[k as usize].feeds() > 0.05)).count();
        let taken: Vec<&Event> = did(PICK_UP).filter(|e| e.whom != 0 && e.amount > 0.0).collect();
        println!("  {} times somebody put something into another's hands, {food_given} times food. {} times somebody got what another held{}.",
            given.len(), taken.len(), most(taken.iter().map(|e| e.who)).map_or(String::new(), |(w, n)| format!(", number {w} {n} times")));
        let back = given.iter().filter(|a| given.iter().any(|b| b.who == a.whom && b.whom == a.who && b.when > a.when)).count();
        if back > 0 {
            println!("  {back} times somebody later gave something back.");
        }
        let old = did(PUT_TOGETHER).filter(|e| e.made_by != 0 && !alive.contains(&e.made_by) && e.made_by != e.who).count();
        println!("  They put things together {} times, {old} of them with something left by somebody who is dead now. They showed each other {} things.",
            did(PUT_TOGETHER).count(), did(SHOW).count());
        let eats: HashSet<u32> = did(USE_ON_SELF).filter(|e| e.amount > 0.0).filter_map(|e| e.kind).collect();
        let new: Vec<u32> = eats.difference(&ate_before).copied().collect();
        if let Some(k) = new.iter().max_by_key(|k| l.land.kinds[**k as usize].steps).filter(|k| l.land.kinds[**k as usize].steps > 1) {
            println!("  New on the menu: something that takes {} steps to make.", l.land.kinds[*k as usize].steps);
        }
        ate_before.extend(eats);
        alive_then = alive;
        println!();
    }
}
