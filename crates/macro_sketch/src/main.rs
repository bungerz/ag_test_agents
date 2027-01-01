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
mod rng;

use life::{Life, Without, YEAR};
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
    let seasons = years * u64::from(YEAR);
    let jobs: Vec<(usize, u64)> = (first..first + worlds)
        .flat_map(|seed| (0..Without::ALL.len()).map(move |w| (w, seed)))
        .collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::<Outcome>::new()));
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(&(without, seed)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut life = Life::new(seed, Without::ALL[without], seasons as i64 * 2 / 3);
                    for _ in 0..seasons {
                        life.season();
                    }
                    done.lock().unwrap().push(Outcome::of(without, seed, &life));
                }
            });
        }
    });
    let mut outcomes = done.into_inner().unwrap();
    outcomes.sort_by_key(|o| (o.without, o.seed));
    if let Some(at) = args.iter().position(|a| a == "--out") {
        let lines: String = outcomes.iter().map(Outcome::line).collect();
        std::fs::write(&args[at + 1], Outcome::header() + &lines).expect("cannot write results");
    }
    print_report(&outcomes, years);
}
