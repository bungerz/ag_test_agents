//! A rough sketch of the whole idea in `BIBLE.md`, in seasons and generations instead of steps.
//!
//! It asks one thing: if people could do coarsely what the bible gives them (a nature, a body,
//! feelings, a mind that learns), would know-how build up over generations, and would people come
//! to live together in some order? It cannot show that a real mind learns to do these things.
//!
//! Every number that would have to be picked by hand is drawn at random for each world, so that an
//! answer that holds does not hang on one lucky choice.

#[cfg(test)]
mod course;
mod life;
mod nature;
mod report;
mod tell;
mod words;

use macro_sketch::customs::{Act, Findings};
use life::{Life, Without, YEAR};
use nature::PLACES;
use report::{print_report, Outcome};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let number = |name: &str, otherwise: u64| {
        let at = args.iter().position(|a| a == name);
        at.and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(otherwise)
    };
    let (worlds, first, years) =
        (number("--worlds", 40), number("--first", 0), number("--years", 1_500));
    if args.iter().any(|a| a == "--tell") {
        return tell::tell(number("--tell", 0), number("--years", 300) as i64);
    }
    // All parts left out in turn, or only some: `--only Nothing,MoreToWant`.
    let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1));
    let wanted = |w: &usize| only.map_or(true, |o| o.split(',').any(|n| n == format!("{:?}", Without::ALL[*w])));
    let arms: Vec<usize> = (0..Without::ALL.len()).filter(wanted).collect();
    let jobs: Vec<(usize, u64)> = (first..first + worlds)
        .flat_map(|seed| arms.iter().map(move |w| (*w, seed)))
        .collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::<(Outcome, Option<Findings>)>::new()));
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(&(without, seed)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let part = Without::ALL[without];
                    let years = years as i64;
                    let mut life = settled(seed, 0, part, years);
                    live_until(&mut life, years - 120);
                    // Customs are looked for with and without more to want.
                    let looks = LOOK_FOR_CUSTOMS.contains(&part);
                    let splits = |forget: bool| -> Vec<Vec<Act>> {
                        (1..=SPLITS).map(|luck| {
                            let mut other = life.split(luck, forget);
                            live_until(&mut other, years);
                            std::mem::take(&mut other.acts[1])
                        }).collect()
                    };
                    let split = looks.then(|| (splits(false), splits(true)));
                    live_until(&mut life, years);
                    let found = split.map(|(going_on, forgot)| {
                        let mut other = settled(seed, 1, part, years);
                        live_until(&mut other, years);
                        macro_sketch::customs::look(&life.acts, &going_on, &forgot, &other.acts[1], PLACES, seed)
                    });
                    done.lock().unwrap().push((Outcome::of(without, seed, &life, found.as_ref()), found));
                }
            });
        }
    });
    let mut all = done.into_inner().unwrap();
    all.sort_by_key(|(o, _)| (o.without, o.seed));
    let (outcomes, found): (Vec<Outcome>, Vec<Option<Findings>>) = all.into_iter().unzip();
    if let Some(at) = args.iter().position(|a| a == "--out") {
        let lines: String = outcomes.iter().map(Outcome::line).collect();
        std::fs::write(&args[at + 1], Outcome::header() + &lines).expect("cannot write results");
    }
    print_report(&outcomes, years);
    println!("\n--- customs, in words ---");
    for (o, f) in outcomes.iter().zip(&found).filter(|(o, _)| o.without == 0) {
        for c in f.iter().flat_map(|f| &f.theirs) {
            println!("world {}: {}", o.seed, words::custom(c));
        }
    }
}

const LOOK_FOR_CUSTOMS: [Without; 4] =
    [Without::Nothing, Without::MoreToWant, Without::Situations, Without::PickingUpHabits];

/// So often a world is split to see what people carry.
const SPLITS: u64 = 4;

/// A land that people have just come to. What they do will be written down in the last thirty years,
/// and in thirty years that end ninety years before those: nobody grown then is still there.
fn settled(seed: u64, luck: u64, without: Without, years: i64) -> Life {
    let year = i64::from(YEAR);
    let mut life = Life::new(seed, luck, [without, Without::Nothing], years * year * 2 / 3);
    life.write_down = [((years - 150) * year, (years - 120) * year), ((years - 30) * year, years * year)];
    life
}

fn live_until(life: &mut Life, year: i64) {
    while life.now < year * i64::from(YEAR) {
        life.season();
    }
}
