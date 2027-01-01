//! Do people do together what nobody can do alone, and more than chance would have it?

use env_v2::simple_land::{Event, SimpleLand, WORK_ON};
use std::collections::{HashMap, HashSet};
use world_core::SeededRng;

/// What was done about big things in a stretch of time.
#[derive(Clone, Copy, Debug, Default)]
pub struct Together {
    /// How often somebody worked on a big thing, how often with enough others in the same moment, and
    /// how often one was opened.
    pub tries: f64,
    pub with_enough: f64,
    pub opened: f64,
    /// How often with enough others, had each come a little earlier or later. And how much that varies.
    pub by_chance: f64,
    pub spread: f64,
    /// Of those who open one with others, how often with someone they did so with before, and how
    /// often that would be so if it were with just anybody who was around.
    pub met: f64,
    pub again: f64,
    pub again_by_chance: f64,
    /// How often somebody works on one alone at first, and how often others then come.
    pub starts: f64,
    pub joined: f64,
}

const SHUFFLES: usize = 40;
/// "A little earlier or later" in moments.
const LITTLE: u64 = 5;

type Meeting = (u64, u8, u32);

fn meetings(tries: &[(Meeting, u64)]) -> HashMap<Meeting, HashSet<u64>> {
    let mut all: HashMap<Meeting, HashSet<u64>> = HashMap::new();
    for (at, who) in tries {
        all.entry(*at).or_default().insert(*who);
    }
    all
}

impl Together {
    /// Clearly more often at it together than chance would have it, and not just once or twice.
    pub fn beyond_chance(&self) -> bool {
        self.opened >= 10.0 && self.with_enough > self.by_chance + 2.0 * self.spread.max(1.0)
    }
}

/// How many were at it in a moment in which they were enough.
fn with_enough(all: &HashMap<Meeting, HashSet<u64>>, hands: impl Fn(u32) -> usize) -> f64 {
    all.iter().filter(|(at, who)| who.len() >= hands(at.2)).map(|m| m.1.len() as f64).sum()
}

/// What `with_enough` would be, on average, had each come a little earlier or later, and its spread.
fn by_chance(tries: &[(Meeting, u64)], hands: impl Fn(u32) -> usize, seed: u64) -> (f64, f64) {
    let mut r = SeededRng::from_seed(7 ^ seed);
    let all: Vec<f64> = (0..SHUFFLES).map(|_| {
        // Who keeps at it for a while comes earlier or later as a whole.
        let mut moved: HashMap<u64, (u64, u64)> = HashMap::new();
        let other: Vec<(Meeting, u64)> = tries.iter().map(|&((when, place, kind), who)| {
            let m = moved.entry(who).or_insert((0, 0));
            if m.0 == 0 || when > m.0 + 1 {
                m.1 = r.next_range_usize(2 * LITTLE as usize + 1) as u64;
            }
            m.0 = when;
            ((when + m.1, place, kind), who)
        }).collect();
        with_enough(&meetings(&other), &hands)
    }).collect();
    let mean = all.iter().sum::<f64>() / SHUFFLES as f64;
    (mean, (all.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / SHUFFLES as f64).sqrt())
}

pub fn together(land: &SimpleLand, events: &[Event]) -> Together {
    let hands = |k: u32| land.kinds[k as usize].hands.ceil() as usize;
    let tries: Vec<(Meeting, u64)> = events.iter()
        .filter(|e| usize::from(e.deed) == WORK_ON && e.kind.is_some_and(|k| land.kinds[k as usize].hands > 1.0))
        .map(|e| ((e.when, e.place, e.kind.unwrap_or(0)), e.who)).collect();
    let real = meetings(&tries);
    let (chance, spread) = by_chance(&tries, hands, land.seed);
    let mut out = Together {
        tries: tries.len() as f64, with_enough: with_enough(&real, hands), by_chance: chance, spread,
        opened: real.iter().filter(|(at, who)| who.len() >= hands(at.2)).count() as f64, ..Default::default()
    };
    // Who was around lately, from everything that was done at a place.
    let mut times: Vec<Meeting> = real.iter().filter(|(at, who)| who.len() >= hands(at.2)).map(|m| *m.0).collect();
    times.sort_unstable();
    let mut before: HashMap<u64, HashSet<u64>> = HashMap::new();
    let mut around: HashMap<u8, Vec<(u64, u64)>> = HashMap::new();
    let mut next = 0;
    for at in times {
        while next < events.len() && events[next].when <= at.0 {
            around.entry(events[next].place).or_default().push((events[next].when, events[next].who));
            next += 1;
        }
        let here: HashSet<u64> = around.get(&at.1).into_iter().flatten().rev().take_while(|e| e.0 + 10 >= at.0).map(|e| e.1).collect();
        let who = &real[&at];
        for a in who {
            let known = before.entry(*a).or_default();
            if !known.is_empty() && here.len() > who.len() {
                out.met += 1.0;
                let others = who.iter().filter(|b| *b != a);
                out.again += others.clone().filter(|b| known.contains(b)).count() as f64 / (who.len() - 1).max(1) as f64;
                out.again_by_chance += here.iter().filter(|b| *b != a && known.contains(b)).count() as f64 / (here.len() - 1) as f64;
            }
            known.extend(who.iter().filter(|b| *b != a));
        }
    }
    // Somebody at it alone, nobody having been at it the moment before.
    for ((when, place, kind), who) in &real {
        if who.len() == 1 && !real.contains_key(&(when - 1, *place, *kind)) {
            out.starts += 1.0;
            out.joined += f64::from((1..=3).any(|k| real.get(&(when + k, *place, *kind)).is_some_and(|w| w.iter().any(|b| !who.contains(b)))));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_coming_together_from_coming_by_chance() {
        let mut r = SeededRng::from_seed(3);
        let (mut chance, mut agreed) = (Vec::new(), Vec::new());
        for k in 0..3000u64 {
            chance.push(((r.next_range_usize(3000) as u64, 0, 2), k % 30));
            // Three at a time, always in the same moment.
            agreed.push(((k / 3 * 9, 0, 2), k % 30));
        }
        chance.sort_unstable();
        let beyond = |tries: &[(Meeting, u64)]| {
            let (mean, spread) = by_chance(tries, |_| 3, 1);
            (with_enough(&meetings(tries), |_| 3) - mean) / spread.max(1.0)
        };
        assert!(beyond(&chance).abs() < 3.0, "{}", beyond(&chance));
        assert!(beyond(&agreed) > 20.0, "{}", beyond(&agreed));
    }
}
