//! Tells the history of one world in plain words, to be read and not counted.

use crate::life::{Life, Without, SITUATIONS, WAYS_TO_ACT, WORK, YEAR};
use crate::nature::PLACES;
use crate::words;

fn name(id: u64) -> String {
    let (first, then) = (["Ka", "Mo", "Su", "Te", "Ri", "Na", "Bo", "El", "Ha", "Yu", "Do", "Fe"], ["ra", "lo", "min", "sa", "ko", "ne", "vi", "tu", "sha", "du", "li"]);
    format!("{}{} ({id})", first[id as usize % 12], then[id as usize / 12 % 11])
}

/// What is done at a place in some situation far more often than elsewhere, if anything.
fn stands_out(life: &Life, place: usize) -> Option<String> {
    let mut did = vec![[0.0f32; 2]; SITUATIONS * WAYS_TO_ACT];
    let mut all = [[0.0f32; 2]; SITUATIONS];
    for a in &life.acts[1] {
        let here = usize::from(a.place as usize == place);
        did[a.situation as usize * WAYS_TO_ACT + a.what as usize][here] += 1.0;
        all[a.situation as usize][here] += 1.0;
    }
    let most = (0..did.len()).filter_map(|k| {
        let n = all[k / WAYS_TO_ACT];
        if n[0] < 40.0 || n[1] < 40.0 || k % WAYS_TO_ACT / 4 == WORK {
            return None;
        }
        let (elsewhere, here) = (did[k][0] / n[0], did[k][1] / n[1]);
        (here > 0.15 && here > 1.5 * elsewhere).then_some((here - elsewhere, k, here, elsewhere))
    });
    most.max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, k, here, elsewhere)| {
        format!("{}, they {} ({:.0}% of the time, elsewhere {:.0}%)", words::situation((k / WAYS_TO_ACT) as u8),
            words::deed((k % WAYS_TO_ACT) as u16), 100.0 * here, 100.0 * elsewhere)
    })
}

pub fn tell(seed: u64, years: i64) {
    let mut life = Life::new(seed, 0, [Without::Nothing; 2], i64::MAX);
    println!("The history of world {seed}\n\n72 people who know nothing come to a land of {PLACES} places.");
    let mut before = vec![None; PLACES];
    for from in (0..years).step_by(25) {
        life.acts[1].clear();
        life.write_down[1] = (from * i64::from(YEAR), (from + 25) * i64::from(YEAR));
        let (mut worst, mut when) = (1.0f32, 0);
        for s in 0..25 * YEAR {
            life.season();
            let year = life.year_on_average();
            if year < worst {
                (worst, when) = (year, from + i64::from(s / YEAR));
            }
        }
        println!("\nYear {}: {} people.", from + 25, life.people.len());
        if life.people.is_empty() {
            return println!("Nobody is left.");
        }
        if worst < 0.7 {
            println!("  A bad year in {when}: the land gave only {:.0}% of what it usually does.", 100.0 * worst);
        }
        if let Some(h) = life.history.last() {
            println!("  What they live by is {:.0} steps deep and brings {:.1} times as much as bare hands.", h.depth, h.food_power.exp());
        }
        if let Some(p) = life.people.iter().max_by(|a, b| a.followed.total_cmp(&b.followed)).filter(|p| p.followed > 5.0) {
            println!("  Most people go along with {} at place {}, {} years old.", name(p.id), p.place + 1, (life.now - p.born) / i64::from(YEAR));
        }
        for place in 0..PLACES {
            let many = life.people.iter().filter(|p| p.place == place).count();
            let now = stands_out(&life, place).filter(|_| many >= 12);
            let what = |s: &Option<String>| s.as_ref().map(|s: &String| s.split(" (").next().unwrap_or("").to_string());
            if let Some(now) = &now {
                let still = if what(&before[place]) == what(&Some(now.clone())) { "still, " } else { "" };
                println!("  Place {} ({many} people): {still}{now}.", place + 1);
            }
            before[place] = now;
        }
    }
}
