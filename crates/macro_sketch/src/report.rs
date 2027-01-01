//! What came of each world, and what that says about the idea.

use macro_sketch::customs::Findings;
use crate::life::{Life, Without};
use crate::nature::{Assumed, PLACES};
use macro_sketch::rng::Rng;

/// Everything kept of one world.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub without: usize,
    pub seed: u64,
    pub measures: [f64; MEASURES.len()],
    pub assumed: [f32; 24],
}

pub const MEASURES: [&str; 40] = [
    "people", "lasted", "was_full", "depth_early", "depth_middle", "depth_late", "power_early",
    "power_middle", "power_late", "ways_alive", "same_again", "same_by_chance", "most_followed",
    "most_by_chance", "group_size", "in_groups", "keeps", "takes", "gives", "tries",
    "own_variety", "chance_variety", "child_followed", "child_by_chance", "keeping_lasts",
    "keeping_elsewhere", "well", "comes_along", "more_than_alone", "knew_more",
    "for_big_early", "for_big", "big_size_early", "big_size", "makes", "customs", "lasting_ways", "going_on", "in_shuffled", "false_alarms",
];

impl Outcome {
    pub fn of(without: usize, seed: u64, life: &Life, found: Option<&Findings>) -> Self {
        let h = &life.history;
        let c = &life.counted;
        let around = |at: f32| {
            let i = ((h.len() as f32 * at) as usize).clamp(3, h.len() - 2);
            &h[i - 3..=i + 1]
        };
        let mean = |at: f32, f: fn(&crate::life::Then) -> f32| {
            around(at).iter().map(|t| f64::from(f(t))).sum::<f64>() / 5.0
        };
        let per = |sum: f64, n: f64| if n > 0.0 { sum / n } else { f64::NAN };
        let kept: f64 = c.kept.iter().enumerate().map(|(k, n)| n * f64::from(crate::life::KEEPS[k])).sum();
        let (lasts, elsewhere) = keeping_lasts(life);
        let last = life.people.len();
        let measures = [
            last as f64,
            f64::from(last > 0),
            f64::from(life.was_full),
            mean(0.1, |t| t.depth),
            mean(0.5, |t| t.depth),
            mean(1.0, |t| t.depth),
            mean(0.1, |t| t.food_power),
            mean(0.5, |t| t.food_power),
            mean(1.0, |t| t.food_power),
            h.last().map_or(0, |t| t.ways_alive) as f64,
            per(c.same_again, c.had_a_choice),
            per(c.same_by_chance, c.had_a_choice),
            per(c.most_followed, c.gatherings),
            per(c.most_by_chance, c.gatherings),
            per(c.group_size, c.groups),
            per(c.worked_together, c.worked),
            per(kept, c.kept.iter().sum()),
            per(c.did[crate::life::TAKE], c.did.iter().sum()),
            per(c.did[crate::life::GIVE], c.did.iter().sum()),
            per(c.did[crate::life::TRY], c.did.iter().sum()),
            per(c.own_variety, c.lives),
            per(c.chance_variety, c.lives),
            per(c.child_followed, c.successions),
            per(c.child_by_chance, c.successions),
            lasts,
            elsewhere,
            per(c.well, c.person_seasons),
            per(c.did[crate::life::COME_ALONG], c.did.iter().sum()),
            per(c.more_than_alone, c.worked_together),
            per(c.knew_more, c.came_along),
            mean(0.1, |t| t.for_big),
            per(c.worked_big, c.worked),
            mean(0.1, |t| t.big_size),
            per(c.worked_big, c.big_groups),
            per(c.did[crate::life::MAKE], c.did.iter().sum()),
            found.map_or(f64::NAN, |f| f.theirs.len() as f64),
            found.map_or(f64::NAN, |f| f.lasting as f64),
            found.map_or(f64::NAN, |f| f.goes_on as f64),
            found.map_or(f64::NAN, |f| f.shuffled as f64),
            found.map_or(f64::NAN, |f| f.false_alarms as f64),
        ];
        Self { without, seed, measures, assumed: life.assumed.values() }
    }

    pub fn header() -> String {
        format!("without,seed,{},{}\n", MEASURES.join(","), Assumed::NAMES.join(","))
    }

    pub fn line(&self) -> String {
        let all: Vec<String> = self.measures.iter().map(f64::to_string)
            .chain(self.assumed.iter().map(f32::to_string)).collect();
        format!("{:?},{},{}\n", Without::ALL[self.without], self.seed, all.join(","))
    }

    fn get(&self, name: &str) -> f64 {
        self.measures[MEASURES.iter().position(|m| *m == name).expect("no such measure")]
    }
}

/// How far apart the way of sharing at one place is from that at the same place sixty years before,
/// and from that at another place sixty years before. Nobody grown is left from then.
fn keeping_lasts(life: &Life) -> (f64, f64) {
    let h = &life.history[life.history.len() * 2 / 3..];
    let (mut same, mut other) = ((0.0, 0.0), (0.0, 0.0));
    for t in 6..h.len() {
        for p in 0..PLACES {
            let Some(now) = h[t].keeping[p] else { continue };
            for q in 0..PLACES {
                let Some(then) = h[t - 6].keeping[q] else { continue };
                let sum = if p == q { &mut same } else { &mut other };
                sum.0 += f64::from((now - then).abs());
                sum.1 += 1.0;
            }
        }
    }
    (same.0 / same.1, other.0 / other.1)
}

/// The mean of differences between matched worlds, with the range it lies in with 95% certainty.
fn range(values: &[f64]) -> (f64, f64, f64) {
    let v: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if v.is_empty() {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let mean = |v: &mut dyn Iterator<Item = f64>, n: usize| v.sum::<f64>() / n as f64;
    let mut r = Rng::new(7);
    let mut again: Vec<f64> = (0..4_000)
        .map(|_| mean(&mut (0..v.len()).map(|_| v[r.below(v.len())]), v.len()))
        .collect();
    again.sort_by(f64::total_cmp);
    (mean(&mut v.iter().copied(), v.len()), again[100], again[3_899])
}

pub fn print_report(all: &[Outcome], years: u64) {
    let of = |w: usize| all.iter().filter(move |o| o.without == w);
    let worlds = of(0).count();
    let shown = || Without::ALL.iter().enumerate().filter(|(w, _)| of(*w).next().is_some());
    println!("=== THE WHOLE IDEA, COARSELY: {worlds} worlds, {years} years each ===\n");
    println!("{:<17} {:>6} {:>7} | {:>23} | {:>23} | {:>6} {:>6}", "left out", "last", "people",
        "steps deep, early-mid-late", "times more food", "ways", "tries");
    for (w, name) in shown() {
        let mean = |m: &str| {
            let v: Vec<f64> = of(w).map(|o| o.get(m)).filter(|v| v.is_finite()).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        println!("{:<17} {:>3.0}/{:<3} {:>6.0} | {:>7.1} {:>7.1} {:>7.1} | {:>7.2} {:>7.2} {:>7.2} | {:>6.0} {:>5.1}%",
            format!("{name:?}"), mean("lasted") * worlds as f64, worlds, mean("people"),
            mean("depth_early"), mean("depth_middle"), mean("depth_late"), mean("power_early").exp(),
            mean("power_middle").exp(), mean("power_late").exp(), mean("ways_alive"), 100.0 * mean("tries"));
    }
    println!("\n{:<17} | {:>24} | {:>24} | {:>5} {:>6} {:>6} {:>6} {:>6} {:>5} {:>5}", "left out",
        "same person again/chance", "most followed/chance", "size", "groups", "keeps", "takes", "gives", "well", "along");
    for (w, name) in shown() {
        let mean = |m: &str| {
            let v: Vec<f64> = of(w).map(|o| o.get(m)).filter(|v| v.is_finite()).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        println!("{:<17} | {:>13.0}% / {:>5.0}% | {:>13.0}% / {:>5.0}% | {:>5.1} {:>5.0}% {:>6.2} {:>5.1}% {:>5.1}% {:>5.2} {:>4.0}%",
            format!("{name:?}"), 100.0 * mean("same_again"), 100.0 * mean("same_by_chance"),
            100.0 * mean("most_followed"), 100.0 * mean("most_by_chance"), mean("group_size"),
            100.0 * mean("in_groups"), mean("keeps"), 100.0 * mean("takes"), 100.0 * mean("gives"), mean("well"), 100.0 * mean("comes_along"));
    }

    println!("\n{:<17} | {:>17} | {:>17} | {:>13} | {:>9}", "left out", "for big things", "people at those", "against alone", "knew more");
    for (w, name) in shown() {
        let mean = |m: &str| {
            let v: Vec<f64> = of(w).map(|o| o.get(m)).filter(|v| v.is_finite()).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        println!("{:<17} | {:>5.1}% to {:>5.1}% | {:>7.1} to {:>5.1} | {:>12.2}x | {:>+9.2}", format!("{name:?}"),
            100.0 * mean("for_big_early"), 100.0 * mean("for_big"), mean("big_size_early"), mean("big_size"),
            mean("more_than_alone").exp(), mean("knew_more"));
    }

    println!("\n--- does it hold? (differences in the same worlds, 95% range) ---");
    let show = |what: &str, v: Vec<f64>| {
        let (mean, low, high) = range(&v);
        let clearly = if low > 0.0 { "YES" } else if high < 0.0 { "NO, the opposite" } else { "not clear" };
        println!("{what:<62} {mean:>+8.3} [{low:>+7.3}, {high:>+7.3}]  {clearly}");
    };
    let within = |f: &dyn Fn(&Outcome) -> f64| of(0).map(f).collect::<Vec<f64>>();
    show("know-how still grows from middle to end (steps deep)", within(&|o| o.get("depth_late") - o.get("depth_middle")));
    for (w, name) in shown().skip(1) {
        let v = of(0).zip(of(w)).map(|(a, b)| a.get("depth_late") - b.get("depth_late")).collect();
        show(&format!("know-how goes deeper with than without {name:?}"), v);
    }
    show("people come along with the same one again, beyond chance", within(&|o| o.get("same_again") - o.get("same_by_chance")));
    show("one person is followed by more than chance would have it", within(&|o| o.get("most_followed") - o.get("most_by_chance")));
    show("people take on different work (less varied lives)", within(&|o| o.get("chance_variety") - o.get("own_variety")));
    show("a child of the most followed is followed next, beyond chance", within(&|o| o.get("child_followed") - o.get("child_by_chance")));
    show("places keep their own way of sharing past 60 years", within(&|o| o.get("keeping_elsewhere") - o.get("keeping_lasts")));

    println!();
    show("a group brings each more than working alone (power of e)", within(&|o| o.get("more_than_alone")));
    show("those come along with know more than others there", within(&|o| o.get("knew_more")));
    show("more work on big things at the end than early on", within(&|o| o.get("for_big") - o.get("for_big_early")));
    show("more people at each big thing at the end than early on", within(&|o| o.get("big_size") - o.get("big_size_early")));
    for (what, measure) in [("more work together", "in_groups"), ("more work on big things", "for_big"), ("more people", "people")] {
        for (w, name) in shown().skip(1) {
            let v = of(0).zip(of(w)).map(|(a, b)| a.get(measure) - b.get(measure)).collect();
            show(&format!("{what} with than without {name:?}"), v);
        }
    }
    let beyond = |o: &Outcome, a: &str, b: &str| o.get(a) - o.get(b);
    let faces = Without::ALL.iter().position(|w| *w == Without::KnownFaces).unwrap_or(0);
    let v = of(0).zip(of(faces)).map(|(a, b)| {
        beyond(a, "most_followed", "most_by_chance") - beyond(b, "most_followed", "most_by_chance")
    }).collect();
    show("one person is followed more if people know each other", v);

    println!("\n{:<17} | {:>15} {:>8} {:>8} | {:>8} {:>12} | {:>6}", "worlds with a way", "outlives people", "goes on", "CUSTOMS",
        "shuffled", "false alarms", "makes");
    for (w, name) in shown() {
        let with = |m: &str| of(w).filter(|o| o.get(m) > 0.0).count();
        if of(w).any(|o| o.get("customs").is_finite()) {
            let makes: Vec<f64> = of(w).map(|o| o.get("makes")).filter(|v| v.is_finite()).collect();
            println!("{:<17} | {:>15} {:>8} {:>8} | {:>8} {:>12} | {:>5.1}%", format!("{name:?}"), with("lasting_ways"), with("going_on"),
                with("customs"), with("in_shuffled"), with("false_alarms"), 100.0 * makes.iter().sum::<f64>() / makes.len() as f64);
        }
    }
    let has = |o: &Outcome, m: &str| f64::from(o.get(m) > 0.0);
    show("worlds with a custom, beyond false alarms", within(&|o| has(o, "customs") - has(o, "false_alarms").max(has(o, "in_shuffled"))));
    for part in [Without::MoreToWant, Without::Situations, Without::PickingUpHabits] {
        let w = Without::ALL.iter().position(|p| *p == part).unwrap_or(0);
        show(&format!("worlds with a custom, with than without {part:?}"),
            of(0).zip(of(w)).map(|(a, b)| has(a, "customs") - has(b, "customs")).collect());
    }

    let growing = of(0).filter(|o| o.get("depth_late") > 1.25 * o.get("depth_middle") + 0.5).count();
    println!("\nworlds where know-how still snowballs at the end: {growing} of {worlds}");
    println!("what decides how deep know-how goes (rank correlation with what was assumed):");
    let full: Vec<&Outcome> = of(0).collect();
    let mut ties: Vec<(f64, &str)> = (0..Assumed::NAMES.len())
        .map(|k| {
            let x: Vec<f64> = full.iter().map(|o| f64::from(o.assumed[k])).collect();
            let y: Vec<f64> = full.iter().map(|o| o.get("depth_late")).collect();
            (rank_correlation(&x, &y), Assumed::NAMES[k])
        })
        .collect();
    ties.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    for (c, name) in ties.iter().take(8) {
        println!("  {name:<12} {c:>+5.2}");
    }
}

fn rank_correlation(x: &[f64], y: &[f64]) -> f64 {
    let ranks = |v: &[f64]| {
        let mut order: Vec<usize> = (0..v.len()).collect();
        order.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
        let mut rank = vec![0.0; v.len()];
        order.iter().enumerate().for_each(|(r, &i)| rank[i] = r as f64);
        rank
    };
    let (a, b) = (ranks(x), ranks(y));
    let middle = (x.len() as f64 - 1.0) / 2.0;
    let together: f64 = a.iter().zip(&b).map(|(a, b)| (a - middle) * (b - middle)).sum();
    together / a.iter().map(|a| (a - middle).powi(2)).sum::<f64>()
}
